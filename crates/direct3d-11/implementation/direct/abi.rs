//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The C tables of this API's interfaces, and its library's exports.

use wcontainers_component_object_model_direct::{Interface, Raw, UnknownTable};

/// `ID3D11Asynchronous`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct AsynchronousTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) asynchronous_get_data_size: unsafe extern "system" fn(Raw) -> u32,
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
pub(crate) struct AuthenticatedChannelTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) authenticated_channel_get_certificate_size:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) authenticated_channel_get_certificate:
        unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub(crate) authenticated_channel_get_channel_handle: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct BlendStateTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) blend_state_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct BlendState1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) blend_state_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) blend_state1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct BufferTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) resource_get_type: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32),
    pub(crate) resource_get_eviction_priority: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) buffer_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct ClassInstanceTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) class_instance_get_class_linkage: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) class_instance_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) class_instance_get_instance_name: unsafe extern "system" fn(Raw, *const u8, *mut u8),
    pub(crate) class_instance_get_type_name: unsafe extern "system" fn(Raw, *const u8, *mut u8),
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
pub(crate) struct ClassLinkageTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) class_linkage_get_class_instance:
        unsafe extern "system" fn(Raw, *const u8, u32, *mut Raw) -> i32,
    pub(crate) class_linkage_create_class_instance:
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
pub(crate) struct CommandListTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) command_list_get_context_flags: unsafe extern "system" fn(Raw) -> u32,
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
pub(crate) struct ComputeShaderTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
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
pub(crate) struct CounterTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) asynchronous_get_data_size: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) counter_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct CryptoSessionTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) crypto_session_get_crypto_type: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) crypto_session_get_decoder_profile: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) crypto_session_get_certificate_size: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) crypto_session_get_certificate: unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub(crate) crypto_session_get_crypto_session_handle: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct DebugTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) debug_set_feature_mask: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) debug_get_feature_mask: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) debug_set_present_per_render_op_delay: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) debug_get_present_per_render_op_delay: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) debug_set_swap_chain: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) debug_get_swap_chain: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) debug_validate_context: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) debug_report_live_device_objects: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) debug_validate_context_for_dispatch: unsafe extern "system" fn(Raw, Raw) -> i32,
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
pub(crate) struct DepthStencilStateTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) depth_stencil_state_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct DepthStencilViewTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) depth_stencil_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct DeviceTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_create_buffer:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_1d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_2d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_3d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_shader_resource_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_unordered_access_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_input_layout:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, usize, *mut Raw) -> i32,
    pub(crate) device_create_vertex_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_geometry_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_geometry_shader_with_stream_output: unsafe extern "system" fn(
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
    )
        -> i32,
    pub(crate) device_create_pixel_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_hull_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_domain_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_compute_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_class_linkage: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) device_create_blend_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_depth_stencil_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_rasterizer_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_sampler_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_query: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_predicate: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_counter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_deferred_context: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device_open_shared_resource:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub(crate) device_check_format_support: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub(crate) device_check_multisample_quality_levels:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8) -> i32,
    pub(crate) device_check_counter_info: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) device_check_counter: unsafe extern "system" fn(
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
    pub(crate) device_check_feature_support:
        unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub(crate) device_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) device_get_feature_level: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device_get_device_removed_reason: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_get_immediate_context: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_set_exception_mode: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) device_get_exception_mode: unsafe extern "system" fn(Raw) -> u32,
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
pub(crate) struct Device1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_create_buffer:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_1d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_2d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_3d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_shader_resource_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_unordered_access_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_input_layout:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, usize, *mut Raw) -> i32,
    pub(crate) device_create_vertex_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_geometry_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_geometry_shader_with_stream_output: unsafe extern "system" fn(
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
    )
        -> i32,
    pub(crate) device_create_pixel_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_hull_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_domain_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_compute_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_class_linkage: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) device_create_blend_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_depth_stencil_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_rasterizer_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_sampler_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_query: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_predicate: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_counter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_deferred_context: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device_open_shared_resource:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub(crate) device_check_format_support: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub(crate) device_check_multisample_quality_levels:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8) -> i32,
    pub(crate) device_check_counter_info: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) device_check_counter: unsafe extern "system" fn(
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
    pub(crate) device_check_feature_support:
        unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub(crate) device_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) device_get_feature_level: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device_get_device_removed_reason: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_get_immediate_context: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_set_exception_mode: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) device_get_exception_mode: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device1_get_immediate_context1: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device1_create_deferred_context1:
        unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device1_create_blend_state1:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device1_create_rasterizer_state1:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device1_create_device_context_state: unsafe extern "system" fn(
        Raw,
        u32,
        *const u8,
        u32,
        u32,
        *const u8,
        *mut u8,
        *mut Raw,
    ) -> i32,
    pub(crate) device1_open_shared_resource1:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub(crate) device1_open_shared_resource_by_name:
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
pub(crate) struct Device2Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_create_buffer:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_1d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_2d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_3d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_shader_resource_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_unordered_access_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_input_layout:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, usize, *mut Raw) -> i32,
    pub(crate) device_create_vertex_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_geometry_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_geometry_shader_with_stream_output: unsafe extern "system" fn(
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
    )
        -> i32,
    pub(crate) device_create_pixel_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_hull_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_domain_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_compute_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_class_linkage: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) device_create_blend_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_depth_stencil_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_rasterizer_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_sampler_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_query: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_predicate: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_counter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_deferred_context: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device_open_shared_resource:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub(crate) device_check_format_support: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub(crate) device_check_multisample_quality_levels:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8) -> i32,
    pub(crate) device_check_counter_info: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) device_check_counter: unsafe extern "system" fn(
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
    pub(crate) device_check_feature_support:
        unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub(crate) device_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) device_get_feature_level: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device_get_device_removed_reason: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_get_immediate_context: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_set_exception_mode: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) device_get_exception_mode: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device1_get_immediate_context1: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device1_create_deferred_context1:
        unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device1_create_blend_state1:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device1_create_rasterizer_state1:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device1_create_device_context_state: unsafe extern "system" fn(
        Raw,
        u32,
        *const u8,
        u32,
        u32,
        *const u8,
        *mut u8,
        *mut Raw,
    ) -> i32,
    pub(crate) device1_open_shared_resource1:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub(crate) device1_open_shared_resource_by_name:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, *mut Raw) -> i32,
    pub(crate) device2_get_immediate_context2: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device2_create_deferred_context2:
        unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device2_get_resource_tiling:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, *mut u8, *mut u8, u32, *mut u8),
    pub(crate) device2_check_multisample_quality_levels1:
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
pub(crate) struct Device3Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_create_buffer:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_1d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_2d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_3d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_shader_resource_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_unordered_access_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_input_layout:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, usize, *mut Raw) -> i32,
    pub(crate) device_create_vertex_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_geometry_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_geometry_shader_with_stream_output: unsafe extern "system" fn(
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
    )
        -> i32,
    pub(crate) device_create_pixel_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_hull_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_domain_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_compute_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_class_linkage: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) device_create_blend_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_depth_stencil_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_rasterizer_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_sampler_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_query: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_predicate: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_counter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_deferred_context: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device_open_shared_resource:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub(crate) device_check_format_support: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub(crate) device_check_multisample_quality_levels:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8) -> i32,
    pub(crate) device_check_counter_info: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) device_check_counter: unsafe extern "system" fn(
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
    pub(crate) device_check_feature_support:
        unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub(crate) device_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) device_get_feature_level: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device_get_device_removed_reason: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_get_immediate_context: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_set_exception_mode: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) device_get_exception_mode: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device1_get_immediate_context1: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device1_create_deferred_context1:
        unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device1_create_blend_state1:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device1_create_rasterizer_state1:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device1_create_device_context_state: unsafe extern "system" fn(
        Raw,
        u32,
        *const u8,
        u32,
        u32,
        *const u8,
        *mut u8,
        *mut Raw,
    ) -> i32,
    pub(crate) device1_open_shared_resource1:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub(crate) device1_open_shared_resource_by_name:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, *mut Raw) -> i32,
    pub(crate) device2_get_immediate_context2: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device2_create_deferred_context2:
        unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device2_get_resource_tiling:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, *mut u8, *mut u8, u32, *mut u8),
    pub(crate) device2_check_multisample_quality_levels1:
        unsafe extern "system" fn(Raw, i32, u32, u32, *mut u8) -> i32,
    pub(crate) device3_create_texture_2d1:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device3_create_texture_3d1:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device3_create_rasterizer_state2:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device3_create_shader_resource_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device3_create_unordered_access_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device3_create_render_target_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device3_create_query1: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device3_get_immediate_context3: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device3_create_deferred_context3:
        unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device3_write_to_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, u32, u32),
    pub(crate) device3_read_from_subresource:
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
pub(crate) struct Device4Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_create_buffer:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_1d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_2d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_3d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_shader_resource_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_unordered_access_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_input_layout:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, usize, *mut Raw) -> i32,
    pub(crate) device_create_vertex_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_geometry_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_geometry_shader_with_stream_output: unsafe extern "system" fn(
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
    )
        -> i32,
    pub(crate) device_create_pixel_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_hull_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_domain_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_compute_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_class_linkage: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) device_create_blend_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_depth_stencil_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_rasterizer_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_sampler_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_query: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_predicate: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_counter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_deferred_context: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device_open_shared_resource:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub(crate) device_check_format_support: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub(crate) device_check_multisample_quality_levels:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8) -> i32,
    pub(crate) device_check_counter_info: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) device_check_counter: unsafe extern "system" fn(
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
    pub(crate) device_check_feature_support:
        unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub(crate) device_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) device_get_feature_level: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device_get_device_removed_reason: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_get_immediate_context: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_set_exception_mode: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) device_get_exception_mode: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device1_get_immediate_context1: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device1_create_deferred_context1:
        unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device1_create_blend_state1:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device1_create_rasterizer_state1:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device1_create_device_context_state: unsafe extern "system" fn(
        Raw,
        u32,
        *const u8,
        u32,
        u32,
        *const u8,
        *mut u8,
        *mut Raw,
    ) -> i32,
    pub(crate) device1_open_shared_resource1:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub(crate) device1_open_shared_resource_by_name:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, *mut Raw) -> i32,
    pub(crate) device2_get_immediate_context2: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device2_create_deferred_context2:
        unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device2_get_resource_tiling:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, *mut u8, *mut u8, u32, *mut u8),
    pub(crate) device2_check_multisample_quality_levels1:
        unsafe extern "system" fn(Raw, i32, u32, u32, *mut u8) -> i32,
    pub(crate) device3_create_texture_2d1:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device3_create_texture_3d1:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device3_create_rasterizer_state2:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device3_create_shader_resource_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device3_create_unordered_access_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device3_create_render_target_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device3_create_query1: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device3_get_immediate_context3: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device3_create_deferred_context3:
        unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device3_write_to_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, u32, u32),
    pub(crate) device3_read_from_subresource:
        unsafe extern "system" fn(Raw, *mut u8, u32, u32, Raw, u32, *mut u8),
    pub(crate) device4_register_device_removed_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) device4_unregister_device_removed: unsafe extern "system" fn(Raw, u32),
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
pub(crate) struct Device5Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_create_buffer:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_1d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_2d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_texture_3d:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_shader_resource_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_unordered_access_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_input_layout:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, usize, *mut Raw) -> i32,
    pub(crate) device_create_vertex_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_geometry_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_geometry_shader_with_stream_output: unsafe extern "system" fn(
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
    )
        -> i32,
    pub(crate) device_create_pixel_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_hull_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_domain_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_compute_shader:
        unsafe extern "system" fn(Raw, *const u8, usize, Raw, *mut Raw) -> i32,
    pub(crate) device_create_class_linkage: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) device_create_blend_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_depth_stencil_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_rasterizer_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_sampler_state:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_query: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_predicate: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_counter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_deferred_context: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device_open_shared_resource:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub(crate) device_check_format_support: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub(crate) device_check_multisample_quality_levels:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8) -> i32,
    pub(crate) device_check_counter_info: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) device_check_counter: unsafe extern "system" fn(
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
    pub(crate) device_check_feature_support:
        unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub(crate) device_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) device_get_feature_level: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device_get_device_removed_reason: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_get_immediate_context: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_set_exception_mode: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) device_get_exception_mode: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device1_get_immediate_context1: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device1_create_deferred_context1:
        unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device1_create_blend_state1:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device1_create_rasterizer_state1:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device1_create_device_context_state: unsafe extern "system" fn(
        Raw,
        u32,
        *const u8,
        u32,
        u32,
        *const u8,
        *mut u8,
        *mut Raw,
    ) -> i32,
    pub(crate) device1_open_shared_resource1:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub(crate) device1_open_shared_resource_by_name:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8, *mut Raw) -> i32,
    pub(crate) device2_get_immediate_context2: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device2_create_deferred_context2:
        unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device2_get_resource_tiling:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, *mut u8, *mut u8, u32, *mut u8),
    pub(crate) device2_check_multisample_quality_levels1:
        unsafe extern "system" fn(Raw, i32, u32, u32, *mut u8) -> i32,
    pub(crate) device3_create_texture_2d1:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device3_create_texture_3d1:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device3_create_rasterizer_state2:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device3_create_shader_resource_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device3_create_unordered_access_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device3_create_render_target_view1:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device3_create_query1: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device3_get_immediate_context3: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device3_create_deferred_context3:
        unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) device3_write_to_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, u32, u32),
    pub(crate) device3_read_from_subresource:
        unsafe extern "system" fn(Raw, *mut u8, u32, u32, Raw, u32, *mut u8),
    pub(crate) device4_register_device_removed_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) device4_unregister_device_removed: unsafe extern "system" fn(Raw, u32),
    pub(crate) device5_open_shared_fence:
        unsafe extern "system" fn(Raw, usize, *const u8, *mut Raw) -> i32,
    pub(crate) device5_create_fence:
        unsafe extern "system" fn(Raw, u64, i32, *const u8, *mut Raw) -> i32,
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
pub(crate) struct DeviceChildTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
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
pub(crate) struct DeviceContextTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) device_context_vs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ps_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ps_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_ps_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_vs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_draw_indexed: unsafe extern "system" fn(Raw, u32, u32, i32),
    pub(crate) device_context_draw: unsafe extern "system" fn(Raw, u32, u32),
    pub(crate) device_context_map:
        unsafe extern "system" fn(Raw, Raw, u32, i32, u32, *mut u8) -> i32,
    pub(crate) device_context_unmap: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_ps_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ia_set_input_layout: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_ia_set_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context_ia_set_index_buffer: unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub(crate) device_context_draw_indexed_instanced:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32),
    pub(crate) device_context_draw_instanced: unsafe extern "system" fn(Raw, u32, u32, u32, u32),
    pub(crate) device_context_gs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_gs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_ia_set_primitive_topology: unsafe extern "system" fn(Raw, i32),
    pub(crate) device_context_vs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_vs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_begin: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_end: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_get_data:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, u32) -> i32,
    pub(crate) device_context_set_predication: unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) device_context_gs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_gs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_om_set_render_targets:
        unsafe extern "system" fn(Raw, u32, *const Raw, Raw),
    pub(crate) device_context_om_set_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *const Raw, Raw, u32, u32, *const Raw, *const u8),
    pub(crate) device_context_om_set_blend_state:
        unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub(crate) device_context_om_set_depth_stencil_state: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_so_set_targets:
        unsafe extern "system" fn(Raw, u32, *const Raw, *const u8),
    pub(crate) device_context_draw_auto: unsafe extern "system" fn(Raw),
    pub(crate) device_context_draw_indexed_instanced_indirect:
        unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_draw_instanced_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_dispatch: unsafe extern "system" fn(Raw, u32, u32, u32),
    pub(crate) device_context_dispatch_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_rs_set_state: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_rs_set_viewports: unsafe extern "system" fn(Raw, u32, *const u8),
    pub(crate) device_context_rs_set_scissor_rects: unsafe extern "system" fn(Raw, u32, *const u8),
    pub(crate) device_context_copy_subresource_region:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8),
    pub(crate) device_context_copy_resource: unsafe extern "system" fn(Raw, Raw, Raw),
    pub(crate) device_context_update_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32),
    pub(crate) device_context_copy_structure_count: unsafe extern "system" fn(Raw, Raw, u32, Raw),
    pub(crate) device_context_clear_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) device_context_clear_unordered_access_view_uint:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) device_context_clear_unordered_access_view_float:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) device_context_clear_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, u32, f32, u8),
    pub(crate) device_context_generate_mips: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_set_resource_min_lod: unsafe extern "system" fn(Raw, Raw, f32),
    pub(crate) device_context_get_resource_min_lod: unsafe extern "system" fn(Raw, Raw) -> f32,
    pub(crate) device_context_resolve_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, Raw, u32, i32),
    pub(crate) device_context_execute_command_list: unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) device_context_hs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_hs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_hs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_hs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ds_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ds_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_ds_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ds_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_cs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_cs_set_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8),
    pub(crate) device_context_cs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_cs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_cs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_vs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ps_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ps_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ps_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_vs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ps_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ia_get_input_layout: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_context_ia_get_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context_ia_get_index_buffer:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context_gs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_gs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ia_get_primitive_topology: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) device_context_vs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_vs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_get_predication: unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub(crate) device_context_gs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_gs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_om_get_render_targets:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw),
    pub(crate) device_context_om_get_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw, u32, u32, *mut Raw),
    pub(crate) device_context_om_get_blend_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context_om_get_depth_stencil_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub(crate) device_context_so_get_targets: unsafe extern "system" fn(Raw, u32, *mut Raw),
    pub(crate) device_context_rs_get_state: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_context_rs_get_viewports: unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub(crate) device_context_rs_get_scissor_rects:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub(crate) device_context_hs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_hs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_hs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_hs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ds_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ds_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ds_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ds_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_cs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_clear_state: unsafe extern "system" fn(Raw),
    pub(crate) device_context_flush: unsafe extern "system" fn(Raw),
    pub(crate) device_context_get_type: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_context_get_context_flags: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device_context_finish_command_list:
        unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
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
pub(crate) struct DeviceContext1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) device_context_vs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ps_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ps_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_ps_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_vs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_draw_indexed: unsafe extern "system" fn(Raw, u32, u32, i32),
    pub(crate) device_context_draw: unsafe extern "system" fn(Raw, u32, u32),
    pub(crate) device_context_map:
        unsafe extern "system" fn(Raw, Raw, u32, i32, u32, *mut u8) -> i32,
    pub(crate) device_context_unmap: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_ps_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ia_set_input_layout: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_ia_set_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context_ia_set_index_buffer: unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub(crate) device_context_draw_indexed_instanced:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32),
    pub(crate) device_context_draw_instanced: unsafe extern "system" fn(Raw, u32, u32, u32, u32),
    pub(crate) device_context_gs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_gs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_ia_set_primitive_topology: unsafe extern "system" fn(Raw, i32),
    pub(crate) device_context_vs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_vs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_begin: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_end: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_get_data:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, u32) -> i32,
    pub(crate) device_context_set_predication: unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) device_context_gs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_gs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_om_set_render_targets:
        unsafe extern "system" fn(Raw, u32, *const Raw, Raw),
    pub(crate) device_context_om_set_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *const Raw, Raw, u32, u32, *const Raw, *const u8),
    pub(crate) device_context_om_set_blend_state:
        unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub(crate) device_context_om_set_depth_stencil_state: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_so_set_targets:
        unsafe extern "system" fn(Raw, u32, *const Raw, *const u8),
    pub(crate) device_context_draw_auto: unsafe extern "system" fn(Raw),
    pub(crate) device_context_draw_indexed_instanced_indirect:
        unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_draw_instanced_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_dispatch: unsafe extern "system" fn(Raw, u32, u32, u32),
    pub(crate) device_context_dispatch_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_rs_set_state: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_rs_set_viewports: unsafe extern "system" fn(Raw, u32, *const u8),
    pub(crate) device_context_rs_set_scissor_rects: unsafe extern "system" fn(Raw, u32, *const u8),
    pub(crate) device_context_copy_subresource_region:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8),
    pub(crate) device_context_copy_resource: unsafe extern "system" fn(Raw, Raw, Raw),
    pub(crate) device_context_update_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32),
    pub(crate) device_context_copy_structure_count: unsafe extern "system" fn(Raw, Raw, u32, Raw),
    pub(crate) device_context_clear_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) device_context_clear_unordered_access_view_uint:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) device_context_clear_unordered_access_view_float:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) device_context_clear_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, u32, f32, u8),
    pub(crate) device_context_generate_mips: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_set_resource_min_lod: unsafe extern "system" fn(Raw, Raw, f32),
    pub(crate) device_context_get_resource_min_lod: unsafe extern "system" fn(Raw, Raw) -> f32,
    pub(crate) device_context_resolve_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, Raw, u32, i32),
    pub(crate) device_context_execute_command_list: unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) device_context_hs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_hs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_hs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_hs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ds_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ds_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_ds_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ds_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_cs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_cs_set_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8),
    pub(crate) device_context_cs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_cs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_cs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_vs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ps_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ps_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ps_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_vs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ps_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ia_get_input_layout: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_context_ia_get_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context_ia_get_index_buffer:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context_gs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_gs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ia_get_primitive_topology: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) device_context_vs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_vs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_get_predication: unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub(crate) device_context_gs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_gs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_om_get_render_targets:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw),
    pub(crate) device_context_om_get_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw, u32, u32, *mut Raw),
    pub(crate) device_context_om_get_blend_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context_om_get_depth_stencil_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub(crate) device_context_so_get_targets: unsafe extern "system" fn(Raw, u32, *mut Raw),
    pub(crate) device_context_rs_get_state: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_context_rs_get_viewports: unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub(crate) device_context_rs_get_scissor_rects:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub(crate) device_context_hs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_hs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_hs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_hs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ds_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ds_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ds_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ds_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_cs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_clear_state: unsafe extern "system" fn(Raw),
    pub(crate) device_context_flush: unsafe extern "system" fn(Raw),
    pub(crate) device_context_get_type: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_context_get_context_flags: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device_context_finish_command_list:
        unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
    pub(crate) device_context1_copy_subresource_region1:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8, u32),
    pub(crate) device_context1_update_subresource1:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32, u32),
    pub(crate) device_context1_discard_resource: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context1_discard_view: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context1_vs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_hs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_ds_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_gs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_ps_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_cs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_vs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_hs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_ds_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_gs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_ps_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_cs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_swap_device_context_state:
        unsafe extern "system" fn(Raw, Raw, *mut Raw),
    pub(crate) device_context1_clear_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *const u8, u32),
    pub(crate) device_context1_discard_view1: unsafe extern "system" fn(Raw, Raw, *const u8, u32),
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
pub(crate) struct DeviceContext2Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) device_context_vs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ps_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ps_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_ps_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_vs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_draw_indexed: unsafe extern "system" fn(Raw, u32, u32, i32),
    pub(crate) device_context_draw: unsafe extern "system" fn(Raw, u32, u32),
    pub(crate) device_context_map:
        unsafe extern "system" fn(Raw, Raw, u32, i32, u32, *mut u8) -> i32,
    pub(crate) device_context_unmap: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_ps_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ia_set_input_layout: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_ia_set_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context_ia_set_index_buffer: unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub(crate) device_context_draw_indexed_instanced:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32),
    pub(crate) device_context_draw_instanced: unsafe extern "system" fn(Raw, u32, u32, u32, u32),
    pub(crate) device_context_gs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_gs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_ia_set_primitive_topology: unsafe extern "system" fn(Raw, i32),
    pub(crate) device_context_vs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_vs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_begin: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_end: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_get_data:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, u32) -> i32,
    pub(crate) device_context_set_predication: unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) device_context_gs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_gs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_om_set_render_targets:
        unsafe extern "system" fn(Raw, u32, *const Raw, Raw),
    pub(crate) device_context_om_set_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *const Raw, Raw, u32, u32, *const Raw, *const u8),
    pub(crate) device_context_om_set_blend_state:
        unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub(crate) device_context_om_set_depth_stencil_state: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_so_set_targets:
        unsafe extern "system" fn(Raw, u32, *const Raw, *const u8),
    pub(crate) device_context_draw_auto: unsafe extern "system" fn(Raw),
    pub(crate) device_context_draw_indexed_instanced_indirect:
        unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_draw_instanced_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_dispatch: unsafe extern "system" fn(Raw, u32, u32, u32),
    pub(crate) device_context_dispatch_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_rs_set_state: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_rs_set_viewports: unsafe extern "system" fn(Raw, u32, *const u8),
    pub(crate) device_context_rs_set_scissor_rects: unsafe extern "system" fn(Raw, u32, *const u8),
    pub(crate) device_context_copy_subresource_region:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8),
    pub(crate) device_context_copy_resource: unsafe extern "system" fn(Raw, Raw, Raw),
    pub(crate) device_context_update_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32),
    pub(crate) device_context_copy_structure_count: unsafe extern "system" fn(Raw, Raw, u32, Raw),
    pub(crate) device_context_clear_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) device_context_clear_unordered_access_view_uint:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) device_context_clear_unordered_access_view_float:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) device_context_clear_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, u32, f32, u8),
    pub(crate) device_context_generate_mips: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_set_resource_min_lod: unsafe extern "system" fn(Raw, Raw, f32),
    pub(crate) device_context_get_resource_min_lod: unsafe extern "system" fn(Raw, Raw) -> f32,
    pub(crate) device_context_resolve_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, Raw, u32, i32),
    pub(crate) device_context_execute_command_list: unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) device_context_hs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_hs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_hs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_hs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ds_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ds_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_ds_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ds_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_cs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_cs_set_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8),
    pub(crate) device_context_cs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_cs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_cs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_vs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ps_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ps_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ps_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_vs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ps_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ia_get_input_layout: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_context_ia_get_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context_ia_get_index_buffer:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context_gs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_gs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ia_get_primitive_topology: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) device_context_vs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_vs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_get_predication: unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub(crate) device_context_gs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_gs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_om_get_render_targets:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw),
    pub(crate) device_context_om_get_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw, u32, u32, *mut Raw),
    pub(crate) device_context_om_get_blend_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context_om_get_depth_stencil_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub(crate) device_context_so_get_targets: unsafe extern "system" fn(Raw, u32, *mut Raw),
    pub(crate) device_context_rs_get_state: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_context_rs_get_viewports: unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub(crate) device_context_rs_get_scissor_rects:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub(crate) device_context_hs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_hs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_hs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_hs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ds_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ds_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ds_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ds_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_cs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_clear_state: unsafe extern "system" fn(Raw),
    pub(crate) device_context_flush: unsafe extern "system" fn(Raw),
    pub(crate) device_context_get_type: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_context_get_context_flags: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device_context_finish_command_list:
        unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
    pub(crate) device_context1_copy_subresource_region1:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8, u32),
    pub(crate) device_context1_update_subresource1:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32, u32),
    pub(crate) device_context1_discard_resource: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context1_discard_view: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context1_vs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_hs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_ds_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_gs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_ps_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_cs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_vs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_hs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_ds_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_gs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_ps_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_cs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_swap_device_context_state:
        unsafe extern "system" fn(Raw, Raw, *mut Raw),
    pub(crate) device_context1_clear_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *const u8, u32),
    pub(crate) device_context1_discard_view1: unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub(crate) device_context2_update_tile_mappings: unsafe extern "system" fn(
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
    pub(crate) device_context2_copy_tile_mappings:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *const u8, *const u8, u32) -> i32,
    pub(crate) device_context2_copy_tiles:
        unsafe extern "system" fn(Raw, Raw, *const u8, *const u8, Raw, u64, u32),
    pub(crate) device_context2_update_tiles:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, *mut u8, u32),
    pub(crate) device_context2_resize_tile_pool: unsafe extern "system" fn(Raw, Raw, u64) -> i32,
    pub(crate) device_context2_tiled_resource_barrier: unsafe extern "system" fn(Raw, Raw, Raw),
    pub(crate) device_context2_is_annotation_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_context2_set_marker_int: unsafe extern "system" fn(Raw, *const u8, i32),
    pub(crate) device_context2_begin_event_int: unsafe extern "system" fn(Raw, *const u8, i32),
    pub(crate) device_context2_end_event: unsafe extern "system" fn(Raw),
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
pub(crate) struct DeviceContext3Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) device_context_vs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ps_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ps_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_ps_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_vs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_draw_indexed: unsafe extern "system" fn(Raw, u32, u32, i32),
    pub(crate) device_context_draw: unsafe extern "system" fn(Raw, u32, u32),
    pub(crate) device_context_map:
        unsafe extern "system" fn(Raw, Raw, u32, i32, u32, *mut u8) -> i32,
    pub(crate) device_context_unmap: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_ps_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ia_set_input_layout: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_ia_set_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context_ia_set_index_buffer: unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub(crate) device_context_draw_indexed_instanced:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32),
    pub(crate) device_context_draw_instanced: unsafe extern "system" fn(Raw, u32, u32, u32, u32),
    pub(crate) device_context_gs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_gs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_ia_set_primitive_topology: unsafe extern "system" fn(Raw, i32),
    pub(crate) device_context_vs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_vs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_begin: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_end: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_get_data:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, u32) -> i32,
    pub(crate) device_context_set_predication: unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) device_context_gs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_gs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_om_set_render_targets:
        unsafe extern "system" fn(Raw, u32, *const Raw, Raw),
    pub(crate) device_context_om_set_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *const Raw, Raw, u32, u32, *const Raw, *const u8),
    pub(crate) device_context_om_set_blend_state:
        unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub(crate) device_context_om_set_depth_stencil_state: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_so_set_targets:
        unsafe extern "system" fn(Raw, u32, *const Raw, *const u8),
    pub(crate) device_context_draw_auto: unsafe extern "system" fn(Raw),
    pub(crate) device_context_draw_indexed_instanced_indirect:
        unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_draw_instanced_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_dispatch: unsafe extern "system" fn(Raw, u32, u32, u32),
    pub(crate) device_context_dispatch_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_rs_set_state: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_rs_set_viewports: unsafe extern "system" fn(Raw, u32, *const u8),
    pub(crate) device_context_rs_set_scissor_rects: unsafe extern "system" fn(Raw, u32, *const u8),
    pub(crate) device_context_copy_subresource_region:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8),
    pub(crate) device_context_copy_resource: unsafe extern "system" fn(Raw, Raw, Raw),
    pub(crate) device_context_update_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32),
    pub(crate) device_context_copy_structure_count: unsafe extern "system" fn(Raw, Raw, u32, Raw),
    pub(crate) device_context_clear_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) device_context_clear_unordered_access_view_uint:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) device_context_clear_unordered_access_view_float:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) device_context_clear_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, u32, f32, u8),
    pub(crate) device_context_generate_mips: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_set_resource_min_lod: unsafe extern "system" fn(Raw, Raw, f32),
    pub(crate) device_context_get_resource_min_lod: unsafe extern "system" fn(Raw, Raw) -> f32,
    pub(crate) device_context_resolve_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, Raw, u32, i32),
    pub(crate) device_context_execute_command_list: unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) device_context_hs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_hs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_hs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_hs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ds_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ds_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_ds_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ds_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_cs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_cs_set_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8),
    pub(crate) device_context_cs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_cs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_cs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_vs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ps_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ps_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ps_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_vs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ps_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ia_get_input_layout: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_context_ia_get_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context_ia_get_index_buffer:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context_gs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_gs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ia_get_primitive_topology: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) device_context_vs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_vs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_get_predication: unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub(crate) device_context_gs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_gs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_om_get_render_targets:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw),
    pub(crate) device_context_om_get_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw, u32, u32, *mut Raw),
    pub(crate) device_context_om_get_blend_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context_om_get_depth_stencil_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub(crate) device_context_so_get_targets: unsafe extern "system" fn(Raw, u32, *mut Raw),
    pub(crate) device_context_rs_get_state: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_context_rs_get_viewports: unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub(crate) device_context_rs_get_scissor_rects:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub(crate) device_context_hs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_hs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_hs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_hs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ds_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ds_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ds_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ds_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_cs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_clear_state: unsafe extern "system" fn(Raw),
    pub(crate) device_context_flush: unsafe extern "system" fn(Raw),
    pub(crate) device_context_get_type: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_context_get_context_flags: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device_context_finish_command_list:
        unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
    pub(crate) device_context1_copy_subresource_region1:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8, u32),
    pub(crate) device_context1_update_subresource1:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32, u32),
    pub(crate) device_context1_discard_resource: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context1_discard_view: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context1_vs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_hs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_ds_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_gs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_ps_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_cs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_vs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_hs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_ds_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_gs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_ps_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_cs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_swap_device_context_state:
        unsafe extern "system" fn(Raw, Raw, *mut Raw),
    pub(crate) device_context1_clear_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *const u8, u32),
    pub(crate) device_context1_discard_view1: unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub(crate) device_context2_update_tile_mappings: unsafe extern "system" fn(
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
    pub(crate) device_context2_copy_tile_mappings:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *const u8, *const u8, u32) -> i32,
    pub(crate) device_context2_copy_tiles:
        unsafe extern "system" fn(Raw, Raw, *const u8, *const u8, Raw, u64, u32),
    pub(crate) device_context2_update_tiles:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, *mut u8, u32),
    pub(crate) device_context2_resize_tile_pool: unsafe extern "system" fn(Raw, Raw, u64) -> i32,
    pub(crate) device_context2_tiled_resource_barrier: unsafe extern "system" fn(Raw, Raw, Raw),
    pub(crate) device_context2_is_annotation_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_context2_set_marker_int: unsafe extern "system" fn(Raw, *const u8, i32),
    pub(crate) device_context2_begin_event_int: unsafe extern "system" fn(Raw, *const u8, i32),
    pub(crate) device_context2_end_event: unsafe extern "system" fn(Raw),
    pub(crate) device_context3_flush1: unsafe extern "system" fn(Raw, i32, usize),
    pub(crate) device_context3_set_hardware_protection_state: unsafe extern "system" fn(Raw, i32),
    pub(crate) device_context3_get_hardware_protection_state:
        unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct DeviceContext4Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) device_context_vs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ps_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ps_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_ps_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_vs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_draw_indexed: unsafe extern "system" fn(Raw, u32, u32, i32),
    pub(crate) device_context_draw: unsafe extern "system" fn(Raw, u32, u32),
    pub(crate) device_context_map:
        unsafe extern "system" fn(Raw, Raw, u32, i32, u32, *mut u8) -> i32,
    pub(crate) device_context_unmap: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_ps_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ia_set_input_layout: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_ia_set_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context_ia_set_index_buffer: unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub(crate) device_context_draw_indexed_instanced:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32),
    pub(crate) device_context_draw_instanced: unsafe extern "system" fn(Raw, u32, u32, u32, u32),
    pub(crate) device_context_gs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_gs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_ia_set_primitive_topology: unsafe extern "system" fn(Raw, i32),
    pub(crate) device_context_vs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_vs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_begin: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_end: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_get_data:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, u32) -> i32,
    pub(crate) device_context_set_predication: unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) device_context_gs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_gs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_om_set_render_targets:
        unsafe extern "system" fn(Raw, u32, *const Raw, Raw),
    pub(crate) device_context_om_set_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *const Raw, Raw, u32, u32, *const Raw, *const u8),
    pub(crate) device_context_om_set_blend_state:
        unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub(crate) device_context_om_set_depth_stencil_state: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_so_set_targets:
        unsafe extern "system" fn(Raw, u32, *const Raw, *const u8),
    pub(crate) device_context_draw_auto: unsafe extern "system" fn(Raw),
    pub(crate) device_context_draw_indexed_instanced_indirect:
        unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_draw_instanced_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_dispatch: unsafe extern "system" fn(Raw, u32, u32, u32),
    pub(crate) device_context_dispatch_indirect: unsafe extern "system" fn(Raw, Raw, u32),
    pub(crate) device_context_rs_set_state: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_rs_set_viewports: unsafe extern "system" fn(Raw, u32, *const u8),
    pub(crate) device_context_rs_set_scissor_rects: unsafe extern "system" fn(Raw, u32, *const u8),
    pub(crate) device_context_copy_subresource_region:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8),
    pub(crate) device_context_copy_resource: unsafe extern "system" fn(Raw, Raw, Raw),
    pub(crate) device_context_update_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32),
    pub(crate) device_context_copy_structure_count: unsafe extern "system" fn(Raw, Raw, u32, Raw),
    pub(crate) device_context_clear_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) device_context_clear_unordered_access_view_uint:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) device_context_clear_unordered_access_view_float:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) device_context_clear_depth_stencil_view:
        unsafe extern "system" fn(Raw, Raw, u32, f32, u8),
    pub(crate) device_context_generate_mips: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context_set_resource_min_lod: unsafe extern "system" fn(Raw, Raw, f32),
    pub(crate) device_context_get_resource_min_lod: unsafe extern "system" fn(Raw, Raw) -> f32,
    pub(crate) device_context_resolve_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, Raw, u32, i32),
    pub(crate) device_context_execute_command_list: unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) device_context_hs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_hs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_hs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_hs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ds_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ds_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_ds_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_ds_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_cs_set_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_cs_set_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8),
    pub(crate) device_context_cs_set_shader: unsafe extern "system" fn(Raw, Raw, *const Raw, u32),
    pub(crate) device_context_cs_set_samplers: unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_cs_set_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw),
    pub(crate) device_context_vs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ps_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ps_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ps_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_vs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ps_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ia_get_input_layout: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_context_ia_get_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context_ia_get_index_buffer:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context_gs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_gs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ia_get_primitive_topology: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) device_context_vs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_vs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_get_predication: unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub(crate) device_context_gs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_gs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_om_get_render_targets:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw),
    pub(crate) device_context_om_get_render_targets_and_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, *mut Raw, *mut Raw, u32, u32, *mut Raw),
    pub(crate) device_context_om_get_blend_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context_om_get_depth_stencil_state:
        unsafe extern "system" fn(Raw, *mut Raw, *mut u8),
    pub(crate) device_context_so_get_targets: unsafe extern "system" fn(Raw, u32, *mut Raw),
    pub(crate) device_context_rs_get_state: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_context_rs_get_viewports: unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub(crate) device_context_rs_get_scissor_rects:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8),
    pub(crate) device_context_hs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_hs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_hs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_hs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ds_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ds_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_ds_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_ds_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_shader_resources:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_unordered_access_views:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_shader:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8),
    pub(crate) device_context_cs_get_samplers: unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_cs_get_constant_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw),
    pub(crate) device_context_clear_state: unsafe extern "system" fn(Raw),
    pub(crate) device_context_flush: unsafe extern "system" fn(Raw),
    pub(crate) device_context_get_type: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_context_get_context_flags: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device_context_finish_command_list:
        unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
    pub(crate) device_context1_copy_subresource_region1:
        unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u8, u32),
    pub(crate) device_context1_update_subresource1:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *const u8, u32, u32, u32),
    pub(crate) device_context1_discard_resource: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context1_discard_view: unsafe extern "system" fn(Raw, Raw),
    pub(crate) device_context1_vs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_hs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_ds_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_gs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_ps_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_cs_set_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *const Raw, *const u8, *const u8),
    pub(crate) device_context1_vs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_hs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_ds_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_gs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_ps_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_cs_get_constant_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, *mut Raw, *mut u8, *mut u8),
    pub(crate) device_context1_swap_device_context_state:
        unsafe extern "system" fn(Raw, Raw, *mut Raw),
    pub(crate) device_context1_clear_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *const u8, u32),
    pub(crate) device_context1_discard_view1: unsafe extern "system" fn(Raw, Raw, *const u8, u32),
    pub(crate) device_context2_update_tile_mappings: unsafe extern "system" fn(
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
    pub(crate) device_context2_copy_tile_mappings:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *const u8, *const u8, u32) -> i32,
    pub(crate) device_context2_copy_tiles:
        unsafe extern "system" fn(Raw, Raw, *const u8, *const u8, Raw, u64, u32),
    pub(crate) device_context2_update_tiles:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, *mut u8, u32),
    pub(crate) device_context2_resize_tile_pool: unsafe extern "system" fn(Raw, Raw, u64) -> i32,
    pub(crate) device_context2_tiled_resource_barrier: unsafe extern "system" fn(Raw, Raw, Raw),
    pub(crate) device_context2_is_annotation_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_context2_set_marker_int: unsafe extern "system" fn(Raw, *const u8, i32),
    pub(crate) device_context2_begin_event_int: unsafe extern "system" fn(Raw, *const u8, i32),
    pub(crate) device_context2_end_event: unsafe extern "system" fn(Raw),
    pub(crate) device_context3_flush1: unsafe extern "system" fn(Raw, i32, usize),
    pub(crate) device_context3_set_hardware_protection_state: unsafe extern "system" fn(Raw, i32),
    pub(crate) device_context3_get_hardware_protection_state:
        unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) device_context4_signal: unsafe extern "system" fn(Raw, Raw, u64) -> i32,
    pub(crate) device_context4_wait: unsafe extern "system" fn(Raw, Raw, u64) -> i32,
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
pub(crate) struct DomainShaderTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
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
pub(crate) struct FenceTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) fence_create_shared_handle:
        unsafe extern "system" fn(Raw, *mut u8, u32, *const u8, *mut u8) -> i32,
    pub(crate) fence_get_completed_value: unsafe extern "system" fn(Raw) -> u64,
    pub(crate) fence_set_event_on_completion: unsafe extern "system" fn(Raw, u64, usize) -> i32,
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
pub(crate) struct GeometryShaderTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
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
pub(crate) struct HullShaderTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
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
pub(crate) struct InfoQueueTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) info_queue_set_message_count_limit: unsafe extern "system" fn(Raw, u64) -> i32,
    pub(crate) info_queue_clear_stored_messages: unsafe extern "system" fn(Raw),
    pub(crate) info_queue_get_message: unsafe extern "system" fn(Raw, u64, *mut u8, *mut u8) -> i32,
    pub(crate) info_queue_get_num_messages_allowed_by_storage_filter:
        unsafe extern "system" fn(Raw) -> u64,
    pub(crate) info_queue_get_num_messages_denied_by_storage_filter:
        unsafe extern "system" fn(Raw) -> u64,
    pub(crate) info_queue_get_num_stored_messages: unsafe extern "system" fn(Raw) -> u64,
    pub(crate) info_queue_get_num_stored_messages_allowed_by_retrieval_filter:
        unsafe extern "system" fn(Raw) -> u64,
    pub(crate) info_queue_get_num_messages_discarded_by_message_count_limit:
        unsafe extern "system" fn(Raw) -> u64,
    pub(crate) info_queue_get_message_count_limit: unsafe extern "system" fn(Raw) -> u64,
    pub(crate) info_queue_add_storage_filter_entries:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) info_queue_get_storage_filter:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) info_queue_clear_storage_filter: unsafe extern "system" fn(Raw),
    pub(crate) info_queue_push_empty_storage_filter: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) info_queue_push_copy_of_storage_filter: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) info_queue_push_storage_filter: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) info_queue_pop_storage_filter: unsafe extern "system" fn(Raw),
    pub(crate) info_queue_get_storage_filter_stack_size: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) info_queue_add_retrieval_filter_entries:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) info_queue_get_retrieval_filter:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) info_queue_clear_retrieval_filter: unsafe extern "system" fn(Raw),
    pub(crate) info_queue_push_empty_retrieval_filter: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) info_queue_push_copy_of_retrieval_filter: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) info_queue_push_retrieval_filter: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) info_queue_pop_retrieval_filter: unsafe extern "system" fn(Raw),
    pub(crate) info_queue_get_retrieval_filter_stack_size: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) info_queue_add_message:
        unsafe extern "system" fn(Raw, i32, i32, i32, *const u8) -> i32,
    pub(crate) info_queue_add_application_message:
        unsafe extern "system" fn(Raw, i32, *const u8) -> i32,
    pub(crate) info_queue_set_break_on_category: unsafe extern "system" fn(Raw, i32, i32) -> i32,
    pub(crate) info_queue_set_break_on_severity: unsafe extern "system" fn(Raw, i32, i32) -> i32,
    pub(crate) info_queue_set_break_on_id: unsafe extern "system" fn(Raw, i32, i32) -> i32,
    pub(crate) info_queue_get_break_on_category: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) info_queue_get_break_on_severity: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) info_queue_get_break_on_id: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) info_queue_set_mute_debug_output: unsafe extern "system" fn(Raw, i32),
    pub(crate) info_queue_get_mute_debug_output: unsafe extern "system" fn(Raw) -> i32,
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
pub(crate) struct InputLayoutTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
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
pub(crate) struct MultithreadTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) multithread_enter: unsafe extern "system" fn(Raw),
    pub(crate) multithread_leave: unsafe extern "system" fn(Raw),
    pub(crate) multithread_set_multithread_protected: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) multithread_get_multithread_protected: unsafe extern "system" fn(Raw) -> i32,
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
pub(crate) struct PixelShaderTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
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
pub(crate) struct PredicateTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) asynchronous_get_data_size: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) query_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct QueryTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) asynchronous_get_data_size: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) query_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct Query1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) asynchronous_get_data_size: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) query_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) query1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct RasterizerStateTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) rasterizer_state_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct RasterizerState1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) rasterizer_state_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) rasterizer_state1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct RasterizerState2Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) rasterizer_state_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) rasterizer_state1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) rasterizer_state2_get_desc2: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct RefDefaultTrackingOptionsTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) ref_default_tracking_options_set_tracking_options:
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
pub(crate) struct RefTrackingOptionsTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) ref_tracking_options_set_tracking_options:
        unsafe extern "system" fn(Raw, u32) -> i32,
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
pub(crate) struct RenderTargetViewTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) render_target_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct RenderTargetView1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) render_target_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) render_target_view1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct ResourceTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) resource_get_type: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32),
    pub(crate) resource_get_eviction_priority: unsafe extern "system" fn(Raw) -> u32,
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
pub(crate) struct SamplerStateTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) sampler_state_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct ShaderResourceViewTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) shader_resource_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct ShaderResourceView1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) shader_resource_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) shader_resource_view1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct ShaderTraceTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) shader_trace_trace_ready: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) shader_trace_reset_trace: unsafe extern "system" fn(Raw),
    pub(crate) shader_trace_get_trace_stats: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) shader_trace_ps_select_stamp: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) shader_trace_get_initial_register_contents:
        unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub(crate) shader_trace_get_step: unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub(crate) shader_trace_get_written_register:
        unsafe extern "system" fn(Raw, u32, u32, *mut u8, *mut u8) -> i32,
    pub(crate) shader_trace_get_read_register:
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
pub(crate) struct ShaderTraceFactoryTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) shader_trace_factory_create_shader_trace:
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
pub(crate) struct SwitchToRefTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) switch_to_ref_set_use_ref: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) switch_to_ref_get_use_ref: unsafe extern "system" fn(Raw) -> i32,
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
pub(crate) struct Texture1DTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) resource_get_type: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32),
    pub(crate) resource_get_eviction_priority: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) texture_1d_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct Texture2DTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) resource_get_type: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32),
    pub(crate) resource_get_eviction_priority: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) texture_2d_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct Texture2D1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) resource_get_type: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32),
    pub(crate) resource_get_eviction_priority: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) texture_2d_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) texture_2d1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct Texture3DTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) resource_get_type: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32),
    pub(crate) resource_get_eviction_priority: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) texture_3d_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct Texture3D1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) resource_get_type: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32),
    pub(crate) resource_get_eviction_priority: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) texture_3d_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) texture_3d1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct TracingDeviceTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) tracing_device_set_shader_tracking_options_by_type:
        unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub(crate) tracing_device_set_shader_tracking_options:
        unsafe extern "system" fn(Raw, Raw, u32) -> i32,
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
pub(crate) struct UnorderedAccessViewTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) unordered_access_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct UnorderedAccessView1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) unordered_access_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) unordered_access_view1_get_desc1: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct VertexShaderTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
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
pub(crate) struct VideoContextTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) video_context_get_decoder_buffer:
        unsafe extern "system" fn(Raw, Raw, i32, *mut u8, *mut u8) -> i32,
    pub(crate) video_context_release_decoder_buffer:
        unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub(crate) video_context_decoder_begin_frame:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, *const u8) -> i32,
    pub(crate) video_context_decoder_end_frame: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) video_context_submit_decoder_buffers:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_decoder_extension: unsafe extern "system" fn(Raw, Raw, *mut u8) -> i32,
    pub(crate) video_context_video_processor_set_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub(crate) video_context_video_processor_set_output_background_color:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub(crate) video_context_video_processor_set_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) video_context_video_processor_set_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub(crate) video_context_video_processor_set_output_constriction:
        unsafe extern "system" fn(Raw, Raw, i32, u64),
    pub(crate) video_context_video_processor_set_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) video_context_video_processor_set_output_extension:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_get_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_background_color:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub(crate) video_context_video_processor_get_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_constriction:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub(crate) video_context_video_processor_get_output_extension:
        unsafe extern "system" fn(Raw, Raw, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_set_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub(crate) video_context_video_processor_set_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8),
    pub(crate) video_context_video_processor_set_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, *const u8),
    pub(crate) video_context_video_processor_set_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub(crate) video_context_video_processor_set_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub(crate) video_context_video_processor_set_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32),
    pub(crate) video_context_video_processor_set_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *const u8),
    pub(crate) video_context_video_processor_set_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8, *const u8),
    pub(crate) video_context_video_processor_set_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32, f32),
    pub(crate) video_context_video_processor_set_stream_stereo_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32, i32, i32, i32),
    pub(crate) video_context_video_processor_set_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub(crate) video_context_video_processor_set_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32),
    pub(crate) video_context_video_processor_set_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_get_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_stereo_format:
        unsafe extern "system" fn(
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
    pub(crate) video_context_video_processor_get_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, u32, *mut u8) -> i32,
    pub(crate) video_context_negotiate_crypto_session_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_encryption_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, Raw, u32, *mut u8),
    pub(crate) video_context_decryption_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, Raw, *const u8, u32, *const u8, u32, *mut u8),
    pub(crate) video_context_start_session_key_refresh:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_finish_session_key_refresh: unsafe extern "system" fn(Raw, Raw),
    pub(crate) video_context_get_encryption_blt_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_negotiate_authenticated_channel_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_query_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_context_configure_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *mut u8) -> i32,
    pub(crate) video_context_video_processor_set_stream_rotation:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32),
    pub(crate) video_context_video_processor_get_stream_rotation:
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
pub(crate) struct VideoContext1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) video_context_get_decoder_buffer:
        unsafe extern "system" fn(Raw, Raw, i32, *mut u8, *mut u8) -> i32,
    pub(crate) video_context_release_decoder_buffer:
        unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub(crate) video_context_decoder_begin_frame:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, *const u8) -> i32,
    pub(crate) video_context_decoder_end_frame: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) video_context_submit_decoder_buffers:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_decoder_extension: unsafe extern "system" fn(Raw, Raw, *mut u8) -> i32,
    pub(crate) video_context_video_processor_set_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub(crate) video_context_video_processor_set_output_background_color:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub(crate) video_context_video_processor_set_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) video_context_video_processor_set_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub(crate) video_context_video_processor_set_output_constriction:
        unsafe extern "system" fn(Raw, Raw, i32, u64),
    pub(crate) video_context_video_processor_set_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) video_context_video_processor_set_output_extension:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_get_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_background_color:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub(crate) video_context_video_processor_get_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_constriction:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub(crate) video_context_video_processor_get_output_extension:
        unsafe extern "system" fn(Raw, Raw, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_set_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub(crate) video_context_video_processor_set_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8),
    pub(crate) video_context_video_processor_set_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, *const u8),
    pub(crate) video_context_video_processor_set_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub(crate) video_context_video_processor_set_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub(crate) video_context_video_processor_set_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32),
    pub(crate) video_context_video_processor_set_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *const u8),
    pub(crate) video_context_video_processor_set_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8, *const u8),
    pub(crate) video_context_video_processor_set_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32, f32),
    pub(crate) video_context_video_processor_set_stream_stereo_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32, i32, i32, i32),
    pub(crate) video_context_video_processor_set_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub(crate) video_context_video_processor_set_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32),
    pub(crate) video_context_video_processor_set_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_get_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_stereo_format:
        unsafe extern "system" fn(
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
    pub(crate) video_context_video_processor_get_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, u32, *mut u8) -> i32,
    pub(crate) video_context_negotiate_crypto_session_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_encryption_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, Raw, u32, *mut u8),
    pub(crate) video_context_decryption_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, Raw, *const u8, u32, *const u8, u32, *mut u8),
    pub(crate) video_context_start_session_key_refresh:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_finish_session_key_refresh: unsafe extern "system" fn(Raw, Raw),
    pub(crate) video_context_get_encryption_blt_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_negotiate_authenticated_channel_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_query_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_context_configure_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *mut u8) -> i32,
    pub(crate) video_context_video_processor_set_stream_rotation:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32),
    pub(crate) video_context_video_processor_get_stream_rotation:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub(crate) video_context1_submit_decoder_buffers1:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context1_get_data_for_new_hardware_key:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *mut u8) -> i32,
    pub(crate) video_context1_check_crypto_session_status:
        unsafe extern "system" fn(Raw, Raw, *mut u8) -> i32,
    pub(crate) video_context1_decoder_enable_downsampling:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8, u32) -> i32,
    pub(crate) video_context1_decoder_update_downsampling:
        unsafe extern "system" fn(Raw, Raw, *const u8) -> i32,
    pub(crate) video_context1_video_processor_set_output_color_space1:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) video_context1_video_processor_set_output_shader_usage:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) video_context1_video_processor_get_output_color_space1:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub(crate) video_context1_video_processor_get_output_shader_usage:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub(crate) video_context1_video_processor_set_stream_color_space1:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub(crate) video_context1_video_processor_set_stream_mirror:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32),
    pub(crate) video_context1_video_processor_get_stream_color_space1:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context1_video_processor_get_stream_mirror:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub(crate) video_context1_video_processor_get_behavior_hints:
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
pub(crate) struct VideoContext2Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) video_context_get_decoder_buffer:
        unsafe extern "system" fn(Raw, Raw, i32, *mut u8, *mut u8) -> i32,
    pub(crate) video_context_release_decoder_buffer:
        unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub(crate) video_context_decoder_begin_frame:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, *const u8) -> i32,
    pub(crate) video_context_decoder_end_frame: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) video_context_submit_decoder_buffers:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_decoder_extension: unsafe extern "system" fn(Raw, Raw, *mut u8) -> i32,
    pub(crate) video_context_video_processor_set_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub(crate) video_context_video_processor_set_output_background_color:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub(crate) video_context_video_processor_set_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) video_context_video_processor_set_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub(crate) video_context_video_processor_set_output_constriction:
        unsafe extern "system" fn(Raw, Raw, i32, u64),
    pub(crate) video_context_video_processor_set_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) video_context_video_processor_set_output_extension:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_get_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_background_color:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub(crate) video_context_video_processor_get_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_constriction:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub(crate) video_context_video_processor_get_output_extension:
        unsafe extern "system" fn(Raw, Raw, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_set_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub(crate) video_context_video_processor_set_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8),
    pub(crate) video_context_video_processor_set_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, *const u8),
    pub(crate) video_context_video_processor_set_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub(crate) video_context_video_processor_set_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub(crate) video_context_video_processor_set_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32),
    pub(crate) video_context_video_processor_set_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *const u8),
    pub(crate) video_context_video_processor_set_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8, *const u8),
    pub(crate) video_context_video_processor_set_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32, f32),
    pub(crate) video_context_video_processor_set_stream_stereo_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32, i32, i32, i32),
    pub(crate) video_context_video_processor_set_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub(crate) video_context_video_processor_set_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32),
    pub(crate) video_context_video_processor_set_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_get_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_stereo_format:
        unsafe extern "system" fn(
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
    pub(crate) video_context_video_processor_get_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, u32, *mut u8) -> i32,
    pub(crate) video_context_negotiate_crypto_session_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_encryption_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, Raw, u32, *mut u8),
    pub(crate) video_context_decryption_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, Raw, *const u8, u32, *const u8, u32, *mut u8),
    pub(crate) video_context_start_session_key_refresh:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_finish_session_key_refresh: unsafe extern "system" fn(Raw, Raw),
    pub(crate) video_context_get_encryption_blt_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_negotiate_authenticated_channel_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_query_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_context_configure_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *mut u8) -> i32,
    pub(crate) video_context_video_processor_set_stream_rotation:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32),
    pub(crate) video_context_video_processor_get_stream_rotation:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub(crate) video_context1_submit_decoder_buffers1:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context1_get_data_for_new_hardware_key:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *mut u8) -> i32,
    pub(crate) video_context1_check_crypto_session_status:
        unsafe extern "system" fn(Raw, Raw, *mut u8) -> i32,
    pub(crate) video_context1_decoder_enable_downsampling:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8, u32) -> i32,
    pub(crate) video_context1_decoder_update_downsampling:
        unsafe extern "system" fn(Raw, Raw, *const u8) -> i32,
    pub(crate) video_context1_video_processor_set_output_color_space1:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) video_context1_video_processor_set_output_shader_usage:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) video_context1_video_processor_get_output_color_space1:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub(crate) video_context1_video_processor_get_output_shader_usage:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub(crate) video_context1_video_processor_set_stream_color_space1:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub(crate) video_context1_video_processor_set_stream_mirror:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32),
    pub(crate) video_context1_video_processor_get_stream_color_space1:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context1_video_processor_get_stream_mirror:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub(crate) video_context1_video_processor_get_behavior_hints:
        unsafe extern "system" fn(Raw, Raw, u32, u32, i32, u32, *const u8, *mut u8) -> i32,
    pub(crate) video_context2_video_processor_set_output_hdr_meta_data:
        unsafe extern "system" fn(Raw, Raw, i32, u32, *const u8),
    pub(crate) video_context2_video_processor_get_output_hdr_meta_data:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, *mut u8),
    pub(crate) video_context2_video_processor_set_stream_hdr_meta_data:
        unsafe extern "system" fn(Raw, Raw, u32, i32, u32, *const u8),
    pub(crate) video_context2_video_processor_get_stream_hdr_meta_data:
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
pub(crate) struct VideoContext3Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) video_context_get_decoder_buffer:
        unsafe extern "system" fn(Raw, Raw, i32, *mut u8, *mut u8) -> i32,
    pub(crate) video_context_release_decoder_buffer:
        unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub(crate) video_context_decoder_begin_frame:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, *const u8) -> i32,
    pub(crate) video_context_decoder_end_frame: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) video_context_submit_decoder_buffers:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_decoder_extension: unsafe extern "system" fn(Raw, Raw, *mut u8) -> i32,
    pub(crate) video_context_video_processor_set_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub(crate) video_context_video_processor_set_output_background_color:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8),
    pub(crate) video_context_video_processor_set_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *const u8),
    pub(crate) video_context_video_processor_set_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub(crate) video_context_video_processor_set_output_constriction:
        unsafe extern "system" fn(Raw, Raw, i32, u64),
    pub(crate) video_context_video_processor_set_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) video_context_video_processor_set_output_extension:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_get_output_target_rect:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_background_color:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_color_space:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub(crate) video_context_video_processor_get_output_alpha_fill_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_constriction:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_output_stereo_mode:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub(crate) video_context_video_processor_get_output_extension:
        unsafe extern "system" fn(Raw, Raw, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_set_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub(crate) video_context_video_processor_set_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8),
    pub(crate) video_context_video_processor_set_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, *const u8),
    pub(crate) video_context_video_processor_set_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub(crate) video_context_video_processor_set_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8),
    pub(crate) video_context_video_processor_set_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32),
    pub(crate) video_context_video_processor_set_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *const u8),
    pub(crate) video_context_video_processor_set_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *const u8, *const u8),
    pub(crate) video_context_video_processor_set_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, i32, f32, f32),
    pub(crate) video_context_video_processor_set_stream_stereo_format:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32, i32, i32, i32),
    pub(crate) video_context_video_processor_set_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub(crate) video_context_video_processor_set_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32),
    pub(crate) video_context_video_processor_set_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_get_stream_frame_format:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_color_space:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_output_rate:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_source_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_dest_rect:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_alpha:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_palette:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_pixel_aspect_ratio:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_luma_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_stereo_format:
        unsafe extern "system" fn(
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
    pub(crate) video_context_video_processor_get_stream_auto_processing_mode:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_video_processor_get_stream_filter:
        unsafe extern "system" fn(Raw, Raw, u32, i32, *mut u8, *mut u8),
    pub(crate) video_context_video_processor_get_stream_extension:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_context_video_processor_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, u32, *mut u8) -> i32,
    pub(crate) video_context_negotiate_crypto_session_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_encryption_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, Raw, u32, *mut u8),
    pub(crate) video_context_decryption_blt:
        unsafe extern "system" fn(Raw, Raw, Raw, Raw, *const u8, u32, *const u8, u32, *mut u8),
    pub(crate) video_context_start_session_key_refresh:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context_finish_session_key_refresh: unsafe extern "system" fn(Raw, Raw),
    pub(crate) video_context_get_encryption_blt_key:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_negotiate_authenticated_channel_key_exchange:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context_query_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_context_configure_authenticated_channel:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *mut u8) -> i32,
    pub(crate) video_context_video_processor_set_stream_rotation:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32),
    pub(crate) video_context_video_processor_get_stream_rotation:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8),
    pub(crate) video_context1_submit_decoder_buffers1:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8) -> i32,
    pub(crate) video_context1_get_data_for_new_hardware_key:
        unsafe extern "system" fn(Raw, Raw, u32, *const u8, *mut u8) -> i32,
    pub(crate) video_context1_check_crypto_session_status:
        unsafe extern "system" fn(Raw, Raw, *mut u8) -> i32,
    pub(crate) video_context1_decoder_enable_downsampling:
        unsafe extern "system" fn(Raw, Raw, i32, *const u8, u32) -> i32,
    pub(crate) video_context1_decoder_update_downsampling:
        unsafe extern "system" fn(Raw, Raw, *const u8) -> i32,
    pub(crate) video_context1_video_processor_set_output_color_space1:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) video_context1_video_processor_set_output_shader_usage:
        unsafe extern "system" fn(Raw, Raw, i32),
    pub(crate) video_context1_video_processor_get_output_color_space1:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub(crate) video_context1_video_processor_get_output_shader_usage:
        unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub(crate) video_context1_video_processor_set_stream_color_space1:
        unsafe extern "system" fn(Raw, Raw, u32, i32),
    pub(crate) video_context1_video_processor_set_stream_mirror:
        unsafe extern "system" fn(Raw, Raw, u32, i32, i32, i32),
    pub(crate) video_context1_video_processor_get_stream_color_space1:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8),
    pub(crate) video_context1_video_processor_get_stream_mirror:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, *mut u8, *mut u8),
    pub(crate) video_context1_video_processor_get_behavior_hints:
        unsafe extern "system" fn(Raw, Raw, u32, u32, i32, u32, *const u8, *mut u8) -> i32,
    pub(crate) video_context2_video_processor_set_output_hdr_meta_data:
        unsafe extern "system" fn(Raw, Raw, i32, u32, *const u8),
    pub(crate) video_context2_video_processor_get_output_hdr_meta_data:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, *mut u8),
    pub(crate) video_context2_video_processor_set_stream_hdr_meta_data:
        unsafe extern "system" fn(Raw, Raw, u32, i32, u32, *const u8),
    pub(crate) video_context2_video_processor_get_stream_hdr_meta_data:
        unsafe extern "system" fn(Raw, Raw, u32, *mut u8, u32, *mut u8),
    pub(crate) video_context3_decoder_begin_frame1:
        unsafe extern "system" fn(Raw, Raw, Raw, u32, *const u8, u32, *const u8, *const Raw) -> i32,
    pub(crate) video_context3_submit_decoder_buffers2:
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
pub(crate) struct VideoDecoderTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) video_decoder_get_creation_parameters:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) video_decoder_get_driver_handle: unsafe extern "system" fn(Raw, *mut u8) -> i32,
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
pub(crate) struct VideoDecoderOutputViewTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) video_decoder_output_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct VideoDeviceTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) video_device_create_video_decoder:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_create_video_processor:
        unsafe extern "system" fn(Raw, Raw, u32, *mut Raw) -> i32,
    pub(crate) video_device_create_authenticated_channel:
        unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
    pub(crate) video_device_create_crypto_session:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_create_video_decoder_output_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_create_video_processor_input_view:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_create_video_processor_output_view:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_create_video_processor_enumerator:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_get_video_decoder_profile_count: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) video_device_get_video_decoder_profile:
        unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub(crate) video_device_check_video_decoder_format:
        unsafe extern "system" fn(Raw, *const u8, i32, *mut u8) -> i32,
    pub(crate) video_device_get_video_decoder_config_count:
        unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub(crate) video_device_get_video_decoder_config:
        unsafe extern "system" fn(Raw, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_device_get_content_protection_caps:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut u8) -> i32,
    pub(crate) video_device_check_crypto_key_exchange:
        unsafe extern "system" fn(Raw, *const u8, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_device_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) video_device_set_private_data_interface:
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
pub(crate) struct VideoDevice1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) video_device_create_video_decoder:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_create_video_processor:
        unsafe extern "system" fn(Raw, Raw, u32, *mut Raw) -> i32,
    pub(crate) video_device_create_authenticated_channel:
        unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
    pub(crate) video_device_create_crypto_session:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_create_video_decoder_output_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_create_video_processor_input_view:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_create_video_processor_output_view:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_create_video_processor_enumerator:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_get_video_decoder_profile_count: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) video_device_get_video_decoder_profile:
        unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub(crate) video_device_check_video_decoder_format:
        unsafe extern "system" fn(Raw, *const u8, i32, *mut u8) -> i32,
    pub(crate) video_device_get_video_decoder_config_count:
        unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub(crate) video_device_get_video_decoder_config:
        unsafe extern "system" fn(Raw, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_device_get_content_protection_caps:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut u8) -> i32,
    pub(crate) video_device_check_crypto_key_exchange:
        unsafe extern "system" fn(Raw, *const u8, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_device_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) video_device_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) video_device1_get_crypto_session_private_data_size:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *const u8, *mut u8, *mut u8) -> i32,
    pub(crate) video_device1_get_video_decoder_caps: unsafe extern "system" fn(
        Raw,
        *const u8,
        u32,
        u32,
        *const u8,
        u32,
        *const u8,
        *mut u8,
    ) -> i32,
    pub(crate) video_device1_check_video_decoder_downsampling: unsafe extern "system" fn(
        Raw,
        *const u8,
        i32,
        *const u8,
        *const u8,
        *const u8,
        *mut u8,
        *mut u8,
    )
        -> i32,
    pub(crate) video_device1_recommend_video_decoder_downsample_parameters:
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
pub(crate) struct VideoDevice2Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) video_device_create_video_decoder:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_create_video_processor:
        unsafe extern "system" fn(Raw, Raw, u32, *mut Raw) -> i32,
    pub(crate) video_device_create_authenticated_channel:
        unsafe extern "system" fn(Raw, i32, *mut Raw) -> i32,
    pub(crate) video_device_create_crypto_session:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_create_video_decoder_output_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_create_video_processor_input_view:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_create_video_processor_output_view:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_create_video_processor_enumerator:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) video_device_get_video_decoder_profile_count: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) video_device_get_video_decoder_profile:
        unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub(crate) video_device_check_video_decoder_format:
        unsafe extern "system" fn(Raw, *const u8, i32, *mut u8) -> i32,
    pub(crate) video_device_get_video_decoder_config_count:
        unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub(crate) video_device_get_video_decoder_config:
        unsafe extern "system" fn(Raw, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_device_get_content_protection_caps:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut u8) -> i32,
    pub(crate) video_device_check_crypto_key_exchange:
        unsafe extern "system" fn(Raw, *const u8, *const u8, u32, *mut u8) -> i32,
    pub(crate) video_device_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) video_device_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) video_device1_get_crypto_session_private_data_size:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *const u8, *mut u8, *mut u8) -> i32,
    pub(crate) video_device1_get_video_decoder_caps: unsafe extern "system" fn(
        Raw,
        *const u8,
        u32,
        u32,
        *const u8,
        u32,
        *const u8,
        *mut u8,
    ) -> i32,
    pub(crate) video_device1_check_video_decoder_downsampling: unsafe extern "system" fn(
        Raw,
        *const u8,
        i32,
        *const u8,
        *const u8,
        *const u8,
        *mut u8,
        *mut u8,
    )
        -> i32,
    pub(crate) video_device1_recommend_video_decoder_downsample_parameters:
        unsafe extern "system" fn(Raw, *const u8, i32, *const u8, *const u8, *mut u8) -> i32,
    pub(crate) video_device2_check_feature_support:
        unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub(crate) video_device2_negotiate_crypto_session_key_exchange_mt:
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
pub(crate) struct VideoProcessorTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) video_processor_get_content_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) video_processor_get_rate_conversion_caps: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct VideoProcessorEnumeratorTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) video_processor_enumerator_get_video_processor_content_desc:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) video_processor_enumerator_check_video_processor_format:
        unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub(crate) video_processor_enumerator_get_video_processor_caps:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) video_processor_enumerator_get_video_processor_rate_conversion_caps:
        unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub(crate) video_processor_enumerator_get_video_processor_custom_rate:
        unsafe extern "system" fn(Raw, u32, u32, *mut u8) -> i32,
    pub(crate) video_processor_enumerator_get_video_processor_filter_range:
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
pub(crate) struct VideoProcessorEnumerator1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) video_processor_enumerator_get_video_processor_content_desc:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) video_processor_enumerator_check_video_processor_format:
        unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub(crate) video_processor_enumerator_get_video_processor_caps:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) video_processor_enumerator_get_video_processor_rate_conversion_caps:
        unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub(crate) video_processor_enumerator_get_video_processor_custom_rate:
        unsafe extern "system" fn(Raw, u32, u32, *mut u8) -> i32,
    pub(crate) video_processor_enumerator_get_video_processor_filter_range:
        unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub(crate) video_processor_enumerator1_check_video_processor_format_conversion:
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
pub(crate) struct VideoProcessorInputViewTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) video_processor_input_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct VideoProcessorOutputViewTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) video_processor_output_view_get_desc: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct ViewTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) view_get_resource: unsafe extern "system" fn(Raw, *mut u8),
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
pub(crate) struct DeviceContextStateTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut Raw),
    pub(crate) device_child_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_child_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) device_child_set_private_data_interface:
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
pub(crate) struct UserDefinedAnnotationTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) user_defined_annotation_begin_event:
        unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) user_defined_annotation_end_event: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) user_defined_annotation_set_marker: unsafe extern "system" fn(Raw, *const u8),
    pub(crate) user_defined_annotation_get_status: unsafe extern "system" fn(Raw) -> i32,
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

/// Writes down where each entry of each table lies.
macro_rules! entries {
    ($($table:ident of $interface:literal { $($method:literal is $entry:ident,)* })*) => {
        &[$($(($interface, $method, core::mem::offset_of!($table, $entry)),)*)*]
    };
}

/// Where each entry of each table lies: the table's interface, the method's documented path, and how many bytes into the table it is.
/// The C between the glues (tests/documented) says where the header puts each.
pub const ENTRIES: &[(&str, &str, usize)] = entries! {
    AsynchronousTable of "ID3D11Asynchronous" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11Asynchronous::GetDataSize" is asynchronous_get_data_size,
    }
    AuthenticatedChannelTable of "ID3D11AuthenticatedChannel" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11AuthenticatedChannel::GetCertificateSize" is authenticated_channel_get_certificate_size,
        "ID3D11AuthenticatedChannel::GetCertificate" is authenticated_channel_get_certificate,
        "ID3D11AuthenticatedChannel::GetChannelHandle" is authenticated_channel_get_channel_handle,
    }
    BlendStateTable of "ID3D11BlendState" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11BlendState::GetDesc" is blend_state_get_desc,
    }
    BlendState1Table of "ID3D11BlendState1" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11BlendState::GetDesc" is blend_state_get_desc,
        "ID3D11BlendState1::GetDesc1" is blend_state1_get_desc1,
    }
    BufferTable of "ID3D11Buffer" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11Resource::GetType" is resource_get_type,
        "ID3D11Resource::SetEvictionPriority" is resource_set_eviction_priority,
        "ID3D11Resource::GetEvictionPriority" is resource_get_eviction_priority,
        "ID3D11Buffer::GetDesc" is buffer_get_desc,
    }
    ClassInstanceTable of "ID3D11ClassInstance" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11ClassInstance::GetClassLinkage" is class_instance_get_class_linkage,
        "ID3D11ClassInstance::GetDesc" is class_instance_get_desc,
        "ID3D11ClassInstance::GetInstanceName" is class_instance_get_instance_name,
        "ID3D11ClassInstance::GetTypeName" is class_instance_get_type_name,
    }
    ClassLinkageTable of "ID3D11ClassLinkage" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11ClassLinkage::GetClassInstance" is class_linkage_get_class_instance,
        "ID3D11ClassLinkage::CreateClassInstance" is class_linkage_create_class_instance,
    }
    CommandListTable of "ID3D11CommandList" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11CommandList::GetContextFlags" is command_list_get_context_flags,
    }
    ComputeShaderTable of "ID3D11ComputeShader" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
    }
    CounterTable of "ID3D11Counter" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11Asynchronous::GetDataSize" is asynchronous_get_data_size,
        "ID3D11Counter::GetDesc" is counter_get_desc,
    }
    CryptoSessionTable of "ID3D11CryptoSession" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11CryptoSession::GetCryptoType" is crypto_session_get_crypto_type,
        "ID3D11CryptoSession::GetDecoderProfile" is crypto_session_get_decoder_profile,
        "ID3D11CryptoSession::GetCertificateSize" is crypto_session_get_certificate_size,
        "ID3D11CryptoSession::GetCertificate" is crypto_session_get_certificate,
        "ID3D11CryptoSession::GetCryptoSessionHandle" is crypto_session_get_crypto_session_handle,
    }
    DebugTable of "ID3D11Debug" {
        "ID3D11Debug::SetFeatureMask" is debug_set_feature_mask,
        "ID3D11Debug::GetFeatureMask" is debug_get_feature_mask,
        "ID3D11Debug::SetPresentPerRenderOpDelay" is debug_set_present_per_render_op_delay,
        "ID3D11Debug::GetPresentPerRenderOpDelay" is debug_get_present_per_render_op_delay,
        "ID3D11Debug::SetSwapChain" is debug_set_swap_chain,
        "ID3D11Debug::GetSwapChain" is debug_get_swap_chain,
        "ID3D11Debug::ValidateContext" is debug_validate_context,
        "ID3D11Debug::ReportLiveDeviceObjects" is debug_report_live_device_objects,
        "ID3D11Debug::ValidateContextForDispatch" is debug_validate_context_for_dispatch,
    }
    DepthStencilStateTable of "ID3D11DepthStencilState" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11DepthStencilState::GetDesc" is depth_stencil_state_get_desc,
    }
    DepthStencilViewTable of "ID3D11DepthStencilView" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11View::GetResource" is view_get_resource,
        "ID3D11DepthStencilView::GetDesc" is depth_stencil_view_get_desc,
    }
    DeviceTable of "ID3D11Device" {
        "ID3D11Device::CreateBuffer" is device_create_buffer,
        "ID3D11Device::CreateTexture1D" is device_create_texture_1d,
        "ID3D11Device::CreateTexture2D" is device_create_texture_2d,
        "ID3D11Device::CreateTexture3D" is device_create_texture_3d,
        "ID3D11Device::CreateShaderResourceView" is device_create_shader_resource_view,
        "ID3D11Device::CreateUnorderedAccessView" is device_create_unordered_access_view,
        "ID3D11Device::CreateRenderTargetView" is device_create_render_target_view,
        "ID3D11Device::CreateDepthStencilView" is device_create_depth_stencil_view,
        "ID3D11Device::CreateInputLayout" is device_create_input_layout,
        "ID3D11Device::CreateVertexShader" is device_create_vertex_shader,
        "ID3D11Device::CreateGeometryShader" is device_create_geometry_shader,
        "ID3D11Device::CreateGeometryShaderWithStreamOutput" is device_create_geometry_shader_with_stream_output,
        "ID3D11Device::CreatePixelShader" is device_create_pixel_shader,
        "ID3D11Device::CreateHullShader" is device_create_hull_shader,
        "ID3D11Device::CreateDomainShader" is device_create_domain_shader,
        "ID3D11Device::CreateComputeShader" is device_create_compute_shader,
        "ID3D11Device::CreateClassLinkage" is device_create_class_linkage,
        "ID3D11Device::CreateBlendState" is device_create_blend_state,
        "ID3D11Device::CreateDepthStencilState" is device_create_depth_stencil_state,
        "ID3D11Device::CreateRasterizerState" is device_create_rasterizer_state,
        "ID3D11Device::CreateSamplerState" is device_create_sampler_state,
        "ID3D11Device::CreateQuery" is device_create_query,
        "ID3D11Device::CreatePredicate" is device_create_predicate,
        "ID3D11Device::CreateCounter" is device_create_counter,
        "ID3D11Device::CreateDeferredContext" is device_create_deferred_context,
        "ID3D11Device::OpenSharedResource" is device_open_shared_resource,
        "ID3D11Device::CheckFormatSupport" is device_check_format_support,
        "ID3D11Device::CheckMultisampleQualityLevels" is device_check_multisample_quality_levels,
        "ID3D11Device::CheckCounterInfo" is device_check_counter_info,
        "ID3D11Device::CheckCounter" is device_check_counter,
        "ID3D11Device::CheckFeatureSupport" is device_check_feature_support,
        "ID3D11Device::GetPrivateData" is device_get_private_data,
        "ID3D11Device::SetPrivateData" is device_set_private_data,
        "ID3D11Device::SetPrivateDataInterface" is device_set_private_data_interface,
        "ID3D11Device::GetFeatureLevel" is device_get_feature_level,
        "ID3D11Device::GetCreationFlags" is device_get_creation_flags,
        "ID3D11Device::GetDeviceRemovedReason" is device_get_device_removed_reason,
        "ID3D11Device::GetImmediateContext" is device_get_immediate_context,
        "ID3D11Device::SetExceptionMode" is device_set_exception_mode,
        "ID3D11Device::GetExceptionMode" is device_get_exception_mode,
    }
    Device1Table of "ID3D11Device1" {
        "ID3D11Device::CreateBuffer" is device_create_buffer,
        "ID3D11Device::CreateTexture1D" is device_create_texture_1d,
        "ID3D11Device::CreateTexture2D" is device_create_texture_2d,
        "ID3D11Device::CreateTexture3D" is device_create_texture_3d,
        "ID3D11Device::CreateShaderResourceView" is device_create_shader_resource_view,
        "ID3D11Device::CreateUnorderedAccessView" is device_create_unordered_access_view,
        "ID3D11Device::CreateRenderTargetView" is device_create_render_target_view,
        "ID3D11Device::CreateDepthStencilView" is device_create_depth_stencil_view,
        "ID3D11Device::CreateInputLayout" is device_create_input_layout,
        "ID3D11Device::CreateVertexShader" is device_create_vertex_shader,
        "ID3D11Device::CreateGeometryShader" is device_create_geometry_shader,
        "ID3D11Device::CreateGeometryShaderWithStreamOutput" is device_create_geometry_shader_with_stream_output,
        "ID3D11Device::CreatePixelShader" is device_create_pixel_shader,
        "ID3D11Device::CreateHullShader" is device_create_hull_shader,
        "ID3D11Device::CreateDomainShader" is device_create_domain_shader,
        "ID3D11Device::CreateComputeShader" is device_create_compute_shader,
        "ID3D11Device::CreateClassLinkage" is device_create_class_linkage,
        "ID3D11Device::CreateBlendState" is device_create_blend_state,
        "ID3D11Device::CreateDepthStencilState" is device_create_depth_stencil_state,
        "ID3D11Device::CreateRasterizerState" is device_create_rasterizer_state,
        "ID3D11Device::CreateSamplerState" is device_create_sampler_state,
        "ID3D11Device::CreateQuery" is device_create_query,
        "ID3D11Device::CreatePredicate" is device_create_predicate,
        "ID3D11Device::CreateCounter" is device_create_counter,
        "ID3D11Device::CreateDeferredContext" is device_create_deferred_context,
        "ID3D11Device::OpenSharedResource" is device_open_shared_resource,
        "ID3D11Device::CheckFormatSupport" is device_check_format_support,
        "ID3D11Device::CheckMultisampleQualityLevels" is device_check_multisample_quality_levels,
        "ID3D11Device::CheckCounterInfo" is device_check_counter_info,
        "ID3D11Device::CheckCounter" is device_check_counter,
        "ID3D11Device::CheckFeatureSupport" is device_check_feature_support,
        "ID3D11Device::GetPrivateData" is device_get_private_data,
        "ID3D11Device::SetPrivateData" is device_set_private_data,
        "ID3D11Device::SetPrivateDataInterface" is device_set_private_data_interface,
        "ID3D11Device::GetFeatureLevel" is device_get_feature_level,
        "ID3D11Device::GetCreationFlags" is device_get_creation_flags,
        "ID3D11Device::GetDeviceRemovedReason" is device_get_device_removed_reason,
        "ID3D11Device::GetImmediateContext" is device_get_immediate_context,
        "ID3D11Device::SetExceptionMode" is device_set_exception_mode,
        "ID3D11Device::GetExceptionMode" is device_get_exception_mode,
        "ID3D11Device1::GetImmediateContext1" is device1_get_immediate_context1,
        "ID3D11Device1::CreateDeferredContext1" is device1_create_deferred_context1,
        "ID3D11Device1::CreateBlendState1" is device1_create_blend_state1,
        "ID3D11Device1::CreateRasterizerState1" is device1_create_rasterizer_state1,
        "ID3D11Device1::CreateDeviceContextState" is device1_create_device_context_state,
        "ID3D11Device1::OpenSharedResource1" is device1_open_shared_resource1,
        "ID3D11Device1::OpenSharedResourceByName" is device1_open_shared_resource_by_name,
    }
    Device2Table of "ID3D11Device2" {
        "ID3D11Device::CreateBuffer" is device_create_buffer,
        "ID3D11Device::CreateTexture1D" is device_create_texture_1d,
        "ID3D11Device::CreateTexture2D" is device_create_texture_2d,
        "ID3D11Device::CreateTexture3D" is device_create_texture_3d,
        "ID3D11Device::CreateShaderResourceView" is device_create_shader_resource_view,
        "ID3D11Device::CreateUnorderedAccessView" is device_create_unordered_access_view,
        "ID3D11Device::CreateRenderTargetView" is device_create_render_target_view,
        "ID3D11Device::CreateDepthStencilView" is device_create_depth_stencil_view,
        "ID3D11Device::CreateInputLayout" is device_create_input_layout,
        "ID3D11Device::CreateVertexShader" is device_create_vertex_shader,
        "ID3D11Device::CreateGeometryShader" is device_create_geometry_shader,
        "ID3D11Device::CreateGeometryShaderWithStreamOutput" is device_create_geometry_shader_with_stream_output,
        "ID3D11Device::CreatePixelShader" is device_create_pixel_shader,
        "ID3D11Device::CreateHullShader" is device_create_hull_shader,
        "ID3D11Device::CreateDomainShader" is device_create_domain_shader,
        "ID3D11Device::CreateComputeShader" is device_create_compute_shader,
        "ID3D11Device::CreateClassLinkage" is device_create_class_linkage,
        "ID3D11Device::CreateBlendState" is device_create_blend_state,
        "ID3D11Device::CreateDepthStencilState" is device_create_depth_stencil_state,
        "ID3D11Device::CreateRasterizerState" is device_create_rasterizer_state,
        "ID3D11Device::CreateSamplerState" is device_create_sampler_state,
        "ID3D11Device::CreateQuery" is device_create_query,
        "ID3D11Device::CreatePredicate" is device_create_predicate,
        "ID3D11Device::CreateCounter" is device_create_counter,
        "ID3D11Device::CreateDeferredContext" is device_create_deferred_context,
        "ID3D11Device::OpenSharedResource" is device_open_shared_resource,
        "ID3D11Device::CheckFormatSupport" is device_check_format_support,
        "ID3D11Device::CheckMultisampleQualityLevels" is device_check_multisample_quality_levels,
        "ID3D11Device::CheckCounterInfo" is device_check_counter_info,
        "ID3D11Device::CheckCounter" is device_check_counter,
        "ID3D11Device::CheckFeatureSupport" is device_check_feature_support,
        "ID3D11Device::GetPrivateData" is device_get_private_data,
        "ID3D11Device::SetPrivateData" is device_set_private_data,
        "ID3D11Device::SetPrivateDataInterface" is device_set_private_data_interface,
        "ID3D11Device::GetFeatureLevel" is device_get_feature_level,
        "ID3D11Device::GetCreationFlags" is device_get_creation_flags,
        "ID3D11Device::GetDeviceRemovedReason" is device_get_device_removed_reason,
        "ID3D11Device::GetImmediateContext" is device_get_immediate_context,
        "ID3D11Device::SetExceptionMode" is device_set_exception_mode,
        "ID3D11Device::GetExceptionMode" is device_get_exception_mode,
        "ID3D11Device1::GetImmediateContext1" is device1_get_immediate_context1,
        "ID3D11Device1::CreateDeferredContext1" is device1_create_deferred_context1,
        "ID3D11Device1::CreateBlendState1" is device1_create_blend_state1,
        "ID3D11Device1::CreateRasterizerState1" is device1_create_rasterizer_state1,
        "ID3D11Device1::CreateDeviceContextState" is device1_create_device_context_state,
        "ID3D11Device1::OpenSharedResource1" is device1_open_shared_resource1,
        "ID3D11Device1::OpenSharedResourceByName" is device1_open_shared_resource_by_name,
        "ID3D11Device2::GetImmediateContext2" is device2_get_immediate_context2,
        "ID3D11Device2::CreateDeferredContext2" is device2_create_deferred_context2,
        "ID3D11Device2::GetResourceTiling" is device2_get_resource_tiling,
        "ID3D11Device2::CheckMultisampleQualityLevels1" is device2_check_multisample_quality_levels1,
    }
    Device3Table of "ID3D11Device3" {
        "ID3D11Device::CreateBuffer" is device_create_buffer,
        "ID3D11Device::CreateTexture1D" is device_create_texture_1d,
        "ID3D11Device::CreateTexture2D" is device_create_texture_2d,
        "ID3D11Device::CreateTexture3D" is device_create_texture_3d,
        "ID3D11Device::CreateShaderResourceView" is device_create_shader_resource_view,
        "ID3D11Device::CreateUnorderedAccessView" is device_create_unordered_access_view,
        "ID3D11Device::CreateRenderTargetView" is device_create_render_target_view,
        "ID3D11Device::CreateDepthStencilView" is device_create_depth_stencil_view,
        "ID3D11Device::CreateInputLayout" is device_create_input_layout,
        "ID3D11Device::CreateVertexShader" is device_create_vertex_shader,
        "ID3D11Device::CreateGeometryShader" is device_create_geometry_shader,
        "ID3D11Device::CreateGeometryShaderWithStreamOutput" is device_create_geometry_shader_with_stream_output,
        "ID3D11Device::CreatePixelShader" is device_create_pixel_shader,
        "ID3D11Device::CreateHullShader" is device_create_hull_shader,
        "ID3D11Device::CreateDomainShader" is device_create_domain_shader,
        "ID3D11Device::CreateComputeShader" is device_create_compute_shader,
        "ID3D11Device::CreateClassLinkage" is device_create_class_linkage,
        "ID3D11Device::CreateBlendState" is device_create_blend_state,
        "ID3D11Device::CreateDepthStencilState" is device_create_depth_stencil_state,
        "ID3D11Device::CreateRasterizerState" is device_create_rasterizer_state,
        "ID3D11Device::CreateSamplerState" is device_create_sampler_state,
        "ID3D11Device::CreateQuery" is device_create_query,
        "ID3D11Device::CreatePredicate" is device_create_predicate,
        "ID3D11Device::CreateCounter" is device_create_counter,
        "ID3D11Device::CreateDeferredContext" is device_create_deferred_context,
        "ID3D11Device::OpenSharedResource" is device_open_shared_resource,
        "ID3D11Device::CheckFormatSupport" is device_check_format_support,
        "ID3D11Device::CheckMultisampleQualityLevels" is device_check_multisample_quality_levels,
        "ID3D11Device::CheckCounterInfo" is device_check_counter_info,
        "ID3D11Device::CheckCounter" is device_check_counter,
        "ID3D11Device::CheckFeatureSupport" is device_check_feature_support,
        "ID3D11Device::GetPrivateData" is device_get_private_data,
        "ID3D11Device::SetPrivateData" is device_set_private_data,
        "ID3D11Device::SetPrivateDataInterface" is device_set_private_data_interface,
        "ID3D11Device::GetFeatureLevel" is device_get_feature_level,
        "ID3D11Device::GetCreationFlags" is device_get_creation_flags,
        "ID3D11Device::GetDeviceRemovedReason" is device_get_device_removed_reason,
        "ID3D11Device::GetImmediateContext" is device_get_immediate_context,
        "ID3D11Device::SetExceptionMode" is device_set_exception_mode,
        "ID3D11Device::GetExceptionMode" is device_get_exception_mode,
        "ID3D11Device1::GetImmediateContext1" is device1_get_immediate_context1,
        "ID3D11Device1::CreateDeferredContext1" is device1_create_deferred_context1,
        "ID3D11Device1::CreateBlendState1" is device1_create_blend_state1,
        "ID3D11Device1::CreateRasterizerState1" is device1_create_rasterizer_state1,
        "ID3D11Device1::CreateDeviceContextState" is device1_create_device_context_state,
        "ID3D11Device1::OpenSharedResource1" is device1_open_shared_resource1,
        "ID3D11Device1::OpenSharedResourceByName" is device1_open_shared_resource_by_name,
        "ID3D11Device2::GetImmediateContext2" is device2_get_immediate_context2,
        "ID3D11Device2::CreateDeferredContext2" is device2_create_deferred_context2,
        "ID3D11Device2::GetResourceTiling" is device2_get_resource_tiling,
        "ID3D11Device2::CheckMultisampleQualityLevels1" is device2_check_multisample_quality_levels1,
        "ID3D11Device3::CreateTexture2D1" is device3_create_texture_2d1,
        "ID3D11Device3::CreateTexture3D1" is device3_create_texture_3d1,
        "ID3D11Device3::CreateRasterizerState2" is device3_create_rasterizer_state2,
        "ID3D11Device3::CreateShaderResourceView1" is device3_create_shader_resource_view1,
        "ID3D11Device3::CreateUnorderedAccessView1" is device3_create_unordered_access_view1,
        "ID3D11Device3::CreateRenderTargetView1" is device3_create_render_target_view1,
        "ID3D11Device3::CreateQuery1" is device3_create_query1,
        "ID3D11Device3::GetImmediateContext3" is device3_get_immediate_context3,
        "ID3D11Device3::CreateDeferredContext3" is device3_create_deferred_context3,
        "ID3D11Device3::WriteToSubresource" is device3_write_to_subresource,
        "ID3D11Device3::ReadFromSubresource" is device3_read_from_subresource,
    }
    Device4Table of "ID3D11Device4" {
        "ID3D11Device::CreateBuffer" is device_create_buffer,
        "ID3D11Device::CreateTexture1D" is device_create_texture_1d,
        "ID3D11Device::CreateTexture2D" is device_create_texture_2d,
        "ID3D11Device::CreateTexture3D" is device_create_texture_3d,
        "ID3D11Device::CreateShaderResourceView" is device_create_shader_resource_view,
        "ID3D11Device::CreateUnorderedAccessView" is device_create_unordered_access_view,
        "ID3D11Device::CreateRenderTargetView" is device_create_render_target_view,
        "ID3D11Device::CreateDepthStencilView" is device_create_depth_stencil_view,
        "ID3D11Device::CreateInputLayout" is device_create_input_layout,
        "ID3D11Device::CreateVertexShader" is device_create_vertex_shader,
        "ID3D11Device::CreateGeometryShader" is device_create_geometry_shader,
        "ID3D11Device::CreateGeometryShaderWithStreamOutput" is device_create_geometry_shader_with_stream_output,
        "ID3D11Device::CreatePixelShader" is device_create_pixel_shader,
        "ID3D11Device::CreateHullShader" is device_create_hull_shader,
        "ID3D11Device::CreateDomainShader" is device_create_domain_shader,
        "ID3D11Device::CreateComputeShader" is device_create_compute_shader,
        "ID3D11Device::CreateClassLinkage" is device_create_class_linkage,
        "ID3D11Device::CreateBlendState" is device_create_blend_state,
        "ID3D11Device::CreateDepthStencilState" is device_create_depth_stencil_state,
        "ID3D11Device::CreateRasterizerState" is device_create_rasterizer_state,
        "ID3D11Device::CreateSamplerState" is device_create_sampler_state,
        "ID3D11Device::CreateQuery" is device_create_query,
        "ID3D11Device::CreatePredicate" is device_create_predicate,
        "ID3D11Device::CreateCounter" is device_create_counter,
        "ID3D11Device::CreateDeferredContext" is device_create_deferred_context,
        "ID3D11Device::OpenSharedResource" is device_open_shared_resource,
        "ID3D11Device::CheckFormatSupport" is device_check_format_support,
        "ID3D11Device::CheckMultisampleQualityLevels" is device_check_multisample_quality_levels,
        "ID3D11Device::CheckCounterInfo" is device_check_counter_info,
        "ID3D11Device::CheckCounter" is device_check_counter,
        "ID3D11Device::CheckFeatureSupport" is device_check_feature_support,
        "ID3D11Device::GetPrivateData" is device_get_private_data,
        "ID3D11Device::SetPrivateData" is device_set_private_data,
        "ID3D11Device::SetPrivateDataInterface" is device_set_private_data_interface,
        "ID3D11Device::GetFeatureLevel" is device_get_feature_level,
        "ID3D11Device::GetCreationFlags" is device_get_creation_flags,
        "ID3D11Device::GetDeviceRemovedReason" is device_get_device_removed_reason,
        "ID3D11Device::GetImmediateContext" is device_get_immediate_context,
        "ID3D11Device::SetExceptionMode" is device_set_exception_mode,
        "ID3D11Device::GetExceptionMode" is device_get_exception_mode,
        "ID3D11Device1::GetImmediateContext1" is device1_get_immediate_context1,
        "ID3D11Device1::CreateDeferredContext1" is device1_create_deferred_context1,
        "ID3D11Device1::CreateBlendState1" is device1_create_blend_state1,
        "ID3D11Device1::CreateRasterizerState1" is device1_create_rasterizer_state1,
        "ID3D11Device1::CreateDeviceContextState" is device1_create_device_context_state,
        "ID3D11Device1::OpenSharedResource1" is device1_open_shared_resource1,
        "ID3D11Device1::OpenSharedResourceByName" is device1_open_shared_resource_by_name,
        "ID3D11Device2::GetImmediateContext2" is device2_get_immediate_context2,
        "ID3D11Device2::CreateDeferredContext2" is device2_create_deferred_context2,
        "ID3D11Device2::GetResourceTiling" is device2_get_resource_tiling,
        "ID3D11Device2::CheckMultisampleQualityLevels1" is device2_check_multisample_quality_levels1,
        "ID3D11Device3::CreateTexture2D1" is device3_create_texture_2d1,
        "ID3D11Device3::CreateTexture3D1" is device3_create_texture_3d1,
        "ID3D11Device3::CreateRasterizerState2" is device3_create_rasterizer_state2,
        "ID3D11Device3::CreateShaderResourceView1" is device3_create_shader_resource_view1,
        "ID3D11Device3::CreateUnorderedAccessView1" is device3_create_unordered_access_view1,
        "ID3D11Device3::CreateRenderTargetView1" is device3_create_render_target_view1,
        "ID3D11Device3::CreateQuery1" is device3_create_query1,
        "ID3D11Device3::GetImmediateContext3" is device3_get_immediate_context3,
        "ID3D11Device3::CreateDeferredContext3" is device3_create_deferred_context3,
        "ID3D11Device3::WriteToSubresource" is device3_write_to_subresource,
        "ID3D11Device3::ReadFromSubresource" is device3_read_from_subresource,
        "ID3D11Device4::RegisterDeviceRemovedEvent" is device4_register_device_removed_event,
        "ID3D11Device4::UnregisterDeviceRemoved" is device4_unregister_device_removed,
    }
    Device5Table of "ID3D11Device5" {
        "ID3D11Device::CreateBuffer" is device_create_buffer,
        "ID3D11Device::CreateTexture1D" is device_create_texture_1d,
        "ID3D11Device::CreateTexture2D" is device_create_texture_2d,
        "ID3D11Device::CreateTexture3D" is device_create_texture_3d,
        "ID3D11Device::CreateShaderResourceView" is device_create_shader_resource_view,
        "ID3D11Device::CreateUnorderedAccessView" is device_create_unordered_access_view,
        "ID3D11Device::CreateRenderTargetView" is device_create_render_target_view,
        "ID3D11Device::CreateDepthStencilView" is device_create_depth_stencil_view,
        "ID3D11Device::CreateInputLayout" is device_create_input_layout,
        "ID3D11Device::CreateVertexShader" is device_create_vertex_shader,
        "ID3D11Device::CreateGeometryShader" is device_create_geometry_shader,
        "ID3D11Device::CreateGeometryShaderWithStreamOutput" is device_create_geometry_shader_with_stream_output,
        "ID3D11Device::CreatePixelShader" is device_create_pixel_shader,
        "ID3D11Device::CreateHullShader" is device_create_hull_shader,
        "ID3D11Device::CreateDomainShader" is device_create_domain_shader,
        "ID3D11Device::CreateComputeShader" is device_create_compute_shader,
        "ID3D11Device::CreateClassLinkage" is device_create_class_linkage,
        "ID3D11Device::CreateBlendState" is device_create_blend_state,
        "ID3D11Device::CreateDepthStencilState" is device_create_depth_stencil_state,
        "ID3D11Device::CreateRasterizerState" is device_create_rasterizer_state,
        "ID3D11Device::CreateSamplerState" is device_create_sampler_state,
        "ID3D11Device::CreateQuery" is device_create_query,
        "ID3D11Device::CreatePredicate" is device_create_predicate,
        "ID3D11Device::CreateCounter" is device_create_counter,
        "ID3D11Device::CreateDeferredContext" is device_create_deferred_context,
        "ID3D11Device::OpenSharedResource" is device_open_shared_resource,
        "ID3D11Device::CheckFormatSupport" is device_check_format_support,
        "ID3D11Device::CheckMultisampleQualityLevels" is device_check_multisample_quality_levels,
        "ID3D11Device::CheckCounterInfo" is device_check_counter_info,
        "ID3D11Device::CheckCounter" is device_check_counter,
        "ID3D11Device::CheckFeatureSupport" is device_check_feature_support,
        "ID3D11Device::GetPrivateData" is device_get_private_data,
        "ID3D11Device::SetPrivateData" is device_set_private_data,
        "ID3D11Device::SetPrivateDataInterface" is device_set_private_data_interface,
        "ID3D11Device::GetFeatureLevel" is device_get_feature_level,
        "ID3D11Device::GetCreationFlags" is device_get_creation_flags,
        "ID3D11Device::GetDeviceRemovedReason" is device_get_device_removed_reason,
        "ID3D11Device::GetImmediateContext" is device_get_immediate_context,
        "ID3D11Device::SetExceptionMode" is device_set_exception_mode,
        "ID3D11Device::GetExceptionMode" is device_get_exception_mode,
        "ID3D11Device1::GetImmediateContext1" is device1_get_immediate_context1,
        "ID3D11Device1::CreateDeferredContext1" is device1_create_deferred_context1,
        "ID3D11Device1::CreateBlendState1" is device1_create_blend_state1,
        "ID3D11Device1::CreateRasterizerState1" is device1_create_rasterizer_state1,
        "ID3D11Device1::CreateDeviceContextState" is device1_create_device_context_state,
        "ID3D11Device1::OpenSharedResource1" is device1_open_shared_resource1,
        "ID3D11Device1::OpenSharedResourceByName" is device1_open_shared_resource_by_name,
        "ID3D11Device2::GetImmediateContext2" is device2_get_immediate_context2,
        "ID3D11Device2::CreateDeferredContext2" is device2_create_deferred_context2,
        "ID3D11Device2::GetResourceTiling" is device2_get_resource_tiling,
        "ID3D11Device2::CheckMultisampleQualityLevels1" is device2_check_multisample_quality_levels1,
        "ID3D11Device3::CreateTexture2D1" is device3_create_texture_2d1,
        "ID3D11Device3::CreateTexture3D1" is device3_create_texture_3d1,
        "ID3D11Device3::CreateRasterizerState2" is device3_create_rasterizer_state2,
        "ID3D11Device3::CreateShaderResourceView1" is device3_create_shader_resource_view1,
        "ID3D11Device3::CreateUnorderedAccessView1" is device3_create_unordered_access_view1,
        "ID3D11Device3::CreateRenderTargetView1" is device3_create_render_target_view1,
        "ID3D11Device3::CreateQuery1" is device3_create_query1,
        "ID3D11Device3::GetImmediateContext3" is device3_get_immediate_context3,
        "ID3D11Device3::CreateDeferredContext3" is device3_create_deferred_context3,
        "ID3D11Device3::WriteToSubresource" is device3_write_to_subresource,
        "ID3D11Device3::ReadFromSubresource" is device3_read_from_subresource,
        "ID3D11Device4::RegisterDeviceRemovedEvent" is device4_register_device_removed_event,
        "ID3D11Device4::UnregisterDeviceRemoved" is device4_unregister_device_removed,
        "ID3D11Device5::OpenSharedFence" is device5_open_shared_fence,
        "ID3D11Device5::CreateFence" is device5_create_fence,
    }
    DeviceChildTable of "ID3D11DeviceChild" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
    }
    DeviceContextTable of "ID3D11DeviceContext" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11DeviceContext::VSSetConstantBuffers" is device_context_vs_set_constant_buffers,
        "ID3D11DeviceContext::PSSetShaderResources" is device_context_ps_set_shader_resources,
        "ID3D11DeviceContext::PSSetShader" is device_context_ps_set_shader,
        "ID3D11DeviceContext::PSSetSamplers" is device_context_ps_set_samplers,
        "ID3D11DeviceContext::VSSetShader" is device_context_vs_set_shader,
        "ID3D11DeviceContext::DrawIndexed" is device_context_draw_indexed,
        "ID3D11DeviceContext::Draw" is device_context_draw,
        "ID3D11DeviceContext::Map" is device_context_map,
        "ID3D11DeviceContext::Unmap" is device_context_unmap,
        "ID3D11DeviceContext::PSSetConstantBuffers" is device_context_ps_set_constant_buffers,
        "ID3D11DeviceContext::IASetInputLayout" is device_context_ia_set_input_layout,
        "ID3D11DeviceContext::IASetVertexBuffers" is device_context_ia_set_vertex_buffers,
        "ID3D11DeviceContext::IASetIndexBuffer" is device_context_ia_set_index_buffer,
        "ID3D11DeviceContext::DrawIndexedInstanced" is device_context_draw_indexed_instanced,
        "ID3D11DeviceContext::DrawInstanced" is device_context_draw_instanced,
        "ID3D11DeviceContext::GSSetConstantBuffers" is device_context_gs_set_constant_buffers,
        "ID3D11DeviceContext::GSSetShader" is device_context_gs_set_shader,
        "ID3D11DeviceContext::IASetPrimitiveTopology" is device_context_ia_set_primitive_topology,
        "ID3D11DeviceContext::VSSetShaderResources" is device_context_vs_set_shader_resources,
        "ID3D11DeviceContext::VSSetSamplers" is device_context_vs_set_samplers,
        "ID3D11DeviceContext::Begin" is device_context_begin,
        "ID3D11DeviceContext::End" is device_context_end,
        "ID3D11DeviceContext::GetData" is device_context_get_data,
        "ID3D11DeviceContext::SetPredication" is device_context_set_predication,
        "ID3D11DeviceContext::GSSetShaderResources" is device_context_gs_set_shader_resources,
        "ID3D11DeviceContext::GSSetSamplers" is device_context_gs_set_samplers,
        "ID3D11DeviceContext::OMSetRenderTargets" is device_context_om_set_render_targets,
        "ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews" is device_context_om_set_render_targets_and_unordered_access_views,
        "ID3D11DeviceContext::OMSetBlendState" is device_context_om_set_blend_state,
        "ID3D11DeviceContext::OMSetDepthStencilState" is device_context_om_set_depth_stencil_state,
        "ID3D11DeviceContext::SOSetTargets" is device_context_so_set_targets,
        "ID3D11DeviceContext::DrawAuto" is device_context_draw_auto,
        "ID3D11DeviceContext::DrawIndexedInstancedIndirect" is device_context_draw_indexed_instanced_indirect,
        "ID3D11DeviceContext::DrawInstancedIndirect" is device_context_draw_instanced_indirect,
        "ID3D11DeviceContext::Dispatch" is device_context_dispatch,
        "ID3D11DeviceContext::DispatchIndirect" is device_context_dispatch_indirect,
        "ID3D11DeviceContext::RSSetState" is device_context_rs_set_state,
        "ID3D11DeviceContext::RSSetViewports" is device_context_rs_set_viewports,
        "ID3D11DeviceContext::RSSetScissorRects" is device_context_rs_set_scissor_rects,
        "ID3D11DeviceContext::CopySubresourceRegion" is device_context_copy_subresource_region,
        "ID3D11DeviceContext::CopyResource" is device_context_copy_resource,
        "ID3D11DeviceContext::UpdateSubresource" is device_context_update_subresource,
        "ID3D11DeviceContext::CopyStructureCount" is device_context_copy_structure_count,
        "ID3D11DeviceContext::ClearRenderTargetView" is device_context_clear_render_target_view,
        "ID3D11DeviceContext::ClearUnorderedAccessViewUint" is device_context_clear_unordered_access_view_uint,
        "ID3D11DeviceContext::ClearUnorderedAccessViewFloat" is device_context_clear_unordered_access_view_float,
        "ID3D11DeviceContext::ClearDepthStencilView" is device_context_clear_depth_stencil_view,
        "ID3D11DeviceContext::GenerateMips" is device_context_generate_mips,
        "ID3D11DeviceContext::SetResourceMinLOD" is device_context_set_resource_min_lod,
        "ID3D11DeviceContext::GetResourceMinLOD" is device_context_get_resource_min_lod,
        "ID3D11DeviceContext::ResolveSubresource" is device_context_resolve_subresource,
        "ID3D11DeviceContext::ExecuteCommandList" is device_context_execute_command_list,
        "ID3D11DeviceContext::HSSetShaderResources" is device_context_hs_set_shader_resources,
        "ID3D11DeviceContext::HSSetShader" is device_context_hs_set_shader,
        "ID3D11DeviceContext::HSSetSamplers" is device_context_hs_set_samplers,
        "ID3D11DeviceContext::HSSetConstantBuffers" is device_context_hs_set_constant_buffers,
        "ID3D11DeviceContext::DSSetShaderResources" is device_context_ds_set_shader_resources,
        "ID3D11DeviceContext::DSSetShader" is device_context_ds_set_shader,
        "ID3D11DeviceContext::DSSetSamplers" is device_context_ds_set_samplers,
        "ID3D11DeviceContext::DSSetConstantBuffers" is device_context_ds_set_constant_buffers,
        "ID3D11DeviceContext::CSSetShaderResources" is device_context_cs_set_shader_resources,
        "ID3D11DeviceContext::CSSetUnorderedAccessViews" is device_context_cs_set_unordered_access_views,
        "ID3D11DeviceContext::CSSetShader" is device_context_cs_set_shader,
        "ID3D11DeviceContext::CSSetSamplers" is device_context_cs_set_samplers,
        "ID3D11DeviceContext::CSSetConstantBuffers" is device_context_cs_set_constant_buffers,
        "ID3D11DeviceContext::VSGetConstantBuffers" is device_context_vs_get_constant_buffers,
        "ID3D11DeviceContext::PSGetShaderResources" is device_context_ps_get_shader_resources,
        "ID3D11DeviceContext::PSGetShader" is device_context_ps_get_shader,
        "ID3D11DeviceContext::PSGetSamplers" is device_context_ps_get_samplers,
        "ID3D11DeviceContext::VSGetShader" is device_context_vs_get_shader,
        "ID3D11DeviceContext::PSGetConstantBuffers" is device_context_ps_get_constant_buffers,
        "ID3D11DeviceContext::IAGetInputLayout" is device_context_ia_get_input_layout,
        "ID3D11DeviceContext::IAGetVertexBuffers" is device_context_ia_get_vertex_buffers,
        "ID3D11DeviceContext::IAGetIndexBuffer" is device_context_ia_get_index_buffer,
        "ID3D11DeviceContext::GSGetConstantBuffers" is device_context_gs_get_constant_buffers,
        "ID3D11DeviceContext::GSGetShader" is device_context_gs_get_shader,
        "ID3D11DeviceContext::IAGetPrimitiveTopology" is device_context_ia_get_primitive_topology,
        "ID3D11DeviceContext::VSGetShaderResources" is device_context_vs_get_shader_resources,
        "ID3D11DeviceContext::VSGetSamplers" is device_context_vs_get_samplers,
        "ID3D11DeviceContext::GetPredication" is device_context_get_predication,
        "ID3D11DeviceContext::GSGetShaderResources" is device_context_gs_get_shader_resources,
        "ID3D11DeviceContext::GSGetSamplers" is device_context_gs_get_samplers,
        "ID3D11DeviceContext::OMGetRenderTargets" is device_context_om_get_render_targets,
        "ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews" is device_context_om_get_render_targets_and_unordered_access_views,
        "ID3D11DeviceContext::OMGetBlendState" is device_context_om_get_blend_state,
        "ID3D11DeviceContext::OMGetDepthStencilState" is device_context_om_get_depth_stencil_state,
        "ID3D11DeviceContext::SOGetTargets" is device_context_so_get_targets,
        "ID3D11DeviceContext::RSGetState" is device_context_rs_get_state,
        "ID3D11DeviceContext::RSGetViewports" is device_context_rs_get_viewports,
        "ID3D11DeviceContext::RSGetScissorRects" is device_context_rs_get_scissor_rects,
        "ID3D11DeviceContext::HSGetShaderResources" is device_context_hs_get_shader_resources,
        "ID3D11DeviceContext::HSGetShader" is device_context_hs_get_shader,
        "ID3D11DeviceContext::HSGetSamplers" is device_context_hs_get_samplers,
        "ID3D11DeviceContext::HSGetConstantBuffers" is device_context_hs_get_constant_buffers,
        "ID3D11DeviceContext::DSGetShaderResources" is device_context_ds_get_shader_resources,
        "ID3D11DeviceContext::DSGetShader" is device_context_ds_get_shader,
        "ID3D11DeviceContext::DSGetSamplers" is device_context_ds_get_samplers,
        "ID3D11DeviceContext::DSGetConstantBuffers" is device_context_ds_get_constant_buffers,
        "ID3D11DeviceContext::CSGetShaderResources" is device_context_cs_get_shader_resources,
        "ID3D11DeviceContext::CSGetUnorderedAccessViews" is device_context_cs_get_unordered_access_views,
        "ID3D11DeviceContext::CSGetShader" is device_context_cs_get_shader,
        "ID3D11DeviceContext::CSGetSamplers" is device_context_cs_get_samplers,
        "ID3D11DeviceContext::CSGetConstantBuffers" is device_context_cs_get_constant_buffers,
        "ID3D11DeviceContext::ClearState" is device_context_clear_state,
        "ID3D11DeviceContext::Flush" is device_context_flush,
        "ID3D11DeviceContext::GetType" is device_context_get_type,
        "ID3D11DeviceContext::GetContextFlags" is device_context_get_context_flags,
        "ID3D11DeviceContext::FinishCommandList" is device_context_finish_command_list,
    }
    DeviceContext1Table of "ID3D11DeviceContext1" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11DeviceContext::VSSetConstantBuffers" is device_context_vs_set_constant_buffers,
        "ID3D11DeviceContext::PSSetShaderResources" is device_context_ps_set_shader_resources,
        "ID3D11DeviceContext::PSSetShader" is device_context_ps_set_shader,
        "ID3D11DeviceContext::PSSetSamplers" is device_context_ps_set_samplers,
        "ID3D11DeviceContext::VSSetShader" is device_context_vs_set_shader,
        "ID3D11DeviceContext::DrawIndexed" is device_context_draw_indexed,
        "ID3D11DeviceContext::Draw" is device_context_draw,
        "ID3D11DeviceContext::Map" is device_context_map,
        "ID3D11DeviceContext::Unmap" is device_context_unmap,
        "ID3D11DeviceContext::PSSetConstantBuffers" is device_context_ps_set_constant_buffers,
        "ID3D11DeviceContext::IASetInputLayout" is device_context_ia_set_input_layout,
        "ID3D11DeviceContext::IASetVertexBuffers" is device_context_ia_set_vertex_buffers,
        "ID3D11DeviceContext::IASetIndexBuffer" is device_context_ia_set_index_buffer,
        "ID3D11DeviceContext::DrawIndexedInstanced" is device_context_draw_indexed_instanced,
        "ID3D11DeviceContext::DrawInstanced" is device_context_draw_instanced,
        "ID3D11DeviceContext::GSSetConstantBuffers" is device_context_gs_set_constant_buffers,
        "ID3D11DeviceContext::GSSetShader" is device_context_gs_set_shader,
        "ID3D11DeviceContext::IASetPrimitiveTopology" is device_context_ia_set_primitive_topology,
        "ID3D11DeviceContext::VSSetShaderResources" is device_context_vs_set_shader_resources,
        "ID3D11DeviceContext::VSSetSamplers" is device_context_vs_set_samplers,
        "ID3D11DeviceContext::Begin" is device_context_begin,
        "ID3D11DeviceContext::End" is device_context_end,
        "ID3D11DeviceContext::GetData" is device_context_get_data,
        "ID3D11DeviceContext::SetPredication" is device_context_set_predication,
        "ID3D11DeviceContext::GSSetShaderResources" is device_context_gs_set_shader_resources,
        "ID3D11DeviceContext::GSSetSamplers" is device_context_gs_set_samplers,
        "ID3D11DeviceContext::OMSetRenderTargets" is device_context_om_set_render_targets,
        "ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews" is device_context_om_set_render_targets_and_unordered_access_views,
        "ID3D11DeviceContext::OMSetBlendState" is device_context_om_set_blend_state,
        "ID3D11DeviceContext::OMSetDepthStencilState" is device_context_om_set_depth_stencil_state,
        "ID3D11DeviceContext::SOSetTargets" is device_context_so_set_targets,
        "ID3D11DeviceContext::DrawAuto" is device_context_draw_auto,
        "ID3D11DeviceContext::DrawIndexedInstancedIndirect" is device_context_draw_indexed_instanced_indirect,
        "ID3D11DeviceContext::DrawInstancedIndirect" is device_context_draw_instanced_indirect,
        "ID3D11DeviceContext::Dispatch" is device_context_dispatch,
        "ID3D11DeviceContext::DispatchIndirect" is device_context_dispatch_indirect,
        "ID3D11DeviceContext::RSSetState" is device_context_rs_set_state,
        "ID3D11DeviceContext::RSSetViewports" is device_context_rs_set_viewports,
        "ID3D11DeviceContext::RSSetScissorRects" is device_context_rs_set_scissor_rects,
        "ID3D11DeviceContext::CopySubresourceRegion" is device_context_copy_subresource_region,
        "ID3D11DeviceContext::CopyResource" is device_context_copy_resource,
        "ID3D11DeviceContext::UpdateSubresource" is device_context_update_subresource,
        "ID3D11DeviceContext::CopyStructureCount" is device_context_copy_structure_count,
        "ID3D11DeviceContext::ClearRenderTargetView" is device_context_clear_render_target_view,
        "ID3D11DeviceContext::ClearUnorderedAccessViewUint" is device_context_clear_unordered_access_view_uint,
        "ID3D11DeviceContext::ClearUnorderedAccessViewFloat" is device_context_clear_unordered_access_view_float,
        "ID3D11DeviceContext::ClearDepthStencilView" is device_context_clear_depth_stencil_view,
        "ID3D11DeviceContext::GenerateMips" is device_context_generate_mips,
        "ID3D11DeviceContext::SetResourceMinLOD" is device_context_set_resource_min_lod,
        "ID3D11DeviceContext::GetResourceMinLOD" is device_context_get_resource_min_lod,
        "ID3D11DeviceContext::ResolveSubresource" is device_context_resolve_subresource,
        "ID3D11DeviceContext::ExecuteCommandList" is device_context_execute_command_list,
        "ID3D11DeviceContext::HSSetShaderResources" is device_context_hs_set_shader_resources,
        "ID3D11DeviceContext::HSSetShader" is device_context_hs_set_shader,
        "ID3D11DeviceContext::HSSetSamplers" is device_context_hs_set_samplers,
        "ID3D11DeviceContext::HSSetConstantBuffers" is device_context_hs_set_constant_buffers,
        "ID3D11DeviceContext::DSSetShaderResources" is device_context_ds_set_shader_resources,
        "ID3D11DeviceContext::DSSetShader" is device_context_ds_set_shader,
        "ID3D11DeviceContext::DSSetSamplers" is device_context_ds_set_samplers,
        "ID3D11DeviceContext::DSSetConstantBuffers" is device_context_ds_set_constant_buffers,
        "ID3D11DeviceContext::CSSetShaderResources" is device_context_cs_set_shader_resources,
        "ID3D11DeviceContext::CSSetUnorderedAccessViews" is device_context_cs_set_unordered_access_views,
        "ID3D11DeviceContext::CSSetShader" is device_context_cs_set_shader,
        "ID3D11DeviceContext::CSSetSamplers" is device_context_cs_set_samplers,
        "ID3D11DeviceContext::CSSetConstantBuffers" is device_context_cs_set_constant_buffers,
        "ID3D11DeviceContext::VSGetConstantBuffers" is device_context_vs_get_constant_buffers,
        "ID3D11DeviceContext::PSGetShaderResources" is device_context_ps_get_shader_resources,
        "ID3D11DeviceContext::PSGetShader" is device_context_ps_get_shader,
        "ID3D11DeviceContext::PSGetSamplers" is device_context_ps_get_samplers,
        "ID3D11DeviceContext::VSGetShader" is device_context_vs_get_shader,
        "ID3D11DeviceContext::PSGetConstantBuffers" is device_context_ps_get_constant_buffers,
        "ID3D11DeviceContext::IAGetInputLayout" is device_context_ia_get_input_layout,
        "ID3D11DeviceContext::IAGetVertexBuffers" is device_context_ia_get_vertex_buffers,
        "ID3D11DeviceContext::IAGetIndexBuffer" is device_context_ia_get_index_buffer,
        "ID3D11DeviceContext::GSGetConstantBuffers" is device_context_gs_get_constant_buffers,
        "ID3D11DeviceContext::GSGetShader" is device_context_gs_get_shader,
        "ID3D11DeviceContext::IAGetPrimitiveTopology" is device_context_ia_get_primitive_topology,
        "ID3D11DeviceContext::VSGetShaderResources" is device_context_vs_get_shader_resources,
        "ID3D11DeviceContext::VSGetSamplers" is device_context_vs_get_samplers,
        "ID3D11DeviceContext::GetPredication" is device_context_get_predication,
        "ID3D11DeviceContext::GSGetShaderResources" is device_context_gs_get_shader_resources,
        "ID3D11DeviceContext::GSGetSamplers" is device_context_gs_get_samplers,
        "ID3D11DeviceContext::OMGetRenderTargets" is device_context_om_get_render_targets,
        "ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews" is device_context_om_get_render_targets_and_unordered_access_views,
        "ID3D11DeviceContext::OMGetBlendState" is device_context_om_get_blend_state,
        "ID3D11DeviceContext::OMGetDepthStencilState" is device_context_om_get_depth_stencil_state,
        "ID3D11DeviceContext::SOGetTargets" is device_context_so_get_targets,
        "ID3D11DeviceContext::RSGetState" is device_context_rs_get_state,
        "ID3D11DeviceContext::RSGetViewports" is device_context_rs_get_viewports,
        "ID3D11DeviceContext::RSGetScissorRects" is device_context_rs_get_scissor_rects,
        "ID3D11DeviceContext::HSGetShaderResources" is device_context_hs_get_shader_resources,
        "ID3D11DeviceContext::HSGetShader" is device_context_hs_get_shader,
        "ID3D11DeviceContext::HSGetSamplers" is device_context_hs_get_samplers,
        "ID3D11DeviceContext::HSGetConstantBuffers" is device_context_hs_get_constant_buffers,
        "ID3D11DeviceContext::DSGetShaderResources" is device_context_ds_get_shader_resources,
        "ID3D11DeviceContext::DSGetShader" is device_context_ds_get_shader,
        "ID3D11DeviceContext::DSGetSamplers" is device_context_ds_get_samplers,
        "ID3D11DeviceContext::DSGetConstantBuffers" is device_context_ds_get_constant_buffers,
        "ID3D11DeviceContext::CSGetShaderResources" is device_context_cs_get_shader_resources,
        "ID3D11DeviceContext::CSGetUnorderedAccessViews" is device_context_cs_get_unordered_access_views,
        "ID3D11DeviceContext::CSGetShader" is device_context_cs_get_shader,
        "ID3D11DeviceContext::CSGetSamplers" is device_context_cs_get_samplers,
        "ID3D11DeviceContext::CSGetConstantBuffers" is device_context_cs_get_constant_buffers,
        "ID3D11DeviceContext::ClearState" is device_context_clear_state,
        "ID3D11DeviceContext::Flush" is device_context_flush,
        "ID3D11DeviceContext::GetType" is device_context_get_type,
        "ID3D11DeviceContext::GetContextFlags" is device_context_get_context_flags,
        "ID3D11DeviceContext::FinishCommandList" is device_context_finish_command_list,
        "ID3D11DeviceContext1::CopySubresourceRegion1" is device_context1_copy_subresource_region1,
        "ID3D11DeviceContext1::UpdateSubresource1" is device_context1_update_subresource1,
        "ID3D11DeviceContext1::DiscardResource" is device_context1_discard_resource,
        "ID3D11DeviceContext1::DiscardView" is device_context1_discard_view,
        "ID3D11DeviceContext1::VSSetConstantBuffers1" is device_context1_vs_set_constant_buffers1,
        "ID3D11DeviceContext1::HSSetConstantBuffers1" is device_context1_hs_set_constant_buffers1,
        "ID3D11DeviceContext1::DSSetConstantBuffers1" is device_context1_ds_set_constant_buffers1,
        "ID3D11DeviceContext1::GSSetConstantBuffers1" is device_context1_gs_set_constant_buffers1,
        "ID3D11DeviceContext1::PSSetConstantBuffers1" is device_context1_ps_set_constant_buffers1,
        "ID3D11DeviceContext1::CSSetConstantBuffers1" is device_context1_cs_set_constant_buffers1,
        "ID3D11DeviceContext1::VSGetConstantBuffers1" is device_context1_vs_get_constant_buffers1,
        "ID3D11DeviceContext1::HSGetConstantBuffers1" is device_context1_hs_get_constant_buffers1,
        "ID3D11DeviceContext1::DSGetConstantBuffers1" is device_context1_ds_get_constant_buffers1,
        "ID3D11DeviceContext1::GSGetConstantBuffers1" is device_context1_gs_get_constant_buffers1,
        "ID3D11DeviceContext1::PSGetConstantBuffers1" is device_context1_ps_get_constant_buffers1,
        "ID3D11DeviceContext1::CSGetConstantBuffers1" is device_context1_cs_get_constant_buffers1,
        "ID3D11DeviceContext1::SwapDeviceContextState" is device_context1_swap_device_context_state,
        "ID3D11DeviceContext1::ClearView" is device_context1_clear_view,
        "ID3D11DeviceContext1::DiscardView1" is device_context1_discard_view1,
    }
    DeviceContext2Table of "ID3D11DeviceContext2" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11DeviceContext::VSSetConstantBuffers" is device_context_vs_set_constant_buffers,
        "ID3D11DeviceContext::PSSetShaderResources" is device_context_ps_set_shader_resources,
        "ID3D11DeviceContext::PSSetShader" is device_context_ps_set_shader,
        "ID3D11DeviceContext::PSSetSamplers" is device_context_ps_set_samplers,
        "ID3D11DeviceContext::VSSetShader" is device_context_vs_set_shader,
        "ID3D11DeviceContext::DrawIndexed" is device_context_draw_indexed,
        "ID3D11DeviceContext::Draw" is device_context_draw,
        "ID3D11DeviceContext::Map" is device_context_map,
        "ID3D11DeviceContext::Unmap" is device_context_unmap,
        "ID3D11DeviceContext::PSSetConstantBuffers" is device_context_ps_set_constant_buffers,
        "ID3D11DeviceContext::IASetInputLayout" is device_context_ia_set_input_layout,
        "ID3D11DeviceContext::IASetVertexBuffers" is device_context_ia_set_vertex_buffers,
        "ID3D11DeviceContext::IASetIndexBuffer" is device_context_ia_set_index_buffer,
        "ID3D11DeviceContext::DrawIndexedInstanced" is device_context_draw_indexed_instanced,
        "ID3D11DeviceContext::DrawInstanced" is device_context_draw_instanced,
        "ID3D11DeviceContext::GSSetConstantBuffers" is device_context_gs_set_constant_buffers,
        "ID3D11DeviceContext::GSSetShader" is device_context_gs_set_shader,
        "ID3D11DeviceContext::IASetPrimitiveTopology" is device_context_ia_set_primitive_topology,
        "ID3D11DeviceContext::VSSetShaderResources" is device_context_vs_set_shader_resources,
        "ID3D11DeviceContext::VSSetSamplers" is device_context_vs_set_samplers,
        "ID3D11DeviceContext::Begin" is device_context_begin,
        "ID3D11DeviceContext::End" is device_context_end,
        "ID3D11DeviceContext::GetData" is device_context_get_data,
        "ID3D11DeviceContext::SetPredication" is device_context_set_predication,
        "ID3D11DeviceContext::GSSetShaderResources" is device_context_gs_set_shader_resources,
        "ID3D11DeviceContext::GSSetSamplers" is device_context_gs_set_samplers,
        "ID3D11DeviceContext::OMSetRenderTargets" is device_context_om_set_render_targets,
        "ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews" is device_context_om_set_render_targets_and_unordered_access_views,
        "ID3D11DeviceContext::OMSetBlendState" is device_context_om_set_blend_state,
        "ID3D11DeviceContext::OMSetDepthStencilState" is device_context_om_set_depth_stencil_state,
        "ID3D11DeviceContext::SOSetTargets" is device_context_so_set_targets,
        "ID3D11DeviceContext::DrawAuto" is device_context_draw_auto,
        "ID3D11DeviceContext::DrawIndexedInstancedIndirect" is device_context_draw_indexed_instanced_indirect,
        "ID3D11DeviceContext::DrawInstancedIndirect" is device_context_draw_instanced_indirect,
        "ID3D11DeviceContext::Dispatch" is device_context_dispatch,
        "ID3D11DeviceContext::DispatchIndirect" is device_context_dispatch_indirect,
        "ID3D11DeviceContext::RSSetState" is device_context_rs_set_state,
        "ID3D11DeviceContext::RSSetViewports" is device_context_rs_set_viewports,
        "ID3D11DeviceContext::RSSetScissorRects" is device_context_rs_set_scissor_rects,
        "ID3D11DeviceContext::CopySubresourceRegion" is device_context_copy_subresource_region,
        "ID3D11DeviceContext::CopyResource" is device_context_copy_resource,
        "ID3D11DeviceContext::UpdateSubresource" is device_context_update_subresource,
        "ID3D11DeviceContext::CopyStructureCount" is device_context_copy_structure_count,
        "ID3D11DeviceContext::ClearRenderTargetView" is device_context_clear_render_target_view,
        "ID3D11DeviceContext::ClearUnorderedAccessViewUint" is device_context_clear_unordered_access_view_uint,
        "ID3D11DeviceContext::ClearUnorderedAccessViewFloat" is device_context_clear_unordered_access_view_float,
        "ID3D11DeviceContext::ClearDepthStencilView" is device_context_clear_depth_stencil_view,
        "ID3D11DeviceContext::GenerateMips" is device_context_generate_mips,
        "ID3D11DeviceContext::SetResourceMinLOD" is device_context_set_resource_min_lod,
        "ID3D11DeviceContext::GetResourceMinLOD" is device_context_get_resource_min_lod,
        "ID3D11DeviceContext::ResolveSubresource" is device_context_resolve_subresource,
        "ID3D11DeviceContext::ExecuteCommandList" is device_context_execute_command_list,
        "ID3D11DeviceContext::HSSetShaderResources" is device_context_hs_set_shader_resources,
        "ID3D11DeviceContext::HSSetShader" is device_context_hs_set_shader,
        "ID3D11DeviceContext::HSSetSamplers" is device_context_hs_set_samplers,
        "ID3D11DeviceContext::HSSetConstantBuffers" is device_context_hs_set_constant_buffers,
        "ID3D11DeviceContext::DSSetShaderResources" is device_context_ds_set_shader_resources,
        "ID3D11DeviceContext::DSSetShader" is device_context_ds_set_shader,
        "ID3D11DeviceContext::DSSetSamplers" is device_context_ds_set_samplers,
        "ID3D11DeviceContext::DSSetConstantBuffers" is device_context_ds_set_constant_buffers,
        "ID3D11DeviceContext::CSSetShaderResources" is device_context_cs_set_shader_resources,
        "ID3D11DeviceContext::CSSetUnorderedAccessViews" is device_context_cs_set_unordered_access_views,
        "ID3D11DeviceContext::CSSetShader" is device_context_cs_set_shader,
        "ID3D11DeviceContext::CSSetSamplers" is device_context_cs_set_samplers,
        "ID3D11DeviceContext::CSSetConstantBuffers" is device_context_cs_set_constant_buffers,
        "ID3D11DeviceContext::VSGetConstantBuffers" is device_context_vs_get_constant_buffers,
        "ID3D11DeviceContext::PSGetShaderResources" is device_context_ps_get_shader_resources,
        "ID3D11DeviceContext::PSGetShader" is device_context_ps_get_shader,
        "ID3D11DeviceContext::PSGetSamplers" is device_context_ps_get_samplers,
        "ID3D11DeviceContext::VSGetShader" is device_context_vs_get_shader,
        "ID3D11DeviceContext::PSGetConstantBuffers" is device_context_ps_get_constant_buffers,
        "ID3D11DeviceContext::IAGetInputLayout" is device_context_ia_get_input_layout,
        "ID3D11DeviceContext::IAGetVertexBuffers" is device_context_ia_get_vertex_buffers,
        "ID3D11DeviceContext::IAGetIndexBuffer" is device_context_ia_get_index_buffer,
        "ID3D11DeviceContext::GSGetConstantBuffers" is device_context_gs_get_constant_buffers,
        "ID3D11DeviceContext::GSGetShader" is device_context_gs_get_shader,
        "ID3D11DeviceContext::IAGetPrimitiveTopology" is device_context_ia_get_primitive_topology,
        "ID3D11DeviceContext::VSGetShaderResources" is device_context_vs_get_shader_resources,
        "ID3D11DeviceContext::VSGetSamplers" is device_context_vs_get_samplers,
        "ID3D11DeviceContext::GetPredication" is device_context_get_predication,
        "ID3D11DeviceContext::GSGetShaderResources" is device_context_gs_get_shader_resources,
        "ID3D11DeviceContext::GSGetSamplers" is device_context_gs_get_samplers,
        "ID3D11DeviceContext::OMGetRenderTargets" is device_context_om_get_render_targets,
        "ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews" is device_context_om_get_render_targets_and_unordered_access_views,
        "ID3D11DeviceContext::OMGetBlendState" is device_context_om_get_blend_state,
        "ID3D11DeviceContext::OMGetDepthStencilState" is device_context_om_get_depth_stencil_state,
        "ID3D11DeviceContext::SOGetTargets" is device_context_so_get_targets,
        "ID3D11DeviceContext::RSGetState" is device_context_rs_get_state,
        "ID3D11DeviceContext::RSGetViewports" is device_context_rs_get_viewports,
        "ID3D11DeviceContext::RSGetScissorRects" is device_context_rs_get_scissor_rects,
        "ID3D11DeviceContext::HSGetShaderResources" is device_context_hs_get_shader_resources,
        "ID3D11DeviceContext::HSGetShader" is device_context_hs_get_shader,
        "ID3D11DeviceContext::HSGetSamplers" is device_context_hs_get_samplers,
        "ID3D11DeviceContext::HSGetConstantBuffers" is device_context_hs_get_constant_buffers,
        "ID3D11DeviceContext::DSGetShaderResources" is device_context_ds_get_shader_resources,
        "ID3D11DeviceContext::DSGetShader" is device_context_ds_get_shader,
        "ID3D11DeviceContext::DSGetSamplers" is device_context_ds_get_samplers,
        "ID3D11DeviceContext::DSGetConstantBuffers" is device_context_ds_get_constant_buffers,
        "ID3D11DeviceContext::CSGetShaderResources" is device_context_cs_get_shader_resources,
        "ID3D11DeviceContext::CSGetUnorderedAccessViews" is device_context_cs_get_unordered_access_views,
        "ID3D11DeviceContext::CSGetShader" is device_context_cs_get_shader,
        "ID3D11DeviceContext::CSGetSamplers" is device_context_cs_get_samplers,
        "ID3D11DeviceContext::CSGetConstantBuffers" is device_context_cs_get_constant_buffers,
        "ID3D11DeviceContext::ClearState" is device_context_clear_state,
        "ID3D11DeviceContext::Flush" is device_context_flush,
        "ID3D11DeviceContext::GetType" is device_context_get_type,
        "ID3D11DeviceContext::GetContextFlags" is device_context_get_context_flags,
        "ID3D11DeviceContext::FinishCommandList" is device_context_finish_command_list,
        "ID3D11DeviceContext1::CopySubresourceRegion1" is device_context1_copy_subresource_region1,
        "ID3D11DeviceContext1::UpdateSubresource1" is device_context1_update_subresource1,
        "ID3D11DeviceContext1::DiscardResource" is device_context1_discard_resource,
        "ID3D11DeviceContext1::DiscardView" is device_context1_discard_view,
        "ID3D11DeviceContext1::VSSetConstantBuffers1" is device_context1_vs_set_constant_buffers1,
        "ID3D11DeviceContext1::HSSetConstantBuffers1" is device_context1_hs_set_constant_buffers1,
        "ID3D11DeviceContext1::DSSetConstantBuffers1" is device_context1_ds_set_constant_buffers1,
        "ID3D11DeviceContext1::GSSetConstantBuffers1" is device_context1_gs_set_constant_buffers1,
        "ID3D11DeviceContext1::PSSetConstantBuffers1" is device_context1_ps_set_constant_buffers1,
        "ID3D11DeviceContext1::CSSetConstantBuffers1" is device_context1_cs_set_constant_buffers1,
        "ID3D11DeviceContext1::VSGetConstantBuffers1" is device_context1_vs_get_constant_buffers1,
        "ID3D11DeviceContext1::HSGetConstantBuffers1" is device_context1_hs_get_constant_buffers1,
        "ID3D11DeviceContext1::DSGetConstantBuffers1" is device_context1_ds_get_constant_buffers1,
        "ID3D11DeviceContext1::GSGetConstantBuffers1" is device_context1_gs_get_constant_buffers1,
        "ID3D11DeviceContext1::PSGetConstantBuffers1" is device_context1_ps_get_constant_buffers1,
        "ID3D11DeviceContext1::CSGetConstantBuffers1" is device_context1_cs_get_constant_buffers1,
        "ID3D11DeviceContext1::SwapDeviceContextState" is device_context1_swap_device_context_state,
        "ID3D11DeviceContext1::ClearView" is device_context1_clear_view,
        "ID3D11DeviceContext1::DiscardView1" is device_context1_discard_view1,
        "ID3D11DeviceContext2::UpdateTileMappings" is device_context2_update_tile_mappings,
        "ID3D11DeviceContext2::CopyTileMappings" is device_context2_copy_tile_mappings,
        "ID3D11DeviceContext2::CopyTiles" is device_context2_copy_tiles,
        "ID3D11DeviceContext2::UpdateTiles" is device_context2_update_tiles,
        "ID3D11DeviceContext2::ResizeTilePool" is device_context2_resize_tile_pool,
        "ID3D11DeviceContext2::TiledResourceBarrier" is device_context2_tiled_resource_barrier,
        "ID3D11DeviceContext2::IsAnnotationEnabled" is device_context2_is_annotation_enabled,
        "ID3D11DeviceContext2::SetMarkerInt" is device_context2_set_marker_int,
        "ID3D11DeviceContext2::BeginEventInt" is device_context2_begin_event_int,
        "ID3D11DeviceContext2::EndEvent" is device_context2_end_event,
    }
    DeviceContext3Table of "ID3D11DeviceContext3" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11DeviceContext::VSSetConstantBuffers" is device_context_vs_set_constant_buffers,
        "ID3D11DeviceContext::PSSetShaderResources" is device_context_ps_set_shader_resources,
        "ID3D11DeviceContext::PSSetShader" is device_context_ps_set_shader,
        "ID3D11DeviceContext::PSSetSamplers" is device_context_ps_set_samplers,
        "ID3D11DeviceContext::VSSetShader" is device_context_vs_set_shader,
        "ID3D11DeviceContext::DrawIndexed" is device_context_draw_indexed,
        "ID3D11DeviceContext::Draw" is device_context_draw,
        "ID3D11DeviceContext::Map" is device_context_map,
        "ID3D11DeviceContext::Unmap" is device_context_unmap,
        "ID3D11DeviceContext::PSSetConstantBuffers" is device_context_ps_set_constant_buffers,
        "ID3D11DeviceContext::IASetInputLayout" is device_context_ia_set_input_layout,
        "ID3D11DeviceContext::IASetVertexBuffers" is device_context_ia_set_vertex_buffers,
        "ID3D11DeviceContext::IASetIndexBuffer" is device_context_ia_set_index_buffer,
        "ID3D11DeviceContext::DrawIndexedInstanced" is device_context_draw_indexed_instanced,
        "ID3D11DeviceContext::DrawInstanced" is device_context_draw_instanced,
        "ID3D11DeviceContext::GSSetConstantBuffers" is device_context_gs_set_constant_buffers,
        "ID3D11DeviceContext::GSSetShader" is device_context_gs_set_shader,
        "ID3D11DeviceContext::IASetPrimitiveTopology" is device_context_ia_set_primitive_topology,
        "ID3D11DeviceContext::VSSetShaderResources" is device_context_vs_set_shader_resources,
        "ID3D11DeviceContext::VSSetSamplers" is device_context_vs_set_samplers,
        "ID3D11DeviceContext::Begin" is device_context_begin,
        "ID3D11DeviceContext::End" is device_context_end,
        "ID3D11DeviceContext::GetData" is device_context_get_data,
        "ID3D11DeviceContext::SetPredication" is device_context_set_predication,
        "ID3D11DeviceContext::GSSetShaderResources" is device_context_gs_set_shader_resources,
        "ID3D11DeviceContext::GSSetSamplers" is device_context_gs_set_samplers,
        "ID3D11DeviceContext::OMSetRenderTargets" is device_context_om_set_render_targets,
        "ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews" is device_context_om_set_render_targets_and_unordered_access_views,
        "ID3D11DeviceContext::OMSetBlendState" is device_context_om_set_blend_state,
        "ID3D11DeviceContext::OMSetDepthStencilState" is device_context_om_set_depth_stencil_state,
        "ID3D11DeviceContext::SOSetTargets" is device_context_so_set_targets,
        "ID3D11DeviceContext::DrawAuto" is device_context_draw_auto,
        "ID3D11DeviceContext::DrawIndexedInstancedIndirect" is device_context_draw_indexed_instanced_indirect,
        "ID3D11DeviceContext::DrawInstancedIndirect" is device_context_draw_instanced_indirect,
        "ID3D11DeviceContext::Dispatch" is device_context_dispatch,
        "ID3D11DeviceContext::DispatchIndirect" is device_context_dispatch_indirect,
        "ID3D11DeviceContext::RSSetState" is device_context_rs_set_state,
        "ID3D11DeviceContext::RSSetViewports" is device_context_rs_set_viewports,
        "ID3D11DeviceContext::RSSetScissorRects" is device_context_rs_set_scissor_rects,
        "ID3D11DeviceContext::CopySubresourceRegion" is device_context_copy_subresource_region,
        "ID3D11DeviceContext::CopyResource" is device_context_copy_resource,
        "ID3D11DeviceContext::UpdateSubresource" is device_context_update_subresource,
        "ID3D11DeviceContext::CopyStructureCount" is device_context_copy_structure_count,
        "ID3D11DeviceContext::ClearRenderTargetView" is device_context_clear_render_target_view,
        "ID3D11DeviceContext::ClearUnorderedAccessViewUint" is device_context_clear_unordered_access_view_uint,
        "ID3D11DeviceContext::ClearUnorderedAccessViewFloat" is device_context_clear_unordered_access_view_float,
        "ID3D11DeviceContext::ClearDepthStencilView" is device_context_clear_depth_stencil_view,
        "ID3D11DeviceContext::GenerateMips" is device_context_generate_mips,
        "ID3D11DeviceContext::SetResourceMinLOD" is device_context_set_resource_min_lod,
        "ID3D11DeviceContext::GetResourceMinLOD" is device_context_get_resource_min_lod,
        "ID3D11DeviceContext::ResolveSubresource" is device_context_resolve_subresource,
        "ID3D11DeviceContext::ExecuteCommandList" is device_context_execute_command_list,
        "ID3D11DeviceContext::HSSetShaderResources" is device_context_hs_set_shader_resources,
        "ID3D11DeviceContext::HSSetShader" is device_context_hs_set_shader,
        "ID3D11DeviceContext::HSSetSamplers" is device_context_hs_set_samplers,
        "ID3D11DeviceContext::HSSetConstantBuffers" is device_context_hs_set_constant_buffers,
        "ID3D11DeviceContext::DSSetShaderResources" is device_context_ds_set_shader_resources,
        "ID3D11DeviceContext::DSSetShader" is device_context_ds_set_shader,
        "ID3D11DeviceContext::DSSetSamplers" is device_context_ds_set_samplers,
        "ID3D11DeviceContext::DSSetConstantBuffers" is device_context_ds_set_constant_buffers,
        "ID3D11DeviceContext::CSSetShaderResources" is device_context_cs_set_shader_resources,
        "ID3D11DeviceContext::CSSetUnorderedAccessViews" is device_context_cs_set_unordered_access_views,
        "ID3D11DeviceContext::CSSetShader" is device_context_cs_set_shader,
        "ID3D11DeviceContext::CSSetSamplers" is device_context_cs_set_samplers,
        "ID3D11DeviceContext::CSSetConstantBuffers" is device_context_cs_set_constant_buffers,
        "ID3D11DeviceContext::VSGetConstantBuffers" is device_context_vs_get_constant_buffers,
        "ID3D11DeviceContext::PSGetShaderResources" is device_context_ps_get_shader_resources,
        "ID3D11DeviceContext::PSGetShader" is device_context_ps_get_shader,
        "ID3D11DeviceContext::PSGetSamplers" is device_context_ps_get_samplers,
        "ID3D11DeviceContext::VSGetShader" is device_context_vs_get_shader,
        "ID3D11DeviceContext::PSGetConstantBuffers" is device_context_ps_get_constant_buffers,
        "ID3D11DeviceContext::IAGetInputLayout" is device_context_ia_get_input_layout,
        "ID3D11DeviceContext::IAGetVertexBuffers" is device_context_ia_get_vertex_buffers,
        "ID3D11DeviceContext::IAGetIndexBuffer" is device_context_ia_get_index_buffer,
        "ID3D11DeviceContext::GSGetConstantBuffers" is device_context_gs_get_constant_buffers,
        "ID3D11DeviceContext::GSGetShader" is device_context_gs_get_shader,
        "ID3D11DeviceContext::IAGetPrimitiveTopology" is device_context_ia_get_primitive_topology,
        "ID3D11DeviceContext::VSGetShaderResources" is device_context_vs_get_shader_resources,
        "ID3D11DeviceContext::VSGetSamplers" is device_context_vs_get_samplers,
        "ID3D11DeviceContext::GetPredication" is device_context_get_predication,
        "ID3D11DeviceContext::GSGetShaderResources" is device_context_gs_get_shader_resources,
        "ID3D11DeviceContext::GSGetSamplers" is device_context_gs_get_samplers,
        "ID3D11DeviceContext::OMGetRenderTargets" is device_context_om_get_render_targets,
        "ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews" is device_context_om_get_render_targets_and_unordered_access_views,
        "ID3D11DeviceContext::OMGetBlendState" is device_context_om_get_blend_state,
        "ID3D11DeviceContext::OMGetDepthStencilState" is device_context_om_get_depth_stencil_state,
        "ID3D11DeviceContext::SOGetTargets" is device_context_so_get_targets,
        "ID3D11DeviceContext::RSGetState" is device_context_rs_get_state,
        "ID3D11DeviceContext::RSGetViewports" is device_context_rs_get_viewports,
        "ID3D11DeviceContext::RSGetScissorRects" is device_context_rs_get_scissor_rects,
        "ID3D11DeviceContext::HSGetShaderResources" is device_context_hs_get_shader_resources,
        "ID3D11DeviceContext::HSGetShader" is device_context_hs_get_shader,
        "ID3D11DeviceContext::HSGetSamplers" is device_context_hs_get_samplers,
        "ID3D11DeviceContext::HSGetConstantBuffers" is device_context_hs_get_constant_buffers,
        "ID3D11DeviceContext::DSGetShaderResources" is device_context_ds_get_shader_resources,
        "ID3D11DeviceContext::DSGetShader" is device_context_ds_get_shader,
        "ID3D11DeviceContext::DSGetSamplers" is device_context_ds_get_samplers,
        "ID3D11DeviceContext::DSGetConstantBuffers" is device_context_ds_get_constant_buffers,
        "ID3D11DeviceContext::CSGetShaderResources" is device_context_cs_get_shader_resources,
        "ID3D11DeviceContext::CSGetUnorderedAccessViews" is device_context_cs_get_unordered_access_views,
        "ID3D11DeviceContext::CSGetShader" is device_context_cs_get_shader,
        "ID3D11DeviceContext::CSGetSamplers" is device_context_cs_get_samplers,
        "ID3D11DeviceContext::CSGetConstantBuffers" is device_context_cs_get_constant_buffers,
        "ID3D11DeviceContext::ClearState" is device_context_clear_state,
        "ID3D11DeviceContext::Flush" is device_context_flush,
        "ID3D11DeviceContext::GetType" is device_context_get_type,
        "ID3D11DeviceContext::GetContextFlags" is device_context_get_context_flags,
        "ID3D11DeviceContext::FinishCommandList" is device_context_finish_command_list,
        "ID3D11DeviceContext1::CopySubresourceRegion1" is device_context1_copy_subresource_region1,
        "ID3D11DeviceContext1::UpdateSubresource1" is device_context1_update_subresource1,
        "ID3D11DeviceContext1::DiscardResource" is device_context1_discard_resource,
        "ID3D11DeviceContext1::DiscardView" is device_context1_discard_view,
        "ID3D11DeviceContext1::VSSetConstantBuffers1" is device_context1_vs_set_constant_buffers1,
        "ID3D11DeviceContext1::HSSetConstantBuffers1" is device_context1_hs_set_constant_buffers1,
        "ID3D11DeviceContext1::DSSetConstantBuffers1" is device_context1_ds_set_constant_buffers1,
        "ID3D11DeviceContext1::GSSetConstantBuffers1" is device_context1_gs_set_constant_buffers1,
        "ID3D11DeviceContext1::PSSetConstantBuffers1" is device_context1_ps_set_constant_buffers1,
        "ID3D11DeviceContext1::CSSetConstantBuffers1" is device_context1_cs_set_constant_buffers1,
        "ID3D11DeviceContext1::VSGetConstantBuffers1" is device_context1_vs_get_constant_buffers1,
        "ID3D11DeviceContext1::HSGetConstantBuffers1" is device_context1_hs_get_constant_buffers1,
        "ID3D11DeviceContext1::DSGetConstantBuffers1" is device_context1_ds_get_constant_buffers1,
        "ID3D11DeviceContext1::GSGetConstantBuffers1" is device_context1_gs_get_constant_buffers1,
        "ID3D11DeviceContext1::PSGetConstantBuffers1" is device_context1_ps_get_constant_buffers1,
        "ID3D11DeviceContext1::CSGetConstantBuffers1" is device_context1_cs_get_constant_buffers1,
        "ID3D11DeviceContext1::SwapDeviceContextState" is device_context1_swap_device_context_state,
        "ID3D11DeviceContext1::ClearView" is device_context1_clear_view,
        "ID3D11DeviceContext1::DiscardView1" is device_context1_discard_view1,
        "ID3D11DeviceContext2::UpdateTileMappings" is device_context2_update_tile_mappings,
        "ID3D11DeviceContext2::CopyTileMappings" is device_context2_copy_tile_mappings,
        "ID3D11DeviceContext2::CopyTiles" is device_context2_copy_tiles,
        "ID3D11DeviceContext2::UpdateTiles" is device_context2_update_tiles,
        "ID3D11DeviceContext2::ResizeTilePool" is device_context2_resize_tile_pool,
        "ID3D11DeviceContext2::TiledResourceBarrier" is device_context2_tiled_resource_barrier,
        "ID3D11DeviceContext2::IsAnnotationEnabled" is device_context2_is_annotation_enabled,
        "ID3D11DeviceContext2::SetMarkerInt" is device_context2_set_marker_int,
        "ID3D11DeviceContext2::BeginEventInt" is device_context2_begin_event_int,
        "ID3D11DeviceContext2::EndEvent" is device_context2_end_event,
        "ID3D11DeviceContext3::Flush1" is device_context3_flush1,
        "ID3D11DeviceContext3::SetHardwareProtectionState" is device_context3_set_hardware_protection_state,
        "ID3D11DeviceContext3::GetHardwareProtectionState" is device_context3_get_hardware_protection_state,
    }
    DeviceContext4Table of "ID3D11DeviceContext4" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11DeviceContext::VSSetConstantBuffers" is device_context_vs_set_constant_buffers,
        "ID3D11DeviceContext::PSSetShaderResources" is device_context_ps_set_shader_resources,
        "ID3D11DeviceContext::PSSetShader" is device_context_ps_set_shader,
        "ID3D11DeviceContext::PSSetSamplers" is device_context_ps_set_samplers,
        "ID3D11DeviceContext::VSSetShader" is device_context_vs_set_shader,
        "ID3D11DeviceContext::DrawIndexed" is device_context_draw_indexed,
        "ID3D11DeviceContext::Draw" is device_context_draw,
        "ID3D11DeviceContext::Map" is device_context_map,
        "ID3D11DeviceContext::Unmap" is device_context_unmap,
        "ID3D11DeviceContext::PSSetConstantBuffers" is device_context_ps_set_constant_buffers,
        "ID3D11DeviceContext::IASetInputLayout" is device_context_ia_set_input_layout,
        "ID3D11DeviceContext::IASetVertexBuffers" is device_context_ia_set_vertex_buffers,
        "ID3D11DeviceContext::IASetIndexBuffer" is device_context_ia_set_index_buffer,
        "ID3D11DeviceContext::DrawIndexedInstanced" is device_context_draw_indexed_instanced,
        "ID3D11DeviceContext::DrawInstanced" is device_context_draw_instanced,
        "ID3D11DeviceContext::GSSetConstantBuffers" is device_context_gs_set_constant_buffers,
        "ID3D11DeviceContext::GSSetShader" is device_context_gs_set_shader,
        "ID3D11DeviceContext::IASetPrimitiveTopology" is device_context_ia_set_primitive_topology,
        "ID3D11DeviceContext::VSSetShaderResources" is device_context_vs_set_shader_resources,
        "ID3D11DeviceContext::VSSetSamplers" is device_context_vs_set_samplers,
        "ID3D11DeviceContext::Begin" is device_context_begin,
        "ID3D11DeviceContext::End" is device_context_end,
        "ID3D11DeviceContext::GetData" is device_context_get_data,
        "ID3D11DeviceContext::SetPredication" is device_context_set_predication,
        "ID3D11DeviceContext::GSSetShaderResources" is device_context_gs_set_shader_resources,
        "ID3D11DeviceContext::GSSetSamplers" is device_context_gs_set_samplers,
        "ID3D11DeviceContext::OMSetRenderTargets" is device_context_om_set_render_targets,
        "ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews" is device_context_om_set_render_targets_and_unordered_access_views,
        "ID3D11DeviceContext::OMSetBlendState" is device_context_om_set_blend_state,
        "ID3D11DeviceContext::OMSetDepthStencilState" is device_context_om_set_depth_stencil_state,
        "ID3D11DeviceContext::SOSetTargets" is device_context_so_set_targets,
        "ID3D11DeviceContext::DrawAuto" is device_context_draw_auto,
        "ID3D11DeviceContext::DrawIndexedInstancedIndirect" is device_context_draw_indexed_instanced_indirect,
        "ID3D11DeviceContext::DrawInstancedIndirect" is device_context_draw_instanced_indirect,
        "ID3D11DeviceContext::Dispatch" is device_context_dispatch,
        "ID3D11DeviceContext::DispatchIndirect" is device_context_dispatch_indirect,
        "ID3D11DeviceContext::RSSetState" is device_context_rs_set_state,
        "ID3D11DeviceContext::RSSetViewports" is device_context_rs_set_viewports,
        "ID3D11DeviceContext::RSSetScissorRects" is device_context_rs_set_scissor_rects,
        "ID3D11DeviceContext::CopySubresourceRegion" is device_context_copy_subresource_region,
        "ID3D11DeviceContext::CopyResource" is device_context_copy_resource,
        "ID3D11DeviceContext::UpdateSubresource" is device_context_update_subresource,
        "ID3D11DeviceContext::CopyStructureCount" is device_context_copy_structure_count,
        "ID3D11DeviceContext::ClearRenderTargetView" is device_context_clear_render_target_view,
        "ID3D11DeviceContext::ClearUnorderedAccessViewUint" is device_context_clear_unordered_access_view_uint,
        "ID3D11DeviceContext::ClearUnorderedAccessViewFloat" is device_context_clear_unordered_access_view_float,
        "ID3D11DeviceContext::ClearDepthStencilView" is device_context_clear_depth_stencil_view,
        "ID3D11DeviceContext::GenerateMips" is device_context_generate_mips,
        "ID3D11DeviceContext::SetResourceMinLOD" is device_context_set_resource_min_lod,
        "ID3D11DeviceContext::GetResourceMinLOD" is device_context_get_resource_min_lod,
        "ID3D11DeviceContext::ResolveSubresource" is device_context_resolve_subresource,
        "ID3D11DeviceContext::ExecuteCommandList" is device_context_execute_command_list,
        "ID3D11DeviceContext::HSSetShaderResources" is device_context_hs_set_shader_resources,
        "ID3D11DeviceContext::HSSetShader" is device_context_hs_set_shader,
        "ID3D11DeviceContext::HSSetSamplers" is device_context_hs_set_samplers,
        "ID3D11DeviceContext::HSSetConstantBuffers" is device_context_hs_set_constant_buffers,
        "ID3D11DeviceContext::DSSetShaderResources" is device_context_ds_set_shader_resources,
        "ID3D11DeviceContext::DSSetShader" is device_context_ds_set_shader,
        "ID3D11DeviceContext::DSSetSamplers" is device_context_ds_set_samplers,
        "ID3D11DeviceContext::DSSetConstantBuffers" is device_context_ds_set_constant_buffers,
        "ID3D11DeviceContext::CSSetShaderResources" is device_context_cs_set_shader_resources,
        "ID3D11DeviceContext::CSSetUnorderedAccessViews" is device_context_cs_set_unordered_access_views,
        "ID3D11DeviceContext::CSSetShader" is device_context_cs_set_shader,
        "ID3D11DeviceContext::CSSetSamplers" is device_context_cs_set_samplers,
        "ID3D11DeviceContext::CSSetConstantBuffers" is device_context_cs_set_constant_buffers,
        "ID3D11DeviceContext::VSGetConstantBuffers" is device_context_vs_get_constant_buffers,
        "ID3D11DeviceContext::PSGetShaderResources" is device_context_ps_get_shader_resources,
        "ID3D11DeviceContext::PSGetShader" is device_context_ps_get_shader,
        "ID3D11DeviceContext::PSGetSamplers" is device_context_ps_get_samplers,
        "ID3D11DeviceContext::VSGetShader" is device_context_vs_get_shader,
        "ID3D11DeviceContext::PSGetConstantBuffers" is device_context_ps_get_constant_buffers,
        "ID3D11DeviceContext::IAGetInputLayout" is device_context_ia_get_input_layout,
        "ID3D11DeviceContext::IAGetVertexBuffers" is device_context_ia_get_vertex_buffers,
        "ID3D11DeviceContext::IAGetIndexBuffer" is device_context_ia_get_index_buffer,
        "ID3D11DeviceContext::GSGetConstantBuffers" is device_context_gs_get_constant_buffers,
        "ID3D11DeviceContext::GSGetShader" is device_context_gs_get_shader,
        "ID3D11DeviceContext::IAGetPrimitiveTopology" is device_context_ia_get_primitive_topology,
        "ID3D11DeviceContext::VSGetShaderResources" is device_context_vs_get_shader_resources,
        "ID3D11DeviceContext::VSGetSamplers" is device_context_vs_get_samplers,
        "ID3D11DeviceContext::GetPredication" is device_context_get_predication,
        "ID3D11DeviceContext::GSGetShaderResources" is device_context_gs_get_shader_resources,
        "ID3D11DeviceContext::GSGetSamplers" is device_context_gs_get_samplers,
        "ID3D11DeviceContext::OMGetRenderTargets" is device_context_om_get_render_targets,
        "ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews" is device_context_om_get_render_targets_and_unordered_access_views,
        "ID3D11DeviceContext::OMGetBlendState" is device_context_om_get_blend_state,
        "ID3D11DeviceContext::OMGetDepthStencilState" is device_context_om_get_depth_stencil_state,
        "ID3D11DeviceContext::SOGetTargets" is device_context_so_get_targets,
        "ID3D11DeviceContext::RSGetState" is device_context_rs_get_state,
        "ID3D11DeviceContext::RSGetViewports" is device_context_rs_get_viewports,
        "ID3D11DeviceContext::RSGetScissorRects" is device_context_rs_get_scissor_rects,
        "ID3D11DeviceContext::HSGetShaderResources" is device_context_hs_get_shader_resources,
        "ID3D11DeviceContext::HSGetShader" is device_context_hs_get_shader,
        "ID3D11DeviceContext::HSGetSamplers" is device_context_hs_get_samplers,
        "ID3D11DeviceContext::HSGetConstantBuffers" is device_context_hs_get_constant_buffers,
        "ID3D11DeviceContext::DSGetShaderResources" is device_context_ds_get_shader_resources,
        "ID3D11DeviceContext::DSGetShader" is device_context_ds_get_shader,
        "ID3D11DeviceContext::DSGetSamplers" is device_context_ds_get_samplers,
        "ID3D11DeviceContext::DSGetConstantBuffers" is device_context_ds_get_constant_buffers,
        "ID3D11DeviceContext::CSGetShaderResources" is device_context_cs_get_shader_resources,
        "ID3D11DeviceContext::CSGetUnorderedAccessViews" is device_context_cs_get_unordered_access_views,
        "ID3D11DeviceContext::CSGetShader" is device_context_cs_get_shader,
        "ID3D11DeviceContext::CSGetSamplers" is device_context_cs_get_samplers,
        "ID3D11DeviceContext::CSGetConstantBuffers" is device_context_cs_get_constant_buffers,
        "ID3D11DeviceContext::ClearState" is device_context_clear_state,
        "ID3D11DeviceContext::Flush" is device_context_flush,
        "ID3D11DeviceContext::GetType" is device_context_get_type,
        "ID3D11DeviceContext::GetContextFlags" is device_context_get_context_flags,
        "ID3D11DeviceContext::FinishCommandList" is device_context_finish_command_list,
        "ID3D11DeviceContext1::CopySubresourceRegion1" is device_context1_copy_subresource_region1,
        "ID3D11DeviceContext1::UpdateSubresource1" is device_context1_update_subresource1,
        "ID3D11DeviceContext1::DiscardResource" is device_context1_discard_resource,
        "ID3D11DeviceContext1::DiscardView" is device_context1_discard_view,
        "ID3D11DeviceContext1::VSSetConstantBuffers1" is device_context1_vs_set_constant_buffers1,
        "ID3D11DeviceContext1::HSSetConstantBuffers1" is device_context1_hs_set_constant_buffers1,
        "ID3D11DeviceContext1::DSSetConstantBuffers1" is device_context1_ds_set_constant_buffers1,
        "ID3D11DeviceContext1::GSSetConstantBuffers1" is device_context1_gs_set_constant_buffers1,
        "ID3D11DeviceContext1::PSSetConstantBuffers1" is device_context1_ps_set_constant_buffers1,
        "ID3D11DeviceContext1::CSSetConstantBuffers1" is device_context1_cs_set_constant_buffers1,
        "ID3D11DeviceContext1::VSGetConstantBuffers1" is device_context1_vs_get_constant_buffers1,
        "ID3D11DeviceContext1::HSGetConstantBuffers1" is device_context1_hs_get_constant_buffers1,
        "ID3D11DeviceContext1::DSGetConstantBuffers1" is device_context1_ds_get_constant_buffers1,
        "ID3D11DeviceContext1::GSGetConstantBuffers1" is device_context1_gs_get_constant_buffers1,
        "ID3D11DeviceContext1::PSGetConstantBuffers1" is device_context1_ps_get_constant_buffers1,
        "ID3D11DeviceContext1::CSGetConstantBuffers1" is device_context1_cs_get_constant_buffers1,
        "ID3D11DeviceContext1::SwapDeviceContextState" is device_context1_swap_device_context_state,
        "ID3D11DeviceContext1::ClearView" is device_context1_clear_view,
        "ID3D11DeviceContext1::DiscardView1" is device_context1_discard_view1,
        "ID3D11DeviceContext2::UpdateTileMappings" is device_context2_update_tile_mappings,
        "ID3D11DeviceContext2::CopyTileMappings" is device_context2_copy_tile_mappings,
        "ID3D11DeviceContext2::CopyTiles" is device_context2_copy_tiles,
        "ID3D11DeviceContext2::UpdateTiles" is device_context2_update_tiles,
        "ID3D11DeviceContext2::ResizeTilePool" is device_context2_resize_tile_pool,
        "ID3D11DeviceContext2::TiledResourceBarrier" is device_context2_tiled_resource_barrier,
        "ID3D11DeviceContext2::IsAnnotationEnabled" is device_context2_is_annotation_enabled,
        "ID3D11DeviceContext2::SetMarkerInt" is device_context2_set_marker_int,
        "ID3D11DeviceContext2::BeginEventInt" is device_context2_begin_event_int,
        "ID3D11DeviceContext2::EndEvent" is device_context2_end_event,
        "ID3D11DeviceContext3::Flush1" is device_context3_flush1,
        "ID3D11DeviceContext3::SetHardwareProtectionState" is device_context3_set_hardware_protection_state,
        "ID3D11DeviceContext3::GetHardwareProtectionState" is device_context3_get_hardware_protection_state,
        "ID3D11DeviceContext4::Signal" is device_context4_signal,
        "ID3D11DeviceContext4::Wait" is device_context4_wait,
    }
    DomainShaderTable of "ID3D11DomainShader" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
    }
    FenceTable of "ID3D11Fence" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11Fence::CreateSharedHandle" is fence_create_shared_handle,
        "ID3D11Fence::GetCompletedValue" is fence_get_completed_value,
        "ID3D11Fence::SetEventOnCompletion" is fence_set_event_on_completion,
    }
    GeometryShaderTable of "ID3D11GeometryShader" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
    }
    HullShaderTable of "ID3D11HullShader" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
    }
    InfoQueueTable of "ID3D11InfoQueue" {
        "ID3D11InfoQueue::SetMessageCountLimit" is info_queue_set_message_count_limit,
        "ID3D11InfoQueue::ClearStoredMessages" is info_queue_clear_stored_messages,
        "ID3D11InfoQueue::GetMessage" is info_queue_get_message,
        "ID3D11InfoQueue::GetNumMessagesAllowedByStorageFilter" is info_queue_get_num_messages_allowed_by_storage_filter,
        "ID3D11InfoQueue::GetNumMessagesDeniedByStorageFilter" is info_queue_get_num_messages_denied_by_storage_filter,
        "ID3D11InfoQueue::GetNumStoredMessages" is info_queue_get_num_stored_messages,
        "ID3D11InfoQueue::GetNumStoredMessagesAllowedByRetrievalFilter" is info_queue_get_num_stored_messages_allowed_by_retrieval_filter,
        "ID3D11InfoQueue::GetNumMessagesDiscardedByMessageCountLimit" is info_queue_get_num_messages_discarded_by_message_count_limit,
        "ID3D11InfoQueue::GetMessageCountLimit" is info_queue_get_message_count_limit,
        "ID3D11InfoQueue::AddStorageFilterEntries" is info_queue_add_storage_filter_entries,
        "ID3D11InfoQueue::GetStorageFilter" is info_queue_get_storage_filter,
        "ID3D11InfoQueue::ClearStorageFilter" is info_queue_clear_storage_filter,
        "ID3D11InfoQueue::PushEmptyStorageFilter" is info_queue_push_empty_storage_filter,
        "ID3D11InfoQueue::PushCopyOfStorageFilter" is info_queue_push_copy_of_storage_filter,
        "ID3D11InfoQueue::PushStorageFilter" is info_queue_push_storage_filter,
        "ID3D11InfoQueue::PopStorageFilter" is info_queue_pop_storage_filter,
        "ID3D11InfoQueue::GetStorageFilterStackSize" is info_queue_get_storage_filter_stack_size,
        "ID3D11InfoQueue::AddRetrievalFilterEntries" is info_queue_add_retrieval_filter_entries,
        "ID3D11InfoQueue::GetRetrievalFilter" is info_queue_get_retrieval_filter,
        "ID3D11InfoQueue::ClearRetrievalFilter" is info_queue_clear_retrieval_filter,
        "ID3D11InfoQueue::PushEmptyRetrievalFilter" is info_queue_push_empty_retrieval_filter,
        "ID3D11InfoQueue::PushCopyOfRetrievalFilter" is info_queue_push_copy_of_retrieval_filter,
        "ID3D11InfoQueue::PushRetrievalFilter" is info_queue_push_retrieval_filter,
        "ID3D11InfoQueue::PopRetrievalFilter" is info_queue_pop_retrieval_filter,
        "ID3D11InfoQueue::GetRetrievalFilterStackSize" is info_queue_get_retrieval_filter_stack_size,
        "ID3D11InfoQueue::AddMessage" is info_queue_add_message,
        "ID3D11InfoQueue::AddApplicationMessage" is info_queue_add_application_message,
        "ID3D11InfoQueue::SetBreakOnCategory" is info_queue_set_break_on_category,
        "ID3D11InfoQueue::SetBreakOnSeverity" is info_queue_set_break_on_severity,
        "ID3D11InfoQueue::SetBreakOnID" is info_queue_set_break_on_id,
        "ID3D11InfoQueue::GetBreakOnCategory" is info_queue_get_break_on_category,
        "ID3D11InfoQueue::GetBreakOnSeverity" is info_queue_get_break_on_severity,
        "ID3D11InfoQueue::GetBreakOnID" is info_queue_get_break_on_id,
        "ID3D11InfoQueue::SetMuteDebugOutput" is info_queue_set_mute_debug_output,
        "ID3D11InfoQueue::GetMuteDebugOutput" is info_queue_get_mute_debug_output,
    }
    InputLayoutTable of "ID3D11InputLayout" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
    }
    MultithreadTable of "ID3D11Multithread" {
        "ID3D11Multithread::Enter" is multithread_enter,
        "ID3D11Multithread::Leave" is multithread_leave,
        "ID3D11Multithread::SetMultithreadProtected" is multithread_set_multithread_protected,
        "ID3D11Multithread::GetMultithreadProtected" is multithread_get_multithread_protected,
    }
    PixelShaderTable of "ID3D11PixelShader" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
    }
    PredicateTable of "ID3D11Predicate" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11Asynchronous::GetDataSize" is asynchronous_get_data_size,
        "ID3D11Query::GetDesc" is query_get_desc,
    }
    QueryTable of "ID3D11Query" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11Asynchronous::GetDataSize" is asynchronous_get_data_size,
        "ID3D11Query::GetDesc" is query_get_desc,
    }
    Query1Table of "ID3D11Query1" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11Asynchronous::GetDataSize" is asynchronous_get_data_size,
        "ID3D11Query::GetDesc" is query_get_desc,
        "ID3D11Query1::GetDesc1" is query1_get_desc1,
    }
    RasterizerStateTable of "ID3D11RasterizerState" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11RasterizerState::GetDesc" is rasterizer_state_get_desc,
    }
    RasterizerState1Table of "ID3D11RasterizerState1" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11RasterizerState::GetDesc" is rasterizer_state_get_desc,
        "ID3D11RasterizerState1::GetDesc1" is rasterizer_state1_get_desc1,
    }
    RasterizerState2Table of "ID3D11RasterizerState2" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11RasterizerState::GetDesc" is rasterizer_state_get_desc,
        "ID3D11RasterizerState1::GetDesc1" is rasterizer_state1_get_desc1,
        "ID3D11RasterizerState2::GetDesc2" is rasterizer_state2_get_desc2,
    }
    RefDefaultTrackingOptionsTable of "ID3D11RefDefaultTrackingOptions" {
        "ID3D11RefDefaultTrackingOptions::SetTrackingOptions" is ref_default_tracking_options_set_tracking_options,
    }
    RefTrackingOptionsTable of "ID3D11RefTrackingOptions" {
        "ID3D11RefTrackingOptions::SetTrackingOptions" is ref_tracking_options_set_tracking_options,
    }
    RenderTargetViewTable of "ID3D11RenderTargetView" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11View::GetResource" is view_get_resource,
        "ID3D11RenderTargetView::GetDesc" is render_target_view_get_desc,
    }
    RenderTargetView1Table of "ID3D11RenderTargetView1" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11View::GetResource" is view_get_resource,
        "ID3D11RenderTargetView::GetDesc" is render_target_view_get_desc,
        "ID3D11RenderTargetView1::GetDesc1" is render_target_view1_get_desc1,
    }
    ResourceTable of "ID3D11Resource" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11Resource::GetType" is resource_get_type,
        "ID3D11Resource::SetEvictionPriority" is resource_set_eviction_priority,
        "ID3D11Resource::GetEvictionPriority" is resource_get_eviction_priority,
    }
    SamplerStateTable of "ID3D11SamplerState" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11SamplerState::GetDesc" is sampler_state_get_desc,
    }
    ShaderResourceViewTable of "ID3D11ShaderResourceView" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11View::GetResource" is view_get_resource,
        "ID3D11ShaderResourceView::GetDesc" is shader_resource_view_get_desc,
    }
    ShaderResourceView1Table of "ID3D11ShaderResourceView1" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11View::GetResource" is view_get_resource,
        "ID3D11ShaderResourceView::GetDesc" is shader_resource_view_get_desc,
        "ID3D11ShaderResourceView1::GetDesc1" is shader_resource_view1_get_desc1,
    }
    ShaderTraceTable of "ID3D11ShaderTrace" {
        "ID3D11ShaderTrace::TraceReady" is shader_trace_trace_ready,
        "ID3D11ShaderTrace::ResetTrace" is shader_trace_reset_trace,
        "ID3D11ShaderTrace::GetTraceStats" is shader_trace_get_trace_stats,
        "ID3D11ShaderTrace::PSSelectStamp" is shader_trace_ps_select_stamp,
        "ID3D11ShaderTrace::GetInitialRegisterContents" is shader_trace_get_initial_register_contents,
        "ID3D11ShaderTrace::GetStep" is shader_trace_get_step,
        "ID3D11ShaderTrace::GetWrittenRegister" is shader_trace_get_written_register,
        "ID3D11ShaderTrace::GetReadRegister" is shader_trace_get_read_register,
    }
    ShaderTraceFactoryTable of "ID3D11ShaderTraceFactory" {
        "ID3D11ShaderTraceFactory::CreateShaderTrace" is shader_trace_factory_create_shader_trace,
    }
    SwitchToRefTable of "ID3D11SwitchToRef" {
        "ID3D11SwitchToRef::SetUseRef" is switch_to_ref_set_use_ref,
        "ID3D11SwitchToRef::GetUseRef" is switch_to_ref_get_use_ref,
    }
    Texture1DTable of "ID3D11Texture1D" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11Resource::GetType" is resource_get_type,
        "ID3D11Resource::SetEvictionPriority" is resource_set_eviction_priority,
        "ID3D11Resource::GetEvictionPriority" is resource_get_eviction_priority,
        "ID3D11Texture1D::GetDesc" is texture_1d_get_desc,
    }
    Texture2DTable of "ID3D11Texture2D" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11Resource::GetType" is resource_get_type,
        "ID3D11Resource::SetEvictionPriority" is resource_set_eviction_priority,
        "ID3D11Resource::GetEvictionPriority" is resource_get_eviction_priority,
        "ID3D11Texture2D::GetDesc" is texture_2d_get_desc,
    }
    Texture2D1Table of "ID3D11Texture2D1" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11Resource::GetType" is resource_get_type,
        "ID3D11Resource::SetEvictionPriority" is resource_set_eviction_priority,
        "ID3D11Resource::GetEvictionPriority" is resource_get_eviction_priority,
        "ID3D11Texture2D::GetDesc" is texture_2d_get_desc,
        "ID3D11Texture2D1::GetDesc1" is texture_2d1_get_desc1,
    }
    Texture3DTable of "ID3D11Texture3D" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11Resource::GetType" is resource_get_type,
        "ID3D11Resource::SetEvictionPriority" is resource_set_eviction_priority,
        "ID3D11Resource::GetEvictionPriority" is resource_get_eviction_priority,
        "ID3D11Texture3D::GetDesc" is texture_3d_get_desc,
    }
    Texture3D1Table of "ID3D11Texture3D1" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11Resource::GetType" is resource_get_type,
        "ID3D11Resource::SetEvictionPriority" is resource_set_eviction_priority,
        "ID3D11Resource::GetEvictionPriority" is resource_get_eviction_priority,
        "ID3D11Texture3D::GetDesc" is texture_3d_get_desc,
        "ID3D11Texture3D1::GetDesc1" is texture_3d1_get_desc1,
    }
    TracingDeviceTable of "ID3D11TracingDevice" {
        "ID3D11TracingDevice::SetShaderTrackingOptionsByType" is tracing_device_set_shader_tracking_options_by_type,
        "ID3D11TracingDevice::SetShaderTrackingOptions" is tracing_device_set_shader_tracking_options,
    }
    UnorderedAccessViewTable of "ID3D11UnorderedAccessView" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11View::GetResource" is view_get_resource,
        "ID3D11UnorderedAccessView::GetDesc" is unordered_access_view_get_desc,
    }
    UnorderedAccessView1Table of "ID3D11UnorderedAccessView1" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11View::GetResource" is view_get_resource,
        "ID3D11UnorderedAccessView::GetDesc" is unordered_access_view_get_desc,
        "ID3D11UnorderedAccessView1::GetDesc1" is unordered_access_view1_get_desc1,
    }
    VertexShaderTable of "ID3D11VertexShader" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
    }
    VideoContextTable of "ID3D11VideoContext" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11VideoContext::GetDecoderBuffer" is video_context_get_decoder_buffer,
        "ID3D11VideoContext::ReleaseDecoderBuffer" is video_context_release_decoder_buffer,
        "ID3D11VideoContext::DecoderBeginFrame" is video_context_decoder_begin_frame,
        "ID3D11VideoContext::DecoderEndFrame" is video_context_decoder_end_frame,
        "ID3D11VideoContext::SubmitDecoderBuffers" is video_context_submit_decoder_buffers,
        "ID3D11VideoContext::DecoderExtension" is video_context_decoder_extension,
        "ID3D11VideoContext::VideoProcessorSetOutputTargetRect" is video_context_video_processor_set_output_target_rect,
        "ID3D11VideoContext::VideoProcessorSetOutputBackgroundColor" is video_context_video_processor_set_output_background_color,
        "ID3D11VideoContext::VideoProcessorSetOutputColorSpace" is video_context_video_processor_set_output_color_space,
        "ID3D11VideoContext::VideoProcessorSetOutputAlphaFillMode" is video_context_video_processor_set_output_alpha_fill_mode,
        "ID3D11VideoContext::VideoProcessorSetOutputConstriction" is video_context_video_processor_set_output_constriction,
        "ID3D11VideoContext::VideoProcessorSetOutputStereoMode" is video_context_video_processor_set_output_stereo_mode,
        "ID3D11VideoContext::VideoProcessorSetOutputExtension" is video_context_video_processor_set_output_extension,
        "ID3D11VideoContext::VideoProcessorGetOutputTargetRect" is video_context_video_processor_get_output_target_rect,
        "ID3D11VideoContext::VideoProcessorGetOutputBackgroundColor" is video_context_video_processor_get_output_background_color,
        "ID3D11VideoContext::VideoProcessorGetOutputColorSpace" is video_context_video_processor_get_output_color_space,
        "ID3D11VideoContext::VideoProcessorGetOutputAlphaFillMode" is video_context_video_processor_get_output_alpha_fill_mode,
        "ID3D11VideoContext::VideoProcessorGetOutputConstriction" is video_context_video_processor_get_output_constriction,
        "ID3D11VideoContext::VideoProcessorGetOutputStereoMode" is video_context_video_processor_get_output_stereo_mode,
        "ID3D11VideoContext::VideoProcessorGetOutputExtension" is video_context_video_processor_get_output_extension,
        "ID3D11VideoContext::VideoProcessorSetStreamFrameFormat" is video_context_video_processor_set_stream_frame_format,
        "ID3D11VideoContext::VideoProcessorSetStreamColorSpace" is video_context_video_processor_set_stream_color_space,
        "ID3D11VideoContext::VideoProcessorSetStreamOutputRate" is video_context_video_processor_set_stream_output_rate,
        "ID3D11VideoContext::VideoProcessorSetStreamSourceRect" is video_context_video_processor_set_stream_source_rect,
        "ID3D11VideoContext::VideoProcessorSetStreamDestRect" is video_context_video_processor_set_stream_dest_rect,
        "ID3D11VideoContext::VideoProcessorSetStreamAlpha" is video_context_video_processor_set_stream_alpha,
        "ID3D11VideoContext::VideoProcessorSetStreamPalette" is video_context_video_processor_set_stream_palette,
        "ID3D11VideoContext::VideoProcessorSetStreamPixelAspectRatio" is video_context_video_processor_set_stream_pixel_aspect_ratio,
        "ID3D11VideoContext::VideoProcessorSetStreamLumaKey" is video_context_video_processor_set_stream_luma_key,
        "ID3D11VideoContext::VideoProcessorSetStreamStereoFormat" is video_context_video_processor_set_stream_stereo_format,
        "ID3D11VideoContext::VideoProcessorSetStreamAutoProcessingMode" is video_context_video_processor_set_stream_auto_processing_mode,
        "ID3D11VideoContext::VideoProcessorSetStreamFilter" is video_context_video_processor_set_stream_filter,
        "ID3D11VideoContext::VideoProcessorSetStreamExtension" is video_context_video_processor_set_stream_extension,
        "ID3D11VideoContext::VideoProcessorGetStreamFrameFormat" is video_context_video_processor_get_stream_frame_format,
        "ID3D11VideoContext::VideoProcessorGetStreamColorSpace" is video_context_video_processor_get_stream_color_space,
        "ID3D11VideoContext::VideoProcessorGetStreamOutputRate" is video_context_video_processor_get_stream_output_rate,
        "ID3D11VideoContext::VideoProcessorGetStreamSourceRect" is video_context_video_processor_get_stream_source_rect,
        "ID3D11VideoContext::VideoProcessorGetStreamDestRect" is video_context_video_processor_get_stream_dest_rect,
        "ID3D11VideoContext::VideoProcessorGetStreamAlpha" is video_context_video_processor_get_stream_alpha,
        "ID3D11VideoContext::VideoProcessorGetStreamPalette" is video_context_video_processor_get_stream_palette,
        "ID3D11VideoContext::VideoProcessorGetStreamPixelAspectRatio" is video_context_video_processor_get_stream_pixel_aspect_ratio,
        "ID3D11VideoContext::VideoProcessorGetStreamLumaKey" is video_context_video_processor_get_stream_luma_key,
        "ID3D11VideoContext::VideoProcessorGetStreamStereoFormat" is video_context_video_processor_get_stream_stereo_format,
        "ID3D11VideoContext::VideoProcessorGetStreamAutoProcessingMode" is video_context_video_processor_get_stream_auto_processing_mode,
        "ID3D11VideoContext::VideoProcessorGetStreamFilter" is video_context_video_processor_get_stream_filter,
        "ID3D11VideoContext::VideoProcessorGetStreamExtension" is video_context_video_processor_get_stream_extension,
        "ID3D11VideoContext::VideoProcessorBlt" is video_context_video_processor_blt,
        "ID3D11VideoContext::NegotiateCryptoSessionKeyExchange" is video_context_negotiate_crypto_session_key_exchange,
        "ID3D11VideoContext::EncryptionBlt" is video_context_encryption_blt,
        "ID3D11VideoContext::DecryptionBlt" is video_context_decryption_blt,
        "ID3D11VideoContext::StartSessionKeyRefresh" is video_context_start_session_key_refresh,
        "ID3D11VideoContext::FinishSessionKeyRefresh" is video_context_finish_session_key_refresh,
        "ID3D11VideoContext::GetEncryptionBltKey" is video_context_get_encryption_blt_key,
        "ID3D11VideoContext::NegotiateAuthenticatedChannelKeyExchange" is video_context_negotiate_authenticated_channel_key_exchange,
        "ID3D11VideoContext::QueryAuthenticatedChannel" is video_context_query_authenticated_channel,
        "ID3D11VideoContext::ConfigureAuthenticatedChannel" is video_context_configure_authenticated_channel,
        "ID3D11VideoContext::VideoProcessorSetStreamRotation" is video_context_video_processor_set_stream_rotation,
        "ID3D11VideoContext::VideoProcessorGetStreamRotation" is video_context_video_processor_get_stream_rotation,
    }
    VideoContext1Table of "ID3D11VideoContext1" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11VideoContext::GetDecoderBuffer" is video_context_get_decoder_buffer,
        "ID3D11VideoContext::ReleaseDecoderBuffer" is video_context_release_decoder_buffer,
        "ID3D11VideoContext::DecoderBeginFrame" is video_context_decoder_begin_frame,
        "ID3D11VideoContext::DecoderEndFrame" is video_context_decoder_end_frame,
        "ID3D11VideoContext::SubmitDecoderBuffers" is video_context_submit_decoder_buffers,
        "ID3D11VideoContext::DecoderExtension" is video_context_decoder_extension,
        "ID3D11VideoContext::VideoProcessorSetOutputTargetRect" is video_context_video_processor_set_output_target_rect,
        "ID3D11VideoContext::VideoProcessorSetOutputBackgroundColor" is video_context_video_processor_set_output_background_color,
        "ID3D11VideoContext::VideoProcessorSetOutputColorSpace" is video_context_video_processor_set_output_color_space,
        "ID3D11VideoContext::VideoProcessorSetOutputAlphaFillMode" is video_context_video_processor_set_output_alpha_fill_mode,
        "ID3D11VideoContext::VideoProcessorSetOutputConstriction" is video_context_video_processor_set_output_constriction,
        "ID3D11VideoContext::VideoProcessorSetOutputStereoMode" is video_context_video_processor_set_output_stereo_mode,
        "ID3D11VideoContext::VideoProcessorSetOutputExtension" is video_context_video_processor_set_output_extension,
        "ID3D11VideoContext::VideoProcessorGetOutputTargetRect" is video_context_video_processor_get_output_target_rect,
        "ID3D11VideoContext::VideoProcessorGetOutputBackgroundColor" is video_context_video_processor_get_output_background_color,
        "ID3D11VideoContext::VideoProcessorGetOutputColorSpace" is video_context_video_processor_get_output_color_space,
        "ID3D11VideoContext::VideoProcessorGetOutputAlphaFillMode" is video_context_video_processor_get_output_alpha_fill_mode,
        "ID3D11VideoContext::VideoProcessorGetOutputConstriction" is video_context_video_processor_get_output_constriction,
        "ID3D11VideoContext::VideoProcessorGetOutputStereoMode" is video_context_video_processor_get_output_stereo_mode,
        "ID3D11VideoContext::VideoProcessorGetOutputExtension" is video_context_video_processor_get_output_extension,
        "ID3D11VideoContext::VideoProcessorSetStreamFrameFormat" is video_context_video_processor_set_stream_frame_format,
        "ID3D11VideoContext::VideoProcessorSetStreamColorSpace" is video_context_video_processor_set_stream_color_space,
        "ID3D11VideoContext::VideoProcessorSetStreamOutputRate" is video_context_video_processor_set_stream_output_rate,
        "ID3D11VideoContext::VideoProcessorSetStreamSourceRect" is video_context_video_processor_set_stream_source_rect,
        "ID3D11VideoContext::VideoProcessorSetStreamDestRect" is video_context_video_processor_set_stream_dest_rect,
        "ID3D11VideoContext::VideoProcessorSetStreamAlpha" is video_context_video_processor_set_stream_alpha,
        "ID3D11VideoContext::VideoProcessorSetStreamPalette" is video_context_video_processor_set_stream_palette,
        "ID3D11VideoContext::VideoProcessorSetStreamPixelAspectRatio" is video_context_video_processor_set_stream_pixel_aspect_ratio,
        "ID3D11VideoContext::VideoProcessorSetStreamLumaKey" is video_context_video_processor_set_stream_luma_key,
        "ID3D11VideoContext::VideoProcessorSetStreamStereoFormat" is video_context_video_processor_set_stream_stereo_format,
        "ID3D11VideoContext::VideoProcessorSetStreamAutoProcessingMode" is video_context_video_processor_set_stream_auto_processing_mode,
        "ID3D11VideoContext::VideoProcessorSetStreamFilter" is video_context_video_processor_set_stream_filter,
        "ID3D11VideoContext::VideoProcessorSetStreamExtension" is video_context_video_processor_set_stream_extension,
        "ID3D11VideoContext::VideoProcessorGetStreamFrameFormat" is video_context_video_processor_get_stream_frame_format,
        "ID3D11VideoContext::VideoProcessorGetStreamColorSpace" is video_context_video_processor_get_stream_color_space,
        "ID3D11VideoContext::VideoProcessorGetStreamOutputRate" is video_context_video_processor_get_stream_output_rate,
        "ID3D11VideoContext::VideoProcessorGetStreamSourceRect" is video_context_video_processor_get_stream_source_rect,
        "ID3D11VideoContext::VideoProcessorGetStreamDestRect" is video_context_video_processor_get_stream_dest_rect,
        "ID3D11VideoContext::VideoProcessorGetStreamAlpha" is video_context_video_processor_get_stream_alpha,
        "ID3D11VideoContext::VideoProcessorGetStreamPalette" is video_context_video_processor_get_stream_palette,
        "ID3D11VideoContext::VideoProcessorGetStreamPixelAspectRatio" is video_context_video_processor_get_stream_pixel_aspect_ratio,
        "ID3D11VideoContext::VideoProcessorGetStreamLumaKey" is video_context_video_processor_get_stream_luma_key,
        "ID3D11VideoContext::VideoProcessorGetStreamStereoFormat" is video_context_video_processor_get_stream_stereo_format,
        "ID3D11VideoContext::VideoProcessorGetStreamAutoProcessingMode" is video_context_video_processor_get_stream_auto_processing_mode,
        "ID3D11VideoContext::VideoProcessorGetStreamFilter" is video_context_video_processor_get_stream_filter,
        "ID3D11VideoContext::VideoProcessorGetStreamExtension" is video_context_video_processor_get_stream_extension,
        "ID3D11VideoContext::VideoProcessorBlt" is video_context_video_processor_blt,
        "ID3D11VideoContext::NegotiateCryptoSessionKeyExchange" is video_context_negotiate_crypto_session_key_exchange,
        "ID3D11VideoContext::EncryptionBlt" is video_context_encryption_blt,
        "ID3D11VideoContext::DecryptionBlt" is video_context_decryption_blt,
        "ID3D11VideoContext::StartSessionKeyRefresh" is video_context_start_session_key_refresh,
        "ID3D11VideoContext::FinishSessionKeyRefresh" is video_context_finish_session_key_refresh,
        "ID3D11VideoContext::GetEncryptionBltKey" is video_context_get_encryption_blt_key,
        "ID3D11VideoContext::NegotiateAuthenticatedChannelKeyExchange" is video_context_negotiate_authenticated_channel_key_exchange,
        "ID3D11VideoContext::QueryAuthenticatedChannel" is video_context_query_authenticated_channel,
        "ID3D11VideoContext::ConfigureAuthenticatedChannel" is video_context_configure_authenticated_channel,
        "ID3D11VideoContext::VideoProcessorSetStreamRotation" is video_context_video_processor_set_stream_rotation,
        "ID3D11VideoContext::VideoProcessorGetStreamRotation" is video_context_video_processor_get_stream_rotation,
        "ID3D11VideoContext1::SubmitDecoderBuffers1" is video_context1_submit_decoder_buffers1,
        "ID3D11VideoContext1::GetDataForNewHardwareKey" is video_context1_get_data_for_new_hardware_key,
        "ID3D11VideoContext1::CheckCryptoSessionStatus" is video_context1_check_crypto_session_status,
        "ID3D11VideoContext1::DecoderEnableDownsampling" is video_context1_decoder_enable_downsampling,
        "ID3D11VideoContext1::DecoderUpdateDownsampling" is video_context1_decoder_update_downsampling,
        "ID3D11VideoContext1::VideoProcessorSetOutputColorSpace1" is video_context1_video_processor_set_output_color_space1,
        "ID3D11VideoContext1::VideoProcessorSetOutputShaderUsage" is video_context1_video_processor_set_output_shader_usage,
        "ID3D11VideoContext1::VideoProcessorGetOutputColorSpace1" is video_context1_video_processor_get_output_color_space1,
        "ID3D11VideoContext1::VideoProcessorGetOutputShaderUsage" is video_context1_video_processor_get_output_shader_usage,
        "ID3D11VideoContext1::VideoProcessorSetStreamColorSpace1" is video_context1_video_processor_set_stream_color_space1,
        "ID3D11VideoContext1::VideoProcessorSetStreamMirror" is video_context1_video_processor_set_stream_mirror,
        "ID3D11VideoContext1::VideoProcessorGetStreamColorSpace1" is video_context1_video_processor_get_stream_color_space1,
        "ID3D11VideoContext1::VideoProcessorGetStreamMirror" is video_context1_video_processor_get_stream_mirror,
        "ID3D11VideoContext1::VideoProcessorGetBehaviorHints" is video_context1_video_processor_get_behavior_hints,
    }
    VideoContext2Table of "ID3D11VideoContext2" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11VideoContext::GetDecoderBuffer" is video_context_get_decoder_buffer,
        "ID3D11VideoContext::ReleaseDecoderBuffer" is video_context_release_decoder_buffer,
        "ID3D11VideoContext::DecoderBeginFrame" is video_context_decoder_begin_frame,
        "ID3D11VideoContext::DecoderEndFrame" is video_context_decoder_end_frame,
        "ID3D11VideoContext::SubmitDecoderBuffers" is video_context_submit_decoder_buffers,
        "ID3D11VideoContext::DecoderExtension" is video_context_decoder_extension,
        "ID3D11VideoContext::VideoProcessorSetOutputTargetRect" is video_context_video_processor_set_output_target_rect,
        "ID3D11VideoContext::VideoProcessorSetOutputBackgroundColor" is video_context_video_processor_set_output_background_color,
        "ID3D11VideoContext::VideoProcessorSetOutputColorSpace" is video_context_video_processor_set_output_color_space,
        "ID3D11VideoContext::VideoProcessorSetOutputAlphaFillMode" is video_context_video_processor_set_output_alpha_fill_mode,
        "ID3D11VideoContext::VideoProcessorSetOutputConstriction" is video_context_video_processor_set_output_constriction,
        "ID3D11VideoContext::VideoProcessorSetOutputStereoMode" is video_context_video_processor_set_output_stereo_mode,
        "ID3D11VideoContext::VideoProcessorSetOutputExtension" is video_context_video_processor_set_output_extension,
        "ID3D11VideoContext::VideoProcessorGetOutputTargetRect" is video_context_video_processor_get_output_target_rect,
        "ID3D11VideoContext::VideoProcessorGetOutputBackgroundColor" is video_context_video_processor_get_output_background_color,
        "ID3D11VideoContext::VideoProcessorGetOutputColorSpace" is video_context_video_processor_get_output_color_space,
        "ID3D11VideoContext::VideoProcessorGetOutputAlphaFillMode" is video_context_video_processor_get_output_alpha_fill_mode,
        "ID3D11VideoContext::VideoProcessorGetOutputConstriction" is video_context_video_processor_get_output_constriction,
        "ID3D11VideoContext::VideoProcessorGetOutputStereoMode" is video_context_video_processor_get_output_stereo_mode,
        "ID3D11VideoContext::VideoProcessorGetOutputExtension" is video_context_video_processor_get_output_extension,
        "ID3D11VideoContext::VideoProcessorSetStreamFrameFormat" is video_context_video_processor_set_stream_frame_format,
        "ID3D11VideoContext::VideoProcessorSetStreamColorSpace" is video_context_video_processor_set_stream_color_space,
        "ID3D11VideoContext::VideoProcessorSetStreamOutputRate" is video_context_video_processor_set_stream_output_rate,
        "ID3D11VideoContext::VideoProcessorSetStreamSourceRect" is video_context_video_processor_set_stream_source_rect,
        "ID3D11VideoContext::VideoProcessorSetStreamDestRect" is video_context_video_processor_set_stream_dest_rect,
        "ID3D11VideoContext::VideoProcessorSetStreamAlpha" is video_context_video_processor_set_stream_alpha,
        "ID3D11VideoContext::VideoProcessorSetStreamPalette" is video_context_video_processor_set_stream_palette,
        "ID3D11VideoContext::VideoProcessorSetStreamPixelAspectRatio" is video_context_video_processor_set_stream_pixel_aspect_ratio,
        "ID3D11VideoContext::VideoProcessorSetStreamLumaKey" is video_context_video_processor_set_stream_luma_key,
        "ID3D11VideoContext::VideoProcessorSetStreamStereoFormat" is video_context_video_processor_set_stream_stereo_format,
        "ID3D11VideoContext::VideoProcessorSetStreamAutoProcessingMode" is video_context_video_processor_set_stream_auto_processing_mode,
        "ID3D11VideoContext::VideoProcessorSetStreamFilter" is video_context_video_processor_set_stream_filter,
        "ID3D11VideoContext::VideoProcessorSetStreamExtension" is video_context_video_processor_set_stream_extension,
        "ID3D11VideoContext::VideoProcessorGetStreamFrameFormat" is video_context_video_processor_get_stream_frame_format,
        "ID3D11VideoContext::VideoProcessorGetStreamColorSpace" is video_context_video_processor_get_stream_color_space,
        "ID3D11VideoContext::VideoProcessorGetStreamOutputRate" is video_context_video_processor_get_stream_output_rate,
        "ID3D11VideoContext::VideoProcessorGetStreamSourceRect" is video_context_video_processor_get_stream_source_rect,
        "ID3D11VideoContext::VideoProcessorGetStreamDestRect" is video_context_video_processor_get_stream_dest_rect,
        "ID3D11VideoContext::VideoProcessorGetStreamAlpha" is video_context_video_processor_get_stream_alpha,
        "ID3D11VideoContext::VideoProcessorGetStreamPalette" is video_context_video_processor_get_stream_palette,
        "ID3D11VideoContext::VideoProcessorGetStreamPixelAspectRatio" is video_context_video_processor_get_stream_pixel_aspect_ratio,
        "ID3D11VideoContext::VideoProcessorGetStreamLumaKey" is video_context_video_processor_get_stream_luma_key,
        "ID3D11VideoContext::VideoProcessorGetStreamStereoFormat" is video_context_video_processor_get_stream_stereo_format,
        "ID3D11VideoContext::VideoProcessorGetStreamAutoProcessingMode" is video_context_video_processor_get_stream_auto_processing_mode,
        "ID3D11VideoContext::VideoProcessorGetStreamFilter" is video_context_video_processor_get_stream_filter,
        "ID3D11VideoContext::VideoProcessorGetStreamExtension" is video_context_video_processor_get_stream_extension,
        "ID3D11VideoContext::VideoProcessorBlt" is video_context_video_processor_blt,
        "ID3D11VideoContext::NegotiateCryptoSessionKeyExchange" is video_context_negotiate_crypto_session_key_exchange,
        "ID3D11VideoContext::EncryptionBlt" is video_context_encryption_blt,
        "ID3D11VideoContext::DecryptionBlt" is video_context_decryption_blt,
        "ID3D11VideoContext::StartSessionKeyRefresh" is video_context_start_session_key_refresh,
        "ID3D11VideoContext::FinishSessionKeyRefresh" is video_context_finish_session_key_refresh,
        "ID3D11VideoContext::GetEncryptionBltKey" is video_context_get_encryption_blt_key,
        "ID3D11VideoContext::NegotiateAuthenticatedChannelKeyExchange" is video_context_negotiate_authenticated_channel_key_exchange,
        "ID3D11VideoContext::QueryAuthenticatedChannel" is video_context_query_authenticated_channel,
        "ID3D11VideoContext::ConfigureAuthenticatedChannel" is video_context_configure_authenticated_channel,
        "ID3D11VideoContext::VideoProcessorSetStreamRotation" is video_context_video_processor_set_stream_rotation,
        "ID3D11VideoContext::VideoProcessorGetStreamRotation" is video_context_video_processor_get_stream_rotation,
        "ID3D11VideoContext1::SubmitDecoderBuffers1" is video_context1_submit_decoder_buffers1,
        "ID3D11VideoContext1::GetDataForNewHardwareKey" is video_context1_get_data_for_new_hardware_key,
        "ID3D11VideoContext1::CheckCryptoSessionStatus" is video_context1_check_crypto_session_status,
        "ID3D11VideoContext1::DecoderEnableDownsampling" is video_context1_decoder_enable_downsampling,
        "ID3D11VideoContext1::DecoderUpdateDownsampling" is video_context1_decoder_update_downsampling,
        "ID3D11VideoContext1::VideoProcessorSetOutputColorSpace1" is video_context1_video_processor_set_output_color_space1,
        "ID3D11VideoContext1::VideoProcessorSetOutputShaderUsage" is video_context1_video_processor_set_output_shader_usage,
        "ID3D11VideoContext1::VideoProcessorGetOutputColorSpace1" is video_context1_video_processor_get_output_color_space1,
        "ID3D11VideoContext1::VideoProcessorGetOutputShaderUsage" is video_context1_video_processor_get_output_shader_usage,
        "ID3D11VideoContext1::VideoProcessorSetStreamColorSpace1" is video_context1_video_processor_set_stream_color_space1,
        "ID3D11VideoContext1::VideoProcessorSetStreamMirror" is video_context1_video_processor_set_stream_mirror,
        "ID3D11VideoContext1::VideoProcessorGetStreamColorSpace1" is video_context1_video_processor_get_stream_color_space1,
        "ID3D11VideoContext1::VideoProcessorGetStreamMirror" is video_context1_video_processor_get_stream_mirror,
        "ID3D11VideoContext1::VideoProcessorGetBehaviorHints" is video_context1_video_processor_get_behavior_hints,
        "ID3D11VideoContext2::VideoProcessorSetOutputHDRMetaData" is video_context2_video_processor_set_output_hdr_meta_data,
        "ID3D11VideoContext2::VideoProcessorGetOutputHDRMetaData" is video_context2_video_processor_get_output_hdr_meta_data,
        "ID3D11VideoContext2::VideoProcessorSetStreamHDRMetaData" is video_context2_video_processor_set_stream_hdr_meta_data,
        "ID3D11VideoContext2::VideoProcessorGetStreamHDRMetaData" is video_context2_video_processor_get_stream_hdr_meta_data,
    }
    VideoContext3Table of "ID3D11VideoContext3" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11VideoContext::GetDecoderBuffer" is video_context_get_decoder_buffer,
        "ID3D11VideoContext::ReleaseDecoderBuffer" is video_context_release_decoder_buffer,
        "ID3D11VideoContext::DecoderBeginFrame" is video_context_decoder_begin_frame,
        "ID3D11VideoContext::DecoderEndFrame" is video_context_decoder_end_frame,
        "ID3D11VideoContext::SubmitDecoderBuffers" is video_context_submit_decoder_buffers,
        "ID3D11VideoContext::DecoderExtension" is video_context_decoder_extension,
        "ID3D11VideoContext::VideoProcessorSetOutputTargetRect" is video_context_video_processor_set_output_target_rect,
        "ID3D11VideoContext::VideoProcessorSetOutputBackgroundColor" is video_context_video_processor_set_output_background_color,
        "ID3D11VideoContext::VideoProcessorSetOutputColorSpace" is video_context_video_processor_set_output_color_space,
        "ID3D11VideoContext::VideoProcessorSetOutputAlphaFillMode" is video_context_video_processor_set_output_alpha_fill_mode,
        "ID3D11VideoContext::VideoProcessorSetOutputConstriction" is video_context_video_processor_set_output_constriction,
        "ID3D11VideoContext::VideoProcessorSetOutputStereoMode" is video_context_video_processor_set_output_stereo_mode,
        "ID3D11VideoContext::VideoProcessorSetOutputExtension" is video_context_video_processor_set_output_extension,
        "ID3D11VideoContext::VideoProcessorGetOutputTargetRect" is video_context_video_processor_get_output_target_rect,
        "ID3D11VideoContext::VideoProcessorGetOutputBackgroundColor" is video_context_video_processor_get_output_background_color,
        "ID3D11VideoContext::VideoProcessorGetOutputColorSpace" is video_context_video_processor_get_output_color_space,
        "ID3D11VideoContext::VideoProcessorGetOutputAlphaFillMode" is video_context_video_processor_get_output_alpha_fill_mode,
        "ID3D11VideoContext::VideoProcessorGetOutputConstriction" is video_context_video_processor_get_output_constriction,
        "ID3D11VideoContext::VideoProcessorGetOutputStereoMode" is video_context_video_processor_get_output_stereo_mode,
        "ID3D11VideoContext::VideoProcessorGetOutputExtension" is video_context_video_processor_get_output_extension,
        "ID3D11VideoContext::VideoProcessorSetStreamFrameFormat" is video_context_video_processor_set_stream_frame_format,
        "ID3D11VideoContext::VideoProcessorSetStreamColorSpace" is video_context_video_processor_set_stream_color_space,
        "ID3D11VideoContext::VideoProcessorSetStreamOutputRate" is video_context_video_processor_set_stream_output_rate,
        "ID3D11VideoContext::VideoProcessorSetStreamSourceRect" is video_context_video_processor_set_stream_source_rect,
        "ID3D11VideoContext::VideoProcessorSetStreamDestRect" is video_context_video_processor_set_stream_dest_rect,
        "ID3D11VideoContext::VideoProcessorSetStreamAlpha" is video_context_video_processor_set_stream_alpha,
        "ID3D11VideoContext::VideoProcessorSetStreamPalette" is video_context_video_processor_set_stream_palette,
        "ID3D11VideoContext::VideoProcessorSetStreamPixelAspectRatio" is video_context_video_processor_set_stream_pixel_aspect_ratio,
        "ID3D11VideoContext::VideoProcessorSetStreamLumaKey" is video_context_video_processor_set_stream_luma_key,
        "ID3D11VideoContext::VideoProcessorSetStreamStereoFormat" is video_context_video_processor_set_stream_stereo_format,
        "ID3D11VideoContext::VideoProcessorSetStreamAutoProcessingMode" is video_context_video_processor_set_stream_auto_processing_mode,
        "ID3D11VideoContext::VideoProcessorSetStreamFilter" is video_context_video_processor_set_stream_filter,
        "ID3D11VideoContext::VideoProcessorSetStreamExtension" is video_context_video_processor_set_stream_extension,
        "ID3D11VideoContext::VideoProcessorGetStreamFrameFormat" is video_context_video_processor_get_stream_frame_format,
        "ID3D11VideoContext::VideoProcessorGetStreamColorSpace" is video_context_video_processor_get_stream_color_space,
        "ID3D11VideoContext::VideoProcessorGetStreamOutputRate" is video_context_video_processor_get_stream_output_rate,
        "ID3D11VideoContext::VideoProcessorGetStreamSourceRect" is video_context_video_processor_get_stream_source_rect,
        "ID3D11VideoContext::VideoProcessorGetStreamDestRect" is video_context_video_processor_get_stream_dest_rect,
        "ID3D11VideoContext::VideoProcessorGetStreamAlpha" is video_context_video_processor_get_stream_alpha,
        "ID3D11VideoContext::VideoProcessorGetStreamPalette" is video_context_video_processor_get_stream_palette,
        "ID3D11VideoContext::VideoProcessorGetStreamPixelAspectRatio" is video_context_video_processor_get_stream_pixel_aspect_ratio,
        "ID3D11VideoContext::VideoProcessorGetStreamLumaKey" is video_context_video_processor_get_stream_luma_key,
        "ID3D11VideoContext::VideoProcessorGetStreamStereoFormat" is video_context_video_processor_get_stream_stereo_format,
        "ID3D11VideoContext::VideoProcessorGetStreamAutoProcessingMode" is video_context_video_processor_get_stream_auto_processing_mode,
        "ID3D11VideoContext::VideoProcessorGetStreamFilter" is video_context_video_processor_get_stream_filter,
        "ID3D11VideoContext::VideoProcessorGetStreamExtension" is video_context_video_processor_get_stream_extension,
        "ID3D11VideoContext::VideoProcessorBlt" is video_context_video_processor_blt,
        "ID3D11VideoContext::NegotiateCryptoSessionKeyExchange" is video_context_negotiate_crypto_session_key_exchange,
        "ID3D11VideoContext::EncryptionBlt" is video_context_encryption_blt,
        "ID3D11VideoContext::DecryptionBlt" is video_context_decryption_blt,
        "ID3D11VideoContext::StartSessionKeyRefresh" is video_context_start_session_key_refresh,
        "ID3D11VideoContext::FinishSessionKeyRefresh" is video_context_finish_session_key_refresh,
        "ID3D11VideoContext::GetEncryptionBltKey" is video_context_get_encryption_blt_key,
        "ID3D11VideoContext::NegotiateAuthenticatedChannelKeyExchange" is video_context_negotiate_authenticated_channel_key_exchange,
        "ID3D11VideoContext::QueryAuthenticatedChannel" is video_context_query_authenticated_channel,
        "ID3D11VideoContext::ConfigureAuthenticatedChannel" is video_context_configure_authenticated_channel,
        "ID3D11VideoContext::VideoProcessorSetStreamRotation" is video_context_video_processor_set_stream_rotation,
        "ID3D11VideoContext::VideoProcessorGetStreamRotation" is video_context_video_processor_get_stream_rotation,
        "ID3D11VideoContext1::SubmitDecoderBuffers1" is video_context1_submit_decoder_buffers1,
        "ID3D11VideoContext1::GetDataForNewHardwareKey" is video_context1_get_data_for_new_hardware_key,
        "ID3D11VideoContext1::CheckCryptoSessionStatus" is video_context1_check_crypto_session_status,
        "ID3D11VideoContext1::DecoderEnableDownsampling" is video_context1_decoder_enable_downsampling,
        "ID3D11VideoContext1::DecoderUpdateDownsampling" is video_context1_decoder_update_downsampling,
        "ID3D11VideoContext1::VideoProcessorSetOutputColorSpace1" is video_context1_video_processor_set_output_color_space1,
        "ID3D11VideoContext1::VideoProcessorSetOutputShaderUsage" is video_context1_video_processor_set_output_shader_usage,
        "ID3D11VideoContext1::VideoProcessorGetOutputColorSpace1" is video_context1_video_processor_get_output_color_space1,
        "ID3D11VideoContext1::VideoProcessorGetOutputShaderUsage" is video_context1_video_processor_get_output_shader_usage,
        "ID3D11VideoContext1::VideoProcessorSetStreamColorSpace1" is video_context1_video_processor_set_stream_color_space1,
        "ID3D11VideoContext1::VideoProcessorSetStreamMirror" is video_context1_video_processor_set_stream_mirror,
        "ID3D11VideoContext1::VideoProcessorGetStreamColorSpace1" is video_context1_video_processor_get_stream_color_space1,
        "ID3D11VideoContext1::VideoProcessorGetStreamMirror" is video_context1_video_processor_get_stream_mirror,
        "ID3D11VideoContext1::VideoProcessorGetBehaviorHints" is video_context1_video_processor_get_behavior_hints,
        "ID3D11VideoContext2::VideoProcessorSetOutputHDRMetaData" is video_context2_video_processor_set_output_hdr_meta_data,
        "ID3D11VideoContext2::VideoProcessorGetOutputHDRMetaData" is video_context2_video_processor_get_output_hdr_meta_data,
        "ID3D11VideoContext2::VideoProcessorSetStreamHDRMetaData" is video_context2_video_processor_set_stream_hdr_meta_data,
        "ID3D11VideoContext2::VideoProcessorGetStreamHDRMetaData" is video_context2_video_processor_get_stream_hdr_meta_data,
        "ID3D11VideoContext3::DecoderBeginFrame1" is video_context3_decoder_begin_frame1,
        "ID3D11VideoContext3::SubmitDecoderBuffers2" is video_context3_submit_decoder_buffers2,
    }
    VideoDecoderTable of "ID3D11VideoDecoder" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11VideoDecoder::GetCreationParameters" is video_decoder_get_creation_parameters,
        "ID3D11VideoDecoder::GetDriverHandle" is video_decoder_get_driver_handle,
    }
    VideoDecoderOutputViewTable of "ID3D11VideoDecoderOutputView" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11View::GetResource" is view_get_resource,
        "ID3D11VideoDecoderOutputView::GetDesc" is video_decoder_output_view_get_desc,
    }
    VideoDeviceTable of "ID3D11VideoDevice" {
        "ID3D11VideoDevice::CreateVideoDecoder" is video_device_create_video_decoder,
        "ID3D11VideoDevice::CreateVideoProcessor" is video_device_create_video_processor,
        "ID3D11VideoDevice::CreateAuthenticatedChannel" is video_device_create_authenticated_channel,
        "ID3D11VideoDevice::CreateCryptoSession" is video_device_create_crypto_session,
        "ID3D11VideoDevice::CreateVideoDecoderOutputView" is video_device_create_video_decoder_output_view,
        "ID3D11VideoDevice::CreateVideoProcessorInputView" is video_device_create_video_processor_input_view,
        "ID3D11VideoDevice::CreateVideoProcessorOutputView" is video_device_create_video_processor_output_view,
        "ID3D11VideoDevice::CreateVideoProcessorEnumerator" is video_device_create_video_processor_enumerator,
        "ID3D11VideoDevice::GetVideoDecoderProfileCount" is video_device_get_video_decoder_profile_count,
        "ID3D11VideoDevice::GetVideoDecoderProfile" is video_device_get_video_decoder_profile,
        "ID3D11VideoDevice::CheckVideoDecoderFormat" is video_device_check_video_decoder_format,
        "ID3D11VideoDevice::GetVideoDecoderConfigCount" is video_device_get_video_decoder_config_count,
        "ID3D11VideoDevice::GetVideoDecoderConfig" is video_device_get_video_decoder_config,
        "ID3D11VideoDevice::GetContentProtectionCaps" is video_device_get_content_protection_caps,
        "ID3D11VideoDevice::CheckCryptoKeyExchange" is video_device_check_crypto_key_exchange,
        "ID3D11VideoDevice::SetPrivateData" is video_device_set_private_data,
        "ID3D11VideoDevice::SetPrivateDataInterface" is video_device_set_private_data_interface,
    }
    VideoDevice1Table of "ID3D11VideoDevice1" {
        "ID3D11VideoDevice::CreateVideoDecoder" is video_device_create_video_decoder,
        "ID3D11VideoDevice::CreateVideoProcessor" is video_device_create_video_processor,
        "ID3D11VideoDevice::CreateAuthenticatedChannel" is video_device_create_authenticated_channel,
        "ID3D11VideoDevice::CreateCryptoSession" is video_device_create_crypto_session,
        "ID3D11VideoDevice::CreateVideoDecoderOutputView" is video_device_create_video_decoder_output_view,
        "ID3D11VideoDevice::CreateVideoProcessorInputView" is video_device_create_video_processor_input_view,
        "ID3D11VideoDevice::CreateVideoProcessorOutputView" is video_device_create_video_processor_output_view,
        "ID3D11VideoDevice::CreateVideoProcessorEnumerator" is video_device_create_video_processor_enumerator,
        "ID3D11VideoDevice::GetVideoDecoderProfileCount" is video_device_get_video_decoder_profile_count,
        "ID3D11VideoDevice::GetVideoDecoderProfile" is video_device_get_video_decoder_profile,
        "ID3D11VideoDevice::CheckVideoDecoderFormat" is video_device_check_video_decoder_format,
        "ID3D11VideoDevice::GetVideoDecoderConfigCount" is video_device_get_video_decoder_config_count,
        "ID3D11VideoDevice::GetVideoDecoderConfig" is video_device_get_video_decoder_config,
        "ID3D11VideoDevice::GetContentProtectionCaps" is video_device_get_content_protection_caps,
        "ID3D11VideoDevice::CheckCryptoKeyExchange" is video_device_check_crypto_key_exchange,
        "ID3D11VideoDevice::SetPrivateData" is video_device_set_private_data,
        "ID3D11VideoDevice::SetPrivateDataInterface" is video_device_set_private_data_interface,
        "ID3D11VideoDevice1::GetCryptoSessionPrivateDataSize" is video_device1_get_crypto_session_private_data_size,
        "ID3D11VideoDevice1::GetVideoDecoderCaps" is video_device1_get_video_decoder_caps,
        "ID3D11VideoDevice1::CheckVideoDecoderDownsampling" is video_device1_check_video_decoder_downsampling,
        "ID3D11VideoDevice1::RecommendVideoDecoderDownsampleParameters" is video_device1_recommend_video_decoder_downsample_parameters,
    }
    VideoDevice2Table of "ID3D11VideoDevice2" {
        "ID3D11VideoDevice::CreateVideoDecoder" is video_device_create_video_decoder,
        "ID3D11VideoDevice::CreateVideoProcessor" is video_device_create_video_processor,
        "ID3D11VideoDevice::CreateAuthenticatedChannel" is video_device_create_authenticated_channel,
        "ID3D11VideoDevice::CreateCryptoSession" is video_device_create_crypto_session,
        "ID3D11VideoDevice::CreateVideoDecoderOutputView" is video_device_create_video_decoder_output_view,
        "ID3D11VideoDevice::CreateVideoProcessorInputView" is video_device_create_video_processor_input_view,
        "ID3D11VideoDevice::CreateVideoProcessorOutputView" is video_device_create_video_processor_output_view,
        "ID3D11VideoDevice::CreateVideoProcessorEnumerator" is video_device_create_video_processor_enumerator,
        "ID3D11VideoDevice::GetVideoDecoderProfileCount" is video_device_get_video_decoder_profile_count,
        "ID3D11VideoDevice::GetVideoDecoderProfile" is video_device_get_video_decoder_profile,
        "ID3D11VideoDevice::CheckVideoDecoderFormat" is video_device_check_video_decoder_format,
        "ID3D11VideoDevice::GetVideoDecoderConfigCount" is video_device_get_video_decoder_config_count,
        "ID3D11VideoDevice::GetVideoDecoderConfig" is video_device_get_video_decoder_config,
        "ID3D11VideoDevice::GetContentProtectionCaps" is video_device_get_content_protection_caps,
        "ID3D11VideoDevice::CheckCryptoKeyExchange" is video_device_check_crypto_key_exchange,
        "ID3D11VideoDevice::SetPrivateData" is video_device_set_private_data,
        "ID3D11VideoDevice::SetPrivateDataInterface" is video_device_set_private_data_interface,
        "ID3D11VideoDevice1::GetCryptoSessionPrivateDataSize" is video_device1_get_crypto_session_private_data_size,
        "ID3D11VideoDevice1::GetVideoDecoderCaps" is video_device1_get_video_decoder_caps,
        "ID3D11VideoDevice1::CheckVideoDecoderDownsampling" is video_device1_check_video_decoder_downsampling,
        "ID3D11VideoDevice1::RecommendVideoDecoderDownsampleParameters" is video_device1_recommend_video_decoder_downsample_parameters,
        "ID3D11VideoDevice2::CheckFeatureSupport" is video_device2_check_feature_support,
        "ID3D11VideoDevice2::NegotiateCryptoSessionKeyExchangeMT" is video_device2_negotiate_crypto_session_key_exchange_mt,
    }
    VideoProcessorTable of "ID3D11VideoProcessor" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11VideoProcessor::GetContentDesc" is video_processor_get_content_desc,
        "ID3D11VideoProcessor::GetRateConversionCaps" is video_processor_get_rate_conversion_caps,
    }
    VideoProcessorEnumeratorTable of "ID3D11VideoProcessorEnumerator" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorContentDesc" is video_processor_enumerator_get_video_processor_content_desc,
        "ID3D11VideoProcessorEnumerator::CheckVideoProcessorFormat" is video_processor_enumerator_check_video_processor_format,
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorCaps" is video_processor_enumerator_get_video_processor_caps,
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorRateConversionCaps" is video_processor_enumerator_get_video_processor_rate_conversion_caps,
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorCustomRate" is video_processor_enumerator_get_video_processor_custom_rate,
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorFilterRange" is video_processor_enumerator_get_video_processor_filter_range,
    }
    VideoProcessorEnumerator1Table of "ID3D11VideoProcessorEnumerator1" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorContentDesc" is video_processor_enumerator_get_video_processor_content_desc,
        "ID3D11VideoProcessorEnumerator::CheckVideoProcessorFormat" is video_processor_enumerator_check_video_processor_format,
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorCaps" is video_processor_enumerator_get_video_processor_caps,
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorRateConversionCaps" is video_processor_enumerator_get_video_processor_rate_conversion_caps,
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorCustomRate" is video_processor_enumerator_get_video_processor_custom_rate,
        "ID3D11VideoProcessorEnumerator::GetVideoProcessorFilterRange" is video_processor_enumerator_get_video_processor_filter_range,
        "ID3D11VideoProcessorEnumerator1::CheckVideoProcessorFormatConversion" is video_processor_enumerator1_check_video_processor_format_conversion,
    }
    VideoProcessorInputViewTable of "ID3D11VideoProcessorInputView" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11View::GetResource" is view_get_resource,
        "ID3D11VideoProcessorInputView::GetDesc" is video_processor_input_view_get_desc,
    }
    VideoProcessorOutputViewTable of "ID3D11VideoProcessorOutputView" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11View::GetResource" is view_get_resource,
        "ID3D11VideoProcessorOutputView::GetDesc" is video_processor_output_view_get_desc,
    }
    ViewTable of "ID3D11View" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
        "ID3D11View::GetResource" is view_get_resource,
    }
    DeviceContextStateTable of "ID3DDeviceContextState" {
        "ID3D11DeviceChild::GetDevice" is device_child_get_device,
        "ID3D11DeviceChild::GetPrivateData" is device_child_get_private_data,
        "ID3D11DeviceChild::SetPrivateData" is device_child_set_private_data,
        "ID3D11DeviceChild::SetPrivateDataInterface" is device_child_set_private_data_interface,
    }
    UserDefinedAnnotationTable of "ID3DUserDefinedAnnotation" {
        "ID3DUserDefinedAnnotation::BeginEvent" is user_defined_annotation_begin_event,
        "ID3DUserDefinedAnnotation::EndEvent" is user_defined_annotation_end_event,
        "ID3DUserDefinedAnnotation::SetMarker" is user_defined_annotation_set_marker,
        "ID3DUserDefinedAnnotation::GetStatus" is user_defined_annotation_get_status,
    }
};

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
