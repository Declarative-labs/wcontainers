//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of which lists a suite's limit drive must drive, on methods of the APIs and rows made up here.

use super::super::interfaces::interfaces_tests::typed;
use super::*;

/// The rows of one method, each on `kinds` kinds: what is limited, its refused answer, and whether it is asked how many first.
fn rows_of(
    place: &'static str,
    rows: &[(&'static str, Option<&'static str>, bool)],
) -> Vec<Limit<'static>> {
    rows.iter()
        .map(|(what, answer, asked)| (place, *what, *answer, *asked))
        .collect()
}

/// Returns what is said of the rows of the method at `place`.
fn said(
    alias: &str,
    place: &'static str,
    rows: &[(&'static str, Option<&'static str>, bool)],
) -> Vec<String> {
    let key = key_of(place);
    differences(alias, &rows_of(place, rows))
        .into_iter()
        .filter_map(|said| said.strip_prefix(&format!("{key} ")).map(str::to_string))
        .collect()
}

/// E_INVALIDARG is 0x80070057, as winerror.h documents it: the code of a refused argument.
#[test]
fn a_refusal_answers_as_its_type_does() {
    let interfaces = Interfaces::of_every_api();
    let refused = |ty: &str| refused(&interfaces, &typed(ty));
    let buffer = "<Self::Api as Direct3D12>::Resource";
    let forms = [
        ("()".to_string(), Some("nothing")),
        (
            "Result<(), HResult>".to_string(),
            Some("Err(HResult(-2147024809))"),
        ),
        (
            format!("Result<{buffer}, HResult>"),
            Some("Err(0x80070057)"),
        ),
        (format!("Vec<Option<{buffer}>>"), Some("[]")),
        ("Option<u32>".to_string(), Some("None")),
        (
            "(Vec<u32>, Option<u32>, u64)".to_string(),
            Some("([], None, 0)"),
        ),
        ("bool".to_string(), None),
        ("(Vec<u32>, bool)".to_string(), None),
    ];
    for (ty, answer) in forms {
        assert_eq!(refused(&ty).as_deref(), answer, "{ty}");
    }
    assert_eq!(0x8007_0057_u32.cast_signed(), -2_147_024_809);
}

/// `CreateRootSignature` takes one list, `GetCopyableFootprints` answers three of one count it takes, and `Close` neither.
#[test]
fn a_method_has_a_row_for_each_count_of_its_lists() {
    let refused = Some("Err(0x80070057)");
    let place = "ID3D12Device::CreateRootSignature";
    let whole = ("count blobLengthInBytes", refused, false);
    assert_eq!(said("direct3d_12", place, &[whole]), Vec::<String>::new());
    assert_eq!(
        said("direct3d_12", place, &[]),
        [
            "0, of 1 on each of 1 kinds, are the counts at a limit, and not as many as its lists have on each kind"
        ]
    );
    assert_eq!(
        said("direct3d_12", place, &[whole, whole]),
        [
            "2, of 1 on each of 1 kinds, are the counts at a limit, and not as many as its lists have on each kind"
        ]
    );
    assert_eq!(
        said(
            "direct3d_12",
            place,
            &[("count blobLengthInBytes", None, false)]
        ),
        [
            "count blobLengthInBytes: None, for Some(\"Err(0x80070057)\"), is not how a refusal of its type is shown"
        ]
    );
    assert_eq!(
        said(
            "direct3d_12",
            place,
            &[("count blobLengthInBytes", Some("[]"), false)]
        )
        .len(),
        1
    );
    assert_eq!(
        said(
            "direct3d_12",
            place,
            &[("count blobLengthInBytes", refused, true)]
        ),
        ["count blobLengthInBytes: true is not whether it is asked how many first"]
    );
    let footprints = "ID3D12Device::GetCopyableFootprints";
    assert_eq!(
        said(
            "direct3d_12",
            footprints,
            &[("count NumSubresources", Some("([], [], [], 0)"), false)]
        ),
        Vec::<String>::new()
    );
    let closed = "ID3D12GraphicsCommandList::Close";
    assert_eq!(said("direct3d_12", closed, &[]), Vec::<String>::new());
    assert_eq!(
        said(
            "direct3d_12",
            closed,
            &[("count None", Some("Err(HResult(-2147024809))"), true)]
        ),
        [
            "1, of 0 on each of 1 kinds, are the counts at a limit, and not as many as its lists have on each kind"
        ]
    );
}

/// Checks that a method both glues refuse has no list at a limit, nor one whose list is as long as a description says.
#[test]
fn a_method_left_out_has_no_row() {
    let told = differences("directx_graphics_infrastructure", &[]);
    assert!(
        told.iter()
            .any(|line| line.starts_with("idxgiobject::setprivatedata "))
            && !told
                .iter()
                .any(|line| line.starts_with("idxgidevice::queryresourceresidency ")),
        "{told:?}"
    );
    let interfaces = Interfaces::of_every_api();
    let methods = methods_of(&interfaces, "direct3d_11");
    let of = |place: &str| rows(&interfaces, place, methods[place].0);
    assert_eq!(
        [
            of("id3d11device::createtexture2d"),
            of("id3d11device::createbuffer")
        ],
        [Rows::default(), Rows::default()]
    );
    assert_eq!(of("id3d11device::createinputlayout").counts, 2);
}

#[test]
fn a_count_no_parameter_carries_is_asked_first() {
    let place = "ID3D11DeviceContext::RSGetViewports";
    assert_eq!(
        said(
            "direct3d_11",
            place,
            &[("count pNumViewports", Some("[]"), true)]
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        said(
            "direct3d_11",
            place,
            &[("count pNumViewports", Some("[]"), false)]
        ),
        ["count pNumViewports: false is not whether it is asked how many first"]
    );
    // Whatever else it is asked with.
    let modes = "IDXGIOutput::GetDisplayModeList";
    let refused = Some("Err(HResult(-2147024809))");
    assert_eq!(
        said(
            "directx_graphics_infrastructure",
            modes,
            &[("count pNumModes", refused, true)]
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        said(
            "directx_graphics_infrastructure",
            modes,
            &[("count pNumModes", refused, false)]
        ),
        ["count pNumModes: false is not whether it is asked how many first"]
    );
    let taken = "ID3D11DeviceContext::PSGetSamplers";
    assert_eq!(
        said(
            "direct3d_11",
            taken,
            &[("count NumSamplers", Some("[]"), false)]
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        said(
            "direct3d_11",
            taken,
            &[("count NumSamplers", Some("[]"), true)]
        )
        .len(),
        1
    );
}

#[test]
fn a_description_has_a_row_for_each_field_that_points_at_a_list() {
    let place = "ID3D12Device::CreateComputePipelineState";
    let refused = Some("Err(0x80070057)");
    let rows = [
        ("field desc.cs.shader_bytecode", refused, false),
        ("field desc.cached_pso.cached_blob", refused, false),
    ];
    assert_eq!(said("direct3d_12", place, &rows), Vec::<String>::new());
    assert_eq!(
        said("direct3d_12", place, &rows[..1]),
        [
            "[\"desc.cs.shader_bytecode\"], of [\"desc.cs.shader_bytecode\", \"desc.cached_pso.cached_blob\"], are the fields at a limit, and not those that point at a list"
        ]
    );
}

#[test]
fn each_kind_the_suite_makes_has_the_rows() {
    let place = "ID3D11Resource::SetEvictionPriority";
    assert_eq!(said("direct3d_11", place, &[]), Vec::<String>::new());
    let data = "ID3D11Device::SetPrivateData";
    assert_eq!(
        said(
            "direct3d_11",
            data,
            &[("count DataSize", Some("Err(HResult(-2147024809))"), false)]
        ),
        Vec::<String>::new()
    );
    let child = said("direct3d_11", "ID3D11DeviceChild::SetPrivateData", &[]);
    assert!(
        child.len() == 1
            && child[0].starts_with("0, of 1 on each of ")
            && !child[0].contains(" of 1 kinds,"),
        "{child:?}"
    );
    // A kind the suite says is never made (DXGI's own `Buffer`) has none.
    let object = said(
        "directx_graphics_infrastructure",
        "IDXGIObject::SetPrivateData",
        &[],
    );
    assert_eq!(
        object,
        [
            "0, of 1 on each of 9 kinds, are the counts at a limit, and not as many as its lists have on each kind"
        ]
    );
    assert!(
        differences("direct3d_12", &rows_of("I::M", &[("count C", None, false)]))
            .contains(&"i::m is at a limit, and is no method a call reaches".to_string())
    );
}
