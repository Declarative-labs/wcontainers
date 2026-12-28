//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of what an implementation asked to answer otherwise must answer, on lines made up here of known methods.

use super::super::interfaces::interfaces_tests::typed;
use super::*;

#[test]
fn a_failure_is_read_by_either_form_of_its_code() {
    assert_eq!(code("Err(HResult(-2147467263))"), Some(0x8000_4001));
    assert_eq!(code("Err(0x80004001)"), Some(0x8000_4001));
    for other in [
        "Ok(HResult(-2147467263))",
        "Err(0xg)",
        "Err(-2147467263)",
        "Err(HResult(x))",
        "0x80004001",
    ] {
        assert_eq!(code(other), None, "{other}");
    }
}

#[test]
fn a_list_of_objects_or_none_is_found_in_a_result_and_a_tuple() {
    let object = "<Self::Api as Direct3D12>::Resource";
    let of = |ty: &str| lists_of_objects("a", &typed(ty));
    assert_eq!(of(&format!("Vec<Option<{object}>>")), ["a[]"]);
    assert_eq!(
        of(&format!("Result<Vec<Option<{object}>>, HResult>")),
        ["a[]"]
    );
    assert_eq!(
        of(&format!(
            "(Vec<Option<{object}>>, u32, Vec<Option<{object}>>)"
        )),
        ["a.0[]", "a.2[]"]
    );
    for other in [
        format!("Vec<{object}>"),
        format!("Option<{object}>"),
        "Vec<Option<u32>>".to_string(),
        "Vec<u32>".to_string(),
        format!("Result<u32, Vec<Option<{object}>>>"),
        format!("Option<Vec<Option<{object}>>>"),
    ] {
        assert_eq!(of(&other), Vec::<String>::new(), "{other}");
    }
}

/// Returns what is told of the methods of `alias` whose place starts with `place`, `lines` noted of the drive `at` of the three.
fn told(alias: &str, place: &str, at: usize, lines: &[&str]) -> Vec<String> {
    let mut drives = [Vec::new(), Vec::new(), Vec::new()];
    // (Each method is answered in the other two as asked, so that what is told is the drive's own.)
    for (of, drive) in drives.iter_mut().enumerate() {
        let lines = if of == at { lines } else { &[] };
        drive.extend(lines.iter().map(|line| line.to_string()));
    }
    let missing = "is not compared in a drive";
    differences(alias, &drives)
        .into_iter()
        .filter(|line| line.starts_with(&key_of(place)) && !line.contains(missing))
        .collect()
}

#[test]
fn a_method_that_may_fail_fails_with_its_own_code_alone() {
    const SET: &str = "ID3D12Fence::SetEventOnCompletion";
    let failing = |lines: &[&str]| told("direct3d_12", "ID3D12", 0, lines);
    assert_eq!(
        failing(&[
            "ID3D12Fence::SetEventOnCompletion -> Err(HResult(-3))",
            "ID3D12Fence::SetEventOnCompletion -> Err(HResult(-3))",
            "ID3D12CommandQueue::Signal -> Err(HResult(-4))"
        ]),
        Vec::<String>::new()
    );
    assert_eq!(
        failing(&[&format!("{SET} -> Ok(())")]),
        ["id3d12fence::seteventoncompletion the answer does not fail, and nothing says why"]
    );
    assert_eq!(
        failing(&[
            "ID3D12Fence::SetEventOnCompletion -> Err(HResult(-3))",
            "ID3D12CommandQueue::Signal -> Err(HResult(-3))"
        ]),
        [
            "id3d12commandqueue::signal the answer fails with another method's code, and nothing says why"
        ]
    );
    // A method that may not fail answers as it does, and what was received is no answer.
    assert_eq!(
        failing(&[
            "ID3D12Fence::GetCompletedValue -> 7",
            "ID3D12Fence::SetEventOnCompletion: the implementation received [\"x -> Ok(1)\"]"
        ]),
        Vec::<String>::new()
    );
}

#[test]
fn an_answer_of_nothing_holds_nothing_in_any_part() {
    let nothing = |line: &str| told("direct3d_12", "ID3D12Fence", 1, &[line]);
    assert_eq!(
        nothing("ID3D12Fence::GetCompletedValue -> 0"),
        Vec::<String>::new()
    );
    assert_eq!(
        nothing("ID3D12Fence::GetCompletedValue -> 7"),
        ["id3d12fence::getcompletedvalue the answer is not nothing, and nothing says why"]
    );
    assert_eq!(
        nothing("ID3D12Fence::GetCompletedValue -> seven"),
        ["id3d12fence::getcompletedvalue the answer is not shown whole, and nothing says why"]
    );
}

#[test]
fn a_list_of_objects_ends_in_one_none() {
    const PLACE: &str = "ID3D11DeviceContext::VSGetConstantBuffers";
    let ended = |answer: &str| told("direct3d_11", PLACE, 2, &[&format!("{PLACE} -> {answer}")]);
    let not_ended = [
        "id3d11devicecontext::vsgetconstantbuffers the answer[] does not end in none, and nothing says why",
    ];
    assert_eq!(ended("[an object, None]"), Vec::<String>::new());
    assert_eq!(ended("[None]"), Vec::<String>::new(), "a list of one");
    for other in ["[an object, an object]", "[None, None]", "[]"] {
        assert_eq!(ended(other), not_ended, "{other}");
    }
    // Each of several lists ends in a none of its own.
    let several = "ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews";
    let ended = |answer: &str| {
        told(
            "direct3d_11",
            several,
            2,
            &[&format!("{several} -> {answer}")],
        )
    };
    assert_eq!(
        ended("([an object, None], None, [an object, None])"),
        Vec::<String>::new()
    );
    assert_eq!(
        ended("([an object, None], None, [an object, an object])"),
        [
            "id3d11devicecontext::omgetrendertargetsandunorderedaccessviews the answer.2[] does not end in none, and nothing says why"
        ]
    );
}

#[test]
fn a_missing_value_alone_is_none() {
    assert_eq!(
        [Said::IsNone, Said::IsZero, Said::AnswerNotShown].map(Said::is_none),
        [true, false, false]
    );
}

#[test]
fn a_drive_that_leaves_a_method_out_says_so() {
    let answered = |place: &str| vec![format!("{place} -> Err(HResult(-3))")];
    let missing =
        "id3d12fence::seteventoncompletion is not compared in a drive, and nothing says why"
            .to_string();
    let every = |drives: [Vec<String>; 3]| differences("direct3d_12", &drives).contains(&missing);
    let set = "ID3D12Fence::SetEventOnCompletion";
    assert!(!every([answered(set), answered(set), answered(set)]));
    for left_out in 0..3 {
        let mut drives = [answered(set), answered(set), answered(set)];
        drives[left_out].clear();
        assert!(every(drives), "the drive {left_out}");
    }
    let told = differences("direct3d_12", &[Vec::new(), Vec::new(), Vec::new()]);
    assert!(
        !told
            .iter()
            .any(|line| line.starts_with("id3d12resource::map ") || line.starts_with("id3dblob::")),
        "a method left out by name, and one of a kind never made: {told:?}"
    );
    // What is named for one suite alone is held of it: with no call, each is not so.
    let named = |alias: &str| {
        differences(alias, &[Vec::new(), Vec::new(), Vec::new()])
            .into_iter()
            .filter(|line| line.ends_with(", as is said with a reason, and it is not so"))
            .count()
    };
    assert_eq!(
        (named("direct3d_12"), named("direct3d_11")),
        (0, STEADFAST.len())
    );
}
