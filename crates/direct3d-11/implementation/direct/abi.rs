//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The C tables of this API's interfaces, and its library's exports.

use wcontainers_component_object_model_direct::{Interface, Raw, UnknownTable};

/// `ID3D11Asynchronous`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct AsynchronousTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub asynchronous_get_data_size: unsafe extern "system" fn(Raw) -> u32,
}

// SAFETY: `AsynchronousTable` lays out `ID3D11Asynchronous` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Asynchronous"
)]
unsafe impl Interface for AsynchronousTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11AuthenticatedChannel`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct AuthenticatedChannelTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub authenticated_channel_get_certificate_size: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub authenticated_channel_get_certificate: unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub authenticated_channel_get_channel_handle: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `AuthenticatedChannelTable` lays out `ID3D11AuthenticatedChannel` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11AuthenticatedChannel"
)]
unsafe impl Interface for AuthenticatedChannelTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11BlendState`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct BlendStateTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub blend_state_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `BlendStateTable` lays out `ID3D11BlendState` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11BlendState"
)]
unsafe impl Interface for BlendStateTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11BlendState1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct BlendState1Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub blend_state_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub blend_state1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `BlendState1Table` lays out `ID3D11BlendState1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11BlendState1"
)]
unsafe impl Interface for BlendState1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Buffer`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct BufferTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub resource_get_type: unsafe extern "system" fn(Raw, *mut u8),
    pub resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32),
    pub resource_get_eviction_priority: unsafe extern "system" fn(Raw) -> u32,
    pub buffer_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `BufferTable` lays out `ID3D11Buffer` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Buffer"
)]
unsafe impl Interface for BufferTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11ClassInstance`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct ClassInstanceTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub class_instance_get_class_linkage: unsafe extern "system" fn(Raw, *mut Raw),
    pub class_instance_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub class_instance_get_instance_name: unsafe extern "system" fn(Raw, *const u8, *mut u8),
    pub class_instance_get_type_name: unsafe extern "system" fn(Raw, *const u8, *mut u8),
}

// SAFETY: `ClassInstanceTable` lays out `ID3D11ClassInstance` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11ClassInstance"
)]
unsafe impl Interface for ClassInstanceTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11ClassLinkage`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct ClassLinkageTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub class_linkage_get_class_instance:
        unsafe extern "system" fn(Raw, *const u8, u32, *mut Raw) -> i32,
    pub class_linkage_create_class_instance:
        unsafe extern "system" fn(Raw, *const u8, u32, u32, u32, u32, *mut Raw) -> i32,
}

// SAFETY: `ClassLinkageTable` lays out `ID3D11ClassLinkage` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11ClassLinkage"
)]
unsafe impl Interface for ClassLinkageTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11CommandList`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct CommandListTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub command_list_get_context_flags: unsafe extern "system" fn(Raw) -> u32,
}

// SAFETY: `CommandListTable` lays out `ID3D11CommandList` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11CommandList"
)]
unsafe impl Interface for CommandListTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11ComputeShader`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct ComputeShaderTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
}

// SAFETY: `ComputeShaderTable` lays out `ID3D11ComputeShader` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11ComputeShader"
)]
unsafe impl Interface for ComputeShaderTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Counter`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct CounterTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub asynchronous_get_data_size: unsafe extern "system" fn(Raw) -> u32,
    pub counter_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `CounterTable` lays out `ID3D11Counter` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Counter"
)]
unsafe impl Interface for CounterTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11CryptoSession`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct CryptoSessionTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub crypto_session_get_crypto_type: unsafe extern "system" fn(Raw, *mut u8),
    pub crypto_session_get_decoder_profile: unsafe extern "system" fn(Raw, *mut u8),
    pub crypto_session_get_certificate_size: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub crypto_session_get_certificate: unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub crypto_session_get_crypto_session_handle: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `CryptoSessionTable` lays out `ID3D11CryptoSession` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11CryptoSession"
)]
unsafe impl Interface for CryptoSessionTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Debug`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct DebugTable {
    pub unknown: UnknownTable,
    pub debug_set_feature_mask: unsafe extern "system" fn(Raw, u32) -> i32,
    pub debug_get_feature_mask: unsafe extern "system" fn(Raw) -> u32,
    pub debug_set_present_per_render_op_delay: unsafe extern "system" fn(Raw, u32) -> i32,
    pub debug_get_present_per_render_op_delay: unsafe extern "system" fn(Raw) -> u32,
    pub debug_set_swap_chain: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub debug_get_swap_chain: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub debug_validate_context: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub debug_report_live_device_objects: unsafe extern "system" fn(Raw, i32) -> i32,
    pub debug_validate_context_for_dispatch: unsafe extern "system" fn(Raw, Raw) -> i32,
}

// SAFETY: `DebugTable` lays out `ID3D11Debug` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Debug"
)]
unsafe impl Interface for DebugTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11DepthStencilState`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct DepthStencilStateTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub depth_stencil_state_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `DepthStencilStateTable` lays out `ID3D11DepthStencilState` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11DepthStencilState"
)]
unsafe impl Interface for DepthStencilStateTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11DepthStencilView`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct DepthStencilViewTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub depth_stencil_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `DepthStencilViewTable` lays out `ID3D11DepthStencilView` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11DepthStencilView"
)]
unsafe impl Interface for DepthStencilViewTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Device`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct DeviceTable {
    pub unknown: UnknownTable,
    pub device_create_buffer: unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_1d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_2d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_3d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_shader_resource_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_unordered_access_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_input_layout:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, usize, *mut Raw) -> i32,
    pub device_create_vertex_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_geometry_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_geometry_shader_with_stream_output: unsafe extern "system" fn(
        Raw,
        *const u8,
        usize,
        *const u8,
        u32,
        *const u8,
        u32,
        u32,
        Raw,
        *mut Raw,
    ) -> i32,
    pub device_create_pixel_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_hull_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_domain_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_compute_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_class_linkage: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub device_create_blend_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_depth_stencil_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_rasterizer_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_sampler_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_query: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_predicate: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_counter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_deferred_context: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device_open_shared_resource:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub device_check_format_support: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub device_check_multisample_quality_levels:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8) -> i32,
    pub device_check_counter_info: unsafe extern "system" fn(Raw, *mut u8),
    pub device_check_counter: unsafe extern "system" fn(
        Raw,
        *mut u8,
        *mut u8,
        *mut u8,
        *const u8,
        *mut u8,
        *const u8,
        *mut u8,
        *const u8,
        *mut u8,
    ) -> i32,
    pub device_check_feature_support: unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub device_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub device_get_feature_level: unsafe extern "system" fn(Raw) -> i32,
    pub device_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub device_get_device_removed_reason: unsafe extern "system" fn(Raw) -> i32,
    pub device_get_immediate_context: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_set_exception_mode: unsafe extern "system" fn(Raw, u32) -> i32,
    pub device_get_exception_mode: unsafe extern "system" fn(Raw) -> u32,
}

// SAFETY: `DeviceTable` lays out `ID3D11Device` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Device"
)]
unsafe impl Interface for DeviceTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Device1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct Device1Table {
    pub unknown: UnknownTable,
    pub device_create_buffer: unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_1d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_2d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_3d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_shader_resource_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_unordered_access_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_input_layout:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, usize, *mut Raw) -> i32,
    pub device_create_vertex_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_geometry_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_geometry_shader_with_stream_output: unsafe extern "system" fn(
        Raw,
        *const u8,
        usize,
        *const u8,
        u32,
        *const u8,
        u32,
        u32,
        Raw,
        *mut Raw,
    ) -> i32,
    pub device_create_pixel_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_hull_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_domain_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_compute_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_class_linkage: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub device_create_blend_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_depth_stencil_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_rasterizer_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_sampler_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_query: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_predicate: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_counter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_deferred_context: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device_open_shared_resource:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub device_check_format_support: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub device_check_multisample_quality_levels:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8) -> i32,
    pub device_check_counter_info: unsafe extern "system" fn(Raw, *mut u8),
    pub device_check_counter: unsafe extern "system" fn(
        Raw,
        *mut u8,
        *mut u8,
        *mut u8,
        *const u8,
        *mut u8,
        *const u8,
        *mut u8,
        *const u8,
        *mut u8,
    ) -> i32,
    pub device_check_feature_support: unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub device_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub device_get_feature_level: unsafe extern "system" fn(Raw) -> i32,
    pub device_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub device_get_device_removed_reason: unsafe extern "system" fn(Raw) -> i32,
    pub device_get_immediate_context: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_set_exception_mode: unsafe extern "system" fn(Raw, u32) -> i32,
    pub device_get_exception_mode: unsafe extern "system" fn(Raw) -> u32,
    pub device1_get_immediate_context1: unsafe extern "system" fn(Raw, *mut Raw),
    pub device1_create_deferred_context1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device1_create_blend_state1: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device1_create_rasterizer_state1:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device1_create_device_context_state: unsafe extern "system" fn(
        Raw,
        u32,
        *const u8,
        u32,
        u32,
        *const u8,
        *mut u8,
        *mut Raw,
    ) -> i32,
    pub device1_open_shared_resource1:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub device1_open_shared_resource_by_name:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, *mut Raw) -> i32,
}

// SAFETY: `Device1Table` lays out `ID3D11Device1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Device1"
)]
unsafe impl Interface for Device1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Device2`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct Device2Table {
    pub unknown: UnknownTable,
    pub device_create_buffer: unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_1d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_2d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_3d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_shader_resource_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_unordered_access_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_input_layout:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, usize, *mut Raw) -> i32,
    pub device_create_vertex_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_geometry_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_geometry_shader_with_stream_output: unsafe extern "system" fn(
        Raw,
        *const u8,
        usize,
        *const u8,
        u32,
        *const u8,
        u32,
        u32,
        Raw,
        *mut Raw,
    ) -> i32,
    pub device_create_pixel_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_hull_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_domain_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_compute_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_class_linkage: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub device_create_blend_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_depth_stencil_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_rasterizer_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_sampler_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_query: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_predicate: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_counter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_deferred_context: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device_open_shared_resource:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub device_check_format_support: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub device_check_multisample_quality_levels:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8) -> i32,
    pub device_check_counter_info: unsafe extern "system" fn(Raw, *mut u8),
    pub device_check_counter: unsafe extern "system" fn(
        Raw,
        *mut u8,
        *mut u8,
        *mut u8,
        *const u8,
        *mut u8,
        *const u8,
        *mut u8,
        *const u8,
        *mut u8,
    ) -> i32,
    pub device_check_feature_support: unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub device_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub device_get_feature_level: unsafe extern "system" fn(Raw) -> i32,
    pub device_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub device_get_device_removed_reason: unsafe extern "system" fn(Raw) -> i32,
    pub device_get_immediate_context: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_set_exception_mode: unsafe extern "system" fn(Raw, u32) -> i32,
    pub device_get_exception_mode: unsafe extern "system" fn(Raw) -> u32,
    pub device1_get_immediate_context1: unsafe extern "system" fn(Raw, *mut Raw),
    pub device1_create_deferred_context1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device1_create_blend_state1: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device1_create_rasterizer_state1:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device1_create_device_context_state: unsafe extern "system" fn(
        Raw,
        u32,
        *const u8,
        u32,
        u32,
        *const u8,
        *mut u8,
        *mut Raw,
    ) -> i32,
    pub device1_open_shared_resource1:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub device1_open_shared_resource_by_name:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, *mut Raw) -> i32,
    pub device2_get_immediate_context2: unsafe extern "system" fn(Raw, *mut Raw),
    pub device2_create_deferred_context2: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device2_get_resource_tiling:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, *mut u8, *mut u8, u32, *mut u8),
    pub device2_check_multisample_quality_levels1:
        unsafe extern "system" fn(Raw, i32, u32, u32, *mut u8) -> i32,
}

// SAFETY: `Device2Table` lays out `ID3D11Device2` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Device2"
)]
unsafe impl Interface for Device2Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Device3`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct Device3Table {
    pub unknown: UnknownTable,
    pub device_create_buffer: unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_1d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_2d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_3d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_shader_resource_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_unordered_access_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_input_layout:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, usize, *mut Raw) -> i32,
    pub device_create_vertex_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_geometry_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_geometry_shader_with_stream_output: unsafe extern "system" fn(
        Raw,
        *const u8,
        usize,
        *const u8,
        u32,
        *const u8,
        u32,
        u32,
        Raw,
        *mut Raw,
    ) -> i32,
    pub device_create_pixel_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_hull_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_domain_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_compute_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_class_linkage: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub device_create_blend_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_depth_stencil_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_rasterizer_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_sampler_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_query: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_predicate: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_counter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_deferred_context: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device_open_shared_resource:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub device_check_format_support: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub device_check_multisample_quality_levels:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8) -> i32,
    pub device_check_counter_info: unsafe extern "system" fn(Raw, *mut u8),
    pub device_check_counter: unsafe extern "system" fn(
        Raw,
        *mut u8,
        *mut u8,
        *mut u8,
        *const u8,
        *mut u8,
        *const u8,
        *mut u8,
        *const u8,
        *mut u8,
    ) -> i32,
    pub device_check_feature_support: unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub device_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub device_get_feature_level: unsafe extern "system" fn(Raw) -> i32,
    pub device_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub device_get_device_removed_reason: unsafe extern "system" fn(Raw) -> i32,
    pub device_get_immediate_context: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_set_exception_mode: unsafe extern "system" fn(Raw, u32) -> i32,
    pub device_get_exception_mode: unsafe extern "system" fn(Raw) -> u32,
    pub device1_get_immediate_context1: unsafe extern "system" fn(Raw, *mut Raw),
    pub device1_create_deferred_context1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device1_create_blend_state1: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device1_create_rasterizer_state1:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device1_create_device_context_state: unsafe extern "system" fn(
        Raw,
        u32,
        *const u8,
        u32,
        u32,
        *const u8,
        *mut u8,
        *mut Raw,
    ) -> i32,
    pub device1_open_shared_resource1:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub device1_open_shared_resource_by_name:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, *mut Raw) -> i32,
    pub device2_get_immediate_context2: unsafe extern "system" fn(Raw, *mut Raw),
    pub device2_create_deferred_context2: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device2_get_resource_tiling:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, *mut u8, *mut u8, u32, *mut u8),
    pub device2_check_multisample_quality_levels1:
        unsafe extern "system" fn(Raw, i32, u32, u32, *mut u8) -> i32,
    pub device3_create_texture_2d1:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device3_create_texture_3d1:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device3_create_rasterizer_state2:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device3_create_shader_resource_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device3_create_unordered_access_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device3_create_render_target_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device3_create_query1: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device3_get_immediate_context3: unsafe extern "system" fn(Raw, *mut Raw),
    pub device3_create_deferred_context3: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device3_write_to_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, u32, u32),
    pub device3_read_from_subresource:
        unsafe extern "system" fn(Raw, *mut u8, u32, u32, Raw, u32, *mut u8),
}

// SAFETY: `Device3Table` lays out `ID3D11Device3` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Device3"
)]
unsafe impl Interface for Device3Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Device4`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct Device4Table {
    pub unknown: UnknownTable,
    pub device_create_buffer: unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_1d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_2d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_3d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_shader_resource_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_unordered_access_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_input_layout:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, usize, *mut Raw) -> i32,
    pub device_create_vertex_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_geometry_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_geometry_shader_with_stream_output: unsafe extern "system" fn(
        Raw,
        *const u8,
        usize,
        *const u8,
        u32,
        *const u8,
        u32,
        u32,
        Raw,
        *mut Raw,
    ) -> i32,
    pub device_create_pixel_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_hull_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_domain_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_compute_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_class_linkage: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub device_create_blend_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_depth_stencil_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_rasterizer_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_sampler_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_query: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_predicate: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_counter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_deferred_context: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device_open_shared_resource:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub device_check_format_support: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub device_check_multisample_quality_levels:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8) -> i32,
    pub device_check_counter_info: unsafe extern "system" fn(Raw, *mut u8),
    pub device_check_counter: unsafe extern "system" fn(
        Raw,
        *mut u8,
        *mut u8,
        *mut u8,
        *const u8,
        *mut u8,
        *const u8,
        *mut u8,
        *const u8,
        *mut u8,
    ) -> i32,
    pub device_check_feature_support: unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub device_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub device_get_feature_level: unsafe extern "system" fn(Raw) -> i32,
    pub device_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub device_get_device_removed_reason: unsafe extern "system" fn(Raw) -> i32,
    pub device_get_immediate_context: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_set_exception_mode: unsafe extern "system" fn(Raw, u32) -> i32,
    pub device_get_exception_mode: unsafe extern "system" fn(Raw) -> u32,
    pub device1_get_immediate_context1: unsafe extern "system" fn(Raw, *mut Raw),
    pub device1_create_deferred_context1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device1_create_blend_state1: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device1_create_rasterizer_state1:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device1_create_device_context_state: unsafe extern "system" fn(
        Raw,
        u32,
        *const u8,
        u32,
        u32,
        *const u8,
        *mut u8,
        *mut Raw,
    ) -> i32,
    pub device1_open_shared_resource1:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub device1_open_shared_resource_by_name:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, *mut Raw) -> i32,
    pub device2_get_immediate_context2: unsafe extern "system" fn(Raw, *mut Raw),
    pub device2_create_deferred_context2: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device2_get_resource_tiling:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, *mut u8, *mut u8, u32, *mut u8),
    pub device2_check_multisample_quality_levels1:
        unsafe extern "system" fn(Raw, i32, u32, u32, *mut u8) -> i32,
    pub device3_create_texture_2d1:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device3_create_texture_3d1:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device3_create_rasterizer_state2:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device3_create_shader_resource_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device3_create_unordered_access_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device3_create_render_target_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device3_create_query1: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device3_get_immediate_context3: unsafe extern "system" fn(Raw, *mut Raw),
    pub device3_create_deferred_context3: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device3_write_to_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, u32, u32),
    pub device3_read_from_subresource:
        unsafe extern "system" fn(Raw, *mut u8, u32, u32, Raw, u32, *mut u8),
    pub device4_register_device_removed_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub device4_unregister_device_removed: unsafe extern "system" fn(Raw, u32),
}

// SAFETY: `Device4Table` lays out `ID3D11Device4` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Device4"
)]
unsafe impl Interface for Device4Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Device5`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct Device5Table {
    pub unknown: UnknownTable,
    pub device_create_buffer: unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_1d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_2d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_texture_3d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub device_create_shader_resource_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_unordered_access_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device_create_input_layout:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, usize, *mut Raw) -> i32,
    pub device_create_vertex_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_geometry_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_geometry_shader_with_stream_output: unsafe extern "system" fn(
        Raw,
        *const u8,
        usize,
        *const u8,
        u32,
        *const u8,
        u32,
        u32,
        Raw,
        *mut Raw,
    ) -> i32,
    pub device_create_pixel_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_hull_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_domain_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_compute_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub device_create_class_linkage: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub device_create_blend_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_depth_stencil_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_rasterizer_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_sampler_state: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_query: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_predicate: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_counter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_create_deferred_context: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device_open_shared_resource:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub device_check_format_support: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub device_check_multisample_quality_levels:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8) -> i32,
    pub device_check_counter_info: unsafe extern "system" fn(Raw, *mut u8),
    pub device_check_counter: unsafe extern "system" fn(
        Raw,
        *mut u8,
        *mut u8,
        *mut u8,
        *const u8,
        *mut u8,
        *const u8,
        *mut u8,
        *const u8,
        *mut u8,
    ) -> i32,
    pub device_check_feature_support: unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub device_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub device_get_feature_level: unsafe extern "system" fn(Raw) -> i32,
    pub device_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub device_get_device_removed_reason: unsafe extern "system" fn(Raw) -> i32,
    pub device_get_immediate_context: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_set_exception_mode: unsafe extern "system" fn(Raw, u32) -> i32,
    pub device_get_exception_mode: unsafe extern "system" fn(Raw) -> u32,
    pub device1_get_immediate_context1: unsafe extern "system" fn(Raw, *mut Raw),
    pub device1_create_deferred_context1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device1_create_blend_state1: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device1_create_rasterizer_state1:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device1_create_device_context_state: unsafe extern "system" fn(
        Raw,
        u32,
        *const u8,
        u32,
        u32,
        *const u8,
        *mut u8,
        *mut Raw,
    ) -> i32,
    pub device1_open_shared_resource1:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub device1_open_shared_resource_by_name:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, *mut Raw) -> i32,
    pub device2_get_immediate_context2: unsafe extern "system" fn(Raw, *mut Raw),
    pub device2_create_deferred_context2: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device2_get_resource_tiling:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, *mut u8, *mut u8, u32, *mut u8),
    pub device2_check_multisample_quality_levels1:
        unsafe extern "system" fn(Raw, i32, u32, u32, *mut u8) -> i32,
    pub device3_create_texture_2d1:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device3_create_texture_3d1:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device3_create_rasterizer_state2:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device3_create_shader_resource_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device3_create_unordered_access_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device3_create_render_target_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub device3_create_query1: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device3_get_immediate_context3: unsafe extern "system" fn(Raw, *mut Raw),
    pub device3_create_deferred_context3: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub device3_write_to_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, u32, u32),
    pub device3_read_from_subresource:
        unsafe extern "system" fn(Raw, *mut u8, u32, u32, Raw, u32, *mut u8),
    pub device4_register_device_removed_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub device4_unregister_device_removed: unsafe extern "system" fn(Raw, u32),
    pub device5_open_shared_fence:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub device5_create_fence: unsafe extern "system" fn(Raw, u64, i32, *const u8, *mut Raw) -> i32,
}

// SAFETY: `Device5Table` lays out `ID3D11Device5` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Device5"
)]
unsafe impl Interface for Device5Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11DeviceChild`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct DeviceChildTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
}

// SAFETY: `DeviceChildTable` lays out `ID3D11DeviceChild` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11DeviceChild"
)]
unsafe impl Interface for DeviceChildTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11DeviceContext`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct DeviceContextTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub device_context_vs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ps_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ps_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_ps_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_vs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_draw_indexed: unsafe extern "system" fn(Raw, u32, u32, i32),
    pub device_context_draw: unsafe extern "system" fn(Raw, u32, u32),
    pub device_context_map: unsafe extern "system" fn(Raw, Raw, u32, i32, u32, *mut u8) -> i32,
    pub device_context_unmap: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_ps_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ia_set_input_layout: unsafe extern "system" fn(Raw, Raw),
    pub device_context_ia_set_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context_ia_set_index_buffer: unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub device_context_draw_indexed_instanced:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32),
    pub device_context_draw_instanced: unsafe extern "system" fn(Raw, u32, u32, u32, u32),
    pub device_context_gs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_gs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_ia_set_primitive_topology: unsafe extern "system" fn(Raw, i32),
    pub device_context_vs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_vs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_begin: unsafe extern "system" fn(Raw, Raw),
    pub device_context_end: unsafe extern "system" fn(Raw, Raw),
    pub device_context_get_data: unsafe extern "system" fn(Raw, Raw, *mut u8, u32, u32) -> i32,
    pub device_context_set_predication: unsafe extern "system" fn(Raw, Raw, i32),
    pub device_context_gs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_gs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_om_set_render_targets: unsafe extern "system" fn(Raw, u32, *const Raw, Raw),
    pub device_context_om_set_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *const Raw, Raw, u32, u32, *const Raw, *const u8),
    pub device_context_om_set_blend_state: unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub device_context_om_set_depth_stencil_state: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_so_set_targets: unsafe extern "system" fn(Raw, u32, *const Raw, *const u8),
    pub device_context_draw_auto: unsafe extern "system" fn(Raw),
    pub device_context_draw_indexed_instanced_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_draw_instanced_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_dispatch: unsafe extern "system" fn(Raw, u32, u32, u32),
    pub device_context_dispatch_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_rs_set_state: unsafe extern "system" fn(Raw, Raw),
    pub device_context_rs_set_viewports: unsafe extern "system" fn(Raw, u32, *const u8),
    pub device_context_rs_set_scissor_rects: unsafe extern "system" fn(Raw, u32, *const u8),
    pub device_context_copy_subresource_region:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8),
    pub device_context_copy_resource: unsafe extern "system" fn(Raw, Raw, Raw),
    pub device_context_update_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32),
    pub device_context_copy_structure_count: unsafe extern "system" fn(Raw, Raw, u32, Raw),
    pub device_context_clear_render_target_view: unsafe extern "system" fn(Raw, Raw, *const u8),
    pub device_context_clear_unordered_access_view_uint:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub device_context_clear_unordered_access_view_float:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub device_context_clear_depth_stencil_view: unsafe extern "system" fn(Raw, Raw, u32, f32, u8),
    pub device_context_generate_mips: unsafe extern "system" fn(Raw, Raw),
    pub device_context_set_resource_min_lod: unsafe extern "system" fn(Raw, Raw, f32),
    pub device_context_get_resource_min_lod: unsafe extern "system" fn(Raw, Raw) -> f32,
    pub device_context_resolve_subresource: unsafe extern "system" fn(Raw, Raw, u32, Raw, u32, i32),
    pub device_context_execute_command_list: unsafe extern "system" fn(Raw, Raw, i32),
    pub device_context_hs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_hs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_hs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_hs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ds_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ds_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_ds_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ds_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_cs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_cs_set_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8),
    pub device_context_cs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_cs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_cs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_vs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ps_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ps_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ps_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_vs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ps_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ia_get_input_layout: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_context_ia_get_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context_ia_get_index_buffer:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub device_context_gs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_gs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ia_get_primitive_topology: unsafe extern "system" fn(Raw, *mut u8),
    pub device_context_vs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_vs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_get_predication: unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub device_context_gs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_gs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_om_get_render_targets:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw),
    pub device_context_om_get_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw, u32, u32, *mut Raw),
    pub device_context_om_get_blend_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub device_context_om_get_depth_stencil_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub device_context_so_get_targets: unsafe extern "system" fn(Raw, u32, *mut Raw),
    pub device_context_rs_get_state: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_context_rs_get_viewports: unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub device_context_rs_get_scissor_rects: unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub device_context_hs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_hs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_hs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_hs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ds_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ds_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ds_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ds_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_cs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_clear_state: unsafe extern "system" fn(Raw),
    pub device_context_flush: unsafe extern "system" fn(Raw),
    pub device_context_get_type: unsafe extern "system" fn(Raw) -> i32,
    pub device_context_get_context_flags: unsafe extern "system" fn(Raw) -> u32,
    pub device_context_finish_command_list: unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
}

// SAFETY: `DeviceContextTable` lays out `ID3D11DeviceContext` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11DeviceContext"
)]
unsafe impl Interface for DeviceContextTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11DeviceContext1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct DeviceContext1Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub device_context_vs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ps_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ps_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_ps_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_vs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_draw_indexed: unsafe extern "system" fn(Raw, u32, u32, i32),
    pub device_context_draw: unsafe extern "system" fn(Raw, u32, u32),
    pub device_context_map: unsafe extern "system" fn(Raw, Raw, u32, i32, u32, *mut u8) -> i32,
    pub device_context_unmap: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_ps_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ia_set_input_layout: unsafe extern "system" fn(Raw, Raw),
    pub device_context_ia_set_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context_ia_set_index_buffer: unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub device_context_draw_indexed_instanced:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32),
    pub device_context_draw_instanced: unsafe extern "system" fn(Raw, u32, u32, u32, u32),
    pub device_context_gs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_gs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_ia_set_primitive_topology: unsafe extern "system" fn(Raw, i32),
    pub device_context_vs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_vs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_begin: unsafe extern "system" fn(Raw, Raw),
    pub device_context_end: unsafe extern "system" fn(Raw, Raw),
    pub device_context_get_data: unsafe extern "system" fn(Raw, Raw, *mut u8, u32, u32) -> i32,
    pub device_context_set_predication: unsafe extern "system" fn(Raw, Raw, i32),
    pub device_context_gs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_gs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_om_set_render_targets: unsafe extern "system" fn(Raw, u32, *const Raw, Raw),
    pub device_context_om_set_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *const Raw, Raw, u32, u32, *const Raw, *const u8),
    pub device_context_om_set_blend_state: unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub device_context_om_set_depth_stencil_state: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_so_set_targets: unsafe extern "system" fn(Raw, u32, *const Raw, *const u8),
    pub device_context_draw_auto: unsafe extern "system" fn(Raw),
    pub device_context_draw_indexed_instanced_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_draw_instanced_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_dispatch: unsafe extern "system" fn(Raw, u32, u32, u32),
    pub device_context_dispatch_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_rs_set_state: unsafe extern "system" fn(Raw, Raw),
    pub device_context_rs_set_viewports: unsafe extern "system" fn(Raw, u32, *const u8),
    pub device_context_rs_set_scissor_rects: unsafe extern "system" fn(Raw, u32, *const u8),
    pub device_context_copy_subresource_region:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8),
    pub device_context_copy_resource: unsafe extern "system" fn(Raw, Raw, Raw),
    pub device_context_update_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32),
    pub device_context_copy_structure_count: unsafe extern "system" fn(Raw, Raw, u32, Raw),
    pub device_context_clear_render_target_view: unsafe extern "system" fn(Raw, Raw, *const u8),
    pub device_context_clear_unordered_access_view_uint:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub device_context_clear_unordered_access_view_float:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub device_context_clear_depth_stencil_view: unsafe extern "system" fn(Raw, Raw, u32, f32, u8),
    pub device_context_generate_mips: unsafe extern "system" fn(Raw, Raw),
    pub device_context_set_resource_min_lod: unsafe extern "system" fn(Raw, Raw, f32),
    pub device_context_get_resource_min_lod: unsafe extern "system" fn(Raw, Raw) -> f32,
    pub device_context_resolve_subresource: unsafe extern "system" fn(Raw, Raw, u32, Raw, u32, i32),
    pub device_context_execute_command_list: unsafe extern "system" fn(Raw, Raw, i32),
    pub device_context_hs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_hs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_hs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_hs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ds_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ds_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_ds_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ds_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_cs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_cs_set_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8),
    pub device_context_cs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_cs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_cs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_vs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ps_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ps_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ps_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_vs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ps_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ia_get_input_layout: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_context_ia_get_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context_ia_get_index_buffer:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub device_context_gs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_gs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ia_get_primitive_topology: unsafe extern "system" fn(Raw, *mut u8),
    pub device_context_vs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_vs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_get_predication: unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub device_context_gs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_gs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_om_get_render_targets:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw),
    pub device_context_om_get_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw, u32, u32, *mut Raw),
    pub device_context_om_get_blend_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub device_context_om_get_depth_stencil_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub device_context_so_get_targets: unsafe extern "system" fn(Raw, u32, *mut Raw),
    pub device_context_rs_get_state: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_context_rs_get_viewports: unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub device_context_rs_get_scissor_rects: unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub device_context_hs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_hs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_hs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_hs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ds_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ds_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ds_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ds_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_cs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_clear_state: unsafe extern "system" fn(Raw),
    pub device_context_flush: unsafe extern "system" fn(Raw),
    pub device_context_get_type: unsafe extern "system" fn(Raw) -> i32,
    pub device_context_get_context_flags: unsafe extern "system" fn(Raw) -> u32,
    pub device_context_finish_command_list: unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
    pub device_context1_copy_subresource_region1:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8, u32),
    pub device_context1_update_subresource1:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32, u32),
    pub device_context1_discard_resource: unsafe extern "system" fn(Raw, Raw),
    pub device_context1_discard_view: unsafe extern "system" fn(Raw, Raw),
    pub device_context1_vs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_hs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_ds_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_gs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_ps_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_cs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_vs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_hs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_ds_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_gs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_ps_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_cs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_swap_device_context_state: unsafe extern "system" fn(Raw, Raw, *mut Raw),
    pub device_context1_clear_view: unsafe extern "system" fn(Raw, Raw, *const u8, *const u8, u32),
    pub device_context1_discard_view1: unsafe extern "system" fn(Raw, Raw, *const u8, u32),
}

// SAFETY: `DeviceContext1Table` lays out `ID3D11DeviceContext1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11DeviceContext1"
)]
unsafe impl Interface for DeviceContext1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11DeviceContext2`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct DeviceContext2Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub device_context_vs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ps_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ps_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_ps_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_vs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_draw_indexed: unsafe extern "system" fn(Raw, u32, u32, i32),
    pub device_context_draw: unsafe extern "system" fn(Raw, u32, u32),
    pub device_context_map: unsafe extern "system" fn(Raw, Raw, u32, i32, u32, *mut u8) -> i32,
    pub device_context_unmap: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_ps_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ia_set_input_layout: unsafe extern "system" fn(Raw, Raw),
    pub device_context_ia_set_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context_ia_set_index_buffer: unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub device_context_draw_indexed_instanced:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32),
    pub device_context_draw_instanced: unsafe extern "system" fn(Raw, u32, u32, u32, u32),
    pub device_context_gs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_gs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_ia_set_primitive_topology: unsafe extern "system" fn(Raw, i32),
    pub device_context_vs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_vs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_begin: unsafe extern "system" fn(Raw, Raw),
    pub device_context_end: unsafe extern "system" fn(Raw, Raw),
    pub device_context_get_data: unsafe extern "system" fn(Raw, Raw, *mut u8, u32, u32) -> i32,
    pub device_context_set_predication: unsafe extern "system" fn(Raw, Raw, i32),
    pub device_context_gs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_gs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_om_set_render_targets: unsafe extern "system" fn(Raw, u32, *const Raw, Raw),
    pub device_context_om_set_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *const Raw, Raw, u32, u32, *const Raw, *const u8),
    pub device_context_om_set_blend_state: unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub device_context_om_set_depth_stencil_state: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_so_set_targets: unsafe extern "system" fn(Raw, u32, *const Raw, *const u8),
    pub device_context_draw_auto: unsafe extern "system" fn(Raw),
    pub device_context_draw_indexed_instanced_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_draw_instanced_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_dispatch: unsafe extern "system" fn(Raw, u32, u32, u32),
    pub device_context_dispatch_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_rs_set_state: unsafe extern "system" fn(Raw, Raw),
    pub device_context_rs_set_viewports: unsafe extern "system" fn(Raw, u32, *const u8),
    pub device_context_rs_set_scissor_rects: unsafe extern "system" fn(Raw, u32, *const u8),
    pub device_context_copy_subresource_region:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8),
    pub device_context_copy_resource: unsafe extern "system" fn(Raw, Raw, Raw),
    pub device_context_update_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32),
    pub device_context_copy_structure_count: unsafe extern "system" fn(Raw, Raw, u32, Raw),
    pub device_context_clear_render_target_view: unsafe extern "system" fn(Raw, Raw, *const u8),
    pub device_context_clear_unordered_access_view_uint:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub device_context_clear_unordered_access_view_float:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub device_context_clear_depth_stencil_view: unsafe extern "system" fn(Raw, Raw, u32, f32, u8),
    pub device_context_generate_mips: unsafe extern "system" fn(Raw, Raw),
    pub device_context_set_resource_min_lod: unsafe extern "system" fn(Raw, Raw, f32),
    pub device_context_get_resource_min_lod: unsafe extern "system" fn(Raw, Raw) -> f32,
    pub device_context_resolve_subresource: unsafe extern "system" fn(Raw, Raw, u32, Raw, u32, i32),
    pub device_context_execute_command_list: unsafe extern "system" fn(Raw, Raw, i32),
    pub device_context_hs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_hs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_hs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_hs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ds_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ds_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_ds_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ds_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_cs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_cs_set_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8),
    pub device_context_cs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_cs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_cs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_vs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ps_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ps_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ps_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_vs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ps_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ia_get_input_layout: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_context_ia_get_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context_ia_get_index_buffer:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub device_context_gs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_gs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ia_get_primitive_topology: unsafe extern "system" fn(Raw, *mut u8),
    pub device_context_vs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_vs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_get_predication: unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub device_context_gs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_gs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_om_get_render_targets:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw),
    pub device_context_om_get_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw, u32, u32, *mut Raw),
    pub device_context_om_get_blend_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub device_context_om_get_depth_stencil_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub device_context_so_get_targets: unsafe extern "system" fn(Raw, u32, *mut Raw),
    pub device_context_rs_get_state: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_context_rs_get_viewports: unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub device_context_rs_get_scissor_rects: unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub device_context_hs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_hs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_hs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_hs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ds_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ds_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ds_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ds_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_cs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_clear_state: unsafe extern "system" fn(Raw),
    pub device_context_flush: unsafe extern "system" fn(Raw),
    pub device_context_get_type: unsafe extern "system" fn(Raw) -> i32,
    pub device_context_get_context_flags: unsafe extern "system" fn(Raw) -> u32,
    pub device_context_finish_command_list: unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
    pub device_context1_copy_subresource_region1:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8, u32),
    pub device_context1_update_subresource1:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32, u32),
    pub device_context1_discard_resource: unsafe extern "system" fn(Raw, Raw),
    pub device_context1_discard_view: unsafe extern "system" fn(Raw, Raw),
    pub device_context1_vs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_hs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_ds_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_gs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_ps_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_cs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_vs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_hs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_ds_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_gs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_ps_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_cs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_swap_device_context_state: unsafe extern "system" fn(Raw, Raw, *mut Raw),
    pub device_context1_clear_view: unsafe extern "system" fn(Raw, Raw, *const u8, *const u8, u32),
    pub device_context1_discard_view1: unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub device_context2_update_tile_mappings: unsafe extern "system" fn(
        Raw,
        Raw,
        u32,
        *const u8,
        *const u8,
        Raw,
        u32,
        *const u8,
        *const u8,
        *const u8,
        u32,
    ) -> i32,
    pub device_context2_copy_tile_mappings:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *const u8, *const u8, u32) -> i32,
    pub device_context2_copy_tiles:
        unsafe extern "system" fn(Raw, Raw, *const u8, *const u8, Raw, u64, u32),
    pub device_context2_update_tiles:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, *mut u8, u32),
    pub device_context2_resize_tile_pool: unsafe extern "system" fn(Raw, Raw, u64) -> i32,
    pub device_context2_tiled_resource_barrier: unsafe extern "system" fn(Raw, Raw, Raw),
    pub device_context2_is_annotation_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub device_context2_set_marker_int: unsafe extern "system" fn(Raw, *const u8, i32),
    pub device_context2_begin_event_int: unsafe extern "system" fn(Raw, *const u8, i32),
    pub device_context2_end_event: unsafe extern "system" fn(Raw),
}

// SAFETY: `DeviceContext2Table` lays out `ID3D11DeviceContext2` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11DeviceContext2"
)]
unsafe impl Interface for DeviceContext2Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11DeviceContext3`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct DeviceContext3Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub device_context_vs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ps_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ps_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_ps_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_vs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_draw_indexed: unsafe extern "system" fn(Raw, u32, u32, i32),
    pub device_context_draw: unsafe extern "system" fn(Raw, u32, u32),
    pub device_context_map: unsafe extern "system" fn(Raw, Raw, u32, i32, u32, *mut u8) -> i32,
    pub device_context_unmap: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_ps_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ia_set_input_layout: unsafe extern "system" fn(Raw, Raw),
    pub device_context_ia_set_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context_ia_set_index_buffer: unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub device_context_draw_indexed_instanced:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32),
    pub device_context_draw_instanced: unsafe extern "system" fn(Raw, u32, u32, u32, u32),
    pub device_context_gs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_gs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_ia_set_primitive_topology: unsafe extern "system" fn(Raw, i32),
    pub device_context_vs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_vs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_begin: unsafe extern "system" fn(Raw, Raw),
    pub device_context_end: unsafe extern "system" fn(Raw, Raw),
    pub device_context_get_data: unsafe extern "system" fn(Raw, Raw, *mut u8, u32, u32) -> i32,
    pub device_context_set_predication: unsafe extern "system" fn(Raw, Raw, i32),
    pub device_context_gs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_gs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_om_set_render_targets: unsafe extern "system" fn(Raw, u32, *const Raw, Raw),
    pub device_context_om_set_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *const Raw, Raw, u32, u32, *const Raw, *const u8),
    pub device_context_om_set_blend_state: unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub device_context_om_set_depth_stencil_state: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_so_set_targets: unsafe extern "system" fn(Raw, u32, *const Raw, *const u8),
    pub device_context_draw_auto: unsafe extern "system" fn(Raw),
    pub device_context_draw_indexed_instanced_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_draw_instanced_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_dispatch: unsafe extern "system" fn(Raw, u32, u32, u32),
    pub device_context_dispatch_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_rs_set_state: unsafe extern "system" fn(Raw, Raw),
    pub device_context_rs_set_viewports: unsafe extern "system" fn(Raw, u32, *const u8),
    pub device_context_rs_set_scissor_rects: unsafe extern "system" fn(Raw, u32, *const u8),
    pub device_context_copy_subresource_region:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8),
    pub device_context_copy_resource: unsafe extern "system" fn(Raw, Raw, Raw),
    pub device_context_update_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32),
    pub device_context_copy_structure_count: unsafe extern "system" fn(Raw, Raw, u32, Raw),
    pub device_context_clear_render_target_view: unsafe extern "system" fn(Raw, Raw, *const u8),
    pub device_context_clear_unordered_access_view_uint:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub device_context_clear_unordered_access_view_float:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub device_context_clear_depth_stencil_view: unsafe extern "system" fn(Raw, Raw, u32, f32, u8),
    pub device_context_generate_mips: unsafe extern "system" fn(Raw, Raw),
    pub device_context_set_resource_min_lod: unsafe extern "system" fn(Raw, Raw, f32),
    pub device_context_get_resource_min_lod: unsafe extern "system" fn(Raw, Raw) -> f32,
    pub device_context_resolve_subresource: unsafe extern "system" fn(Raw, Raw, u32, Raw, u32, i32),
    pub device_context_execute_command_list: unsafe extern "system" fn(Raw, Raw, i32),
    pub device_context_hs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_hs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_hs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_hs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ds_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ds_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_ds_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ds_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_cs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_cs_set_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8),
    pub device_context_cs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_cs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_cs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_vs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ps_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ps_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ps_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_vs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ps_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ia_get_input_layout: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_context_ia_get_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context_ia_get_index_buffer:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub device_context_gs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_gs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ia_get_primitive_topology: unsafe extern "system" fn(Raw, *mut u8),
    pub device_context_vs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_vs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_get_predication: unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub device_context_gs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_gs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_om_get_render_targets:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw),
    pub device_context_om_get_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw, u32, u32, *mut Raw),
    pub device_context_om_get_blend_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub device_context_om_get_depth_stencil_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub device_context_so_get_targets: unsafe extern "system" fn(Raw, u32, *mut Raw),
    pub device_context_rs_get_state: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_context_rs_get_viewports: unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub device_context_rs_get_scissor_rects: unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub device_context_hs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_hs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_hs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_hs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ds_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ds_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ds_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ds_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_cs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_clear_state: unsafe extern "system" fn(Raw),
    pub device_context_flush: unsafe extern "system" fn(Raw),
    pub device_context_get_type: unsafe extern "system" fn(Raw) -> i32,
    pub device_context_get_context_flags: unsafe extern "system" fn(Raw) -> u32,
    pub device_context_finish_command_list: unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
    pub device_context1_copy_subresource_region1:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8, u32),
    pub device_context1_update_subresource1:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32, u32),
    pub device_context1_discard_resource: unsafe extern "system" fn(Raw, Raw),
    pub device_context1_discard_view: unsafe extern "system" fn(Raw, Raw),
    pub device_context1_vs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_hs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_ds_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_gs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_ps_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_cs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_vs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_hs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_ds_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_gs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_ps_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_cs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_swap_device_context_state: unsafe extern "system" fn(Raw, Raw, *mut Raw),
    pub device_context1_clear_view: unsafe extern "system" fn(Raw, Raw, *const u8, *const u8, u32),
    pub device_context1_discard_view1: unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub device_context2_update_tile_mappings: unsafe extern "system" fn(
        Raw,
        Raw,
        u32,
        *const u8,
        *const u8,
        Raw,
        u32,
        *const u8,
        *const u8,
        *const u8,
        u32,
    ) -> i32,
    pub device_context2_copy_tile_mappings:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *const u8, *const u8, u32) -> i32,
    pub device_context2_copy_tiles:
        unsafe extern "system" fn(Raw, Raw, *const u8, *const u8, Raw, u64, u32),
    pub device_context2_update_tiles:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, *mut u8, u32),
    pub device_context2_resize_tile_pool: unsafe extern "system" fn(Raw, Raw, u64) -> i32,
    pub device_context2_tiled_resource_barrier: unsafe extern "system" fn(Raw, Raw, Raw),
    pub device_context2_is_annotation_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub device_context2_set_marker_int: unsafe extern "system" fn(Raw, *const u8, i32),
    pub device_context2_begin_event_int: unsafe extern "system" fn(Raw, *const u8, i32),
    pub device_context2_end_event: unsafe extern "system" fn(Raw),
    pub device_context3_flush1: unsafe extern "system" fn(Raw, i32, usize),
    pub device_context3_set_hardware_protection_state: unsafe extern "system" fn(Raw, i32),
    pub device_context3_get_hardware_protection_state: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `DeviceContext3Table` lays out `ID3D11DeviceContext3` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11DeviceContext3"
)]
unsafe impl Interface for DeviceContext3Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11DeviceContext4`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct DeviceContext4Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub device_context_vs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ps_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ps_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_ps_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_vs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_draw_indexed: unsafe extern "system" fn(Raw, u32, u32, i32),
    pub device_context_draw: unsafe extern "system" fn(Raw, u32, u32),
    pub device_context_map: unsafe extern "system" fn(Raw, Raw, u32, i32, u32, *mut u8) -> i32,
    pub device_context_unmap: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_ps_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ia_set_input_layout: unsafe extern "system" fn(Raw, Raw),
    pub device_context_ia_set_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context_ia_set_index_buffer: unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub device_context_draw_indexed_instanced:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32),
    pub device_context_draw_instanced: unsafe extern "system" fn(Raw, u32, u32, u32, u32),
    pub device_context_gs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_gs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_ia_set_primitive_topology: unsafe extern "system" fn(Raw, i32),
    pub device_context_vs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_vs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_begin: unsafe extern "system" fn(Raw, Raw),
    pub device_context_end: unsafe extern "system" fn(Raw, Raw),
    pub device_context_get_data: unsafe extern "system" fn(Raw, Raw, *mut u8, u32, u32) -> i32,
    pub device_context_set_predication: unsafe extern "system" fn(Raw, Raw, i32),
    pub device_context_gs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_gs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_om_set_render_targets: unsafe extern "system" fn(Raw, u32, *const Raw, Raw),
    pub device_context_om_set_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *const Raw, Raw, u32, u32, *const Raw, *const u8),
    pub device_context_om_set_blend_state: unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub device_context_om_set_depth_stencil_state: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_so_set_targets: unsafe extern "system" fn(Raw, u32, *const Raw, *const u8),
    pub device_context_draw_auto: unsafe extern "system" fn(Raw),
    pub device_context_draw_indexed_instanced_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_draw_instanced_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_dispatch: unsafe extern "system" fn(Raw, u32, u32, u32),
    pub device_context_dispatch_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub device_context_rs_set_state: unsafe extern "system" fn(Raw, Raw),
    pub device_context_rs_set_viewports: unsafe extern "system" fn(Raw, u32, *const u8),
    pub device_context_rs_set_scissor_rects: unsafe extern "system" fn(Raw, u32, *const u8),
    pub device_context_copy_subresource_region:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8),
    pub device_context_copy_resource: unsafe extern "system" fn(Raw, Raw, Raw),
    pub device_context_update_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32),
    pub device_context_copy_structure_count: unsafe extern "system" fn(Raw, Raw, u32, Raw),
    pub device_context_clear_render_target_view: unsafe extern "system" fn(Raw, Raw, *const u8),
    pub device_context_clear_unordered_access_view_uint:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub device_context_clear_unordered_access_view_float:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub device_context_clear_depth_stencil_view: unsafe extern "system" fn(Raw, Raw, u32, f32, u8),
    pub device_context_generate_mips: unsafe extern "system" fn(Raw, Raw),
    pub device_context_set_resource_min_lod: unsafe extern "system" fn(Raw, Raw, f32),
    pub device_context_get_resource_min_lod: unsafe extern "system" fn(Raw, Raw) -> f32,
    pub device_context_resolve_subresource: unsafe extern "system" fn(Raw, Raw, u32, Raw, u32, i32),
    pub device_context_execute_command_list: unsafe extern "system" fn(Raw, Raw, i32),
    pub device_context_hs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_hs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_hs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_hs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ds_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ds_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_ds_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_ds_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_cs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_cs_set_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8),
    pub device_context_cs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub device_context_cs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_cs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub device_context_vs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ps_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ps_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ps_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_vs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ps_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ia_get_input_layout: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_context_ia_get_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context_ia_get_index_buffer:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub device_context_gs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_gs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ia_get_primitive_topology: unsafe extern "system" fn(Raw, *mut u8),
    pub device_context_vs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_vs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_get_predication: unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub device_context_gs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_gs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_om_get_render_targets:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw),
    pub device_context_om_get_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw, u32, u32, *mut Raw),
    pub device_context_om_get_blend_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub device_context_om_get_depth_stencil_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub device_context_so_get_targets: unsafe extern "system" fn(Raw, u32, *mut Raw),
    pub device_context_rs_get_state: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_context_rs_get_viewports: unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub device_context_rs_get_scissor_rects: unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub device_context_hs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_hs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_hs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_hs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ds_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ds_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_ds_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_ds_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_shader_resources: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_shader: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub device_context_cs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_cs_get_constant_buffers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub device_context_clear_state: unsafe extern "system" fn(Raw),
    pub device_context_flush: unsafe extern "system" fn(Raw),
    pub device_context_get_type: unsafe extern "system" fn(Raw) -> i32,
    pub device_context_get_context_flags: unsafe extern "system" fn(Raw) -> u32,
    pub device_context_finish_command_list: unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
    pub device_context1_copy_subresource_region1:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8, u32),
    pub device_context1_update_subresource1:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32, u32),
    pub device_context1_discard_resource: unsafe extern "system" fn(Raw, Raw),
    pub device_context1_discard_view: unsafe extern "system" fn(Raw, Raw),
    pub device_context1_vs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_hs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_ds_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_gs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_ps_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_cs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub device_context1_vs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_hs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_ds_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_gs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_ps_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_cs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub device_context1_swap_device_context_state: unsafe extern "system" fn(Raw, Raw, *mut Raw),
    pub device_context1_clear_view: unsafe extern "system" fn(Raw, Raw, *const u8, *const u8, u32),
    pub device_context1_discard_view1: unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub device_context2_update_tile_mappings: unsafe extern "system" fn(
        Raw,
        Raw,
        u32,
        *const u8,
        *const u8,
        Raw,
        u32,
        *const u8,
        *const u8,
        *const u8,
        u32,
    ) -> i32,
    pub device_context2_copy_tile_mappings:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *const u8, *const u8, u32) -> i32,
    pub device_context2_copy_tiles:
        unsafe extern "system" fn(Raw, Raw, *const u8, *const u8, Raw, u64, u32),
    pub device_context2_update_tiles:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, *mut u8, u32),
    pub device_context2_resize_tile_pool: unsafe extern "system" fn(Raw, Raw, u64) -> i32,
    pub device_context2_tiled_resource_barrier: unsafe extern "system" fn(Raw, Raw, Raw),
    pub device_context2_is_annotation_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub device_context2_set_marker_int: unsafe extern "system" fn(Raw, *const u8, i32),
    pub device_context2_begin_event_int: unsafe extern "system" fn(Raw, *const u8, i32),
    pub device_context2_end_event: unsafe extern "system" fn(Raw),
    pub device_context3_flush1: unsafe extern "system" fn(Raw, i32, usize),
    pub device_context3_set_hardware_protection_state: unsafe extern "system" fn(Raw, i32),
    pub device_context3_get_hardware_protection_state: unsafe extern "system" fn(Raw, *mut u8),
    pub device_context4_signal: unsafe extern "system" fn(Raw, Raw, u64) -> i32,
    pub device_context4_wait: unsafe extern "system" fn(Raw, Raw, u64) -> i32,
}

// SAFETY: `DeviceContext4Table` lays out `ID3D11DeviceContext4` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11DeviceContext4"
)]
unsafe impl Interface for DeviceContext4Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11DomainShader`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct DomainShaderTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
}

// SAFETY: `DomainShaderTable` lays out `ID3D11DomainShader` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11DomainShader"
)]
unsafe impl Interface for DomainShaderTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Fence`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct FenceTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub fence_create_shared_handle:
        unsafe extern "system" fn(Raw, *mut u8, u32, *const u8, *mut u8) -> i32,
    pub fence_get_completed_value: unsafe extern "system" fn(Raw) -> u64,
    pub fence_set_event_on_completion: unsafe extern "system" fn(Raw, u64, usize) -> i32,
}

// SAFETY: `FenceTable` lays out `ID3D11Fence` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Fence"
)]
unsafe impl Interface for FenceTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11GeometryShader`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct GeometryShaderTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
}

// SAFETY: `GeometryShaderTable` lays out `ID3D11GeometryShader` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11GeometryShader"
)]
unsafe impl Interface for GeometryShaderTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11HullShader`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct HullShaderTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
}

// SAFETY: `HullShaderTable` lays out `ID3D11HullShader` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11HullShader"
)]
unsafe impl Interface for HullShaderTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11InfoQueue`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct InfoQueueTable {
    pub unknown: UnknownTable,
    pub info_queue_set_message_count_limit: unsafe extern "system" fn(Raw, u64) -> i32,
    pub info_queue_clear_stored_messages: unsafe extern "system" fn(Raw),
    pub info_queue_get_message: unsafe extern "system" fn(Raw, u64, *mut u8, *mut u8) -> i32,
    pub info_queue_get_num_messages_allowed_by_storage_filter:
        unsafe extern "system" fn(Raw) -> u64,
    pub info_queue_get_num_messages_denied_by_storage_filter: unsafe extern "system" fn(Raw) -> u64,
    pub info_queue_get_num_stored_messages: unsafe extern "system" fn(Raw) -> u64,
    pub info_queue_get_num_stored_messages_allowed_by_retrieval_filter:
        unsafe extern "system" fn(Raw) -> u64,
    pub info_queue_get_num_messages_discarded_by_message_count_limit:
        unsafe extern "system" fn(Raw) -> u64,
    pub info_queue_get_message_count_limit: unsafe extern "system" fn(Raw) -> u64,
    pub info_queue_add_storage_filter_entries: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub info_queue_get_storage_filter: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub info_queue_clear_storage_filter: unsafe extern "system" fn(Raw),
    pub info_queue_push_empty_storage_filter: unsafe extern "system" fn(Raw) -> i32,
    pub info_queue_push_copy_of_storage_filter: unsafe extern "system" fn(Raw) -> i32,
    pub info_queue_push_storage_filter: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub info_queue_pop_storage_filter: unsafe extern "system" fn(Raw),
    pub info_queue_get_storage_filter_stack_size: unsafe extern "system" fn(Raw) -> u32,
    pub info_queue_add_retrieval_filter_entries: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub info_queue_get_retrieval_filter: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub info_queue_clear_retrieval_filter: unsafe extern "system" fn(Raw),
    pub info_queue_push_empty_retrieval_filter: unsafe extern "system" fn(Raw) -> i32,
    pub info_queue_push_copy_of_retrieval_filter: unsafe extern "system" fn(Raw) -> i32,
    pub info_queue_push_retrieval_filter: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub info_queue_pop_retrieval_filter: unsafe extern "system" fn(Raw),
    pub info_queue_get_retrieval_filter_stack_size: unsafe extern "system" fn(Raw) -> u32,
    pub info_queue_add_message: unsafe extern "system" fn(Raw, i32, i32, i32, *const u8) -> i32,
    pub info_queue_add_application_message: unsafe extern "system" fn(Raw, i32, *const u8) -> i32,
    pub info_queue_set_break_on_category: unsafe extern "system" fn(Raw, i32, i32) -> i32,
    pub info_queue_set_break_on_severity: unsafe extern "system" fn(Raw, i32, i32) -> i32,
    pub info_queue_set_break_on_id: unsafe extern "system" fn(Raw, i32, i32) -> i32,
    pub info_queue_get_break_on_category: unsafe extern "system" fn(Raw, i32) -> i32,
    pub info_queue_get_break_on_severity: unsafe extern "system" fn(Raw, i32) -> i32,
    pub info_queue_get_break_on_id: unsafe extern "system" fn(Raw, i32) -> i32,
    pub info_queue_set_mute_debug_output: unsafe extern "system" fn(Raw, i32),
    pub info_queue_get_mute_debug_output: unsafe extern "system" fn(Raw) -> i32,
}

// SAFETY: `InfoQueueTable` lays out `ID3D11InfoQueue` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11InfoQueue"
)]
unsafe impl Interface for InfoQueueTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11InputLayout`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct InputLayoutTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
}

// SAFETY: `InputLayoutTable` lays out `ID3D11InputLayout` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11InputLayout"
)]
unsafe impl Interface for InputLayoutTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Multithread`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct MultithreadTable {
    pub unknown: UnknownTable,
    pub multithread_enter: unsafe extern "system" fn(Raw),
    pub multithread_leave: unsafe extern "system" fn(Raw),
    pub multithread_set_multithread_protected: unsafe extern "system" fn(Raw, i32) -> i32,
    pub multithread_get_multithread_protected: unsafe extern "system" fn(Raw) -> i32,
}

// SAFETY: `MultithreadTable` lays out `ID3D11Multithread` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Multithread"
)]
unsafe impl Interface for MultithreadTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11PixelShader`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct PixelShaderTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
}

// SAFETY: `PixelShaderTable` lays out `ID3D11PixelShader` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11PixelShader"
)]
unsafe impl Interface for PixelShaderTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Predicate`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct PredicateTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub asynchronous_get_data_size: unsafe extern "system" fn(Raw) -> u32,
    pub query_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `PredicateTable` lays out `ID3D11Predicate` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Predicate"
)]
unsafe impl Interface for PredicateTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Query`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct QueryTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub asynchronous_get_data_size: unsafe extern "system" fn(Raw) -> u32,
    pub query_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `QueryTable` lays out `ID3D11Query` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Query"
)]
unsafe impl Interface for QueryTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Query1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct Query1Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub asynchronous_get_data_size: unsafe extern "system" fn(Raw) -> u32,
    pub query_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub query1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `Query1Table` lays out `ID3D11Query1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Query1"
)]
unsafe impl Interface for Query1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11RasterizerState`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct RasterizerStateTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub rasterizer_state_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `RasterizerStateTable` lays out `ID3D11RasterizerState` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11RasterizerState"
)]
unsafe impl Interface for RasterizerStateTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11RasterizerState1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct RasterizerState1Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub rasterizer_state_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub rasterizer_state1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `RasterizerState1Table` lays out `ID3D11RasterizerState1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11RasterizerState1"
)]
unsafe impl Interface for RasterizerState1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11RasterizerState2`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct RasterizerState2Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub rasterizer_state_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub rasterizer_state1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
    pub rasterizer_state2_get_desc2: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `RasterizerState2Table` lays out `ID3D11RasterizerState2` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11RasterizerState2"
)]
unsafe impl Interface for RasterizerState2Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11RefDefaultTrackingOptions`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct RefDefaultTrackingOptionsTable {
    pub unknown: UnknownTable,
    pub ref_default_tracking_options_set_tracking_options:
        unsafe extern "system" fn(Raw, u32, u32) -> i32,
}

// SAFETY: `RefDefaultTrackingOptionsTable` lays out `ID3D11RefDefaultTrackingOptions` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11RefDefaultTrackingOptions"
)]
unsafe impl Interface for RefDefaultTrackingOptionsTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11RefTrackingOptions`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct RefTrackingOptionsTable {
    pub unknown: UnknownTable,
    pub ref_tracking_options_set_tracking_options: unsafe extern "system" fn(Raw, u32) -> i32,
}

// SAFETY: `RefTrackingOptionsTable` lays out `ID3D11RefTrackingOptions` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11RefTrackingOptions"
)]
unsafe impl Interface for RefTrackingOptionsTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11RenderTargetView`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct RenderTargetViewTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub render_target_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `RenderTargetViewTable` lays out `ID3D11RenderTargetView` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11RenderTargetView"
)]
unsafe impl Interface for RenderTargetViewTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11RenderTargetView1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct RenderTargetView1Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub render_target_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub render_target_view1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `RenderTargetView1Table` lays out `ID3D11RenderTargetView1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11RenderTargetView1"
)]
unsafe impl Interface for RenderTargetView1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Resource`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct ResourceTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub resource_get_type: unsafe extern "system" fn(Raw, *mut u8),
    pub resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32),
    pub resource_get_eviction_priority: unsafe extern "system" fn(Raw) -> u32,
}

// SAFETY: `ResourceTable` lays out `ID3D11Resource` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Resource"
)]
unsafe impl Interface for ResourceTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11SamplerState`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct SamplerStateTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub sampler_state_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `SamplerStateTable` lays out `ID3D11SamplerState` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11SamplerState"
)]
unsafe impl Interface for SamplerStateTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11ShaderResourceView`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct ShaderResourceViewTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub shader_resource_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `ShaderResourceViewTable` lays out `ID3D11ShaderResourceView` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11ShaderResourceView"
)]
unsafe impl Interface for ShaderResourceViewTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11ShaderResourceView1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct ShaderResourceView1Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub shader_resource_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub shader_resource_view1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `ShaderResourceView1Table` lays out `ID3D11ShaderResourceView1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11ShaderResourceView1"
)]
unsafe impl Interface for ShaderResourceView1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11ShaderTrace`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct ShaderTraceTable {
    pub unknown: UnknownTable,
    pub shader_trace_trace_ready: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub shader_trace_reset_trace: unsafe extern "system" fn(Raw),
    pub shader_trace_get_trace_stats: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub shader_trace_ps_select_stamp: unsafe extern "system" fn(Raw, u32) -> i32,
    pub shader_trace_get_initial_register_contents:
        unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub shader_trace_get_step: unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub shader_trace_get_written_register:
        unsafe extern "system" fn(Raw, u32, u32, *mut u8, *mut u8) -> i32,
    pub shader_trace_get_read_register:
        unsafe extern "system" fn(Raw, u32, u32, *mut u8, *mut u8) -> i32,
}

// SAFETY: `ShaderTraceTable` lays out `ID3D11ShaderTrace` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11ShaderTrace"
)]
unsafe impl Interface for ShaderTraceTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11ShaderTraceFactory`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct ShaderTraceFactoryTable {
    pub unknown: UnknownTable,
    pub shader_trace_factory_create_shader_trace:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
}

// SAFETY: `ShaderTraceFactoryTable` lays out `ID3D11ShaderTraceFactory` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11ShaderTraceFactory"
)]
unsafe impl Interface for ShaderTraceFactoryTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11SwitchToRef`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct SwitchToRefTable {
    pub unknown: UnknownTable,
    pub switch_to_ref_set_use_ref: unsafe extern "system" fn(Raw, i32) -> i32,
    pub switch_to_ref_get_use_ref: unsafe extern "system" fn(Raw) -> i32,
}

// SAFETY: `SwitchToRefTable` lays out `ID3D11SwitchToRef` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11SwitchToRef"
)]
unsafe impl Interface for SwitchToRefTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Texture1D`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct Texture1DTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub resource_get_type: unsafe extern "system" fn(Raw, *mut u8),
    pub resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32),
    pub resource_get_eviction_priority: unsafe extern "system" fn(Raw) -> u32,
    pub texture_1d_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `Texture1DTable` lays out `ID3D11Texture1D` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Texture1D"
)]
unsafe impl Interface for Texture1DTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Texture2D`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct Texture2DTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub resource_get_type: unsafe extern "system" fn(Raw, *mut u8),
    pub resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32),
    pub resource_get_eviction_priority: unsafe extern "system" fn(Raw) -> u32,
    pub texture_2d_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `Texture2DTable` lays out `ID3D11Texture2D` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Texture2D"
)]
unsafe impl Interface for Texture2DTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Texture2D1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct Texture2D1Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub resource_get_type: unsafe extern "system" fn(Raw, *mut u8),
    pub resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32),
    pub resource_get_eviction_priority: unsafe extern "system" fn(Raw) -> u32,
    pub texture_2d_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub texture_2d1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `Texture2D1Table` lays out `ID3D11Texture2D1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Texture2D1"
)]
unsafe impl Interface for Texture2D1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Texture3D`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct Texture3DTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub resource_get_type: unsafe extern "system" fn(Raw, *mut u8),
    pub resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32),
    pub resource_get_eviction_priority: unsafe extern "system" fn(Raw) -> u32,
    pub texture_3d_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `Texture3DTable` lays out `ID3D11Texture3D` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Texture3D"
)]
unsafe impl Interface for Texture3DTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11Texture3D1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct Texture3D1Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub resource_get_type: unsafe extern "system" fn(Raw, *mut u8),
    pub resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32),
    pub resource_get_eviction_priority: unsafe extern "system" fn(Raw) -> u32,
    pub texture_3d_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub texture_3d1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `Texture3D1Table` lays out `ID3D11Texture3D1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11Texture3D1"
)]
unsafe impl Interface for Texture3D1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11TracingDevice`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct TracingDeviceTable {
    pub unknown: UnknownTable,
    pub tracing_device_set_shader_tracking_options_by_type:
        unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub tracing_device_set_shader_tracking_options: unsafe extern "system" fn(Raw, Raw, u32) -> i32,
}

// SAFETY: `TracingDeviceTable` lays out `ID3D11TracingDevice` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11TracingDevice"
)]
unsafe impl Interface for TracingDeviceTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11UnorderedAccessView`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct UnorderedAccessViewTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub unordered_access_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `UnorderedAccessViewTable` lays out `ID3D11UnorderedAccessView` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11UnorderedAccessView"
)]
unsafe impl Interface for UnorderedAccessViewTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11UnorderedAccessView1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct UnorderedAccessView1Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub unordered_access_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub unordered_access_view1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `UnorderedAccessView1Table` lays out `ID3D11UnorderedAccessView1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11UnorderedAccessView1"
)]
unsafe impl Interface for UnorderedAccessView1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11VertexShader`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct VertexShaderTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
}

// SAFETY: `VertexShaderTable` lays out `ID3D11VertexShader` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11VertexShader"
)]
unsafe impl Interface for VertexShaderTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11VideoContext`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct VideoContextTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub video_context_get_decoder_buffer:
        unsafe extern "system" fn(Raw, Raw, i32, *mut u8, *mut u8) -> i32,
    pub video_context_release_decoder_buffer: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub video_context_decoder_begin_frame:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, *const u8) -> i32,
    pub video_context_decoder_end_frame: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub video_context_submit_decoder_buffers:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_decoder_extension: unsafe extern "system" fn(Raw, Raw, *mut u8) -> i32,
    pub video_context_video_processor_set_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub video_context_video_processor_set_output_background_color:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub video_context_video_processor_set_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub video_context_video_processor_set_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub video_context_video_processor_set_output_constriction:
        unsafe extern "system" fn(Raw, Raw, i32, u64),
    pub video_context_video_processor_set_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub video_context_video_processor_set_output_extension:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_get_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_background_color:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub video_context_video_processor_get_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_constriction:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub video_context_video_processor_get_output_extension:
        unsafe extern "system" fn(Raw, Raw, *const u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_set_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub video_context_video_processor_set_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8),
    pub video_context_video_processor_set_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, *const u8),
    pub video_context_video_processor_set_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub video_context_video_processor_set_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub video_context_video_processor_set_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32),
    pub video_context_video_processor_set_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *const u8),
    pub video_context_video_processor_set_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8, *const u8),
    pub video_context_video_processor_set_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32, f32),
    pub video_context_video_processor_set_stream_stereo_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32, i32, i32, i32),
    pub video_context_video_processor_set_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub video_context_video_processor_set_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32),
    pub video_context_video_processor_set_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_get_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_video_processor_get_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_video_processor_get_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *mut u8),
    pub video_context_video_processor_get_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_stereo_format: unsafe extern "system" fn(
        Raw,
        Raw,
        u32,
        *mut u8,
        *mut u8,
        *mut u8,
        *mut u8,
        *mut u8,
        *mut u8,
    ),
    pub video_context_video_processor_get_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_video_processor_get_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, u32, *mut u8) -> i32,
    pub video_context_negotiate_crypto_session_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_encryption_blt: unsafe extern "system" fn(Raw, Raw, Raw, Raw, u32, *mut u8),
    pub video_context_decryption_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, Raw, *const u8, u32, *const u8, u32, *mut u8),
    pub video_context_start_session_key_refresh: unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_finish_session_key_refresh: unsafe extern "system" fn(Raw, Raw),
    pub video_context_get_encryption_blt_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_negotiate_authenticated_channel_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_query_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub video_context_configure_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *mut u8) -> i32,
    pub video_context_video_processor_set_stream_rotation:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32),
    pub video_context_video_processor_get_stream_rotation:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
}

// SAFETY: `VideoContextTable` lays out `ID3D11VideoContext` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11VideoContext"
)]
unsafe impl Interface for VideoContextTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11VideoContext1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct VideoContext1Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub video_context_get_decoder_buffer:
        unsafe extern "system" fn(Raw, Raw, i32, *mut u8, *mut u8) -> i32,
    pub video_context_release_decoder_buffer: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub video_context_decoder_begin_frame:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, *const u8) -> i32,
    pub video_context_decoder_end_frame: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub video_context_submit_decoder_buffers:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_decoder_extension: unsafe extern "system" fn(Raw, Raw, *mut u8) -> i32,
    pub video_context_video_processor_set_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub video_context_video_processor_set_output_background_color:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub video_context_video_processor_set_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub video_context_video_processor_set_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub video_context_video_processor_set_output_constriction:
        unsafe extern "system" fn(Raw, Raw, i32, u64),
    pub video_context_video_processor_set_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub video_context_video_processor_set_output_extension:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_get_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_background_color:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub video_context_video_processor_get_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_constriction:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub video_context_video_processor_get_output_extension:
        unsafe extern "system" fn(Raw, Raw, *const u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_set_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub video_context_video_processor_set_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8),
    pub video_context_video_processor_set_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, *const u8),
    pub video_context_video_processor_set_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub video_context_video_processor_set_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub video_context_video_processor_set_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32),
    pub video_context_video_processor_set_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *const u8),
    pub video_context_video_processor_set_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8, *const u8),
    pub video_context_video_processor_set_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32, f32),
    pub video_context_video_processor_set_stream_stereo_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32, i32, i32, i32),
    pub video_context_video_processor_set_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub video_context_video_processor_set_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32),
    pub video_context_video_processor_set_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_get_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_video_processor_get_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_video_processor_get_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *mut u8),
    pub video_context_video_processor_get_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_stereo_format: unsafe extern "system" fn(
        Raw,
        Raw,
        u32,
        *mut u8,
        *mut u8,
        *mut u8,
        *mut u8,
        *mut u8,
        *mut u8,
    ),
    pub video_context_video_processor_get_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_video_processor_get_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, u32, *mut u8) -> i32,
    pub video_context_negotiate_crypto_session_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_encryption_blt: unsafe extern "system" fn(Raw, Raw, Raw, Raw, u32, *mut u8),
    pub video_context_decryption_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, Raw, *const u8, u32, *const u8, u32, *mut u8),
    pub video_context_start_session_key_refresh: unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_finish_session_key_refresh: unsafe extern "system" fn(Raw, Raw),
    pub video_context_get_encryption_blt_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_negotiate_authenticated_channel_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_query_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub video_context_configure_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *mut u8) -> i32,
    pub video_context_video_processor_set_stream_rotation:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32),
    pub video_context_video_processor_get_stream_rotation:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub video_context1_submit_decoder_buffers1:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context1_get_data_for_new_hardware_key:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *mut u8) -> i32,
    pub video_context1_check_crypto_session_status:
        unsafe extern "system" fn(Raw, Raw, *mut u8) -> i32,
    pub video_context1_decoder_enable_downsampling:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8, u32) -> i32,
    pub video_context1_decoder_update_downsampling:
        unsafe extern "system" fn(Raw, Raw, *const u8) -> i32,
    pub video_context1_video_processor_set_output_color_space1:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub video_context1_video_processor_set_output_shader_usage:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub video_context1_video_processor_get_output_color_space1:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub video_context1_video_processor_get_output_shader_usage:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub video_context1_video_processor_set_stream_color_space1:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub video_context1_video_processor_set_stream_mirror:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32),
    pub video_context1_video_processor_get_stream_color_space1:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context1_video_processor_get_stream_mirror:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub video_context1_video_processor_get_behavior_hints:
        unsafe extern "system" fn(Raw, Raw, u32, u32, i32, u32, *const u8, *mut u8) -> i32,
}

// SAFETY: `VideoContext1Table` lays out `ID3D11VideoContext1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11VideoContext1"
)]
unsafe impl Interface for VideoContext1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11VideoContext2`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct VideoContext2Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub video_context_get_decoder_buffer:
        unsafe extern "system" fn(Raw, Raw, i32, *mut u8, *mut u8) -> i32,
    pub video_context_release_decoder_buffer: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub video_context_decoder_begin_frame:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, *const u8) -> i32,
    pub video_context_decoder_end_frame: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub video_context_submit_decoder_buffers:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_decoder_extension: unsafe extern "system" fn(Raw, Raw, *mut u8) -> i32,
    pub video_context_video_processor_set_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub video_context_video_processor_set_output_background_color:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub video_context_video_processor_set_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub video_context_video_processor_set_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub video_context_video_processor_set_output_constriction:
        unsafe extern "system" fn(Raw, Raw, i32, u64),
    pub video_context_video_processor_set_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub video_context_video_processor_set_output_extension:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_get_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_background_color:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub video_context_video_processor_get_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_constriction:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub video_context_video_processor_get_output_extension:
        unsafe extern "system" fn(Raw, Raw, *const u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_set_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub video_context_video_processor_set_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8),
    pub video_context_video_processor_set_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, *const u8),
    pub video_context_video_processor_set_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub video_context_video_processor_set_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub video_context_video_processor_set_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32),
    pub video_context_video_processor_set_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *const u8),
    pub video_context_video_processor_set_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8, *const u8),
    pub video_context_video_processor_set_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32, f32),
    pub video_context_video_processor_set_stream_stereo_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32, i32, i32, i32),
    pub video_context_video_processor_set_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub video_context_video_processor_set_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32),
    pub video_context_video_processor_set_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_get_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_video_processor_get_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_video_processor_get_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *mut u8),
    pub video_context_video_processor_get_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_stereo_format: unsafe extern "system" fn(
        Raw,
        Raw,
        u32,
        *mut u8,
        *mut u8,
        *mut u8,
        *mut u8,
        *mut u8,
        *mut u8,
    ),
    pub video_context_video_processor_get_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_video_processor_get_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, u32, *mut u8) -> i32,
    pub video_context_negotiate_crypto_session_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_encryption_blt: unsafe extern "system" fn(Raw, Raw, Raw, Raw, u32, *mut u8),
    pub video_context_decryption_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, Raw, *const u8, u32, *const u8, u32, *mut u8),
    pub video_context_start_session_key_refresh: unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_finish_session_key_refresh: unsafe extern "system" fn(Raw, Raw),
    pub video_context_get_encryption_blt_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_negotiate_authenticated_channel_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_query_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub video_context_configure_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *mut u8) -> i32,
    pub video_context_video_processor_set_stream_rotation:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32),
    pub video_context_video_processor_get_stream_rotation:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub video_context1_submit_decoder_buffers1:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context1_get_data_for_new_hardware_key:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *mut u8) -> i32,
    pub video_context1_check_crypto_session_status:
        unsafe extern "system" fn(Raw, Raw, *mut u8) -> i32,
    pub video_context1_decoder_enable_downsampling:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8, u32) -> i32,
    pub video_context1_decoder_update_downsampling:
        unsafe extern "system" fn(Raw, Raw, *const u8) -> i32,
    pub video_context1_video_processor_set_output_color_space1:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub video_context1_video_processor_set_output_shader_usage:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub video_context1_video_processor_get_output_color_space1:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub video_context1_video_processor_get_output_shader_usage:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub video_context1_video_processor_set_stream_color_space1:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub video_context1_video_processor_set_stream_mirror:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32),
    pub video_context1_video_processor_get_stream_color_space1:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context1_video_processor_get_stream_mirror:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub video_context1_video_processor_get_behavior_hints:
        unsafe extern "system" fn(Raw, Raw, u32, u32, i32, u32, *const u8, *mut u8) -> i32,
    pub video_context2_video_processor_set_output_hdr_meta_data:
        unsafe extern "system" fn(Raw, Raw, i32, u32, *const u8),
    pub video_context2_video_processor_get_output_hdr_meta_data:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, *mut u8),
    pub video_context2_video_processor_set_stream_hdr_meta_data:
        unsafe extern "system" fn(Raw, Raw, u32, i32, u32, *const u8),
    pub video_context2_video_processor_get_stream_hdr_meta_data:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, u32, *mut u8),
}

// SAFETY: `VideoContext2Table` lays out `ID3D11VideoContext2` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11VideoContext2"
)]
unsafe impl Interface for VideoContext2Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11VideoContext3`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct VideoContext3Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub video_context_get_decoder_buffer:
        unsafe extern "system" fn(Raw, Raw, i32, *mut u8, *mut u8) -> i32,
    pub video_context_release_decoder_buffer: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub video_context_decoder_begin_frame:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, *const u8) -> i32,
    pub video_context_decoder_end_frame: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub video_context_submit_decoder_buffers:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_decoder_extension: unsafe extern "system" fn(Raw, Raw, *mut u8) -> i32,
    pub video_context_video_processor_set_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub video_context_video_processor_set_output_background_color:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub video_context_video_processor_set_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub video_context_video_processor_set_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub video_context_video_processor_set_output_constriction:
        unsafe extern "system" fn(Raw, Raw, i32, u64),
    pub video_context_video_processor_set_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub video_context_video_processor_set_output_extension:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_get_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_background_color:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub video_context_video_processor_get_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_constriction:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub video_context_video_processor_get_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub video_context_video_processor_get_output_extension:
        unsafe extern "system" fn(Raw, Raw, *const u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_set_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub video_context_video_processor_set_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8),
    pub video_context_video_processor_set_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, *const u8),
    pub video_context_video_processor_set_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub video_context_video_processor_set_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub video_context_video_processor_set_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32),
    pub video_context_video_processor_set_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *const u8),
    pub video_context_video_processor_set_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8, *const u8),
    pub video_context_video_processor_set_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32, f32),
    pub video_context_video_processor_set_stream_stereo_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32, i32, i32, i32),
    pub video_context_video_processor_set_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub video_context_video_processor_set_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32),
    pub video_context_video_processor_set_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_get_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_video_processor_get_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_video_processor_get_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *mut u8),
    pub video_context_video_processor_get_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_stereo_format: unsafe extern "system" fn(
        Raw,
        Raw,
        u32,
        *mut u8,
        *mut u8,
        *mut u8,
        *mut u8,
        *mut u8,
        *mut u8,
    ),
    pub video_context_video_processor_get_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_video_processor_get_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *mut u8, *mut u8),
    pub video_context_video_processor_get_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub video_context_video_processor_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, u32, *mut u8) -> i32,
    pub video_context_negotiate_crypto_session_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_encryption_blt: unsafe extern "system" fn(Raw, Raw, Raw, Raw, u32, *mut u8),
    pub video_context_decryption_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, Raw, *const u8, u32, *const u8, u32, *mut u8),
    pub video_context_start_session_key_refresh: unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context_finish_session_key_refresh: unsafe extern "system" fn(Raw, Raw),
    pub video_context_get_encryption_blt_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_negotiate_authenticated_channel_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context_query_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub video_context_configure_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *mut u8) -> i32,
    pub video_context_video_processor_set_stream_rotation:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32),
    pub video_context_video_processor_get_stream_rotation:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub video_context1_submit_decoder_buffers1:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub video_context1_get_data_for_new_hardware_key:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *mut u8) -> i32,
    pub video_context1_check_crypto_session_status:
        unsafe extern "system" fn(Raw, Raw, *mut u8) -> i32,
    pub video_context1_decoder_enable_downsampling:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8, u32) -> i32,
    pub video_context1_decoder_update_downsampling:
        unsafe extern "system" fn(Raw, Raw, *const u8) -> i32,
    pub video_context1_video_processor_set_output_color_space1:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub video_context1_video_processor_set_output_shader_usage:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub video_context1_video_processor_get_output_color_space1:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub video_context1_video_processor_get_output_shader_usage:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub video_context1_video_processor_set_stream_color_space1:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub video_context1_video_processor_set_stream_mirror:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32),
    pub video_context1_video_processor_get_stream_color_space1:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub video_context1_video_processor_get_stream_mirror:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub video_context1_video_processor_get_behavior_hints:
        unsafe extern "system" fn(Raw, Raw, u32, u32, i32, u32, *const u8, *mut u8) -> i32,
    pub video_context2_video_processor_set_output_hdr_meta_data:
        unsafe extern "system" fn(Raw, Raw, i32, u32, *const u8),
    pub video_context2_video_processor_get_output_hdr_meta_data:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, *mut u8),
    pub video_context2_video_processor_set_stream_hdr_meta_data:
        unsafe extern "system" fn(Raw, Raw, u32, i32, u32, *const u8),
    pub video_context2_video_processor_get_stream_hdr_meta_data:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, u32, *mut u8),
    pub video_context3_decoder_begin_frame1:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, *const u8, u32, *const u8, *const Raw) -> i32,
    pub video_context3_submit_decoder_buffers2:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
}

// SAFETY: `VideoContext3Table` lays out `ID3D11VideoContext3` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11VideoContext3"
)]
unsafe impl Interface for VideoContext3Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11VideoDecoder`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct VideoDecoderTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub video_decoder_get_creation_parameters:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub video_decoder_get_driver_handle: unsafe extern "system" fn(Raw, *mut u8) -> i32,
}

// SAFETY: `VideoDecoderTable` lays out `ID3D11VideoDecoder` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11VideoDecoder"
)]
unsafe impl Interface for VideoDecoderTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11VideoDecoderOutputView`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct VideoDecoderOutputViewTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub video_decoder_output_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `VideoDecoderOutputViewTable` lays out `ID3D11VideoDecoderOutputView` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11VideoDecoderOutputView"
)]
unsafe impl Interface for VideoDecoderOutputViewTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11VideoDevice`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct VideoDeviceTable {
    pub unknown: UnknownTable,
    pub video_device_create_video_decoder:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub video_device_create_video_processor:
        unsafe extern "system" fn(Raw, Raw, u32, *mut Raw) -> i32,
    pub video_device_create_authenticated_channel:
        unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
    pub video_device_create_crypto_session:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *const u8, *mut Raw) -> i32,
    pub video_device_create_video_decoder_output_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub video_device_create_video_processor_input_view:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, *mut Raw) -> i32,
    pub video_device_create_video_processor_output_view:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, *mut Raw) -> i32,
    pub video_device_create_video_processor_enumerator:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub video_device_get_video_decoder_profile_count: unsafe extern "system" fn(Raw) -> u32,
    pub video_device_get_video_decoder_profile: unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub video_device_check_video_decoder_format:
        unsafe extern "system" fn(Raw, *const u8, i32, *mut u8) -> i32,
    pub video_device_get_video_decoder_config_count:
        unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub video_device_get_video_decoder_config:
        unsafe extern "system" fn(Raw, *const u8, u32, *mut u8) -> i32,
    pub video_device_get_content_protection_caps:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut u8) -> i32,
    pub video_device_check_crypto_key_exchange:
        unsafe extern "system" fn(Raw, *const u8, *const u8, u32, *mut u8) -> i32,
    pub video_device_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub video_device_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
}

// SAFETY: `VideoDeviceTable` lays out `ID3D11VideoDevice` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11VideoDevice"
)]
unsafe impl Interface for VideoDeviceTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11VideoDevice1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct VideoDevice1Table {
    pub unknown: UnknownTable,
    pub video_device_create_video_decoder:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub video_device_create_video_processor:
        unsafe extern "system" fn(Raw, Raw, u32, *mut Raw) -> i32,
    pub video_device_create_authenticated_channel:
        unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
    pub video_device_create_crypto_session:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *const u8, *mut Raw) -> i32,
    pub video_device_create_video_decoder_output_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub video_device_create_video_processor_input_view:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, *mut Raw) -> i32,
    pub video_device_create_video_processor_output_view:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, *mut Raw) -> i32,
    pub video_device_create_video_processor_enumerator:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub video_device_get_video_decoder_profile_count: unsafe extern "system" fn(Raw) -> u32,
    pub video_device_get_video_decoder_profile: unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub video_device_check_video_decoder_format:
        unsafe extern "system" fn(Raw, *const u8, i32, *mut u8) -> i32,
    pub video_device_get_video_decoder_config_count:
        unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub video_device_get_video_decoder_config:
        unsafe extern "system" fn(Raw, *const u8, u32, *mut u8) -> i32,
    pub video_device_get_content_protection_caps:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut u8) -> i32,
    pub video_device_check_crypto_key_exchange:
        unsafe extern "system" fn(Raw, *const u8, *const u8, u32, *mut u8) -> i32,
    pub video_device_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub video_device_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub video_device1_get_crypto_session_private_data_size:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *const u8, *mut u8, *mut u8) -> i32,
    pub video_device1_get_video_decoder_caps: unsafe extern "system" fn(
        Raw,
        *const u8,
        u32,
        u32,
        *const u8,
        u32,
        *const u8,
        *mut u8,
    ) -> i32,
    pub video_device1_check_video_decoder_downsampling: unsafe extern "system" fn(
        Raw,
        *const u8,
        i32,
        *const u8,
        *const u8,
        *const u8,
        *mut u8,
        *mut u8,
    ) -> i32,
    pub video_device1_recommend_video_decoder_downsample_parameters:
        unsafe extern "system" fn(Raw, *const u8, i32, *const u8, *const u8, *mut u8) -> i32,
}

// SAFETY: `VideoDevice1Table` lays out `ID3D11VideoDevice1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11VideoDevice1"
)]
unsafe impl Interface for VideoDevice1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11VideoDevice2`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct VideoDevice2Table {
    pub unknown: UnknownTable,
    pub video_device_create_video_decoder:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub video_device_create_video_processor:
        unsafe extern "system" fn(Raw, Raw, u32, *mut Raw) -> i32,
    pub video_device_create_authenticated_channel:
        unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
    pub video_device_create_crypto_session:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *const u8, *mut Raw) -> i32,
    pub video_device_create_video_decoder_output_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub video_device_create_video_processor_input_view:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, *mut Raw) -> i32,
    pub video_device_create_video_processor_output_view:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, *mut Raw) -> i32,
    pub video_device_create_video_processor_enumerator:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub video_device_get_video_decoder_profile_count: unsafe extern "system" fn(Raw) -> u32,
    pub video_device_get_video_decoder_profile: unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub video_device_check_video_decoder_format:
        unsafe extern "system" fn(Raw, *const u8, i32, *mut u8) -> i32,
    pub video_device_get_video_decoder_config_count:
        unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub video_device_get_video_decoder_config:
        unsafe extern "system" fn(Raw, *const u8, u32, *mut u8) -> i32,
    pub video_device_get_content_protection_caps:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut u8) -> i32,
    pub video_device_check_crypto_key_exchange:
        unsafe extern "system" fn(Raw, *const u8, *const u8, u32, *mut u8) -> i32,
    pub video_device_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub video_device_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub video_device1_get_crypto_session_private_data_size:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *const u8, *mut u8, *mut u8) -> i32,
    pub video_device1_get_video_decoder_caps: unsafe extern "system" fn(
        Raw,
        *const u8,
        u32,
        u32,
        *const u8,
        u32,
        *const u8,
        *mut u8,
    ) -> i32,
    pub video_device1_check_video_decoder_downsampling: unsafe extern "system" fn(
        Raw,
        *const u8,
        i32,
        *const u8,
        *const u8,
        *const u8,
        *mut u8,
        *mut u8,
    ) -> i32,
    pub video_device1_recommend_video_decoder_downsample_parameters:
        unsafe extern "system" fn(Raw, *const u8, i32, *const u8, *const u8, *mut u8) -> i32,
    pub video_device2_check_feature_support:
        unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub video_device2_negotiate_crypto_session_key_exchange_mt:
        unsafe extern "system" fn(Raw, Raw, i32, u32, *mut u8) -> i32,
}

// SAFETY: `VideoDevice2Table` lays out `ID3D11VideoDevice2` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11VideoDevice2"
)]
unsafe impl Interface for VideoDevice2Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11VideoProcessor`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct VideoProcessorTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub video_processor_get_content_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub video_processor_get_rate_conversion_caps: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `VideoProcessorTable` lays out `ID3D11VideoProcessor` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11VideoProcessor"
)]
unsafe impl Interface for VideoProcessorTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11VideoProcessorEnumerator`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct VideoProcessorEnumeratorTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub video_processor_enumerator_get_video_processor_content_desc:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub video_processor_enumerator_check_video_processor_format:
        unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub video_processor_enumerator_get_video_processor_caps:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub video_processor_enumerator_get_video_processor_rate_conversion_caps:
        unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub video_processor_enumerator_get_video_processor_custom_rate:
        unsafe extern "system" fn(Raw, u32, u32, *mut u8) -> i32,
    pub video_processor_enumerator_get_video_processor_filter_range:
        unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
}

// SAFETY: `VideoProcessorEnumeratorTable` lays out `ID3D11VideoProcessorEnumerator` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11VideoProcessorEnumerator"
)]
unsafe impl Interface for VideoProcessorEnumeratorTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11VideoProcessorEnumerator1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct VideoProcessorEnumerator1Table {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub video_processor_enumerator_get_video_processor_content_desc:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub video_processor_enumerator_check_video_processor_format:
        unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub video_processor_enumerator_get_video_processor_caps:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub video_processor_enumerator_get_video_processor_rate_conversion_caps:
        unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub video_processor_enumerator_get_video_processor_custom_rate:
        unsafe extern "system" fn(Raw, u32, u32, *mut u8) -> i32,
    pub video_processor_enumerator_get_video_processor_filter_range:
        unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub video_processor_enumerator1_check_video_processor_format_conversion:
        unsafe extern "system" fn(Raw, i32, i32, i32, i32, *mut u8) -> i32,
}

// SAFETY: `VideoProcessorEnumerator1Table` lays out `ID3D11VideoProcessorEnumerator1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11VideoProcessorEnumerator1"
)]
unsafe impl Interface for VideoProcessorEnumerator1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11VideoProcessorInputView`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct VideoProcessorInputViewTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub video_processor_input_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `VideoProcessorInputViewTable` lays out `ID3D11VideoProcessorInputView` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11VideoProcessorInputView"
)]
unsafe impl Interface for VideoProcessorInputViewTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11VideoProcessorOutputView`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct VideoProcessorOutputViewTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub video_processor_output_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `VideoProcessorOutputViewTable` lays out `ID3D11VideoProcessorOutputView` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11VideoProcessorOutputView"
)]
unsafe impl Interface for VideoProcessorOutputViewTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D11View`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct ViewTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
}

// SAFETY: `ViewTable` lays out `ID3D11View` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D11View"
)]
unsafe impl Interface for ViewTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3DDeviceContextState`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct DeviceContextStateTable {
    pub unknown: UnknownTable,
    pub device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
}

// SAFETY: `DeviceContextStateTable` lays out `ID3DDeviceContextState` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3DDeviceContextState"
)]
unsafe impl Interface for DeviceContextStateTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3DUserDefinedAnnotation`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct UserDefinedAnnotationTable {
    pub unknown: UnknownTable,
    pub user_defined_annotation_begin_event: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub user_defined_annotation_end_event: unsafe extern "system" fn(Raw) -> i32,
    pub user_defined_annotation_set_marker: unsafe extern "system" fn(Raw, *const u8),
    pub user_defined_annotation_get_status: unsafe extern "system" fn(Raw) -> i32,
}

// SAFETY: `UserDefinedAnnotationTable` lays out `ID3DUserDefinedAnnotation` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3DUserDefinedAnnotation"
)]
unsafe impl Interface for UserDefinedAnnotationTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// Where each entry of each table lies: the table's interface, the method's documented path, and how many bytes into the table it is.
/// The C between the glues (tests/documented) says where the header puts each.
pub const ENTRIES: &[(&str, &str, usize)] = &[
    (
        "ID3D11Asynchronous",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(AsynchronousTable, device_child_get_device),
    ),
    (
        "ID3D11Asynchronous",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(AsynchronousTable, device_child_get_private_data),
    ),
    (
        "ID3D11Asynchronous",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(AsynchronousTable, device_child_set_private_data),
    ),
    (
        "ID3D11Asynchronous",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(AsynchronousTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Asynchronous",
        "ID3D11Asynchronous::GetDataSize",
        core::mem::offset_of!(AsynchronousTable, asynchronous_get_data_size),
    ),
    (
        "ID3D11AuthenticatedChannel",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(AuthenticatedChannelTable, device_child_get_device),
    ),
    (
        "ID3D11AuthenticatedChannel",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(AuthenticatedChannelTable, device_child_get_private_data),
    ),
    (
        "ID3D11AuthenticatedChannel",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(AuthenticatedChannelTable, device_child_set_private_data),
    ),
    (
        "ID3D11AuthenticatedChannel",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            AuthenticatedChannelTable,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11AuthenticatedChannel",
        "ID3D11AuthenticatedChannel::GetCertificateSize",
        core::mem::offset_of!(
            AuthenticatedChannelTable,
            authenticated_channel_get_certificate_size
        ),
    ),
    (
        "ID3D11AuthenticatedChannel",
        "ID3D11AuthenticatedChannel::GetCertificate",
        core::mem::offset_of!(
            AuthenticatedChannelTable,
            authenticated_channel_get_certificate
        ),
    ),
    (
        "ID3D11AuthenticatedChannel",
        "ID3D11AuthenticatedChannel::GetChannelHandle",
        core::mem::offset_of!(
            AuthenticatedChannelTable,
            authenticated_channel_get_channel_handle
        ),
    ),
    (
        "ID3D11BlendState",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(BlendStateTable, device_child_get_device),
    ),
    (
        "ID3D11BlendState",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(BlendStateTable, device_child_get_private_data),
    ),
    (
        "ID3D11BlendState",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(BlendStateTable, device_child_set_private_data),
    ),
    (
        "ID3D11BlendState",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(BlendStateTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11BlendState",
        "ID3D11BlendState::GetDesc",
        core::mem::offset_of!(BlendStateTable, blend_state_get_desc),
    ),
    (
        "ID3D11BlendState1",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(BlendState1Table, device_child_get_device),
    ),
    (
        "ID3D11BlendState1",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(BlendState1Table, device_child_get_private_data),
    ),
    (
        "ID3D11BlendState1",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(BlendState1Table, device_child_set_private_data),
    ),
    (
        "ID3D11BlendState1",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(BlendState1Table, device_child_set_private_data_interface),
    ),
    (
        "ID3D11BlendState1",
        "ID3D11BlendState::GetDesc",
        core::mem::offset_of!(BlendState1Table, blend_state_get_desc),
    ),
    (
        "ID3D11BlendState1",
        "ID3D11BlendState1::GetDesc1",
        core::mem::offset_of!(BlendState1Table, blend_state1_get_desc1),
    ),
    (
        "ID3D11Buffer",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(BufferTable, device_child_get_device),
    ),
    (
        "ID3D11Buffer",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(BufferTable, device_child_get_private_data),
    ),
    (
        "ID3D11Buffer",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(BufferTable, device_child_set_private_data),
    ),
    (
        "ID3D11Buffer",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(BufferTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Buffer",
        "ID3D11Resource::GetType",
        core::mem::offset_of!(BufferTable, resource_get_type),
    ),
    (
        "ID3D11Buffer",
        "ID3D11Resource::SetEvictionPriority",
        core::mem::offset_of!(BufferTable, resource_set_eviction_priority),
    ),
    (
        "ID3D11Buffer",
        "ID3D11Resource::GetEvictionPriority",
        core::mem::offset_of!(BufferTable, resource_get_eviction_priority),
    ),
    (
        "ID3D11Buffer",
        "ID3D11Buffer::GetDesc",
        core::mem::offset_of!(BufferTable, buffer_get_desc),
    ),
    (
        "ID3D11ClassInstance",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(ClassInstanceTable, device_child_get_device),
    ),
    (
        "ID3D11ClassInstance",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(ClassInstanceTable, device_child_get_private_data),
    ),
    (
        "ID3D11ClassInstance",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(ClassInstanceTable, device_child_set_private_data),
    ),
    (
        "ID3D11ClassInstance",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(ClassInstanceTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11ClassInstance",
        "ID3D11ClassInstance::GetClassLinkage",
        core::mem::offset_of!(ClassInstanceTable, class_instance_get_class_linkage),
    ),
    (
        "ID3D11ClassInstance",
        "ID3D11ClassInstance::GetDesc",
        core::mem::offset_of!(ClassInstanceTable, class_instance_get_desc),
    ),
    (
        "ID3D11ClassInstance",
        "ID3D11ClassInstance::GetInstanceName",
        core::mem::offset_of!(ClassInstanceTable, class_instance_get_instance_name),
    ),
    (
        "ID3D11ClassInstance",
        "ID3D11ClassInstance::GetTypeName",
        core::mem::offset_of!(ClassInstanceTable, class_instance_get_type_name),
    ),
    (
        "ID3D11ClassLinkage",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(ClassLinkageTable, device_child_get_device),
    ),
    (
        "ID3D11ClassLinkage",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(ClassLinkageTable, device_child_get_private_data),
    ),
    (
        "ID3D11ClassLinkage",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(ClassLinkageTable, device_child_set_private_data),
    ),
    (
        "ID3D11ClassLinkage",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(ClassLinkageTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11ClassLinkage",
        "ID3D11ClassLinkage::GetClassInstance",
        core::mem::offset_of!(ClassLinkageTable, class_linkage_get_class_instance),
    ),
    (
        "ID3D11ClassLinkage",
        "ID3D11ClassLinkage::CreateClassInstance",
        core::mem::offset_of!(ClassLinkageTable, class_linkage_create_class_instance),
    ),
    (
        "ID3D11CommandList",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(CommandListTable, device_child_get_device),
    ),
    (
        "ID3D11CommandList",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(CommandListTable, device_child_get_private_data),
    ),
    (
        "ID3D11CommandList",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(CommandListTable, device_child_set_private_data),
    ),
    (
        "ID3D11CommandList",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(CommandListTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11CommandList",
        "ID3D11CommandList::GetContextFlags",
        core::mem::offset_of!(CommandListTable, command_list_get_context_flags),
    ),
    (
        "ID3D11ComputeShader",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(ComputeShaderTable, device_child_get_device),
    ),
    (
        "ID3D11ComputeShader",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(ComputeShaderTable, device_child_get_private_data),
    ),
    (
        "ID3D11ComputeShader",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(ComputeShaderTable, device_child_set_private_data),
    ),
    (
        "ID3D11ComputeShader",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(ComputeShaderTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Counter",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(CounterTable, device_child_get_device),
    ),
    (
        "ID3D11Counter",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(CounterTable, device_child_get_private_data),
    ),
    (
        "ID3D11Counter",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(CounterTable, device_child_set_private_data),
    ),
    (
        "ID3D11Counter",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(CounterTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Counter",
        "ID3D11Asynchronous::GetDataSize",
        core::mem::offset_of!(CounterTable, asynchronous_get_data_size),
    ),
    (
        "ID3D11Counter",
        "ID3D11Counter::GetDesc",
        core::mem::offset_of!(CounterTable, counter_get_desc),
    ),
    (
        "ID3D11CryptoSession",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(CryptoSessionTable, device_child_get_device),
    ),
    (
        "ID3D11CryptoSession",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(CryptoSessionTable, device_child_get_private_data),
    ),
    (
        "ID3D11CryptoSession",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(CryptoSessionTable, device_child_set_private_data),
    ),
    (
        "ID3D11CryptoSession",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(CryptoSessionTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11CryptoSession",
        "ID3D11CryptoSession::GetCryptoType",
        core::mem::offset_of!(CryptoSessionTable, crypto_session_get_crypto_type),
    ),
    (
        "ID3D11CryptoSession",
        "ID3D11CryptoSession::GetDecoderProfile",
        core::mem::offset_of!(CryptoSessionTable, crypto_session_get_decoder_profile),
    ),
    (
        "ID3D11CryptoSession",
        "ID3D11CryptoSession::GetCertificateSize",
        core::mem::offset_of!(CryptoSessionTable, crypto_session_get_certificate_size),
    ),
    (
        "ID3D11CryptoSession",
        "ID3D11CryptoSession::GetCertificate",
        core::mem::offset_of!(CryptoSessionTable, crypto_session_get_certificate),
    ),
    (
        "ID3D11CryptoSession",
        "ID3D11CryptoSession::GetCryptoSessionHandle",
        core::mem::offset_of!(CryptoSessionTable, crypto_session_get_crypto_session_handle),
    ),
    (
        "ID3D11Debug",
        "ID3D11Debug::SetFeatureMask",
        core::mem::offset_of!(DebugTable, debug_set_feature_mask),
    ),
    (
        "ID3D11Debug",
        "ID3D11Debug::GetFeatureMask",
        core::mem::offset_of!(DebugTable, debug_get_feature_mask),
    ),
    (
        "ID3D11Debug",
        "ID3D11Debug::SetPresentPerRenderOpDelay",
        core::mem::offset_of!(DebugTable, debug_set_present_per_render_op_delay),
    ),
    (
        "ID3D11Debug",
        "ID3D11Debug::GetPresentPerRenderOpDelay",
        core::mem::offset_of!(DebugTable, debug_get_present_per_render_op_delay),
    ),
    (
        "ID3D11Debug",
        "ID3D11Debug::SetSwapChain",
        core::mem::offset_of!(DebugTable, debug_set_swap_chain),
    ),
    (
        "ID3D11Debug",
        "ID3D11Debug::GetSwapChain",
        core::mem::offset_of!(DebugTable, debug_get_swap_chain),
    ),
    (
        "ID3D11Debug",
        "ID3D11Debug::ValidateContext",
        core::mem::offset_of!(DebugTable, debug_validate_context),
    ),
    (
        "ID3D11Debug",
        "ID3D11Debug::ReportLiveDeviceObjects",
        core::mem::offset_of!(DebugTable, debug_report_live_device_objects),
    ),
    (
        "ID3D11Debug",
        "ID3D11Debug::ValidateContextForDispatch",
        core::mem::offset_of!(DebugTable, debug_validate_context_for_dispatch),
    ),
    (
        "ID3D11DepthStencilState",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(DepthStencilStateTable, device_child_get_device),
    ),
    (
        "ID3D11DepthStencilState",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(DepthStencilStateTable, device_child_get_private_data),
    ),
    (
        "ID3D11DepthStencilState",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(DepthStencilStateTable, device_child_set_private_data),
    ),
    (
        "ID3D11DepthStencilState",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            DepthStencilStateTable,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11DepthStencilState",
        "ID3D11DepthStencilState::GetDesc",
        core::mem::offset_of!(DepthStencilStateTable, depth_stencil_state_get_desc),
    ),
    (
        "ID3D11DepthStencilView",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(DepthStencilViewTable, device_child_get_device),
    ),
    (
        "ID3D11DepthStencilView",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(DepthStencilViewTable, device_child_get_private_data),
    ),
    (
        "ID3D11DepthStencilView",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(DepthStencilViewTable, device_child_set_private_data),
    ),
    (
        "ID3D11DepthStencilView",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            DepthStencilViewTable,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11DepthStencilView",
        "ID3D11View::GetResource",
        core::mem::offset_of!(DepthStencilViewTable, view_get_resource),
    ),
    (
        "ID3D11DepthStencilView",
        "ID3D11DepthStencilView::GetDesc",
        core::mem::offset_of!(DepthStencilViewTable, depth_stencil_view_get_desc),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateBuffer",
        core::mem::offset_of!(DeviceTable, device_create_buffer),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateTexture1D",
        core::mem::offset_of!(DeviceTable, device_create_texture_1d),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateTexture2D",
        core::mem::offset_of!(DeviceTable, device_create_texture_2d),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateTexture3D",
        core::mem::offset_of!(DeviceTable, device_create_texture_3d),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateShaderResourceView",
        core::mem::offset_of!(DeviceTable, device_create_shader_resource_view),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateUnorderedAccessView",
        core::mem::offset_of!(DeviceTable, device_create_unordered_access_view),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateRenderTargetView",
        core::mem::offset_of!(DeviceTable, device_create_render_target_view),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateDepthStencilView",
        core::mem::offset_of!(DeviceTable, device_create_depth_stencil_view),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateInputLayout",
        core::mem::offset_of!(DeviceTable, device_create_input_layout),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateVertexShader",
        core::mem::offset_of!(DeviceTable, device_create_vertex_shader),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateGeometryShader",
        core::mem::offset_of!(DeviceTable, device_create_geometry_shader),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateGeometryShaderWithStreamOutput",
        core::mem::offset_of!(
            DeviceTable,
            device_create_geometry_shader_with_stream_output
        ),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreatePixelShader",
        core::mem::offset_of!(DeviceTable, device_create_pixel_shader),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateHullShader",
        core::mem::offset_of!(DeviceTable, device_create_hull_shader),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateDomainShader",
        core::mem::offset_of!(DeviceTable, device_create_domain_shader),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateComputeShader",
        core::mem::offset_of!(DeviceTable, device_create_compute_shader),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateClassLinkage",
        core::mem::offset_of!(DeviceTable, device_create_class_linkage),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateBlendState",
        core::mem::offset_of!(DeviceTable, device_create_blend_state),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateDepthStencilState",
        core::mem::offset_of!(DeviceTable, device_create_depth_stencil_state),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateRasterizerState",
        core::mem::offset_of!(DeviceTable, device_create_rasterizer_state),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateSamplerState",
        core::mem::offset_of!(DeviceTable, device_create_sampler_state),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateQuery",
        core::mem::offset_of!(DeviceTable, device_create_query),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreatePredicate",
        core::mem::offset_of!(DeviceTable, device_create_predicate),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateCounter",
        core::mem::offset_of!(DeviceTable, device_create_counter),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CreateDeferredContext",
        core::mem::offset_of!(DeviceTable, device_create_deferred_context),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::OpenSharedResource",
        core::mem::offset_of!(DeviceTable, device_open_shared_resource),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CheckFormatSupport",
        core::mem::offset_of!(DeviceTable, device_check_format_support),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CheckMultisampleQualityLevels",
        core::mem::offset_of!(DeviceTable, device_check_multisample_quality_levels),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CheckCounterInfo",
        core::mem::offset_of!(DeviceTable, device_check_counter_info),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CheckCounter",
        core::mem::offset_of!(DeviceTable, device_check_counter),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::CheckFeatureSupport",
        core::mem::offset_of!(DeviceTable, device_check_feature_support),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::GetPrivateData",
        core::mem::offset_of!(DeviceTable, device_get_private_data),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::SetPrivateData",
        core::mem::offset_of!(DeviceTable, device_set_private_data),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::SetPrivateDataInterface",
        core::mem::offset_of!(DeviceTable, device_set_private_data_interface),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::GetFeatureLevel",
        core::mem::offset_of!(DeviceTable, device_get_feature_level),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::GetCreationFlags",
        core::mem::offset_of!(DeviceTable, device_get_creation_flags),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::GetDeviceRemovedReason",
        core::mem::offset_of!(DeviceTable, device_get_device_removed_reason),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::GetImmediateContext",
        core::mem::offset_of!(DeviceTable, device_get_immediate_context),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::SetExceptionMode",
        core::mem::offset_of!(DeviceTable, device_set_exception_mode),
    ),
    (
        "ID3D11Device",
        "ID3D11Device::GetExceptionMode",
        core::mem::offset_of!(DeviceTable, device_get_exception_mode),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateBuffer",
        core::mem::offset_of!(Device1Table, device_create_buffer),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateTexture1D",
        core::mem::offset_of!(Device1Table, device_create_texture_1d),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateTexture2D",
        core::mem::offset_of!(Device1Table, device_create_texture_2d),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateTexture3D",
        core::mem::offset_of!(Device1Table, device_create_texture_3d),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateShaderResourceView",
        core::mem::offset_of!(Device1Table, device_create_shader_resource_view),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateUnorderedAccessView",
        core::mem::offset_of!(Device1Table, device_create_unordered_access_view),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateRenderTargetView",
        core::mem::offset_of!(Device1Table, device_create_render_target_view),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateDepthStencilView",
        core::mem::offset_of!(Device1Table, device_create_depth_stencil_view),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateInputLayout",
        core::mem::offset_of!(Device1Table, device_create_input_layout),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateVertexShader",
        core::mem::offset_of!(Device1Table, device_create_vertex_shader),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateGeometryShader",
        core::mem::offset_of!(Device1Table, device_create_geometry_shader),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateGeometryShaderWithStreamOutput",
        core::mem::offset_of!(
            Device1Table,
            device_create_geometry_shader_with_stream_output
        ),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreatePixelShader",
        core::mem::offset_of!(Device1Table, device_create_pixel_shader),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateHullShader",
        core::mem::offset_of!(Device1Table, device_create_hull_shader),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateDomainShader",
        core::mem::offset_of!(Device1Table, device_create_domain_shader),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateComputeShader",
        core::mem::offset_of!(Device1Table, device_create_compute_shader),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateClassLinkage",
        core::mem::offset_of!(Device1Table, device_create_class_linkage),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateBlendState",
        core::mem::offset_of!(Device1Table, device_create_blend_state),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateDepthStencilState",
        core::mem::offset_of!(Device1Table, device_create_depth_stencil_state),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateRasterizerState",
        core::mem::offset_of!(Device1Table, device_create_rasterizer_state),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateSamplerState",
        core::mem::offset_of!(Device1Table, device_create_sampler_state),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateQuery",
        core::mem::offset_of!(Device1Table, device_create_query),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreatePredicate",
        core::mem::offset_of!(Device1Table, device_create_predicate),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateCounter",
        core::mem::offset_of!(Device1Table, device_create_counter),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CreateDeferredContext",
        core::mem::offset_of!(Device1Table, device_create_deferred_context),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::OpenSharedResource",
        core::mem::offset_of!(Device1Table, device_open_shared_resource),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CheckFormatSupport",
        core::mem::offset_of!(Device1Table, device_check_format_support),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CheckMultisampleQualityLevels",
        core::mem::offset_of!(Device1Table, device_check_multisample_quality_levels),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CheckCounterInfo",
        core::mem::offset_of!(Device1Table, device_check_counter_info),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CheckCounter",
        core::mem::offset_of!(Device1Table, device_check_counter),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::CheckFeatureSupport",
        core::mem::offset_of!(Device1Table, device_check_feature_support),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::GetPrivateData",
        core::mem::offset_of!(Device1Table, device_get_private_data),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::SetPrivateData",
        core::mem::offset_of!(Device1Table, device_set_private_data),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::SetPrivateDataInterface",
        core::mem::offset_of!(Device1Table, device_set_private_data_interface),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::GetFeatureLevel",
        core::mem::offset_of!(Device1Table, device_get_feature_level),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::GetCreationFlags",
        core::mem::offset_of!(Device1Table, device_get_creation_flags),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::GetDeviceRemovedReason",
        core::mem::offset_of!(Device1Table, device_get_device_removed_reason),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::GetImmediateContext",
        core::mem::offset_of!(Device1Table, device_get_immediate_context),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::SetExceptionMode",
        core::mem::offset_of!(Device1Table, device_set_exception_mode),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device::GetExceptionMode",
        core::mem::offset_of!(Device1Table, device_get_exception_mode),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device1::GetImmediateContext1",
        core::mem::offset_of!(Device1Table, device1_get_immediate_context1),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device1::CreateDeferredContext1",
        core::mem::offset_of!(Device1Table, device1_create_deferred_context1),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device1::CreateBlendState1",
        core::mem::offset_of!(Device1Table, device1_create_blend_state1),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device1::CreateRasterizerState1",
        core::mem::offset_of!(Device1Table, device1_create_rasterizer_state1),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device1::CreateDeviceContextState",
        core::mem::offset_of!(Device1Table, device1_create_device_context_state),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device1::OpenSharedResource1",
        core::mem::offset_of!(Device1Table, device1_open_shared_resource1),
    ),
    (
        "ID3D11Device1",
        "ID3D11Device1::OpenSharedResourceByName",
        core::mem::offset_of!(Device1Table, device1_open_shared_resource_by_name),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateBuffer",
        core::mem::offset_of!(Device2Table, device_create_buffer),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateTexture1D",
        core::mem::offset_of!(Device2Table, device_create_texture_1d),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateTexture2D",
        core::mem::offset_of!(Device2Table, device_create_texture_2d),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateTexture3D",
        core::mem::offset_of!(Device2Table, device_create_texture_3d),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateShaderResourceView",
        core::mem::offset_of!(Device2Table, device_create_shader_resource_view),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateUnorderedAccessView",
        core::mem::offset_of!(Device2Table, device_create_unordered_access_view),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateRenderTargetView",
        core::mem::offset_of!(Device2Table, device_create_render_target_view),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateDepthStencilView",
        core::mem::offset_of!(Device2Table, device_create_depth_stencil_view),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateInputLayout",
        core::mem::offset_of!(Device2Table, device_create_input_layout),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateVertexShader",
        core::mem::offset_of!(Device2Table, device_create_vertex_shader),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateGeometryShader",
        core::mem::offset_of!(Device2Table, device_create_geometry_shader),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateGeometryShaderWithStreamOutput",
        core::mem::offset_of!(
            Device2Table,
            device_create_geometry_shader_with_stream_output
        ),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreatePixelShader",
        core::mem::offset_of!(Device2Table, device_create_pixel_shader),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateHullShader",
        core::mem::offset_of!(Device2Table, device_create_hull_shader),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateDomainShader",
        core::mem::offset_of!(Device2Table, device_create_domain_shader),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateComputeShader",
        core::mem::offset_of!(Device2Table, device_create_compute_shader),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateClassLinkage",
        core::mem::offset_of!(Device2Table, device_create_class_linkage),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateBlendState",
        core::mem::offset_of!(Device2Table, device_create_blend_state),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateDepthStencilState",
        core::mem::offset_of!(Device2Table, device_create_depth_stencil_state),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateRasterizerState",
        core::mem::offset_of!(Device2Table, device_create_rasterizer_state),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateSamplerState",
        core::mem::offset_of!(Device2Table, device_create_sampler_state),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateQuery",
        core::mem::offset_of!(Device2Table, device_create_query),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreatePredicate",
        core::mem::offset_of!(Device2Table, device_create_predicate),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateCounter",
        core::mem::offset_of!(Device2Table, device_create_counter),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CreateDeferredContext",
        core::mem::offset_of!(Device2Table, device_create_deferred_context),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::OpenSharedResource",
        core::mem::offset_of!(Device2Table, device_open_shared_resource),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CheckFormatSupport",
        core::mem::offset_of!(Device2Table, device_check_format_support),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CheckMultisampleQualityLevels",
        core::mem::offset_of!(Device2Table, device_check_multisample_quality_levels),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CheckCounterInfo",
        core::mem::offset_of!(Device2Table, device_check_counter_info),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CheckCounter",
        core::mem::offset_of!(Device2Table, device_check_counter),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::CheckFeatureSupport",
        core::mem::offset_of!(Device2Table, device_check_feature_support),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::GetPrivateData",
        core::mem::offset_of!(Device2Table, device_get_private_data),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::SetPrivateData",
        core::mem::offset_of!(Device2Table, device_set_private_data),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::SetPrivateDataInterface",
        core::mem::offset_of!(Device2Table, device_set_private_data_interface),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::GetFeatureLevel",
        core::mem::offset_of!(Device2Table, device_get_feature_level),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::GetCreationFlags",
        core::mem::offset_of!(Device2Table, device_get_creation_flags),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::GetDeviceRemovedReason",
        core::mem::offset_of!(Device2Table, device_get_device_removed_reason),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::GetImmediateContext",
        core::mem::offset_of!(Device2Table, device_get_immediate_context),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::SetExceptionMode",
        core::mem::offset_of!(Device2Table, device_set_exception_mode),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device::GetExceptionMode",
        core::mem::offset_of!(Device2Table, device_get_exception_mode),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device1::GetImmediateContext1",
        core::mem::offset_of!(Device2Table, device1_get_immediate_context1),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device1::CreateDeferredContext1",
        core::mem::offset_of!(Device2Table, device1_create_deferred_context1),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device1::CreateBlendState1",
        core::mem::offset_of!(Device2Table, device1_create_blend_state1),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device1::CreateRasterizerState1",
        core::mem::offset_of!(Device2Table, device1_create_rasterizer_state1),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device1::CreateDeviceContextState",
        core::mem::offset_of!(Device2Table, device1_create_device_context_state),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device1::OpenSharedResource1",
        core::mem::offset_of!(Device2Table, device1_open_shared_resource1),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device1::OpenSharedResourceByName",
        core::mem::offset_of!(Device2Table, device1_open_shared_resource_by_name),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device2::GetImmediateContext2",
        core::mem::offset_of!(Device2Table, device2_get_immediate_context2),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device2::CreateDeferredContext2",
        core::mem::offset_of!(Device2Table, device2_create_deferred_context2),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device2::GetResourceTiling",
        core::mem::offset_of!(Device2Table, device2_get_resource_tiling),
    ),
    (
        "ID3D11Device2",
        "ID3D11Device2::CheckMultisampleQualityLevels1",
        core::mem::offset_of!(Device2Table, device2_check_multisample_quality_levels1),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateBuffer",
        core::mem::offset_of!(Device3Table, device_create_buffer),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateTexture1D",
        core::mem::offset_of!(Device3Table, device_create_texture_1d),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateTexture2D",
        core::mem::offset_of!(Device3Table, device_create_texture_2d),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateTexture3D",
        core::mem::offset_of!(Device3Table, device_create_texture_3d),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateShaderResourceView",
        core::mem::offset_of!(Device3Table, device_create_shader_resource_view),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateUnorderedAccessView",
        core::mem::offset_of!(Device3Table, device_create_unordered_access_view),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateRenderTargetView",
        core::mem::offset_of!(Device3Table, device_create_render_target_view),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateDepthStencilView",
        core::mem::offset_of!(Device3Table, device_create_depth_stencil_view),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateInputLayout",
        core::mem::offset_of!(Device3Table, device_create_input_layout),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateVertexShader",
        core::mem::offset_of!(Device3Table, device_create_vertex_shader),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateGeometryShader",
        core::mem::offset_of!(Device3Table, device_create_geometry_shader),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateGeometryShaderWithStreamOutput",
        core::mem::offset_of!(
            Device3Table,
            device_create_geometry_shader_with_stream_output
        ),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreatePixelShader",
        core::mem::offset_of!(Device3Table, device_create_pixel_shader),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateHullShader",
        core::mem::offset_of!(Device3Table, device_create_hull_shader),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateDomainShader",
        core::mem::offset_of!(Device3Table, device_create_domain_shader),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateComputeShader",
        core::mem::offset_of!(Device3Table, device_create_compute_shader),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateClassLinkage",
        core::mem::offset_of!(Device3Table, device_create_class_linkage),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateBlendState",
        core::mem::offset_of!(Device3Table, device_create_blend_state),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateDepthStencilState",
        core::mem::offset_of!(Device3Table, device_create_depth_stencil_state),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateRasterizerState",
        core::mem::offset_of!(Device3Table, device_create_rasterizer_state),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateSamplerState",
        core::mem::offset_of!(Device3Table, device_create_sampler_state),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateQuery",
        core::mem::offset_of!(Device3Table, device_create_query),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreatePredicate",
        core::mem::offset_of!(Device3Table, device_create_predicate),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateCounter",
        core::mem::offset_of!(Device3Table, device_create_counter),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CreateDeferredContext",
        core::mem::offset_of!(Device3Table, device_create_deferred_context),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::OpenSharedResource",
        core::mem::offset_of!(Device3Table, device_open_shared_resource),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CheckFormatSupport",
        core::mem::offset_of!(Device3Table, device_check_format_support),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CheckMultisampleQualityLevels",
        core::mem::offset_of!(Device3Table, device_check_multisample_quality_levels),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CheckCounterInfo",
        core::mem::offset_of!(Device3Table, device_check_counter_info),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CheckCounter",
        core::mem::offset_of!(Device3Table, device_check_counter),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::CheckFeatureSupport",
        core::mem::offset_of!(Device3Table, device_check_feature_support),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::GetPrivateData",
        core::mem::offset_of!(Device3Table, device_get_private_data),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::SetPrivateData",
        core::mem::offset_of!(Device3Table, device_set_private_data),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::SetPrivateDataInterface",
        core::mem::offset_of!(Device3Table, device_set_private_data_interface),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::GetFeatureLevel",
        core::mem::offset_of!(Device3Table, device_get_feature_level),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::GetCreationFlags",
        core::mem::offset_of!(Device3Table, device_get_creation_flags),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::GetDeviceRemovedReason",
        core::mem::offset_of!(Device3Table, device_get_device_removed_reason),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::GetImmediateContext",
        core::mem::offset_of!(Device3Table, device_get_immediate_context),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::SetExceptionMode",
        core::mem::offset_of!(Device3Table, device_set_exception_mode),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device::GetExceptionMode",
        core::mem::offset_of!(Device3Table, device_get_exception_mode),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device1::GetImmediateContext1",
        core::mem::offset_of!(Device3Table, device1_get_immediate_context1),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device1::CreateDeferredContext1",
        core::mem::offset_of!(Device3Table, device1_create_deferred_context1),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device1::CreateBlendState1",
        core::mem::offset_of!(Device3Table, device1_create_blend_state1),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device1::CreateRasterizerState1",
        core::mem::offset_of!(Device3Table, device1_create_rasterizer_state1),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device1::CreateDeviceContextState",
        core::mem::offset_of!(Device3Table, device1_create_device_context_state),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device1::OpenSharedResource1",
        core::mem::offset_of!(Device3Table, device1_open_shared_resource1),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device1::OpenSharedResourceByName",
        core::mem::offset_of!(Device3Table, device1_open_shared_resource_by_name),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device2::GetImmediateContext2",
        core::mem::offset_of!(Device3Table, device2_get_immediate_context2),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device2::CreateDeferredContext2",
        core::mem::offset_of!(Device3Table, device2_create_deferred_context2),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device2::GetResourceTiling",
        core::mem::offset_of!(Device3Table, device2_get_resource_tiling),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device2::CheckMultisampleQualityLevels1",
        core::mem::offset_of!(Device3Table, device2_check_multisample_quality_levels1),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device3::CreateTexture2D1",
        core::mem::offset_of!(Device3Table, device3_create_texture_2d1),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device3::CreateTexture3D1",
        core::mem::offset_of!(Device3Table, device3_create_texture_3d1),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device3::CreateRasterizerState2",
        core::mem::offset_of!(Device3Table, device3_create_rasterizer_state2),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device3::CreateShaderResourceView1",
        core::mem::offset_of!(Device3Table, device3_create_shader_resource_view1),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device3::CreateUnorderedAccessView1",
        core::mem::offset_of!(Device3Table, device3_create_unordered_access_view1),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device3::CreateRenderTargetView1",
        core::mem::offset_of!(Device3Table, device3_create_render_target_view1),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device3::CreateQuery1",
        core::mem::offset_of!(Device3Table, device3_create_query1),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device3::GetImmediateContext3",
        core::mem::offset_of!(Device3Table, device3_get_immediate_context3),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device3::CreateDeferredContext3",
        core::mem::offset_of!(Device3Table, device3_create_deferred_context3),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device3::WriteToSubresource",
        core::mem::offset_of!(Device3Table, device3_write_to_subresource),
    ),
    (
        "ID3D11Device3",
        "ID3D11Device3::ReadFromSubresource",
        core::mem::offset_of!(Device3Table, device3_read_from_subresource),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateBuffer",
        core::mem::offset_of!(Device4Table, device_create_buffer),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateTexture1D",
        core::mem::offset_of!(Device4Table, device_create_texture_1d),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateTexture2D",
        core::mem::offset_of!(Device4Table, device_create_texture_2d),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateTexture3D",
        core::mem::offset_of!(Device4Table, device_create_texture_3d),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateShaderResourceView",
        core::mem::offset_of!(Device4Table, device_create_shader_resource_view),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateUnorderedAccessView",
        core::mem::offset_of!(Device4Table, device_create_unordered_access_view),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateRenderTargetView",
        core::mem::offset_of!(Device4Table, device_create_render_target_view),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateDepthStencilView",
        core::mem::offset_of!(Device4Table, device_create_depth_stencil_view),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateInputLayout",
        core::mem::offset_of!(Device4Table, device_create_input_layout),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateVertexShader",
        core::mem::offset_of!(Device4Table, device_create_vertex_shader),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateGeometryShader",
        core::mem::offset_of!(Device4Table, device_create_geometry_shader),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateGeometryShaderWithStreamOutput",
        core::mem::offset_of!(
            Device4Table,
            device_create_geometry_shader_with_stream_output
        ),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreatePixelShader",
        core::mem::offset_of!(Device4Table, device_create_pixel_shader),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateHullShader",
        core::mem::offset_of!(Device4Table, device_create_hull_shader),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateDomainShader",
        core::mem::offset_of!(Device4Table, device_create_domain_shader),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateComputeShader",
        core::mem::offset_of!(Device4Table, device_create_compute_shader),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateClassLinkage",
        core::mem::offset_of!(Device4Table, device_create_class_linkage),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateBlendState",
        core::mem::offset_of!(Device4Table, device_create_blend_state),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateDepthStencilState",
        core::mem::offset_of!(Device4Table, device_create_depth_stencil_state),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateRasterizerState",
        core::mem::offset_of!(Device4Table, device_create_rasterizer_state),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateSamplerState",
        core::mem::offset_of!(Device4Table, device_create_sampler_state),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateQuery",
        core::mem::offset_of!(Device4Table, device_create_query),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreatePredicate",
        core::mem::offset_of!(Device4Table, device_create_predicate),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateCounter",
        core::mem::offset_of!(Device4Table, device_create_counter),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CreateDeferredContext",
        core::mem::offset_of!(Device4Table, device_create_deferred_context),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::OpenSharedResource",
        core::mem::offset_of!(Device4Table, device_open_shared_resource),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CheckFormatSupport",
        core::mem::offset_of!(Device4Table, device_check_format_support),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CheckMultisampleQualityLevels",
        core::mem::offset_of!(Device4Table, device_check_multisample_quality_levels),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CheckCounterInfo",
        core::mem::offset_of!(Device4Table, device_check_counter_info),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CheckCounter",
        core::mem::offset_of!(Device4Table, device_check_counter),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::CheckFeatureSupport",
        core::mem::offset_of!(Device4Table, device_check_feature_support),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::GetPrivateData",
        core::mem::offset_of!(Device4Table, device_get_private_data),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::SetPrivateData",
        core::mem::offset_of!(Device4Table, device_set_private_data),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::SetPrivateDataInterface",
        core::mem::offset_of!(Device4Table, device_set_private_data_interface),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::GetFeatureLevel",
        core::mem::offset_of!(Device4Table, device_get_feature_level),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::GetCreationFlags",
        core::mem::offset_of!(Device4Table, device_get_creation_flags),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::GetDeviceRemovedReason",
        core::mem::offset_of!(Device4Table, device_get_device_removed_reason),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::GetImmediateContext",
        core::mem::offset_of!(Device4Table, device_get_immediate_context),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::SetExceptionMode",
        core::mem::offset_of!(Device4Table, device_set_exception_mode),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device::GetExceptionMode",
        core::mem::offset_of!(Device4Table, device_get_exception_mode),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device1::GetImmediateContext1",
        core::mem::offset_of!(Device4Table, device1_get_immediate_context1),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device1::CreateDeferredContext1",
        core::mem::offset_of!(Device4Table, device1_create_deferred_context1),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device1::CreateBlendState1",
        core::mem::offset_of!(Device4Table, device1_create_blend_state1),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device1::CreateRasterizerState1",
        core::mem::offset_of!(Device4Table, device1_create_rasterizer_state1),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device1::CreateDeviceContextState",
        core::mem::offset_of!(Device4Table, device1_create_device_context_state),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device1::OpenSharedResource1",
        core::mem::offset_of!(Device4Table, device1_open_shared_resource1),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device1::OpenSharedResourceByName",
        core::mem::offset_of!(Device4Table, device1_open_shared_resource_by_name),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device2::GetImmediateContext2",
        core::mem::offset_of!(Device4Table, device2_get_immediate_context2),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device2::CreateDeferredContext2",
        core::mem::offset_of!(Device4Table, device2_create_deferred_context2),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device2::GetResourceTiling",
        core::mem::offset_of!(Device4Table, device2_get_resource_tiling),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device2::CheckMultisampleQualityLevels1",
        core::mem::offset_of!(Device4Table, device2_check_multisample_quality_levels1),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device3::CreateTexture2D1",
        core::mem::offset_of!(Device4Table, device3_create_texture_2d1),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device3::CreateTexture3D1",
        core::mem::offset_of!(Device4Table, device3_create_texture_3d1),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device3::CreateRasterizerState2",
        core::mem::offset_of!(Device4Table, device3_create_rasterizer_state2),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device3::CreateShaderResourceView1",
        core::mem::offset_of!(Device4Table, device3_create_shader_resource_view1),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device3::CreateUnorderedAccessView1",
        core::mem::offset_of!(Device4Table, device3_create_unordered_access_view1),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device3::CreateRenderTargetView1",
        core::mem::offset_of!(Device4Table, device3_create_render_target_view1),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device3::CreateQuery1",
        core::mem::offset_of!(Device4Table, device3_create_query1),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device3::GetImmediateContext3",
        core::mem::offset_of!(Device4Table, device3_get_immediate_context3),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device3::CreateDeferredContext3",
        core::mem::offset_of!(Device4Table, device3_create_deferred_context3),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device3::WriteToSubresource",
        core::mem::offset_of!(Device4Table, device3_write_to_subresource),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device3::ReadFromSubresource",
        core::mem::offset_of!(Device4Table, device3_read_from_subresource),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device4::RegisterDeviceRemovedEvent",
        core::mem::offset_of!(Device4Table, device4_register_device_removed_event),
    ),
    (
        "ID3D11Device4",
        "ID3D11Device4::UnregisterDeviceRemoved",
        core::mem::offset_of!(Device4Table, device4_unregister_device_removed),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateBuffer",
        core::mem::offset_of!(Device5Table, device_create_buffer),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateTexture1D",
        core::mem::offset_of!(Device5Table, device_create_texture_1d),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateTexture2D",
        core::mem::offset_of!(Device5Table, device_create_texture_2d),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateTexture3D",
        core::mem::offset_of!(Device5Table, device_create_texture_3d),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateShaderResourceView",
        core::mem::offset_of!(Device5Table, device_create_shader_resource_view),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateUnorderedAccessView",
        core::mem::offset_of!(Device5Table, device_create_unordered_access_view),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateRenderTargetView",
        core::mem::offset_of!(Device5Table, device_create_render_target_view),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateDepthStencilView",
        core::mem::offset_of!(Device5Table, device_create_depth_stencil_view),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateInputLayout",
        core::mem::offset_of!(Device5Table, device_create_input_layout),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateVertexShader",
        core::mem::offset_of!(Device5Table, device_create_vertex_shader),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateGeometryShader",
        core::mem::offset_of!(Device5Table, device_create_geometry_shader),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateGeometryShaderWithStreamOutput",
        core::mem::offset_of!(
            Device5Table,
            device_create_geometry_shader_with_stream_output
        ),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreatePixelShader",
        core::mem::offset_of!(Device5Table, device_create_pixel_shader),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateHullShader",
        core::mem::offset_of!(Device5Table, device_create_hull_shader),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateDomainShader",
        core::mem::offset_of!(Device5Table, device_create_domain_shader),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateComputeShader",
        core::mem::offset_of!(Device5Table, device_create_compute_shader),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateClassLinkage",
        core::mem::offset_of!(Device5Table, device_create_class_linkage),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateBlendState",
        core::mem::offset_of!(Device5Table, device_create_blend_state),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateDepthStencilState",
        core::mem::offset_of!(Device5Table, device_create_depth_stencil_state),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateRasterizerState",
        core::mem::offset_of!(Device5Table, device_create_rasterizer_state),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateSamplerState",
        core::mem::offset_of!(Device5Table, device_create_sampler_state),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateQuery",
        core::mem::offset_of!(Device5Table, device_create_query),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreatePredicate",
        core::mem::offset_of!(Device5Table, device_create_predicate),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateCounter",
        core::mem::offset_of!(Device5Table, device_create_counter),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CreateDeferredContext",
        core::mem::offset_of!(Device5Table, device_create_deferred_context),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::OpenSharedResource",
        core::mem::offset_of!(Device5Table, device_open_shared_resource),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CheckFormatSupport",
        core::mem::offset_of!(Device5Table, device_check_format_support),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CheckMultisampleQualityLevels",
        core::mem::offset_of!(Device5Table, device_check_multisample_quality_levels),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CheckCounterInfo",
        core::mem::offset_of!(Device5Table, device_check_counter_info),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CheckCounter",
        core::mem::offset_of!(Device5Table, device_check_counter),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::CheckFeatureSupport",
        core::mem::offset_of!(Device5Table, device_check_feature_support),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::GetPrivateData",
        core::mem::offset_of!(Device5Table, device_get_private_data),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::SetPrivateData",
        core::mem::offset_of!(Device5Table, device_set_private_data),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::SetPrivateDataInterface",
        core::mem::offset_of!(Device5Table, device_set_private_data_interface),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::GetFeatureLevel",
        core::mem::offset_of!(Device5Table, device_get_feature_level),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::GetCreationFlags",
        core::mem::offset_of!(Device5Table, device_get_creation_flags),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::GetDeviceRemovedReason",
        core::mem::offset_of!(Device5Table, device_get_device_removed_reason),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::GetImmediateContext",
        core::mem::offset_of!(Device5Table, device_get_immediate_context),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::SetExceptionMode",
        core::mem::offset_of!(Device5Table, device_set_exception_mode),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device::GetExceptionMode",
        core::mem::offset_of!(Device5Table, device_get_exception_mode),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device1::GetImmediateContext1",
        core::mem::offset_of!(Device5Table, device1_get_immediate_context1),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device1::CreateDeferredContext1",
        core::mem::offset_of!(Device5Table, device1_create_deferred_context1),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device1::CreateBlendState1",
        core::mem::offset_of!(Device5Table, device1_create_blend_state1),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device1::CreateRasterizerState1",
        core::mem::offset_of!(Device5Table, device1_create_rasterizer_state1),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device1::CreateDeviceContextState",
        core::mem::offset_of!(Device5Table, device1_create_device_context_state),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device1::OpenSharedResource1",
        core::mem::offset_of!(Device5Table, device1_open_shared_resource1),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device1::OpenSharedResourceByName",
        core::mem::offset_of!(Device5Table, device1_open_shared_resource_by_name),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device2::GetImmediateContext2",
        core::mem::offset_of!(Device5Table, device2_get_immediate_context2),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device2::CreateDeferredContext2",
        core::mem::offset_of!(Device5Table, device2_create_deferred_context2),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device2::GetResourceTiling",
        core::mem::offset_of!(Device5Table, device2_get_resource_tiling),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device2::CheckMultisampleQualityLevels1",
        core::mem::offset_of!(Device5Table, device2_check_multisample_quality_levels1),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device3::CreateTexture2D1",
        core::mem::offset_of!(Device5Table, device3_create_texture_2d1),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device3::CreateTexture3D1",
        core::mem::offset_of!(Device5Table, device3_create_texture_3d1),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device3::CreateRasterizerState2",
        core::mem::offset_of!(Device5Table, device3_create_rasterizer_state2),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device3::CreateShaderResourceView1",
        core::mem::offset_of!(Device5Table, device3_create_shader_resource_view1),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device3::CreateUnorderedAccessView1",
        core::mem::offset_of!(Device5Table, device3_create_unordered_access_view1),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device3::CreateRenderTargetView1",
        core::mem::offset_of!(Device5Table, device3_create_render_target_view1),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device3::CreateQuery1",
        core::mem::offset_of!(Device5Table, device3_create_query1),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device3::GetImmediateContext3",
        core::mem::offset_of!(Device5Table, device3_get_immediate_context3),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device3::CreateDeferredContext3",
        core::mem::offset_of!(Device5Table, device3_create_deferred_context3),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device3::WriteToSubresource",
        core::mem::offset_of!(Device5Table, device3_write_to_subresource),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device3::ReadFromSubresource",
        core::mem::offset_of!(Device5Table, device3_read_from_subresource),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device4::RegisterDeviceRemovedEvent",
        core::mem::offset_of!(Device5Table, device4_register_device_removed_event),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device4::UnregisterDeviceRemoved",
        core::mem::offset_of!(Device5Table, device4_unregister_device_removed),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device5::OpenSharedFence",
        core::mem::offset_of!(Device5Table, device5_open_shared_fence),
    ),
    (
        "ID3D11Device5",
        "ID3D11Device5::CreateFence",
        core::mem::offset_of!(Device5Table, device5_create_fence),
    ),
    (
        "ID3D11DeviceChild",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(DeviceChildTable, device_child_get_device),
    ),
    (
        "ID3D11DeviceChild",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(DeviceChildTable, device_child_get_private_data),
    ),
    (
        "ID3D11DeviceChild",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(DeviceChildTable, device_child_set_private_data),
    ),
    (
        "ID3D11DeviceChild",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(DeviceChildTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(DeviceContextTable, device_child_get_device),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(DeviceContextTable, device_child_get_private_data),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(DeviceContextTable, device_child_set_private_data),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(DeviceContextTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::VSSetConstantBuffers",
        core::mem::offset_of!(DeviceContextTable, device_context_vs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::PSSetShaderResources",
        core::mem::offset_of!(DeviceContextTable, device_context_ps_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::PSSetShader",
        core::mem::offset_of!(DeviceContextTable, device_context_ps_set_shader),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::PSSetSamplers",
        core::mem::offset_of!(DeviceContextTable, device_context_ps_set_samplers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::VSSetShader",
        core::mem::offset_of!(DeviceContextTable, device_context_vs_set_shader),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::DrawIndexed",
        core::mem::offset_of!(DeviceContextTable, device_context_draw_indexed),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::Draw",
        core::mem::offset_of!(DeviceContextTable, device_context_draw),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::Map",
        core::mem::offset_of!(DeviceContextTable, device_context_map),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::Unmap",
        core::mem::offset_of!(DeviceContextTable, device_context_unmap),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::PSSetConstantBuffers",
        core::mem::offset_of!(DeviceContextTable, device_context_ps_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::IASetInputLayout",
        core::mem::offset_of!(DeviceContextTable, device_context_ia_set_input_layout),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::IASetVertexBuffers",
        core::mem::offset_of!(DeviceContextTable, device_context_ia_set_vertex_buffers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::IASetIndexBuffer",
        core::mem::offset_of!(DeviceContextTable, device_context_ia_set_index_buffer),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::DrawIndexedInstanced",
        core::mem::offset_of!(DeviceContextTable, device_context_draw_indexed_instanced),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::DrawInstanced",
        core::mem::offset_of!(DeviceContextTable, device_context_draw_instanced),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::GSSetConstantBuffers",
        core::mem::offset_of!(DeviceContextTable, device_context_gs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::GSSetShader",
        core::mem::offset_of!(DeviceContextTable, device_context_gs_set_shader),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::IASetPrimitiveTopology",
        core::mem::offset_of!(DeviceContextTable, device_context_ia_set_primitive_topology),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::VSSetShaderResources",
        core::mem::offset_of!(DeviceContextTable, device_context_vs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::VSSetSamplers",
        core::mem::offset_of!(DeviceContextTable, device_context_vs_set_samplers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::Begin",
        core::mem::offset_of!(DeviceContextTable, device_context_begin),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::End",
        core::mem::offset_of!(DeviceContextTable, device_context_end),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::GetData",
        core::mem::offset_of!(DeviceContextTable, device_context_get_data),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::SetPredication",
        core::mem::offset_of!(DeviceContextTable, device_context_set_predication),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::GSSetShaderResources",
        core::mem::offset_of!(DeviceContextTable, device_context_gs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::GSSetSamplers",
        core::mem::offset_of!(DeviceContextTable, device_context_gs_set_samplers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::OMSetRenderTargets",
        core::mem::offset_of!(DeviceContextTable, device_context_om_set_render_targets),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContextTable,
            device_context_om_set_render_targets_and_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::OMSetBlendState",
        core::mem::offset_of!(DeviceContextTable, device_context_om_set_blend_state),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::OMSetDepthStencilState",
        core::mem::offset_of!(
            DeviceContextTable,
            device_context_om_set_depth_stencil_state
        ),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::SOSetTargets",
        core::mem::offset_of!(DeviceContextTable, device_context_so_set_targets),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::DrawAuto",
        core::mem::offset_of!(DeviceContextTable, device_context_draw_auto),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::DrawIndexedInstancedIndirect",
        core::mem::offset_of!(
            DeviceContextTable,
            device_context_draw_indexed_instanced_indirect
        ),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::DrawInstancedIndirect",
        core::mem::offset_of!(DeviceContextTable, device_context_draw_instanced_indirect),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::Dispatch",
        core::mem::offset_of!(DeviceContextTable, device_context_dispatch),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::DispatchIndirect",
        core::mem::offset_of!(DeviceContextTable, device_context_dispatch_indirect),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::RSSetState",
        core::mem::offset_of!(DeviceContextTable, device_context_rs_set_state),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::RSSetViewports",
        core::mem::offset_of!(DeviceContextTable, device_context_rs_set_viewports),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::RSSetScissorRects",
        core::mem::offset_of!(DeviceContextTable, device_context_rs_set_scissor_rects),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::CopySubresourceRegion",
        core::mem::offset_of!(DeviceContextTable, device_context_copy_subresource_region),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::CopyResource",
        core::mem::offset_of!(DeviceContextTable, device_context_copy_resource),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::UpdateSubresource",
        core::mem::offset_of!(DeviceContextTable, device_context_update_subresource),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::CopyStructureCount",
        core::mem::offset_of!(DeviceContextTable, device_context_copy_structure_count),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::ClearRenderTargetView",
        core::mem::offset_of!(DeviceContextTable, device_context_clear_render_target_view),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::ClearUnorderedAccessViewUint",
        core::mem::offset_of!(
            DeviceContextTable,
            device_context_clear_unordered_access_view_uint
        ),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::ClearUnorderedAccessViewFloat",
        core::mem::offset_of!(
            DeviceContextTable,
            device_context_clear_unordered_access_view_float
        ),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::ClearDepthStencilView",
        core::mem::offset_of!(DeviceContextTable, device_context_clear_depth_stencil_view),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::GenerateMips",
        core::mem::offset_of!(DeviceContextTable, device_context_generate_mips),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::SetResourceMinLOD",
        core::mem::offset_of!(DeviceContextTable, device_context_set_resource_min_lod),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::GetResourceMinLOD",
        core::mem::offset_of!(DeviceContextTable, device_context_get_resource_min_lod),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::ResolveSubresource",
        core::mem::offset_of!(DeviceContextTable, device_context_resolve_subresource),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::ExecuteCommandList",
        core::mem::offset_of!(DeviceContextTable, device_context_execute_command_list),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::HSSetShaderResources",
        core::mem::offset_of!(DeviceContextTable, device_context_hs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::HSSetShader",
        core::mem::offset_of!(DeviceContextTable, device_context_hs_set_shader),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::HSSetSamplers",
        core::mem::offset_of!(DeviceContextTable, device_context_hs_set_samplers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::HSSetConstantBuffers",
        core::mem::offset_of!(DeviceContextTable, device_context_hs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::DSSetShaderResources",
        core::mem::offset_of!(DeviceContextTable, device_context_ds_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::DSSetShader",
        core::mem::offset_of!(DeviceContextTable, device_context_ds_set_shader),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::DSSetSamplers",
        core::mem::offset_of!(DeviceContextTable, device_context_ds_set_samplers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::DSSetConstantBuffers",
        core::mem::offset_of!(DeviceContextTable, device_context_ds_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::CSSetShaderResources",
        core::mem::offset_of!(DeviceContextTable, device_context_cs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::CSSetUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContextTable,
            device_context_cs_set_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::CSSetShader",
        core::mem::offset_of!(DeviceContextTable, device_context_cs_set_shader),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::CSSetSamplers",
        core::mem::offset_of!(DeviceContextTable, device_context_cs_set_samplers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::CSSetConstantBuffers",
        core::mem::offset_of!(DeviceContextTable, device_context_cs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::VSGetConstantBuffers",
        core::mem::offset_of!(DeviceContextTable, device_context_vs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::PSGetShaderResources",
        core::mem::offset_of!(DeviceContextTable, device_context_ps_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::PSGetShader",
        core::mem::offset_of!(DeviceContextTable, device_context_ps_get_shader),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::PSGetSamplers",
        core::mem::offset_of!(DeviceContextTable, device_context_ps_get_samplers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::VSGetShader",
        core::mem::offset_of!(DeviceContextTable, device_context_vs_get_shader),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::PSGetConstantBuffers",
        core::mem::offset_of!(DeviceContextTable, device_context_ps_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::IAGetInputLayout",
        core::mem::offset_of!(DeviceContextTable, device_context_ia_get_input_layout),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::IAGetVertexBuffers",
        core::mem::offset_of!(DeviceContextTable, device_context_ia_get_vertex_buffers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::IAGetIndexBuffer",
        core::mem::offset_of!(DeviceContextTable, device_context_ia_get_index_buffer),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::GSGetConstantBuffers",
        core::mem::offset_of!(DeviceContextTable, device_context_gs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::GSGetShader",
        core::mem::offset_of!(DeviceContextTable, device_context_gs_get_shader),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::IAGetPrimitiveTopology",
        core::mem::offset_of!(DeviceContextTable, device_context_ia_get_primitive_topology),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::VSGetShaderResources",
        core::mem::offset_of!(DeviceContextTable, device_context_vs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::VSGetSamplers",
        core::mem::offset_of!(DeviceContextTable, device_context_vs_get_samplers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::GetPredication",
        core::mem::offset_of!(DeviceContextTable, device_context_get_predication),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::GSGetShaderResources",
        core::mem::offset_of!(DeviceContextTable, device_context_gs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::GSGetSamplers",
        core::mem::offset_of!(DeviceContextTable, device_context_gs_get_samplers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::OMGetRenderTargets",
        core::mem::offset_of!(DeviceContextTable, device_context_om_get_render_targets),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContextTable,
            device_context_om_get_render_targets_and_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::OMGetBlendState",
        core::mem::offset_of!(DeviceContextTable, device_context_om_get_blend_state),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::OMGetDepthStencilState",
        core::mem::offset_of!(
            DeviceContextTable,
            device_context_om_get_depth_stencil_state
        ),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::SOGetTargets",
        core::mem::offset_of!(DeviceContextTable, device_context_so_get_targets),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::RSGetState",
        core::mem::offset_of!(DeviceContextTable, device_context_rs_get_state),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::RSGetViewports",
        core::mem::offset_of!(DeviceContextTable, device_context_rs_get_viewports),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::RSGetScissorRects",
        core::mem::offset_of!(DeviceContextTable, device_context_rs_get_scissor_rects),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::HSGetShaderResources",
        core::mem::offset_of!(DeviceContextTable, device_context_hs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::HSGetShader",
        core::mem::offset_of!(DeviceContextTable, device_context_hs_get_shader),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::HSGetSamplers",
        core::mem::offset_of!(DeviceContextTable, device_context_hs_get_samplers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::HSGetConstantBuffers",
        core::mem::offset_of!(DeviceContextTable, device_context_hs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::DSGetShaderResources",
        core::mem::offset_of!(DeviceContextTable, device_context_ds_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::DSGetShader",
        core::mem::offset_of!(DeviceContextTable, device_context_ds_get_shader),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::DSGetSamplers",
        core::mem::offset_of!(DeviceContextTable, device_context_ds_get_samplers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::DSGetConstantBuffers",
        core::mem::offset_of!(DeviceContextTable, device_context_ds_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::CSGetShaderResources",
        core::mem::offset_of!(DeviceContextTable, device_context_cs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::CSGetUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContextTable,
            device_context_cs_get_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::CSGetShader",
        core::mem::offset_of!(DeviceContextTable, device_context_cs_get_shader),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::CSGetSamplers",
        core::mem::offset_of!(DeviceContextTable, device_context_cs_get_samplers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::CSGetConstantBuffers",
        core::mem::offset_of!(DeviceContextTable, device_context_cs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::ClearState",
        core::mem::offset_of!(DeviceContextTable, device_context_clear_state),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::Flush",
        core::mem::offset_of!(DeviceContextTable, device_context_flush),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::GetType",
        core::mem::offset_of!(DeviceContextTable, device_context_get_type),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::GetContextFlags",
        core::mem::offset_of!(DeviceContextTable, device_context_get_context_flags),
    ),
    (
        "ID3D11DeviceContext",
        "ID3D11DeviceContext::FinishCommandList",
        core::mem::offset_of!(DeviceContextTable, device_context_finish_command_list),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(DeviceContext1Table, device_child_get_device),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(DeviceContext1Table, device_child_get_private_data),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(DeviceContext1Table, device_child_set_private_data),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(DeviceContext1Table, device_child_set_private_data_interface),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::VSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext1Table, device_context_vs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::PSSetShaderResources",
        core::mem::offset_of!(DeviceContext1Table, device_context_ps_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::PSSetShader",
        core::mem::offset_of!(DeviceContext1Table, device_context_ps_set_shader),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::PSSetSamplers",
        core::mem::offset_of!(DeviceContext1Table, device_context_ps_set_samplers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::VSSetShader",
        core::mem::offset_of!(DeviceContext1Table, device_context_vs_set_shader),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::DrawIndexed",
        core::mem::offset_of!(DeviceContext1Table, device_context_draw_indexed),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::Draw",
        core::mem::offset_of!(DeviceContext1Table, device_context_draw),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::Map",
        core::mem::offset_of!(DeviceContext1Table, device_context_map),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::Unmap",
        core::mem::offset_of!(DeviceContext1Table, device_context_unmap),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::PSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext1Table, device_context_ps_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::IASetInputLayout",
        core::mem::offset_of!(DeviceContext1Table, device_context_ia_set_input_layout),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::IASetVertexBuffers",
        core::mem::offset_of!(DeviceContext1Table, device_context_ia_set_vertex_buffers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::IASetIndexBuffer",
        core::mem::offset_of!(DeviceContext1Table, device_context_ia_set_index_buffer),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::DrawIndexedInstanced",
        core::mem::offset_of!(DeviceContext1Table, device_context_draw_indexed_instanced),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::DrawInstanced",
        core::mem::offset_of!(DeviceContext1Table, device_context_draw_instanced),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::GSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext1Table, device_context_gs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::GSSetShader",
        core::mem::offset_of!(DeviceContext1Table, device_context_gs_set_shader),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::IASetPrimitiveTopology",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context_ia_set_primitive_topology
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::VSSetShaderResources",
        core::mem::offset_of!(DeviceContext1Table, device_context_vs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::VSSetSamplers",
        core::mem::offset_of!(DeviceContext1Table, device_context_vs_set_samplers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::Begin",
        core::mem::offset_of!(DeviceContext1Table, device_context_begin),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::End",
        core::mem::offset_of!(DeviceContext1Table, device_context_end),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::GetData",
        core::mem::offset_of!(DeviceContext1Table, device_context_get_data),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::SetPredication",
        core::mem::offset_of!(DeviceContext1Table, device_context_set_predication),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::GSSetShaderResources",
        core::mem::offset_of!(DeviceContext1Table, device_context_gs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::GSSetSamplers",
        core::mem::offset_of!(DeviceContext1Table, device_context_gs_set_samplers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::OMSetRenderTargets",
        core::mem::offset_of!(DeviceContext1Table, device_context_om_set_render_targets),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context_om_set_render_targets_and_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::OMSetBlendState",
        core::mem::offset_of!(DeviceContext1Table, device_context_om_set_blend_state),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::OMSetDepthStencilState",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context_om_set_depth_stencil_state
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::SOSetTargets",
        core::mem::offset_of!(DeviceContext1Table, device_context_so_set_targets),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::DrawAuto",
        core::mem::offset_of!(DeviceContext1Table, device_context_draw_auto),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::DrawIndexedInstancedIndirect",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context_draw_indexed_instanced_indirect
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::DrawInstancedIndirect",
        core::mem::offset_of!(DeviceContext1Table, device_context_draw_instanced_indirect),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::Dispatch",
        core::mem::offset_of!(DeviceContext1Table, device_context_dispatch),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::DispatchIndirect",
        core::mem::offset_of!(DeviceContext1Table, device_context_dispatch_indirect),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::RSSetState",
        core::mem::offset_of!(DeviceContext1Table, device_context_rs_set_state),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::RSSetViewports",
        core::mem::offset_of!(DeviceContext1Table, device_context_rs_set_viewports),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::RSSetScissorRects",
        core::mem::offset_of!(DeviceContext1Table, device_context_rs_set_scissor_rects),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::CopySubresourceRegion",
        core::mem::offset_of!(DeviceContext1Table, device_context_copy_subresource_region),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::CopyResource",
        core::mem::offset_of!(DeviceContext1Table, device_context_copy_resource),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::UpdateSubresource",
        core::mem::offset_of!(DeviceContext1Table, device_context_update_subresource),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::CopyStructureCount",
        core::mem::offset_of!(DeviceContext1Table, device_context_copy_structure_count),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::ClearRenderTargetView",
        core::mem::offset_of!(DeviceContext1Table, device_context_clear_render_target_view),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::ClearUnorderedAccessViewUint",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context_clear_unordered_access_view_uint
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::ClearUnorderedAccessViewFloat",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context_clear_unordered_access_view_float
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::ClearDepthStencilView",
        core::mem::offset_of!(DeviceContext1Table, device_context_clear_depth_stencil_view),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::GenerateMips",
        core::mem::offset_of!(DeviceContext1Table, device_context_generate_mips),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::SetResourceMinLOD",
        core::mem::offset_of!(DeviceContext1Table, device_context_set_resource_min_lod),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::GetResourceMinLOD",
        core::mem::offset_of!(DeviceContext1Table, device_context_get_resource_min_lod),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::ResolveSubresource",
        core::mem::offset_of!(DeviceContext1Table, device_context_resolve_subresource),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::ExecuteCommandList",
        core::mem::offset_of!(DeviceContext1Table, device_context_execute_command_list),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::HSSetShaderResources",
        core::mem::offset_of!(DeviceContext1Table, device_context_hs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::HSSetShader",
        core::mem::offset_of!(DeviceContext1Table, device_context_hs_set_shader),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::HSSetSamplers",
        core::mem::offset_of!(DeviceContext1Table, device_context_hs_set_samplers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::HSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext1Table, device_context_hs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::DSSetShaderResources",
        core::mem::offset_of!(DeviceContext1Table, device_context_ds_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::DSSetShader",
        core::mem::offset_of!(DeviceContext1Table, device_context_ds_set_shader),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::DSSetSamplers",
        core::mem::offset_of!(DeviceContext1Table, device_context_ds_set_samplers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::DSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext1Table, device_context_ds_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::CSSetShaderResources",
        core::mem::offset_of!(DeviceContext1Table, device_context_cs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::CSSetUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context_cs_set_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::CSSetShader",
        core::mem::offset_of!(DeviceContext1Table, device_context_cs_set_shader),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::CSSetSamplers",
        core::mem::offset_of!(DeviceContext1Table, device_context_cs_set_samplers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::CSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext1Table, device_context_cs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::VSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext1Table, device_context_vs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::PSGetShaderResources",
        core::mem::offset_of!(DeviceContext1Table, device_context_ps_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::PSGetShader",
        core::mem::offset_of!(DeviceContext1Table, device_context_ps_get_shader),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::PSGetSamplers",
        core::mem::offset_of!(DeviceContext1Table, device_context_ps_get_samplers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::VSGetShader",
        core::mem::offset_of!(DeviceContext1Table, device_context_vs_get_shader),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::PSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext1Table, device_context_ps_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::IAGetInputLayout",
        core::mem::offset_of!(DeviceContext1Table, device_context_ia_get_input_layout),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::IAGetVertexBuffers",
        core::mem::offset_of!(DeviceContext1Table, device_context_ia_get_vertex_buffers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::IAGetIndexBuffer",
        core::mem::offset_of!(DeviceContext1Table, device_context_ia_get_index_buffer),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::GSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext1Table, device_context_gs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::GSGetShader",
        core::mem::offset_of!(DeviceContext1Table, device_context_gs_get_shader),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::IAGetPrimitiveTopology",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context_ia_get_primitive_topology
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::VSGetShaderResources",
        core::mem::offset_of!(DeviceContext1Table, device_context_vs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::VSGetSamplers",
        core::mem::offset_of!(DeviceContext1Table, device_context_vs_get_samplers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::GetPredication",
        core::mem::offset_of!(DeviceContext1Table, device_context_get_predication),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::GSGetShaderResources",
        core::mem::offset_of!(DeviceContext1Table, device_context_gs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::GSGetSamplers",
        core::mem::offset_of!(DeviceContext1Table, device_context_gs_get_samplers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::OMGetRenderTargets",
        core::mem::offset_of!(DeviceContext1Table, device_context_om_get_render_targets),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context_om_get_render_targets_and_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::OMGetBlendState",
        core::mem::offset_of!(DeviceContext1Table, device_context_om_get_blend_state),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::OMGetDepthStencilState",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context_om_get_depth_stencil_state
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::SOGetTargets",
        core::mem::offset_of!(DeviceContext1Table, device_context_so_get_targets),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::RSGetState",
        core::mem::offset_of!(DeviceContext1Table, device_context_rs_get_state),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::RSGetViewports",
        core::mem::offset_of!(DeviceContext1Table, device_context_rs_get_viewports),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::RSGetScissorRects",
        core::mem::offset_of!(DeviceContext1Table, device_context_rs_get_scissor_rects),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::HSGetShaderResources",
        core::mem::offset_of!(DeviceContext1Table, device_context_hs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::HSGetShader",
        core::mem::offset_of!(DeviceContext1Table, device_context_hs_get_shader),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::HSGetSamplers",
        core::mem::offset_of!(DeviceContext1Table, device_context_hs_get_samplers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::HSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext1Table, device_context_hs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::DSGetShaderResources",
        core::mem::offset_of!(DeviceContext1Table, device_context_ds_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::DSGetShader",
        core::mem::offset_of!(DeviceContext1Table, device_context_ds_get_shader),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::DSGetSamplers",
        core::mem::offset_of!(DeviceContext1Table, device_context_ds_get_samplers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::DSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext1Table, device_context_ds_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::CSGetShaderResources",
        core::mem::offset_of!(DeviceContext1Table, device_context_cs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::CSGetUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context_cs_get_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::CSGetShader",
        core::mem::offset_of!(DeviceContext1Table, device_context_cs_get_shader),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::CSGetSamplers",
        core::mem::offset_of!(DeviceContext1Table, device_context_cs_get_samplers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::CSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext1Table, device_context_cs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::ClearState",
        core::mem::offset_of!(DeviceContext1Table, device_context_clear_state),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::Flush",
        core::mem::offset_of!(DeviceContext1Table, device_context_flush),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::GetType",
        core::mem::offset_of!(DeviceContext1Table, device_context_get_type),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::GetContextFlags",
        core::mem::offset_of!(DeviceContext1Table, device_context_get_context_flags),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext::FinishCommandList",
        core::mem::offset_of!(DeviceContext1Table, device_context_finish_command_list),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::CopySubresourceRegion1",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context1_copy_subresource_region1
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::UpdateSubresource1",
        core::mem::offset_of!(DeviceContext1Table, device_context1_update_subresource1),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::DiscardResource",
        core::mem::offset_of!(DeviceContext1Table, device_context1_discard_resource),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::DiscardView",
        core::mem::offset_of!(DeviceContext1Table, device_context1_discard_view),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::VSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context1_vs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::HSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context1_hs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::DSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context1_ds_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::GSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context1_gs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::PSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context1_ps_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::CSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context1_cs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::VSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context1_vs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::HSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context1_hs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::DSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context1_ds_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::GSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context1_gs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::PSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context1_ps_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::CSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context1_cs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::SwapDeviceContextState",
        core::mem::offset_of!(
            DeviceContext1Table,
            device_context1_swap_device_context_state
        ),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::ClearView",
        core::mem::offset_of!(DeviceContext1Table, device_context1_clear_view),
    ),
    (
        "ID3D11DeviceContext1",
        "ID3D11DeviceContext1::DiscardView1",
        core::mem::offset_of!(DeviceContext1Table, device_context1_discard_view1),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(DeviceContext2Table, device_child_get_device),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(DeviceContext2Table, device_child_get_private_data),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(DeviceContext2Table, device_child_set_private_data),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(DeviceContext2Table, device_child_set_private_data_interface),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::VSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext2Table, device_context_vs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::PSSetShaderResources",
        core::mem::offset_of!(DeviceContext2Table, device_context_ps_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::PSSetShader",
        core::mem::offset_of!(DeviceContext2Table, device_context_ps_set_shader),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::PSSetSamplers",
        core::mem::offset_of!(DeviceContext2Table, device_context_ps_set_samplers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::VSSetShader",
        core::mem::offset_of!(DeviceContext2Table, device_context_vs_set_shader),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::DrawIndexed",
        core::mem::offset_of!(DeviceContext2Table, device_context_draw_indexed),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::Draw",
        core::mem::offset_of!(DeviceContext2Table, device_context_draw),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::Map",
        core::mem::offset_of!(DeviceContext2Table, device_context_map),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::Unmap",
        core::mem::offset_of!(DeviceContext2Table, device_context_unmap),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::PSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext2Table, device_context_ps_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::IASetInputLayout",
        core::mem::offset_of!(DeviceContext2Table, device_context_ia_set_input_layout),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::IASetVertexBuffers",
        core::mem::offset_of!(DeviceContext2Table, device_context_ia_set_vertex_buffers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::IASetIndexBuffer",
        core::mem::offset_of!(DeviceContext2Table, device_context_ia_set_index_buffer),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::DrawIndexedInstanced",
        core::mem::offset_of!(DeviceContext2Table, device_context_draw_indexed_instanced),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::DrawInstanced",
        core::mem::offset_of!(DeviceContext2Table, device_context_draw_instanced),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::GSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext2Table, device_context_gs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::GSSetShader",
        core::mem::offset_of!(DeviceContext2Table, device_context_gs_set_shader),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::IASetPrimitiveTopology",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context_ia_set_primitive_topology
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::VSSetShaderResources",
        core::mem::offset_of!(DeviceContext2Table, device_context_vs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::VSSetSamplers",
        core::mem::offset_of!(DeviceContext2Table, device_context_vs_set_samplers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::Begin",
        core::mem::offset_of!(DeviceContext2Table, device_context_begin),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::End",
        core::mem::offset_of!(DeviceContext2Table, device_context_end),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::GetData",
        core::mem::offset_of!(DeviceContext2Table, device_context_get_data),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::SetPredication",
        core::mem::offset_of!(DeviceContext2Table, device_context_set_predication),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::GSSetShaderResources",
        core::mem::offset_of!(DeviceContext2Table, device_context_gs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::GSSetSamplers",
        core::mem::offset_of!(DeviceContext2Table, device_context_gs_set_samplers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::OMSetRenderTargets",
        core::mem::offset_of!(DeviceContext2Table, device_context_om_set_render_targets),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context_om_set_render_targets_and_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::OMSetBlendState",
        core::mem::offset_of!(DeviceContext2Table, device_context_om_set_blend_state),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::OMSetDepthStencilState",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context_om_set_depth_stencil_state
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::SOSetTargets",
        core::mem::offset_of!(DeviceContext2Table, device_context_so_set_targets),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::DrawAuto",
        core::mem::offset_of!(DeviceContext2Table, device_context_draw_auto),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::DrawIndexedInstancedIndirect",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context_draw_indexed_instanced_indirect
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::DrawInstancedIndirect",
        core::mem::offset_of!(DeviceContext2Table, device_context_draw_instanced_indirect),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::Dispatch",
        core::mem::offset_of!(DeviceContext2Table, device_context_dispatch),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::DispatchIndirect",
        core::mem::offset_of!(DeviceContext2Table, device_context_dispatch_indirect),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::RSSetState",
        core::mem::offset_of!(DeviceContext2Table, device_context_rs_set_state),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::RSSetViewports",
        core::mem::offset_of!(DeviceContext2Table, device_context_rs_set_viewports),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::RSSetScissorRects",
        core::mem::offset_of!(DeviceContext2Table, device_context_rs_set_scissor_rects),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::CopySubresourceRegion",
        core::mem::offset_of!(DeviceContext2Table, device_context_copy_subresource_region),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::CopyResource",
        core::mem::offset_of!(DeviceContext2Table, device_context_copy_resource),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::UpdateSubresource",
        core::mem::offset_of!(DeviceContext2Table, device_context_update_subresource),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::CopyStructureCount",
        core::mem::offset_of!(DeviceContext2Table, device_context_copy_structure_count),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::ClearRenderTargetView",
        core::mem::offset_of!(DeviceContext2Table, device_context_clear_render_target_view),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::ClearUnorderedAccessViewUint",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context_clear_unordered_access_view_uint
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::ClearUnorderedAccessViewFloat",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context_clear_unordered_access_view_float
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::ClearDepthStencilView",
        core::mem::offset_of!(DeviceContext2Table, device_context_clear_depth_stencil_view),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::GenerateMips",
        core::mem::offset_of!(DeviceContext2Table, device_context_generate_mips),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::SetResourceMinLOD",
        core::mem::offset_of!(DeviceContext2Table, device_context_set_resource_min_lod),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::GetResourceMinLOD",
        core::mem::offset_of!(DeviceContext2Table, device_context_get_resource_min_lod),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::ResolveSubresource",
        core::mem::offset_of!(DeviceContext2Table, device_context_resolve_subresource),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::ExecuteCommandList",
        core::mem::offset_of!(DeviceContext2Table, device_context_execute_command_list),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::HSSetShaderResources",
        core::mem::offset_of!(DeviceContext2Table, device_context_hs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::HSSetShader",
        core::mem::offset_of!(DeviceContext2Table, device_context_hs_set_shader),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::HSSetSamplers",
        core::mem::offset_of!(DeviceContext2Table, device_context_hs_set_samplers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::HSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext2Table, device_context_hs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::DSSetShaderResources",
        core::mem::offset_of!(DeviceContext2Table, device_context_ds_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::DSSetShader",
        core::mem::offset_of!(DeviceContext2Table, device_context_ds_set_shader),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::DSSetSamplers",
        core::mem::offset_of!(DeviceContext2Table, device_context_ds_set_samplers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::DSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext2Table, device_context_ds_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::CSSetShaderResources",
        core::mem::offset_of!(DeviceContext2Table, device_context_cs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::CSSetUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context_cs_set_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::CSSetShader",
        core::mem::offset_of!(DeviceContext2Table, device_context_cs_set_shader),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::CSSetSamplers",
        core::mem::offset_of!(DeviceContext2Table, device_context_cs_set_samplers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::CSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext2Table, device_context_cs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::VSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext2Table, device_context_vs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::PSGetShaderResources",
        core::mem::offset_of!(DeviceContext2Table, device_context_ps_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::PSGetShader",
        core::mem::offset_of!(DeviceContext2Table, device_context_ps_get_shader),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::PSGetSamplers",
        core::mem::offset_of!(DeviceContext2Table, device_context_ps_get_samplers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::VSGetShader",
        core::mem::offset_of!(DeviceContext2Table, device_context_vs_get_shader),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::PSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext2Table, device_context_ps_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::IAGetInputLayout",
        core::mem::offset_of!(DeviceContext2Table, device_context_ia_get_input_layout),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::IAGetVertexBuffers",
        core::mem::offset_of!(DeviceContext2Table, device_context_ia_get_vertex_buffers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::IAGetIndexBuffer",
        core::mem::offset_of!(DeviceContext2Table, device_context_ia_get_index_buffer),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::GSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext2Table, device_context_gs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::GSGetShader",
        core::mem::offset_of!(DeviceContext2Table, device_context_gs_get_shader),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::IAGetPrimitiveTopology",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context_ia_get_primitive_topology
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::VSGetShaderResources",
        core::mem::offset_of!(DeviceContext2Table, device_context_vs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::VSGetSamplers",
        core::mem::offset_of!(DeviceContext2Table, device_context_vs_get_samplers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::GetPredication",
        core::mem::offset_of!(DeviceContext2Table, device_context_get_predication),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::GSGetShaderResources",
        core::mem::offset_of!(DeviceContext2Table, device_context_gs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::GSGetSamplers",
        core::mem::offset_of!(DeviceContext2Table, device_context_gs_get_samplers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::OMGetRenderTargets",
        core::mem::offset_of!(DeviceContext2Table, device_context_om_get_render_targets),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context_om_get_render_targets_and_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::OMGetBlendState",
        core::mem::offset_of!(DeviceContext2Table, device_context_om_get_blend_state),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::OMGetDepthStencilState",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context_om_get_depth_stencil_state
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::SOGetTargets",
        core::mem::offset_of!(DeviceContext2Table, device_context_so_get_targets),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::RSGetState",
        core::mem::offset_of!(DeviceContext2Table, device_context_rs_get_state),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::RSGetViewports",
        core::mem::offset_of!(DeviceContext2Table, device_context_rs_get_viewports),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::RSGetScissorRects",
        core::mem::offset_of!(DeviceContext2Table, device_context_rs_get_scissor_rects),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::HSGetShaderResources",
        core::mem::offset_of!(DeviceContext2Table, device_context_hs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::HSGetShader",
        core::mem::offset_of!(DeviceContext2Table, device_context_hs_get_shader),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::HSGetSamplers",
        core::mem::offset_of!(DeviceContext2Table, device_context_hs_get_samplers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::HSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext2Table, device_context_hs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::DSGetShaderResources",
        core::mem::offset_of!(DeviceContext2Table, device_context_ds_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::DSGetShader",
        core::mem::offset_of!(DeviceContext2Table, device_context_ds_get_shader),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::DSGetSamplers",
        core::mem::offset_of!(DeviceContext2Table, device_context_ds_get_samplers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::DSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext2Table, device_context_ds_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::CSGetShaderResources",
        core::mem::offset_of!(DeviceContext2Table, device_context_cs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::CSGetUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context_cs_get_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::CSGetShader",
        core::mem::offset_of!(DeviceContext2Table, device_context_cs_get_shader),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::CSGetSamplers",
        core::mem::offset_of!(DeviceContext2Table, device_context_cs_get_samplers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::CSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext2Table, device_context_cs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::ClearState",
        core::mem::offset_of!(DeviceContext2Table, device_context_clear_state),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::Flush",
        core::mem::offset_of!(DeviceContext2Table, device_context_flush),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::GetType",
        core::mem::offset_of!(DeviceContext2Table, device_context_get_type),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::GetContextFlags",
        core::mem::offset_of!(DeviceContext2Table, device_context_get_context_flags),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext::FinishCommandList",
        core::mem::offset_of!(DeviceContext2Table, device_context_finish_command_list),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::CopySubresourceRegion1",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context1_copy_subresource_region1
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::UpdateSubresource1",
        core::mem::offset_of!(DeviceContext2Table, device_context1_update_subresource1),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::DiscardResource",
        core::mem::offset_of!(DeviceContext2Table, device_context1_discard_resource),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::DiscardView",
        core::mem::offset_of!(DeviceContext2Table, device_context1_discard_view),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::VSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context1_vs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::HSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context1_hs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::DSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context1_ds_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::GSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context1_gs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::PSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context1_ps_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::CSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context1_cs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::VSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context1_vs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::HSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context1_hs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::DSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context1_ds_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::GSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context1_gs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::PSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context1_ps_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::CSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context1_cs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::SwapDeviceContextState",
        core::mem::offset_of!(
            DeviceContext2Table,
            device_context1_swap_device_context_state
        ),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::ClearView",
        core::mem::offset_of!(DeviceContext2Table, device_context1_clear_view),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext1::DiscardView1",
        core::mem::offset_of!(DeviceContext2Table, device_context1_discard_view1),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext2::UpdateTileMappings",
        core::mem::offset_of!(DeviceContext2Table, device_context2_update_tile_mappings),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext2::CopyTileMappings",
        core::mem::offset_of!(DeviceContext2Table, device_context2_copy_tile_mappings),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext2::CopyTiles",
        core::mem::offset_of!(DeviceContext2Table, device_context2_copy_tiles),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext2::UpdateTiles",
        core::mem::offset_of!(DeviceContext2Table, device_context2_update_tiles),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext2::ResizeTilePool",
        core::mem::offset_of!(DeviceContext2Table, device_context2_resize_tile_pool),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext2::TiledResourceBarrier",
        core::mem::offset_of!(DeviceContext2Table, device_context2_tiled_resource_barrier),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext2::IsAnnotationEnabled",
        core::mem::offset_of!(DeviceContext2Table, device_context2_is_annotation_enabled),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext2::SetMarkerInt",
        core::mem::offset_of!(DeviceContext2Table, device_context2_set_marker_int),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext2::BeginEventInt",
        core::mem::offset_of!(DeviceContext2Table, device_context2_begin_event_int),
    ),
    (
        "ID3D11DeviceContext2",
        "ID3D11DeviceContext2::EndEvent",
        core::mem::offset_of!(DeviceContext2Table, device_context2_end_event),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(DeviceContext3Table, device_child_get_device),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(DeviceContext3Table, device_child_get_private_data),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(DeviceContext3Table, device_child_set_private_data),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(DeviceContext3Table, device_child_set_private_data_interface),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::VSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext3Table, device_context_vs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::PSSetShaderResources",
        core::mem::offset_of!(DeviceContext3Table, device_context_ps_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::PSSetShader",
        core::mem::offset_of!(DeviceContext3Table, device_context_ps_set_shader),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::PSSetSamplers",
        core::mem::offset_of!(DeviceContext3Table, device_context_ps_set_samplers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::VSSetShader",
        core::mem::offset_of!(DeviceContext3Table, device_context_vs_set_shader),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::DrawIndexed",
        core::mem::offset_of!(DeviceContext3Table, device_context_draw_indexed),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::Draw",
        core::mem::offset_of!(DeviceContext3Table, device_context_draw),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::Map",
        core::mem::offset_of!(DeviceContext3Table, device_context_map),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::Unmap",
        core::mem::offset_of!(DeviceContext3Table, device_context_unmap),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::PSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext3Table, device_context_ps_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::IASetInputLayout",
        core::mem::offset_of!(DeviceContext3Table, device_context_ia_set_input_layout),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::IASetVertexBuffers",
        core::mem::offset_of!(DeviceContext3Table, device_context_ia_set_vertex_buffers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::IASetIndexBuffer",
        core::mem::offset_of!(DeviceContext3Table, device_context_ia_set_index_buffer),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::DrawIndexedInstanced",
        core::mem::offset_of!(DeviceContext3Table, device_context_draw_indexed_instanced),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::DrawInstanced",
        core::mem::offset_of!(DeviceContext3Table, device_context_draw_instanced),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::GSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext3Table, device_context_gs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::GSSetShader",
        core::mem::offset_of!(DeviceContext3Table, device_context_gs_set_shader),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::IASetPrimitiveTopology",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context_ia_set_primitive_topology
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::VSSetShaderResources",
        core::mem::offset_of!(DeviceContext3Table, device_context_vs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::VSSetSamplers",
        core::mem::offset_of!(DeviceContext3Table, device_context_vs_set_samplers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::Begin",
        core::mem::offset_of!(DeviceContext3Table, device_context_begin),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::End",
        core::mem::offset_of!(DeviceContext3Table, device_context_end),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::GetData",
        core::mem::offset_of!(DeviceContext3Table, device_context_get_data),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::SetPredication",
        core::mem::offset_of!(DeviceContext3Table, device_context_set_predication),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::GSSetShaderResources",
        core::mem::offset_of!(DeviceContext3Table, device_context_gs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::GSSetSamplers",
        core::mem::offset_of!(DeviceContext3Table, device_context_gs_set_samplers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::OMSetRenderTargets",
        core::mem::offset_of!(DeviceContext3Table, device_context_om_set_render_targets),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context_om_set_render_targets_and_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::OMSetBlendState",
        core::mem::offset_of!(DeviceContext3Table, device_context_om_set_blend_state),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::OMSetDepthStencilState",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context_om_set_depth_stencil_state
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::SOSetTargets",
        core::mem::offset_of!(DeviceContext3Table, device_context_so_set_targets),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::DrawAuto",
        core::mem::offset_of!(DeviceContext3Table, device_context_draw_auto),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::DrawIndexedInstancedIndirect",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context_draw_indexed_instanced_indirect
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::DrawInstancedIndirect",
        core::mem::offset_of!(DeviceContext3Table, device_context_draw_instanced_indirect),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::Dispatch",
        core::mem::offset_of!(DeviceContext3Table, device_context_dispatch),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::DispatchIndirect",
        core::mem::offset_of!(DeviceContext3Table, device_context_dispatch_indirect),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::RSSetState",
        core::mem::offset_of!(DeviceContext3Table, device_context_rs_set_state),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::RSSetViewports",
        core::mem::offset_of!(DeviceContext3Table, device_context_rs_set_viewports),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::RSSetScissorRects",
        core::mem::offset_of!(DeviceContext3Table, device_context_rs_set_scissor_rects),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::CopySubresourceRegion",
        core::mem::offset_of!(DeviceContext3Table, device_context_copy_subresource_region),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::CopyResource",
        core::mem::offset_of!(DeviceContext3Table, device_context_copy_resource),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::UpdateSubresource",
        core::mem::offset_of!(DeviceContext3Table, device_context_update_subresource),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::CopyStructureCount",
        core::mem::offset_of!(DeviceContext3Table, device_context_copy_structure_count),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::ClearRenderTargetView",
        core::mem::offset_of!(DeviceContext3Table, device_context_clear_render_target_view),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::ClearUnorderedAccessViewUint",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context_clear_unordered_access_view_uint
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::ClearUnorderedAccessViewFloat",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context_clear_unordered_access_view_float
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::ClearDepthStencilView",
        core::mem::offset_of!(DeviceContext3Table, device_context_clear_depth_stencil_view),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::GenerateMips",
        core::mem::offset_of!(DeviceContext3Table, device_context_generate_mips),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::SetResourceMinLOD",
        core::mem::offset_of!(DeviceContext3Table, device_context_set_resource_min_lod),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::GetResourceMinLOD",
        core::mem::offset_of!(DeviceContext3Table, device_context_get_resource_min_lod),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::ResolveSubresource",
        core::mem::offset_of!(DeviceContext3Table, device_context_resolve_subresource),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::ExecuteCommandList",
        core::mem::offset_of!(DeviceContext3Table, device_context_execute_command_list),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::HSSetShaderResources",
        core::mem::offset_of!(DeviceContext3Table, device_context_hs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::HSSetShader",
        core::mem::offset_of!(DeviceContext3Table, device_context_hs_set_shader),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::HSSetSamplers",
        core::mem::offset_of!(DeviceContext3Table, device_context_hs_set_samplers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::HSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext3Table, device_context_hs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::DSSetShaderResources",
        core::mem::offset_of!(DeviceContext3Table, device_context_ds_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::DSSetShader",
        core::mem::offset_of!(DeviceContext3Table, device_context_ds_set_shader),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::DSSetSamplers",
        core::mem::offset_of!(DeviceContext3Table, device_context_ds_set_samplers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::DSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext3Table, device_context_ds_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::CSSetShaderResources",
        core::mem::offset_of!(DeviceContext3Table, device_context_cs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::CSSetUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context_cs_set_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::CSSetShader",
        core::mem::offset_of!(DeviceContext3Table, device_context_cs_set_shader),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::CSSetSamplers",
        core::mem::offset_of!(DeviceContext3Table, device_context_cs_set_samplers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::CSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext3Table, device_context_cs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::VSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext3Table, device_context_vs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::PSGetShaderResources",
        core::mem::offset_of!(DeviceContext3Table, device_context_ps_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::PSGetShader",
        core::mem::offset_of!(DeviceContext3Table, device_context_ps_get_shader),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::PSGetSamplers",
        core::mem::offset_of!(DeviceContext3Table, device_context_ps_get_samplers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::VSGetShader",
        core::mem::offset_of!(DeviceContext3Table, device_context_vs_get_shader),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::PSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext3Table, device_context_ps_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::IAGetInputLayout",
        core::mem::offset_of!(DeviceContext3Table, device_context_ia_get_input_layout),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::IAGetVertexBuffers",
        core::mem::offset_of!(DeviceContext3Table, device_context_ia_get_vertex_buffers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::IAGetIndexBuffer",
        core::mem::offset_of!(DeviceContext3Table, device_context_ia_get_index_buffer),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::GSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext3Table, device_context_gs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::GSGetShader",
        core::mem::offset_of!(DeviceContext3Table, device_context_gs_get_shader),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::IAGetPrimitiveTopology",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context_ia_get_primitive_topology
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::VSGetShaderResources",
        core::mem::offset_of!(DeviceContext3Table, device_context_vs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::VSGetSamplers",
        core::mem::offset_of!(DeviceContext3Table, device_context_vs_get_samplers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::GetPredication",
        core::mem::offset_of!(DeviceContext3Table, device_context_get_predication),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::GSGetShaderResources",
        core::mem::offset_of!(DeviceContext3Table, device_context_gs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::GSGetSamplers",
        core::mem::offset_of!(DeviceContext3Table, device_context_gs_get_samplers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::OMGetRenderTargets",
        core::mem::offset_of!(DeviceContext3Table, device_context_om_get_render_targets),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context_om_get_render_targets_and_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::OMGetBlendState",
        core::mem::offset_of!(DeviceContext3Table, device_context_om_get_blend_state),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::OMGetDepthStencilState",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context_om_get_depth_stencil_state
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::SOGetTargets",
        core::mem::offset_of!(DeviceContext3Table, device_context_so_get_targets),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::RSGetState",
        core::mem::offset_of!(DeviceContext3Table, device_context_rs_get_state),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::RSGetViewports",
        core::mem::offset_of!(DeviceContext3Table, device_context_rs_get_viewports),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::RSGetScissorRects",
        core::mem::offset_of!(DeviceContext3Table, device_context_rs_get_scissor_rects),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::HSGetShaderResources",
        core::mem::offset_of!(DeviceContext3Table, device_context_hs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::HSGetShader",
        core::mem::offset_of!(DeviceContext3Table, device_context_hs_get_shader),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::HSGetSamplers",
        core::mem::offset_of!(DeviceContext3Table, device_context_hs_get_samplers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::HSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext3Table, device_context_hs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::DSGetShaderResources",
        core::mem::offset_of!(DeviceContext3Table, device_context_ds_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::DSGetShader",
        core::mem::offset_of!(DeviceContext3Table, device_context_ds_get_shader),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::DSGetSamplers",
        core::mem::offset_of!(DeviceContext3Table, device_context_ds_get_samplers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::DSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext3Table, device_context_ds_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::CSGetShaderResources",
        core::mem::offset_of!(DeviceContext3Table, device_context_cs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::CSGetUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context_cs_get_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::CSGetShader",
        core::mem::offset_of!(DeviceContext3Table, device_context_cs_get_shader),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::CSGetSamplers",
        core::mem::offset_of!(DeviceContext3Table, device_context_cs_get_samplers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::CSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext3Table, device_context_cs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::ClearState",
        core::mem::offset_of!(DeviceContext3Table, device_context_clear_state),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::Flush",
        core::mem::offset_of!(DeviceContext3Table, device_context_flush),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::GetType",
        core::mem::offset_of!(DeviceContext3Table, device_context_get_type),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::GetContextFlags",
        core::mem::offset_of!(DeviceContext3Table, device_context_get_context_flags),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext::FinishCommandList",
        core::mem::offset_of!(DeviceContext3Table, device_context_finish_command_list),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::CopySubresourceRegion1",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context1_copy_subresource_region1
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::UpdateSubresource1",
        core::mem::offset_of!(DeviceContext3Table, device_context1_update_subresource1),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::DiscardResource",
        core::mem::offset_of!(DeviceContext3Table, device_context1_discard_resource),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::DiscardView",
        core::mem::offset_of!(DeviceContext3Table, device_context1_discard_view),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::VSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context1_vs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::HSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context1_hs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::DSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context1_ds_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::GSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context1_gs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::PSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context1_ps_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::CSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context1_cs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::VSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context1_vs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::HSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context1_hs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::DSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context1_ds_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::GSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context1_gs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::PSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context1_ps_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::CSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context1_cs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::SwapDeviceContextState",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context1_swap_device_context_state
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::ClearView",
        core::mem::offset_of!(DeviceContext3Table, device_context1_clear_view),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext1::DiscardView1",
        core::mem::offset_of!(DeviceContext3Table, device_context1_discard_view1),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext2::UpdateTileMappings",
        core::mem::offset_of!(DeviceContext3Table, device_context2_update_tile_mappings),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext2::CopyTileMappings",
        core::mem::offset_of!(DeviceContext3Table, device_context2_copy_tile_mappings),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext2::CopyTiles",
        core::mem::offset_of!(DeviceContext3Table, device_context2_copy_tiles),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext2::UpdateTiles",
        core::mem::offset_of!(DeviceContext3Table, device_context2_update_tiles),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext2::ResizeTilePool",
        core::mem::offset_of!(DeviceContext3Table, device_context2_resize_tile_pool),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext2::TiledResourceBarrier",
        core::mem::offset_of!(DeviceContext3Table, device_context2_tiled_resource_barrier),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext2::IsAnnotationEnabled",
        core::mem::offset_of!(DeviceContext3Table, device_context2_is_annotation_enabled),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext2::SetMarkerInt",
        core::mem::offset_of!(DeviceContext3Table, device_context2_set_marker_int),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext2::BeginEventInt",
        core::mem::offset_of!(DeviceContext3Table, device_context2_begin_event_int),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext2::EndEvent",
        core::mem::offset_of!(DeviceContext3Table, device_context2_end_event),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext3::Flush1",
        core::mem::offset_of!(DeviceContext3Table, device_context3_flush1),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext3::SetHardwareProtectionState",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context3_set_hardware_protection_state
        ),
    ),
    (
        "ID3D11DeviceContext3",
        "ID3D11DeviceContext3::GetHardwareProtectionState",
        core::mem::offset_of!(
            DeviceContext3Table,
            device_context3_get_hardware_protection_state
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(DeviceContext4Table, device_child_get_device),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(DeviceContext4Table, device_child_get_private_data),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(DeviceContext4Table, device_child_set_private_data),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(DeviceContext4Table, device_child_set_private_data_interface),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::VSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext4Table, device_context_vs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::PSSetShaderResources",
        core::mem::offset_of!(DeviceContext4Table, device_context_ps_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::PSSetShader",
        core::mem::offset_of!(DeviceContext4Table, device_context_ps_set_shader),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::PSSetSamplers",
        core::mem::offset_of!(DeviceContext4Table, device_context_ps_set_samplers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::VSSetShader",
        core::mem::offset_of!(DeviceContext4Table, device_context_vs_set_shader),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::DrawIndexed",
        core::mem::offset_of!(DeviceContext4Table, device_context_draw_indexed),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::Draw",
        core::mem::offset_of!(DeviceContext4Table, device_context_draw),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::Map",
        core::mem::offset_of!(DeviceContext4Table, device_context_map),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::Unmap",
        core::mem::offset_of!(DeviceContext4Table, device_context_unmap),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::PSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext4Table, device_context_ps_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::IASetInputLayout",
        core::mem::offset_of!(DeviceContext4Table, device_context_ia_set_input_layout),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::IASetVertexBuffers",
        core::mem::offset_of!(DeviceContext4Table, device_context_ia_set_vertex_buffers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::IASetIndexBuffer",
        core::mem::offset_of!(DeviceContext4Table, device_context_ia_set_index_buffer),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::DrawIndexedInstanced",
        core::mem::offset_of!(DeviceContext4Table, device_context_draw_indexed_instanced),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::DrawInstanced",
        core::mem::offset_of!(DeviceContext4Table, device_context_draw_instanced),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::GSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext4Table, device_context_gs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::GSSetShader",
        core::mem::offset_of!(DeviceContext4Table, device_context_gs_set_shader),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::IASetPrimitiveTopology",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context_ia_set_primitive_topology
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::VSSetShaderResources",
        core::mem::offset_of!(DeviceContext4Table, device_context_vs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::VSSetSamplers",
        core::mem::offset_of!(DeviceContext4Table, device_context_vs_set_samplers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::Begin",
        core::mem::offset_of!(DeviceContext4Table, device_context_begin),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::End",
        core::mem::offset_of!(DeviceContext4Table, device_context_end),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::GetData",
        core::mem::offset_of!(DeviceContext4Table, device_context_get_data),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::SetPredication",
        core::mem::offset_of!(DeviceContext4Table, device_context_set_predication),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::GSSetShaderResources",
        core::mem::offset_of!(DeviceContext4Table, device_context_gs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::GSSetSamplers",
        core::mem::offset_of!(DeviceContext4Table, device_context_gs_set_samplers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::OMSetRenderTargets",
        core::mem::offset_of!(DeviceContext4Table, device_context_om_set_render_targets),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context_om_set_render_targets_and_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::OMSetBlendState",
        core::mem::offset_of!(DeviceContext4Table, device_context_om_set_blend_state),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::OMSetDepthStencilState",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context_om_set_depth_stencil_state
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::SOSetTargets",
        core::mem::offset_of!(DeviceContext4Table, device_context_so_set_targets),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::DrawAuto",
        core::mem::offset_of!(DeviceContext4Table, device_context_draw_auto),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::DrawIndexedInstancedIndirect",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context_draw_indexed_instanced_indirect
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::DrawInstancedIndirect",
        core::mem::offset_of!(DeviceContext4Table, device_context_draw_instanced_indirect),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::Dispatch",
        core::mem::offset_of!(DeviceContext4Table, device_context_dispatch),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::DispatchIndirect",
        core::mem::offset_of!(DeviceContext4Table, device_context_dispatch_indirect),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::RSSetState",
        core::mem::offset_of!(DeviceContext4Table, device_context_rs_set_state),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::RSSetViewports",
        core::mem::offset_of!(DeviceContext4Table, device_context_rs_set_viewports),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::RSSetScissorRects",
        core::mem::offset_of!(DeviceContext4Table, device_context_rs_set_scissor_rects),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::CopySubresourceRegion",
        core::mem::offset_of!(DeviceContext4Table, device_context_copy_subresource_region),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::CopyResource",
        core::mem::offset_of!(DeviceContext4Table, device_context_copy_resource),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::UpdateSubresource",
        core::mem::offset_of!(DeviceContext4Table, device_context_update_subresource),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::CopyStructureCount",
        core::mem::offset_of!(DeviceContext4Table, device_context_copy_structure_count),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::ClearRenderTargetView",
        core::mem::offset_of!(DeviceContext4Table, device_context_clear_render_target_view),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::ClearUnorderedAccessViewUint",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context_clear_unordered_access_view_uint
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::ClearUnorderedAccessViewFloat",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context_clear_unordered_access_view_float
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::ClearDepthStencilView",
        core::mem::offset_of!(DeviceContext4Table, device_context_clear_depth_stencil_view),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::GenerateMips",
        core::mem::offset_of!(DeviceContext4Table, device_context_generate_mips),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::SetResourceMinLOD",
        core::mem::offset_of!(DeviceContext4Table, device_context_set_resource_min_lod),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::GetResourceMinLOD",
        core::mem::offset_of!(DeviceContext4Table, device_context_get_resource_min_lod),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::ResolveSubresource",
        core::mem::offset_of!(DeviceContext4Table, device_context_resolve_subresource),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::ExecuteCommandList",
        core::mem::offset_of!(DeviceContext4Table, device_context_execute_command_list),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::HSSetShaderResources",
        core::mem::offset_of!(DeviceContext4Table, device_context_hs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::HSSetShader",
        core::mem::offset_of!(DeviceContext4Table, device_context_hs_set_shader),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::HSSetSamplers",
        core::mem::offset_of!(DeviceContext4Table, device_context_hs_set_samplers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::HSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext4Table, device_context_hs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::DSSetShaderResources",
        core::mem::offset_of!(DeviceContext4Table, device_context_ds_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::DSSetShader",
        core::mem::offset_of!(DeviceContext4Table, device_context_ds_set_shader),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::DSSetSamplers",
        core::mem::offset_of!(DeviceContext4Table, device_context_ds_set_samplers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::DSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext4Table, device_context_ds_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::CSSetShaderResources",
        core::mem::offset_of!(DeviceContext4Table, device_context_cs_set_shader_resources),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::CSSetUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context_cs_set_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::CSSetShader",
        core::mem::offset_of!(DeviceContext4Table, device_context_cs_set_shader),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::CSSetSamplers",
        core::mem::offset_of!(DeviceContext4Table, device_context_cs_set_samplers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::CSSetConstantBuffers",
        core::mem::offset_of!(DeviceContext4Table, device_context_cs_set_constant_buffers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::VSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext4Table, device_context_vs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::PSGetShaderResources",
        core::mem::offset_of!(DeviceContext4Table, device_context_ps_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::PSGetShader",
        core::mem::offset_of!(DeviceContext4Table, device_context_ps_get_shader),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::PSGetSamplers",
        core::mem::offset_of!(DeviceContext4Table, device_context_ps_get_samplers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::VSGetShader",
        core::mem::offset_of!(DeviceContext4Table, device_context_vs_get_shader),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::PSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext4Table, device_context_ps_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::IAGetInputLayout",
        core::mem::offset_of!(DeviceContext4Table, device_context_ia_get_input_layout),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::IAGetVertexBuffers",
        core::mem::offset_of!(DeviceContext4Table, device_context_ia_get_vertex_buffers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::IAGetIndexBuffer",
        core::mem::offset_of!(DeviceContext4Table, device_context_ia_get_index_buffer),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::GSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext4Table, device_context_gs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::GSGetShader",
        core::mem::offset_of!(DeviceContext4Table, device_context_gs_get_shader),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::IAGetPrimitiveTopology",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context_ia_get_primitive_topology
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::VSGetShaderResources",
        core::mem::offset_of!(DeviceContext4Table, device_context_vs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::VSGetSamplers",
        core::mem::offset_of!(DeviceContext4Table, device_context_vs_get_samplers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::GetPredication",
        core::mem::offset_of!(DeviceContext4Table, device_context_get_predication),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::GSGetShaderResources",
        core::mem::offset_of!(DeviceContext4Table, device_context_gs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::GSGetSamplers",
        core::mem::offset_of!(DeviceContext4Table, device_context_gs_get_samplers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::OMGetRenderTargets",
        core::mem::offset_of!(DeviceContext4Table, device_context_om_get_render_targets),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context_om_get_render_targets_and_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::OMGetBlendState",
        core::mem::offset_of!(DeviceContext4Table, device_context_om_get_blend_state),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::OMGetDepthStencilState",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context_om_get_depth_stencil_state
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::SOGetTargets",
        core::mem::offset_of!(DeviceContext4Table, device_context_so_get_targets),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::RSGetState",
        core::mem::offset_of!(DeviceContext4Table, device_context_rs_get_state),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::RSGetViewports",
        core::mem::offset_of!(DeviceContext4Table, device_context_rs_get_viewports),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::RSGetScissorRects",
        core::mem::offset_of!(DeviceContext4Table, device_context_rs_get_scissor_rects),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::HSGetShaderResources",
        core::mem::offset_of!(DeviceContext4Table, device_context_hs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::HSGetShader",
        core::mem::offset_of!(DeviceContext4Table, device_context_hs_get_shader),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::HSGetSamplers",
        core::mem::offset_of!(DeviceContext4Table, device_context_hs_get_samplers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::HSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext4Table, device_context_hs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::DSGetShaderResources",
        core::mem::offset_of!(DeviceContext4Table, device_context_ds_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::DSGetShader",
        core::mem::offset_of!(DeviceContext4Table, device_context_ds_get_shader),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::DSGetSamplers",
        core::mem::offset_of!(DeviceContext4Table, device_context_ds_get_samplers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::DSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext4Table, device_context_ds_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::CSGetShaderResources",
        core::mem::offset_of!(DeviceContext4Table, device_context_cs_get_shader_resources),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::CSGetUnorderedAccessViews",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context_cs_get_unordered_access_views
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::CSGetShader",
        core::mem::offset_of!(DeviceContext4Table, device_context_cs_get_shader),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::CSGetSamplers",
        core::mem::offset_of!(DeviceContext4Table, device_context_cs_get_samplers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::CSGetConstantBuffers",
        core::mem::offset_of!(DeviceContext4Table, device_context_cs_get_constant_buffers),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::ClearState",
        core::mem::offset_of!(DeviceContext4Table, device_context_clear_state),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::Flush",
        core::mem::offset_of!(DeviceContext4Table, device_context_flush),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::GetType",
        core::mem::offset_of!(DeviceContext4Table, device_context_get_type),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::GetContextFlags",
        core::mem::offset_of!(DeviceContext4Table, device_context_get_context_flags),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext::FinishCommandList",
        core::mem::offset_of!(DeviceContext4Table, device_context_finish_command_list),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::CopySubresourceRegion1",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context1_copy_subresource_region1
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::UpdateSubresource1",
        core::mem::offset_of!(DeviceContext4Table, device_context1_update_subresource1),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::DiscardResource",
        core::mem::offset_of!(DeviceContext4Table, device_context1_discard_resource),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::DiscardView",
        core::mem::offset_of!(DeviceContext4Table, device_context1_discard_view),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::VSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context1_vs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::HSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context1_hs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::DSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context1_ds_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::GSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context1_gs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::PSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context1_ps_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::CSSetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context1_cs_set_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::VSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context1_vs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::HSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context1_hs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::DSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context1_ds_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::GSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context1_gs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::PSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context1_ps_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::CSGetConstantBuffers1",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context1_cs_get_constant_buffers1
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::SwapDeviceContextState",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context1_swap_device_context_state
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::ClearView",
        core::mem::offset_of!(DeviceContext4Table, device_context1_clear_view),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext1::DiscardView1",
        core::mem::offset_of!(DeviceContext4Table, device_context1_discard_view1),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext2::UpdateTileMappings",
        core::mem::offset_of!(DeviceContext4Table, device_context2_update_tile_mappings),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext2::CopyTileMappings",
        core::mem::offset_of!(DeviceContext4Table, device_context2_copy_tile_mappings),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext2::CopyTiles",
        core::mem::offset_of!(DeviceContext4Table, device_context2_copy_tiles),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext2::UpdateTiles",
        core::mem::offset_of!(DeviceContext4Table, device_context2_update_tiles),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext2::ResizeTilePool",
        core::mem::offset_of!(DeviceContext4Table, device_context2_resize_tile_pool),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext2::TiledResourceBarrier",
        core::mem::offset_of!(DeviceContext4Table, device_context2_tiled_resource_barrier),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext2::IsAnnotationEnabled",
        core::mem::offset_of!(DeviceContext4Table, device_context2_is_annotation_enabled),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext2::SetMarkerInt",
        core::mem::offset_of!(DeviceContext4Table, device_context2_set_marker_int),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext2::BeginEventInt",
        core::mem::offset_of!(DeviceContext4Table, device_context2_begin_event_int),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext2::EndEvent",
        core::mem::offset_of!(DeviceContext4Table, device_context2_end_event),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext3::Flush1",
        core::mem::offset_of!(DeviceContext4Table, device_context3_flush1),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext3::SetHardwareProtectionState",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context3_set_hardware_protection_state
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext3::GetHardwareProtectionState",
        core::mem::offset_of!(
            DeviceContext4Table,
            device_context3_get_hardware_protection_state
        ),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext4::Signal",
        core::mem::offset_of!(DeviceContext4Table, device_context4_signal),
    ),
    (
        "ID3D11DeviceContext4",
        "ID3D11DeviceContext4::Wait",
        core::mem::offset_of!(DeviceContext4Table, device_context4_wait),
    ),
    (
        "ID3D11DomainShader",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(DomainShaderTable, device_child_get_device),
    ),
    (
        "ID3D11DomainShader",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(DomainShaderTable, device_child_get_private_data),
    ),
    (
        "ID3D11DomainShader",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(DomainShaderTable, device_child_set_private_data),
    ),
    (
        "ID3D11DomainShader",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(DomainShaderTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Fence",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(FenceTable, device_child_get_device),
    ),
    (
        "ID3D11Fence",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(FenceTable, device_child_get_private_data),
    ),
    (
        "ID3D11Fence",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(FenceTable, device_child_set_private_data),
    ),
    (
        "ID3D11Fence",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(FenceTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Fence",
        "ID3D11Fence::CreateSharedHandle",
        core::mem::offset_of!(FenceTable, fence_create_shared_handle),
    ),
    (
        "ID3D11Fence",
        "ID3D11Fence::GetCompletedValue",
        core::mem::offset_of!(FenceTable, fence_get_completed_value),
    ),
    (
        "ID3D11Fence",
        "ID3D11Fence::SetEventOnCompletion",
        core::mem::offset_of!(FenceTable, fence_set_event_on_completion),
    ),
    (
        "ID3D11GeometryShader",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(GeometryShaderTable, device_child_get_device),
    ),
    (
        "ID3D11GeometryShader",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(GeometryShaderTable, device_child_get_private_data),
    ),
    (
        "ID3D11GeometryShader",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(GeometryShaderTable, device_child_set_private_data),
    ),
    (
        "ID3D11GeometryShader",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(GeometryShaderTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11HullShader",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(HullShaderTable, device_child_get_device),
    ),
    (
        "ID3D11HullShader",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(HullShaderTable, device_child_get_private_data),
    ),
    (
        "ID3D11HullShader",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(HullShaderTable, device_child_set_private_data),
    ),
    (
        "ID3D11HullShader",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(HullShaderTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::SetMessageCountLimit",
        core::mem::offset_of!(InfoQueueTable, info_queue_set_message_count_limit),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::ClearStoredMessages",
        core::mem::offset_of!(InfoQueueTable, info_queue_clear_stored_messages),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::GetMessage",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_message),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::GetNumMessagesAllowedByStorageFilter",
        core::mem::offset_of!(
            InfoQueueTable,
            info_queue_get_num_messages_allowed_by_storage_filter
        ),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::GetNumMessagesDeniedByStorageFilter",
        core::mem::offset_of!(
            InfoQueueTable,
            info_queue_get_num_messages_denied_by_storage_filter
        ),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::GetNumStoredMessages",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_num_stored_messages),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::GetNumStoredMessagesAllowedByRetrievalFilter",
        core::mem::offset_of!(
            InfoQueueTable,
            info_queue_get_num_stored_messages_allowed_by_retrieval_filter
        ),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::GetNumMessagesDiscardedByMessageCountLimit",
        core::mem::offset_of!(
            InfoQueueTable,
            info_queue_get_num_messages_discarded_by_message_count_limit
        ),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::GetMessageCountLimit",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_message_count_limit),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::AddStorageFilterEntries",
        core::mem::offset_of!(InfoQueueTable, info_queue_add_storage_filter_entries),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::GetStorageFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_storage_filter),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::ClearStorageFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_clear_storage_filter),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::PushEmptyStorageFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_push_empty_storage_filter),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::PushCopyOfStorageFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_push_copy_of_storage_filter),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::PushStorageFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_push_storage_filter),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::PopStorageFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_pop_storage_filter),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::GetStorageFilterStackSize",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_storage_filter_stack_size),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::AddRetrievalFilterEntries",
        core::mem::offset_of!(InfoQueueTable, info_queue_add_retrieval_filter_entries),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::GetRetrievalFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_retrieval_filter),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::ClearRetrievalFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_clear_retrieval_filter),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::PushEmptyRetrievalFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_push_empty_retrieval_filter),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::PushCopyOfRetrievalFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_push_copy_of_retrieval_filter),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::PushRetrievalFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_push_retrieval_filter),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::PopRetrievalFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_pop_retrieval_filter),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::GetRetrievalFilterStackSize",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_retrieval_filter_stack_size),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::AddMessage",
        core::mem::offset_of!(InfoQueueTable, info_queue_add_message),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::AddApplicationMessage",
        core::mem::offset_of!(InfoQueueTable, info_queue_add_application_message),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::SetBreakOnCategory",
        core::mem::offset_of!(InfoQueueTable, info_queue_set_break_on_category),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::SetBreakOnSeverity",
        core::mem::offset_of!(InfoQueueTable, info_queue_set_break_on_severity),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::SetBreakOnID",
        core::mem::offset_of!(InfoQueueTable, info_queue_set_break_on_id),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::GetBreakOnCategory",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_break_on_category),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::GetBreakOnSeverity",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_break_on_severity),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::GetBreakOnID",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_break_on_id),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::SetMuteDebugOutput",
        core::mem::offset_of!(InfoQueueTable, info_queue_set_mute_debug_output),
    ),
    (
        "ID3D11InfoQueue",
        "ID3D11InfoQueue::GetMuteDebugOutput",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_mute_debug_output),
    ),
    (
        "ID3D11InputLayout",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(InputLayoutTable, device_child_get_device),
    ),
    (
        "ID3D11InputLayout",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(InputLayoutTable, device_child_get_private_data),
    ),
    (
        "ID3D11InputLayout",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(InputLayoutTable, device_child_set_private_data),
    ),
    (
        "ID3D11InputLayout",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(InputLayoutTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Multithread",
        "ID3D11Multithread::Enter",
        core::mem::offset_of!(MultithreadTable, multithread_enter),
    ),
    (
        "ID3D11Multithread",
        "ID3D11Multithread::Leave",
        core::mem::offset_of!(MultithreadTable, multithread_leave),
    ),
    (
        "ID3D11Multithread",
        "ID3D11Multithread::SetMultithreadProtected",
        core::mem::offset_of!(MultithreadTable, multithread_set_multithread_protected),
    ),
    (
        "ID3D11Multithread",
        "ID3D11Multithread::GetMultithreadProtected",
        core::mem::offset_of!(MultithreadTable, multithread_get_multithread_protected),
    ),
    (
        "ID3D11PixelShader",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(PixelShaderTable, device_child_get_device),
    ),
    (
        "ID3D11PixelShader",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(PixelShaderTable, device_child_get_private_data),
    ),
    (
        "ID3D11PixelShader",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(PixelShaderTable, device_child_set_private_data),
    ),
    (
        "ID3D11PixelShader",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(PixelShaderTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Predicate",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(PredicateTable, device_child_get_device),
    ),
    (
        "ID3D11Predicate",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(PredicateTable, device_child_get_private_data),
    ),
    (
        "ID3D11Predicate",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(PredicateTable, device_child_set_private_data),
    ),
    (
        "ID3D11Predicate",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(PredicateTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Predicate",
        "ID3D11Asynchronous::GetDataSize",
        core::mem::offset_of!(PredicateTable, asynchronous_get_data_size),
    ),
    (
        "ID3D11Predicate",
        "ID3D11Query::GetDesc",
        core::mem::offset_of!(PredicateTable, query_get_desc),
    ),
    (
        "ID3D11Query",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(QueryTable, device_child_get_device),
    ),
    (
        "ID3D11Query",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(QueryTable, device_child_get_private_data),
    ),
    (
        "ID3D11Query",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(QueryTable, device_child_set_private_data),
    ),
    (
        "ID3D11Query",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(QueryTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Query",
        "ID3D11Asynchronous::GetDataSize",
        core::mem::offset_of!(QueryTable, asynchronous_get_data_size),
    ),
    (
        "ID3D11Query",
        "ID3D11Query::GetDesc",
        core::mem::offset_of!(QueryTable, query_get_desc),
    ),
    (
        "ID3D11Query1",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(Query1Table, device_child_get_device),
    ),
    (
        "ID3D11Query1",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(Query1Table, device_child_get_private_data),
    ),
    (
        "ID3D11Query1",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(Query1Table, device_child_set_private_data),
    ),
    (
        "ID3D11Query1",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(Query1Table, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Query1",
        "ID3D11Asynchronous::GetDataSize",
        core::mem::offset_of!(Query1Table, asynchronous_get_data_size),
    ),
    (
        "ID3D11Query1",
        "ID3D11Query::GetDesc",
        core::mem::offset_of!(Query1Table, query_get_desc),
    ),
    (
        "ID3D11Query1",
        "ID3D11Query1::GetDesc1",
        core::mem::offset_of!(Query1Table, query1_get_desc1),
    ),
    (
        "ID3D11RasterizerState",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(RasterizerStateTable, device_child_get_device),
    ),
    (
        "ID3D11RasterizerState",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(RasterizerStateTable, device_child_get_private_data),
    ),
    (
        "ID3D11RasterizerState",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(RasterizerStateTable, device_child_set_private_data),
    ),
    (
        "ID3D11RasterizerState",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            RasterizerStateTable,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11RasterizerState",
        "ID3D11RasterizerState::GetDesc",
        core::mem::offset_of!(RasterizerStateTable, rasterizer_state_get_desc),
    ),
    (
        "ID3D11RasterizerState1",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(RasterizerState1Table, device_child_get_device),
    ),
    (
        "ID3D11RasterizerState1",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(RasterizerState1Table, device_child_get_private_data),
    ),
    (
        "ID3D11RasterizerState1",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(RasterizerState1Table, device_child_set_private_data),
    ),
    (
        "ID3D11RasterizerState1",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            RasterizerState1Table,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11RasterizerState1",
        "ID3D11RasterizerState::GetDesc",
        core::mem::offset_of!(RasterizerState1Table, rasterizer_state_get_desc),
    ),
    (
        "ID3D11RasterizerState1",
        "ID3D11RasterizerState1::GetDesc1",
        core::mem::offset_of!(RasterizerState1Table, rasterizer_state1_get_desc1),
    ),
    (
        "ID3D11RasterizerState2",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(RasterizerState2Table, device_child_get_device),
    ),
    (
        "ID3D11RasterizerState2",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(RasterizerState2Table, device_child_get_private_data),
    ),
    (
        "ID3D11RasterizerState2",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(RasterizerState2Table, device_child_set_private_data),
    ),
    (
        "ID3D11RasterizerState2",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            RasterizerState2Table,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11RasterizerState2",
        "ID3D11RasterizerState::GetDesc",
        core::mem::offset_of!(RasterizerState2Table, rasterizer_state_get_desc),
    ),
    (
        "ID3D11RasterizerState2",
        "ID3D11RasterizerState1::GetDesc1",
        core::mem::offset_of!(RasterizerState2Table, rasterizer_state1_get_desc1),
    ),
    (
        "ID3D11RasterizerState2",
        "ID3D11RasterizerState2::GetDesc2",
        core::mem::offset_of!(RasterizerState2Table, rasterizer_state2_get_desc2),
    ),
    (
        "ID3D11RefDefaultTrackingOptions",
        "ID3D11RefDefaultTrackingOptions::SetTrackingOptions",
        core::mem::offset_of!(
            RefDefaultTrackingOptionsTable,
            ref_default_tracking_options_set_tracking_options
        ),
    ),
    (
        "ID3D11RefTrackingOptions",
        "ID3D11RefTrackingOptions::SetTrackingOptions",
        core::mem::offset_of!(
            RefTrackingOptionsTable,
            ref_tracking_options_set_tracking_options
        ),
    ),
    (
        "ID3D11RenderTargetView",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(RenderTargetViewTable, device_child_get_device),
    ),
    (
        "ID3D11RenderTargetView",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(RenderTargetViewTable, device_child_get_private_data),
    ),
    (
        "ID3D11RenderTargetView",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(RenderTargetViewTable, device_child_set_private_data),
    ),
    (
        "ID3D11RenderTargetView",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            RenderTargetViewTable,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11RenderTargetView",
        "ID3D11View::GetResource",
        core::mem::offset_of!(RenderTargetViewTable, view_get_resource),
    ),
    (
        "ID3D11RenderTargetView",
        "ID3D11RenderTargetView::GetDesc",
        core::mem::offset_of!(RenderTargetViewTable, render_target_view_get_desc),
    ),
    (
        "ID3D11RenderTargetView1",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(RenderTargetView1Table, device_child_get_device),
    ),
    (
        "ID3D11RenderTargetView1",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(RenderTargetView1Table, device_child_get_private_data),
    ),
    (
        "ID3D11RenderTargetView1",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(RenderTargetView1Table, device_child_set_private_data),
    ),
    (
        "ID3D11RenderTargetView1",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            RenderTargetView1Table,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11RenderTargetView1",
        "ID3D11View::GetResource",
        core::mem::offset_of!(RenderTargetView1Table, view_get_resource),
    ),
    (
        "ID3D11RenderTargetView1",
        "ID3D11RenderTargetView::GetDesc",
        core::mem::offset_of!(RenderTargetView1Table, render_target_view_get_desc),
    ),
    (
        "ID3D11RenderTargetView1",
        "ID3D11RenderTargetView1::GetDesc1",
        core::mem::offset_of!(RenderTargetView1Table, render_target_view1_get_desc1),
    ),
    (
        "ID3D11Resource",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(ResourceTable, device_child_get_device),
    ),
    (
        "ID3D11Resource",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(ResourceTable, device_child_get_private_data),
    ),
    (
        "ID3D11Resource",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(ResourceTable, device_child_set_private_data),
    ),
    (
        "ID3D11Resource",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(ResourceTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Resource",
        "ID3D11Resource::GetType",
        core::mem::offset_of!(ResourceTable, resource_get_type),
    ),
    (
        "ID3D11Resource",
        "ID3D11Resource::SetEvictionPriority",
        core::mem::offset_of!(ResourceTable, resource_set_eviction_priority),
    ),
    (
        "ID3D11Resource",
        "ID3D11Resource::GetEvictionPriority",
        core::mem::offset_of!(ResourceTable, resource_get_eviction_priority),
    ),
    (
        "ID3D11SamplerState",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(SamplerStateTable, device_child_get_device),
    ),
    (
        "ID3D11SamplerState",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(SamplerStateTable, device_child_get_private_data),
    ),
    (
        "ID3D11SamplerState",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(SamplerStateTable, device_child_set_private_data),
    ),
    (
        "ID3D11SamplerState",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(SamplerStateTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11SamplerState",
        "ID3D11SamplerState::GetDesc",
        core::mem::offset_of!(SamplerStateTable, sampler_state_get_desc),
    ),
    (
        "ID3D11ShaderResourceView",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(ShaderResourceViewTable, device_child_get_device),
    ),
    (
        "ID3D11ShaderResourceView",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(ShaderResourceViewTable, device_child_get_private_data),
    ),
    (
        "ID3D11ShaderResourceView",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(ShaderResourceViewTable, device_child_set_private_data),
    ),
    (
        "ID3D11ShaderResourceView",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            ShaderResourceViewTable,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11ShaderResourceView",
        "ID3D11View::GetResource",
        core::mem::offset_of!(ShaderResourceViewTable, view_get_resource),
    ),
    (
        "ID3D11ShaderResourceView",
        "ID3D11ShaderResourceView::GetDesc",
        core::mem::offset_of!(ShaderResourceViewTable, shader_resource_view_get_desc),
    ),
    (
        "ID3D11ShaderResourceView1",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(ShaderResourceView1Table, device_child_get_device),
    ),
    (
        "ID3D11ShaderResourceView1",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(ShaderResourceView1Table, device_child_get_private_data),
    ),
    (
        "ID3D11ShaderResourceView1",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(ShaderResourceView1Table, device_child_set_private_data),
    ),
    (
        "ID3D11ShaderResourceView1",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            ShaderResourceView1Table,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11ShaderResourceView1",
        "ID3D11View::GetResource",
        core::mem::offset_of!(ShaderResourceView1Table, view_get_resource),
    ),
    (
        "ID3D11ShaderResourceView1",
        "ID3D11ShaderResourceView::GetDesc",
        core::mem::offset_of!(ShaderResourceView1Table, shader_resource_view_get_desc),
    ),
    (
        "ID3D11ShaderResourceView1",
        "ID3D11ShaderResourceView1::GetDesc1",
        core::mem::offset_of!(ShaderResourceView1Table, shader_resource_view1_get_desc1),
    ),
    (
        "ID3D11ShaderTrace",
        "ID3D11ShaderTrace::TraceReady",
        core::mem::offset_of!(ShaderTraceTable, shader_trace_trace_ready),
    ),
    (
        "ID3D11ShaderTrace",
        "ID3D11ShaderTrace::ResetTrace",
        core::mem::offset_of!(ShaderTraceTable, shader_trace_reset_trace),
    ),
    (
        "ID3D11ShaderTrace",
        "ID3D11ShaderTrace::GetTraceStats",
        core::mem::offset_of!(ShaderTraceTable, shader_trace_get_trace_stats),
    ),
    (
        "ID3D11ShaderTrace",
        "ID3D11ShaderTrace::PSSelectStamp",
        core::mem::offset_of!(ShaderTraceTable, shader_trace_ps_select_stamp),
    ),
    (
        "ID3D11ShaderTrace",
        "ID3D11ShaderTrace::GetInitialRegisterContents",
        core::mem::offset_of!(ShaderTraceTable, shader_trace_get_initial_register_contents),
    ),
    (
        "ID3D11ShaderTrace",
        "ID3D11ShaderTrace::GetStep",
        core::mem::offset_of!(ShaderTraceTable, shader_trace_get_step),
    ),
    (
        "ID3D11ShaderTrace",
        "ID3D11ShaderTrace::GetWrittenRegister",
        core::mem::offset_of!(ShaderTraceTable, shader_trace_get_written_register),
    ),
    (
        "ID3D11ShaderTrace",
        "ID3D11ShaderTrace::GetReadRegister",
        core::mem::offset_of!(ShaderTraceTable, shader_trace_get_read_register),
    ),
    (
        "ID3D11ShaderTraceFactory",
        "ID3D11ShaderTraceFactory::CreateShaderTrace",
        core::mem::offset_of!(
            ShaderTraceFactoryTable,
            shader_trace_factory_create_shader_trace
        ),
    ),
    (
        "ID3D11SwitchToRef",
        "ID3D11SwitchToRef::SetUseRef",
        core::mem::offset_of!(SwitchToRefTable, switch_to_ref_set_use_ref),
    ),
    (
        "ID3D11SwitchToRef",
        "ID3D11SwitchToRef::GetUseRef",
        core::mem::offset_of!(SwitchToRefTable, switch_to_ref_get_use_ref),
    ),
    (
        "ID3D11Texture1D",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(Texture1DTable, device_child_get_device),
    ),
    (
        "ID3D11Texture1D",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(Texture1DTable, device_child_get_private_data),
    ),
    (
        "ID3D11Texture1D",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(Texture1DTable, device_child_set_private_data),
    ),
    (
        "ID3D11Texture1D",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(Texture1DTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Texture1D",
        "ID3D11Resource::GetType",
        core::mem::offset_of!(Texture1DTable, resource_get_type),
    ),
    (
        "ID3D11Texture1D",
        "ID3D11Resource::SetEvictionPriority",
        core::mem::offset_of!(Texture1DTable, resource_set_eviction_priority),
    ),
    (
        "ID3D11Texture1D",
        "ID3D11Resource::GetEvictionPriority",
        core::mem::offset_of!(Texture1DTable, resource_get_eviction_priority),
    ),
    (
        "ID3D11Texture1D",
        "ID3D11Texture1D::GetDesc",
        core::mem::offset_of!(Texture1DTable, texture_1d_get_desc),
    ),
    (
        "ID3D11Texture2D",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(Texture2DTable, device_child_get_device),
    ),
    (
        "ID3D11Texture2D",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(Texture2DTable, device_child_get_private_data),
    ),
    (
        "ID3D11Texture2D",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(Texture2DTable, device_child_set_private_data),
    ),
    (
        "ID3D11Texture2D",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(Texture2DTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Texture2D",
        "ID3D11Resource::GetType",
        core::mem::offset_of!(Texture2DTable, resource_get_type),
    ),
    (
        "ID3D11Texture2D",
        "ID3D11Resource::SetEvictionPriority",
        core::mem::offset_of!(Texture2DTable, resource_set_eviction_priority),
    ),
    (
        "ID3D11Texture2D",
        "ID3D11Resource::GetEvictionPriority",
        core::mem::offset_of!(Texture2DTable, resource_get_eviction_priority),
    ),
    (
        "ID3D11Texture2D",
        "ID3D11Texture2D::GetDesc",
        core::mem::offset_of!(Texture2DTable, texture_2d_get_desc),
    ),
    (
        "ID3D11Texture2D1",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(Texture2D1Table, device_child_get_device),
    ),
    (
        "ID3D11Texture2D1",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(Texture2D1Table, device_child_get_private_data),
    ),
    (
        "ID3D11Texture2D1",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(Texture2D1Table, device_child_set_private_data),
    ),
    (
        "ID3D11Texture2D1",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(Texture2D1Table, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Texture2D1",
        "ID3D11Resource::GetType",
        core::mem::offset_of!(Texture2D1Table, resource_get_type),
    ),
    (
        "ID3D11Texture2D1",
        "ID3D11Resource::SetEvictionPriority",
        core::mem::offset_of!(Texture2D1Table, resource_set_eviction_priority),
    ),
    (
        "ID3D11Texture2D1",
        "ID3D11Resource::GetEvictionPriority",
        core::mem::offset_of!(Texture2D1Table, resource_get_eviction_priority),
    ),
    (
        "ID3D11Texture2D1",
        "ID3D11Texture2D::GetDesc",
        core::mem::offset_of!(Texture2D1Table, texture_2d_get_desc),
    ),
    (
        "ID3D11Texture2D1",
        "ID3D11Texture2D1::GetDesc1",
        core::mem::offset_of!(Texture2D1Table, texture_2d1_get_desc1),
    ),
    (
        "ID3D11Texture3D",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(Texture3DTable, device_child_get_device),
    ),
    (
        "ID3D11Texture3D",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(Texture3DTable, device_child_get_private_data),
    ),
    (
        "ID3D11Texture3D",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(Texture3DTable, device_child_set_private_data),
    ),
    (
        "ID3D11Texture3D",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(Texture3DTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Texture3D",
        "ID3D11Resource::GetType",
        core::mem::offset_of!(Texture3DTable, resource_get_type),
    ),
    (
        "ID3D11Texture3D",
        "ID3D11Resource::SetEvictionPriority",
        core::mem::offset_of!(Texture3DTable, resource_set_eviction_priority),
    ),
    (
        "ID3D11Texture3D",
        "ID3D11Resource::GetEvictionPriority",
        core::mem::offset_of!(Texture3DTable, resource_get_eviction_priority),
    ),
    (
        "ID3D11Texture3D",
        "ID3D11Texture3D::GetDesc",
        core::mem::offset_of!(Texture3DTable, texture_3d_get_desc),
    ),
    (
        "ID3D11Texture3D1",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(Texture3D1Table, device_child_get_device),
    ),
    (
        "ID3D11Texture3D1",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(Texture3D1Table, device_child_get_private_data),
    ),
    (
        "ID3D11Texture3D1",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(Texture3D1Table, device_child_set_private_data),
    ),
    (
        "ID3D11Texture3D1",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(Texture3D1Table, device_child_set_private_data_interface),
    ),
    (
        "ID3D11Texture3D1",
        "ID3D11Resource::GetType",
        core::mem::offset_of!(Texture3D1Table, resource_get_type),
    ),
    (
        "ID3D11Texture3D1",
        "ID3D11Resource::SetEvictionPriority",
        core::mem::offset_of!(Texture3D1Table, resource_set_eviction_priority),
    ),
    (
        "ID3D11Texture3D1",
        "ID3D11Resource::GetEvictionPriority",
        core::mem::offset_of!(Texture3D1Table, resource_get_eviction_priority),
    ),
    (
        "ID3D11Texture3D1",
        "ID3D11Texture3D::GetDesc",
        core::mem::offset_of!(Texture3D1Table, texture_3d_get_desc),
    ),
    (
        "ID3D11Texture3D1",
        "ID3D11Texture3D1::GetDesc1",
        core::mem::offset_of!(Texture3D1Table, texture_3d1_get_desc1),
    ),
    (
        "ID3D11TracingDevice",
        "ID3D11TracingDevice::SetShaderTrackingOptionsByType",
        core::mem::offset_of!(
            TracingDeviceTable,
            tracing_device_set_shader_tracking_options_by_type
        ),
    ),
    (
        "ID3D11TracingDevice",
        "ID3D11TracingDevice::SetShaderTrackingOptions",
        core::mem::offset_of!(
            TracingDeviceTable,
            tracing_device_set_shader_tracking_options
        ),
    ),
    (
        "ID3D11UnorderedAccessView",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(UnorderedAccessViewTable, device_child_get_device),
    ),
    (
        "ID3D11UnorderedAccessView",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(UnorderedAccessViewTable, device_child_get_private_data),
    ),
    (
        "ID3D11UnorderedAccessView",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(UnorderedAccessViewTable, device_child_set_private_data),
    ),
    (
        "ID3D11UnorderedAccessView",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            UnorderedAccessViewTable,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11UnorderedAccessView",
        "ID3D11View::GetResource",
        core::mem::offset_of!(UnorderedAccessViewTable, view_get_resource),
    ),
    (
        "ID3D11UnorderedAccessView",
        "ID3D11UnorderedAccessView::GetDesc",
        core::mem::offset_of!(UnorderedAccessViewTable, unordered_access_view_get_desc),
    ),
    (
        "ID3D11UnorderedAccessView1",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(UnorderedAccessView1Table, device_child_get_device),
    ),
    (
        "ID3D11UnorderedAccessView1",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(UnorderedAccessView1Table, device_child_get_private_data),
    ),
    (
        "ID3D11UnorderedAccessView1",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(UnorderedAccessView1Table, device_child_set_private_data),
    ),
    (
        "ID3D11UnorderedAccessView1",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            UnorderedAccessView1Table,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11UnorderedAccessView1",
        "ID3D11View::GetResource",
        core::mem::offset_of!(UnorderedAccessView1Table, view_get_resource),
    ),
    (
        "ID3D11UnorderedAccessView1",
        "ID3D11UnorderedAccessView::GetDesc",
        core::mem::offset_of!(UnorderedAccessView1Table, unordered_access_view_get_desc),
    ),
    (
        "ID3D11UnorderedAccessView1",
        "ID3D11UnorderedAccessView1::GetDesc1",
        core::mem::offset_of!(UnorderedAccessView1Table, unordered_access_view1_get_desc1),
    ),
    (
        "ID3D11VertexShader",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(VertexShaderTable, device_child_get_device),
    ),
    (
        "ID3D11VertexShader",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(VertexShaderTable, device_child_get_private_data),
    ),
    (
        "ID3D11VertexShader",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(VertexShaderTable, device_child_set_private_data),
    ),
    (
        "ID3D11VertexShader",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(VertexShaderTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(VideoContextTable, device_child_get_device),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(VideoContextTable, device_child_get_private_data),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(VideoContextTable, device_child_set_private_data),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(VideoContextTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::GetDecoderBuffer",
        core::mem::offset_of!(VideoContextTable, video_context_get_decoder_buffer),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::ReleaseDecoderBuffer",
        core::mem::offset_of!(VideoContextTable, video_context_release_decoder_buffer),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::DecoderBeginFrame",
        core::mem::offset_of!(VideoContextTable, video_context_decoder_begin_frame),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::DecoderEndFrame",
        core::mem::offset_of!(VideoContextTable, video_context_decoder_end_frame),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::SubmitDecoderBuffers",
        core::mem::offset_of!(VideoContextTable, video_context_submit_decoder_buffers),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::DecoderExtension",
        core::mem::offset_of!(VideoContextTable, video_context_decoder_extension),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetOutputTargetRect",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_output_target_rect
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetOutputBackgroundColor",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_output_background_color
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetOutputColorSpace",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_output_color_space
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetOutputAlphaFillMode",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_output_alpha_fill_mode
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetOutputConstriction",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_output_constriction
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetOutputStereoMode",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_output_stereo_mode
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetOutputExtension",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_output_extension
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetOutputTargetRect",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_output_target_rect
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetOutputBackgroundColor",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_output_background_color
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetOutputColorSpace",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_output_color_space
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetOutputAlphaFillMode",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_output_alpha_fill_mode
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetOutputConstriction",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_output_constriction
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetOutputStereoMode",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_output_stereo_mode
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetOutputExtension",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_output_extension
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetStreamFrameFormat",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_stream_frame_format
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetStreamColorSpace",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_stream_color_space
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetStreamOutputRate",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_stream_output_rate
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetStreamSourceRect",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_stream_source_rect
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetStreamDestRect",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_stream_dest_rect
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetStreamAlpha",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_stream_alpha
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetStreamPalette",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_stream_palette
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetStreamPixelAspectRatio",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_stream_pixel_aspect_ratio
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetStreamLumaKey",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_stream_luma_key
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetStreamStereoFormat",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_stream_stereo_format
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetStreamAutoProcessingMode",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_stream_auto_processing_mode
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetStreamFilter",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_stream_filter
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetStreamExtension",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_stream_extension
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetStreamFrameFormat",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_stream_frame_format
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetStreamColorSpace",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_stream_color_space
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetStreamOutputRate",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_stream_output_rate
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetStreamSourceRect",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_stream_source_rect
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetStreamDestRect",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_stream_dest_rect
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetStreamAlpha",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_stream_alpha
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetStreamPalette",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_stream_palette
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetStreamPixelAspectRatio",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_stream_pixel_aspect_ratio
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetStreamLumaKey",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_stream_luma_key
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetStreamStereoFormat",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_stream_stereo_format
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetStreamAutoProcessingMode",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_stream_auto_processing_mode
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetStreamFilter",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_stream_filter
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetStreamExtension",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_stream_extension
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorBlt",
        core::mem::offset_of!(VideoContextTable, video_context_video_processor_blt),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::NegotiateCryptoSessionKeyExchange",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_negotiate_crypto_session_key_exchange
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::EncryptionBlt",
        core::mem::offset_of!(VideoContextTable, video_context_encryption_blt),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::DecryptionBlt",
        core::mem::offset_of!(VideoContextTable, video_context_decryption_blt),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::StartSessionKeyRefresh",
        core::mem::offset_of!(VideoContextTable, video_context_start_session_key_refresh),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::FinishSessionKeyRefresh",
        core::mem::offset_of!(VideoContextTable, video_context_finish_session_key_refresh),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::GetEncryptionBltKey",
        core::mem::offset_of!(VideoContextTable, video_context_get_encryption_blt_key),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::NegotiateAuthenticatedChannelKeyExchange",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_negotiate_authenticated_channel_key_exchange
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::QueryAuthenticatedChannel",
        core::mem::offset_of!(VideoContextTable, video_context_query_authenticated_channel),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::ConfigureAuthenticatedChannel",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_configure_authenticated_channel
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorSetStreamRotation",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_set_stream_rotation
        ),
    ),
    (
        "ID3D11VideoContext",
        "ID3D11VideoContext::VideoProcessorGetStreamRotation",
        core::mem::offset_of!(
            VideoContextTable,
            video_context_video_processor_get_stream_rotation
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(VideoContext1Table, device_child_get_device),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(VideoContext1Table, device_child_get_private_data),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(VideoContext1Table, device_child_set_private_data),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(VideoContext1Table, device_child_set_private_data_interface),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::GetDecoderBuffer",
        core::mem::offset_of!(VideoContext1Table, video_context_get_decoder_buffer),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::ReleaseDecoderBuffer",
        core::mem::offset_of!(VideoContext1Table, video_context_release_decoder_buffer),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::DecoderBeginFrame",
        core::mem::offset_of!(VideoContext1Table, video_context_decoder_begin_frame),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::DecoderEndFrame",
        core::mem::offset_of!(VideoContext1Table, video_context_decoder_end_frame),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::SubmitDecoderBuffers",
        core::mem::offset_of!(VideoContext1Table, video_context_submit_decoder_buffers),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::DecoderExtension",
        core::mem::offset_of!(VideoContext1Table, video_context_decoder_extension),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetOutputTargetRect",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_output_target_rect
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetOutputBackgroundColor",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_output_background_color
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetOutputColorSpace",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_output_color_space
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetOutputAlphaFillMode",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_output_alpha_fill_mode
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetOutputConstriction",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_output_constriction
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetOutputStereoMode",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_output_stereo_mode
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetOutputExtension",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_output_extension
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetOutputTargetRect",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_output_target_rect
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetOutputBackgroundColor",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_output_background_color
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetOutputColorSpace",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_output_color_space
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetOutputAlphaFillMode",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_output_alpha_fill_mode
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetOutputConstriction",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_output_constriction
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetOutputStereoMode",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_output_stereo_mode
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetOutputExtension",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_output_extension
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetStreamFrameFormat",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_stream_frame_format
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetStreamColorSpace",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_stream_color_space
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetStreamOutputRate",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_stream_output_rate
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetStreamSourceRect",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_stream_source_rect
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetStreamDestRect",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_stream_dest_rect
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetStreamAlpha",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_stream_alpha
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetStreamPalette",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_stream_palette
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetStreamPixelAspectRatio",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_stream_pixel_aspect_ratio
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetStreamLumaKey",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_stream_luma_key
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetStreamStereoFormat",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_stream_stereo_format
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetStreamAutoProcessingMode",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_stream_auto_processing_mode
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetStreamFilter",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_stream_filter
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetStreamExtension",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_stream_extension
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetStreamFrameFormat",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_stream_frame_format
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetStreamColorSpace",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_stream_color_space
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetStreamOutputRate",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_stream_output_rate
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetStreamSourceRect",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_stream_source_rect
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetStreamDestRect",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_stream_dest_rect
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetStreamAlpha",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_stream_alpha
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetStreamPalette",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_stream_palette
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetStreamPixelAspectRatio",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_stream_pixel_aspect_ratio
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetStreamLumaKey",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_stream_luma_key
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetStreamStereoFormat",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_stream_stereo_format
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetStreamAutoProcessingMode",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_stream_auto_processing_mode
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetStreamFilter",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_stream_filter
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetStreamExtension",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_stream_extension
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorBlt",
        core::mem::offset_of!(VideoContext1Table, video_context_video_processor_blt),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::NegotiateCryptoSessionKeyExchange",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_negotiate_crypto_session_key_exchange
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::EncryptionBlt",
        core::mem::offset_of!(VideoContext1Table, video_context_encryption_blt),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::DecryptionBlt",
        core::mem::offset_of!(VideoContext1Table, video_context_decryption_blt),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::StartSessionKeyRefresh",
        core::mem::offset_of!(VideoContext1Table, video_context_start_session_key_refresh),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::FinishSessionKeyRefresh",
        core::mem::offset_of!(VideoContext1Table, video_context_finish_session_key_refresh),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::GetEncryptionBltKey",
        core::mem::offset_of!(VideoContext1Table, video_context_get_encryption_blt_key),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::NegotiateAuthenticatedChannelKeyExchange",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_negotiate_authenticated_channel_key_exchange
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::QueryAuthenticatedChannel",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_query_authenticated_channel
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::ConfigureAuthenticatedChannel",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_configure_authenticated_channel
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorSetStreamRotation",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_set_stream_rotation
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext::VideoProcessorGetStreamRotation",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context_video_processor_get_stream_rotation
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext1::SubmitDecoderBuffers1",
        core::mem::offset_of!(VideoContext1Table, video_context1_submit_decoder_buffers1),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext1::GetDataForNewHardwareKey",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context1_get_data_for_new_hardware_key
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext1::CheckCryptoSessionStatus",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context1_check_crypto_session_status
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext1::DecoderEnableDownsampling",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context1_decoder_enable_downsampling
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext1::DecoderUpdateDownsampling",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context1_decoder_update_downsampling
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext1::VideoProcessorSetOutputColorSpace1",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context1_video_processor_set_output_color_space1
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext1::VideoProcessorSetOutputShaderUsage",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context1_video_processor_set_output_shader_usage
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext1::VideoProcessorGetOutputColorSpace1",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context1_video_processor_get_output_color_space1
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext1::VideoProcessorGetOutputShaderUsage",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context1_video_processor_get_output_shader_usage
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext1::VideoProcessorSetStreamColorSpace1",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context1_video_processor_set_stream_color_space1
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext1::VideoProcessorSetStreamMirror",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context1_video_processor_set_stream_mirror
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext1::VideoProcessorGetStreamColorSpace1",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context1_video_processor_get_stream_color_space1
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext1::VideoProcessorGetStreamMirror",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context1_video_processor_get_stream_mirror
        ),
    ),
    (
        "ID3D11VideoContext1",
        "ID3D11VideoContext1::VideoProcessorGetBehaviorHints",
        core::mem::offset_of!(
            VideoContext1Table,
            video_context1_video_processor_get_behavior_hints
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(VideoContext2Table, device_child_get_device),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(VideoContext2Table, device_child_get_private_data),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(VideoContext2Table, device_child_set_private_data),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(VideoContext2Table, device_child_set_private_data_interface),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::GetDecoderBuffer",
        core::mem::offset_of!(VideoContext2Table, video_context_get_decoder_buffer),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::ReleaseDecoderBuffer",
        core::mem::offset_of!(VideoContext2Table, video_context_release_decoder_buffer),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::DecoderBeginFrame",
        core::mem::offset_of!(VideoContext2Table, video_context_decoder_begin_frame),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::DecoderEndFrame",
        core::mem::offset_of!(VideoContext2Table, video_context_decoder_end_frame),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::SubmitDecoderBuffers",
        core::mem::offset_of!(VideoContext2Table, video_context_submit_decoder_buffers),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::DecoderExtension",
        core::mem::offset_of!(VideoContext2Table, video_context_decoder_extension),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetOutputTargetRect",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_output_target_rect
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetOutputBackgroundColor",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_output_background_color
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetOutputColorSpace",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_output_color_space
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetOutputAlphaFillMode",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_output_alpha_fill_mode
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetOutputConstriction",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_output_constriction
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetOutputStereoMode",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_output_stereo_mode
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetOutputExtension",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_output_extension
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetOutputTargetRect",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_output_target_rect
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetOutputBackgroundColor",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_output_background_color
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetOutputColorSpace",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_output_color_space
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetOutputAlphaFillMode",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_output_alpha_fill_mode
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetOutputConstriction",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_output_constriction
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetOutputStereoMode",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_output_stereo_mode
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetOutputExtension",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_output_extension
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetStreamFrameFormat",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_stream_frame_format
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetStreamColorSpace",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_stream_color_space
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetStreamOutputRate",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_stream_output_rate
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetStreamSourceRect",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_stream_source_rect
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetStreamDestRect",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_stream_dest_rect
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetStreamAlpha",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_stream_alpha
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetStreamPalette",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_stream_palette
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetStreamPixelAspectRatio",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_stream_pixel_aspect_ratio
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetStreamLumaKey",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_stream_luma_key
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetStreamStereoFormat",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_stream_stereo_format
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetStreamAutoProcessingMode",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_stream_auto_processing_mode
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetStreamFilter",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_stream_filter
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetStreamExtension",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_stream_extension
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetStreamFrameFormat",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_stream_frame_format
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetStreamColorSpace",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_stream_color_space
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetStreamOutputRate",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_stream_output_rate
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetStreamSourceRect",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_stream_source_rect
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetStreamDestRect",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_stream_dest_rect
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetStreamAlpha",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_stream_alpha
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetStreamPalette",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_stream_palette
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetStreamPixelAspectRatio",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_stream_pixel_aspect_ratio
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetStreamLumaKey",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_stream_luma_key
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetStreamStereoFormat",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_stream_stereo_format
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetStreamAutoProcessingMode",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_stream_auto_processing_mode
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetStreamFilter",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_stream_filter
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetStreamExtension",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_stream_extension
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorBlt",
        core::mem::offset_of!(VideoContext2Table, video_context_video_processor_blt),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::NegotiateCryptoSessionKeyExchange",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_negotiate_crypto_session_key_exchange
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::EncryptionBlt",
        core::mem::offset_of!(VideoContext2Table, video_context_encryption_blt),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::DecryptionBlt",
        core::mem::offset_of!(VideoContext2Table, video_context_decryption_blt),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::StartSessionKeyRefresh",
        core::mem::offset_of!(VideoContext2Table, video_context_start_session_key_refresh),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::FinishSessionKeyRefresh",
        core::mem::offset_of!(VideoContext2Table, video_context_finish_session_key_refresh),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::GetEncryptionBltKey",
        core::mem::offset_of!(VideoContext2Table, video_context_get_encryption_blt_key),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::NegotiateAuthenticatedChannelKeyExchange",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_negotiate_authenticated_channel_key_exchange
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::QueryAuthenticatedChannel",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_query_authenticated_channel
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::ConfigureAuthenticatedChannel",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_configure_authenticated_channel
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorSetStreamRotation",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_set_stream_rotation
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext::VideoProcessorGetStreamRotation",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context_video_processor_get_stream_rotation
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext1::SubmitDecoderBuffers1",
        core::mem::offset_of!(VideoContext2Table, video_context1_submit_decoder_buffers1),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext1::GetDataForNewHardwareKey",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context1_get_data_for_new_hardware_key
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext1::CheckCryptoSessionStatus",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context1_check_crypto_session_status
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext1::DecoderEnableDownsampling",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context1_decoder_enable_downsampling
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext1::DecoderUpdateDownsampling",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context1_decoder_update_downsampling
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext1::VideoProcessorSetOutputColorSpace1",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context1_video_processor_set_output_color_space1
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext1::VideoProcessorSetOutputShaderUsage",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context1_video_processor_set_output_shader_usage
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext1::VideoProcessorGetOutputColorSpace1",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context1_video_processor_get_output_color_space1
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext1::VideoProcessorGetOutputShaderUsage",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context1_video_processor_get_output_shader_usage
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext1::VideoProcessorSetStreamColorSpace1",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context1_video_processor_set_stream_color_space1
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext1::VideoProcessorSetStreamMirror",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context1_video_processor_set_stream_mirror
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext1::VideoProcessorGetStreamColorSpace1",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context1_video_processor_get_stream_color_space1
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext1::VideoProcessorGetStreamMirror",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context1_video_processor_get_stream_mirror
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext1::VideoProcessorGetBehaviorHints",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context1_video_processor_get_behavior_hints
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext2::VideoProcessorSetOutputHDRMetaData",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context2_video_processor_set_output_hdr_meta_data
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext2::VideoProcessorGetOutputHDRMetaData",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context2_video_processor_get_output_hdr_meta_data
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext2::VideoProcessorSetStreamHDRMetaData",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context2_video_processor_set_stream_hdr_meta_data
        ),
    ),
    (
        "ID3D11VideoContext2",
        "ID3D11VideoContext2::VideoProcessorGetStreamHDRMetaData",
        core::mem::offset_of!(
            VideoContext2Table,
            video_context2_video_processor_get_stream_hdr_meta_data
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(VideoContext3Table, device_child_get_device),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(VideoContext3Table, device_child_get_private_data),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(VideoContext3Table, device_child_set_private_data),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(VideoContext3Table, device_child_set_private_data_interface),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::GetDecoderBuffer",
        core::mem::offset_of!(VideoContext3Table, video_context_get_decoder_buffer),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::ReleaseDecoderBuffer",
        core::mem::offset_of!(VideoContext3Table, video_context_release_decoder_buffer),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::DecoderBeginFrame",
        core::mem::offset_of!(VideoContext3Table, video_context_decoder_begin_frame),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::DecoderEndFrame",
        core::mem::offset_of!(VideoContext3Table, video_context_decoder_end_frame),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::SubmitDecoderBuffers",
        core::mem::offset_of!(VideoContext3Table, video_context_submit_decoder_buffers),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::DecoderExtension",
        core::mem::offset_of!(VideoContext3Table, video_context_decoder_extension),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetOutputTargetRect",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_output_target_rect
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetOutputBackgroundColor",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_output_background_color
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetOutputColorSpace",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_output_color_space
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetOutputAlphaFillMode",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_output_alpha_fill_mode
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetOutputConstriction",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_output_constriction
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetOutputStereoMode",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_output_stereo_mode
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetOutputExtension",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_output_extension
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetOutputTargetRect",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_output_target_rect
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetOutputBackgroundColor",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_output_background_color
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetOutputColorSpace",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_output_color_space
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetOutputAlphaFillMode",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_output_alpha_fill_mode
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetOutputConstriction",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_output_constriction
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetOutputStereoMode",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_output_stereo_mode
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetOutputExtension",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_output_extension
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetStreamFrameFormat",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_stream_frame_format
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetStreamColorSpace",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_stream_color_space
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetStreamOutputRate",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_stream_output_rate
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetStreamSourceRect",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_stream_source_rect
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetStreamDestRect",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_stream_dest_rect
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetStreamAlpha",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_stream_alpha
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetStreamPalette",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_stream_palette
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetStreamPixelAspectRatio",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_stream_pixel_aspect_ratio
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetStreamLumaKey",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_stream_luma_key
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetStreamStereoFormat",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_stream_stereo_format
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetStreamAutoProcessingMode",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_stream_auto_processing_mode
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetStreamFilter",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_stream_filter
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetStreamExtension",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_stream_extension
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetStreamFrameFormat",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_stream_frame_format
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetStreamColorSpace",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_stream_color_space
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetStreamOutputRate",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_stream_output_rate
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetStreamSourceRect",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_stream_source_rect
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetStreamDestRect",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_stream_dest_rect
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetStreamAlpha",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_stream_alpha
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetStreamPalette",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_stream_palette
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetStreamPixelAspectRatio",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_stream_pixel_aspect_ratio
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetStreamLumaKey",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_stream_luma_key
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetStreamStereoFormat",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_stream_stereo_format
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetStreamAutoProcessingMode",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_stream_auto_processing_mode
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetStreamFilter",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_stream_filter
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetStreamExtension",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_stream_extension
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorBlt",
        core::mem::offset_of!(VideoContext3Table, video_context_video_processor_blt),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::NegotiateCryptoSessionKeyExchange",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_negotiate_crypto_session_key_exchange
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::EncryptionBlt",
        core::mem::offset_of!(VideoContext3Table, video_context_encryption_blt),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::DecryptionBlt",
        core::mem::offset_of!(VideoContext3Table, video_context_decryption_blt),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::StartSessionKeyRefresh",
        core::mem::offset_of!(VideoContext3Table, video_context_start_session_key_refresh),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::FinishSessionKeyRefresh",
        core::mem::offset_of!(VideoContext3Table, video_context_finish_session_key_refresh),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::GetEncryptionBltKey",
        core::mem::offset_of!(VideoContext3Table, video_context_get_encryption_blt_key),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::NegotiateAuthenticatedChannelKeyExchange",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_negotiate_authenticated_channel_key_exchange
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::QueryAuthenticatedChannel",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_query_authenticated_channel
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::ConfigureAuthenticatedChannel",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_configure_authenticated_channel
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorSetStreamRotation",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_set_stream_rotation
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext::VideoProcessorGetStreamRotation",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context_video_processor_get_stream_rotation
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext1::SubmitDecoderBuffers1",
        core::mem::offset_of!(VideoContext3Table, video_context1_submit_decoder_buffers1),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext1::GetDataForNewHardwareKey",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context1_get_data_for_new_hardware_key
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext1::CheckCryptoSessionStatus",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context1_check_crypto_session_status
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext1::DecoderEnableDownsampling",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context1_decoder_enable_downsampling
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext1::DecoderUpdateDownsampling",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context1_decoder_update_downsampling
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext1::VideoProcessorSetOutputColorSpace1",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context1_video_processor_set_output_color_space1
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext1::VideoProcessorSetOutputShaderUsage",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context1_video_processor_set_output_shader_usage
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext1::VideoProcessorGetOutputColorSpace1",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context1_video_processor_get_output_color_space1
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext1::VideoProcessorGetOutputShaderUsage",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context1_video_processor_get_output_shader_usage
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext1::VideoProcessorSetStreamColorSpace1",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context1_video_processor_set_stream_color_space1
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext1::VideoProcessorSetStreamMirror",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context1_video_processor_set_stream_mirror
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext1::VideoProcessorGetStreamColorSpace1",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context1_video_processor_get_stream_color_space1
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext1::VideoProcessorGetStreamMirror",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context1_video_processor_get_stream_mirror
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext1::VideoProcessorGetBehaviorHints",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context1_video_processor_get_behavior_hints
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext2::VideoProcessorSetOutputHDRMetaData",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context2_video_processor_set_output_hdr_meta_data
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext2::VideoProcessorGetOutputHDRMetaData",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context2_video_processor_get_output_hdr_meta_data
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext2::VideoProcessorSetStreamHDRMetaData",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context2_video_processor_set_stream_hdr_meta_data
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext2::VideoProcessorGetStreamHDRMetaData",
        core::mem::offset_of!(
            VideoContext3Table,
            video_context2_video_processor_get_stream_hdr_meta_data
        ),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext3::DecoderBeginFrame1",
        core::mem::offset_of!(VideoContext3Table, video_context3_decoder_begin_frame1),
    ),
    (
        "ID3D11VideoContext3",
        "ID3D11VideoContext3::SubmitDecoderBuffers2",
        core::mem::offset_of!(VideoContext3Table, video_context3_submit_decoder_buffers2),
    ),
    (
        "ID3D11VideoDecoder",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(VideoDecoderTable, device_child_get_device),
    ),
    (
        "ID3D11VideoDecoder",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(VideoDecoderTable, device_child_get_private_data),
    ),
    (
        "ID3D11VideoDecoder",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(VideoDecoderTable, device_child_set_private_data),
    ),
    (
        "ID3D11VideoDecoder",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(VideoDecoderTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11VideoDecoder",
        "ID3D11VideoDecoder::GetCreationParameters",
        core::mem::offset_of!(VideoDecoderTable, video_decoder_get_creation_parameters),
    ),
    (
        "ID3D11VideoDecoder",
        "ID3D11VideoDecoder::GetDriverHandle",
        core::mem::offset_of!(VideoDecoderTable, video_decoder_get_driver_handle),
    ),
    (
        "ID3D11VideoDecoderOutputView",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(VideoDecoderOutputViewTable, device_child_get_device),
    ),
    (
        "ID3D11VideoDecoderOutputView",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(VideoDecoderOutputViewTable, device_child_get_private_data),
    ),
    (
        "ID3D11VideoDecoderOutputView",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(VideoDecoderOutputViewTable, device_child_set_private_data),
    ),
    (
        "ID3D11VideoDecoderOutputView",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            VideoDecoderOutputViewTable,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11VideoDecoderOutputView",
        "ID3D11View::GetResource",
        core::mem::offset_of!(VideoDecoderOutputViewTable, view_get_resource),
    ),
    (
        "ID3D11VideoDecoderOutputView",
        "ID3D11VideoDecoderOutputView::GetDesc",
        core::mem::offset_of!(
            VideoDecoderOutputViewTable,
            video_decoder_output_view_get_desc
        ),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::CreateVideoDecoder",
        core::mem::offset_of!(VideoDeviceTable, video_device_create_video_decoder),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::CreateVideoProcessor",
        core::mem::offset_of!(VideoDeviceTable, video_device_create_video_processor),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::CreateAuthenticatedChannel",
        core::mem::offset_of!(VideoDeviceTable, video_device_create_authenticated_channel),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::CreateCryptoSession",
        core::mem::offset_of!(VideoDeviceTable, video_device_create_crypto_session),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::CreateVideoDecoderOutputView",
        core::mem::offset_of!(
            VideoDeviceTable,
            video_device_create_video_decoder_output_view
        ),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::CreateVideoProcessorInputView",
        core::mem::offset_of!(
            VideoDeviceTable,
            video_device_create_video_processor_input_view
        ),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::CreateVideoProcessorOutputView",
        core::mem::offset_of!(
            VideoDeviceTable,
            video_device_create_video_processor_output_view
        ),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::CreateVideoProcessorEnumerator",
        core::mem::offset_of!(
            VideoDeviceTable,
            video_device_create_video_processor_enumerator
        ),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::GetVideoDecoderProfileCount",
        core::mem::offset_of!(
            VideoDeviceTable,
            video_device_get_video_decoder_profile_count
        ),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::GetVideoDecoderProfile",
        core::mem::offset_of!(VideoDeviceTable, video_device_get_video_decoder_profile),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::CheckVideoDecoderFormat",
        core::mem::offset_of!(VideoDeviceTable, video_device_check_video_decoder_format),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::GetVideoDecoderConfigCount",
        core::mem::offset_of!(
            VideoDeviceTable,
            video_device_get_video_decoder_config_count
        ),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::GetVideoDecoderConfig",
        core::mem::offset_of!(VideoDeviceTable, video_device_get_video_decoder_config),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::GetContentProtectionCaps",
        core::mem::offset_of!(VideoDeviceTable, video_device_get_content_protection_caps),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::CheckCryptoKeyExchange",
        core::mem::offset_of!(VideoDeviceTable, video_device_check_crypto_key_exchange),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::SetPrivateData",
        core::mem::offset_of!(VideoDeviceTable, video_device_set_private_data),
    ),
    (
        "ID3D11VideoDevice",
        "ID3D11VideoDevice::SetPrivateDataInterface",
        core::mem::offset_of!(VideoDeviceTable, video_device_set_private_data_interface),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::CreateVideoDecoder",
        core::mem::offset_of!(VideoDevice1Table, video_device_create_video_decoder),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::CreateVideoProcessor",
        core::mem::offset_of!(VideoDevice1Table, video_device_create_video_processor),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::CreateAuthenticatedChannel",
        core::mem::offset_of!(VideoDevice1Table, video_device_create_authenticated_channel),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::CreateCryptoSession",
        core::mem::offset_of!(VideoDevice1Table, video_device_create_crypto_session),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::CreateVideoDecoderOutputView",
        core::mem::offset_of!(
            VideoDevice1Table,
            video_device_create_video_decoder_output_view
        ),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::CreateVideoProcessorInputView",
        core::mem::offset_of!(
            VideoDevice1Table,
            video_device_create_video_processor_input_view
        ),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::CreateVideoProcessorOutputView",
        core::mem::offset_of!(
            VideoDevice1Table,
            video_device_create_video_processor_output_view
        ),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::CreateVideoProcessorEnumerator",
        core::mem::offset_of!(
            VideoDevice1Table,
            video_device_create_video_processor_enumerator
        ),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::GetVideoDecoderProfileCount",
        core::mem::offset_of!(
            VideoDevice1Table,
            video_device_get_video_decoder_profile_count
        ),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::GetVideoDecoderProfile",
        core::mem::offset_of!(VideoDevice1Table, video_device_get_video_decoder_profile),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::CheckVideoDecoderFormat",
        core::mem::offset_of!(VideoDevice1Table, video_device_check_video_decoder_format),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::GetVideoDecoderConfigCount",
        core::mem::offset_of!(
            VideoDevice1Table,
            video_device_get_video_decoder_config_count
        ),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::GetVideoDecoderConfig",
        core::mem::offset_of!(VideoDevice1Table, video_device_get_video_decoder_config),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::GetContentProtectionCaps",
        core::mem::offset_of!(VideoDevice1Table, video_device_get_content_protection_caps),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::CheckCryptoKeyExchange",
        core::mem::offset_of!(VideoDevice1Table, video_device_check_crypto_key_exchange),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::SetPrivateData",
        core::mem::offset_of!(VideoDevice1Table, video_device_set_private_data),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice::SetPrivateDataInterface",
        core::mem::offset_of!(VideoDevice1Table, video_device_set_private_data_interface),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice1::GetCryptoSessionPrivateDataSize",
        core::mem::offset_of!(
            VideoDevice1Table,
            video_device1_get_crypto_session_private_data_size
        ),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice1::GetVideoDecoderCaps",
        core::mem::offset_of!(VideoDevice1Table, video_device1_get_video_decoder_caps),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice1::CheckVideoDecoderDownsampling",
        core::mem::offset_of!(
            VideoDevice1Table,
            video_device1_check_video_decoder_downsampling
        ),
    ),
    (
        "ID3D11VideoDevice1",
        "ID3D11VideoDevice1::RecommendVideoDecoderDownsampleParameters",
        core::mem::offset_of!(
            VideoDevice1Table,
            video_device1_recommend_video_decoder_downsample_parameters
        ),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::CreateVideoDecoder",
        core::mem::offset_of!(VideoDevice2Table, video_device_create_video_decoder),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::CreateVideoProcessor",
        core::mem::offset_of!(VideoDevice2Table, video_device_create_video_processor),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::CreateAuthenticatedChannel",
        core::mem::offset_of!(VideoDevice2Table, video_device_create_authenticated_channel),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::CreateCryptoSession",
        core::mem::offset_of!(VideoDevice2Table, video_device_create_crypto_session),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::CreateVideoDecoderOutputView",
        core::mem::offset_of!(
            VideoDevice2Table,
            video_device_create_video_decoder_output_view
        ),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::CreateVideoProcessorInputView",
        core::mem::offset_of!(
            VideoDevice2Table,
            video_device_create_video_processor_input_view
        ),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::CreateVideoProcessorOutputView",
        core::mem::offset_of!(
            VideoDevice2Table,
            video_device_create_video_processor_output_view
        ),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::CreateVideoProcessorEnumerator",
        core::mem::offset_of!(
            VideoDevice2Table,
            video_device_create_video_processor_enumerator
        ),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::GetVideoDecoderProfileCount",
        core::mem::offset_of!(
            VideoDevice2Table,
            video_device_get_video_decoder_profile_count
        ),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::GetVideoDecoderProfile",
        core::mem::offset_of!(VideoDevice2Table, video_device_get_video_decoder_profile),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::CheckVideoDecoderFormat",
        core::mem::offset_of!(VideoDevice2Table, video_device_check_video_decoder_format),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::GetVideoDecoderConfigCount",
        core::mem::offset_of!(
            VideoDevice2Table,
            video_device_get_video_decoder_config_count
        ),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::GetVideoDecoderConfig",
        core::mem::offset_of!(VideoDevice2Table, video_device_get_video_decoder_config),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::GetContentProtectionCaps",
        core::mem::offset_of!(VideoDevice2Table, video_device_get_content_protection_caps),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::CheckCryptoKeyExchange",
        core::mem::offset_of!(VideoDevice2Table, video_device_check_crypto_key_exchange),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::SetPrivateData",
        core::mem::offset_of!(VideoDevice2Table, video_device_set_private_data),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice::SetPrivateDataInterface",
        core::mem::offset_of!(VideoDevice2Table, video_device_set_private_data_interface),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice1::GetCryptoSessionPrivateDataSize",
        core::mem::offset_of!(
            VideoDevice2Table,
            video_device1_get_crypto_session_private_data_size
        ),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice1::GetVideoDecoderCaps",
        core::mem::offset_of!(VideoDevice2Table, video_device1_get_video_decoder_caps),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice1::CheckVideoDecoderDownsampling",
        core::mem::offset_of!(
            VideoDevice2Table,
            video_device1_check_video_decoder_downsampling
        ),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice1::RecommendVideoDecoderDownsampleParameters",
        core::mem::offset_of!(
            VideoDevice2Table,
            video_device1_recommend_video_decoder_downsample_parameters
        ),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice2::CheckFeatureSupport",
        core::mem::offset_of!(VideoDevice2Table, video_device2_check_feature_support),
    ),
    (
        "ID3D11VideoDevice2",
        "ID3D11VideoDevice2::NegotiateCryptoSessionKeyExchangeMT",
        core::mem::offset_of!(
            VideoDevice2Table,
            video_device2_negotiate_crypto_session_key_exchange_mt
        ),
    ),
    (
        "ID3D11VideoProcessor",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(VideoProcessorTable, device_child_get_device),
    ),
    (
        "ID3D11VideoProcessor",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(VideoProcessorTable, device_child_get_private_data),
    ),
    (
        "ID3D11VideoProcessor",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(VideoProcessorTable, device_child_set_private_data),
    ),
    (
        "ID3D11VideoProcessor",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(VideoProcessorTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11VideoProcessor",
        "ID3D11VideoProcessor::GetContentDesc",
        core::mem::offset_of!(VideoProcessorTable, video_processor_get_content_desc),
    ),
    (
        "ID3D11VideoProcessor",
        "ID3D11VideoProcessor::GetRateConversionCaps",
        core::mem::offset_of!(
            VideoProcessorTable,
            video_processor_get_rate_conversion_caps
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(VideoProcessorEnumeratorTable, device_child_get_device),
    ),
    (
        "ID3D11VideoProcessorEnumerator",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(VideoProcessorEnumeratorTable, device_child_get_private_data),
    ),
    (
        "ID3D11VideoProcessorEnumerator",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(VideoProcessorEnumeratorTable, device_child_set_private_data),
    ),
    (
        "ID3D11VideoProcessorEnumerator",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            VideoProcessorEnumeratorTable,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator",
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorContentDesc",
        core::mem::offset_of!(
            VideoProcessorEnumeratorTable,
            video_processor_enumerator_get_video_processor_content_desc
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator",
        "ID3D11VideoProcessorEnumerator::CheckVideoProcessorFormat",
        core::mem::offset_of!(
            VideoProcessorEnumeratorTable,
            video_processor_enumerator_check_video_processor_format
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator",
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorCaps",
        core::mem::offset_of!(
            VideoProcessorEnumeratorTable,
            video_processor_enumerator_get_video_processor_caps
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator",
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorRateConversionCaps",
        core::mem::offset_of!(
            VideoProcessorEnumeratorTable,
            video_processor_enumerator_get_video_processor_rate_conversion_caps
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator",
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorCustomRate",
        core::mem::offset_of!(
            VideoProcessorEnumeratorTable,
            video_processor_enumerator_get_video_processor_custom_rate
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator",
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorFilterRange",
        core::mem::offset_of!(
            VideoProcessorEnumeratorTable,
            video_processor_enumerator_get_video_processor_filter_range
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator1",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(VideoProcessorEnumerator1Table, device_child_get_device),
    ),
    (
        "ID3D11VideoProcessorEnumerator1",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(
            VideoProcessorEnumerator1Table,
            device_child_get_private_data
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator1",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(
            VideoProcessorEnumerator1Table,
            device_child_set_private_data
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator1",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            VideoProcessorEnumerator1Table,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator1",
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorContentDesc",
        core::mem::offset_of!(
            VideoProcessorEnumerator1Table,
            video_processor_enumerator_get_video_processor_content_desc
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator1",
        "ID3D11VideoProcessorEnumerator::CheckVideoProcessorFormat",
        core::mem::offset_of!(
            VideoProcessorEnumerator1Table,
            video_processor_enumerator_check_video_processor_format
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator1",
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorCaps",
        core::mem::offset_of!(
            VideoProcessorEnumerator1Table,
            video_processor_enumerator_get_video_processor_caps
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator1",
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorRateConversionCaps",
        core::mem::offset_of!(
            VideoProcessorEnumerator1Table,
            video_processor_enumerator_get_video_processor_rate_conversion_caps
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator1",
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorCustomRate",
        core::mem::offset_of!(
            VideoProcessorEnumerator1Table,
            video_processor_enumerator_get_video_processor_custom_rate
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator1",
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorFilterRange",
        core::mem::offset_of!(
            VideoProcessorEnumerator1Table,
            video_processor_enumerator_get_video_processor_filter_range
        ),
    ),
    (
        "ID3D11VideoProcessorEnumerator1",
        "ID3D11VideoProcessorEnumerator1::CheckVideoProcessorFormatConversion",
        core::mem::offset_of!(
            VideoProcessorEnumerator1Table,
            video_processor_enumerator1_check_video_processor_format_conversion
        ),
    ),
    (
        "ID3D11VideoProcessorInputView",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(VideoProcessorInputViewTable, device_child_get_device),
    ),
    (
        "ID3D11VideoProcessorInputView",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(VideoProcessorInputViewTable, device_child_get_private_data),
    ),
    (
        "ID3D11VideoProcessorInputView",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(VideoProcessorInputViewTable, device_child_set_private_data),
    ),
    (
        "ID3D11VideoProcessorInputView",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            VideoProcessorInputViewTable,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11VideoProcessorInputView",
        "ID3D11View::GetResource",
        core::mem::offset_of!(VideoProcessorInputViewTable, view_get_resource),
    ),
    (
        "ID3D11VideoProcessorInputView",
        "ID3D11VideoProcessorInputView::GetDesc",
        core::mem::offset_of!(
            VideoProcessorInputViewTable,
            video_processor_input_view_get_desc
        ),
    ),
    (
        "ID3D11VideoProcessorOutputView",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(VideoProcessorOutputViewTable, device_child_get_device),
    ),
    (
        "ID3D11VideoProcessorOutputView",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(VideoProcessorOutputViewTable, device_child_get_private_data),
    ),
    (
        "ID3D11VideoProcessorOutputView",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(VideoProcessorOutputViewTable, device_child_set_private_data),
    ),
    (
        "ID3D11VideoProcessorOutputView",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            VideoProcessorOutputViewTable,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3D11VideoProcessorOutputView",
        "ID3D11View::GetResource",
        core::mem::offset_of!(VideoProcessorOutputViewTable, view_get_resource),
    ),
    (
        "ID3D11VideoProcessorOutputView",
        "ID3D11VideoProcessorOutputView::GetDesc",
        core::mem::offset_of!(
            VideoProcessorOutputViewTable,
            video_processor_output_view_get_desc
        ),
    ),
    (
        "ID3D11View",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(ViewTable, device_child_get_device),
    ),
    (
        "ID3D11View",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(ViewTable, device_child_get_private_data),
    ),
    (
        "ID3D11View",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(ViewTable, device_child_set_private_data),
    ),
    (
        "ID3D11View",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(ViewTable, device_child_set_private_data_interface),
    ),
    (
        "ID3D11View",
        "ID3D11View::GetResource",
        core::mem::offset_of!(ViewTable, view_get_resource),
    ),
    (
        "ID3DDeviceContextState",
        "ID3D11DeviceChild::GetDevice",
        core::mem::offset_of!(DeviceContextStateTable, device_child_get_device),
    ),
    (
        "ID3DDeviceContextState",
        "ID3D11DeviceChild::GetPrivateData",
        core::mem::offset_of!(DeviceContextStateTable, device_child_get_private_data),
    ),
    (
        "ID3DDeviceContextState",
        "ID3D11DeviceChild::SetPrivateData",
        core::mem::offset_of!(DeviceContextStateTable, device_child_set_private_data),
    ),
    (
        "ID3DDeviceContextState",
        "ID3D11DeviceChild::SetPrivateDataInterface",
        core::mem::offset_of!(
            DeviceContextStateTable,
            device_child_set_private_data_interface
        ),
    ),
    (
        "ID3DUserDefinedAnnotation",
        "ID3DUserDefinedAnnotation::BeginEvent",
        core::mem::offset_of!(
            UserDefinedAnnotationTable,
            user_defined_annotation_begin_event
        ),
    ),
    (
        "ID3DUserDefinedAnnotation",
        "ID3DUserDefinedAnnotation::EndEvent",
        core::mem::offset_of!(
            UserDefinedAnnotationTable,
            user_defined_annotation_end_event
        ),
    ),
    (
        "ID3DUserDefinedAnnotation",
        "ID3DUserDefinedAnnotation::SetMarker",
        core::mem::offset_of!(
            UserDefinedAnnotationTable,
            user_defined_annotation_set_marker
        ),
    ),
    (
        "ID3DUserDefinedAnnotation",
        "ID3DUserDefinedAnnotation::GetStatus",
        core::mem::offset_of!(
            UserDefinedAnnotationTable,
            user_defined_annotation_get_status
        ),
    ),
];

/// The library's exports, as C calls them.
#[derive(Clone, Copy)]
pub struct Library {
    pub d_3d11_create_device: unsafe extern "system" fn(
        Raw,
        i32,
        usize,
        u32,
        *const u8,
        u32,
        u32,
        *mut Raw,
        *mut u8,
        *mut Raw,
    ) -> i32,
    pub d_3d11_create_device_and_swap_chain: unsafe extern "system" fn(
        Raw,
        i32,
        usize,
        u32,
        *const u8,
        u32,
        u32,
        *const u8,
        *mut Raw,
        *mut Raw,
        *mut u8,
        *mut Raw,
    ) -> i32,
}
