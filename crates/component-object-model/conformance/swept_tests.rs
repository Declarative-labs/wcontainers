//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of what the C caller's sweeps must reach, on lists made up here of known methods.

use super::super::interfaces::interfaces_tests::typed;
use super::*;

/// Returns what of `told` is of the method of key `place`.
fn of<'a>(told: &'a [String], place: &str) -> Vec<&'a str> {
    told.iter()
        .filter_map(|told| told.strip_prefix(&format!("{place} ")))
        .collect()
}

#[test]
fn each_limit_a_method_draws_is_told_from_one_it_lacks() {
    let set = "ID3D12GraphicsCommandList::SetDescriptorHeaps";
    let pipeline = "ID3D12Device::CreateComputePipelineState";
    let shared = "ID3D11Device1::OpenSharedResourceByName";
    let layout = "ID3D11Device::CreateInputLayout";
    let whole = [
        (set, "count NumDescriptorHeaps"),
        (pipeline, "pDesc field CS.pShaderBytecode"),
        (pipeline, "pDesc field CachedPSO.pCachedBlob"),
        (shared, "text lpName"),
        (layout, "count NumElements"),
        (layout, "count BytecodeLength"),
    ];
    let told = limits_differing(&whole);
    for place in [set, pipeline, shared, layout] {
        assert_eq!(of(&told, &key_of(place)), Vec::<&str>::new());
    }
    assert_eq!(
        of(&told, "id3d12device::createrootsignature"),
        [
            "a count, fields and texts (false, 0, 0), of (true, 0, 0), are the limits drawn, not those its types have"
        ]
    );
    let told = limits_differing(&[
        (pipeline, "pDesc field CS.pShaderBytecode"),
        (set, "count NumDescriptorHeaps"),
        (set, "text pName"),
    ]);
    assert_eq!(
        of(&told, &key_of(pipeline)),
        [
            "a count, fields and texts (false, 1, 0), of (false, 2, 0), are the limits drawn, not those its types have"
        ]
    );
    assert_eq!(
        of(&told, &key_of(set)),
        [
            "a count, fields and texts (true, 0, 1), of (true, 0, 0), are the limits drawn, not those its types have"
        ]
    );
    assert_eq!(
        of(&told, &key_of(shared)),
        [
            "a count, fields and texts (false, 0, 0), of (false, 0, 1), are the limits drawn, not those its types have"
        ]
    );
    // A list the glue sizes by a description is limited by none; one that is answered is by its count.
    assert_eq!(of(&told, "id3d11device::createbuffer"), Vec::<&str>::new());
    assert_eq!(of(&told, "id3d11devicecontext::rsgetviewports").len(), 1);
}

#[test]
fn a_text_is_told_from_a_list() {
    assert_eq!(
        [
            "&core::ffi::CStr",
            "Option<&core::ffi::CStr>",
            "&[u16]",
            "&[u8]",
            "u16",
            "[u16; 2]"
        ]
        .map(|ty| is_a_text(&typed(ty))),
        [true, true, true, false, false, false]
    );
}

#[test]
fn an_entry_that_answers_any_object_takes_an_id() {
    let told_of = |with_id: &[&str]| -> Vec<String> {
        ids_differing_in(with_id)
            .into_iter()
            .map(|finding| finding.place)
            .collect()
    };
    let told = told_of(&[
        "ID3D12Device::CreateFence",
        "ID3D12Fence::GetCompletedValue",
    ]);
    assert!(!told.contains(&"id3d12device::createfence".to_string()));
    for place in [
        "id3d12fence::getcompletedvalue",
        "id3d12device::createqueryheap",
        "idxgisurface2::getresource",
        "createdxgifactory",
    ] {
        assert!(told.contains(&place.to_string()), "{place}");
    }
    assert!(!told.contains(&"id3d12fence::signal".to_string()));
    // The swap chain's buffer is of one kind, and asked for by its id all the same.
    let buffer = "idxgiswapchain::getbuffer".to_string();
    assert!(told.contains(&buffer) && !told_of(&["IDXGISwapChain::GetBuffer"]).contains(&buffer));
}

#[test]
fn an_entry_that_writes_several_outs_is_compared() {
    let footprints = "ID3D12Device::GetCopyableFootprints";
    let signal = "ID3D12Fence::GetCompletedValue";
    let told = |optional: &[&str], compared: &[&str]| -> Vec<String> {
        compared_differing_in(optional, compared)
            .into_iter()
            .map(|finding| finding.place)
            .collect()
    };
    assert_eq!(told(&[footprints], &[footprints]), Vec::<String>::new());
    assert_eq!(told(&[footprints], &[]), [key_of(footprints)]);
    assert_eq!(told(&[], &[footprints]), [key_of(footprints)]);
    assert_eq!(
        told(&[signal], &[]),
        Vec::<String>::new(),
        "one answer alone"
    );
    assert_eq!(
        told(&["ID3D11Device::CheckFormatSupport"], &[]),
        Vec::<String>::new(),
        "one answer, whatever it is given"
    );
    let bytes = "ID3D11VideoContext2::VideoProcessorGetOutputHDRMetaData";
    assert_eq!(
        told(&[bytes], &[]),
        [key_of(bytes)],
        "an answer beside the caller's bytes"
    );
    assert_eq!(
        told(&["ID3D11DeviceContext::GetData"], &[]),
        Vec::<String>::new(),
        "a status beside the caller's bytes"
    );
    let device = "D3D11CreateDevice";
    assert_eq!(
        told(&[device], &[]),
        [key_of(device)],
        "several answers where the call succeeds"
    );
    let interfaces = Interfaces::of_every_api();
    let sized = [
        "u32",
        "bool",
        "[u8; 4]",
        "enumerations::CommandListType",
        "structures::ResourceDesc",
        "Vec<u32>",
        "Option<u32>",
        "&<Self::Api as Direct3D12>::Fence",
        "UnknownObject<Self::Api>",
    ]
    .map(|ty| is_of_one_size(&interfaces, &typed(ty)));
    assert_eq!(
        sized,
        [true, true, true, true, true, false, false, false, false]
    );
}

#[test]
fn a_method_left_out_is_swept_by_none() {
    let interfaces = Interfaces::of_every_api();
    let swept = swept(&interfaces);
    assert!(
        swept.contains_key("id3d11device::createbuffer")
            && !swept.contains_key("id3d11device::createdeferredcontext")
    );
}
