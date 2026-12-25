//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of how an answer is shown, on suites made up here.

use super::super::interfaces::interfaces_tests::typed;
use super::*;

/// Each form of answer is shown by its own parts, in order, each part's variable its own.
#[test]
fn each_answer_is_shown_by_its_type() {
    let interfaces = Interfaces::of_every_api();
    let shown = |ty: &str| shown(&interfaces, &typed(ty), ANSWER, VARIABLE);
    let object = "<Self::Api as Direct3D12>::Resource";
    assert_eq!(shown("Result<u32, HResult>"), "format!(\"{:?}\",&answer)");
    assert_eq!(
        shown(&format!("Result<{object}, HResult>")),
        "match&answer{Ok(v0)=>ok(AN_OBJECT.to_string()),Err(v0)=>err(v0.0)}"
    );
    assert_eq!(shown(&format!("Vec<Option<{object}>>")), "list(answer.iter().map(|v0|match v0{Some(v00)=>some(AN_OBJECT.to_string()),None=>NONE.to_string()}).collect())".replace("match v0", "matchv0"));
    assert_eq!(
        shown(&format!("({object}, u32, u32)")),
        "{let(vt0,vt1,vt2)=&answer;tuple(vec![AN_OBJECT.to_string(),format!(\"{:?}\",vt1),format!(\"{:?}\",vt2)])}"
    );
    assert_eq!(
        shown("structures::MappedSubresource<u8>"),
        "mapped(answer.row_pitch,answer.depth_pitch)"
    );
    assert_eq!(
        shown("QueryObject<<Self::Api as Direct3D11>::Query>"),
        "AN_OBJECT.to_string()",
        "one of several kinds"
    );
}

/// The line that notes the answer of `ID3D12Fence::GetCompletedValue`, and of `ID3D12Device::CreateRootSignature` shown as `value` and `object`.
fn suite(value: &str, object: &str) -> String {
    format!(
        "answers.push(format!(\n \"{{}} -> {{}}\",\n direct3d_12::names::ID3D12_FENCE_GET_COMPLETED_VALUE,\n {value}\n));
         answers.push(format!(\"{{}} -> nothing\", direct3d_12::names::ID3D12_FENCE_SIGNAL));
         answers.push(format!(\"{{}} -> {{}}\", direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS, {object}));"
    )
}

/// What rustfmt sets otherwise is the same; a part shown as another is not, nor a constant of no method.
#[test]
fn an_answer_shown_otherwise_than_its_type_says_is_told() {
    let plain = "format!(\"{:?}\", &answer)";
    let told = |value: &str, object: &str| misshown("direct3d_12", &suite(value, object));
    assert_eq!(told(plain, plain), Vec::<String>::new());
    assert_eq!(
        told(&format!("{{ {plain} }},"), plain),
        Vec::<String>::new()
    );
    assert_eq!(
        told("format!(\"{:?}\", &other)", plain),
        ["id3d12fencegetcompletedvalue is shown as format!(\"{:?}\",&other)"]
    );
    assert_eq!(told(plain, "2").len(), 1);
    assert_eq!(
        misshown(
            "direct3d_12",
            &suite(plain, plain).replace("ID3D12_FENCE_GET", "ID3D12_FENCE_TAKE")
        ),
        ["direct3d_12::names::ID3D12_FENCE_TAKE_COMPLETED_VALUE is no method's"]
    );
    assert_eq!(
        misshown("direct3d_12", "answers.push(1)"),
        ["the suite of direct3d_12 shows no answer"]
    );
}

#[test]
fn what_a_formatter_adds_is_no_difference() {
    assert_eq!(bare("tuple(vec![ a, b, ],)"), "tuple(vec![a,b])");
    assert_eq!(bare("match v { A => { x } }"), bare("matchv{A=>x}"));
    assert_eq!(
        bare("vec![match v { A => { x }, B => y, }, z,]"),
        bare("vec![matchv{A=>x,B=>y},z]")
    );
    assert_ne!(bare("[a, b]"), bare("[b, a]"));
}
