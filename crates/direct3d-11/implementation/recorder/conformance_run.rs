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
/// a method a glue answers from its own record answers its values drawn in order from a new source (`Held::Drawn`), a
/// method no glue carries its type's made value (`Held::Made`); that every such method is reached; and that each method
/// called only on kinds the suite has no maker of is reached by nothing, so that none is left unheld.
///
/// No comparison through both glues sees these answers, so that the recorder drawing another value first, or answering
/// another value, is seen only here.
#[test]
fn every_answer_not_compared_holds_the_recorders_values() {
    let every = wcontainers_direct3d_11_conformance::every_answer_of(
        wcontainers_direct3d_11_recorder::Recorder,
    );
    let drawn: &[&str] = &[
        wcontainers_direct3d_11::names::ID3D11_ASYNCHRONOUS_GET_DATA_SIZE,
        wcontainers_direct3d_11::names::ID3D11_BUFFER_GET_DESC,
        wcontainers_direct3d_11::names::ID3D11_DEVICE1_CREATE_DEFERRED_CONTEXT1,
        wcontainers_direct3d_11::names::ID3D11_DEVICE2_CREATE_DEFERRED_CONTEXT2,
        wcontainers_direct3d_11::names::ID3D11_DEVICE3_CREATE_DEFERRED_CONTEXT3,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CREATE_DEFERRED_CONTEXT,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT1_DISCARD_RESOURCE,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT1_DISCARD_VIEW,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT1_DISCARD_VIEW1,
        wcontainers_direct3d_11::names::ID3D11_MULTITHREAD_ENTER,
        wcontainers_direct3d_11::names::ID3D11_MULTITHREAD_LEAVE,
        wcontainers_direct3d_11::names::ID3D11_MULTITHREAD_SET_MULTITHREAD_PROTECTED,
        wcontainers_direct3d_11::names::ID3D11_QUERY_GET_DESC,
        wcontainers_direct3d_11::names::ID3D11_RESOURCE_GET_TYPE,
        wcontainers_direct3d_11::names::ID3D11_SWITCH_TO_REF_SET_USE_REF,
        wcontainers_direct3d_11::names::ID3D11_TEXTURE_1D_GET_DESC,
        wcontainers_direct3d_11::names::ID3D11_TEXTURE_2D_GET_DESC,
        wcontainers_direct3d_11::names::ID3D11_TEXTURE_3D_GET_DESC,
        wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_RELEASE_DECODER_BUFFER,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_DEVICE2_OFFER_RESOURCES,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_DEVICE2_RECLAIM_RESOURCES,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_DEVICE4_OFFER_RESOURCES1,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_DEVICE4_RECLAIM_RESOURCES1,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_FACTORY_CREATE_SOFTWARE_ADAPTER,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_UN_MAP_DESKTOP_SURFACE,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_SURFACE1_GET_DC,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_SURFACE1_RELEASE_DC,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_SURFACE_GET_DESC,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_SURFACE_UNMAP,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_DESC,];
    let made: &[&str] = &[
        wcontainers_direct3d_11::names::ID3D11_CLASS_INSTANCE_GET_INSTANCE_NAME,
        wcontainers_direct3d_11::names::ID3D11_CLASS_INSTANCE_GET_TYPE_NAME,
        wcontainers_direct3d_11::names::ID3D11_DEVICE2_GET_RESOURCE_TILING,
        wcontainers_direct3d_11::names::ID3D11_DEVICE3_CREATE_TEXTURE_2D1,
        wcontainers_direct3d_11::names::ID3D11_DEVICE3_CREATE_TEXTURE_3D1,
        wcontainers_direct3d_11::names::ID3D11_DEVICE3_READ_FROM_SUBRESOURCE,
        wcontainers_direct3d_11::names::ID3D11_DEVICE3_WRITE_TO_SUBRESOURCE,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CHECK_COUNTER,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_GET_PRIVATE_DATA,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CHILD_GET_PRIVATE_DATA,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT2_UPDATE_TILES,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_CS_GET_SHADER,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_DS_GET_SHADER,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_GS_GET_SHADER,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_HS_GET_SHADER,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_PS_GET_SHADER,
        wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_VS_GET_SHADER,
        wcontainers_direct3d_11::names::ID3D11_FENCE_CREATE_SHARED_HANDLE,
        wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_ADD_RETRIEVAL_FILTER_ENTRIES,
        wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_ADD_STORAGE_FILTER_ENTRIES,
        wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_GET_MESSAGE,
        wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_GET_RETRIEVAL_FILTER,
        wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_GET_STORAGE_FILTER,
        wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_PUSH_RETRIEVAL_FILTER,
        wcontainers_direct3d_11::names::ID3D11_INFO_QUEUE_PUSH_STORAGE_FILTER,
        wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT1_SUBMIT_DECODER_BUFFERS1,
        wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT3_SUBMIT_DECODER_BUFFERS2,
        wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_DECODER_EXTENSION,
        wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_GET_DECODER_BUFFER,
        wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_SUBMIT_DECODER_BUFFERS,
        wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_VIDEO_PROCESSOR_BLT,
        wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_VIDEO_PROCESSOR_SET_OUTPUT_CONSTRICTION,
        wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_VIDEO_PROCESSOR_SET_OUTPUT_EXTENSION,
        wcontainers_direct3d_11::names::ID3D11_VIDEO_CONTEXT_VIDEO_PROCESSOR_SET_STREAM_EXTENSION,
        wcontainers_direct3d_11::names::ID3D11_VIEW_GET_RESOURCE,
        wcontainers_direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_REGISTER_DESTRUCTION_CALLBACK,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_DEVICE_QUERY_RESOURCE_RESIDENCY,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_FACTORY4_ENUM_ADAPTER_BY_LUID,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_RETRIEVAL_FILTER_ENTRIES,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_STORAGE_FILTER_ENTRIES,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_MESSAGE,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_RETRIEVAL_FILTER,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_STORAGE_FILTER,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_RETRIEVAL_FILTER,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_STORAGE_FILTER,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_MAP_DESKTOP_SURFACE,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_RESOURCE1_CREATE_SHARED_HANDLE,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_SURFACE_MAP,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_PRESENT1,
        wcontainers_directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_RESIZE_BUFFERS1,];
    for (places, held) in [
        (
            drawn,
            wcontainers_component_object_model_conformance::Held::Drawn,
        ),
        (
            made,
            wcontainers_component_object_model_conformance::Held::Made,
        ),
    ] {
        let report =
            wcontainers_component_object_model_conformance::held_answers(&every, places, held);
        println!(
            "ANSWERS NOT COMPARED, {held:?}: {} methods, {} answers held, {} unreached, {} other",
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
            "an answer not compared is not the recorder's documented value"
        );
    }
    let none_makes: &[&str] = &[wcontainers_direct3d_common::names::ID3D_BLOB_GET_BUFFER_POINTER];
    let report = wcontainers_component_object_model_conformance::held_answers(
        &every,
        none_makes,
        wcontainers_component_object_model_conformance::Held::Made,
    );
    println!(
        "ANSWERS NOT COMPARED, reached by nothing: {} methods",
        none_makes.len()
    );
    assert_eq!(
        report.unreached,
        none_makes
            .iter()
            .map(|place| place.to_string())
            .collect::<Vec<String>>(),
        "a method of a kind the suite makes none of is reached"
    );
}
