//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The conformance suite of direct3d-11, run on this implementation.

wcontainers_direct3d_11_conformance::tests!(recorder());

/// Returns the recorder, whose getters of a bound object answer one from now on.
fn recorder() -> wcontainers_direct3d_11_recorder::Recorder {
    wcontainers_direct3d_11_recorder::answer_bound(true);
    wcontainers_direct3d_11_recorder::Recorder
}

/// Checks that every answer of the recorder's that both glues carry holds its known values.
#[test]
fn every_answer_holds_known_values() {
    assert_eq!(
        wcontainers_direct3d_11_conformance::drives::answers_not_known(
            &wcontainers_direct3d_11_conformance::suite(),
            recorder()
        ),
        Vec::<String>::new()
    );
}

/// The recorder's logs, which the drives read.
const LOGS: wcontainers_component_object_model_conformance::answers::Logs =
    wcontainers_component_object_model_conformance::answers::Logs {
        logged: wcontainers_direct3d_11_recorder::arguments_logged,
        since: wcontainers_direct3d_11_recorder::received_since,
        calls: wcontainers_direct3d_11_recorder::calls,
        lists: wcontainers_direct3d_11_recorder::answer_lists_of,
    };

/// Checks that each limit the suite drives a list to is one its method has, with the answer its type gives a refusal.
#[test]
fn every_limit_is_one_its_method_has() {
    assert_eq!(
        wcontainers_component_object_model_conformance::limits::differences(
            "direct3d_11",
            &wcontainers_direct3d_11_conformance::LIMITS
        ),
        Vec::<String>::new()
    );
}

/// Checks that each call of the suite's drives is compared, passed and logged whole, but for what is named with its reason.
#[test]
fn every_call_is_whole_or_says_why_not() {
    assert_eq!(
        wcontainers_direct3d_11_conformance::drives::calls_not_whole(
            &wcontainers_direct3d_11_conformance::suite(),
            || recorder(),
            LOGS
        ),
        Vec::<String>::new()
    );
}

/// Checks that the recorder asked to fail, to answer nothing or to end each list in none does so for every method, but for
/// what is named with its reason.
#[test]
fn every_method_answers_otherwise_where_asked_to() {
    use wcontainers_direct3d_11_recorder::{answer_failures, answer_last_none, answer_none};
    assert_eq!(
        wcontainers_direct3d_11_conformance::drives::answers_not_otherwise(
            &wcontainers_direct3d_11_conformance::suite(),
            || recorder(),
            LOGS,
            [answer_failures, answer_none, answer_last_none]
        ),
        Vec::<String>::new()
    );
}

/// Checks the recorder's answers to the methods the suite compares no answer of: each is its own text, or its call is logged.
#[test]
fn every_answer_not_compared_holds_the_recorders_values() {
    let held = wcontainers_direct3d_11_conformance::drives::NotCompared {
        answers: &[
        (wcontainers_direct3d_11::names::ID3D11_ASYNCHRONOUS_GET_DATA_SIZE, "2"),
        (wcontainers_direct3d_11::names::ID3D11_BUFFER_GET_DESC, "BufferDesc { byte_width: 2, usage: Usage(3), bind_flags: 4, cpu_access_flags: 5, misc_flags: 6, structure_byte_stride: 7 }"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE1_CREATE_DEFERRED_CONTEXT1, "Ok(an object)"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE2_CREATE_DEFERRED_CONTEXT2, "Ok(an object)"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE2_GET_RESOURCE_TILING, "(0, PackedMipDesc { num_standard_mips: 0, num_packed_mips: 0, num_tiles_for_packed_mips: 0, start_tile_index_in_overall_resource: 0 }, TileShape { width_in_texels: 0, height_in_texels: 0, depth_in_texels: 0 }, [])"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE3_CREATE_DEFERRED_CONTEXT3, "Ok(an object)"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE3_CREATE_TEXTURE_2D1, "Err(0x80004001)"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE3_CREATE_TEXTURE_3D1, "Err(0x80004001)"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CHECK_COUNTER, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CREATE_DEFERRED_CONTEXT, "Ok(an object)"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_GET_PRIVATE_DATA, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CHILD_GET_PRIVATE_DATA, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_CS_GET_SHADER, "(None, [])"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_DS_GET_SHADER, "(None, [])"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_GS_GET_SHADER, "(None, [])"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_HS_GET_SHADER, "(None, [])"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_PS_GET_SHADER, "(None, [])"),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_VS_GET_SHADER, "(None, [])"),
        (wcontainers_direct3d_11::names::ID3D11_FENCE_CREATE_SHARED_HANDLE, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_ADD_RETRIEVAL_FILTER_ENTRIES, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_ADD_STORAGE_FILTER_ENTRIES, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_GET_MESSAGE, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_GET_RETRIEVAL_FILTER, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_GET_STORAGE_FILTER, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_PUSH_RETRIEVAL_FILTER, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_PUSH_STORAGE_FILTER, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_MULTITHREAD_SET_MULTITHREAD_PROTECTED, "true"),
        (wcontainers_direct3d_11::names::ID3D11_QUERY_GET_DESC, "QueryDesc { query: QueryKind(2), misc_flags: 3 }"),
        (wcontainers_direct3d_11::names::ID3D11_RESOURCE_GET_TYPE, "ResourceDimension(2)"),
        (wcontainers_direct3d_11::names::ID3D11_SWITCH_TO_REF_SET_USE_REF, "true"),
        (wcontainers_direct3d_11::names::ID3D11_TEXTURE_1D_GET_DESC, "Texture1DDesc { width: 2, mip_levels: 3, array_size: 4, format: Format(5), usage: Usage(6), bind_flags: 7, cpu_access_flags: 8, misc_flags: 9 }"),
        (wcontainers_direct3d_11::names::ID3D11_TEXTURE_2D_GET_DESC, "Texture2DDesc { width: 2, height: 3, mip_levels: 4, array_size: 5, format: Format(6), sample_desc: SampleDesc { count: 7, quality: 8 }, usage: Usage(9), bind_flags: 10, cpu_access_flags: 11, misc_flags: 12 }"),
        (wcontainers_direct3d_11::names::ID3D11_TEXTURE_3D_GET_DESC, "Texture3DDesc { width: 2, height: 3, depth: 4, mip_levels: 5, format: Format(6), usage: Usage(7), bind_flags: 8, cpu_access_flags: 9, misc_flags: 10 }"),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT1_SUBMIT_DECODER_BUFFERS1, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT3_SUBMIT_DECODER_BUFFERS2, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_DECODER_EXTENSION, "0"),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_GET_DECODER_BUFFER, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_RELEASE_DECODER_BUFFER, "Ok(())"),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_SUBMIT_DECODER_BUFFERS, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_VIDEO_PROCESSOR_BLT, "Err(HResult(-2147467263))"),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_VIDEO_PROCESSOR_SET_OUTPUT_EXTENSION, "0"),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_VIDEO_PROCESSOR_SET_STREAM_EXTENSION, "0"),
        (wcontainers_direct3d_11::names::ID3D11_VIEW_GET_RESOURCE, "None"),
        (wcontainers_direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_REGISTER_DESTRUCTION_CALLBACK, "Err(HResult(-2147467263))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_DEVICE2_OFFER_RESOURCES, "Ok(())"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_DEVICE2_RECLAIM_RESOURCES, "Ok([true, false])"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_DEVICE4_OFFER_RESOURCES1, "Ok(())"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_DEVICE4_RECLAIM_RESOURCES1, "Ok([ReclaimResourceResults(2), ReclaimResourceResults(3)])"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_DEVICE_QUERY_RESOURCE_RESIDENCY, "Err(HResult(-2147467263))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_FACTORY4_ENUM_ADAPTER_BY_LUID, "Err(0x80004001)"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_FACTORY_CREATE_SOFTWARE_ADAPTER, "Ok(an object)"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_RETRIEVAL_FILTER_ENTRIES, "Err(HResult(-2147467263))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_STORAGE_FILTER_ENTRIES, "Err(HResult(-2147467263))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_MESSAGE, "Err(HResult(-2147467263))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_RETRIEVAL_FILTER, "Err(HResult(-2147467263))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_STORAGE_FILTER, "Err(HResult(-2147467263))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_RETRIEVAL_FILTER, "Err(HResult(-2147467263))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_STORAGE_FILTER, "Err(HResult(-2147467263))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA, "Err(HResult(-2147467263))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_MAP_DESKTOP_SURFACE, "Err(HResult(-2147467263))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_UN_MAP_DESKTOP_SURFACE, "Ok(())"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_RESOURCE1_CREATE_SHARED_HANDLE, "Err(HResult(-2147467263))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SURFACE1_GET_DC, "Ok(Hdc(2))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SURFACE1_RELEASE_DC, "Ok(())"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SURFACE_GET_DESC, "Ok(SurfaceDesc { width: 2, height: 3, format: Format(4), sample_desc: SampleDesc { count: 5, quality: 6 } })"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SURFACE_MAP, "Err(HResult(-2147467263))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SURFACE_UNMAP, "Ok(())"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_PRESENT1, "Err(HResult(-2147467263))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_RESIZE_BUFFERS1, "Err(HResult(-2147467263))"),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_DESC, "Ok(SwapChainDesc { buffer_desc: ModeDesc { width: 2, height: 3, refresh_rate: Rational { numerator: 4, denominator: 5 }, format: Format(6), scanline_ordering: ModeScanlineOrder(7), scaling: ModeScaling(8) }, sample_desc: SampleDesc { count: 9, quality: 10 }, buffer_usage: Usage(11), buffer_count: 12, output_window: Hwnd(13), windowed: true, swap_effect: SwapEffect(14), flags: 15 })"),],
        logged: &[
        wcontainers_direct3d_11::names::ID3D11_CLASS_INSTANCE_GET_INSTANCE_NAME,
        wcontainers_direct3d_11::names::ID3D11_CLASS_INSTANCE_GET_TYPE_NAME,
        wcontainers_direct3d_11::names::ID3D11_DEVICE3_READ_FROM_SUBRESOURCE,
        wcontainers_direct3d_11::names::ID3D11_DEVICE3_WRITE_TO_SUBRESOURCE,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT1_DISCARD_RESOURCE,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT1_DISCARD_VIEW,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT1_DISCARD_VIEW1,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT2_UPDATE_TILES,
        wcontainers_direct3d_11::names::ID3D11_MULTITHREAD_ENTER,
        wcontainers_direct3d_11::names::ID3D11_MULTITHREAD_LEAVE,
        wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_VIDEO_PROCESSOR_SET_OUTPUT_CONSTRICTION,],
        unmade: &[
        wcontainers_direct3d_common::names::ID3D_BLOB_GET_BUFFER_POINTER,],
    };
    assert_eq!(
        wcontainers_direct3d_11_conformance::drives::answers_not_compared(
            &wcontainers_direct3d_11_conformance::suite(),
            || recorder(),
            LOGS,
            held
        ),
        Vec::<String>::new()
    );
}
