//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The conformance suite of directx-graphics-infrastructure, run on this implementation.

wcontainers_directx_graphics_infrastructure_conformance::tests!(
    wcontainers_directx_graphics_infrastructure_recorder::Recorder
);

/// Checks that every answer of the recorder's that both glues carry holds its known values.
#[test]
fn every_answer_holds_known_values() {
    assert_eq!(
        wcontainers_directx_graphics_infrastructure_conformance::drives::answers_not_known(
            &wcontainers_directx_graphics_infrastructure_conformance::suite(),
            wcontainers_directx_graphics_infrastructure_recorder::Recorder
        ),
        Vec::<String>::new()
    );
}

/// The recorder's logs, which the drives read.
const LOGS: wcontainers_component_object_model_conformance::answers::Logs =
    wcontainers_component_object_model_conformance::answers::Logs {
        logged: wcontainers_directx_graphics_infrastructure_recorder::arguments_logged,
        since: wcontainers_directx_graphics_infrastructure_recorder::received_since,
        calls: wcontainers_directx_graphics_infrastructure_recorder::calls,
        lists: wcontainers_directx_graphics_infrastructure_recorder::answer_lists_of,
    };

/// Checks that each limit the suite drives a list to is one its method has, with the answer its type gives a refusal.
#[test]
fn every_limit_is_one_its_method_has() {
    assert_eq!(
        wcontainers_component_object_model_conformance::limits::differences(
            "directx_graphics_infrastructure",
            &wcontainers_directx_graphics_infrastructure_conformance::LIMITS
        ),
        Vec::<String>::new()
    );
}

/// Checks that each call of the suite's drives is compared, passed and logged whole, but for what is named with its reason.
#[test]
fn every_call_is_whole_or_says_why_not() {
    assert_eq!(
        wcontainers_directx_graphics_infrastructure_conformance::drives::calls_not_whole(
            &wcontainers_directx_graphics_infrastructure_conformance::suite(),
            || wcontainers_directx_graphics_infrastructure_recorder::Recorder,
            LOGS
        ),
        Vec::<String>::new()
    );
}

/// Checks that the recorder asked to fail, to answer nothing or to end each list in none does so for every method, but for
/// what is named with its reason.
#[test]
fn every_method_answers_otherwise_where_asked_to() {
    use wcontainers_directx_graphics_infrastructure_recorder::{
        answer_failures, answer_last_none, answer_none,
    };
    assert_eq!(
        wcontainers_directx_graphics_infrastructure_conformance::drives::answers_not_otherwise(
            &wcontainers_directx_graphics_infrastructure_conformance::suite(),
            || wcontainers_directx_graphics_infrastructure_recorder::Recorder,
            LOGS,
            [answer_failures, answer_none, answer_last_none]
        ),
        Vec::<String>::new()
    );
}

/// Checks the recorder's answers to the methods the suite compares no answer of: each is its own text, or its call is logged.
#[test]
fn every_answer_not_compared_holds_the_recorders_values() {
    let held = wcontainers_directx_graphics_infrastructure_conformance::drives::NotCompared {
        answers: &[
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
        logged: &[],
        unmade: &[],
    };
    assert_eq!(
        wcontainers_directx_graphics_infrastructure_conformance::drives::answers_not_compared(
            &wcontainers_directx_graphics_infrastructure_conformance::suite(),
            || wcontainers_directx_graphics_infrastructure_recorder::Recorder,
            LOGS,
            held
        ),
        Vec::<String>::new()
    );
}
