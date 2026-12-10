//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The conformance suite of direct3d-11, run on this implementation.

wcontainers_direct3d_11_conformance::tests!(wcontainers_direct3d_11_recorder::Recorder);

/// Checks that every answer of the recorder's that both glues carry holds known values: no number in it is zero
/// (`holds_a_zero`), an answer of one number is the method's first known value after the salt of the caller's bytes it
/// writes (`not_first_known_values`), and the caller's bytes it wrote are the known bytes of that salt
/// (`not_known_bytes`).
///
/// Every such answer holds known values, never a type's default (recorder.rs `KnownValues`), so that a glue zeroing one
/// is seen, and a method draws them from a new source, so that one that drew another value first is seen; a method the
/// suite compares no answer of is held by `every_answer_not_compared_holds_the_recorders_values`.
#[test]
fn every_answer_holds_known_values() {
    let answers =
        wcontainers_direct3d_11_conformance::answers_of(wcontainers_direct3d_11_recorder::Recorder);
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
        "the caller's bytes written are not the known bytes of the first salt"
    );
}

/// Checks that every answer of a method the suite compares no answer of holds what the recorder documents (recorder.rs):
/// success or E_NOTIMPL as the method's own answer is (`Answered`), and the values of a method a glue answers from its own
/// record drawn in order from a new source (`Held::Drawn`), those of a method no glue carries its type's made value
/// (`Held::Made`); that every such method is reached; and that each method called only on kinds the suite has no maker of
/// is reached by nothing, so that none is left unheld.
///
/// No comparison through both glues sees these answers, so that the recorder failing where it succeeds, succeeding where it
/// fails, drawing another value first, or answering another value, is seen only here.
#[test]
fn every_answer_not_compared_holds_the_recorders_values() {
    let every = wcontainers_direct3d_11_conformance::every_answer_of(
        wcontainers_direct3d_11_recorder::Recorder,
    );
    let places: &[(&str, wcontainers_component_object_model_conformance::Answered)] = &[
        (wcontainers_direct3d_11::names::ID3D11_ASYNCHRONOUS_GET_DATA_SIZE, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_BUFFER_GET_DESC, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE1_CREATE_DEFERRED_CONTEXT1, wcontainers_component_object_model_conformance::Answered::Succeeds),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE2_CREATE_DEFERRED_CONTEXT2, wcontainers_component_object_model_conformance::Answered::Succeeds),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE3_CREATE_DEFERRED_CONTEXT3, wcontainers_component_object_model_conformance::Answered::Succeeds),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CREATE_DEFERRED_CONTEXT, wcontainers_component_object_model_conformance::Answered::Succeeds),
        (wcontainers_direct3d_11::names::ID3D11_MULTITHREAD_SET_MULTITHREAD_PROTECTED, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_QUERY_GET_DESC, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_RESOURCE_GET_TYPE, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_SWITCH_TO_REF_SET_USE_REF, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_TEXTURE_1D_GET_DESC, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_TEXTURE_2D_GET_DESC, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_TEXTURE_3D_GET_DESC, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_RELEASE_DECODER_BUFFER, wcontainers_component_object_model_conformance::Answered::Succeeds),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_DEVICE2_OFFER_RESOURCES, wcontainers_component_object_model_conformance::Answered::Succeeds),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_DEVICE2_RECLAIM_RESOURCES, wcontainers_component_object_model_conformance::Answered::Succeeds),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_DEVICE4_OFFER_RESOURCES1, wcontainers_component_object_model_conformance::Answered::Succeeds),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_DEVICE4_RECLAIM_RESOURCES1, wcontainers_component_object_model_conformance::Answered::Succeeds),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_FACTORY_CREATE_SOFTWARE_ADAPTER, wcontainers_component_object_model_conformance::Answered::Succeeds),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_UN_MAP_DESKTOP_SURFACE, wcontainers_component_object_model_conformance::Answered::Succeeds),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SURFACE1_GET_DC, wcontainers_component_object_model_conformance::Answered::Succeeds),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SURFACE1_RELEASE_DC, wcontainers_component_object_model_conformance::Answered::Succeeds),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SURFACE_GET_DESC, wcontainers_component_object_model_conformance::Answered::Succeeds),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SURFACE_UNMAP, wcontainers_component_object_model_conformance::Answered::Succeeds),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_DESC, wcontainers_component_object_model_conformance::Answered::Succeeds),];
    let report = wcontainers_component_object_model_conformance::held_answers(
        &every,
        places,
        wcontainers_component_object_model_conformance::Held::Drawn,
    );
    println!(
        "ANSWERS NOT COMPARED, Drawn: {} methods, {} answers held, {} unreached, {} other",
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
        "an answer not compared is not the recorder's documented answer"
    );
    let places: &[(&str, wcontainers_component_object_model_conformance::Answered)] = &[
        (wcontainers_direct3d_11::names::ID3D11_DEVICE2_GET_RESOURCE_TILING, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE3_CREATE_TEXTURE_2D1, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE3_CREATE_TEXTURE_3D1, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CHECK_COUNTER, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_GET_PRIVATE_DATA, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CHILD_GET_PRIVATE_DATA, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_CS_GET_SHADER, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_DS_GET_SHADER, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_GS_GET_SHADER, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_HS_GET_SHADER, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_PS_GET_SHADER, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_VS_GET_SHADER, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_FENCE_CREATE_SHARED_HANDLE, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_ADD_RETRIEVAL_FILTER_ENTRIES, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_ADD_STORAGE_FILTER_ENTRIES, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_GET_MESSAGE, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_GET_RETRIEVAL_FILTER, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_GET_STORAGE_FILTER, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_PUSH_RETRIEVAL_FILTER, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_PUSH_STORAGE_FILTER, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT1_SUBMIT_DECODER_BUFFERS1, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT3_SUBMIT_DECODER_BUFFERS2, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_DECODER_EXTENSION, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_GET_DECODER_BUFFER, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_SUBMIT_DECODER_BUFFERS, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_VIDEO_PROCESSOR_BLT, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_VIDEO_PROCESSOR_SET_OUTPUT_EXTENSION, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_VIDEO_PROCESSOR_SET_STREAM_EXTENSION, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_11::names::ID3D11_VIEW_GET_RESOURCE, wcontainers_component_object_model_conformance::Answered::Returns),
        (wcontainers_direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_REGISTER_DESTRUCTION_CALLBACK, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_DEVICE_QUERY_RESOURCE_RESIDENCY, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_FACTORY4_ENUM_ADAPTER_BY_LUID, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_RETRIEVAL_FILTER_ENTRIES, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_STORAGE_FILTER_ENTRIES, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_MESSAGE, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_RETRIEVAL_FILTER, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_STORAGE_FILTER, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_RETRIEVAL_FILTER, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_STORAGE_FILTER, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_MAP_DESKTOP_SURFACE, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_RESOURCE1_CREATE_SHARED_HANDLE, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SURFACE_MAP, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_PRESENT1, wcontainers_component_object_model_conformance::Answered::Fails),
        (wcontainers_directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_RESIZE_BUFFERS1, wcontainers_component_object_model_conformance::Answered::Fails),];
    let report = wcontainers_component_object_model_conformance::held_answers(
        &every,
        places,
        wcontainers_component_object_model_conformance::Held::Made,
    );
    println!(
        "ANSWERS NOT COMPARED, Made: {} methods, {} answers held, {} unreached, {} other",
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
        "an answer not compared is not the recorder's documented answer"
    );
    let none_makes: &[&str] = &[wcontainers_direct3d_common::names::ID3D_BLOB_GET_BUFFER_POINTER];
    println!(
        "ANSWERS NOT COMPARED, reached by nothing: {} methods",
        none_makes.len()
    );
    assert_eq!(
        wcontainers_component_object_model_conformance::unreached(&every, none_makes),
        none_makes
            .iter()
            .map(|place| place.to_string())
            .collect::<Vec<String>>(),
        "a method of a kind the suite makes none of is reached"
    );
}
