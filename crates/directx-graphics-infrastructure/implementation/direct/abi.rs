//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The C tables of this API's interfaces, and its library's exports.

use wcontainers_component_object_model_direct as component_object_model_direct;

use wcontainers_component_object_model_direct::{Interface, Raw, UnknownTable};

/// `IDXGIAdapter`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub struct AdapterTable {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub adapter_enum_outputs: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub adapter_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub adapter_check_interface_support: unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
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
pub struct Adapter1Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub adapter_enum_outputs: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub adapter_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub adapter_check_interface_support: unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub adapter1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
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
pub struct Adapter2Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub adapter_enum_outputs: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub adapter_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub adapter_check_interface_support: unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub adapter1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub adapter2_get_desc2: unsafe extern "system" fn(Raw, *mut u8) -> i32,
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
pub struct Adapter3Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub adapter_enum_outputs: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub adapter_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub adapter_check_interface_support: unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub adapter1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub adapter2_get_desc2: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub adapter3_register_hardware_content_protection_teardown_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub adapter3_unregister_hardware_content_protection_teardown_status:
        unsafe extern "system" fn(Raw, u32),
    pub adapter3_query_video_memory_info: unsafe extern "system" fn(Raw, u32, i32, *mut u8) -> i32,
    pub adapter3_set_video_memory_reservation: unsafe extern "system" fn(Raw, u32, i32, u64) -> i32,
    pub adapter3_register_video_memory_budget_change_notification_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub adapter3_unregister_video_memory_budget_change_notification:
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
pub struct Adapter4Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub adapter_enum_outputs: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub adapter_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub adapter_check_interface_support: unsafe extern "system" fn(Raw, *const u8, *mut u8) -> i32,
    pub adapter1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub adapter2_get_desc2: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub adapter3_register_hardware_content_protection_teardown_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub adapter3_unregister_hardware_content_protection_teardown_status:
        unsafe extern "system" fn(Raw, u32),
    pub adapter3_query_video_memory_info: unsafe extern "system" fn(Raw, u32, i32, *mut u8) -> i32,
    pub adapter3_set_video_memory_reservation: unsafe extern "system" fn(Raw, u32, i32, u64) -> i32,
    pub adapter3_register_video_memory_budget_change_notification_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub adapter3_unregister_video_memory_budget_change_notification:
        unsafe extern "system" fn(Raw, u32),
    pub adapter4_get_desc3: unsafe extern "system" fn(Raw, *mut u8) -> i32,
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
pub struct DebugTable {
    pub unknown: UnknownTable,
    pub debug_report_live_objects:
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
pub struct Debug1Table {
    pub unknown: UnknownTable,
    pub debug_report_live_objects:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32) -> i32,
    pub debug1_enable_leak_tracking_for_thread: unsafe extern "system" fn(Raw),
    pub debug1_disable_leak_tracking_for_thread: unsafe extern "system" fn(Raw),
    pub debug1_is_leak_tracking_enabled_for_thread: unsafe extern "system" fn(Raw) -> i32,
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
pub struct DecodeSwapChainTable {
    pub unknown: UnknownTable,
    pub decode_swap_chain_present_buffer: unsafe extern "system" fn(Raw, u32, u32, u32) -> i32,
    pub decode_swap_chain_set_source_rect: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub decode_swap_chain_set_target_rect: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub decode_swap_chain_set_dest_size: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub decode_swap_chain_get_source_rect: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub decode_swap_chain_get_target_rect: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub decode_swap_chain_get_dest_size: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub decode_swap_chain_set_color_space: unsafe extern "system" fn(Raw, i32) -> i32,
    pub decode_swap_chain_get_color_space: unsafe extern "system" fn(Raw) -> i32,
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
pub struct DeviceTable {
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
pub struct Device1Table {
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
pub struct Device2Table {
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
pub struct Device3Table {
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
pub struct DeviceSubObjectTable {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_sub_object_get_device: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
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
pub struct DisplayControlTable {
    pub unknown: UnknownTable,
    pub display_control_is_stereo_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub display_control_set_stereo_enabled: unsafe extern "system" fn(Raw, i32),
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
pub struct FactoryTable {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub factory_create_swap_chain: unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub factory_create_software_adapter: unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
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
pub struct Factory1Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub factory_create_swap_chain: unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub factory_create_software_adapter: unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
    pub factory1_enum_adapters1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub factory1_is_current: unsafe extern "system" fn(Raw) -> i32,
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
pub struct Factory2Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub factory_create_swap_chain: unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub factory_create_software_adapter: unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
    pub factory1_enum_adapters1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub factory1_is_current: unsafe extern "system" fn(Raw) -> i32,
    pub factory2_is_windowed_stereo_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub factory2_create_swap_chain_for_hwnd:
        unsafe extern "system" fn(Raw, Raw, usize, *const u8, *const u8, Raw, *mut Raw) -> i32,
    pub factory2_create_swap_chain_for_core_window:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub factory2_get_shared_resource_adapter_luid:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_register_stereo_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub factory2_register_stereo_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_unregister_stereo_status: unsafe extern "system" fn(Raw, u32),
    pub factory2_register_occlusion_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub factory2_register_occlusion_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_unregister_occlusion_status: unsafe extern "system" fn(Raw, u32),
    pub factory2_create_swap_chain_for_composition:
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
pub struct Factory3Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub factory_create_swap_chain: unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub factory_create_software_adapter: unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
    pub factory1_enum_adapters1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub factory1_is_current: unsafe extern "system" fn(Raw) -> i32,
    pub factory2_is_windowed_stereo_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub factory2_create_swap_chain_for_hwnd:
        unsafe extern "system" fn(Raw, Raw, usize, *const u8, *const u8, Raw, *mut Raw) -> i32,
    pub factory2_create_swap_chain_for_core_window:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub factory2_get_shared_resource_adapter_luid:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_register_stereo_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub factory2_register_stereo_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_unregister_stereo_status: unsafe extern "system" fn(Raw, u32),
    pub factory2_register_occlusion_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub factory2_register_occlusion_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_unregister_occlusion_status: unsafe extern "system" fn(Raw, u32),
    pub factory2_create_swap_chain_for_composition:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub factory3_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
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
pub struct Factory4Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub factory_create_swap_chain: unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub factory_create_software_adapter: unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
    pub factory1_enum_adapters1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub factory1_is_current: unsafe extern "system" fn(Raw) -> i32,
    pub factory2_is_windowed_stereo_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub factory2_create_swap_chain_for_hwnd:
        unsafe extern "system" fn(Raw, Raw, usize, *const u8, *const u8, Raw, *mut Raw) -> i32,
    pub factory2_create_swap_chain_for_core_window:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub factory2_get_shared_resource_adapter_luid:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_register_stereo_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub factory2_register_stereo_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_unregister_stereo_status: unsafe extern "system" fn(Raw, u32),
    pub factory2_register_occlusion_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub factory2_register_occlusion_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_unregister_occlusion_status: unsafe extern "system" fn(Raw, u32),
    pub factory2_create_swap_chain_for_composition:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub factory3_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub factory4_enum_adapter_by_luid: unsafe extern "system" fn(Raw, u64, *mut u8, *mut u8) -> i32,
    pub factory4_enum_warp_adapter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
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
pub struct Factory5Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub factory_create_swap_chain: unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub factory_create_software_adapter: unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
    pub factory1_enum_adapters1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub factory1_is_current: unsafe extern "system" fn(Raw) -> i32,
    pub factory2_is_windowed_stereo_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub factory2_create_swap_chain_for_hwnd:
        unsafe extern "system" fn(Raw, Raw, usize, *const u8, *const u8, Raw, *mut Raw) -> i32,
    pub factory2_create_swap_chain_for_core_window:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub factory2_get_shared_resource_adapter_luid:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_register_stereo_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub factory2_register_stereo_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_unregister_stereo_status: unsafe extern "system" fn(Raw, u32),
    pub factory2_register_occlusion_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub factory2_register_occlusion_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_unregister_occlusion_status: unsafe extern "system" fn(Raw, u32),
    pub factory2_create_swap_chain_for_composition:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub factory3_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub factory4_enum_adapter_by_luid: unsafe extern "system" fn(Raw, u64, *mut u8, *mut u8) -> i32,
    pub factory4_enum_warp_adapter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub factory5_check_feature_support: unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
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
pub struct Factory6Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub factory_create_swap_chain: unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub factory_create_software_adapter: unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
    pub factory1_enum_adapters1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub factory1_is_current: unsafe extern "system" fn(Raw) -> i32,
    pub factory2_is_windowed_stereo_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub factory2_create_swap_chain_for_hwnd:
        unsafe extern "system" fn(Raw, Raw, usize, *const u8, *const u8, Raw, *mut Raw) -> i32,
    pub factory2_create_swap_chain_for_core_window:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub factory2_get_shared_resource_adapter_luid:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_register_stereo_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub factory2_register_stereo_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_unregister_stereo_status: unsafe extern "system" fn(Raw, u32),
    pub factory2_register_occlusion_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub factory2_register_occlusion_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_unregister_occlusion_status: unsafe extern "system" fn(Raw, u32),
    pub factory2_create_swap_chain_for_composition:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub factory3_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub factory4_enum_adapter_by_luid: unsafe extern "system" fn(Raw, u64, *mut u8, *mut u8) -> i32,
    pub factory4_enum_warp_adapter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub factory5_check_feature_support: unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub factory6_enum_adapter_by_gpu_preference:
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
pub struct Factory7Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub factory_enum_adapters: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub factory_make_window_association: unsafe extern "system" fn(Raw, usize, u32) -> i32,
    pub factory_get_window_association: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub factory_create_swap_chain: unsafe extern "system" fn(Raw, Raw, *const u8, *mut Raw) -> i32,
    pub factory_create_software_adapter: unsafe extern "system" fn(Raw, usize, *mut Raw) -> i32,
    pub factory1_enum_adapters1: unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32,
    pub factory1_is_current: unsafe extern "system" fn(Raw) -> i32,
    pub factory2_is_windowed_stereo_enabled: unsafe extern "system" fn(Raw) -> i32,
    pub factory2_create_swap_chain_for_hwnd:
        unsafe extern "system" fn(Raw, Raw, usize, *const u8, *const u8, Raw, *mut Raw) -> i32,
    pub factory2_create_swap_chain_for_core_window:
        unsafe extern "system" fn(Raw, Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub factory2_get_shared_resource_adapter_luid:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_register_stereo_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub factory2_register_stereo_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_unregister_stereo_status: unsafe extern "system" fn(Raw, u32),
    pub factory2_register_occlusion_status_window:
        unsafe extern "system" fn(Raw, usize, u32, *mut u8) -> i32,
    pub factory2_register_occlusion_status_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory2_unregister_occlusion_status: unsafe extern "system" fn(Raw, u32),
    pub factory2_create_swap_chain_for_composition:
        unsafe extern "system" fn(Raw, Raw, *const u8, Raw, *mut Raw) -> i32,
    pub factory3_get_creation_flags: unsafe extern "system" fn(Raw) -> u32,
    pub factory4_enum_adapter_by_luid: unsafe extern "system" fn(Raw, u64, *mut u8, *mut u8) -> i32,
    pub factory4_enum_warp_adapter: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub factory5_check_feature_support: unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub factory6_enum_adapter_by_gpu_preference:
        unsafe extern "system" fn(Raw, u32, i32, *const u8, *mut Raw) -> i32,
    pub factory7_register_adapters_changed_event:
        unsafe extern "system" fn(Raw, usize, *mut u8) -> i32,
    pub factory7_unregister_adapters_changed_event: unsafe extern "system" fn(Raw, u32) -> i32,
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
pub struct FactoryMediaTable {
    pub unknown: UnknownTable,
    pub factory_media_create_swap_chain_for_composition_surface_handle:
        unsafe extern "system" fn(Raw, Raw, usize, *const u8, Raw, *mut Raw) -> i32,
    pub factory_media_create_decode_swap_chain_for_composition_surface_handle:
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
pub struct InfoQueueTable {
    pub unknown: UnknownTable,
    pub info_queue_set_message_count_limit:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, u64) -> i32,
    pub info_queue_clear_stored_messages:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi),
    pub info_queue_get_message: unsafe extern "system" fn(
        Raw,
        component_object_model_direct::GuidAbi,
        u64,
        *mut u8,
        *mut u8,
    ) -> i32,
    pub info_queue_get_num_stored_messages_allowed_by_retrieval_filters:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u64,
    pub info_queue_get_num_stored_messages:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u64,
    pub info_queue_get_num_messages_discarded_by_message_count_limit:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u64,
    pub info_queue_get_message_count_limit:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u64,
    pub info_queue_get_num_messages_allowed_by_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u64,
    pub info_queue_get_num_messages_denied_by_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u64,
    pub info_queue_add_storage_filter_entries:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, *mut u8) -> i32,
    pub info_queue_get_storage_filter: unsafe extern "system" fn(
        Raw,
        component_object_model_direct::GuidAbi,
        *mut u8,
        *mut u8,
    ) -> i32,
    pub info_queue_clear_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi),
    pub info_queue_push_empty_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> i32,
    pub info_queue_push_deny_all_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> i32,
    pub info_queue_push_copy_of_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> i32,
    pub info_queue_push_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, *mut u8) -> i32,
    pub info_queue_pop_storage_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi),
    pub info_queue_get_storage_filter_stack_size:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u32,
    pub info_queue_add_retrieval_filter_entries:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, *mut u8) -> i32,
    pub info_queue_get_retrieval_filter: unsafe extern "system" fn(
        Raw,
        component_object_model_direct::GuidAbi,
        *mut u8,
        *mut u8,
    ) -> i32,
    pub info_queue_clear_retrieval_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi),
    pub info_queue_push_empty_retrieval_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> i32,
    pub info_queue_push_deny_all_retrieval_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> i32,
    pub info_queue_push_copy_of_retrieval_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> i32,
    pub info_queue_push_retrieval_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, *mut u8) -> i32,
    pub info_queue_pop_retrieval_filter:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi),
    pub info_queue_get_retrieval_filter_stack_size:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi) -> u32,
    pub info_queue_add_message: unsafe extern "system" fn(
        Raw,
        component_object_model_direct::GuidAbi,
        i32,
        i32,
        i32,
        *const u8,
    ) -> i32,
    pub info_queue_add_application_message: unsafe extern "system" fn(Raw, i32, *const u8) -> i32,
    pub info_queue_set_break_on_category:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32, i32) -> i32,
    pub info_queue_set_break_on_severity:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32, i32) -> i32,
    pub info_queue_set_break_on_id:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32, i32) -> i32,
    pub info_queue_get_break_on_category:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32) -> i32,
    pub info_queue_get_break_on_severity:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32) -> i32,
    pub info_queue_get_break_on_id:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32) -> i32,
    pub info_queue_set_mute_debug_output:
        unsafe extern "system" fn(Raw, component_object_model_direct::GuidAbi, i32),
    pub info_queue_get_mute_debug_output:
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
pub struct KeyedMutexTable {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_sub_object_get_device: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub keyed_mutex_acquire_sync: unsafe extern "system" fn(Raw, u64, u32) -> i32,
    pub keyed_mutex_release_sync: unsafe extern "system" fn(Raw, u64) -> i32,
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
pub struct ObjectTable {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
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
pub struct OutputTable {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub output_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_get_display_mode_list:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub output_find_closest_matching_mode:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub output_wait_for_v_blank: unsafe extern "system" fn(Raw) -> i32,
    pub output_take_ownership: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub output_release_ownership: unsafe extern "system" fn(Raw),
    pub output_get_gamma_control_capabilities: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_set_gamma_control: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub output_get_gamma_control: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_set_display_surface: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output_get_display_surface_data: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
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
pub struct Output1Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub output_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_get_display_mode_list:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub output_find_closest_matching_mode:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub output_wait_for_v_blank: unsafe extern "system" fn(Raw) -> i32,
    pub output_take_ownership: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub output_release_ownership: unsafe extern "system" fn(Raw),
    pub output_get_gamma_control_capabilities: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_set_gamma_control: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub output_get_gamma_control: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_set_display_surface: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output_get_display_surface_data: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output1_get_display_mode_list1:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub output1_find_closest_matching_mode1:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub output1_get_display_surface_data1: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output1_duplicate_output: unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32,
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
pub struct Output2Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub output_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_get_display_mode_list:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub output_find_closest_matching_mode:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub output_wait_for_v_blank: unsafe extern "system" fn(Raw) -> i32,
    pub output_take_ownership: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub output_release_ownership: unsafe extern "system" fn(Raw),
    pub output_get_gamma_control_capabilities: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_set_gamma_control: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub output_get_gamma_control: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_set_display_surface: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output_get_display_surface_data: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output1_get_display_mode_list1:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub output1_find_closest_matching_mode1:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub output1_get_display_surface_data1: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output1_duplicate_output: unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32,
    pub output2_supports_overlays: unsafe extern "system" fn(Raw) -> i32,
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
pub struct Output3Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub output_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_get_display_mode_list:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub output_find_closest_matching_mode:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub output_wait_for_v_blank: unsafe extern "system" fn(Raw) -> i32,
    pub output_take_ownership: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub output_release_ownership: unsafe extern "system" fn(Raw),
    pub output_get_gamma_control_capabilities: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_set_gamma_control: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub output_get_gamma_control: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_set_display_surface: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output_get_display_surface_data: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output1_get_display_mode_list1:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub output1_find_closest_matching_mode1:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub output1_get_display_surface_data1: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output1_duplicate_output: unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32,
    pub output2_supports_overlays: unsafe extern "system" fn(Raw) -> i32,
    pub output3_check_overlay_support: unsafe extern "system" fn(Raw, i32, Raw, *mut u8) -> i32,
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
pub struct Output4Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub output_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_get_display_mode_list:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub output_find_closest_matching_mode:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub output_wait_for_v_blank: unsafe extern "system" fn(Raw) -> i32,
    pub output_take_ownership: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub output_release_ownership: unsafe extern "system" fn(Raw),
    pub output_get_gamma_control_capabilities: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_set_gamma_control: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub output_get_gamma_control: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_set_display_surface: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output_get_display_surface_data: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output1_get_display_mode_list1:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub output1_find_closest_matching_mode1:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub output1_get_display_surface_data1: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output1_duplicate_output: unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32,
    pub output2_supports_overlays: unsafe extern "system" fn(Raw) -> i32,
    pub output3_check_overlay_support: unsafe extern "system" fn(Raw, i32, Raw, *mut u8) -> i32,
    pub output4_check_overlay_color_space_support:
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
pub struct Output5Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub output_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_get_display_mode_list:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub output_find_closest_matching_mode:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub output_wait_for_v_blank: unsafe extern "system" fn(Raw) -> i32,
    pub output_take_ownership: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub output_release_ownership: unsafe extern "system" fn(Raw),
    pub output_get_gamma_control_capabilities: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_set_gamma_control: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub output_get_gamma_control: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_set_display_surface: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output_get_display_surface_data: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output1_get_display_mode_list1:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub output1_find_closest_matching_mode1:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub output1_get_display_surface_data1: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output1_duplicate_output: unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32,
    pub output2_supports_overlays: unsafe extern "system" fn(Raw) -> i32,
    pub output3_check_overlay_support: unsafe extern "system" fn(Raw, i32, Raw, *mut u8) -> i32,
    pub output4_check_overlay_color_space_support:
        unsafe extern "system" fn(Raw, i32, i32, Raw, *mut u8) -> i32,
    pub output5_duplicate_output1:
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
pub struct Output6Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub output_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_get_display_mode_list:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub output_find_closest_matching_mode:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub output_wait_for_v_blank: unsafe extern "system" fn(Raw) -> i32,
    pub output_take_ownership: unsafe extern "system" fn(Raw, Raw, i32) -> i32,
    pub output_release_ownership: unsafe extern "system" fn(Raw),
    pub output_get_gamma_control_capabilities: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_set_gamma_control: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub output_get_gamma_control: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_set_display_surface: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output_get_display_surface_data: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output1_get_display_mode_list1:
        unsafe extern "system" fn(Raw, i32, u32, *mut u8, *mut u8) -> i32,
    pub output1_find_closest_matching_mode1:
        unsafe extern "system" fn(Raw, *const u8, *mut u8, Raw) -> i32,
    pub output1_get_display_surface_data1: unsafe extern "system" fn(Raw, Raw) -> i32,
    pub output1_duplicate_output: unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32,
    pub output2_supports_overlays: unsafe extern "system" fn(Raw) -> i32,
    pub output3_check_overlay_support: unsafe extern "system" fn(Raw, i32, Raw, *mut u8) -> i32,
    pub output4_check_overlay_color_space_support:
        unsafe extern "system" fn(Raw, i32, i32, Raw, *mut u8) -> i32,
    pub output5_duplicate_output1:
        unsafe extern "system" fn(Raw, Raw, u32, u32, *const u8, *mut Raw) -> i32,
    pub output6_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output6_check_hardware_composition_support: unsafe extern "system" fn(Raw, *mut u8) -> i32,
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
pub struct OutputDuplicationTable {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub output_duplication_get_desc: unsafe extern "system" fn(Raw, *mut u8),
    pub output_duplication_acquire_next_frame:
        unsafe extern "system" fn(Raw, u32, *mut u8, *mut Raw) -> i32,
    pub output_duplication_get_frame_dirty_rects:
        unsafe extern "system" fn(Raw, u32, *mut u8, *mut u8) -> i32,
    pub output_duplication_get_frame_move_rects:
        unsafe extern "system" fn(Raw, u32, *mut u8, *mut u8) -> i32,
    pub output_duplication_get_frame_pointer_shape:
        unsafe extern "system" fn(Raw, u32, *mut u8, *mut u8, *mut u8) -> i32,
    pub output_duplication_map_desktop_surface: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub output_duplication_un_map_desktop_surface: unsafe extern "system" fn(Raw) -> i32,
    pub output_duplication_release_frame: unsafe extern "system" fn(Raw) -> i32,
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
pub struct ResourceTable {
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
pub struct SurfaceTable {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_sub_object_get_device: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub surface_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub surface_map: unsafe extern "system" fn(Raw, *mut u8, u32) -> i32,
    pub surface_unmap: unsafe extern "system" fn(Raw) -> i32,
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
pub struct Surface1Table {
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
pub struct SwapChainTable {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_sub_object_get_device: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub swap_chain_present: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub swap_chain_get_buffer: unsafe extern "system" fn(Raw, u32, *const u8, *mut Raw) -> i32,
    pub swap_chain_set_fullscreen_state: unsafe extern "system" fn(Raw, i32, Raw) -> i32,
    pub swap_chain_get_fullscreen_state: unsafe extern "system" fn(Raw, *mut u8, *mut Raw) -> i32,
    pub swap_chain_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain_resize_buffers: unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32) -> i32,
    pub swap_chain_resize_target: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub swap_chain_get_containing_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub swap_chain_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain_get_last_present_count: unsafe extern "system" fn(Raw, *mut u8) -> i32,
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
pub struct SwapChain1Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_sub_object_get_device: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub swap_chain_present: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub swap_chain_get_buffer: unsafe extern "system" fn(Raw, u32, *const u8, *mut Raw) -> i32,
    pub swap_chain_set_fullscreen_state: unsafe extern "system" fn(Raw, i32, Raw) -> i32,
    pub swap_chain_get_fullscreen_state: unsafe extern "system" fn(Raw, *mut u8, *mut Raw) -> i32,
    pub swap_chain_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain_resize_buffers: unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32) -> i32,
    pub swap_chain_resize_target: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub swap_chain_get_containing_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub swap_chain_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain_get_last_present_count: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_fullscreen_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_hwnd: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_core_window: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub swap_chain1_present1: unsafe extern "system" fn(Raw, u32, u32, *mut u8) -> i32,
    pub swap_chain1_is_temporary_mono_supported: unsafe extern "system" fn(Raw) -> i32,
    pub swap_chain1_get_restrict_to_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub swap_chain1_set_background_color: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub swap_chain1_get_background_color: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_set_rotation: unsafe extern "system" fn(Raw, i32) -> i32,
    pub swap_chain1_get_rotation: unsafe extern "system" fn(Raw, *mut u8) -> i32,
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
pub struct SwapChain2Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_sub_object_get_device: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub swap_chain_present: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub swap_chain_get_buffer: unsafe extern "system" fn(Raw, u32, *const u8, *mut Raw) -> i32,
    pub swap_chain_set_fullscreen_state: unsafe extern "system" fn(Raw, i32, Raw) -> i32,
    pub swap_chain_get_fullscreen_state: unsafe extern "system" fn(Raw, *mut u8, *mut Raw) -> i32,
    pub swap_chain_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain_resize_buffers: unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32) -> i32,
    pub swap_chain_resize_target: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub swap_chain_get_containing_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub swap_chain_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain_get_last_present_count: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_fullscreen_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_hwnd: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_core_window: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub swap_chain1_present1: unsafe extern "system" fn(Raw, u32, u32, *mut u8) -> i32,
    pub swap_chain1_is_temporary_mono_supported: unsafe extern "system" fn(Raw) -> i32,
    pub swap_chain1_get_restrict_to_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub swap_chain1_set_background_color: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub swap_chain1_get_background_color: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_set_rotation: unsafe extern "system" fn(Raw, i32) -> i32,
    pub swap_chain1_get_rotation: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain2_set_source_size: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub swap_chain2_get_source_size: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub swap_chain2_set_maximum_frame_latency: unsafe extern "system" fn(Raw, u32) -> i32,
    pub swap_chain2_get_maximum_frame_latency: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain2_get_frame_latency_waitable_object: unsafe extern "system" fn(Raw) -> usize,
    pub swap_chain2_set_matrix_transform: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub swap_chain2_get_matrix_transform: unsafe extern "system" fn(Raw, *mut u8) -> i32,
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
pub struct SwapChain3Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_sub_object_get_device: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub swap_chain_present: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub swap_chain_get_buffer: unsafe extern "system" fn(Raw, u32, *const u8, *mut Raw) -> i32,
    pub swap_chain_set_fullscreen_state: unsafe extern "system" fn(Raw, i32, Raw) -> i32,
    pub swap_chain_get_fullscreen_state: unsafe extern "system" fn(Raw, *mut u8, *mut Raw) -> i32,
    pub swap_chain_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain_resize_buffers: unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32) -> i32,
    pub swap_chain_resize_target: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub swap_chain_get_containing_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub swap_chain_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain_get_last_present_count: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_fullscreen_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_hwnd: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_core_window: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub swap_chain1_present1: unsafe extern "system" fn(Raw, u32, u32, *mut u8) -> i32,
    pub swap_chain1_is_temporary_mono_supported: unsafe extern "system" fn(Raw) -> i32,
    pub swap_chain1_get_restrict_to_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub swap_chain1_set_background_color: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub swap_chain1_get_background_color: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_set_rotation: unsafe extern "system" fn(Raw, i32) -> i32,
    pub swap_chain1_get_rotation: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain2_set_source_size: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub swap_chain2_get_source_size: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub swap_chain2_set_maximum_frame_latency: unsafe extern "system" fn(Raw, u32) -> i32,
    pub swap_chain2_get_maximum_frame_latency: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain2_get_frame_latency_waitable_object: unsafe extern "system" fn(Raw) -> usize,
    pub swap_chain2_set_matrix_transform: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub swap_chain2_get_matrix_transform: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain3_get_current_back_buffer_index: unsafe extern "system" fn(Raw) -> u32,
    pub swap_chain3_check_color_space_support: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub swap_chain3_set_color_space1: unsafe extern "system" fn(Raw, i32) -> i32,
    pub swap_chain3_resize_buffers1:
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
pub struct SwapChain4Table {
    pub unknown: UnknownTable,
    pub object_set_private_data: unsafe extern "system" fn(Raw, *const u8, u32, *const u8) -> i32,
    pub object_set_private_data_interface: unsafe extern "system" fn(Raw, *const u8, Raw) -> i32,
    pub object_get_private_data: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub object_get_parent: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub device_sub_object_get_device: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub swap_chain_present: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub swap_chain_get_buffer: unsafe extern "system" fn(Raw, u32, *const u8, *mut Raw) -> i32,
    pub swap_chain_set_fullscreen_state: unsafe extern "system" fn(Raw, i32, Raw) -> i32,
    pub swap_chain_get_fullscreen_state: unsafe extern "system" fn(Raw, *mut u8, *mut Raw) -> i32,
    pub swap_chain_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain_resize_buffers: unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32) -> i32,
    pub swap_chain_resize_target: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub swap_chain_get_containing_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub swap_chain_get_frame_statistics: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain_get_last_present_count: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_desc1: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_fullscreen_desc: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_hwnd: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_get_core_window: unsafe extern "system" fn(Raw, *const u8, *mut Raw) -> i32,
    pub swap_chain1_present1: unsafe extern "system" fn(Raw, u32, u32, *mut u8) -> i32,
    pub swap_chain1_is_temporary_mono_supported: unsafe extern "system" fn(Raw) -> i32,
    pub swap_chain1_get_restrict_to_output: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
    pub swap_chain1_set_background_color: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub swap_chain1_get_background_color: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain1_set_rotation: unsafe extern "system" fn(Raw, i32) -> i32,
    pub swap_chain1_get_rotation: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain2_set_source_size: unsafe extern "system" fn(Raw, u32, u32) -> i32,
    pub swap_chain2_get_source_size: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub swap_chain2_set_maximum_frame_latency: unsafe extern "system" fn(Raw, u32) -> i32,
    pub swap_chain2_get_maximum_frame_latency: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain2_get_frame_latency_waitable_object: unsafe extern "system" fn(Raw) -> usize,
    pub swap_chain2_set_matrix_transform: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub swap_chain2_get_matrix_transform: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain3_get_current_back_buffer_index: unsafe extern "system" fn(Raw) -> u32,
    pub swap_chain3_check_color_space_support: unsafe extern "system" fn(Raw, i32, *mut u8) -> i32,
    pub swap_chain3_set_color_space1: unsafe extern "system" fn(Raw, i32) -> i32,
    pub swap_chain3_resize_buffers1:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32, *mut u8, *mut u8) -> i32,
    pub swap_chain4_set_hdr_meta_data: unsafe extern "system" fn(Raw, i32, u32, *const u8) -> i32,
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
pub struct SwapChainMediaTable {
    pub unknown: UnknownTable,
    pub swap_chain_media_get_frame_statistics_media: unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub swap_chain_media_set_present_duration: unsafe extern "system" fn(Raw, u32) -> i32,
    pub swap_chain_media_check_present_duration_support:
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
pub struct GraphicsAnalysisTable {
    pub unknown: UnknownTable,
    pub graphics_analysis_begin_capture: unsafe extern "system" fn(Raw),
    pub graphics_analysis_end_capture: unsafe extern "system" fn(Raw),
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

/// Where each entry of each table lies: the table's interface, the method's documented path, and how many bytes into the table it is.
/// The C between the glues (tests/documented) says where the header puts each.
pub const ENTRIES: &[(&str, &str, usize)] = &[
    (
        "IDXGIAdapter",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(AdapterTable, object_set_private_data),
    ),
    (
        "IDXGIAdapter",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(AdapterTable, object_set_private_data_interface),
    ),
    (
        "IDXGIAdapter",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(AdapterTable, object_get_private_data),
    ),
    (
        "IDXGIAdapter",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(AdapterTable, object_get_parent),
    ),
    (
        "IDXGIAdapter",
        "IDXGIAdapter::EnumOutputs",
        core::mem::offset_of!(AdapterTable, adapter_enum_outputs),
    ),
    (
        "IDXGIAdapter",
        "IDXGIAdapter::GetDesc",
        core::mem::offset_of!(AdapterTable, adapter_get_desc),
    ),
    (
        "IDXGIAdapter",
        "IDXGIAdapter::CheckInterfaceSupport",
        core::mem::offset_of!(AdapterTable, adapter_check_interface_support),
    ),
    (
        "IDXGIAdapter1",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Adapter1Table, object_set_private_data),
    ),
    (
        "IDXGIAdapter1",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Adapter1Table, object_set_private_data_interface),
    ),
    (
        "IDXGIAdapter1",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Adapter1Table, object_get_private_data),
    ),
    (
        "IDXGIAdapter1",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Adapter1Table, object_get_parent),
    ),
    (
        "IDXGIAdapter1",
        "IDXGIAdapter::EnumOutputs",
        core::mem::offset_of!(Adapter1Table, adapter_enum_outputs),
    ),
    (
        "IDXGIAdapter1",
        "IDXGIAdapter::GetDesc",
        core::mem::offset_of!(Adapter1Table, adapter_get_desc),
    ),
    (
        "IDXGIAdapter1",
        "IDXGIAdapter::CheckInterfaceSupport",
        core::mem::offset_of!(Adapter1Table, adapter_check_interface_support),
    ),
    (
        "IDXGIAdapter1",
        "IDXGIAdapter1::GetDesc1",
        core::mem::offset_of!(Adapter1Table, adapter1_get_desc1),
    ),
    (
        "IDXGIAdapter2",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Adapter2Table, object_set_private_data),
    ),
    (
        "IDXGIAdapter2",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Adapter2Table, object_set_private_data_interface),
    ),
    (
        "IDXGIAdapter2",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Adapter2Table, object_get_private_data),
    ),
    (
        "IDXGIAdapter2",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Adapter2Table, object_get_parent),
    ),
    (
        "IDXGIAdapter2",
        "IDXGIAdapter::EnumOutputs",
        core::mem::offset_of!(Adapter2Table, adapter_enum_outputs),
    ),
    (
        "IDXGIAdapter2",
        "IDXGIAdapter::GetDesc",
        core::mem::offset_of!(Adapter2Table, adapter_get_desc),
    ),
    (
        "IDXGIAdapter2",
        "IDXGIAdapter::CheckInterfaceSupport",
        core::mem::offset_of!(Adapter2Table, adapter_check_interface_support),
    ),
    (
        "IDXGIAdapter2",
        "IDXGIAdapter1::GetDesc1",
        core::mem::offset_of!(Adapter2Table, adapter1_get_desc1),
    ),
    (
        "IDXGIAdapter2",
        "IDXGIAdapter2::GetDesc2",
        core::mem::offset_of!(Adapter2Table, adapter2_get_desc2),
    ),
    (
        "IDXGIAdapter3",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Adapter3Table, object_set_private_data),
    ),
    (
        "IDXGIAdapter3",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Adapter3Table, object_set_private_data_interface),
    ),
    (
        "IDXGIAdapter3",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Adapter3Table, object_get_private_data),
    ),
    (
        "IDXGIAdapter3",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Adapter3Table, object_get_parent),
    ),
    (
        "IDXGIAdapter3",
        "IDXGIAdapter::EnumOutputs",
        core::mem::offset_of!(Adapter3Table, adapter_enum_outputs),
    ),
    (
        "IDXGIAdapter3",
        "IDXGIAdapter::GetDesc",
        core::mem::offset_of!(Adapter3Table, adapter_get_desc),
    ),
    (
        "IDXGIAdapter3",
        "IDXGIAdapter::CheckInterfaceSupport",
        core::mem::offset_of!(Adapter3Table, adapter_check_interface_support),
    ),
    (
        "IDXGIAdapter3",
        "IDXGIAdapter1::GetDesc1",
        core::mem::offset_of!(Adapter3Table, adapter1_get_desc1),
    ),
    (
        "IDXGIAdapter3",
        "IDXGIAdapter2::GetDesc2",
        core::mem::offset_of!(Adapter3Table, adapter2_get_desc2),
    ),
    (
        "IDXGIAdapter3",
        "IDXGIAdapter3::RegisterHardwareContentProtectionTeardownStatusEvent",
        core::mem::offset_of!(
            Adapter3Table,
            adapter3_register_hardware_content_protection_teardown_status_event
        ),
    ),
    (
        "IDXGIAdapter3",
        "IDXGIAdapter3::UnregisterHardwareContentProtectionTeardownStatus",
        core::mem::offset_of!(
            Adapter3Table,
            adapter3_unregister_hardware_content_protection_teardown_status
        ),
    ),
    (
        "IDXGIAdapter3",
        "IDXGIAdapter3::QueryVideoMemoryInfo",
        core::mem::offset_of!(Adapter3Table, adapter3_query_video_memory_info),
    ),
    (
        "IDXGIAdapter3",
        "IDXGIAdapter3::SetVideoMemoryReservation",
        core::mem::offset_of!(Adapter3Table, adapter3_set_video_memory_reservation),
    ),
    (
        "IDXGIAdapter3",
        "IDXGIAdapter3::RegisterVideoMemoryBudgetChangeNotificationEvent",
        core::mem::offset_of!(
            Adapter3Table,
            adapter3_register_video_memory_budget_change_notification_event
        ),
    ),
    (
        "IDXGIAdapter3",
        "IDXGIAdapter3::UnregisterVideoMemoryBudgetChangeNotification",
        core::mem::offset_of!(
            Adapter3Table,
            adapter3_unregister_video_memory_budget_change_notification
        ),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Adapter4Table, object_set_private_data),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Adapter4Table, object_set_private_data_interface),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Adapter4Table, object_get_private_data),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Adapter4Table, object_get_parent),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIAdapter::EnumOutputs",
        core::mem::offset_of!(Adapter4Table, adapter_enum_outputs),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIAdapter::GetDesc",
        core::mem::offset_of!(Adapter4Table, adapter_get_desc),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIAdapter::CheckInterfaceSupport",
        core::mem::offset_of!(Adapter4Table, adapter_check_interface_support),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIAdapter1::GetDesc1",
        core::mem::offset_of!(Adapter4Table, adapter1_get_desc1),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIAdapter2::GetDesc2",
        core::mem::offset_of!(Adapter4Table, adapter2_get_desc2),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIAdapter3::RegisterHardwareContentProtectionTeardownStatusEvent",
        core::mem::offset_of!(
            Adapter4Table,
            adapter3_register_hardware_content_protection_teardown_status_event
        ),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIAdapter3::UnregisterHardwareContentProtectionTeardownStatus",
        core::mem::offset_of!(
            Adapter4Table,
            adapter3_unregister_hardware_content_protection_teardown_status
        ),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIAdapter3::QueryVideoMemoryInfo",
        core::mem::offset_of!(Adapter4Table, adapter3_query_video_memory_info),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIAdapter3::SetVideoMemoryReservation",
        core::mem::offset_of!(Adapter4Table, adapter3_set_video_memory_reservation),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIAdapter3::RegisterVideoMemoryBudgetChangeNotificationEvent",
        core::mem::offset_of!(
            Adapter4Table,
            adapter3_register_video_memory_budget_change_notification_event
        ),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIAdapter3::UnregisterVideoMemoryBudgetChangeNotification",
        core::mem::offset_of!(
            Adapter4Table,
            adapter3_unregister_video_memory_budget_change_notification
        ),
    ),
    (
        "IDXGIAdapter4",
        "IDXGIAdapter4::GetDesc3",
        core::mem::offset_of!(Adapter4Table, adapter4_get_desc3),
    ),
    (
        "IDXGIDebug",
        "IDXGIDebug::ReportLiveObjects",
        core::mem::offset_of!(DebugTable, debug_report_live_objects),
    ),
    (
        "IDXGIDebug1",
        "IDXGIDebug::ReportLiveObjects",
        core::mem::offset_of!(Debug1Table, debug_report_live_objects),
    ),
    (
        "IDXGIDebug1",
        "IDXGIDebug1::EnableLeakTrackingForThread",
        core::mem::offset_of!(Debug1Table, debug1_enable_leak_tracking_for_thread),
    ),
    (
        "IDXGIDebug1",
        "IDXGIDebug1::DisableLeakTrackingForThread",
        core::mem::offset_of!(Debug1Table, debug1_disable_leak_tracking_for_thread),
    ),
    (
        "IDXGIDebug1",
        "IDXGIDebug1::IsLeakTrackingEnabledForThread",
        core::mem::offset_of!(Debug1Table, debug1_is_leak_tracking_enabled_for_thread),
    ),
    (
        "IDXGIDecodeSwapChain",
        "IDXGIDecodeSwapChain::PresentBuffer",
        core::mem::offset_of!(DecodeSwapChainTable, decode_swap_chain_present_buffer),
    ),
    (
        "IDXGIDecodeSwapChain",
        "IDXGIDecodeSwapChain::SetSourceRect",
        core::mem::offset_of!(DecodeSwapChainTable, decode_swap_chain_set_source_rect),
    ),
    (
        "IDXGIDecodeSwapChain",
        "IDXGIDecodeSwapChain::SetTargetRect",
        core::mem::offset_of!(DecodeSwapChainTable, decode_swap_chain_set_target_rect),
    ),
    (
        "IDXGIDecodeSwapChain",
        "IDXGIDecodeSwapChain::SetDestSize",
        core::mem::offset_of!(DecodeSwapChainTable, decode_swap_chain_set_dest_size),
    ),
    (
        "IDXGIDecodeSwapChain",
        "IDXGIDecodeSwapChain::GetSourceRect",
        core::mem::offset_of!(DecodeSwapChainTable, decode_swap_chain_get_source_rect),
    ),
    (
        "IDXGIDecodeSwapChain",
        "IDXGIDecodeSwapChain::GetTargetRect",
        core::mem::offset_of!(DecodeSwapChainTable, decode_swap_chain_get_target_rect),
    ),
    (
        "IDXGIDecodeSwapChain",
        "IDXGIDecodeSwapChain::GetDestSize",
        core::mem::offset_of!(DecodeSwapChainTable, decode_swap_chain_get_dest_size),
    ),
    (
        "IDXGIDecodeSwapChain",
        "IDXGIDecodeSwapChain::SetColorSpace",
        core::mem::offset_of!(DecodeSwapChainTable, decode_swap_chain_set_color_space),
    ),
    (
        "IDXGIDecodeSwapChain",
        "IDXGIDecodeSwapChain::GetColorSpace",
        core::mem::offset_of!(DecodeSwapChainTable, decode_swap_chain_get_color_space),
    ),
    (
        "IDXGIDevice",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(DeviceTable, object_set_private_data),
    ),
    (
        "IDXGIDevice",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(DeviceTable, object_set_private_data_interface),
    ),
    (
        "IDXGIDevice",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(DeviceTable, object_get_private_data),
    ),
    (
        "IDXGIDevice",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(DeviceTable, object_get_parent),
    ),
    (
        "IDXGIDevice",
        "IDXGIDevice::GetAdapter",
        core::mem::offset_of!(DeviceTable, device_get_adapter),
    ),
    (
        "IDXGIDevice",
        "IDXGIDevice::CreateSurface",
        core::mem::offset_of!(DeviceTable, device_create_surface),
    ),
    (
        "IDXGIDevice",
        "IDXGIDevice::QueryResourceResidency",
        core::mem::offset_of!(DeviceTable, device_query_resource_residency),
    ),
    (
        "IDXGIDevice",
        "IDXGIDevice::SetGPUThreadPriority",
        core::mem::offset_of!(DeviceTable, device_set_gpu_thread_priority),
    ),
    (
        "IDXGIDevice",
        "IDXGIDevice::GetGPUThreadPriority",
        core::mem::offset_of!(DeviceTable, device_get_gpu_thread_priority),
    ),
    (
        "IDXGIDevice1",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Device1Table, object_set_private_data),
    ),
    (
        "IDXGIDevice1",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Device1Table, object_set_private_data_interface),
    ),
    (
        "IDXGIDevice1",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Device1Table, object_get_private_data),
    ),
    (
        "IDXGIDevice1",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Device1Table, object_get_parent),
    ),
    (
        "IDXGIDevice1",
        "IDXGIDevice::GetAdapter",
        core::mem::offset_of!(Device1Table, device_get_adapter),
    ),
    (
        "IDXGIDevice1",
        "IDXGIDevice::CreateSurface",
        core::mem::offset_of!(Device1Table, device_create_surface),
    ),
    (
        "IDXGIDevice1",
        "IDXGIDevice::QueryResourceResidency",
        core::mem::offset_of!(Device1Table, device_query_resource_residency),
    ),
    (
        "IDXGIDevice1",
        "IDXGIDevice::SetGPUThreadPriority",
        core::mem::offset_of!(Device1Table, device_set_gpu_thread_priority),
    ),
    (
        "IDXGIDevice1",
        "IDXGIDevice::GetGPUThreadPriority",
        core::mem::offset_of!(Device1Table, device_get_gpu_thread_priority),
    ),
    (
        "IDXGIDevice1",
        "IDXGIDevice1::SetMaximumFrameLatency",
        core::mem::offset_of!(Device1Table, device1_set_maximum_frame_latency),
    ),
    (
        "IDXGIDevice1",
        "IDXGIDevice1::GetMaximumFrameLatency",
        core::mem::offset_of!(Device1Table, device1_get_maximum_frame_latency),
    ),
    (
        "IDXGIDevice2",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Device2Table, object_set_private_data),
    ),
    (
        "IDXGIDevice2",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Device2Table, object_set_private_data_interface),
    ),
    (
        "IDXGIDevice2",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Device2Table, object_get_private_data),
    ),
    (
        "IDXGIDevice2",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Device2Table, object_get_parent),
    ),
    (
        "IDXGIDevice2",
        "IDXGIDevice::GetAdapter",
        core::mem::offset_of!(Device2Table, device_get_adapter),
    ),
    (
        "IDXGIDevice2",
        "IDXGIDevice::CreateSurface",
        core::mem::offset_of!(Device2Table, device_create_surface),
    ),
    (
        "IDXGIDevice2",
        "IDXGIDevice::QueryResourceResidency",
        core::mem::offset_of!(Device2Table, device_query_resource_residency),
    ),
    (
        "IDXGIDevice2",
        "IDXGIDevice::SetGPUThreadPriority",
        core::mem::offset_of!(Device2Table, device_set_gpu_thread_priority),
    ),
    (
        "IDXGIDevice2",
        "IDXGIDevice::GetGPUThreadPriority",
        core::mem::offset_of!(Device2Table, device_get_gpu_thread_priority),
    ),
    (
        "IDXGIDevice2",
        "IDXGIDevice1::SetMaximumFrameLatency",
        core::mem::offset_of!(Device2Table, device1_set_maximum_frame_latency),
    ),
    (
        "IDXGIDevice2",
        "IDXGIDevice1::GetMaximumFrameLatency",
        core::mem::offset_of!(Device2Table, device1_get_maximum_frame_latency),
    ),
    (
        "IDXGIDevice2",
        "IDXGIDevice2::OfferResources",
        core::mem::offset_of!(Device2Table, device2_offer_resources),
    ),
    (
        "IDXGIDevice2",
        "IDXGIDevice2::ReclaimResources",
        core::mem::offset_of!(Device2Table, device2_reclaim_resources),
    ),
    (
        "IDXGIDevice2",
        "IDXGIDevice2::EnqueueSetEvent",
        core::mem::offset_of!(Device2Table, device2_enqueue_set_event),
    ),
    (
        "IDXGIDevice3",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Device3Table, object_set_private_data),
    ),
    (
        "IDXGIDevice3",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Device3Table, object_set_private_data_interface),
    ),
    (
        "IDXGIDevice3",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Device3Table, object_get_private_data),
    ),
    (
        "IDXGIDevice3",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Device3Table, object_get_parent),
    ),
    (
        "IDXGIDevice3",
        "IDXGIDevice::GetAdapter",
        core::mem::offset_of!(Device3Table, device_get_adapter),
    ),
    (
        "IDXGIDevice3",
        "IDXGIDevice::CreateSurface",
        core::mem::offset_of!(Device3Table, device_create_surface),
    ),
    (
        "IDXGIDevice3",
        "IDXGIDevice::QueryResourceResidency",
        core::mem::offset_of!(Device3Table, device_query_resource_residency),
    ),
    (
        "IDXGIDevice3",
        "IDXGIDevice::SetGPUThreadPriority",
        core::mem::offset_of!(Device3Table, device_set_gpu_thread_priority),
    ),
    (
        "IDXGIDevice3",
        "IDXGIDevice::GetGPUThreadPriority",
        core::mem::offset_of!(Device3Table, device_get_gpu_thread_priority),
    ),
    (
        "IDXGIDevice3",
        "IDXGIDevice1::SetMaximumFrameLatency",
        core::mem::offset_of!(Device3Table, device1_set_maximum_frame_latency),
    ),
    (
        "IDXGIDevice3",
        "IDXGIDevice1::GetMaximumFrameLatency",
        core::mem::offset_of!(Device3Table, device1_get_maximum_frame_latency),
    ),
    (
        "IDXGIDevice3",
        "IDXGIDevice2::OfferResources",
        core::mem::offset_of!(Device3Table, device2_offer_resources),
    ),
    (
        "IDXGIDevice3",
        "IDXGIDevice2::ReclaimResources",
        core::mem::offset_of!(Device3Table, device2_reclaim_resources),
    ),
    (
        "IDXGIDevice3",
        "IDXGIDevice2::EnqueueSetEvent",
        core::mem::offset_of!(Device3Table, device2_enqueue_set_event),
    ),
    (
        "IDXGIDevice3",
        "IDXGIDevice3::Trim",
        core::mem::offset_of!(Device3Table, device3_trim),
    ),
    (
        "IDXGIDevice4",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Device4Table, object_set_private_data),
    ),
    (
        "IDXGIDevice4",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Device4Table, object_set_private_data_interface),
    ),
    (
        "IDXGIDevice4",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Device4Table, object_get_private_data),
    ),
    (
        "IDXGIDevice4",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Device4Table, object_get_parent),
    ),
    (
        "IDXGIDevice4",
        "IDXGIDevice::GetAdapter",
        core::mem::offset_of!(Device4Table, device_get_adapter),
    ),
    (
        "IDXGIDevice4",
        "IDXGIDevice::CreateSurface",
        core::mem::offset_of!(Device4Table, device_create_surface),
    ),
    (
        "IDXGIDevice4",
        "IDXGIDevice::QueryResourceResidency",
        core::mem::offset_of!(Device4Table, device_query_resource_residency),
    ),
    (
        "IDXGIDevice4",
        "IDXGIDevice::SetGPUThreadPriority",
        core::mem::offset_of!(Device4Table, device_set_gpu_thread_priority),
    ),
    (
        "IDXGIDevice4",
        "IDXGIDevice::GetGPUThreadPriority",
        core::mem::offset_of!(Device4Table, device_get_gpu_thread_priority),
    ),
    (
        "IDXGIDevice4",
        "IDXGIDevice1::SetMaximumFrameLatency",
        core::mem::offset_of!(Device4Table, device1_set_maximum_frame_latency),
    ),
    (
        "IDXGIDevice4",
        "IDXGIDevice1::GetMaximumFrameLatency",
        core::mem::offset_of!(Device4Table, device1_get_maximum_frame_latency),
    ),
    (
        "IDXGIDevice4",
        "IDXGIDevice2::OfferResources",
        core::mem::offset_of!(Device4Table, device2_offer_resources),
    ),
    (
        "IDXGIDevice4",
        "IDXGIDevice2::ReclaimResources",
        core::mem::offset_of!(Device4Table, device2_reclaim_resources),
    ),
    (
        "IDXGIDevice4",
        "IDXGIDevice2::EnqueueSetEvent",
        core::mem::offset_of!(Device4Table, device2_enqueue_set_event),
    ),
    (
        "IDXGIDevice4",
        "IDXGIDevice3::Trim",
        core::mem::offset_of!(Device4Table, device3_trim),
    ),
    (
        "IDXGIDevice4",
        "IDXGIDevice4::OfferResources1",
        core::mem::offset_of!(Device4Table, device4_offer_resources1),
    ),
    (
        "IDXGIDevice4",
        "IDXGIDevice4::ReclaimResources1",
        core::mem::offset_of!(Device4Table, device4_reclaim_resources1),
    ),
    (
        "IDXGIDeviceSubObject",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(DeviceSubObjectTable, object_set_private_data),
    ),
    (
        "IDXGIDeviceSubObject",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(DeviceSubObjectTable, object_set_private_data_interface),
    ),
    (
        "IDXGIDeviceSubObject",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(DeviceSubObjectTable, object_get_private_data),
    ),
    (
        "IDXGIDeviceSubObject",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(DeviceSubObjectTable, object_get_parent),
    ),
    (
        "IDXGIDeviceSubObject",
        "IDXGIDeviceSubObject::GetDevice",
        core::mem::offset_of!(DeviceSubObjectTable, device_sub_object_get_device),
    ),
    (
        "IDXGIDisplayControl",
        "IDXGIDisplayControl::IsStereoEnabled",
        core::mem::offset_of!(DisplayControlTable, display_control_is_stereo_enabled),
    ),
    (
        "IDXGIDisplayControl",
        "IDXGIDisplayControl::SetStereoEnabled",
        core::mem::offset_of!(DisplayControlTable, display_control_set_stereo_enabled),
    ),
    (
        "IDXGIFactory",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(FactoryTable, object_set_private_data),
    ),
    (
        "IDXGIFactory",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(FactoryTable, object_set_private_data_interface),
    ),
    (
        "IDXGIFactory",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(FactoryTable, object_get_private_data),
    ),
    (
        "IDXGIFactory",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(FactoryTable, object_get_parent),
    ),
    (
        "IDXGIFactory",
        "IDXGIFactory::EnumAdapters",
        core::mem::offset_of!(FactoryTable, factory_enum_adapters),
    ),
    (
        "IDXGIFactory",
        "IDXGIFactory::MakeWindowAssociation",
        core::mem::offset_of!(FactoryTable, factory_make_window_association),
    ),
    (
        "IDXGIFactory",
        "IDXGIFactory::GetWindowAssociation",
        core::mem::offset_of!(FactoryTable, factory_get_window_association),
    ),
    (
        "IDXGIFactory",
        "IDXGIFactory::CreateSwapChain",
        core::mem::offset_of!(FactoryTable, factory_create_swap_chain),
    ),
    (
        "IDXGIFactory",
        "IDXGIFactory::CreateSoftwareAdapter",
        core::mem::offset_of!(FactoryTable, factory_create_software_adapter),
    ),
    (
        "IDXGIFactory1",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Factory1Table, object_set_private_data),
    ),
    (
        "IDXGIFactory1",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Factory1Table, object_set_private_data_interface),
    ),
    (
        "IDXGIFactory1",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Factory1Table, object_get_private_data),
    ),
    (
        "IDXGIFactory1",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Factory1Table, object_get_parent),
    ),
    (
        "IDXGIFactory1",
        "IDXGIFactory::EnumAdapters",
        core::mem::offset_of!(Factory1Table, factory_enum_adapters),
    ),
    (
        "IDXGIFactory1",
        "IDXGIFactory::MakeWindowAssociation",
        core::mem::offset_of!(Factory1Table, factory_make_window_association),
    ),
    (
        "IDXGIFactory1",
        "IDXGIFactory::GetWindowAssociation",
        core::mem::offset_of!(Factory1Table, factory_get_window_association),
    ),
    (
        "IDXGIFactory1",
        "IDXGIFactory::CreateSwapChain",
        core::mem::offset_of!(Factory1Table, factory_create_swap_chain),
    ),
    (
        "IDXGIFactory1",
        "IDXGIFactory::CreateSoftwareAdapter",
        core::mem::offset_of!(Factory1Table, factory_create_software_adapter),
    ),
    (
        "IDXGIFactory1",
        "IDXGIFactory1::EnumAdapters1",
        core::mem::offset_of!(Factory1Table, factory1_enum_adapters1),
    ),
    (
        "IDXGIFactory1",
        "IDXGIFactory1::IsCurrent",
        core::mem::offset_of!(Factory1Table, factory1_is_current),
    ),
    (
        "IDXGIFactory2",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Factory2Table, object_set_private_data),
    ),
    (
        "IDXGIFactory2",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Factory2Table, object_set_private_data_interface),
    ),
    (
        "IDXGIFactory2",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Factory2Table, object_get_private_data),
    ),
    (
        "IDXGIFactory2",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Factory2Table, object_get_parent),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory::EnumAdapters",
        core::mem::offset_of!(Factory2Table, factory_enum_adapters),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory::MakeWindowAssociation",
        core::mem::offset_of!(Factory2Table, factory_make_window_association),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory::GetWindowAssociation",
        core::mem::offset_of!(Factory2Table, factory_get_window_association),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory::CreateSwapChain",
        core::mem::offset_of!(Factory2Table, factory_create_swap_chain),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory::CreateSoftwareAdapter",
        core::mem::offset_of!(Factory2Table, factory_create_software_adapter),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory1::EnumAdapters1",
        core::mem::offset_of!(Factory2Table, factory1_enum_adapters1),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory1::IsCurrent",
        core::mem::offset_of!(Factory2Table, factory1_is_current),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory2::IsWindowedStereoEnabled",
        core::mem::offset_of!(Factory2Table, factory2_is_windowed_stereo_enabled),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory2::CreateSwapChainForHwnd",
        core::mem::offset_of!(Factory2Table, factory2_create_swap_chain_for_hwnd),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory2::CreateSwapChainForCoreWindow",
        core::mem::offset_of!(Factory2Table, factory2_create_swap_chain_for_core_window),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory2::GetSharedResourceAdapterLuid",
        core::mem::offset_of!(Factory2Table, factory2_get_shared_resource_adapter_luid),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory2::RegisterStereoStatusWindow",
        core::mem::offset_of!(Factory2Table, factory2_register_stereo_status_window),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory2::RegisterStereoStatusEvent",
        core::mem::offset_of!(Factory2Table, factory2_register_stereo_status_event),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory2::UnregisterStereoStatus",
        core::mem::offset_of!(Factory2Table, factory2_unregister_stereo_status),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory2::RegisterOcclusionStatusWindow",
        core::mem::offset_of!(Factory2Table, factory2_register_occlusion_status_window),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory2::RegisterOcclusionStatusEvent",
        core::mem::offset_of!(Factory2Table, factory2_register_occlusion_status_event),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory2::UnregisterOcclusionStatus",
        core::mem::offset_of!(Factory2Table, factory2_unregister_occlusion_status),
    ),
    (
        "IDXGIFactory2",
        "IDXGIFactory2::CreateSwapChainForComposition",
        core::mem::offset_of!(Factory2Table, factory2_create_swap_chain_for_composition),
    ),
    (
        "IDXGIFactory3",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Factory3Table, object_set_private_data),
    ),
    (
        "IDXGIFactory3",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Factory3Table, object_set_private_data_interface),
    ),
    (
        "IDXGIFactory3",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Factory3Table, object_get_private_data),
    ),
    (
        "IDXGIFactory3",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Factory3Table, object_get_parent),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory::EnumAdapters",
        core::mem::offset_of!(Factory3Table, factory_enum_adapters),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory::MakeWindowAssociation",
        core::mem::offset_of!(Factory3Table, factory_make_window_association),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory::GetWindowAssociation",
        core::mem::offset_of!(Factory3Table, factory_get_window_association),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory::CreateSwapChain",
        core::mem::offset_of!(Factory3Table, factory_create_swap_chain),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory::CreateSoftwareAdapter",
        core::mem::offset_of!(Factory3Table, factory_create_software_adapter),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory1::EnumAdapters1",
        core::mem::offset_of!(Factory3Table, factory1_enum_adapters1),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory1::IsCurrent",
        core::mem::offset_of!(Factory3Table, factory1_is_current),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory2::IsWindowedStereoEnabled",
        core::mem::offset_of!(Factory3Table, factory2_is_windowed_stereo_enabled),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory2::CreateSwapChainForHwnd",
        core::mem::offset_of!(Factory3Table, factory2_create_swap_chain_for_hwnd),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory2::CreateSwapChainForCoreWindow",
        core::mem::offset_of!(Factory3Table, factory2_create_swap_chain_for_core_window),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory2::GetSharedResourceAdapterLuid",
        core::mem::offset_of!(Factory3Table, factory2_get_shared_resource_adapter_luid),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory2::RegisterStereoStatusWindow",
        core::mem::offset_of!(Factory3Table, factory2_register_stereo_status_window),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory2::RegisterStereoStatusEvent",
        core::mem::offset_of!(Factory3Table, factory2_register_stereo_status_event),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory2::UnregisterStereoStatus",
        core::mem::offset_of!(Factory3Table, factory2_unregister_stereo_status),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory2::RegisterOcclusionStatusWindow",
        core::mem::offset_of!(Factory3Table, factory2_register_occlusion_status_window),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory2::RegisterOcclusionStatusEvent",
        core::mem::offset_of!(Factory3Table, factory2_register_occlusion_status_event),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory2::UnregisterOcclusionStatus",
        core::mem::offset_of!(Factory3Table, factory2_unregister_occlusion_status),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory2::CreateSwapChainForComposition",
        core::mem::offset_of!(Factory3Table, factory2_create_swap_chain_for_composition),
    ),
    (
        "IDXGIFactory3",
        "IDXGIFactory3::GetCreationFlags",
        core::mem::offset_of!(Factory3Table, factory3_get_creation_flags),
    ),
    (
        "IDXGIFactory4",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Factory4Table, object_set_private_data),
    ),
    (
        "IDXGIFactory4",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Factory4Table, object_set_private_data_interface),
    ),
    (
        "IDXGIFactory4",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Factory4Table, object_get_private_data),
    ),
    (
        "IDXGIFactory4",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Factory4Table, object_get_parent),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory::EnumAdapters",
        core::mem::offset_of!(Factory4Table, factory_enum_adapters),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory::MakeWindowAssociation",
        core::mem::offset_of!(Factory4Table, factory_make_window_association),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory::GetWindowAssociation",
        core::mem::offset_of!(Factory4Table, factory_get_window_association),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory::CreateSwapChain",
        core::mem::offset_of!(Factory4Table, factory_create_swap_chain),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory::CreateSoftwareAdapter",
        core::mem::offset_of!(Factory4Table, factory_create_software_adapter),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory1::EnumAdapters1",
        core::mem::offset_of!(Factory4Table, factory1_enum_adapters1),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory1::IsCurrent",
        core::mem::offset_of!(Factory4Table, factory1_is_current),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory2::IsWindowedStereoEnabled",
        core::mem::offset_of!(Factory4Table, factory2_is_windowed_stereo_enabled),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory2::CreateSwapChainForHwnd",
        core::mem::offset_of!(Factory4Table, factory2_create_swap_chain_for_hwnd),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory2::CreateSwapChainForCoreWindow",
        core::mem::offset_of!(Factory4Table, factory2_create_swap_chain_for_core_window),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory2::GetSharedResourceAdapterLuid",
        core::mem::offset_of!(Factory4Table, factory2_get_shared_resource_adapter_luid),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory2::RegisterStereoStatusWindow",
        core::mem::offset_of!(Factory4Table, factory2_register_stereo_status_window),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory2::RegisterStereoStatusEvent",
        core::mem::offset_of!(Factory4Table, factory2_register_stereo_status_event),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory2::UnregisterStereoStatus",
        core::mem::offset_of!(Factory4Table, factory2_unregister_stereo_status),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory2::RegisterOcclusionStatusWindow",
        core::mem::offset_of!(Factory4Table, factory2_register_occlusion_status_window),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory2::RegisterOcclusionStatusEvent",
        core::mem::offset_of!(Factory4Table, factory2_register_occlusion_status_event),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory2::UnregisterOcclusionStatus",
        core::mem::offset_of!(Factory4Table, factory2_unregister_occlusion_status),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory2::CreateSwapChainForComposition",
        core::mem::offset_of!(Factory4Table, factory2_create_swap_chain_for_composition),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory3::GetCreationFlags",
        core::mem::offset_of!(Factory4Table, factory3_get_creation_flags),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory4::EnumAdapterByLuid",
        core::mem::offset_of!(Factory4Table, factory4_enum_adapter_by_luid),
    ),
    (
        "IDXGIFactory4",
        "IDXGIFactory4::EnumWarpAdapter",
        core::mem::offset_of!(Factory4Table, factory4_enum_warp_adapter),
    ),
    (
        "IDXGIFactory5",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Factory5Table, object_set_private_data),
    ),
    (
        "IDXGIFactory5",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Factory5Table, object_set_private_data_interface),
    ),
    (
        "IDXGIFactory5",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Factory5Table, object_get_private_data),
    ),
    (
        "IDXGIFactory5",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Factory5Table, object_get_parent),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory::EnumAdapters",
        core::mem::offset_of!(Factory5Table, factory_enum_adapters),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory::MakeWindowAssociation",
        core::mem::offset_of!(Factory5Table, factory_make_window_association),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory::GetWindowAssociation",
        core::mem::offset_of!(Factory5Table, factory_get_window_association),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory::CreateSwapChain",
        core::mem::offset_of!(Factory5Table, factory_create_swap_chain),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory::CreateSoftwareAdapter",
        core::mem::offset_of!(Factory5Table, factory_create_software_adapter),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory1::EnumAdapters1",
        core::mem::offset_of!(Factory5Table, factory1_enum_adapters1),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory1::IsCurrent",
        core::mem::offset_of!(Factory5Table, factory1_is_current),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory2::IsWindowedStereoEnabled",
        core::mem::offset_of!(Factory5Table, factory2_is_windowed_stereo_enabled),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory2::CreateSwapChainForHwnd",
        core::mem::offset_of!(Factory5Table, factory2_create_swap_chain_for_hwnd),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory2::CreateSwapChainForCoreWindow",
        core::mem::offset_of!(Factory5Table, factory2_create_swap_chain_for_core_window),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory2::GetSharedResourceAdapterLuid",
        core::mem::offset_of!(Factory5Table, factory2_get_shared_resource_adapter_luid),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory2::RegisterStereoStatusWindow",
        core::mem::offset_of!(Factory5Table, factory2_register_stereo_status_window),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory2::RegisterStereoStatusEvent",
        core::mem::offset_of!(Factory5Table, factory2_register_stereo_status_event),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory2::UnregisterStereoStatus",
        core::mem::offset_of!(Factory5Table, factory2_unregister_stereo_status),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory2::RegisterOcclusionStatusWindow",
        core::mem::offset_of!(Factory5Table, factory2_register_occlusion_status_window),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory2::RegisterOcclusionStatusEvent",
        core::mem::offset_of!(Factory5Table, factory2_register_occlusion_status_event),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory2::UnregisterOcclusionStatus",
        core::mem::offset_of!(Factory5Table, factory2_unregister_occlusion_status),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory2::CreateSwapChainForComposition",
        core::mem::offset_of!(Factory5Table, factory2_create_swap_chain_for_composition),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory3::GetCreationFlags",
        core::mem::offset_of!(Factory5Table, factory3_get_creation_flags),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory4::EnumAdapterByLuid",
        core::mem::offset_of!(Factory5Table, factory4_enum_adapter_by_luid),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory4::EnumWarpAdapter",
        core::mem::offset_of!(Factory5Table, factory4_enum_warp_adapter),
    ),
    (
        "IDXGIFactory5",
        "IDXGIFactory5::CheckFeatureSupport",
        core::mem::offset_of!(Factory5Table, factory5_check_feature_support),
    ),
    (
        "IDXGIFactory6",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Factory6Table, object_set_private_data),
    ),
    (
        "IDXGIFactory6",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Factory6Table, object_set_private_data_interface),
    ),
    (
        "IDXGIFactory6",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Factory6Table, object_get_private_data),
    ),
    (
        "IDXGIFactory6",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Factory6Table, object_get_parent),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory::EnumAdapters",
        core::mem::offset_of!(Factory6Table, factory_enum_adapters),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory::MakeWindowAssociation",
        core::mem::offset_of!(Factory6Table, factory_make_window_association),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory::GetWindowAssociation",
        core::mem::offset_of!(Factory6Table, factory_get_window_association),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory::CreateSwapChain",
        core::mem::offset_of!(Factory6Table, factory_create_swap_chain),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory::CreateSoftwareAdapter",
        core::mem::offset_of!(Factory6Table, factory_create_software_adapter),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory1::EnumAdapters1",
        core::mem::offset_of!(Factory6Table, factory1_enum_adapters1),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory1::IsCurrent",
        core::mem::offset_of!(Factory6Table, factory1_is_current),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory2::IsWindowedStereoEnabled",
        core::mem::offset_of!(Factory6Table, factory2_is_windowed_stereo_enabled),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory2::CreateSwapChainForHwnd",
        core::mem::offset_of!(Factory6Table, factory2_create_swap_chain_for_hwnd),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory2::CreateSwapChainForCoreWindow",
        core::mem::offset_of!(Factory6Table, factory2_create_swap_chain_for_core_window),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory2::GetSharedResourceAdapterLuid",
        core::mem::offset_of!(Factory6Table, factory2_get_shared_resource_adapter_luid),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory2::RegisterStereoStatusWindow",
        core::mem::offset_of!(Factory6Table, factory2_register_stereo_status_window),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory2::RegisterStereoStatusEvent",
        core::mem::offset_of!(Factory6Table, factory2_register_stereo_status_event),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory2::UnregisterStereoStatus",
        core::mem::offset_of!(Factory6Table, factory2_unregister_stereo_status),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory2::RegisterOcclusionStatusWindow",
        core::mem::offset_of!(Factory6Table, factory2_register_occlusion_status_window),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory2::RegisterOcclusionStatusEvent",
        core::mem::offset_of!(Factory6Table, factory2_register_occlusion_status_event),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory2::UnregisterOcclusionStatus",
        core::mem::offset_of!(Factory6Table, factory2_unregister_occlusion_status),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory2::CreateSwapChainForComposition",
        core::mem::offset_of!(Factory6Table, factory2_create_swap_chain_for_composition),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory3::GetCreationFlags",
        core::mem::offset_of!(Factory6Table, factory3_get_creation_flags),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory4::EnumAdapterByLuid",
        core::mem::offset_of!(Factory6Table, factory4_enum_adapter_by_luid),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory4::EnumWarpAdapter",
        core::mem::offset_of!(Factory6Table, factory4_enum_warp_adapter),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory5::CheckFeatureSupport",
        core::mem::offset_of!(Factory6Table, factory5_check_feature_support),
    ),
    (
        "IDXGIFactory6",
        "IDXGIFactory6::EnumAdapterByGpuPreference",
        core::mem::offset_of!(Factory6Table, factory6_enum_adapter_by_gpu_preference),
    ),
    (
        "IDXGIFactory7",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Factory7Table, object_set_private_data),
    ),
    (
        "IDXGIFactory7",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Factory7Table, object_set_private_data_interface),
    ),
    (
        "IDXGIFactory7",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Factory7Table, object_get_private_data),
    ),
    (
        "IDXGIFactory7",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Factory7Table, object_get_parent),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory::EnumAdapters",
        core::mem::offset_of!(Factory7Table, factory_enum_adapters),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory::MakeWindowAssociation",
        core::mem::offset_of!(Factory7Table, factory_make_window_association),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory::GetWindowAssociation",
        core::mem::offset_of!(Factory7Table, factory_get_window_association),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory::CreateSwapChain",
        core::mem::offset_of!(Factory7Table, factory_create_swap_chain),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory::CreateSoftwareAdapter",
        core::mem::offset_of!(Factory7Table, factory_create_software_adapter),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory1::EnumAdapters1",
        core::mem::offset_of!(Factory7Table, factory1_enum_adapters1),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory1::IsCurrent",
        core::mem::offset_of!(Factory7Table, factory1_is_current),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory2::IsWindowedStereoEnabled",
        core::mem::offset_of!(Factory7Table, factory2_is_windowed_stereo_enabled),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory2::CreateSwapChainForHwnd",
        core::mem::offset_of!(Factory7Table, factory2_create_swap_chain_for_hwnd),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory2::CreateSwapChainForCoreWindow",
        core::mem::offset_of!(Factory7Table, factory2_create_swap_chain_for_core_window),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory2::GetSharedResourceAdapterLuid",
        core::mem::offset_of!(Factory7Table, factory2_get_shared_resource_adapter_luid),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory2::RegisterStereoStatusWindow",
        core::mem::offset_of!(Factory7Table, factory2_register_stereo_status_window),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory2::RegisterStereoStatusEvent",
        core::mem::offset_of!(Factory7Table, factory2_register_stereo_status_event),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory2::UnregisterStereoStatus",
        core::mem::offset_of!(Factory7Table, factory2_unregister_stereo_status),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory2::RegisterOcclusionStatusWindow",
        core::mem::offset_of!(Factory7Table, factory2_register_occlusion_status_window),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory2::RegisterOcclusionStatusEvent",
        core::mem::offset_of!(Factory7Table, factory2_register_occlusion_status_event),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory2::UnregisterOcclusionStatus",
        core::mem::offset_of!(Factory7Table, factory2_unregister_occlusion_status),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory2::CreateSwapChainForComposition",
        core::mem::offset_of!(Factory7Table, factory2_create_swap_chain_for_composition),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory3::GetCreationFlags",
        core::mem::offset_of!(Factory7Table, factory3_get_creation_flags),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory4::EnumAdapterByLuid",
        core::mem::offset_of!(Factory7Table, factory4_enum_adapter_by_luid),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory4::EnumWarpAdapter",
        core::mem::offset_of!(Factory7Table, factory4_enum_warp_adapter),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory5::CheckFeatureSupport",
        core::mem::offset_of!(Factory7Table, factory5_check_feature_support),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory6::EnumAdapterByGpuPreference",
        core::mem::offset_of!(Factory7Table, factory6_enum_adapter_by_gpu_preference),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory7::RegisterAdaptersChangedEvent",
        core::mem::offset_of!(Factory7Table, factory7_register_adapters_changed_event),
    ),
    (
        "IDXGIFactory7",
        "IDXGIFactory7::UnregisterAdaptersChangedEvent",
        core::mem::offset_of!(Factory7Table, factory7_unregister_adapters_changed_event),
    ),
    (
        "IDXGIFactoryMedia",
        "IDXGIFactoryMedia::CreateSwapChainForCompositionSurfaceHandle",
        core::mem::offset_of!(
            FactoryMediaTable,
            factory_media_create_swap_chain_for_composition_surface_handle
        ),
    ),
    (
        "IDXGIFactoryMedia",
        "IDXGIFactoryMedia::CreateDecodeSwapChainForCompositionSurfaceHandle",
        core::mem::offset_of!(
            FactoryMediaTable,
            factory_media_create_decode_swap_chain_for_composition_surface_handle
        ),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::SetMessageCountLimit",
        core::mem::offset_of!(InfoQueueTable, info_queue_set_message_count_limit),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::ClearStoredMessages",
        core::mem::offset_of!(InfoQueueTable, info_queue_clear_stored_messages),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::GetMessage",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_message),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::GetNumStoredMessagesAllowedByRetrievalFilters",
        core::mem::offset_of!(
            InfoQueueTable,
            info_queue_get_num_stored_messages_allowed_by_retrieval_filters
        ),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::GetNumStoredMessages",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_num_stored_messages),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::GetNumMessagesDiscardedByMessageCountLimit",
        core::mem::offset_of!(
            InfoQueueTable,
            info_queue_get_num_messages_discarded_by_message_count_limit
        ),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::GetMessageCountLimit",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_message_count_limit),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::GetNumMessagesAllowedByStorageFilter",
        core::mem::offset_of!(
            InfoQueueTable,
            info_queue_get_num_messages_allowed_by_storage_filter
        ),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::GetNumMessagesDeniedByStorageFilter",
        core::mem::offset_of!(
            InfoQueueTable,
            info_queue_get_num_messages_denied_by_storage_filter
        ),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::AddStorageFilterEntries",
        core::mem::offset_of!(InfoQueueTable, info_queue_add_storage_filter_entries),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::GetStorageFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_storage_filter),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::ClearStorageFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_clear_storage_filter),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::PushEmptyStorageFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_push_empty_storage_filter),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::PushDenyAllStorageFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_push_deny_all_storage_filter),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::PushCopyOfStorageFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_push_copy_of_storage_filter),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::PushStorageFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_push_storage_filter),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::PopStorageFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_pop_storage_filter),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::GetStorageFilterStackSize",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_storage_filter_stack_size),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::AddRetrievalFilterEntries",
        core::mem::offset_of!(InfoQueueTable, info_queue_add_retrieval_filter_entries),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::GetRetrievalFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_retrieval_filter),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::ClearRetrievalFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_clear_retrieval_filter),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::PushEmptyRetrievalFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_push_empty_retrieval_filter),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::PushDenyAllRetrievalFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_push_deny_all_retrieval_filter),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::PushCopyOfRetrievalFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_push_copy_of_retrieval_filter),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::PushRetrievalFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_push_retrieval_filter),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::PopRetrievalFilter",
        core::mem::offset_of!(InfoQueueTable, info_queue_pop_retrieval_filter),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::GetRetrievalFilterStackSize",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_retrieval_filter_stack_size),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::AddMessage",
        core::mem::offset_of!(InfoQueueTable, info_queue_add_message),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::AddApplicationMessage",
        core::mem::offset_of!(InfoQueueTable, info_queue_add_application_message),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::SetBreakOnCategory",
        core::mem::offset_of!(InfoQueueTable, info_queue_set_break_on_category),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::SetBreakOnSeverity",
        core::mem::offset_of!(InfoQueueTable, info_queue_set_break_on_severity),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::SetBreakOnID",
        core::mem::offset_of!(InfoQueueTable, info_queue_set_break_on_id),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::GetBreakOnCategory",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_break_on_category),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::GetBreakOnSeverity",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_break_on_severity),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::GetBreakOnID",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_break_on_id),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::SetMuteDebugOutput",
        core::mem::offset_of!(InfoQueueTable, info_queue_set_mute_debug_output),
    ),
    (
        "IDXGIInfoQueue",
        "IDXGIInfoQueue::GetMuteDebugOutput",
        core::mem::offset_of!(InfoQueueTable, info_queue_get_mute_debug_output),
    ),
    (
        "IDXGIKeyedMutex",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(KeyedMutexTable, object_set_private_data),
    ),
    (
        "IDXGIKeyedMutex",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(KeyedMutexTable, object_set_private_data_interface),
    ),
    (
        "IDXGIKeyedMutex",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(KeyedMutexTable, object_get_private_data),
    ),
    (
        "IDXGIKeyedMutex",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(KeyedMutexTable, object_get_parent),
    ),
    (
        "IDXGIKeyedMutex",
        "IDXGIDeviceSubObject::GetDevice",
        core::mem::offset_of!(KeyedMutexTable, device_sub_object_get_device),
    ),
    (
        "IDXGIKeyedMutex",
        "IDXGIKeyedMutex::AcquireSync",
        core::mem::offset_of!(KeyedMutexTable, keyed_mutex_acquire_sync),
    ),
    (
        "IDXGIKeyedMutex",
        "IDXGIKeyedMutex::ReleaseSync",
        core::mem::offset_of!(KeyedMutexTable, keyed_mutex_release_sync),
    ),
    (
        "IDXGIObject",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(ObjectTable, object_set_private_data),
    ),
    (
        "IDXGIObject",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(ObjectTable, object_set_private_data_interface),
    ),
    (
        "IDXGIObject",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(ObjectTable, object_get_private_data),
    ),
    (
        "IDXGIObject",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(ObjectTable, object_get_parent),
    ),
    (
        "IDXGIOutput",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(OutputTable, object_set_private_data),
    ),
    (
        "IDXGIOutput",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(OutputTable, object_set_private_data_interface),
    ),
    (
        "IDXGIOutput",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(OutputTable, object_get_private_data),
    ),
    (
        "IDXGIOutput",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(OutputTable, object_get_parent),
    ),
    (
        "IDXGIOutput",
        "IDXGIOutput::GetDesc",
        core::mem::offset_of!(OutputTable, output_get_desc),
    ),
    (
        "IDXGIOutput",
        "IDXGIOutput::GetDisplayModeList",
        core::mem::offset_of!(OutputTable, output_get_display_mode_list),
    ),
    (
        "IDXGIOutput",
        "IDXGIOutput::FindClosestMatchingMode",
        core::mem::offset_of!(OutputTable, output_find_closest_matching_mode),
    ),
    (
        "IDXGIOutput",
        "IDXGIOutput::WaitForVBlank",
        core::mem::offset_of!(OutputTable, output_wait_for_v_blank),
    ),
    (
        "IDXGIOutput",
        "IDXGIOutput::TakeOwnership",
        core::mem::offset_of!(OutputTable, output_take_ownership),
    ),
    (
        "IDXGIOutput",
        "IDXGIOutput::ReleaseOwnership",
        core::mem::offset_of!(OutputTable, output_release_ownership),
    ),
    (
        "IDXGIOutput",
        "IDXGIOutput::GetGammaControlCapabilities",
        core::mem::offset_of!(OutputTable, output_get_gamma_control_capabilities),
    ),
    (
        "IDXGIOutput",
        "IDXGIOutput::SetGammaControl",
        core::mem::offset_of!(OutputTable, output_set_gamma_control),
    ),
    (
        "IDXGIOutput",
        "IDXGIOutput::GetGammaControl",
        core::mem::offset_of!(OutputTable, output_get_gamma_control),
    ),
    (
        "IDXGIOutput",
        "IDXGIOutput::SetDisplaySurface",
        core::mem::offset_of!(OutputTable, output_set_display_surface),
    ),
    (
        "IDXGIOutput",
        "IDXGIOutput::GetDisplaySurfaceData",
        core::mem::offset_of!(OutputTable, output_get_display_surface_data),
    ),
    (
        "IDXGIOutput",
        "IDXGIOutput::GetFrameStatistics",
        core::mem::offset_of!(OutputTable, output_get_frame_statistics),
    ),
    (
        "IDXGIOutput1",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Output1Table, object_set_private_data),
    ),
    (
        "IDXGIOutput1",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Output1Table, object_set_private_data_interface),
    ),
    (
        "IDXGIOutput1",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Output1Table, object_get_private_data),
    ),
    (
        "IDXGIOutput1",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Output1Table, object_get_parent),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput::GetDesc",
        core::mem::offset_of!(Output1Table, output_get_desc),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput::GetDisplayModeList",
        core::mem::offset_of!(Output1Table, output_get_display_mode_list),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput::FindClosestMatchingMode",
        core::mem::offset_of!(Output1Table, output_find_closest_matching_mode),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput::WaitForVBlank",
        core::mem::offset_of!(Output1Table, output_wait_for_v_blank),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput::TakeOwnership",
        core::mem::offset_of!(Output1Table, output_take_ownership),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput::ReleaseOwnership",
        core::mem::offset_of!(Output1Table, output_release_ownership),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput::GetGammaControlCapabilities",
        core::mem::offset_of!(Output1Table, output_get_gamma_control_capabilities),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput::SetGammaControl",
        core::mem::offset_of!(Output1Table, output_set_gamma_control),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput::GetGammaControl",
        core::mem::offset_of!(Output1Table, output_get_gamma_control),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput::SetDisplaySurface",
        core::mem::offset_of!(Output1Table, output_set_display_surface),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput::GetDisplaySurfaceData",
        core::mem::offset_of!(Output1Table, output_get_display_surface_data),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput::GetFrameStatistics",
        core::mem::offset_of!(Output1Table, output_get_frame_statistics),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput1::GetDisplayModeList1",
        core::mem::offset_of!(Output1Table, output1_get_display_mode_list1),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput1::FindClosestMatchingMode1",
        core::mem::offset_of!(Output1Table, output1_find_closest_matching_mode1),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput1::GetDisplaySurfaceData1",
        core::mem::offset_of!(Output1Table, output1_get_display_surface_data1),
    ),
    (
        "IDXGIOutput1",
        "IDXGIOutput1::DuplicateOutput",
        core::mem::offset_of!(Output1Table, output1_duplicate_output),
    ),
    (
        "IDXGIOutput2",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Output2Table, object_set_private_data),
    ),
    (
        "IDXGIOutput2",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Output2Table, object_set_private_data_interface),
    ),
    (
        "IDXGIOutput2",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Output2Table, object_get_private_data),
    ),
    (
        "IDXGIOutput2",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Output2Table, object_get_parent),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput::GetDesc",
        core::mem::offset_of!(Output2Table, output_get_desc),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput::GetDisplayModeList",
        core::mem::offset_of!(Output2Table, output_get_display_mode_list),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput::FindClosestMatchingMode",
        core::mem::offset_of!(Output2Table, output_find_closest_matching_mode),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput::WaitForVBlank",
        core::mem::offset_of!(Output2Table, output_wait_for_v_blank),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput::TakeOwnership",
        core::mem::offset_of!(Output2Table, output_take_ownership),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput::ReleaseOwnership",
        core::mem::offset_of!(Output2Table, output_release_ownership),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput::GetGammaControlCapabilities",
        core::mem::offset_of!(Output2Table, output_get_gamma_control_capabilities),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput::SetGammaControl",
        core::mem::offset_of!(Output2Table, output_set_gamma_control),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput::GetGammaControl",
        core::mem::offset_of!(Output2Table, output_get_gamma_control),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput::SetDisplaySurface",
        core::mem::offset_of!(Output2Table, output_set_display_surface),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput::GetDisplaySurfaceData",
        core::mem::offset_of!(Output2Table, output_get_display_surface_data),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput::GetFrameStatistics",
        core::mem::offset_of!(Output2Table, output_get_frame_statistics),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput1::GetDisplayModeList1",
        core::mem::offset_of!(Output2Table, output1_get_display_mode_list1),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput1::FindClosestMatchingMode1",
        core::mem::offset_of!(Output2Table, output1_find_closest_matching_mode1),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput1::GetDisplaySurfaceData1",
        core::mem::offset_of!(Output2Table, output1_get_display_surface_data1),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput1::DuplicateOutput",
        core::mem::offset_of!(Output2Table, output1_duplicate_output),
    ),
    (
        "IDXGIOutput2",
        "IDXGIOutput2::SupportsOverlays",
        core::mem::offset_of!(Output2Table, output2_supports_overlays),
    ),
    (
        "IDXGIOutput3",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Output3Table, object_set_private_data),
    ),
    (
        "IDXGIOutput3",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Output3Table, object_set_private_data_interface),
    ),
    (
        "IDXGIOutput3",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Output3Table, object_get_private_data),
    ),
    (
        "IDXGIOutput3",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Output3Table, object_get_parent),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput::GetDesc",
        core::mem::offset_of!(Output3Table, output_get_desc),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput::GetDisplayModeList",
        core::mem::offset_of!(Output3Table, output_get_display_mode_list),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput::FindClosestMatchingMode",
        core::mem::offset_of!(Output3Table, output_find_closest_matching_mode),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput::WaitForVBlank",
        core::mem::offset_of!(Output3Table, output_wait_for_v_blank),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput::TakeOwnership",
        core::mem::offset_of!(Output3Table, output_take_ownership),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput::ReleaseOwnership",
        core::mem::offset_of!(Output3Table, output_release_ownership),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput::GetGammaControlCapabilities",
        core::mem::offset_of!(Output3Table, output_get_gamma_control_capabilities),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput::SetGammaControl",
        core::mem::offset_of!(Output3Table, output_set_gamma_control),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput::GetGammaControl",
        core::mem::offset_of!(Output3Table, output_get_gamma_control),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput::SetDisplaySurface",
        core::mem::offset_of!(Output3Table, output_set_display_surface),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput::GetDisplaySurfaceData",
        core::mem::offset_of!(Output3Table, output_get_display_surface_data),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput::GetFrameStatistics",
        core::mem::offset_of!(Output3Table, output_get_frame_statistics),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput1::GetDisplayModeList1",
        core::mem::offset_of!(Output3Table, output1_get_display_mode_list1),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput1::FindClosestMatchingMode1",
        core::mem::offset_of!(Output3Table, output1_find_closest_matching_mode1),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput1::GetDisplaySurfaceData1",
        core::mem::offset_of!(Output3Table, output1_get_display_surface_data1),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput1::DuplicateOutput",
        core::mem::offset_of!(Output3Table, output1_duplicate_output),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput2::SupportsOverlays",
        core::mem::offset_of!(Output3Table, output2_supports_overlays),
    ),
    (
        "IDXGIOutput3",
        "IDXGIOutput3::CheckOverlaySupport",
        core::mem::offset_of!(Output3Table, output3_check_overlay_support),
    ),
    (
        "IDXGIOutput4",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Output4Table, object_set_private_data),
    ),
    (
        "IDXGIOutput4",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Output4Table, object_set_private_data_interface),
    ),
    (
        "IDXGIOutput4",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Output4Table, object_get_private_data),
    ),
    (
        "IDXGIOutput4",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Output4Table, object_get_parent),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput::GetDesc",
        core::mem::offset_of!(Output4Table, output_get_desc),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput::GetDisplayModeList",
        core::mem::offset_of!(Output4Table, output_get_display_mode_list),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput::FindClosestMatchingMode",
        core::mem::offset_of!(Output4Table, output_find_closest_matching_mode),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput::WaitForVBlank",
        core::mem::offset_of!(Output4Table, output_wait_for_v_blank),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput::TakeOwnership",
        core::mem::offset_of!(Output4Table, output_take_ownership),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput::ReleaseOwnership",
        core::mem::offset_of!(Output4Table, output_release_ownership),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput::GetGammaControlCapabilities",
        core::mem::offset_of!(Output4Table, output_get_gamma_control_capabilities),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput::SetGammaControl",
        core::mem::offset_of!(Output4Table, output_set_gamma_control),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput::GetGammaControl",
        core::mem::offset_of!(Output4Table, output_get_gamma_control),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput::SetDisplaySurface",
        core::mem::offset_of!(Output4Table, output_set_display_surface),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput::GetDisplaySurfaceData",
        core::mem::offset_of!(Output4Table, output_get_display_surface_data),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput::GetFrameStatistics",
        core::mem::offset_of!(Output4Table, output_get_frame_statistics),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput1::GetDisplayModeList1",
        core::mem::offset_of!(Output4Table, output1_get_display_mode_list1),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput1::FindClosestMatchingMode1",
        core::mem::offset_of!(Output4Table, output1_find_closest_matching_mode1),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput1::GetDisplaySurfaceData1",
        core::mem::offset_of!(Output4Table, output1_get_display_surface_data1),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput1::DuplicateOutput",
        core::mem::offset_of!(Output4Table, output1_duplicate_output),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput2::SupportsOverlays",
        core::mem::offset_of!(Output4Table, output2_supports_overlays),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput3::CheckOverlaySupport",
        core::mem::offset_of!(Output4Table, output3_check_overlay_support),
    ),
    (
        "IDXGIOutput4",
        "IDXGIOutput4::CheckOverlayColorSpaceSupport",
        core::mem::offset_of!(Output4Table, output4_check_overlay_color_space_support),
    ),
    (
        "IDXGIOutput5",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Output5Table, object_set_private_data),
    ),
    (
        "IDXGIOutput5",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Output5Table, object_set_private_data_interface),
    ),
    (
        "IDXGIOutput5",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Output5Table, object_get_private_data),
    ),
    (
        "IDXGIOutput5",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Output5Table, object_get_parent),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput::GetDesc",
        core::mem::offset_of!(Output5Table, output_get_desc),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput::GetDisplayModeList",
        core::mem::offset_of!(Output5Table, output_get_display_mode_list),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput::FindClosestMatchingMode",
        core::mem::offset_of!(Output5Table, output_find_closest_matching_mode),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput::WaitForVBlank",
        core::mem::offset_of!(Output5Table, output_wait_for_v_blank),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput::TakeOwnership",
        core::mem::offset_of!(Output5Table, output_take_ownership),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput::ReleaseOwnership",
        core::mem::offset_of!(Output5Table, output_release_ownership),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput::GetGammaControlCapabilities",
        core::mem::offset_of!(Output5Table, output_get_gamma_control_capabilities),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput::SetGammaControl",
        core::mem::offset_of!(Output5Table, output_set_gamma_control),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput::GetGammaControl",
        core::mem::offset_of!(Output5Table, output_get_gamma_control),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput::SetDisplaySurface",
        core::mem::offset_of!(Output5Table, output_set_display_surface),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput::GetDisplaySurfaceData",
        core::mem::offset_of!(Output5Table, output_get_display_surface_data),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput::GetFrameStatistics",
        core::mem::offset_of!(Output5Table, output_get_frame_statistics),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput1::GetDisplayModeList1",
        core::mem::offset_of!(Output5Table, output1_get_display_mode_list1),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput1::FindClosestMatchingMode1",
        core::mem::offset_of!(Output5Table, output1_find_closest_matching_mode1),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput1::GetDisplaySurfaceData1",
        core::mem::offset_of!(Output5Table, output1_get_display_surface_data1),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput1::DuplicateOutput",
        core::mem::offset_of!(Output5Table, output1_duplicate_output),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput2::SupportsOverlays",
        core::mem::offset_of!(Output5Table, output2_supports_overlays),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput3::CheckOverlaySupport",
        core::mem::offset_of!(Output5Table, output3_check_overlay_support),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput4::CheckOverlayColorSpaceSupport",
        core::mem::offset_of!(Output5Table, output4_check_overlay_color_space_support),
    ),
    (
        "IDXGIOutput5",
        "IDXGIOutput5::DuplicateOutput1",
        core::mem::offset_of!(Output5Table, output5_duplicate_output1),
    ),
    (
        "IDXGIOutput6",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Output6Table, object_set_private_data),
    ),
    (
        "IDXGIOutput6",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Output6Table, object_set_private_data_interface),
    ),
    (
        "IDXGIOutput6",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Output6Table, object_get_private_data),
    ),
    (
        "IDXGIOutput6",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Output6Table, object_get_parent),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput::GetDesc",
        core::mem::offset_of!(Output6Table, output_get_desc),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput::GetDisplayModeList",
        core::mem::offset_of!(Output6Table, output_get_display_mode_list),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput::FindClosestMatchingMode",
        core::mem::offset_of!(Output6Table, output_find_closest_matching_mode),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput::WaitForVBlank",
        core::mem::offset_of!(Output6Table, output_wait_for_v_blank),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput::TakeOwnership",
        core::mem::offset_of!(Output6Table, output_take_ownership),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput::ReleaseOwnership",
        core::mem::offset_of!(Output6Table, output_release_ownership),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput::GetGammaControlCapabilities",
        core::mem::offset_of!(Output6Table, output_get_gamma_control_capabilities),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput::SetGammaControl",
        core::mem::offset_of!(Output6Table, output_set_gamma_control),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput::GetGammaControl",
        core::mem::offset_of!(Output6Table, output_get_gamma_control),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput::SetDisplaySurface",
        core::mem::offset_of!(Output6Table, output_set_display_surface),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput::GetDisplaySurfaceData",
        core::mem::offset_of!(Output6Table, output_get_display_surface_data),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput::GetFrameStatistics",
        core::mem::offset_of!(Output6Table, output_get_frame_statistics),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput1::GetDisplayModeList1",
        core::mem::offset_of!(Output6Table, output1_get_display_mode_list1),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput1::FindClosestMatchingMode1",
        core::mem::offset_of!(Output6Table, output1_find_closest_matching_mode1),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput1::GetDisplaySurfaceData1",
        core::mem::offset_of!(Output6Table, output1_get_display_surface_data1),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput1::DuplicateOutput",
        core::mem::offset_of!(Output6Table, output1_duplicate_output),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput2::SupportsOverlays",
        core::mem::offset_of!(Output6Table, output2_supports_overlays),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput3::CheckOverlaySupport",
        core::mem::offset_of!(Output6Table, output3_check_overlay_support),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput4::CheckOverlayColorSpaceSupport",
        core::mem::offset_of!(Output6Table, output4_check_overlay_color_space_support),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput5::DuplicateOutput1",
        core::mem::offset_of!(Output6Table, output5_duplicate_output1),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput6::GetDesc1",
        core::mem::offset_of!(Output6Table, output6_get_desc1),
    ),
    (
        "IDXGIOutput6",
        "IDXGIOutput6::CheckHardwareCompositionSupport",
        core::mem::offset_of!(Output6Table, output6_check_hardware_composition_support),
    ),
    (
        "IDXGIOutputDuplication",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(OutputDuplicationTable, object_set_private_data),
    ),
    (
        "IDXGIOutputDuplication",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(OutputDuplicationTable, object_set_private_data_interface),
    ),
    (
        "IDXGIOutputDuplication",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(OutputDuplicationTable, object_get_private_data),
    ),
    (
        "IDXGIOutputDuplication",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(OutputDuplicationTable, object_get_parent),
    ),
    (
        "IDXGIOutputDuplication",
        "IDXGIOutputDuplication::GetDesc",
        core::mem::offset_of!(OutputDuplicationTable, output_duplication_get_desc),
    ),
    (
        "IDXGIOutputDuplication",
        "IDXGIOutputDuplication::AcquireNextFrame",
        core::mem::offset_of!(
            OutputDuplicationTable,
            output_duplication_acquire_next_frame
        ),
    ),
    (
        "IDXGIOutputDuplication",
        "IDXGIOutputDuplication::GetFrameDirtyRects",
        core::mem::offset_of!(
            OutputDuplicationTable,
            output_duplication_get_frame_dirty_rects
        ),
    ),
    (
        "IDXGIOutputDuplication",
        "IDXGIOutputDuplication::GetFrameMoveRects",
        core::mem::offset_of!(
            OutputDuplicationTable,
            output_duplication_get_frame_move_rects
        ),
    ),
    (
        "IDXGIOutputDuplication",
        "IDXGIOutputDuplication::GetFramePointerShape",
        core::mem::offset_of!(
            OutputDuplicationTable,
            output_duplication_get_frame_pointer_shape
        ),
    ),
    (
        "IDXGIOutputDuplication",
        "IDXGIOutputDuplication::MapDesktopSurface",
        core::mem::offset_of!(
            OutputDuplicationTable,
            output_duplication_map_desktop_surface
        ),
    ),
    (
        "IDXGIOutputDuplication",
        "IDXGIOutputDuplication::UnMapDesktopSurface",
        core::mem::offset_of!(
            OutputDuplicationTable,
            output_duplication_un_map_desktop_surface
        ),
    ),
    (
        "IDXGIOutputDuplication",
        "IDXGIOutputDuplication::ReleaseFrame",
        core::mem::offset_of!(OutputDuplicationTable, output_duplication_release_frame),
    ),
    (
        "IDXGIResource",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(ResourceTable, object_set_private_data),
    ),
    (
        "IDXGIResource",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(ResourceTable, object_set_private_data_interface),
    ),
    (
        "IDXGIResource",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(ResourceTable, object_get_private_data),
    ),
    (
        "IDXGIResource",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(ResourceTable, object_get_parent),
    ),
    (
        "IDXGIResource",
        "IDXGIDeviceSubObject::GetDevice",
        core::mem::offset_of!(ResourceTable, device_sub_object_get_device),
    ),
    (
        "IDXGIResource",
        "IDXGIResource::GetSharedHandle",
        core::mem::offset_of!(ResourceTable, resource_get_shared_handle),
    ),
    (
        "IDXGIResource",
        "IDXGIResource::GetUsage",
        core::mem::offset_of!(ResourceTable, resource_get_usage),
    ),
    (
        "IDXGIResource",
        "IDXGIResource::SetEvictionPriority",
        core::mem::offset_of!(ResourceTable, resource_set_eviction_priority),
    ),
    (
        "IDXGIResource",
        "IDXGIResource::GetEvictionPriority",
        core::mem::offset_of!(ResourceTable, resource_get_eviction_priority),
    ),
    (
        "IDXGIResource1",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Resource1Table, object_set_private_data),
    ),
    (
        "IDXGIResource1",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Resource1Table, object_set_private_data_interface),
    ),
    (
        "IDXGIResource1",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Resource1Table, object_get_private_data),
    ),
    (
        "IDXGIResource1",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Resource1Table, object_get_parent),
    ),
    (
        "IDXGIResource1",
        "IDXGIDeviceSubObject::GetDevice",
        core::mem::offset_of!(Resource1Table, device_sub_object_get_device),
    ),
    (
        "IDXGIResource1",
        "IDXGIResource::GetSharedHandle",
        core::mem::offset_of!(Resource1Table, resource_get_shared_handle),
    ),
    (
        "IDXGIResource1",
        "IDXGIResource::GetUsage",
        core::mem::offset_of!(Resource1Table, resource_get_usage),
    ),
    (
        "IDXGIResource1",
        "IDXGIResource::SetEvictionPriority",
        core::mem::offset_of!(Resource1Table, resource_set_eviction_priority),
    ),
    (
        "IDXGIResource1",
        "IDXGIResource::GetEvictionPriority",
        core::mem::offset_of!(Resource1Table, resource_get_eviction_priority),
    ),
    (
        "IDXGIResource1",
        "IDXGIResource1::CreateSubresourceSurface",
        core::mem::offset_of!(Resource1Table, resource1_create_subresource_surface),
    ),
    (
        "IDXGIResource1",
        "IDXGIResource1::CreateSharedHandle",
        core::mem::offset_of!(Resource1Table, resource1_create_shared_handle),
    ),
    (
        "IDXGISurface",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(SurfaceTable, object_set_private_data),
    ),
    (
        "IDXGISurface",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(SurfaceTable, object_set_private_data_interface),
    ),
    (
        "IDXGISurface",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(SurfaceTable, object_get_private_data),
    ),
    (
        "IDXGISurface",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(SurfaceTable, object_get_parent),
    ),
    (
        "IDXGISurface",
        "IDXGIDeviceSubObject::GetDevice",
        core::mem::offset_of!(SurfaceTable, device_sub_object_get_device),
    ),
    (
        "IDXGISurface",
        "IDXGISurface::GetDesc",
        core::mem::offset_of!(SurfaceTable, surface_get_desc),
    ),
    (
        "IDXGISurface",
        "IDXGISurface::Map",
        core::mem::offset_of!(SurfaceTable, surface_map),
    ),
    (
        "IDXGISurface",
        "IDXGISurface::Unmap",
        core::mem::offset_of!(SurfaceTable, surface_unmap),
    ),
    (
        "IDXGISurface1",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Surface1Table, object_set_private_data),
    ),
    (
        "IDXGISurface1",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Surface1Table, object_set_private_data_interface),
    ),
    (
        "IDXGISurface1",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Surface1Table, object_get_private_data),
    ),
    (
        "IDXGISurface1",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Surface1Table, object_get_parent),
    ),
    (
        "IDXGISurface1",
        "IDXGIDeviceSubObject::GetDevice",
        core::mem::offset_of!(Surface1Table, device_sub_object_get_device),
    ),
    (
        "IDXGISurface1",
        "IDXGISurface::GetDesc",
        core::mem::offset_of!(Surface1Table, surface_get_desc),
    ),
    (
        "IDXGISurface1",
        "IDXGISurface::Map",
        core::mem::offset_of!(Surface1Table, surface_map),
    ),
    (
        "IDXGISurface1",
        "IDXGISurface::Unmap",
        core::mem::offset_of!(Surface1Table, surface_unmap),
    ),
    (
        "IDXGISurface1",
        "IDXGISurface1::GetDC",
        core::mem::offset_of!(Surface1Table, surface1_get_dc),
    ),
    (
        "IDXGISurface1",
        "IDXGISurface1::ReleaseDC",
        core::mem::offset_of!(Surface1Table, surface1_release_dc),
    ),
    (
        "IDXGISurface2",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(Surface2Table, object_set_private_data),
    ),
    (
        "IDXGISurface2",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(Surface2Table, object_set_private_data_interface),
    ),
    (
        "IDXGISurface2",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(Surface2Table, object_get_private_data),
    ),
    (
        "IDXGISurface2",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(Surface2Table, object_get_parent),
    ),
    (
        "IDXGISurface2",
        "IDXGIDeviceSubObject::GetDevice",
        core::mem::offset_of!(Surface2Table, device_sub_object_get_device),
    ),
    (
        "IDXGISurface2",
        "IDXGISurface::GetDesc",
        core::mem::offset_of!(Surface2Table, surface_get_desc),
    ),
    (
        "IDXGISurface2",
        "IDXGISurface::Map",
        core::mem::offset_of!(Surface2Table, surface_map),
    ),
    (
        "IDXGISurface2",
        "IDXGISurface::Unmap",
        core::mem::offset_of!(Surface2Table, surface_unmap),
    ),
    (
        "IDXGISurface2",
        "IDXGISurface1::GetDC",
        core::mem::offset_of!(Surface2Table, surface1_get_dc),
    ),
    (
        "IDXGISurface2",
        "IDXGISurface1::ReleaseDC",
        core::mem::offset_of!(Surface2Table, surface1_release_dc),
    ),
    (
        "IDXGISurface2",
        "IDXGISurface2::GetResource",
        core::mem::offset_of!(Surface2Table, surface2_get_resource),
    ),
    (
        "IDXGISwapChain",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(SwapChainTable, object_set_private_data),
    ),
    (
        "IDXGISwapChain",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(SwapChainTable, object_set_private_data_interface),
    ),
    (
        "IDXGISwapChain",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(SwapChainTable, object_get_private_data),
    ),
    (
        "IDXGISwapChain",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(SwapChainTable, object_get_parent),
    ),
    (
        "IDXGISwapChain",
        "IDXGIDeviceSubObject::GetDevice",
        core::mem::offset_of!(SwapChainTable, device_sub_object_get_device),
    ),
    (
        "IDXGISwapChain",
        "IDXGISwapChain::Present",
        core::mem::offset_of!(SwapChainTable, swap_chain_present),
    ),
    (
        "IDXGISwapChain",
        "IDXGISwapChain::GetBuffer",
        core::mem::offset_of!(SwapChainTable, swap_chain_get_buffer),
    ),
    (
        "IDXGISwapChain",
        "IDXGISwapChain::SetFullscreenState",
        core::mem::offset_of!(SwapChainTable, swap_chain_set_fullscreen_state),
    ),
    (
        "IDXGISwapChain",
        "IDXGISwapChain::GetFullscreenState",
        core::mem::offset_of!(SwapChainTable, swap_chain_get_fullscreen_state),
    ),
    (
        "IDXGISwapChain",
        "IDXGISwapChain::GetDesc",
        core::mem::offset_of!(SwapChainTable, swap_chain_get_desc),
    ),
    (
        "IDXGISwapChain",
        "IDXGISwapChain::ResizeBuffers",
        core::mem::offset_of!(SwapChainTable, swap_chain_resize_buffers),
    ),
    (
        "IDXGISwapChain",
        "IDXGISwapChain::ResizeTarget",
        core::mem::offset_of!(SwapChainTable, swap_chain_resize_target),
    ),
    (
        "IDXGISwapChain",
        "IDXGISwapChain::GetContainingOutput",
        core::mem::offset_of!(SwapChainTable, swap_chain_get_containing_output),
    ),
    (
        "IDXGISwapChain",
        "IDXGISwapChain::GetFrameStatistics",
        core::mem::offset_of!(SwapChainTable, swap_chain_get_frame_statistics),
    ),
    (
        "IDXGISwapChain",
        "IDXGISwapChain::GetLastPresentCount",
        core::mem::offset_of!(SwapChainTable, swap_chain_get_last_present_count),
    ),
    (
        "IDXGISwapChain1",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(SwapChain1Table, object_set_private_data),
    ),
    (
        "IDXGISwapChain1",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(SwapChain1Table, object_set_private_data_interface),
    ),
    (
        "IDXGISwapChain1",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(SwapChain1Table, object_get_private_data),
    ),
    (
        "IDXGISwapChain1",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(SwapChain1Table, object_get_parent),
    ),
    (
        "IDXGISwapChain1",
        "IDXGIDeviceSubObject::GetDevice",
        core::mem::offset_of!(SwapChain1Table, device_sub_object_get_device),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain::Present",
        core::mem::offset_of!(SwapChain1Table, swap_chain_present),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain::GetBuffer",
        core::mem::offset_of!(SwapChain1Table, swap_chain_get_buffer),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain::SetFullscreenState",
        core::mem::offset_of!(SwapChain1Table, swap_chain_set_fullscreen_state),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain::GetFullscreenState",
        core::mem::offset_of!(SwapChain1Table, swap_chain_get_fullscreen_state),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain::GetDesc",
        core::mem::offset_of!(SwapChain1Table, swap_chain_get_desc),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain::ResizeBuffers",
        core::mem::offset_of!(SwapChain1Table, swap_chain_resize_buffers),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain::ResizeTarget",
        core::mem::offset_of!(SwapChain1Table, swap_chain_resize_target),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain::GetContainingOutput",
        core::mem::offset_of!(SwapChain1Table, swap_chain_get_containing_output),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain::GetFrameStatistics",
        core::mem::offset_of!(SwapChain1Table, swap_chain_get_frame_statistics),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain::GetLastPresentCount",
        core::mem::offset_of!(SwapChain1Table, swap_chain_get_last_present_count),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain1::GetDesc1",
        core::mem::offset_of!(SwapChain1Table, swap_chain1_get_desc1),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain1::GetFullscreenDesc",
        core::mem::offset_of!(SwapChain1Table, swap_chain1_get_fullscreen_desc),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain1::GetHwnd",
        core::mem::offset_of!(SwapChain1Table, swap_chain1_get_hwnd),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain1::GetCoreWindow",
        core::mem::offset_of!(SwapChain1Table, swap_chain1_get_core_window),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain1::Present1",
        core::mem::offset_of!(SwapChain1Table, swap_chain1_present1),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain1::IsTemporaryMonoSupported",
        core::mem::offset_of!(SwapChain1Table, swap_chain1_is_temporary_mono_supported),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain1::GetRestrictToOutput",
        core::mem::offset_of!(SwapChain1Table, swap_chain1_get_restrict_to_output),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain1::SetBackgroundColor",
        core::mem::offset_of!(SwapChain1Table, swap_chain1_set_background_color),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain1::GetBackgroundColor",
        core::mem::offset_of!(SwapChain1Table, swap_chain1_get_background_color),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain1::SetRotation",
        core::mem::offset_of!(SwapChain1Table, swap_chain1_set_rotation),
    ),
    (
        "IDXGISwapChain1",
        "IDXGISwapChain1::GetRotation",
        core::mem::offset_of!(SwapChain1Table, swap_chain1_get_rotation),
    ),
    (
        "IDXGISwapChain2",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(SwapChain2Table, object_set_private_data),
    ),
    (
        "IDXGISwapChain2",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(SwapChain2Table, object_set_private_data_interface),
    ),
    (
        "IDXGISwapChain2",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(SwapChain2Table, object_get_private_data),
    ),
    (
        "IDXGISwapChain2",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(SwapChain2Table, object_get_parent),
    ),
    (
        "IDXGISwapChain2",
        "IDXGIDeviceSubObject::GetDevice",
        core::mem::offset_of!(SwapChain2Table, device_sub_object_get_device),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain::Present",
        core::mem::offset_of!(SwapChain2Table, swap_chain_present),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain::GetBuffer",
        core::mem::offset_of!(SwapChain2Table, swap_chain_get_buffer),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain::SetFullscreenState",
        core::mem::offset_of!(SwapChain2Table, swap_chain_set_fullscreen_state),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain::GetFullscreenState",
        core::mem::offset_of!(SwapChain2Table, swap_chain_get_fullscreen_state),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain::GetDesc",
        core::mem::offset_of!(SwapChain2Table, swap_chain_get_desc),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain::ResizeBuffers",
        core::mem::offset_of!(SwapChain2Table, swap_chain_resize_buffers),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain::ResizeTarget",
        core::mem::offset_of!(SwapChain2Table, swap_chain_resize_target),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain::GetContainingOutput",
        core::mem::offset_of!(SwapChain2Table, swap_chain_get_containing_output),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain::GetFrameStatistics",
        core::mem::offset_of!(SwapChain2Table, swap_chain_get_frame_statistics),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain::GetLastPresentCount",
        core::mem::offset_of!(SwapChain2Table, swap_chain_get_last_present_count),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain1::GetDesc1",
        core::mem::offset_of!(SwapChain2Table, swap_chain1_get_desc1),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain1::GetFullscreenDesc",
        core::mem::offset_of!(SwapChain2Table, swap_chain1_get_fullscreen_desc),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain1::GetHwnd",
        core::mem::offset_of!(SwapChain2Table, swap_chain1_get_hwnd),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain1::GetCoreWindow",
        core::mem::offset_of!(SwapChain2Table, swap_chain1_get_core_window),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain1::Present1",
        core::mem::offset_of!(SwapChain2Table, swap_chain1_present1),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain1::IsTemporaryMonoSupported",
        core::mem::offset_of!(SwapChain2Table, swap_chain1_is_temporary_mono_supported),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain1::GetRestrictToOutput",
        core::mem::offset_of!(SwapChain2Table, swap_chain1_get_restrict_to_output),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain1::SetBackgroundColor",
        core::mem::offset_of!(SwapChain2Table, swap_chain1_set_background_color),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain1::GetBackgroundColor",
        core::mem::offset_of!(SwapChain2Table, swap_chain1_get_background_color),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain1::SetRotation",
        core::mem::offset_of!(SwapChain2Table, swap_chain1_set_rotation),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain1::GetRotation",
        core::mem::offset_of!(SwapChain2Table, swap_chain1_get_rotation),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain2::SetSourceSize",
        core::mem::offset_of!(SwapChain2Table, swap_chain2_set_source_size),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain2::GetSourceSize",
        core::mem::offset_of!(SwapChain2Table, swap_chain2_get_source_size),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain2::SetMaximumFrameLatency",
        core::mem::offset_of!(SwapChain2Table, swap_chain2_set_maximum_frame_latency),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain2::GetMaximumFrameLatency",
        core::mem::offset_of!(SwapChain2Table, swap_chain2_get_maximum_frame_latency),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain2::GetFrameLatencyWaitableObject",
        core::mem::offset_of!(
            SwapChain2Table,
            swap_chain2_get_frame_latency_waitable_object
        ),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain2::SetMatrixTransform",
        core::mem::offset_of!(SwapChain2Table, swap_chain2_set_matrix_transform),
    ),
    (
        "IDXGISwapChain2",
        "IDXGISwapChain2::GetMatrixTransform",
        core::mem::offset_of!(SwapChain2Table, swap_chain2_get_matrix_transform),
    ),
    (
        "IDXGISwapChain3",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(SwapChain3Table, object_set_private_data),
    ),
    (
        "IDXGISwapChain3",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(SwapChain3Table, object_set_private_data_interface),
    ),
    (
        "IDXGISwapChain3",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(SwapChain3Table, object_get_private_data),
    ),
    (
        "IDXGISwapChain3",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(SwapChain3Table, object_get_parent),
    ),
    (
        "IDXGISwapChain3",
        "IDXGIDeviceSubObject::GetDevice",
        core::mem::offset_of!(SwapChain3Table, device_sub_object_get_device),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain::Present",
        core::mem::offset_of!(SwapChain3Table, swap_chain_present),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain::GetBuffer",
        core::mem::offset_of!(SwapChain3Table, swap_chain_get_buffer),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain::SetFullscreenState",
        core::mem::offset_of!(SwapChain3Table, swap_chain_set_fullscreen_state),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain::GetFullscreenState",
        core::mem::offset_of!(SwapChain3Table, swap_chain_get_fullscreen_state),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain::GetDesc",
        core::mem::offset_of!(SwapChain3Table, swap_chain_get_desc),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain::ResizeBuffers",
        core::mem::offset_of!(SwapChain3Table, swap_chain_resize_buffers),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain::ResizeTarget",
        core::mem::offset_of!(SwapChain3Table, swap_chain_resize_target),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain::GetContainingOutput",
        core::mem::offset_of!(SwapChain3Table, swap_chain_get_containing_output),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain::GetFrameStatistics",
        core::mem::offset_of!(SwapChain3Table, swap_chain_get_frame_statistics),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain::GetLastPresentCount",
        core::mem::offset_of!(SwapChain3Table, swap_chain_get_last_present_count),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain1::GetDesc1",
        core::mem::offset_of!(SwapChain3Table, swap_chain1_get_desc1),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain1::GetFullscreenDesc",
        core::mem::offset_of!(SwapChain3Table, swap_chain1_get_fullscreen_desc),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain1::GetHwnd",
        core::mem::offset_of!(SwapChain3Table, swap_chain1_get_hwnd),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain1::GetCoreWindow",
        core::mem::offset_of!(SwapChain3Table, swap_chain1_get_core_window),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain1::Present1",
        core::mem::offset_of!(SwapChain3Table, swap_chain1_present1),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain1::IsTemporaryMonoSupported",
        core::mem::offset_of!(SwapChain3Table, swap_chain1_is_temporary_mono_supported),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain1::GetRestrictToOutput",
        core::mem::offset_of!(SwapChain3Table, swap_chain1_get_restrict_to_output),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain1::SetBackgroundColor",
        core::mem::offset_of!(SwapChain3Table, swap_chain1_set_background_color),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain1::GetBackgroundColor",
        core::mem::offset_of!(SwapChain3Table, swap_chain1_get_background_color),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain1::SetRotation",
        core::mem::offset_of!(SwapChain3Table, swap_chain1_set_rotation),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain1::GetRotation",
        core::mem::offset_of!(SwapChain3Table, swap_chain1_get_rotation),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain2::SetSourceSize",
        core::mem::offset_of!(SwapChain3Table, swap_chain2_set_source_size),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain2::GetSourceSize",
        core::mem::offset_of!(SwapChain3Table, swap_chain2_get_source_size),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain2::SetMaximumFrameLatency",
        core::mem::offset_of!(SwapChain3Table, swap_chain2_set_maximum_frame_latency),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain2::GetMaximumFrameLatency",
        core::mem::offset_of!(SwapChain3Table, swap_chain2_get_maximum_frame_latency),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain2::GetFrameLatencyWaitableObject",
        core::mem::offset_of!(
            SwapChain3Table,
            swap_chain2_get_frame_latency_waitable_object
        ),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain2::SetMatrixTransform",
        core::mem::offset_of!(SwapChain3Table, swap_chain2_set_matrix_transform),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain2::GetMatrixTransform",
        core::mem::offset_of!(SwapChain3Table, swap_chain2_get_matrix_transform),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain3::GetCurrentBackBufferIndex",
        core::mem::offset_of!(SwapChain3Table, swap_chain3_get_current_back_buffer_index),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain3::CheckColorSpaceSupport",
        core::mem::offset_of!(SwapChain3Table, swap_chain3_check_color_space_support),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain3::SetColorSpace1",
        core::mem::offset_of!(SwapChain3Table, swap_chain3_set_color_space1),
    ),
    (
        "IDXGISwapChain3",
        "IDXGISwapChain3::ResizeBuffers1",
        core::mem::offset_of!(SwapChain3Table, swap_chain3_resize_buffers1),
    ),
    (
        "IDXGISwapChain4",
        "IDXGIObject::SetPrivateData",
        core::mem::offset_of!(SwapChain4Table, object_set_private_data),
    ),
    (
        "IDXGISwapChain4",
        "IDXGIObject::SetPrivateDataInterface",
        core::mem::offset_of!(SwapChain4Table, object_set_private_data_interface),
    ),
    (
        "IDXGISwapChain4",
        "IDXGIObject::GetPrivateData",
        core::mem::offset_of!(SwapChain4Table, object_get_private_data),
    ),
    (
        "IDXGISwapChain4",
        "IDXGIObject::GetParent",
        core::mem::offset_of!(SwapChain4Table, object_get_parent),
    ),
    (
        "IDXGISwapChain4",
        "IDXGIDeviceSubObject::GetDevice",
        core::mem::offset_of!(SwapChain4Table, device_sub_object_get_device),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain::Present",
        core::mem::offset_of!(SwapChain4Table, swap_chain_present),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain::GetBuffer",
        core::mem::offset_of!(SwapChain4Table, swap_chain_get_buffer),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain::SetFullscreenState",
        core::mem::offset_of!(SwapChain4Table, swap_chain_set_fullscreen_state),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain::GetFullscreenState",
        core::mem::offset_of!(SwapChain4Table, swap_chain_get_fullscreen_state),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain::GetDesc",
        core::mem::offset_of!(SwapChain4Table, swap_chain_get_desc),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain::ResizeBuffers",
        core::mem::offset_of!(SwapChain4Table, swap_chain_resize_buffers),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain::ResizeTarget",
        core::mem::offset_of!(SwapChain4Table, swap_chain_resize_target),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain::GetContainingOutput",
        core::mem::offset_of!(SwapChain4Table, swap_chain_get_containing_output),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain::GetFrameStatistics",
        core::mem::offset_of!(SwapChain4Table, swap_chain_get_frame_statistics),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain::GetLastPresentCount",
        core::mem::offset_of!(SwapChain4Table, swap_chain_get_last_present_count),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain1::GetDesc1",
        core::mem::offset_of!(SwapChain4Table, swap_chain1_get_desc1),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain1::GetFullscreenDesc",
        core::mem::offset_of!(SwapChain4Table, swap_chain1_get_fullscreen_desc),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain1::GetHwnd",
        core::mem::offset_of!(SwapChain4Table, swap_chain1_get_hwnd),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain1::GetCoreWindow",
        core::mem::offset_of!(SwapChain4Table, swap_chain1_get_core_window),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain1::Present1",
        core::mem::offset_of!(SwapChain4Table, swap_chain1_present1),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain1::IsTemporaryMonoSupported",
        core::mem::offset_of!(SwapChain4Table, swap_chain1_is_temporary_mono_supported),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain1::GetRestrictToOutput",
        core::mem::offset_of!(SwapChain4Table, swap_chain1_get_restrict_to_output),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain1::SetBackgroundColor",
        core::mem::offset_of!(SwapChain4Table, swap_chain1_set_background_color),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain1::GetBackgroundColor",
        core::mem::offset_of!(SwapChain4Table, swap_chain1_get_background_color),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain1::SetRotation",
        core::mem::offset_of!(SwapChain4Table, swap_chain1_set_rotation),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain1::GetRotation",
        core::mem::offset_of!(SwapChain4Table, swap_chain1_get_rotation),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain2::SetSourceSize",
        core::mem::offset_of!(SwapChain4Table, swap_chain2_set_source_size),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain2::GetSourceSize",
        core::mem::offset_of!(SwapChain4Table, swap_chain2_get_source_size),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain2::SetMaximumFrameLatency",
        core::mem::offset_of!(SwapChain4Table, swap_chain2_set_maximum_frame_latency),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain2::GetMaximumFrameLatency",
        core::mem::offset_of!(SwapChain4Table, swap_chain2_get_maximum_frame_latency),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain2::GetFrameLatencyWaitableObject",
        core::mem::offset_of!(
            SwapChain4Table,
            swap_chain2_get_frame_latency_waitable_object
        ),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain2::SetMatrixTransform",
        core::mem::offset_of!(SwapChain4Table, swap_chain2_set_matrix_transform),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain2::GetMatrixTransform",
        core::mem::offset_of!(SwapChain4Table, swap_chain2_get_matrix_transform),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain3::GetCurrentBackBufferIndex",
        core::mem::offset_of!(SwapChain4Table, swap_chain3_get_current_back_buffer_index),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain3::CheckColorSpaceSupport",
        core::mem::offset_of!(SwapChain4Table, swap_chain3_check_color_space_support),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain3::SetColorSpace1",
        core::mem::offset_of!(SwapChain4Table, swap_chain3_set_color_space1),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain3::ResizeBuffers1",
        core::mem::offset_of!(SwapChain4Table, swap_chain3_resize_buffers1),
    ),
    (
        "IDXGISwapChain4",
        "IDXGISwapChain4::SetHDRMetaData",
        core::mem::offset_of!(SwapChain4Table, swap_chain4_set_hdr_meta_data),
    ),
    (
        "IDXGISwapChainMedia",
        "IDXGISwapChainMedia::GetFrameStatisticsMedia",
        core::mem::offset_of!(
            SwapChainMediaTable,
            swap_chain_media_get_frame_statistics_media
        ),
    ),
    (
        "IDXGISwapChainMedia",
        "IDXGISwapChainMedia::SetPresentDuration",
        core::mem::offset_of!(SwapChainMediaTable, swap_chain_media_set_present_duration),
    ),
    (
        "IDXGISwapChainMedia",
        "IDXGISwapChainMedia::CheckPresentDurationSupport",
        core::mem::offset_of!(
            SwapChainMediaTable,
            swap_chain_media_check_present_duration_support
        ),
    ),
    (
        "IDXGraphicsAnalysis",
        "IDXGraphicsAnalysis::BeginCapture",
        core::mem::offset_of!(GraphicsAnalysisTable, graphics_analysis_begin_capture),
    ),
    (
        "IDXGraphicsAnalysis",
        "IDXGraphicsAnalysis::EndCapture",
        core::mem::offset_of!(GraphicsAnalysisTable, graphics_analysis_end_capture),
    ),
];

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
