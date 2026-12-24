//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of what the C caller's sweeps must reach, on lists made up here of known methods.

use super::super::interfaces::interfaces_tests::typed;
use super::*;

/// Returns what of `told` is of the method of key `place`.
fn of<'a>(told: &'a [String], place: &str) -> Vec<&'a str> {
    told.iter()
        .filter(|told| told.split(": ").next() == Some(place))
        .map(String::as_str)
        .collect()
}

/// A method's counts, the fields of its descriptions and its texts are each limited, by what d3d12.h's and d3d11.h's methods take.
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
            "id3d12device::createrootsignature: a count, fields and texts limited (true, 0, 0), drawn (false, 0, 0)"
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
            "id3d12device::createcomputepipelinestate: a count, fields and texts limited (false, 2, 0), drawn (false, 1, 0)"
        ]
    );
    assert_eq!(
        of(&told, &key_of(set)),
        [
            "id3d12graphicscommandlist::setdescriptorheaps: a count, fields and texts limited (true, 0, 0), drawn (true, 0, 1)"
        ]
    );
    assert_eq!(
        of(&told, &key_of(shared)),
        [
            "id3d11device1::opensharedresourcebyname: a count, fields and texts limited (false, 0, 1), drawn (false, 0, 0)"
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

/// The entries passed an interface's id are those that answer an object of any kind, alone or beside another answer.
#[test]
fn an_entry_that_answers_any_object_takes_an_id() {
    let told = ids_differing(&[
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
    assert!(
        told.contains(&buffer) && !ids_differing(&["IDXGISwapChain::GetBuffer"]).contains(&buffer)
    );
}

/// Another out is compared only where a method answers several values, one of them of one size, and lets an out be null.
#[test]
fn an_entry_that_writes_several_outs_is_compared() {
    let footprints = "ID3D12Device::GetCopyableFootprints";
    let signal = "ID3D12Fence::GetCompletedValue";
    let told = |optional: &[&str], compared: &[&str]| compared_differing(optional, compared);
    assert_eq!(told(&[footprints], &[footprints]), Vec::<String>::new());
    assert_eq!(told(&[footprints], &[]), [key_of(footprints)]);
    assert_eq!(told(&[], &[footprints]), [key_of(footprints)]);
    assert_eq!(
        told(&[signal], &[]),
        Vec::<String>::new(),
        "one answer alone"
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

/// A method left out by name is no sweep's to reach.
#[test]
fn a_method_left_out_is_swept_by_none() {
    let interfaces = Interfaces::of_every_api();
    let swept = swept(&interfaces);
    assert!(
        swept.contains_key("id3d11device::createbuffer")
            && !swept.contains_key("id3d11device::createdeferredcontext")
    );
}
