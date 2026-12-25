//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The conformance suite of directx-graphics-infrastructure, run on this implementation.

wcontainers_directx_graphics_infrastructure_conformance::tests!(
    wcontainers_directx_graphics_infrastructure_recorder::Recorder
);

/// Checks that every answer of the recorder's that both glues carry holds known values: no number in it is zero
/// (`holds_a_zero`), an answer of one number is the method's first known value (`not_first_known_values`), and the
/// caller's bytes it wrote are the known bytes of the first number drawn (`not_known_bytes`).
///
/// Every such answer holds known values, never a type's default (recorder.rs `KnownValues`), so that a glue zeroing one
/// is seen, and a method draws them from a new source, so that one that drew another value first is seen; a method the
/// suite compares no answer of is held by `every_answer_not_compared_holds_the_recorders_values`.
#[test]
fn every_answer_holds_known_values() {
    let answers = wcontainers_directx_graphics_infrastructure_conformance::answers_of(
        wcontainers_directx_graphics_infrastructure_recorder::Recorder,
    );
    let zeros: Vec<&String> = answers
        .iter()
        .filter(|line| wcontainers_component_object_model_conformance::holds_a_zero(line))
        .collect();
    let (numbers, other) =
        wcontainers_component_object_model_conformance::not_first_known_values(&answers);
    let (written, other_bytes) =
        wcontainers_component_object_model_conformance::not_known_bytes(&answers);
    println!(
        "ANSWERS OF KNOWN VALUES: {} answers, {} of one number, {} holding a zero, {} of one number not the first known value, {} of written bytes, {} not the known bytes",
        answers.len(),
        numbers,
        zeros.len(),
        other.len(),
        written,
        other_bytes.len()
    );
    assert!(!answers.is_empty(), "the recorder answered nothing");
    assert_eq!(
        zeros,
        Vec::<&String>::new(),
        "an answer of the recorder's holds a zero"
    );
    assert_eq!(
        other,
        Vec::<String>::new(),
        "an answer of one number is not the first known value"
    );
    assert_eq!(
        other_bytes,
        Vec::<String>::new(),
        "the caller's bytes written are not the known bytes of the first number drawn"
    );
}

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
    use wcontainers_directx_graphics_infrastructure_recorder::{
        answer_lists_of, arguments_logged, received_since,
    };
    let lines = wcontainers_directx_graphics_infrastructure_conformance::answers_received_of(
        wcontainers_directx_graphics_infrastructure_recorder::Recorder,
        arguments_logged,
        received_since,
    );
    let limits = wcontainers_directx_graphics_infrastructure_conformance::limits_received_of(
        wcontainers_directx_graphics_infrastructure_recorder::Recorder,
        false,
        arguments_logged,
        received_since,
        answer_lists_of,
    );
    assert_eq!(
        wcontainers_component_object_model_conformance::whole::differences(
            "directx_graphics_infrastructure",
            &lines,
            &limits,
            &wcontainers_directx_graphics_infrastructure_conformance::objects_made_of(
                wcontainers_directx_graphics_infrastructure_recorder::Recorder
            )
        ),
        Vec::<String>::new()
    );
}

/// Checks that the recorder asked to fail, to answer nothing or to end each list in none does so for every method, but for
/// what is named with its reason.
#[test]
fn every_method_answers_otherwise_where_asked_to() {
    use wcontainers_directx_graphics_infrastructure_recorder::{
        answer_failures, answer_last_none, answer_none, arguments_logged, received_since,
    };
    let answers = [answer_failures, answer_none, answer_last_none].map(|set| {
        wcontainers_directx_graphics_infrastructure_conformance::answers_received_while(
            wcontainers_directx_graphics_infrastructure_recorder::Recorder,
            set,
            arguments_logged,
            received_since,
        )
    });
    assert_eq!(
        wcontainers_component_object_model_conformance::otherwise::differences(
            "directx_graphics_infrastructure",
            &answers
        ),
        Vec::<String>::new()
    );
}

/// Checks the recorder's answers to the methods the suite compares no answer of.
///
/// Every answer is the text of the recorder's answer (recorder.rs: E_NOTIMPL, a type's made value, or values drawn in
/// order from a new source); every call of such a method of no result is in the recorder's log; every such method is
/// reached; and each method called only on kinds the suite has no maker of is reached by nothing, so that none is left
/// unheld.
///
/// No comparison through both glues sees these answers, so that the recorder answering another value of any shape, or
/// not taking a call, is seen only here.
#[test]
fn every_answer_not_compared_holds_the_recorders_values() {
    let every = wcontainers_directx_graphics_infrastructure_conformance::every_answer_of(
        wcontainers_directx_graphics_infrastructure_recorder::Recorder,
    );
    let logged: &[&str] = &[];
    let none_makes: &[&str] = &[];
    let places: &[(&str, &str)] = &[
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
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_DESC, "Ok(SwapChainDesc { buffer_desc: ModeDesc { width: 2, height: 3, refresh_rate: Rational { numerator: 4, denominator: 5 }, format: Format(6), scanline_ordering: ModeScanlineOrder(7), scaling: ModeScaling(8) }, sample_desc: SampleDesc { count: 9, quality: 10 }, buffer_usage: Usage(11), buffer_count: 12, output_window: Hwnd(13), windowed: true, swap_effect: SwapEffect(14), flags: 15 })"),];
    let report = wcontainers_component_object_model_conformance::held_answers(&every, places);
    println!(
        "ANSWERS NOT COMPARED: {} methods, {} answers held, {} unreached, {} other",
        places.len(),
        report.answered,
        report.unreached.len(),
        report.other.len()
    );
    assert_eq!(
        report.unreached,
        Vec::<String>::new(),
        "a method the suite compares no answer of is reached by nothing"
    );
    assert_eq!(
        report.other,
        Vec::<String>::new(),
        "an answer not compared is not the recorder's answer"
    );
    let held: Vec<&str> = places
        .iter()
        .map(|(place, _)| *place)
        .chain(logged.iter().copied())
        .chain(none_makes.iter().copied())
        .collect();
    let held: std::collections::BTreeSet<String> = held
        .into_iter()
        .map(wcontainers_component_object_model_conformance::method_key)
        .collect();
    assert_eq!(
        held,
        wcontainers_component_object_model_conformance::whole::not_compared(
            "directx_graphics_infrastructure"
        ),
        "the methods held here are not those no answer is compared of"
    );
}
