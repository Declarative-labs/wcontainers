//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The C tables of this API's interfaces, and its library's exports.

use wcontainers_component_object_model_direct as component_object_model_direct;

use wcontainers_component_object_model_direct::{Interface, Raw, UnknownTable};

/// `IDXGIAdapter`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct AdapterTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) adapter_enum_outputs: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) adapter_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) adapter_check_interface_support:
        unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
}

// SAFETY: `AdapterTable` lays out `IDXGIAdapter` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIAdapter"
)]
unsafe impl Interface for AdapterTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIAdapter1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Adapter1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) adapter_enum_outputs: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) adapter_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) adapter_check_interface_support:
        unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub(crate) adapter1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
}

// SAFETY: `Adapter1Table` lays out `IDXGIAdapter1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIAdapter1"
)]
unsafe impl Interface for Adapter1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIAdapter2`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Adapter2Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) adapter_enum_outputs: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) adapter_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) adapter_check_interface_support:
        unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub(crate) adapter1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) adapter2_get_desc2: unsafe extern "system" fn(Raw, *mut u8) -> i32,
}

// SAFETY: `Adapter2Table` lays out `IDXGIAdapter2` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIAdapter2"
)]
unsafe impl Interface for Adapter2Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIAdapter3`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Adapter3Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) adapter_enum_outputs: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) adapter_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) adapter_check_interface_support:
        unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub(crate) adapter1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) adapter2_get_desc2: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) adapter3_register_hardware_content_protection_teardown_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) adapter3_unregister_hardware_content_protection_teardown_status:
        unsafe extern "system" fn(Raw, u32),
    pub(crate) adapter3_query_video_memory_info:
        unsafe extern "system" fn(Raw, u32, i32, *mut u8) -> i32,
    pub(crate) adapter3_set_video_memory_reservation:
        unsafe extern "system" fn(Raw, u32, i32, u64) -> i32,
    pub(crate) adapter3_register_video_memory_budget_change_notification_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) adapter3_unregister_video_memory_budget_change_notification:
        unsafe extern "system" fn(Raw, u32),
}

// SAFETY: `Adapter3Table` lays out `IDXGIAdapter3` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIAdapter3"
)]
unsafe impl Interface for Adapter3Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIAdapter4`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Adapter4Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) adapter_enum_outputs: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) adapter_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) adapter_check_interface_support:
        unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub(crate) adapter1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) adapter2_get_desc2: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) adapter3_register_hardware_content_protection_teardown_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) adapter3_unregister_hardware_content_protection_teardown_status:
        unsafe extern "system" fn(Raw, u32),
    pub(crate) adapter3_query_video_memory_info:
        unsafe extern "system" fn(Raw, u32, i32, *mut u8) -> i32,
    pub(crate) adapter3_set_video_memory_reservation:
        unsafe extern "system" fn(Raw, u32, i32, u64) -> i32,
    pub(crate) adapter3_register_video_memory_budget_change_notification_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) adapter3_unregister_video_memory_budget_change_notification:
        unsafe extern "system" fn(Raw, u32),
    pub(crate) adapter4_get_desc3: unsafe extern "system" fn(Raw, *mut u8) -> i32,
}

// SAFETY: `Adapter4Table` lays out `IDXGIAdapter4` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIAdapter4"
)]
unsafe impl Interface for Adapter4Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIDebug`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct DebugTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) debug_report_live_objects:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32) -> i32,
}

// SAFETY: `DebugTable` lays out `IDXGIDebug` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIDebug"
)]
unsafe impl Interface for DebugTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIDebug1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Debug1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) debug_report_live_objects:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32) -> i32,
    pub(crate) debug1_enable_leak_tracking_for_thread: unsafe extern "system" fn(Raw),
    pub(crate) debug1_disable_leak_tracking_for_thread: unsafe extern "system" fn(Raw),
    pub(crate) debug1_is_leak_tracking_enabled_for_thread: unsafe extern "system" fn(Raw) -> i32,
}

// SAFETY: `Debug1Table` lays out `IDXGIDebug1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIDebug1"
)]
unsafe impl Interface for Debug1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIDecodeSwapChain`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct DecodeSwapChainTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) decode_swap_chain_present_buffer:
        unsafe extern "system" fn(Raw, u32, u32, u32) -> i32,
    pub(crate) decode_swap_chain_set_source_rect: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) decode_swap_chain_set_target_rect: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) decode_swap_chain_set_dest_size: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub(crate) decode_swap_chain_get_source_rect: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) decode_swap_chain_get_target_rect: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) decode_swap_chain_get_dest_size:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) decode_swap_chain_set_color_space: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) decode_swap_chain_get_color_space: unsafe extern "system" fn(Raw) -> i32,
}

// SAFETY: `DecodeSwapChainTable` lays out `IDXGIDecodeSwapChain` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIDecodeSwapChain"
)]
unsafe impl Interface for DecodeSwapChainTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIDevice`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct DeviceTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_get_adapter: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) device_create_surface:
        unsafe extern "system" fn(Raw, *const u8, u32, u32, *const u8, *mut Raw) -> i32,
    pub(crate) device_query_resource_residency:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, u32) -> i32,
    pub(crate) device_set_gpu_thread_priority: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) device_get_gpu_thread_priority: unsafe extern "system" fn(Raw, *mut u8) -> i32,
}

// SAFETY: `DeviceTable` lays out `IDXGIDevice` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIDevice"
)]
unsafe impl Interface for DeviceTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIDevice1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Device1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_get_adapter: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) device_create_surface:
        unsafe extern "system" fn(Raw, *const u8, u32, u32, *const u8, *mut Raw) -> i32,
    pub(crate) device_query_resource_residency:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, u32) -> i32,
    pub(crate) device_set_gpu_thread_priority: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) device_get_gpu_thread_priority: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) device1_set_maximum_frame_latency: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) device1_get_maximum_frame_latency: unsafe extern "system" fn(Raw, *mut u8) -> i32,
}

// SAFETY: `Device1Table` lays out `IDXGIDevice1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIDevice1"
)]
unsafe impl Interface for Device1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIDevice2`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Device2Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_get_adapter: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) device_create_surface:
        unsafe extern "system" fn(Raw, *const u8, u32, u32, *const u8, *mut Raw) -> i32,
    pub(crate) device_query_resource_residency:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, u32) -> i32,
    pub(crate) device_set_gpu_thread_priority: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) device_get_gpu_thread_priority: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) device1_set_maximum_frame_latency: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) device1_get_maximum_frame_latency: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) device2_offer_resources: unsafe extern "system" fn(Raw, u32, *const Raw, i32) -> i32,
    pub(crate) device2_reclaim_resources:
        unsafe extern "system" fn(Raw, u32, *const Raw, *mut u8) -> i32,
    pub(crate) device2_enqueue_set_event: unsafe extern "system" fn(Raw, usize) -> i32,
}

// SAFETY: `Device2Table` lays out `IDXGIDevice2` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIDevice2"
)]
unsafe impl Interface for Device2Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIDevice3`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Device3Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_get_adapter: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) device_create_surface:
        unsafe extern "system" fn(Raw, *const u8, u32, u32, *const u8, *mut Raw) -> i32,
    pub(crate) device_query_resource_residency:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, u32) -> i32,
    pub(crate) device_set_gpu_thread_priority: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) device_get_gpu_thread_priority: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) device1_set_maximum_frame_latency: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) device1_get_maximum_frame_latency: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) device2_offer_resources: unsafe extern "system" fn(Raw, u32, *const Raw, i32) -> i32,
    pub(crate) device2_reclaim_resources:
        unsafe extern "system" fn(Raw, u32, *const Raw, *mut u8) -> i32,
    pub(crate) device2_enqueue_set_event: unsafe extern "system" fn(Raw, usize) -> i32,
    pub(crate) device3_trim: unsafe extern "system" fn(Raw),
}

// SAFETY: `Device3Table` lays out `IDXGIDevice3` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIDevice3"
)]
unsafe impl Interface for Device3Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIDevice4`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct Device4Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_get_adapter: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub device_create_surface:
        unsafe extern "system" fn(Raw, *const u8, u32, u32, *const u8, *mut Raw) -> i32,
    pub device_query_resource_residency:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, u32) -> i32,
    pub device_set_gpu_thread_priority: unsafe extern "system" fn(Raw, i32) -> i32,
    pub device_get_gpu_thread_priority: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub device1_set_maximum_frame_latency: unsafe extern "system" fn(Raw, u32) -> i32,
    pub device1_get_maximum_frame_latency: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub device2_offer_resources: unsafe extern "system" fn(Raw, u32, *const Raw, i32) -> i32,
    pub device2_reclaim_resources: unsafe extern "system" fn(Raw, u32, *const Raw, *mut u8) -> i32,
    pub device2_enqueue_set_event: unsafe extern "system" fn(Raw, usize) -> i32,
    pub device3_trim: unsafe extern "system" fn(Raw),
    pub device4_offer_resources1: unsafe extern "system" fn(Raw, u32, *const Raw, i32, u32) -> i32,
    pub device4_reclaim_resources1: unsafe extern "system" fn(Raw, u32, *const Raw, *mut u8) -> i32,
}

// SAFETY: `Device4Table` lays out `IDXGIDevice4` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIDevice4"
)]
unsafe impl Interface for Device4Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIDeviceSubObject`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct DeviceSubObjectTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_sub_object_get_device:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
}

// SAFETY: `DeviceSubObjectTable` lays out `IDXGIDeviceSubObject` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIDeviceSubObject"
)]
unsafe impl Interface for DeviceSubObjectTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIDisplayControl`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct DisplayControlTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) display_control_is_stereo_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) display_control_set_stereo_enabled: unsafe extern "system" fn(Raw, i32),
}

// SAFETY: `DisplayControlTable` lays out `IDXGIDisplayControl` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIDisplayControl"
)]
unsafe impl Interface for DisplayControlTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIFactory`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct FactoryTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub(crate) factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) factory_create_swap_chain:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_create_software_adapter:
        unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
}

// SAFETY: `FactoryTable` lays out `IDXGIFactory` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIFactory"
)]
unsafe impl Interface for FactoryTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIFactory1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Factory1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub(crate) factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) factory_create_swap_chain:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_create_software_adapter:
        unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
    pub(crate) factory1_enum_adapters1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) factory1_is_current: unsafe extern "system" fn(Raw) -> i32,
}

// SAFETY: `Factory1Table` lays out `IDXGIFactory1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIFactory1"
)]
unsafe impl Interface for Factory1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIFactory2`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Factory2Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub(crate) factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) factory_create_swap_chain:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_create_software_adapter:
        unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
    pub(crate) factory1_enum_adapters1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) factory1_is_current: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) factory2_is_windowed_stereo_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) factory2_create_swap_chain_for_hwnd:
        unsafe extern "system" fn(Raw, Raw, usize, *const u8, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory2_create_swap_chain_for_core_window:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory2_get_shared_resource_adapter_luid:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_register_stereo_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub(crate) factory2_register_stereo_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_unregister_stereo_status: unsafe extern "system" fn(Raw, u32),
    pub(crate) factory2_register_occlusion_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub(crate) factory2_register_occlusion_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_unregister_occlusion_status: unsafe extern "system" fn(Raw, u32),
    pub(crate) factory2_create_swap_chain_for_composition:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
}

// SAFETY: `Factory2Table` lays out `IDXGIFactory2` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIFactory2"
)]
unsafe impl Interface for Factory2Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIFactory3`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Factory3Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub(crate) factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) factory_create_swap_chain:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_create_software_adapter:
        unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
    pub(crate) factory1_enum_adapters1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) factory1_is_current: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) factory2_is_windowed_stereo_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) factory2_create_swap_chain_for_hwnd:
        unsafe extern "system" fn(Raw, Raw, usize, *const u8, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory2_create_swap_chain_for_core_window:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory2_get_shared_resource_adapter_luid:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_register_stereo_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub(crate) factory2_register_stereo_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_unregister_stereo_status: unsafe extern "system" fn(Raw, u32),
    pub(crate) factory2_register_occlusion_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub(crate) factory2_register_occlusion_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_unregister_occlusion_status: unsafe extern "system" fn(Raw, u32),
    pub(crate) factory2_create_swap_chain_for_composition:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory3_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
}

// SAFETY: `Factory3Table` lays out `IDXGIFactory3` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIFactory3"
)]
unsafe impl Interface for Factory3Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIFactory4`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Factory4Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub(crate) factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) factory_create_swap_chain:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_create_software_adapter:
        unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
    pub(crate) factory1_enum_adapters1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) factory1_is_current: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) factory2_is_windowed_stereo_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) factory2_create_swap_chain_for_hwnd:
        unsafe extern "system" fn(Raw, Raw, usize, *const u8, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory2_create_swap_chain_for_core_window:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory2_get_shared_resource_adapter_luid:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_register_stereo_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub(crate) factory2_register_stereo_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_unregister_stereo_status: unsafe extern "system" fn(Raw, u32),
    pub(crate) factory2_register_occlusion_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub(crate) factory2_register_occlusion_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_unregister_occlusion_status: unsafe extern "system" fn(Raw, u32),
    pub(crate) factory2_create_swap_chain_for_composition:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory3_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) factory4_enum_adapter_by_luid:
        unsafe extern "system" fn(Raw, u64, *mut u8, *mut u8) -> i32,
    pub(crate) factory4_enum_warp_adapter:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
}

// SAFETY: `Factory4Table` lays out `IDXGIFactory4` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIFactory4"
)]
unsafe impl Interface for Factory4Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIFactory5`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Factory5Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub(crate) factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) factory_create_swap_chain:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_create_software_adapter:
        unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
    pub(crate) factory1_enum_adapters1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) factory1_is_current: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) factory2_is_windowed_stereo_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) factory2_create_swap_chain_for_hwnd:
        unsafe extern "system" fn(Raw, Raw, usize, *const u8, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory2_create_swap_chain_for_core_window:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory2_get_shared_resource_adapter_luid:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_register_stereo_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub(crate) factory2_register_stereo_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_unregister_stereo_status: unsafe extern "system" fn(Raw, u32),
    pub(crate) factory2_register_occlusion_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub(crate) factory2_register_occlusion_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_unregister_occlusion_status: unsafe extern "system" fn(Raw, u32),
    pub(crate) factory2_create_swap_chain_for_composition:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory3_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) factory4_enum_adapter_by_luid:
        unsafe extern "system" fn(Raw, u64, *mut u8, *mut u8) -> i32,
    pub(crate) factory4_enum_warp_adapter:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory5_check_feature_support:
        unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
}

// SAFETY: `Factory5Table` lays out `IDXGIFactory5` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIFactory5"
)]
unsafe impl Interface for Factory5Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIFactory6`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Factory6Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub(crate) factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) factory_create_swap_chain:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_create_software_adapter:
        unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
    pub(crate) factory1_enum_adapters1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) factory1_is_current: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) factory2_is_windowed_stereo_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) factory2_create_swap_chain_for_hwnd:
        unsafe extern "system" fn(Raw, Raw, usize, *const u8, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory2_create_swap_chain_for_core_window:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory2_get_shared_resource_adapter_luid:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_register_stereo_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub(crate) factory2_register_stereo_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_unregister_stereo_status: unsafe extern "system" fn(Raw, u32),
    pub(crate) factory2_register_occlusion_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub(crate) factory2_register_occlusion_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_unregister_occlusion_status: unsafe extern "system" fn(Raw, u32),
    pub(crate) factory2_create_swap_chain_for_composition:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory3_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) factory4_enum_adapter_by_luid:
        unsafe extern "system" fn(Raw, u64, *mut u8, *mut u8) -> i32,
    pub(crate) factory4_enum_warp_adapter:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory5_check_feature_support:
        unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub(crate) factory6_enum_adapter_by_gpu_preference:
        unsafe extern "system" fn(Raw, u32, i32, *const u8, *mut Raw) -> i32,
}

// SAFETY: `Factory6Table` lays out `IDXGIFactory6` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIFactory6"
)]
unsafe impl Interface for Factory6Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIFactory7`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Factory7Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub(crate) factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) factory_create_swap_chain:
        unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory_create_software_adapter:
        unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
    pub(crate) factory1_enum_adapters1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub(crate) factory1_is_current: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) factory2_is_windowed_stereo_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) factory2_create_swap_chain_for_hwnd:
        unsafe extern "system" fn(Raw, Raw, usize, *const u8, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory2_create_swap_chain_for_core_window:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory2_get_shared_resource_adapter_luid:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_register_stereo_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub(crate) factory2_register_stereo_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_unregister_stereo_status: unsafe extern "system" fn(Raw, u32),
    pub(crate) factory2_register_occlusion_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub(crate) factory2_register_occlusion_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory2_unregister_occlusion_status: unsafe extern "system" fn(Raw, u32),
    pub(crate) factory2_create_swap_chain_for_composition:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory3_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) factory4_enum_adapter_by_luid:
        unsafe extern "system" fn(Raw, u64, *mut u8, *mut u8) -> i32,
    pub(crate) factory4_enum_warp_adapter:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) factory5_check_feature_support:
        unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub(crate) factory6_enum_adapter_by_gpu_preference:
        unsafe extern "system" fn(Raw, u32, i32, *const u8, *mut Raw) -> i32,
    pub(crate) factory7_register_adapters_changed_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub(crate) factory7_unregister_adapters_changed_event:
        unsafe extern "system" fn(Raw, u32) -> i32,
}

// SAFETY: `Factory7Table` lays out `IDXGIFactory7` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIFactory7"
)]
unsafe impl Interface for Factory7Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIFactoryMedia`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct FactoryMediaTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) factory_media_create_swap_chain_for_composition_surface_handle:
        unsafe extern "system" fn(Raw, Raw, usize, *const u8, Raw, *mut Raw) -> i32,
    pub(crate) factory_media_create_decode_swap_chain_for_composition_surface_handle:
        unsafe extern "system" fn(Raw, Raw, usize, *const u8, Raw, Raw, *mut Raw) -> i32,
}

// SAFETY: `FactoryMediaTable` lays out `IDXGIFactoryMedia` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIFactoryMedia"
)]
unsafe impl Interface for FactoryMediaTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIInfoQueue`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct InfoQueueTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) info_queue_set_message_count_limit:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, u64) -> i32,
    pub(crate) info_queue_clear_stored_messages:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi),
    pub(crate) info_queue_get_message: unsafe extern "system" fn(
        Raw,
        component_object_model_direct::GuidAbi,
        u64,
        *mut u8,
        *mut u8,
    ) -> i32,
    pub(crate) info_queue_get_num_stored_messages_allowed_by_retrieval_filters:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u64,
    pub(crate) info_queue_get_num_stored_messages:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u64,
    pub(crate) info_queue_get_num_messages_discarded_by_message_count_limit:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u64,
    pub(crate) info_queue_get_message_count_limit:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u64,
    pub(crate) info_queue_get_num_messages_allowed_by_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u64,
    pub(crate) info_queue_get_num_messages_denied_by_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u64,
    pub(crate) info_queue_add_storage_filter_entries:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, *mut u8) -> i32,
    pub(crate) info_queue_get_storage_filter: unsafe extern "system" fn(
        Raw,
        component_object_model_direct::GuidAbi,
        *mut u8,
        *mut u8,
    ) -> i32,
    pub(crate) info_queue_clear_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi),
    pub(crate) info_queue_push_empty_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> i32,
    pub(crate) info_queue_push_deny_all_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> i32,
    pub(crate) info_queue_push_copy_of_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> i32,
    pub(crate) info_queue_push_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, *mut u8) -> i32,
    pub(crate) info_queue_pop_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi),
    pub(crate) info_queue_get_storage_filter_stack_size:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u32,
    pub(crate) info_queue_add_retrieval_filter_entries:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, *mut u8) -> i32,
    pub(crate) info_queue_get_retrieval_filter: unsafe extern "system" fn(
        Raw,
        component_object_model_direct::GuidAbi,
        *mut u8,
        *mut u8,
    ) -> i32,
    pub(crate) info_queue_clear_retrieval_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi),
    pub(crate) info_queue_push_empty_retrieval_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> i32,
    pub(crate) info_queue_push_deny_all_retrieval_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> i32,
    pub(crate) info_queue_push_copy_of_retrieval_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> i32,
    pub(crate) info_queue_push_retrieval_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, *mut u8) -> i32,
    pub(crate) info_queue_pop_retrieval_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi),
    pub(crate) info_queue_get_retrieval_filter_stack_size:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u32,
    pub(crate) info_queue_add_message: unsafe extern "system" fn(
        Raw,
        component_object_model_direct::GuidAbi,
        i32,
        i32,
        i32,
        *const u8,
    ) -> i32,
    pub(crate) info_queue_add_application_message:
        unsafe extern "system" fn(Raw, i32, *const u8) -> i32,
    pub(crate) info_queue_set_break_on_category:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32, i32) -> i32,
    pub(crate) info_queue_set_break_on_severity:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32, i32) -> i32,
    pub(crate) info_queue_set_break_on_id:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32, i32) -> i32,
    pub(crate) info_queue_get_break_on_category:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32) -> i32,
    pub(crate) info_queue_get_break_on_severity:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32) -> i32,
    pub(crate) info_queue_get_break_on_id:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32) -> i32,
    pub(crate) info_queue_set_mute_debug_output:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32),
    pub(crate) info_queue_get_mute_debug_output:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> i32,
}

// SAFETY: `InfoQueueTable` lays out `IDXGIInfoQueue` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIInfoQueue"
)]
unsafe impl Interface for InfoQueueTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIKeyedMutex`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct KeyedMutexTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_sub_object_get_device:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) keyed_mutex_acquire_sync: unsafe extern "system" fn(Raw, u64, u32) -> i32,
    pub(crate) keyed_mutex_release_sync: unsafe extern "system" fn(Raw, u64) -> i32,
}

// SAFETY: `KeyedMutexTable` lays out `IDXGIKeyedMutex` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIKeyedMutex"
)]
unsafe impl Interface for KeyedMutexTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIObject`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct ObjectTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
}

// SAFETY: `ObjectTable` lays out `IDXGIObject` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIObject"
)]
unsafe impl Interface for ObjectTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIOutput`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct OutputTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) output_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_get_display_mode_list:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub(crate) output_find_closest_matching_mode:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub(crate) output_wait_for_v_blank: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) output_take_ownership: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub(crate) output_release_ownership: unsafe extern "system" fn(Raw),
    pub(crate) output_get_gamma_control_capabilities:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_set_gamma_control: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) output_get_gamma_control: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_set_display_surface: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output_get_display_surface_data: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
}

// SAFETY: `OutputTable` lays out `IDXGIOutput` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIOutput"
)]
unsafe impl Interface for OutputTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIOutput1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Output1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) output_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_get_display_mode_list:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub(crate) output_find_closest_matching_mode:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub(crate) output_wait_for_v_blank: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) output_take_ownership: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub(crate) output_release_ownership: unsafe extern "system" fn(Raw),
    pub(crate) output_get_gamma_control_capabilities:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_set_gamma_control: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) output_get_gamma_control: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_set_display_surface: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output_get_display_surface_data: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output1_get_display_mode_list1:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub(crate) output1_find_closest_matching_mode1:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub(crate) output1_get_display_surface_data1: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output1_duplicate_output: unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32,
}

// SAFETY: `Output1Table` lays out `IDXGIOutput1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIOutput1"
)]
unsafe impl Interface for Output1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIOutput2`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Output2Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) output_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_get_display_mode_list:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub(crate) output_find_closest_matching_mode:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub(crate) output_wait_for_v_blank: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) output_take_ownership: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub(crate) output_release_ownership: unsafe extern "system" fn(Raw),
    pub(crate) output_get_gamma_control_capabilities:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_set_gamma_control: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) output_get_gamma_control: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_set_display_surface: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output_get_display_surface_data: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output1_get_display_mode_list1:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub(crate) output1_find_closest_matching_mode1:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub(crate) output1_get_display_surface_data1: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output1_duplicate_output: unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32,
    pub(crate) output2_supports_overlays: unsafe extern "system" fn(Raw) -> i32,
}

// SAFETY: `Output2Table` lays out `IDXGIOutput2` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIOutput2"
)]
unsafe impl Interface for Output2Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIOutput3`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Output3Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) output_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_get_display_mode_list:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub(crate) output_find_closest_matching_mode:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub(crate) output_wait_for_v_blank: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) output_take_ownership: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub(crate) output_release_ownership: unsafe extern "system" fn(Raw),
    pub(crate) output_get_gamma_control_capabilities:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_set_gamma_control: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) output_get_gamma_control: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_set_display_surface: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output_get_display_surface_data: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output1_get_display_mode_list1:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub(crate) output1_find_closest_matching_mode1:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub(crate) output1_get_display_surface_data1: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output1_duplicate_output: unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32,
    pub(crate) output2_supports_overlays: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) output3_check_overlay_support:
        unsafe extern "system" fn(Raw, i32, Raw, *mut u8) -> i32,
}

// SAFETY: `Output3Table` lays out `IDXGIOutput3` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIOutput3"
)]
unsafe impl Interface for Output3Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIOutput4`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Output4Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) output_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_get_display_mode_list:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub(crate) output_find_closest_matching_mode:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub(crate) output_wait_for_v_blank: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) output_take_ownership: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub(crate) output_release_ownership: unsafe extern "system" fn(Raw),
    pub(crate) output_get_gamma_control_capabilities:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_set_gamma_control: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) output_get_gamma_control: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_set_display_surface: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output_get_display_surface_data: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output1_get_display_mode_list1:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub(crate) output1_find_closest_matching_mode1:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub(crate) output1_get_display_surface_data1: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output1_duplicate_output: unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32,
    pub(crate) output2_supports_overlays: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) output3_check_overlay_support:
        unsafe extern "system" fn(Raw, i32, Raw, *mut u8) -> i32,
    pub(crate) output4_check_overlay_color_space_support:
        unsafe extern "system" fn(Raw, i32, i32, Raw, *mut u8) -> i32,
}

// SAFETY: `Output4Table` lays out `IDXGIOutput4` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIOutput4"
)]
unsafe impl Interface for Output4Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIOutput5`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Output5Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) output_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_get_display_mode_list:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub(crate) output_find_closest_matching_mode:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub(crate) output_wait_for_v_blank: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) output_take_ownership: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub(crate) output_release_ownership: unsafe extern "system" fn(Raw),
    pub(crate) output_get_gamma_control_capabilities:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_set_gamma_control: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) output_get_gamma_control: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_set_display_surface: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output_get_display_surface_data: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output1_get_display_mode_list1:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub(crate) output1_find_closest_matching_mode1:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub(crate) output1_get_display_surface_data1: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output1_duplicate_output: unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32,
    pub(crate) output2_supports_overlays: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) output3_check_overlay_support:
        unsafe extern "system" fn(Raw, i32, Raw, *mut u8) -> i32,
    pub(crate) output4_check_overlay_color_space_support:
        unsafe extern "system" fn(Raw, i32, i32, Raw, *mut u8) -> i32,
    pub(crate) output5_duplicate_output1:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *const u8, *mut Raw) -> i32,
}

// SAFETY: `Output5Table` lays out `IDXGIOutput5` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIOutput5"
)]
unsafe impl Interface for Output5Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIOutput6`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Output6Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) output_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_get_display_mode_list:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub(crate) output_find_closest_matching_mode:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub(crate) output_wait_for_v_blank: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) output_take_ownership: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub(crate) output_release_ownership: unsafe extern "system" fn(Raw),
    pub(crate) output_get_gamma_control_capabilities:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_set_gamma_control: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) output_get_gamma_control: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_set_display_surface: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output_get_display_surface_data: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output1_get_display_mode_list1:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub(crate) output1_find_closest_matching_mode1:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub(crate) output1_get_display_surface_data1: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub(crate) output1_duplicate_output: unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32,
    pub(crate) output2_supports_overlays: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) output3_check_overlay_support:
        unsafe extern "system" fn(Raw, i32, Raw, *mut u8) -> i32,
    pub(crate) output4_check_overlay_color_space_support:
        unsafe extern "system" fn(Raw, i32, i32, Raw, *mut u8) -> i32,
    pub(crate) output5_duplicate_output1:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *const u8, *mut Raw) -> i32,
    pub(crate) output6_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output6_check_hardware_composition_support:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
}

// SAFETY: `Output6Table` lays out `IDXGIOutput6` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIOutput6"
)]
unsafe impl Interface for Output6Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIOutputDuplication`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct OutputDuplicationTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) output_duplication_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) output_duplication_acquire_next_frame:
        unsafe extern "system" fn(Raw, u32, *mut u8, *mut Raw) -> i32,
    pub(crate) output_duplication_get_frame_dirty_rects:
        unsafe extern "system" fn(Raw, u32, *mut u8, *mut u8) -> i32,
    pub(crate) output_duplication_get_frame_move_rects:
        unsafe extern "system" fn(Raw, u32, *mut u8, *mut u8) -> i32,
    pub(crate) output_duplication_get_frame_pointer_shape:
        unsafe extern "system" fn(Raw, u32, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) output_duplication_map_desktop_surface:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) output_duplication_un_map_desktop_surface: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) output_duplication_release_frame: unsafe extern "system" fn(Raw) -> i32,
}

// SAFETY: `OutputDuplicationTable` lays out `IDXGIOutputDuplication` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIOutputDuplication"
)]
unsafe impl Interface for OutputDuplicationTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIResource`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct ResourceTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_sub_object_get_device:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) resource_get_shared_handle: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) resource_get_usage: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) resource_get_eviction_priority: unsafe extern "system" fn(Raw, *mut u8) -> i32,
}

// SAFETY: `ResourceTable` lays out `IDXGIResource` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIResource"
)]
unsafe impl Interface for ResourceTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGIResource1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct Resource1Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_sub_object_get_device: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub resource_get_shared_handle: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub resource_get_usage: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub resource_set_eviction_priority: unsafe extern "system" fn(Raw, u32) -> i32,
    pub resource_get_eviction_priority: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub resource1_create_subresource_surface: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub resource1_create_shared_handle:
        unsafe extern "system" fn(Raw, *mut u8, u32, *const u8, *mut u8) -> i32,
}

// SAFETY: `Resource1Table` lays out `IDXGIResource1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGIResource1"
)]
unsafe impl Interface for Resource1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGISurface`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct SurfaceTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_sub_object_get_device:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) surface_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) surface_map: unsafe extern "system" fn(Raw, *mut u8, u32) -> i32,
    pub(crate) surface_unmap: unsafe extern "system" fn(Raw) -> i32,
}

// SAFETY: `SurfaceTable` lays out `IDXGISurface` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGISurface"
)]
unsafe impl Interface for SurfaceTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGISurface1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct Surface1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_sub_object_get_device:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) surface_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) surface_map: unsafe extern "system" fn(Raw, *mut u8, u32) -> i32,
    pub(crate) surface_unmap: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) surface1_get_dc: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub(crate) surface1_release_dc: unsafe extern "system" fn(Raw, *const u8) -> i32,
}

// SAFETY: `Surface1Table` lays out `IDXGISurface1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGISurface1"
)]
unsafe impl Interface for Surface1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGISurface2`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct Surface2Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_sub_object_get_device: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub surface_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub surface_map: unsafe extern "system" fn(Raw, *mut u8, u32) -> i32,
    pub surface_unmap: unsafe extern "system" fn(Raw) -> i32,
    pub surface1_get_dc: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub surface1_release_dc: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub surface2_get_resource: unsafe extern "system" fn(Raw, *const u8, *mut Raw, *mut u8) -> i32,
}

// SAFETY: `Surface2Table` lays out `IDXGISurface2` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGISurface2"
)]
unsafe impl Interface for Surface2Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGISwapChain`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct SwapChainTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_sub_object_get_device:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) swap_chain_present: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub(crate) swap_chain_get_buffer:
        unsafe extern "system" fn(Raw, u32, *const u8, *mut Raw) -> i32,
    pub(crate) swap_chain_set_fullscreen_state: unsafe extern "system" fn(Raw, i32, Raw) -> i32,
    pub(crate) swap_chain_get_fullscreen_state:
        unsafe extern "system" fn(Raw, *mut u8, *mut Raw) -> i32,
    pub(crate) swap_chain_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain_resize_buffers:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32) -> i32,
    pub(crate) swap_chain_resize_target: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) swap_chain_get_containing_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) swap_chain_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain_get_last_present_count: unsafe extern "system" fn(Raw, *mut u8) -> i32,
}

// SAFETY: `SwapChainTable` lays out `IDXGISwapChain` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGISwapChain"
)]
unsafe impl Interface for SwapChainTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGISwapChain1`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct SwapChain1Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_sub_object_get_device:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) swap_chain_present: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub(crate) swap_chain_get_buffer:
        unsafe extern "system" fn(Raw, u32, *const u8, *mut Raw) -> i32,
    pub(crate) swap_chain_set_fullscreen_state: unsafe extern "system" fn(Raw, i32, Raw) -> i32,
    pub(crate) swap_chain_get_fullscreen_state:
        unsafe extern "system" fn(Raw, *mut u8, *mut Raw) -> i32,
    pub(crate) swap_chain_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain_resize_buffers:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32) -> i32,
    pub(crate) swap_chain_resize_target: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) swap_chain_get_containing_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) swap_chain_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain_get_last_present_count: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_fullscreen_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_hwnd: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_core_window:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) swap_chain1_present1: unsafe extern "system" fn(Raw, u32, u32, *mut u8) -> i32,
    pub(crate) swap_chain1_is_temporary_mono_supported: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) swap_chain1_get_restrict_to_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) swap_chain1_set_background_color: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) swap_chain1_get_background_color: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_set_rotation: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) swap_chain1_get_rotation: unsafe extern "system" fn(Raw, *mut u8) -> i32,
}

// SAFETY: `SwapChain1Table` lays out `IDXGISwapChain1` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGISwapChain1"
)]
unsafe impl Interface for SwapChain1Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGISwapChain2`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct SwapChain2Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_sub_object_get_device:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) swap_chain_present: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub(crate) swap_chain_get_buffer:
        unsafe extern "system" fn(Raw, u32, *const u8, *mut Raw) -> i32,
    pub(crate) swap_chain_set_fullscreen_state: unsafe extern "system" fn(Raw, i32, Raw) -> i32,
    pub(crate) swap_chain_get_fullscreen_state:
        unsafe extern "system" fn(Raw, *mut u8, *mut Raw) -> i32,
    pub(crate) swap_chain_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain_resize_buffers:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32) -> i32,
    pub(crate) swap_chain_resize_target: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) swap_chain_get_containing_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) swap_chain_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain_get_last_present_count: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_fullscreen_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_hwnd: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_core_window:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) swap_chain1_present1: unsafe extern "system" fn(Raw, u32, u32, *mut u8) -> i32,
    pub(crate) swap_chain1_is_temporary_mono_supported: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) swap_chain1_get_restrict_to_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) swap_chain1_set_background_color: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) swap_chain1_get_background_color: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_set_rotation: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) swap_chain1_get_rotation: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain2_set_source_size: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub(crate) swap_chain2_get_source_size: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) swap_chain2_set_maximum_frame_latency: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) swap_chain2_get_maximum_frame_latency:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain2_get_frame_latency_waitable_object:
        unsafe extern "system" fn(Raw) -> usize,
    pub(crate) swap_chain2_set_matrix_transform: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) swap_chain2_get_matrix_transform: unsafe extern "system" fn(Raw, *mut u8) -> i32,
}

// SAFETY: `SwapChain2Table` lays out `IDXGISwapChain2` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGISwapChain2"
)]
unsafe impl Interface for SwapChain2Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGISwapChain3`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct SwapChain3Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_sub_object_get_device:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) swap_chain_present: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub(crate) swap_chain_get_buffer:
        unsafe extern "system" fn(Raw, u32, *const u8, *mut Raw) -> i32,
    pub(crate) swap_chain_set_fullscreen_state: unsafe extern "system" fn(Raw, i32, Raw) -> i32,
    pub(crate) swap_chain_get_fullscreen_state:
        unsafe extern "system" fn(Raw, *mut u8, *mut Raw) -> i32,
    pub(crate) swap_chain_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain_resize_buffers:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32) -> i32,
    pub(crate) swap_chain_resize_target: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) swap_chain_get_containing_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) swap_chain_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain_get_last_present_count: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_fullscreen_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_hwnd: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_core_window:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) swap_chain1_present1: unsafe extern "system" fn(Raw, u32, u32, *mut u8) -> i32,
    pub(crate) swap_chain1_is_temporary_mono_supported: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) swap_chain1_get_restrict_to_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) swap_chain1_set_background_color: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) swap_chain1_get_background_color: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_set_rotation: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) swap_chain1_get_rotation: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain2_set_source_size: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub(crate) swap_chain2_get_source_size: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) swap_chain2_set_maximum_frame_latency: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) swap_chain2_get_maximum_frame_latency:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain2_get_frame_latency_waitable_object:
        unsafe extern "system" fn(Raw) -> usize,
    pub(crate) swap_chain2_set_matrix_transform: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) swap_chain2_get_matrix_transform: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain3_get_current_back_buffer_index: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) swap_chain3_check_color_space_support:
        unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub(crate) swap_chain3_set_color_space1: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) swap_chain3_resize_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32, *mut u8, *mut u8) -> i32,
}

// SAFETY: `SwapChain3Table` lays out `IDXGISwapChain3` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGISwapChain3"
)]
unsafe impl Interface for SwapChain3Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGISwapChain4`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct SwapChain4Table {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_sub_object_get_device:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) swap_chain_present: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub(crate) swap_chain_get_buffer:
        unsafe extern "system" fn(Raw, u32, *const u8, *mut Raw) -> i32,
    pub(crate) swap_chain_set_fullscreen_state: unsafe extern "system" fn(Raw, i32, Raw) -> i32,
    pub(crate) swap_chain_get_fullscreen_state:
        unsafe extern "system" fn(Raw, *mut u8, *mut Raw) -> i32,
    pub(crate) swap_chain_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain_resize_buffers:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32) -> i32,
    pub(crate) swap_chain_resize_target: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) swap_chain_get_containing_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) swap_chain_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain_get_last_present_count: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_fullscreen_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_hwnd: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_get_core_window:
        unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub(crate) swap_chain1_present1: unsafe extern "system" fn(Raw, u32, u32, *mut u8) -> i32,
    pub(crate) swap_chain1_is_temporary_mono_supported: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) swap_chain1_get_restrict_to_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub(crate) swap_chain1_set_background_color: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) swap_chain1_get_background_color: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain1_set_rotation: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) swap_chain1_get_rotation: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain2_set_source_size: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub(crate) swap_chain2_get_source_size: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) swap_chain2_set_maximum_frame_latency: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) swap_chain2_get_maximum_frame_latency:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain2_get_frame_latency_waitable_object:
        unsafe extern "system" fn(Raw) -> usize,
    pub(crate) swap_chain2_set_matrix_transform: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) swap_chain2_get_matrix_transform: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain3_get_current_back_buffer_index: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) swap_chain3_check_color_space_support:
        unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub(crate) swap_chain3_set_color_space1: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) swap_chain3_resize_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32, *mut u8, *mut u8) -> i32,
    pub(crate) swap_chain4_set_hdr_meta_data:
        unsafe extern "system" fn(Raw, i32, u32, *const u8) -> i32,
}

// SAFETY: `SwapChain4Table` lays out `IDXGISwapChain4` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGISwapChain4"
)]
unsafe impl Interface for SwapChain4Table {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGISwapChainMedia`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct SwapChainMediaTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) swap_chain_media_get_frame_statistics_media:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) swap_chain_media_set_present_duration: unsafe extern "system" fn(Raw, u32) -> i32,
    pub(crate) swap_chain_media_check_present_duration_support:
        unsafe extern "system" fn(Raw, u32, *mut u8, *mut u8) -> i32,
}

// SAFETY: `SwapChainMediaTable` lays out `IDXGISwapChainMedia` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGISwapChainMedia"
)]
unsafe impl Interface for SwapChainMediaTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `IDXGraphicsAnalysis`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct GraphicsAnalysisTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) graphics_analysis_begin_capture: unsafe extern "system" fn(Raw),
    pub(crate) graphics_analysis_end_capture: unsafe extern "system" fn(Raw),
}

// SAFETY: `GraphicsAnalysisTable` lays out `IDXGraphicsAnalysis` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of IDXGraphicsAnalysis"
)]
unsafe impl Interface for GraphicsAnalysisTable {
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
    AdapterTable of "IDXGIAdapter" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIAdapter::EnumOutputs" is adapter_enum_outputs,
        "IDXGIAdapter::GetDesc" is adapter_get_desc,
        "IDXGIAdapter::CheckInterfaceSupport" is adapter_check_interface_support,
    }
    Adapter1Table of "IDXGIAdapter1" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIAdapter::EnumOutputs" is adapter_enum_outputs,
        "IDXGIAdapter::GetDesc" is adapter_get_desc,
        "IDXGIAdapter::CheckInterfaceSupport" is adapter_check_interface_support,
        "IDXGIAdapter1::GetDesc1" is adapter1_get_desc1,
    }
    Adapter2Table of "IDXGIAdapter2" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIAdapter::EnumOutputs" is adapter_enum_outputs,
        "IDXGIAdapter::GetDesc" is adapter_get_desc,
        "IDXGIAdapter::CheckInterfaceSupport" is adapter_check_interface_support,
        "IDXGIAdapter1::GetDesc1" is adapter1_get_desc1,
        "IDXGIAdapter2::GetDesc2" is adapter2_get_desc2,
    }
    Adapter3Table of "IDXGIAdapter3" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIAdapter::EnumOutputs" is adapter_enum_outputs,
        "IDXGIAdapter::GetDesc" is adapter_get_desc,
        "IDXGIAdapter::CheckInterfaceSupport" is adapter_check_interface_support,
        "IDXGIAdapter1::GetDesc1" is adapter1_get_desc1,
        "IDXGIAdapter2::GetDesc2" is adapter2_get_desc2,
        "IDXGIAdapter3::RegisterHardwareContentProtectionTeardownStatusEvent" is adapter3_register_hardware_content_protection_teardown_status_event,
        "IDXGIAdapter3::UnregisterHardwareContentProtectionTeardownStatus" is adapter3_unregister_hardware_content_protection_teardown_status,
        "IDXGIAdapter3::QueryVideoMemoryInfo" is adapter3_query_video_memory_info,
        "IDXGIAdapter3::SetVideoMemoryReservation" is adapter3_set_video_memory_reservation,
        "IDXGIAdapter3::RegisterVideoMemoryBudgetChangeNotificationEvent" is adapter3_register_video_memory_budget_change_notification_event,
        "IDXGIAdapter3::UnregisterVideoMemoryBudgetChangeNotification" is adapter3_unregister_video_memory_budget_change_notification,
    }
    Adapter4Table of "IDXGIAdapter4" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIAdapter::EnumOutputs" is adapter_enum_outputs,
        "IDXGIAdapter::GetDesc" is adapter_get_desc,
        "IDXGIAdapter::CheckInterfaceSupport" is adapter_check_interface_support,
        "IDXGIAdapter1::GetDesc1" is adapter1_get_desc1,
        "IDXGIAdapter2::GetDesc2" is adapter2_get_desc2,
        "IDXGIAdapter3::RegisterHardwareContentProtectionTeardownStatusEvent" is adapter3_register_hardware_content_protection_teardown_status_event,
        "IDXGIAdapter3::UnregisterHardwareContentProtectionTeardownStatus" is adapter3_unregister_hardware_content_protection_teardown_status,
        "IDXGIAdapter3::QueryVideoMemoryInfo" is adapter3_query_video_memory_info,
        "IDXGIAdapter3::SetVideoMemoryReservation" is adapter3_set_video_memory_reservation,
        "IDXGIAdapter3::RegisterVideoMemoryBudgetChangeNotificationEvent" is adapter3_register_video_memory_budget_change_notification_event,
        "IDXGIAdapter3::UnregisterVideoMemoryBudgetChangeNotification" is adapter3_unregister_video_memory_budget_change_notification,
        "IDXGIAdapter4::GetDesc3" is adapter4_get_desc3,
    }
    DebugTable of "IDXGIDebug" {
        "IDXGIDebug::ReportLiveObjects" is debug_report_live_objects,
    }
    Debug1Table of "IDXGIDebug1" {
        "IDXGIDebug::ReportLiveObjects" is debug_report_live_objects,
        "IDXGIDebug1::EnableLeakTrackingForThread" is debug1_enable_leak_tracking_for_thread,
        "IDXGIDebug1::DisableLeakTrackingForThread" is debug1_disable_leak_tracking_for_thread,
        "IDXGIDebug1::IsLeakTrackingEnabledForThread" is debug1_is_leak_tracking_enabled_for_thread,
    }
    DecodeSwapChainTable of "IDXGIDecodeSwapChain" {
        "IDXGIDecodeSwapChain::PresentBuffer" is decode_swap_chain_present_buffer,
        "IDXGIDecodeSwapChain::SetSourceRect" is decode_swap_chain_set_source_rect,
        "IDXGIDecodeSwapChain::SetTargetRect" is decode_swap_chain_set_target_rect,
        "IDXGIDecodeSwapChain::SetDestSize" is decode_swap_chain_set_dest_size,
        "IDXGIDecodeSwapChain::GetSourceRect" is decode_swap_chain_get_source_rect,
        "IDXGIDecodeSwapChain::GetTargetRect" is decode_swap_chain_get_target_rect,
        "IDXGIDecodeSwapChain::GetDestSize" is decode_swap_chain_get_dest_size,
        "IDXGIDecodeSwapChain::SetColorSpace" is decode_swap_chain_set_color_space,
        "IDXGIDecodeSwapChain::GetColorSpace" is decode_swap_chain_get_color_space,
    }
    DeviceTable of "IDXGIDevice" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDevice::GetAdapter" is device_get_adapter,
        "IDXGIDevice::CreateSurface" is device_create_surface,
        "IDXGIDevice::QueryResourceResidency" is device_query_resource_residency,
        "IDXGIDevice::SetGPUThreadPriority" is device_set_gpu_thread_priority,
        "IDXGIDevice::GetGPUThreadPriority" is device_get_gpu_thread_priority,
    }
    Device1Table of "IDXGIDevice1" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDevice::GetAdapter" is device_get_adapter,
        "IDXGIDevice::CreateSurface" is device_create_surface,
        "IDXGIDevice::QueryResourceResidency" is device_query_resource_residency,
        "IDXGIDevice::SetGPUThreadPriority" is device_set_gpu_thread_priority,
        "IDXGIDevice::GetGPUThreadPriority" is device_get_gpu_thread_priority,
        "IDXGIDevice1::SetMaximumFrameLatency" is device1_set_maximum_frame_latency,
        "IDXGIDevice1::GetMaximumFrameLatency" is device1_get_maximum_frame_latency,
    }
    Device2Table of "IDXGIDevice2" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDevice::GetAdapter" is device_get_adapter,
        "IDXGIDevice::CreateSurface" is device_create_surface,
        "IDXGIDevice::QueryResourceResidency" is device_query_resource_residency,
        "IDXGIDevice::SetGPUThreadPriority" is device_set_gpu_thread_priority,
        "IDXGIDevice::GetGPUThreadPriority" is device_get_gpu_thread_priority,
        "IDXGIDevice1::SetMaximumFrameLatency" is device1_set_maximum_frame_latency,
        "IDXGIDevice1::GetMaximumFrameLatency" is device1_get_maximum_frame_latency,
        "IDXGIDevice2::OfferResources" is device2_offer_resources,
        "IDXGIDevice2::ReclaimResources" is device2_reclaim_resources,
        "IDXGIDevice2::EnqueueSetEvent" is device2_enqueue_set_event,
    }
    Device3Table of "IDXGIDevice3" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDevice::GetAdapter" is device_get_adapter,
        "IDXGIDevice::CreateSurface" is device_create_surface,
        "IDXGIDevice::QueryResourceResidency" is device_query_resource_residency,
        "IDXGIDevice::SetGPUThreadPriority" is device_set_gpu_thread_priority,
        "IDXGIDevice::GetGPUThreadPriority" is device_get_gpu_thread_priority,
        "IDXGIDevice1::SetMaximumFrameLatency" is device1_set_maximum_frame_latency,
        "IDXGIDevice1::GetMaximumFrameLatency" is device1_get_maximum_frame_latency,
        "IDXGIDevice2::OfferResources" is device2_offer_resources,
        "IDXGIDevice2::ReclaimResources" is device2_reclaim_resources,
        "IDXGIDevice2::EnqueueSetEvent" is device2_enqueue_set_event,
        "IDXGIDevice3::Trim" is device3_trim,
    }
    Device4Table of "IDXGIDevice4" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDevice::GetAdapter" is device_get_adapter,
        "IDXGIDevice::CreateSurface" is device_create_surface,
        "IDXGIDevice::QueryResourceResidency" is device_query_resource_residency,
        "IDXGIDevice::SetGPUThreadPriority" is device_set_gpu_thread_priority,
        "IDXGIDevice::GetGPUThreadPriority" is device_get_gpu_thread_priority,
        "IDXGIDevice1::SetMaximumFrameLatency" is device1_set_maximum_frame_latency,
        "IDXGIDevice1::GetMaximumFrameLatency" is device1_get_maximum_frame_latency,
        "IDXGIDevice2::OfferResources" is device2_offer_resources,
        "IDXGIDevice2::ReclaimResources" is device2_reclaim_resources,
        "IDXGIDevice2::EnqueueSetEvent" is device2_enqueue_set_event,
        "IDXGIDevice3::Trim" is device3_trim,
        "IDXGIDevice4::OfferResources1" is device4_offer_resources1,
        "IDXGIDevice4::ReclaimResources1" is device4_reclaim_resources1,
    }
    DeviceSubObjectTable of "IDXGIDeviceSubObject" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDeviceSubObject::GetDevice" is device_sub_object_get_device,
    }
    DisplayControlTable of "IDXGIDisplayControl" {
        "IDXGIDisplayControl::IsStereoEnabled" is display_control_is_stereo_enabled,
        "IDXGIDisplayControl::SetStereoEnabled" is display_control_set_stereo_enabled,
    }
    FactoryTable of "IDXGIFactory" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIFactory::EnumAdapters" is factory_enum_adapters,
        "IDXGIFactory::MakeWindowAssociation" is factory_make_window_association,
        "IDXGIFactory::GetWindowAssociation" is factory_get_window_association,
        "IDXGIFactory::CreateSwapChain" is factory_create_swap_chain,
        "IDXGIFactory::CreateSoftwareAdapter" is factory_create_software_adapter,
    }
    Factory1Table of "IDXGIFactory1" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIFactory::EnumAdapters" is factory_enum_adapters,
        "IDXGIFactory::MakeWindowAssociation" is factory_make_window_association,
        "IDXGIFactory::GetWindowAssociation" is factory_get_window_association,
        "IDXGIFactory::CreateSwapChain" is factory_create_swap_chain,
        "IDXGIFactory::CreateSoftwareAdapter" is factory_create_software_adapter,
        "IDXGIFactory1::EnumAdapters1" is factory1_enum_adapters1,
        "IDXGIFactory1::IsCurrent" is factory1_is_current,
    }
    Factory2Table of "IDXGIFactory2" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIFactory::EnumAdapters" is factory_enum_adapters,
        "IDXGIFactory::MakeWindowAssociation" is factory_make_window_association,
        "IDXGIFactory::GetWindowAssociation" is factory_get_window_association,
        "IDXGIFactory::CreateSwapChain" is factory_create_swap_chain,
        "IDXGIFactory::CreateSoftwareAdapter" is factory_create_software_adapter,
        "IDXGIFactory1::EnumAdapters1" is factory1_enum_adapters1,
        "IDXGIFactory1::IsCurrent" is factory1_is_current,
        "IDXGIFactory2::IsWindowedStereoEnabled" is factory2_is_windowed_stereo_enabled,
        "IDXGIFactory2::CreateSwapChainForHwnd" is factory2_create_swap_chain_for_hwnd,
        "IDXGIFactory2::CreateSwapChainForCoreWindow" is factory2_create_swap_chain_for_core_window,
        "IDXGIFactory2::GetSharedResourceAdapterLuid" is factory2_get_shared_resource_adapter_luid,
        "IDXGIFactory2::RegisterStereoStatusWindow" is factory2_register_stereo_status_window,
        "IDXGIFactory2::RegisterStereoStatusEvent" is factory2_register_stereo_status_event,
        "IDXGIFactory2::UnregisterStereoStatus" is factory2_unregister_stereo_status,
        "IDXGIFactory2::RegisterOcclusionStatusWindow" is factory2_register_occlusion_status_window,
        "IDXGIFactory2::RegisterOcclusionStatusEvent" is factory2_register_occlusion_status_event,
        "IDXGIFactory2::UnregisterOcclusionStatus" is factory2_unregister_occlusion_status,
        "IDXGIFactory2::CreateSwapChainForComposition" is factory2_create_swap_chain_for_composition,
    }
    Factory3Table of "IDXGIFactory3" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIFactory::EnumAdapters" is factory_enum_adapters,
        "IDXGIFactory::MakeWindowAssociation" is factory_make_window_association,
        "IDXGIFactory::GetWindowAssociation" is factory_get_window_association,
        "IDXGIFactory::CreateSwapChain" is factory_create_swap_chain,
        "IDXGIFactory::CreateSoftwareAdapter" is factory_create_software_adapter,
        "IDXGIFactory1::EnumAdapters1" is factory1_enum_adapters1,
        "IDXGIFactory1::IsCurrent" is factory1_is_current,
        "IDXGIFactory2::IsWindowedStereoEnabled" is factory2_is_windowed_stereo_enabled,
        "IDXGIFactory2::CreateSwapChainForHwnd" is factory2_create_swap_chain_for_hwnd,
        "IDXGIFactory2::CreateSwapChainForCoreWindow" is factory2_create_swap_chain_for_core_window,
        "IDXGIFactory2::GetSharedResourceAdapterLuid" is factory2_get_shared_resource_adapter_luid,
        "IDXGIFactory2::RegisterStereoStatusWindow" is factory2_register_stereo_status_window,
        "IDXGIFactory2::RegisterStereoStatusEvent" is factory2_register_stereo_status_event,
        "IDXGIFactory2::UnregisterStereoStatus" is factory2_unregister_stereo_status,
        "IDXGIFactory2::RegisterOcclusionStatusWindow" is factory2_register_occlusion_status_window,
        "IDXGIFactory2::RegisterOcclusionStatusEvent" is factory2_register_occlusion_status_event,
        "IDXGIFactory2::UnregisterOcclusionStatus" is factory2_unregister_occlusion_status,
        "IDXGIFactory2::CreateSwapChainForComposition" is factory2_create_swap_chain_for_composition,
        "IDXGIFactory3::GetCreationFlags" is factory3_get_creation_flags,
    }
    Factory4Table of "IDXGIFactory4" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIFactory::EnumAdapters" is factory_enum_adapters,
        "IDXGIFactory::MakeWindowAssociation" is factory_make_window_association,
        "IDXGIFactory::GetWindowAssociation" is factory_get_window_association,
        "IDXGIFactory::CreateSwapChain" is factory_create_swap_chain,
        "IDXGIFactory::CreateSoftwareAdapter" is factory_create_software_adapter,
        "IDXGIFactory1::EnumAdapters1" is factory1_enum_adapters1,
        "IDXGIFactory1::IsCurrent" is factory1_is_current,
        "IDXGIFactory2::IsWindowedStereoEnabled" is factory2_is_windowed_stereo_enabled,
        "IDXGIFactory2::CreateSwapChainForHwnd" is factory2_create_swap_chain_for_hwnd,
        "IDXGIFactory2::CreateSwapChainForCoreWindow" is factory2_create_swap_chain_for_core_window,
        "IDXGIFactory2::GetSharedResourceAdapterLuid" is factory2_get_shared_resource_adapter_luid,
        "IDXGIFactory2::RegisterStereoStatusWindow" is factory2_register_stereo_status_window,
        "IDXGIFactory2::RegisterStereoStatusEvent" is factory2_register_stereo_status_event,
        "IDXGIFactory2::UnregisterStereoStatus" is factory2_unregister_stereo_status,
        "IDXGIFactory2::RegisterOcclusionStatusWindow" is factory2_register_occlusion_status_window,
        "IDXGIFactory2::RegisterOcclusionStatusEvent" is factory2_register_occlusion_status_event,
        "IDXGIFactory2::UnregisterOcclusionStatus" is factory2_unregister_occlusion_status,
        "IDXGIFactory2::CreateSwapChainForComposition" is factory2_create_swap_chain_for_composition,
        "IDXGIFactory3::GetCreationFlags" is factory3_get_creation_flags,
        "IDXGIFactory4::EnumAdapterByLuid" is factory4_enum_adapter_by_luid,
        "IDXGIFactory4::EnumWarpAdapter" is factory4_enum_warp_adapter,
    }
    Factory5Table of "IDXGIFactory5" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIFactory::EnumAdapters" is factory_enum_adapters,
        "IDXGIFactory::MakeWindowAssociation" is factory_make_window_association,
        "IDXGIFactory::GetWindowAssociation" is factory_get_window_association,
        "IDXGIFactory::CreateSwapChain" is factory_create_swap_chain,
        "IDXGIFactory::CreateSoftwareAdapter" is factory_create_software_adapter,
        "IDXGIFactory1::EnumAdapters1" is factory1_enum_adapters1,
        "IDXGIFactory1::IsCurrent" is factory1_is_current,
        "IDXGIFactory2::IsWindowedStereoEnabled" is factory2_is_windowed_stereo_enabled,
        "IDXGIFactory2::CreateSwapChainForHwnd" is factory2_create_swap_chain_for_hwnd,
        "IDXGIFactory2::CreateSwapChainForCoreWindow" is factory2_create_swap_chain_for_core_window,
        "IDXGIFactory2::GetSharedResourceAdapterLuid" is factory2_get_shared_resource_adapter_luid,
        "IDXGIFactory2::RegisterStereoStatusWindow" is factory2_register_stereo_status_window,
        "IDXGIFactory2::RegisterStereoStatusEvent" is factory2_register_stereo_status_event,
        "IDXGIFactory2::UnregisterStereoStatus" is factory2_unregister_stereo_status,
        "IDXGIFactory2::RegisterOcclusionStatusWindow" is factory2_register_occlusion_status_window,
        "IDXGIFactory2::RegisterOcclusionStatusEvent" is factory2_register_occlusion_status_event,
        "IDXGIFactory2::UnregisterOcclusionStatus" is factory2_unregister_occlusion_status,
        "IDXGIFactory2::CreateSwapChainForComposition" is factory2_create_swap_chain_for_composition,
        "IDXGIFactory3::GetCreationFlags" is factory3_get_creation_flags,
        "IDXGIFactory4::EnumAdapterByLuid" is factory4_enum_adapter_by_luid,
        "IDXGIFactory4::EnumWarpAdapter" is factory4_enum_warp_adapter,
        "IDXGIFactory5::CheckFeatureSupport" is factory5_check_feature_support,
    }
    Factory6Table of "IDXGIFactory6" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIFactory::EnumAdapters" is factory_enum_adapters,
        "IDXGIFactory::MakeWindowAssociation" is factory_make_window_association,
        "IDXGIFactory::GetWindowAssociation" is factory_get_window_association,
        "IDXGIFactory::CreateSwapChain" is factory_create_swap_chain,
        "IDXGIFactory::CreateSoftwareAdapter" is factory_create_software_adapter,
        "IDXGIFactory1::EnumAdapters1" is factory1_enum_adapters1,
        "IDXGIFactory1::IsCurrent" is factory1_is_current,
        "IDXGIFactory2::IsWindowedStereoEnabled" is factory2_is_windowed_stereo_enabled,
        "IDXGIFactory2::CreateSwapChainForHwnd" is factory2_create_swap_chain_for_hwnd,
        "IDXGIFactory2::CreateSwapChainForCoreWindow" is factory2_create_swap_chain_for_core_window,
        "IDXGIFactory2::GetSharedResourceAdapterLuid" is factory2_get_shared_resource_adapter_luid,
        "IDXGIFactory2::RegisterStereoStatusWindow" is factory2_register_stereo_status_window,
        "IDXGIFactory2::RegisterStereoStatusEvent" is factory2_register_stereo_status_event,
        "IDXGIFactory2::UnregisterStereoStatus" is factory2_unregister_stereo_status,
        "IDXGIFactory2::RegisterOcclusionStatusWindow" is factory2_register_occlusion_status_window,
        "IDXGIFactory2::RegisterOcclusionStatusEvent" is factory2_register_occlusion_status_event,
        "IDXGIFactory2::UnregisterOcclusionStatus" is factory2_unregister_occlusion_status,
        "IDXGIFactory2::CreateSwapChainForComposition" is factory2_create_swap_chain_for_composition,
        "IDXGIFactory3::GetCreationFlags" is factory3_get_creation_flags,
        "IDXGIFactory4::EnumAdapterByLuid" is factory4_enum_adapter_by_luid,
        "IDXGIFactory4::EnumWarpAdapter" is factory4_enum_warp_adapter,
        "IDXGIFactory5::CheckFeatureSupport" is factory5_check_feature_support,
        "IDXGIFactory6::EnumAdapterByGpuPreference" is factory6_enum_adapter_by_gpu_preference,
    }
    Factory7Table of "IDXGIFactory7" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIFactory::EnumAdapters" is factory_enum_adapters,
        "IDXGIFactory::MakeWindowAssociation" is factory_make_window_association,
        "IDXGIFactory::GetWindowAssociation" is factory_get_window_association,
        "IDXGIFactory::CreateSwapChain" is factory_create_swap_chain,
        "IDXGIFactory::CreateSoftwareAdapter" is factory_create_software_adapter,
        "IDXGIFactory1::EnumAdapters1" is factory1_enum_adapters1,
        "IDXGIFactory1::IsCurrent" is factory1_is_current,
        "IDXGIFactory2::IsWindowedStereoEnabled" is factory2_is_windowed_stereo_enabled,
        "IDXGIFactory2::CreateSwapChainForHwnd" is factory2_create_swap_chain_for_hwnd,
        "IDXGIFactory2::CreateSwapChainForCoreWindow" is factory2_create_swap_chain_for_core_window,
        "IDXGIFactory2::GetSharedResourceAdapterLuid" is factory2_get_shared_resource_adapter_luid,
        "IDXGIFactory2::RegisterStereoStatusWindow" is factory2_register_stereo_status_window,
        "IDXGIFactory2::RegisterStereoStatusEvent" is factory2_register_stereo_status_event,
        "IDXGIFactory2::UnregisterStereoStatus" is factory2_unregister_stereo_status,
        "IDXGIFactory2::RegisterOcclusionStatusWindow" is factory2_register_occlusion_status_window,
        "IDXGIFactory2::RegisterOcclusionStatusEvent" is factory2_register_occlusion_status_event,
        "IDXGIFactory2::UnregisterOcclusionStatus" is factory2_unregister_occlusion_status,
        "IDXGIFactory2::CreateSwapChainForComposition" is factory2_create_swap_chain_for_composition,
        "IDXGIFactory3::GetCreationFlags" is factory3_get_creation_flags,
        "IDXGIFactory4::EnumAdapterByLuid" is factory4_enum_adapter_by_luid,
        "IDXGIFactory4::EnumWarpAdapter" is factory4_enum_warp_adapter,
        "IDXGIFactory5::CheckFeatureSupport" is factory5_check_feature_support,
        "IDXGIFactory6::EnumAdapterByGpuPreference" is factory6_enum_adapter_by_gpu_preference,
        "IDXGIFactory7::RegisterAdaptersChangedEvent" is factory7_register_adapters_changed_event,
        "IDXGIFactory7::UnregisterAdaptersChangedEvent" is factory7_unregister_adapters_changed_event,
    }
    FactoryMediaTable of "IDXGIFactoryMedia" {
        "IDXGIFactoryMedia::CreateSwapChainForCompositionSurfaceHandle" is factory_media_create_swap_chain_for_composition_surface_handle,
        "IDXGIFactoryMedia::CreateDecodeSwapChainForCompositionSurfaceHandle" is factory_media_create_decode_swap_chain_for_composition_surface_handle,
    }
    InfoQueueTable of "IDXGIInfoQueue" {
        "IDXGIInfoQueue::SetMessageCountLimit" is info_queue_set_message_count_limit,
        "IDXGIInfoQueue::ClearStoredMessages" is info_queue_clear_stored_messages,
        "IDXGIInfoQueue::GetMessage" is info_queue_get_message,
        "IDXGIInfoQueue::GetNumStoredMessagesAllowedByRetrievalFilters" is info_queue_get_num_stored_messages_allowed_by_retrieval_filters,
        "IDXGIInfoQueue::GetNumStoredMessages" is info_queue_get_num_stored_messages,
        "IDXGIInfoQueue::GetNumMessagesDiscardedByMessageCountLimit" is info_queue_get_num_messages_discarded_by_message_count_limit,
        "IDXGIInfoQueue::GetMessageCountLimit" is info_queue_get_message_count_limit,
        "IDXGIInfoQueue::GetNumMessagesAllowedByStorageFilter" is info_queue_get_num_messages_allowed_by_storage_filter,
        "IDXGIInfoQueue::GetNumMessagesDeniedByStorageFilter" is info_queue_get_num_messages_denied_by_storage_filter,
        "IDXGIInfoQueue::AddStorageFilterEntries" is info_queue_add_storage_filter_entries,
        "IDXGIInfoQueue::GetStorageFilter" is info_queue_get_storage_filter,
        "IDXGIInfoQueue::ClearStorageFilter" is info_queue_clear_storage_filter,
        "IDXGIInfoQueue::PushEmptyStorageFilter" is info_queue_push_empty_storage_filter,
        "IDXGIInfoQueue::PushDenyAllStorageFilter" is info_queue_push_deny_all_storage_filter,
        "IDXGIInfoQueue::PushCopyOfStorageFilter" is info_queue_push_copy_of_storage_filter,
        "IDXGIInfoQueue::PushStorageFilter" is info_queue_push_storage_filter,
        "IDXGIInfoQueue::PopStorageFilter" is info_queue_pop_storage_filter,
        "IDXGIInfoQueue::GetStorageFilterStackSize" is info_queue_get_storage_filter_stack_size,
        "IDXGIInfoQueue::AddRetrievalFilterEntries" is info_queue_add_retrieval_filter_entries,
        "IDXGIInfoQueue::GetRetrievalFilter" is info_queue_get_retrieval_filter,
        "IDXGIInfoQueue::ClearRetrievalFilter" is info_queue_clear_retrieval_filter,
        "IDXGIInfoQueue::PushEmptyRetrievalFilter" is info_queue_push_empty_retrieval_filter,
        "IDXGIInfoQueue::PushDenyAllRetrievalFilter" is info_queue_push_deny_all_retrieval_filter,
        "IDXGIInfoQueue::PushCopyOfRetrievalFilter" is info_queue_push_copy_of_retrieval_filter,
        "IDXGIInfoQueue::PushRetrievalFilter" is info_queue_push_retrieval_filter,
        "IDXGIInfoQueue::PopRetrievalFilter" is info_queue_pop_retrieval_filter,
        "IDXGIInfoQueue::GetRetrievalFilterStackSize" is info_queue_get_retrieval_filter_stack_size,
        "IDXGIInfoQueue::AddMessage" is info_queue_add_message,
        "IDXGIInfoQueue::AddApplicationMessage" is info_queue_add_application_message,
        "IDXGIInfoQueue::SetBreakOnCategory" is info_queue_set_break_on_category,
        "IDXGIInfoQueue::SetBreakOnSeverity" is info_queue_set_break_on_severity,
        "IDXGIInfoQueue::SetBreakOnID" is info_queue_set_break_on_id,
        "IDXGIInfoQueue::GetBreakOnCategory" is info_queue_get_break_on_category,
        "IDXGIInfoQueue::GetBreakOnSeverity" is info_queue_get_break_on_severity,
        "IDXGIInfoQueue::GetBreakOnID" is info_queue_get_break_on_id,
        "IDXGIInfoQueue::SetMuteDebugOutput" is info_queue_set_mute_debug_output,
        "IDXGIInfoQueue::GetMuteDebugOutput" is info_queue_get_mute_debug_output,
    }
    KeyedMutexTable of "IDXGIKeyedMutex" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDeviceSubObject::GetDevice" is device_sub_object_get_device,
        "IDXGIKeyedMutex::AcquireSync" is keyed_mutex_acquire_sync,
        "IDXGIKeyedMutex::ReleaseSync" is keyed_mutex_release_sync,
    }
    ObjectTable of "IDXGIObject" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
    }
    OutputTable of "IDXGIOutput" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIOutput::GetDesc" is output_get_desc,
        "IDXGIOutput::GetDisplayModeList" is output_get_display_mode_list,
        "IDXGIOutput::FindClosestMatchingMode" is output_find_closest_matching_mode,
        "IDXGIOutput::WaitForVBlank" is output_wait_for_v_blank,
        "IDXGIOutput::TakeOwnership" is output_take_ownership,
        "IDXGIOutput::ReleaseOwnership" is output_release_ownership,
        "IDXGIOutput::GetGammaControlCapabilities" is output_get_gamma_control_capabilities,
        "IDXGIOutput::SetGammaControl" is output_set_gamma_control,
        "IDXGIOutput::GetGammaControl" is output_get_gamma_control,
        "IDXGIOutput::SetDisplaySurface" is output_set_display_surface,
        "IDXGIOutput::GetDisplaySurfaceData" is output_get_display_surface_data,
        "IDXGIOutput::GetFrameStatistics" is output_get_frame_statistics,
    }
    Output1Table of "IDXGIOutput1" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIOutput::GetDesc" is output_get_desc,
        "IDXGIOutput::GetDisplayModeList" is output_get_display_mode_list,
        "IDXGIOutput::FindClosestMatchingMode" is output_find_closest_matching_mode,
        "IDXGIOutput::WaitForVBlank" is output_wait_for_v_blank,
        "IDXGIOutput::TakeOwnership" is output_take_ownership,
        "IDXGIOutput::ReleaseOwnership" is output_release_ownership,
        "IDXGIOutput::GetGammaControlCapabilities" is output_get_gamma_control_capabilities,
        "IDXGIOutput::SetGammaControl" is output_set_gamma_control,
        "IDXGIOutput::GetGammaControl" is output_get_gamma_control,
        "IDXGIOutput::SetDisplaySurface" is output_set_display_surface,
        "IDXGIOutput::GetDisplaySurfaceData" is output_get_display_surface_data,
        "IDXGIOutput::GetFrameStatistics" is output_get_frame_statistics,
        "IDXGIOutput1::GetDisplayModeList1" is output1_get_display_mode_list1,
        "IDXGIOutput1::FindClosestMatchingMode1" is output1_find_closest_matching_mode1,
        "IDXGIOutput1::GetDisplaySurfaceData1" is output1_get_display_surface_data1,
        "IDXGIOutput1::DuplicateOutput" is output1_duplicate_output,
    }
    Output2Table of "IDXGIOutput2" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIOutput::GetDesc" is output_get_desc,
        "IDXGIOutput::GetDisplayModeList" is output_get_display_mode_list,
        "IDXGIOutput::FindClosestMatchingMode" is output_find_closest_matching_mode,
        "IDXGIOutput::WaitForVBlank" is output_wait_for_v_blank,
        "IDXGIOutput::TakeOwnership" is output_take_ownership,
        "IDXGIOutput::ReleaseOwnership" is output_release_ownership,
        "IDXGIOutput::GetGammaControlCapabilities" is output_get_gamma_control_capabilities,
        "IDXGIOutput::SetGammaControl" is output_set_gamma_control,
        "IDXGIOutput::GetGammaControl" is output_get_gamma_control,
        "IDXGIOutput::SetDisplaySurface" is output_set_display_surface,
        "IDXGIOutput::GetDisplaySurfaceData" is output_get_display_surface_data,
        "IDXGIOutput::GetFrameStatistics" is output_get_frame_statistics,
        "IDXGIOutput1::GetDisplayModeList1" is output1_get_display_mode_list1,
        "IDXGIOutput1::FindClosestMatchingMode1" is output1_find_closest_matching_mode1,
        "IDXGIOutput1::GetDisplaySurfaceData1" is output1_get_display_surface_data1,
        "IDXGIOutput1::DuplicateOutput" is output1_duplicate_output,
        "IDXGIOutput2::SupportsOverlays" is output2_supports_overlays,
    }
    Output3Table of "IDXGIOutput3" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIOutput::GetDesc" is output_get_desc,
        "IDXGIOutput::GetDisplayModeList" is output_get_display_mode_list,
        "IDXGIOutput::FindClosestMatchingMode" is output_find_closest_matching_mode,
        "IDXGIOutput::WaitForVBlank" is output_wait_for_v_blank,
        "IDXGIOutput::TakeOwnership" is output_take_ownership,
        "IDXGIOutput::ReleaseOwnership" is output_release_ownership,
        "IDXGIOutput::GetGammaControlCapabilities" is output_get_gamma_control_capabilities,
        "IDXGIOutput::SetGammaControl" is output_set_gamma_control,
        "IDXGIOutput::GetGammaControl" is output_get_gamma_control,
        "IDXGIOutput::SetDisplaySurface" is output_set_display_surface,
        "IDXGIOutput::GetDisplaySurfaceData" is output_get_display_surface_data,
        "IDXGIOutput::GetFrameStatistics" is output_get_frame_statistics,
        "IDXGIOutput1::GetDisplayModeList1" is output1_get_display_mode_list1,
        "IDXGIOutput1::FindClosestMatchingMode1" is output1_find_closest_matching_mode1,
        "IDXGIOutput1::GetDisplaySurfaceData1" is output1_get_display_surface_data1,
        "IDXGIOutput1::DuplicateOutput" is output1_duplicate_output,
        "IDXGIOutput2::SupportsOverlays" is output2_supports_overlays,
        "IDXGIOutput3::CheckOverlaySupport" is output3_check_overlay_support,
    }
    Output4Table of "IDXGIOutput4" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIOutput::GetDesc" is output_get_desc,
        "IDXGIOutput::GetDisplayModeList" is output_get_display_mode_list,
        "IDXGIOutput::FindClosestMatchingMode" is output_find_closest_matching_mode,
        "IDXGIOutput::WaitForVBlank" is output_wait_for_v_blank,
        "IDXGIOutput::TakeOwnership" is output_take_ownership,
        "IDXGIOutput::ReleaseOwnership" is output_release_ownership,
        "IDXGIOutput::GetGammaControlCapabilities" is output_get_gamma_control_capabilities,
        "IDXGIOutput::SetGammaControl" is output_set_gamma_control,
        "IDXGIOutput::GetGammaControl" is output_get_gamma_control,
        "IDXGIOutput::SetDisplaySurface" is output_set_display_surface,
        "IDXGIOutput::GetDisplaySurfaceData" is output_get_display_surface_data,
        "IDXGIOutput::GetFrameStatistics" is output_get_frame_statistics,
        "IDXGIOutput1::GetDisplayModeList1" is output1_get_display_mode_list1,
        "IDXGIOutput1::FindClosestMatchingMode1" is output1_find_closest_matching_mode1,
        "IDXGIOutput1::GetDisplaySurfaceData1" is output1_get_display_surface_data1,
        "IDXGIOutput1::DuplicateOutput" is output1_duplicate_output,
        "IDXGIOutput2::SupportsOverlays" is output2_supports_overlays,
        "IDXGIOutput3::CheckOverlaySupport" is output3_check_overlay_support,
        "IDXGIOutput4::CheckOverlayColorSpaceSupport" is output4_check_overlay_color_space_support,
    }
    Output5Table of "IDXGIOutput5" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIOutput::GetDesc" is output_get_desc,
        "IDXGIOutput::GetDisplayModeList" is output_get_display_mode_list,
        "IDXGIOutput::FindClosestMatchingMode" is output_find_closest_matching_mode,
        "IDXGIOutput::WaitForVBlank" is output_wait_for_v_blank,
        "IDXGIOutput::TakeOwnership" is output_take_ownership,
        "IDXGIOutput::ReleaseOwnership" is output_release_ownership,
        "IDXGIOutput::GetGammaControlCapabilities" is output_get_gamma_control_capabilities,
        "IDXGIOutput::SetGammaControl" is output_set_gamma_control,
        "IDXGIOutput::GetGammaControl" is output_get_gamma_control,
        "IDXGIOutput::SetDisplaySurface" is output_set_display_surface,
        "IDXGIOutput::GetDisplaySurfaceData" is output_get_display_surface_data,
        "IDXGIOutput::GetFrameStatistics" is output_get_frame_statistics,
        "IDXGIOutput1::GetDisplayModeList1" is output1_get_display_mode_list1,
        "IDXGIOutput1::FindClosestMatchingMode1" is output1_find_closest_matching_mode1,
        "IDXGIOutput1::GetDisplaySurfaceData1" is output1_get_display_surface_data1,
        "IDXGIOutput1::DuplicateOutput" is output1_duplicate_output,
        "IDXGIOutput2::SupportsOverlays" is output2_supports_overlays,
        "IDXGIOutput3::CheckOverlaySupport" is output3_check_overlay_support,
        "IDXGIOutput4::CheckOverlayColorSpaceSupport" is output4_check_overlay_color_space_support,
        "IDXGIOutput5::DuplicateOutput1" is output5_duplicate_output1,
    }
    Output6Table of "IDXGIOutput6" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIOutput::GetDesc" is output_get_desc,
        "IDXGIOutput::GetDisplayModeList" is output_get_display_mode_list,
        "IDXGIOutput::FindClosestMatchingMode" is output_find_closest_matching_mode,
        "IDXGIOutput::WaitForVBlank" is output_wait_for_v_blank,
        "IDXGIOutput::TakeOwnership" is output_take_ownership,
        "IDXGIOutput::ReleaseOwnership" is output_release_ownership,
        "IDXGIOutput::GetGammaControlCapabilities" is output_get_gamma_control_capabilities,
        "IDXGIOutput::SetGammaControl" is output_set_gamma_control,
        "IDXGIOutput::GetGammaControl" is output_get_gamma_control,
        "IDXGIOutput::SetDisplaySurface" is output_set_display_surface,
        "IDXGIOutput::GetDisplaySurfaceData" is output_get_display_surface_data,
        "IDXGIOutput::GetFrameStatistics" is output_get_frame_statistics,
        "IDXGIOutput1::GetDisplayModeList1" is output1_get_display_mode_list1,
        "IDXGIOutput1::FindClosestMatchingMode1" is output1_find_closest_matching_mode1,
        "IDXGIOutput1::GetDisplaySurfaceData1" is output1_get_display_surface_data1,
        "IDXGIOutput1::DuplicateOutput" is output1_duplicate_output,
        "IDXGIOutput2::SupportsOverlays" is output2_supports_overlays,
        "IDXGIOutput3::CheckOverlaySupport" is output3_check_overlay_support,
        "IDXGIOutput4::CheckOverlayColorSpaceSupport" is output4_check_overlay_color_space_support,
        "IDXGIOutput5::DuplicateOutput1" is output5_duplicate_output1,
        "IDXGIOutput6::GetDesc1" is output6_get_desc1,
        "IDXGIOutput6::CheckHardwareCompositionSupport" is output6_check_hardware_composition_support,
    }
    OutputDuplicationTable of "IDXGIOutputDuplication" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIOutputDuplication::GetDesc" is output_duplication_get_desc,
        "IDXGIOutputDuplication::AcquireNextFrame" is output_duplication_acquire_next_frame,
        "IDXGIOutputDuplication::GetFrameDirtyRects" is output_duplication_get_frame_dirty_rects,
        "IDXGIOutputDuplication::GetFrameMoveRects" is output_duplication_get_frame_move_rects,
        "IDXGIOutputDuplication::GetFramePointerShape" is output_duplication_get_frame_pointer_shape,
        "IDXGIOutputDuplication::MapDesktopSurface" is output_duplication_map_desktop_surface,
        "IDXGIOutputDuplication::UnMapDesktopSurface" is output_duplication_un_map_desktop_surface,
        "IDXGIOutputDuplication::ReleaseFrame" is output_duplication_release_frame,
    }
    ResourceTable of "IDXGIResource" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDeviceSubObject::GetDevice" is device_sub_object_get_device,
        "IDXGIResource::GetSharedHandle" is resource_get_shared_handle,
        "IDXGIResource::GetUsage" is resource_get_usage,
        "IDXGIResource::SetEvictionPriority" is resource_set_eviction_priority,
        "IDXGIResource::GetEvictionPriority" is resource_get_eviction_priority,
    }
    Resource1Table of "IDXGIResource1" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDeviceSubObject::GetDevice" is device_sub_object_get_device,
        "IDXGIResource::GetSharedHandle" is resource_get_shared_handle,
        "IDXGIResource::GetUsage" is resource_get_usage,
        "IDXGIResource::SetEvictionPriority" is resource_set_eviction_priority,
        "IDXGIResource::GetEvictionPriority" is resource_get_eviction_priority,
        "IDXGIResource1::CreateSubresourceSurface" is resource1_create_subresource_surface,
        "IDXGIResource1::CreateSharedHandle" is resource1_create_shared_handle,
    }
    SurfaceTable of "IDXGISurface" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDeviceSubObject::GetDevice" is device_sub_object_get_device,
        "IDXGISurface::GetDesc" is surface_get_desc,
        "IDXGISurface::Map" is surface_map,
        "IDXGISurface::Unmap" is surface_unmap,
    }
    Surface1Table of "IDXGISurface1" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDeviceSubObject::GetDevice" is device_sub_object_get_device,
        "IDXGISurface::GetDesc" is surface_get_desc,
        "IDXGISurface::Map" is surface_map,
        "IDXGISurface::Unmap" is surface_unmap,
        "IDXGISurface1::GetDC" is surface1_get_dc,
        "IDXGISurface1::ReleaseDC" is surface1_release_dc,
    }
    Surface2Table of "IDXGISurface2" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDeviceSubObject::GetDevice" is device_sub_object_get_device,
        "IDXGISurface::GetDesc" is surface_get_desc,
        "IDXGISurface::Map" is surface_map,
        "IDXGISurface::Unmap" is surface_unmap,
        "IDXGISurface1::GetDC" is surface1_get_dc,
        "IDXGISurface1::ReleaseDC" is surface1_release_dc,
        "IDXGISurface2::GetResource" is surface2_get_resource,
    }
    SwapChainTable of "IDXGISwapChain" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDeviceSubObject::GetDevice" is device_sub_object_get_device,
        "IDXGISwapChain::Present" is swap_chain_present,
        "IDXGISwapChain::GetBuffer" is swap_chain_get_buffer,
        "IDXGISwapChain::SetFullscreenState" is swap_chain_set_fullscreen_state,
        "IDXGISwapChain::GetFullscreenState" is swap_chain_get_fullscreen_state,
        "IDXGISwapChain::GetDesc" is swap_chain_get_desc,
        "IDXGISwapChain::ResizeBuffers" is swap_chain_resize_buffers,
        "IDXGISwapChain::ResizeTarget" is swap_chain_resize_target,
        "IDXGISwapChain::GetContainingOutput" is swap_chain_get_containing_output,
        "IDXGISwapChain::GetFrameStatistics" is swap_chain_get_frame_statistics,
        "IDXGISwapChain::GetLastPresentCount" is swap_chain_get_last_present_count,
    }
    SwapChain1Table of "IDXGISwapChain1" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDeviceSubObject::GetDevice" is device_sub_object_get_device,
        "IDXGISwapChain::Present" is swap_chain_present,
        "IDXGISwapChain::GetBuffer" is swap_chain_get_buffer,
        "IDXGISwapChain::SetFullscreenState" is swap_chain_set_fullscreen_state,
        "IDXGISwapChain::GetFullscreenState" is swap_chain_get_fullscreen_state,
        "IDXGISwapChain::GetDesc" is swap_chain_get_desc,
        "IDXGISwapChain::ResizeBuffers" is swap_chain_resize_buffers,
        "IDXGISwapChain::ResizeTarget" is swap_chain_resize_target,
        "IDXGISwapChain::GetContainingOutput" is swap_chain_get_containing_output,
        "IDXGISwapChain::GetFrameStatistics" is swap_chain_get_frame_statistics,
        "IDXGISwapChain::GetLastPresentCount" is swap_chain_get_last_present_count,
        "IDXGISwapChain1::GetDesc1" is swap_chain1_get_desc1,
        "IDXGISwapChain1::GetFullscreenDesc" is swap_chain1_get_fullscreen_desc,
        "IDXGISwapChain1::GetHwnd" is swap_chain1_get_hwnd,
        "IDXGISwapChain1::GetCoreWindow" is swap_chain1_get_core_window,
        "IDXGISwapChain1::Present1" is swap_chain1_present1,
        "IDXGISwapChain1::IsTemporaryMonoSupported" is swap_chain1_is_temporary_mono_supported,
        "IDXGISwapChain1::GetRestrictToOutput" is swap_chain1_get_restrict_to_output,
        "IDXGISwapChain1::SetBackgroundColor" is swap_chain1_set_background_color,
        "IDXGISwapChain1::GetBackgroundColor" is swap_chain1_get_background_color,
        "IDXGISwapChain1::SetRotation" is swap_chain1_set_rotation,
        "IDXGISwapChain1::GetRotation" is swap_chain1_get_rotation,
    }
    SwapChain2Table of "IDXGISwapChain2" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDeviceSubObject::GetDevice" is device_sub_object_get_device,
        "IDXGISwapChain::Present" is swap_chain_present,
        "IDXGISwapChain::GetBuffer" is swap_chain_get_buffer,
        "IDXGISwapChain::SetFullscreenState" is swap_chain_set_fullscreen_state,
        "IDXGISwapChain::GetFullscreenState" is swap_chain_get_fullscreen_state,
        "IDXGISwapChain::GetDesc" is swap_chain_get_desc,
        "IDXGISwapChain::ResizeBuffers" is swap_chain_resize_buffers,
        "IDXGISwapChain::ResizeTarget" is swap_chain_resize_target,
        "IDXGISwapChain::GetContainingOutput" is swap_chain_get_containing_output,
        "IDXGISwapChain::GetFrameStatistics" is swap_chain_get_frame_statistics,
        "IDXGISwapChain::GetLastPresentCount" is swap_chain_get_last_present_count,
        "IDXGISwapChain1::GetDesc1" is swap_chain1_get_desc1,
        "IDXGISwapChain1::GetFullscreenDesc" is swap_chain1_get_fullscreen_desc,
        "IDXGISwapChain1::GetHwnd" is swap_chain1_get_hwnd,
        "IDXGISwapChain1::GetCoreWindow" is swap_chain1_get_core_window,
        "IDXGISwapChain1::Present1" is swap_chain1_present1,
        "IDXGISwapChain1::IsTemporaryMonoSupported" is swap_chain1_is_temporary_mono_supported,
        "IDXGISwapChain1::GetRestrictToOutput" is swap_chain1_get_restrict_to_output,
        "IDXGISwapChain1::SetBackgroundColor" is swap_chain1_set_background_color,
        "IDXGISwapChain1::GetBackgroundColor" is swap_chain1_get_background_color,
        "IDXGISwapChain1::SetRotation" is swap_chain1_set_rotation,
        "IDXGISwapChain1::GetRotation" is swap_chain1_get_rotation,
        "IDXGISwapChain2::SetSourceSize" is swap_chain2_set_source_size,
        "IDXGISwapChain2::GetSourceSize" is swap_chain2_get_source_size,
        "IDXGISwapChain2::SetMaximumFrameLatency" is swap_chain2_set_maximum_frame_latency,
        "IDXGISwapChain2::GetMaximumFrameLatency" is swap_chain2_get_maximum_frame_latency,
        "IDXGISwapChain2::GetFrameLatencyWaitableObject" is swap_chain2_get_frame_latency_waitable_object,
        "IDXGISwapChain2::SetMatrixTransform" is swap_chain2_set_matrix_transform,
        "IDXGISwapChain2::GetMatrixTransform" is swap_chain2_get_matrix_transform,
    }
    SwapChain3Table of "IDXGISwapChain3" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDeviceSubObject::GetDevice" is device_sub_object_get_device,
        "IDXGISwapChain::Present" is swap_chain_present,
        "IDXGISwapChain::GetBuffer" is swap_chain_get_buffer,
        "IDXGISwapChain::SetFullscreenState" is swap_chain_set_fullscreen_state,
        "IDXGISwapChain::GetFullscreenState" is swap_chain_get_fullscreen_state,
        "IDXGISwapChain::GetDesc" is swap_chain_get_desc,
        "IDXGISwapChain::ResizeBuffers" is swap_chain_resize_buffers,
        "IDXGISwapChain::ResizeTarget" is swap_chain_resize_target,
        "IDXGISwapChain::GetContainingOutput" is swap_chain_get_containing_output,
        "IDXGISwapChain::GetFrameStatistics" is swap_chain_get_frame_statistics,
        "IDXGISwapChain::GetLastPresentCount" is swap_chain_get_last_present_count,
        "IDXGISwapChain1::GetDesc1" is swap_chain1_get_desc1,
        "IDXGISwapChain1::GetFullscreenDesc" is swap_chain1_get_fullscreen_desc,
        "IDXGISwapChain1::GetHwnd" is swap_chain1_get_hwnd,
        "IDXGISwapChain1::GetCoreWindow" is swap_chain1_get_core_window,
        "IDXGISwapChain1::Present1" is swap_chain1_present1,
        "IDXGISwapChain1::IsTemporaryMonoSupported" is swap_chain1_is_temporary_mono_supported,
        "IDXGISwapChain1::GetRestrictToOutput" is swap_chain1_get_restrict_to_output,
        "IDXGISwapChain1::SetBackgroundColor" is swap_chain1_set_background_color,
        "IDXGISwapChain1::GetBackgroundColor" is swap_chain1_get_background_color,
        "IDXGISwapChain1::SetRotation" is swap_chain1_set_rotation,
        "IDXGISwapChain1::GetRotation" is swap_chain1_get_rotation,
        "IDXGISwapChain2::SetSourceSize" is swap_chain2_set_source_size,
        "IDXGISwapChain2::GetSourceSize" is swap_chain2_get_source_size,
        "IDXGISwapChain2::SetMaximumFrameLatency" is swap_chain2_set_maximum_frame_latency,
        "IDXGISwapChain2::GetMaximumFrameLatency" is swap_chain2_get_maximum_frame_latency,
        "IDXGISwapChain2::GetFrameLatencyWaitableObject" is swap_chain2_get_frame_latency_waitable_object,
        "IDXGISwapChain2::SetMatrixTransform" is swap_chain2_set_matrix_transform,
        "IDXGISwapChain2::GetMatrixTransform" is swap_chain2_get_matrix_transform,
        "IDXGISwapChain3::GetCurrentBackBufferIndex" is swap_chain3_get_current_back_buffer_index,
        "IDXGISwapChain3::CheckColorSpaceSupport" is swap_chain3_check_color_space_support,
        "IDXGISwapChain3::SetColorSpace1" is swap_chain3_set_color_space1,
        "IDXGISwapChain3::ResizeBuffers1" is swap_chain3_resize_buffers1,
    }
    SwapChain4Table of "IDXGISwapChain4" {
        "IDXGIObject::SetPrivateData" is object_set_private_data,
        "IDXGIObject::SetPrivateDataInterface" is object_set_private_data_interface,
        "IDXGIObject::GetPrivateData" is object_get_private_data,
        "IDXGIObject::GetParent" is object_get_parent,
        "IDXGIDeviceSubObject::GetDevice" is device_sub_object_get_device,
        "IDXGISwapChain::Present" is swap_chain_present,
        "IDXGISwapChain::GetBuffer" is swap_chain_get_buffer,
        "IDXGISwapChain::SetFullscreenState" is swap_chain_set_fullscreen_state,
        "IDXGISwapChain::GetFullscreenState" is swap_chain_get_fullscreen_state,
        "IDXGISwapChain::GetDesc" is swap_chain_get_desc,
        "IDXGISwapChain::ResizeBuffers" is swap_chain_resize_buffers,
        "IDXGISwapChain::ResizeTarget" is swap_chain_resize_target,
        "IDXGISwapChain::GetContainingOutput" is swap_chain_get_containing_output,
        "IDXGISwapChain::GetFrameStatistics" is swap_chain_get_frame_statistics,
        "IDXGISwapChain::GetLastPresentCount" is swap_chain_get_last_present_count,
        "IDXGISwapChain1::GetDesc1" is swap_chain1_get_desc1,
        "IDXGISwapChain1::GetFullscreenDesc" is swap_chain1_get_fullscreen_desc,
        "IDXGISwapChain1::GetHwnd" is swap_chain1_get_hwnd,
        "IDXGISwapChain1::GetCoreWindow" is swap_chain1_get_core_window,
        "IDXGISwapChain1::Present1" is swap_chain1_present1,
        "IDXGISwapChain1::IsTemporaryMonoSupported" is swap_chain1_is_temporary_mono_supported,
        "IDXGISwapChain1::GetRestrictToOutput" is swap_chain1_get_restrict_to_output,
        "IDXGISwapChain1::SetBackgroundColor" is swap_chain1_set_background_color,
        "IDXGISwapChain1::GetBackgroundColor" is swap_chain1_get_background_color,
        "IDXGISwapChain1::SetRotation" is swap_chain1_set_rotation,
        "IDXGISwapChain1::GetRotation" is swap_chain1_get_rotation,
        "IDXGISwapChain2::SetSourceSize" is swap_chain2_set_source_size,
        "IDXGISwapChain2::GetSourceSize" is swap_chain2_get_source_size,
        "IDXGISwapChain2::SetMaximumFrameLatency" is swap_chain2_set_maximum_frame_latency,
        "IDXGISwapChain2::GetMaximumFrameLatency" is swap_chain2_get_maximum_frame_latency,
        "IDXGISwapChain2::GetFrameLatencyWaitableObject" is swap_chain2_get_frame_latency_waitable_object,
        "IDXGISwapChain2::SetMatrixTransform" is swap_chain2_set_matrix_transform,
        "IDXGISwapChain2::GetMatrixTransform" is swap_chain2_get_matrix_transform,
        "IDXGISwapChain3::GetCurrentBackBufferIndex" is swap_chain3_get_current_back_buffer_index,
        "IDXGISwapChain3::CheckColorSpaceSupport" is swap_chain3_check_color_space_support,
        "IDXGISwapChain3::SetColorSpace1" is swap_chain3_set_color_space1,
        "IDXGISwapChain3::ResizeBuffers1" is swap_chain3_resize_buffers1,
        "IDXGISwapChain4::SetHDRMetaData" is swap_chain4_set_hdr_meta_data,
    }
    SwapChainMediaTable of "IDXGISwapChainMedia" {
        "IDXGISwapChainMedia::GetFrameStatisticsMedia" is swap_chain_media_get_frame_statistics_media,
        "IDXGISwapChainMedia::SetPresentDuration" is swap_chain_media_set_present_duration,
        "IDXGISwapChainMedia::CheckPresentDurationSupport" is swap_chain_media_check_present_duration_support,
    }
    GraphicsAnalysisTable of "IDXGraphicsAnalysis" {
        "IDXGraphicsAnalysis::BeginCapture" is graphics_analysis_begin_capture,
        "IDXGraphicsAnalysis::EndCapture" is graphics_analysis_end_capture,
    }
};

/// The library's exports, as C calls them.
#[derive(Clone, Copy)]
pub struct Library {
    pub create_dxgi_factory: unsafe extern "system" fn(*const u8, *mut Raw) -> i32,
    pub create_dxgi_factory1: unsafe extern "system" fn(*const u8, *mut Raw) -> i32,
    pub create_dxgi_factory2: unsafe extern "system" fn(u32, *const u8, *mut Raw) -> i32,
    pub dxgi_declare_adapter_removal_support: unsafe extern "system" fn() -> i32,
    pub dxgi_disable_v_blank_virtualization: unsafe extern "system" fn() -> i32,
    pub dxgi_get_debug_interface1: unsafe extern "system" fn(u32, *const u8, *mut Raw) -> i32,
}
