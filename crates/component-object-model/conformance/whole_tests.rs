//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of what a whole call is, on lines made up here of known methods.

use super::super::exceptions::{COUNTED_TOGETHER, is_long_elsewhere};
use super::super::interfaces::interfaces_tests::typed;
use super::*;

/// Returns what is said of the value `text` shows of the made-up API's type `ty` at `a`; what is left of a value not read is said too.
fn said(ty: &str, text: &str) -> Vec<(String, Said)> {
    let interfaces = Interfaces::of_every_api();
    let mut shown = Shown::new(&interfaces, text);
    let read = shown.read("a", &typed(ty), None);
    let mut short = shown.short.clone();
    if read.is_none() || !shown.rest.is_empty() {
        short.push((shown.rest.to_string(), UNREAD));
    }
    short
}

/// What `said` says of what is left of a value not read.
const UNREAD: Said = Said::AnswerNotShown;

#[test]
fn each_form_of_value_is_read_by_its_type() {
    let object = "&<Self::Api as Direct3D12>::Resource";
    let forms: [(&str, &str, &[(&str, Said)]); 40] = [
        ("u32", "7", &[]),
        ("i32", "-7", &[]),
        ("f32", "1.52943e16", &[]),
        ("f32", "2.5e-7", &[]),
        ("u32", "0", &[("a", Said::IsZero)]),
        ("f32", "0.0", &[("a", Said::IsZero)]),
        ("u32", "seven", &[("", UNREAD)]),
        ("bool", "true", &[]),
        ("bool", "false", &[("a", Said::IsFalse)]),
        ("bool", "1", &[("1", UNREAD)]),
        ("enumerations::CommandListType", "CommandListType(1)", &[]),
        (
            "enumerations::CommandListType",
            "CommandListType(0)",
            &[("a", Said::IsZero)],
        ),
        ("Option<u32>", "Some(7)", &[]),
        ("Option<u32>", "None", &[("a", Said::IsNone)]),
        ("&core::ffi::CStr", "known", &[]),
        ("&core::ffi::CStr", "", &[("a", Said::IsAnEmptyText)]),
        ("&[u32]", "[1, 2]", &[]),
        ("&[u32]", "[]", &[("a", Said::IsAnEmptyList)]),
        ("&[u32]", "[1, x]", &[("]", UNREAD)]),
        ("&[u32]", "[1 2]", &[(" 2]", UNREAD)]),
        ("[u32; 2]", "[1, 0]", &[("a[]", Said::IsZero)]),
        ("Vec<bool>", "[true]", &[]),
        ("(u32, bool)", "(1, false)", &[("a.1", Said::IsFalse)]),
        ("Result<u32, HResult>", "Ok(7)", &[]),
        ("Result<(), HResult>", "Ok(())", &[]),
        (
            "Result<u32, HResult>",
            "Err(HResult(-1))",
            &[("a", Said::IsAFailure)],
        ),
        (object, "#direct3d_12::Resource@0", &[]),
        (object, "an object", &[]),
        (
            object,
            "#direct3d_12::Fence@0",
            &[("a", Said::IsOfAnotherKind)],
        ),
        (object, "none", &[("none", UNREAD)]),
        (
            "Option<&<Self::Api as Direct3D12>::Resource>",
            "none",
            &[("a", Said::IsNone)],
        ),
        ("UnknownRef<'_, Self::Api>", "#direct3d_12::Fence@3", &[]),
        (
            "UnknownRef<'_, Self::Api>",
            "#direct3d_11::Buffer@3",
            &[("a", Said::IsOfAnotherKind)],
        ),
        (
            "GpuAddress<'_, Self::Api>",
            "#direct3d_12::Resource@2 at byte 16",
            &[],
        ),
        (
            "GpuAddress<'_, Self::Api>",
            "#direct3d_12::Resource@2 at byte 0",
            &[("a.offset", Said::IsZero)],
        ),
        (
            "Descriptor<'_, Self::Api>",
            "#direct3d_12::DescriptorHeap@2 at 1",
            &[],
        ),
        (
            "component_object_model::structures::HeldBytesMut<'_, impl VolatileBytesMut>",
            "256 bytes",
            &[],
        ),
        (
            "component_object_model::structures::HeldBytesMut<'_, impl VolatileBytesMut>",
            "0 bytes",
            &[("a", Said::IsZero)],
        ),
        ("structures::Missing", "Missing", &[("Missing", UNREAD)]),
        (
            "&structures::VertexBufferView<GpuAddress<'_, Self::Api>>",
            "VertexBufferView { buffer_location: #direct3d_12::Resource@2 at byte 16, size_in_bytes: 32, stride_in_bytes: 0 }",
            &[("a.stride_in_bytes", Said::IsZero)],
        ),
    ];
    for (ty, text, expected) in forms {
        let expected: Vec<(String, Said)> = expected
            .iter()
            .map(|(part, what)| (part.to_string(), *what))
            .collect();
        assert_eq!(said(ty, text), expected, "{ty}: {text}");
    }
}

/// Checks that a GPU's address and a descriptor are each named as their object with the place in it.
#[test]
fn an_address_is_named_with_the_place_in_its_object() {
    let interfaces = Interfaces::of_every_api();
    for (ty, text) in [
        (
            "GpuAddress<'_, Self::Api>",
            "#direct3d_12::Resource@2 at byte 16",
        ),
        (
            "Descriptor<'_, Self::Api>",
            "#direct3d_12::DescriptorHeap@2 at 1",
        ),
    ] {
        let mut shown = Shown::new(&interfaces, text);
        assert!(shown.read("a", &typed(ty), None).is_some());
        assert_eq!(shown.named_at, [("a".to_string(), text.to_string())]);
    }
}

/// Checks that a part holds each value, none, object and list shown within it and no other's, and is empty where nothing is.
#[test]
fn a_part_is_what_is_shown_within_it() {
    let interfaces = Interfaces::of_every_api();
    let mut shown = Shown::new(&interfaces, "(7, None, an object, [], 9)");
    assert!(
        shown
            .read(
                "a",
                &typed("(u32, Option<u32>, &<Self::Api as Direct3D12>::Resource, &[u32], u32)"),
                None
            )
            .is_some()
    );
    let of = |root: &str| {
        let part = shown.within(root);
        [
            part.leaves.len(),
            part.nones.len(),
            part.named_at.len(),
            part.lists.len(),
            usize::from(part.is_empty()),
        ]
    };
    assert_eq!(
        ["a.0", "a.1", "a.2", "a.3", "a.5", "a"].map(of),
        [
            [1, 0, 0, 0, 0],
            [0, 1, 0, 0, 0],
            [0, 0, 1, 0, 0],
            [0, 0, 0, 1, 0],
            [0, 0, 0, 0, 1],
            [2, 1, 1, 1, 0]
        ]
    );
}

#[test]
fn a_structure_says_each_field_it_does_not_show() {
    let barrier = "structures::ResourceBarrier<'_, Self::Api>";
    let shown = |text: &str| said(barrier, text);
    let whole = "ResourceBarrier { flags: ResourceBarrierFlags(1), anonymous: Uav(ResourceUavBarrier { resource: #direct3d_12::Resource@0 }) }";
    assert_eq!(shown(whole), []);
    assert_eq!(
        shown(&whole.replace("flags: ResourceBarrierFlags(1), ", "")),
        [("a.flags".to_string(), Said::FieldNotShown)]
    );
    assert_eq!(
        shown(&whole.replace("#direct3d_12::Resource@0", "none")),
        [("a.anonymous.Uav.resource".to_string(), Said::IsNone)]
    );
    assert_eq!(
        shown(&whole.replace("Uav(", "Other("))
            .last()
            .map(|(_, said)| *said),
        Some(UNREAD)
    );
}

/// The lines of one call of a method of an API of its own suite, each as the drive notes it.
fn lines(answers: &[&str], label: &str, received: &str) -> Vec<String> {
    answers
        .iter()
        .map(|answer| answer.to_string())
        .chain([format!("{label}: the implementation received {received}")])
        .collect()
}

/// Returns what one call of `ID3D12CommandQueue::Signal`, `ExecuteCommandLists` or the like leaves out, `lines` those of its rounds.
fn held(place: &str, lines: &[String]) -> Vec<(String, Said)> {
    held_of("direct3d_12", place, lines)
}

fn held_of(alias: &str, place: &str, lines: &[String]) -> Vec<(String, Said)> {
    let interfaces = Interfaces::of_every_api();
    let methods = methods_of(&interfaces, alias);
    let mut found = Found::default();
    hold(
        &interfaces,
        &calls(lines),
        methods[&key_of(place)].0,
        &mut found,
    );
    found
        .0
        .into_iter()
        .map(|finding| (finding.part, finding.said))
        .collect()
}

/// Returns the one line an implementation logged, as a line of the drive shows it.
fn logged(line: &str) -> String {
    format!("{:?}", [line])
}

#[test]
fn a_call_is_its_answer_its_bytes_and_what_was_received() {
    let mut told = lines(
        &["A::B -> Ok(1)", "A::B wrote [1, 2]", "A::B wrote [3]"],
        "A::B on x::Kind",
        "[\"A::B()\"]",
    );
    told.extend(lines(&[], "Export", "[]"));
    told.extend(lines(
        &["A::C -> nothing"],
        "A::C on x::Kind with every object element and optional list none",
        "[\"A::C(a=[\\\"none\\\"])\"]",
    ));
    let expected = [
        Call {
            place: "A::B",
            kind: Some("x::Kind"),
            nulled: false,
            answer: Some("Ok(1)"),
            wrote: vec!["[1, 2]", "[3]"],
            received: "[\"A::B()\"]",
        },
        Call {
            place: "Export",
            kind: None,
            nulled: false,
            answer: None,
            wrote: Vec::new(),
            received: "[]",
        },
        Call {
            place: "A::C",
            kind: Some("x::Kind"),
            nulled: true,
            answer: Some("nothing"),
            wrote: Vec::new(),
            received: "[\"A::C(a=[\\\"none\\\"])\"]",
        },
    ];
    assert_eq!(calls(&told), expected);
}

const SIGNAL: &str = "ID3D12CommandQueue::Signal";
const SIGNAL_ON: &str = "ID3D12CommandQueue::Signal on direct3d_12::CommandQueue";
const SIGNALED: &str = "ID3D12CommandQueue::Signal -> Ok(())";

#[test]
fn a_call_says_what_it_leaves_out() {
    let received = |arguments: &str| {
        logged(&format!(
            "{SIGNAL}({arguments}) on #direct3d_12::CommandQueue@0"
        ))
    };
    let whole = received("fence=\"#direct3d_12::Fence@0\", value=2");
    assert_eq!(held(SIGNAL, &lines(&[SIGNALED], SIGNAL_ON, &whole)), []);
    assert_eq!(
        held(SIGNAL, &lines(&[], SIGNAL_ON, &whole)),
        [(ANSWER.to_string(), Said::AnswerNotCompared)]
    );
    assert_eq!(
        held(
            SIGNAL,
            &lines(
                &["ID3D12CommandQueue::Signal -> Err(HResult(-1))"],
                SIGNAL_ON,
                &whole
            )
        ),
        [(ANSWER.to_string(), Said::IsAFailure)]
    );
    assert_eq!(
        held(
            SIGNAL,
            &lines(
                &["ID3D12CommandQueue::Signal -> Ok(()) more"],
                SIGNAL_ON,
                &whole
            )
        ),
        [(ANSWER.to_string(), Said::AnswerNotShown)]
    );
    assert_eq!(
        held(SIGNAL, &lines(&[SIGNALED], SIGNAL_ON, "[]")),
        [(String::new(), Said::NotLogged)]
    );
    assert_eq!(
        held(
            SIGNAL,
            &lines(
                &[SIGNALED],
                SIGNAL_ON,
                "[\"ID3D12CommandQueue::Signal2(value=1)\"]"
            )
        ),
        [(String::new(), Said::NotLogged)]
    );
    assert_eq!(
        held(
            SIGNAL,
            &lines(
                &[SIGNALED],
                SIGNAL_ON,
                &received("fence=\"#direct3d_12::Resource@0\", value=2")
            )
        ),
        [("fence".to_string(), Said::IsOfAnotherKind)]
    );
    // One of several rounds that fails, or logs another object, is told: the others do not make up for it.
    let rounds = |answers: [&str; 2], fences: [&str; 2]| {
        let of = |at: usize| {
            lines(
                &[&format!("ID3D12CommandQueue::Signal -> {}", answers[at])],
                SIGNAL_ON,
                &received(&format!(
                    "fence=\"#direct3d_12::{}@0\", value={}",
                    fences[at],
                    at + 2
                )),
            )
        };
        held(SIGNAL, &[of(0), of(1)].concat())
    };
    let (succeeds, fails) = ("Ok(())", "Err(HResult(-1))");
    assert_eq!(rounds([succeeds; 2], ["Fence"; 2]), []);
    assert_eq!(
        [
            rounds([fails, succeeds], ["Fence"; 2]),
            rounds([succeeds, fails], ["Fence"; 2])
        ],
        [
            [(ANSWER.to_string(), Said::IsAFailure)],
            [(ANSWER.to_string(), Said::IsAFailure)]
        ]
    );
    assert_eq!(
        rounds([succeeds; 2], ["Fence", "Resource"]),
        [("fence".to_string(), Said::IsOfAnotherKind)]
    );
    // Before the method's own line stand the calls the glue makes of its own.
    let among = format!("[\"Other::Call(a=1)\", {}", &whole[1..]);
    assert_eq!(held(SIGNAL, &lines(&[SIGNALED], SIGNAL_ON, &among)), []);
    // Nothing follows the arguments but the object called on.
    let more = [(ARGUMENTS.to_string(), Said::ArgumentsNotEnded)];
    assert_eq!(
        held(
            SIGNAL,
            &lines(
                &[SIGNALED],
                SIGNAL_ON,
                &received("fence=#direct3d_12::Fence@0, value=2, more=3")
            )
        ),
        more
    );
    let (none, on) = (
        "ID3D12GraphicsCommandList::Close",
        "ID3D12GraphicsCommandList::Close on direct3d_12::GraphicsCommandList",
    );
    let closed = |line: &str| {
        held(
            none,
            &lines(
                &["ID3D12GraphicsCommandList::Close -> Ok(())"],
                on,
                &logged(&format!("{none}({line}")),
            ),
        )
    };
    let receiver = [(RECEIVER.to_string(), Said::ReceiverNotShown)];
    assert_eq!(closed(") on #direct3d_12::GraphicsCommandList@0"), []);
    assert_eq!(closed("more) on #direct3d_12::GraphicsCommandList@0"), more);
    assert_eq!(closed(")"), receiver);
    assert_eq!(
        closed(") on #direct3d_12::GraphicsCommandList@0 and more"),
        receiver
    );
    assert_eq!(
        closed(") on #direct3d_12::Fence@0"),
        [(RECEIVER.to_string(), Said::IsOfAnotherKind)]
    );
    // An argument not shown leaves the next ones read.
    let unshown = received("fence=an object or the caller's bytes, value=0");
    assert_eq!(
        held(SIGNAL, &lines(&[SIGNALED], SIGNAL_ON, &unshown)),
        [
            ("fence".to_string(), Said::ArgumentNotShown),
            ("value".to_string(), Said::IsZero)
        ]
    );
    assert_eq!(
        held(SIGNAL, &lines(&[SIGNALED], SIGNAL_ON, &received("value=2"))),
        [
            ("fence".to_string(), Said::ArgumentNotShown),
            ("value".to_string(), Said::ArgumentNotShown)
        ]
    );
}

#[test]
fn an_export_is_called_on_no_object() {
    let place = "DXGIDisableVBlankVirtualization";
    let called = |line: &str| {
        held_of(
            "directx_graphics_infrastructure",
            place,
            &lines(&[&format!("{place} -> Ok(())")], place, &logged(line)),
        )
    };
    assert_eq!(called(&format!("{place}()")), []);
    assert_eq!(
        called(&format!("{place}() on #direct3d_12::Fence@0")),
        [(RECEIVER.to_string(), Said::ReceiverNotShown)]
    );
}

/// The lines of a call of `CopyBufferRegion` in one round, its numbers `offsets` and `bytes`, its buffers `into` and `from`.
fn copied([into, from]: [u32; 2], [to, at, bytes]: [u32; 3]) -> Vec<String> {
    let place = "ID3D12GraphicsCommandList::CopyBufferRegion";
    let line = format!(
        "{place}(dst_buffer=\"#direct3d_12::Resource@{into}\", dst_offset={to}, src_buffer=\"#direct3d_12::Resource@{from}\", src_offset={at}, num_bytes={bytes}) on #direct3d_12::GraphicsCommandList@0"
    );
    lines(
        &[&format!("{place} -> nothing")],
        &format!("{place} on direct3d_12::GraphicsCommandList"),
        &logged(&line),
    )
}

#[test]
fn two_arguments_of_one_type_differ_in_some_round() {
    let place = "ID3D12GraphicsCommandList::CopyBufferRegion";
    let of = |rounds: &[Vec<String>]| held(place, &rounds.concat());
    assert_eq!(of(&[copied([0, 1], [2, 3, 4])]), []);
    // One object passed for both.
    assert_eq!(
        of(&[copied([0, 0], [2, 3, 4])]),
        [("src_buffer".to_string(), Said::OneObjectPassed)]
    );
    let new: Vec<String> = copied([0, 1], [2, 3, 4])
        .iter()
        .map(|line| line.replace("Resource@1", "Resource@new1"))
        .collect();
    assert_eq!(of(&[new]), [("src_buffer".to_string(), Said::NotHeld)]);
    // Two numbers the same in the one round, and told apart by another.
    let same = [("dst_offset and src_offset".to_string(), Said::OneValue)];
    assert_eq!(of(&[copied([0, 1], [2, 2, 4])]), same);
    assert_eq!(
        of(&[copied([0, 1], [2, 2, 4]), copied([0, 1], [5, 5, 4])]),
        same
    );
    assert_eq!(
        of(&[copied([0, 1], [2, 2, 4]), copied([0, 1], [5, 6, 4])]),
        []
    );
    // Nothing in one round alone is no shortage; in every round it is.
    assert_eq!(
        of(&[copied([0, 1], [0, 3, 4]), copied([0, 1], [2, 3, 4])]),
        []
    );
    assert_eq!(
        of(&[copied([0, 1], [0, 3, 4]), copied([0, 1], [0, 5, 4])]),
        [("dst_offset".to_string(), Said::IsZero)]
    );
    let another = held(
        place,
        &lines(
            &[&format!("{place} -> 1")],
            &format!("{place} on direct3d_12::GraphicsCommandList"),
            copied([0, 1], [2, 3, 4])[1]
                .split_once("received ")
                .expect("a line")
                .1,
        ),
    );
    assert_eq!(another, [(ANSWER.to_string(), Said::NothingNotShown)]);
}

/// Checks that two enumerations, one and a plain number, and one and a Boolean are each one type in C.
#[test]
fn two_values_c_passes_alike_differ_in_some_round() {
    let place = "IDXGIInfoQueue::AddMessage";
    let round = |category: u32, severity: u32, id: u32| {
        let producer = "Guid { data1: 2, data2: 3, data3: 4, data4: [5, 6, 7, 8, 9, 10, 11, 12] }";
        let line = format!(
            "{place}(producer={producer}, category=InfoQueueMessageCategory({category}), severity=InfoQueueMessageSeverity({severity}), id={id}, description=known13) on #directx_graphics_infrastructure::InfoQueue@0"
        );
        lines(
            &[&format!("{place} -> Ok(())")],
            &format!("{place} on directx_graphics_infrastructure::InfoQueue"),
            &logged(&line),
        )
    };
    let of = |rounds: &[[u32; 3]]| {
        held_of(
            "directx_graphics_infrastructure",
            place,
            &rounds
                .iter()
                .flat_map(|[category, severity, id]| round(*category, *severity, *id))
                .collect::<Vec<_>>(),
        )
    };
    let same = |parts: &str| vec![(parts.to_string(), Said::OneValue)];
    assert_eq!(of(&[[1, 2, 20]]), []);
    assert_eq!(of(&[[1, 1, 20]]), same("category and severity"));
    assert_eq!(of(&[[1, 1, 20], [2, 2, 20]]), same("category and severity"));
    assert_eq!(of(&[[1, 1, 20], [1, 2, 20]]), []);
    assert_eq!(of(&[[20, 1, 20]]), same("category and id"));
    let place = "ID3D11VideoContext::VideoProcessorSetStreamAutoProcessingMode";
    let round = |[index, enable]: [&str; 2]| {
        let line = format!(
            "{place}(video_processor=\"#direct3d_11::VideoProcessor@0\", stream_index={index}, enable={enable}) on #direct3d_11::VideoContext@0"
        );
        lines(
            &[&format!("{place} -> nothing")],
            &format!("{place} on direct3d_11::VideoContext"),
            &logged(&line),
        )
    };
    let of = |rounds: &[[&str; 2]]| {
        held_of(
            "direct3d_11",
            place,
            &rounds
                .iter()
                .flat_map(|each| round(*each))
                .collect::<Vec<_>>(),
        )
    };
    assert_eq!(of(&[["2", "true"], ["2", "false"]]), []);
    assert_eq!(
        of(&[["1", "true"], ["0", "false"]]),
        same("enable and stream_index")
    );
}

/// Checks that two values each there in some rounds alone are held to one another in those they share.
#[test]
fn two_values_there_in_some_rounds_are_told_where_they_are_one() {
    let round = |values: &[(&str, &str)]| {
        values
            .iter()
            .map(|(path, text)| Leaf {
                path: path.to_string(),
                ty: "32 bits".to_string(),
                text: text.to_string(),
                is_truth: false,
                members: Vec::new(),
            })
            .collect::<Vec<_>>()
    };
    let of = |second: &str| {
        twins(&[
            round(&[("a", "2"), ("b", "2")]),
            round(&[("a", "3"), ("b", second)]),
            round(&[("c", "4")]),
        ])
    };
    assert_eq!(
        [of("3"), of("4")],
        [vec!["a and b".to_string()], Vec::new()]
    );
}

/// Checks that two values after a C union share no byte of it, nor one of them and a member's.
#[test]
fn a_value_after_a_union_is_no_member_of_it() {
    let interfaces = Interfaces::read([(
        "a",
        "\npub struct Pair { pub one: u32, pub two: u32 }\n/// A C union of `x`.\npub struct Either { pub small: Pair, pub large: Pair }\npub struct Whole { pub either: Either, pub next: u32, pub last: u32 }",
    )]);
    assert_eq!(
        interfaces.unions,
        BTreeSet::from(["a::Either".to_string()]),
        "none declared before it"
    );
    let twins_of = |[small, large, next, last]: [u32; 4]| {
        let text = format!(
            "Whole {{ either: Either {{ small: Pair {{ one: {small}, two: 30 }}, large: Pair {{ one: {large}, two: 30 }} }}, next: {next}, last: {last} }}"
        );
        let mut shown = Shown::new(&interfaces, &text);
        assert!(
            shown
                .read("a", &Type::Named("a::Whole".to_string(), Vec::new()), None)
                .is_some()
                && shown.rest.is_empty()
        );
        twins(&[shown.leaves])
    };
    assert_eq!(twins_of([2, 2, 3, 4]), Vec::<String>::new());
    assert_eq!(twins_of([2, 2, 3, 3]), ["a.last and a.next"]);
    assert_eq!(twins_of([2, 5, 2, 4]), ["a.either.small.one and a.next"]);
}

#[test]
fn nothing_is_told_of_the_element_that_holds_it() {
    let place = "ID3D11VideoContext::VideoProcessorSetStreamPalette";
    let of = |rounds: &[&str]| {
        let line = |entries: &&str| {
            logged(&format!(
                "{place}(video_processor=\"#direct3d_11::VideoProcessor@0\", stream_index=9, entries=[{entries}]) on #direct3d_11::VideoContext@0"
            ))
        };
        let rounds: Vec<String> = rounds
            .iter()
            .flat_map(|entries| {
                lines(
                    &[&format!("{place} -> nothing")],
                    &format!("{place} on direct3d_11::VideoContext"),
                    &line(entries),
                )
            })
            .collect();
        held_of("direct3d_11", place, &rounds)
    };
    assert_eq!(of(&["0, 3", "2, 0"]), []);
    assert_eq!(
        of(&["0, 3", "0, 2"]),
        [("entries[]".to_string(), Said::IsZero)]
    );
}

#[test]
fn a_boolean_argument_is_both() {
    let place = "ID3D11VideoContext1::VideoProcessorSetStreamMirror";
    let round = |[enable, horizontal, vertical]: [bool; 3]| {
        let line = format!(
            "{place}(video_processor=\"#direct3d_11::VideoProcessor@0\", stream_index=2, enable={enable}, flip_horizontal={horizontal}, flip_vertical={vertical}) on #direct3d_11::VideoContext@0"
        );
        lines(
            &[&format!("{place} -> nothing")],
            &format!("{place} on direct3d_11::VideoContext"),
            &logged(&line),
        )
    };
    let of = |rounds: &[[bool; 3]]| {
        held_of(
            "direct3d_11",
            place,
            &rounds
                .iter()
                .flat_map(|each| round(*each))
                .collect::<Vec<_>>(),
        )
    };
    assert_eq!(
        of(&[
            [true, false, true],
            [false, true, true],
            [false, false, false]
        ]),
        []
    );
    assert_eq!(
        of(&[[true, false, true], [false, true, true]]),
        [("flip_vertical".to_string(), Said::NeverFalse)]
    );
    assert_eq!(
        of(&[[true, false, false], [false, true, false]]),
        [("flip_vertical".to_string(), Said::IsFalse)]
    );
    assert_eq!(
        of(&[[true, false, false], [false, true, true]]),
        [(
            "flip_horizontal and flip_vertical".to_string(),
            Said::OneValue
        )]
    );
}

#[test]
fn two_parts_of_an_answer_differ_in_some_round() {
    let place = "ID3D11VideoContext1::VideoProcessorGetStreamMirror";
    let of = |answers: &[&str]| {
        let line = logged(&format!(
            "{place}(video_processor=\"#direct3d_11::VideoProcessor@0\", stream_index=2) on #direct3d_11::VideoContext@0"
        ));
        let rounds: Vec<String> = answers
            .iter()
            .flat_map(|answer| {
                lines(
                    &[&format!("{place} -> {answer}")],
                    &format!("{place} on direct3d_11::VideoContext"),
                    &line,
                )
            })
            .collect();
        held_of("direct3d_11", place, &rounds)
    };
    assert_eq!(of(&["(true, false, true)", "(false, true, true)"]), []);
    assert_eq!(
        of(&["(true, true, true)", "(false, true, true)"]),
        [("the answer.1 and the answer.2".to_string(), Said::OneValue)]
    );
}

#[test]
fn each_object_answered_is_asked_which_it_is() {
    let place = "ID3D11DeviceContext::PSGetSamplers";
    let of = |answer: &str, asked: &[&str]| {
        let own = format!("{place}(start_slot=2, num_samplers=3) on #direct3d_11::DeviceContext@0");
        let received: Vec<String> = [own]
            .into_iter()
            .chain(asked.iter().map(|object| format!("A::B(c=1) on {object}")))
            .collect();
        held_of(
            "direct3d_11",
            place,
            &lines(
                &[&format!("{place} -> {answer}")],
                &format!("{place} on direct3d_11::DeviceContext"),
                &format!("{received:?}"),
            ),
        )
    };
    let two = "[Some(an object), Some(an object)]";
    let not_asked = [(ANSWER.to_string(), Said::NotAsked)];
    assert_eq!(
        of(
            two,
            &[
                "#direct3d_11::SamplerState@0",
                "#direct3d_11::SamplerState@1"
            ]
        ),
        []
    );
    assert_eq!(of(two, &["#direct3d_11::SamplerState@0"]), not_asked);
    assert_eq!(
        of(
            two,
            &["#direct3d_11::SamplerState@0", "#direct3d_11::Buffer@1"]
        ),
        not_asked
    );
    assert_eq!(
        of(
            two,
            &[
                "#direct3d_11::SamplerState@0",
                "#direct3d_11::SamplerState@0"
            ]
        ),
        [(ANSWER.to_string(), Said::OneObjectAnswered)]
    );
    assert_eq!(
        of("[Some(an object)]", &["#direct3d_11::SamplerState@0"]),
        [(ANSWER.to_string(), Said::OneElement)]
    );
}

#[test]
fn each_list_is_of_a_length_of_its_own() {
    let place = "ID3D11Device::CreateInputLayout";
    let of = |elements: &[(&str, u32)], bytes: &str| {
        let elements: Vec<String> = elements.iter().map(|(name, first)| {
            let [index, format, slot, offset, class, rate] = [0, 1, 2, 3, 4, 5].map(|at| first + at);
            format!("InputElementDesc {{ semantic_name: {name:?}, semantic_index: {index}, format: Format({format}), input_slot: {slot}, aligned_byte_offset: {offset}, input_slot_class: InputClassification({class}), instance_data_step_rate: {rate} }}")
        }).collect();
        let line = format!(
            "{place}(input_element_descs=[{}], shader_bytecode_with_input_signature=[{bytes}]) on #direct3d_11::Device@0",
            elements.join(", ")
        );
        let received = format!(
            "{:?}",
            [line, "A::B() on #direct3d_11::InputLayout@0".to_string()]
        );
        held_of(
            "direct3d_11",
            place,
            &lines(
                &[&format!("{place} -> Ok(an object)")],
                &format!("{place} on direct3d_11::Device"),
                &received,
            ),
        )
    };
    let two = [("a", 2), ("b", 9)];
    assert_eq!(of(&two, "2, 3, 4"), []);
    assert_eq!(
        of(&two, "2, 3"),
        [(
            "input_element_descs and shader_bytecode_with_input_signature".to_string(),
            Said::OneLength
        )]
    );
    assert_eq!(
        of(&two[..1], "2, 3"),
        [("input_element_descs".to_string(), Said::OneElement)]
    );
    assert_eq!(
        of(&two, "2, 3, 2"),
        [(
            "shader_bytecode_with_input_signature[0] and shader_bytecode_with_input_signature[2]"
                .to_string(),
            Said::OneValue
        )]
    );
    assert_eq!(
        of(&[("a", 2), ("a", 9)], "2, 3, 4"),
        [(
            "input_element_descs[0].semantic_name and input_element_descs[1].semantic_name"
                .to_string(),
            Said::OneValue
        )]
    );
}

#[test]
fn a_part_of_some_rounds_is_told_by_those() {
    let place = "ID3D11VideoContext::VideoProcessorSetStreamPalette";
    let noted = |rounds: &[&str]| -> Vec<String> {
        let line = |entries: &&str| {
            logged(&format!(
                "{place}(video_processor=\"#direct3d_11::VideoProcessor@0\", stream_index=9, entries=[{entries}]) on #direct3d_11::VideoContext@0"
            ))
        };
        rounds
            .iter()
            .flat_map(|entries| {
                lines(
                    &[&format!("{place} -> nothing")],
                    &format!("{place} on direct3d_11::VideoContext"),
                    &line(entries),
                )
            })
            .collect()
    };
    let of = |rounds: &[&str]| held_of("direct3d_11", place, &noted(rounds));
    assert_eq!(of(&["2", "2, 3"]), []);
    assert_eq!(of(&["2", "3"]), [("entries".to_string(), Said::OneElement)]);
    assert!(
        !of(&["", ""])
            .iter()
            .any(|(_, what)| *what == Said::OneElement),
        "it holds none"
    );
    assert_eq!(
        of(&["2", "3, 3"]),
        [("entries[0] and entries[1]".to_string(), Said::OneValue)]
    );
    assert_eq!(
        of(&["2", "3, 9"]),
        [("stream_index and entries[1]".to_string(), Said::OneValue)]
    );
    assert_eq!(
        of(&["2, 3", "2, 3, 3"]),
        [("entries[1] and entries[2]".to_string(), Said::OneValue)]
    );
    // The rounds of a drive's one call are one call's.
    let alone = |rounds: &[&str]| {
        differences(
            "direct3d_11",
            &noted(rounds),
            &[],
            &[("direct3d_11::VideoContext", 1, "")],
        )
        .iter()
        .any(|told| told.starts_with(&format!("{} entries {}", key_of(place), Said::OneElement)))
    };
    assert_eq!([alone(&["2"]), alone(&["2", "2, 3"])], [true, false]);
}

#[test]
fn the_members_of_a_union_share_their_bytes() {
    let interfaces = Interfaces::of_every_api();
    let leaves = |ty: &str, text: &str| {
        let mut shown = Shown::new(&interfaces, text);
        assert!(
            shown.read("a", &typed(ty), None).is_some() && shown.rest.is_empty(),
            "{text}"
        );
        shown.leaves
    };
    assert!(
        interfaces
            .unions
            .contains("direct3d_12::ClearValueAnonymous")
            && !interfaces.unions.contains("direct3d_12::ClearValue")
    );
    let clear = |format: u32, first: &str| {
        let text = format!(
            "ClearValue {{ format: Format({format}), anonymous: ClearValueAnonymous {{ color: [{first}, 2.5, 3.5, 4.5], depth_stencil: DepthStencilValue {{ depth: 1.5, stencil: 7 }} }} }}"
        );
        leaves("structures::ClearValue", &text)
    };
    assert_eq!(twins(&[clear(2, "1.5")]), Vec::<String>::new());
    assert_eq!(
        twins(&[clear(2, "2.5")]),
        ["a.anonymous.color[0] and a.anonymous.color[1]"]
    );
    let paths: Vec<String> = clear(2, "1.5").into_iter().map(|leaf| leaf.path).collect();
    assert_eq!(
        paths,
        [
            "a.format",
            "a.anonymous.color[0]",
            "a.anonymous.color[1]",
            "a.anonymous.color[2]",
            "a.anonymous.color[3]",
            "a.anonymous.depth_stencil.depth",
            "a.anonymous.depth_stencil.stencil"
        ]
    );
}

#[test]
fn an_id_is_one_value() {
    let interfaces = Interfaces::of_every_api();
    let id = |last: u32| {
        format!("Guid {{ data1: 1, data2: 1, data3: 1, data4: [0, 0, 0, 0, 0, 0, 0, {last}] }}")
    };
    let read = |text: &str| {
        let mut shown = Shown::new(&interfaces, text);
        shown.read("a", &typed("(component_object_model::structures::Guid, component_object_model::structures::Guid)"), None).expect("two ids");
        shown.leaves
    };
    assert_eq!(
        twins(&[read(&format!("({}, {})", id(1), id(2)))]),
        Vec::<String>::new()
    );
    assert_eq!(
        twins(&[read(&format!("({0}, {0})", id(1)))]),
        ["a.0 and a.1"]
    );
}

#[test]
fn the_null_element_drive_passes_each_list_none() {
    let place = "ID3D12CommandQueue::ExecuteCommandLists";
    let label = "ID3D12CommandQueue::ExecuteCommandLists on direct3d_12::CommandQueue with every object element and optional list none";
    let answer = format!("{place} -> nothing");
    let object = "\"#direct3d_12::GraphicsCommandList@0\"";
    let of = |rounds: &[&str]| -> Vec<(String, Said)> {
        held(
            place,
            &rounds
                .iter()
                .flat_map(|lists| {
                    lines(
                        &[&answer],
                        label,
                        &logged(&format!(
                            "{place}(command_lists=[{lists}]) on #direct3d_12::CommandQueue@0"
                        )),
                    )
                })
                .collect::<Vec<_>>(),
        )
    };
    let none = "\"none\", \"none\"";
    let [never, never_before] =
        [Said::NeverNone, Said::NeverNoneBefore].map(|what| ("command_lists".to_string(), what));
    assert_eq!(of(&[none, &format!("\"none\", {object}")]), []);
    assert_eq!(of(&[none]), [never_before.clone()]);
    assert_eq!(
        of(&[none, &format!("{object}, \"none\"")]),
        [never_before.clone()],
        "none after an object alone"
    );
    assert_eq!(of(&[&format!("\"none\", {object}")]), [never.clone()]);
    assert_eq!(
        of(&["", &format!("\"none\", {object}")]),
        [never],
        "a list of nothing is none of none"
    );
    // An optional list is none itself.
    let data = "ID3D11Device::SetPrivateData";
    let given = |list: &str| {
        let line = logged(&format!(
            "{data}(guid=Guid {{ data1: 2, data2: 3, data3: 4, data4: [5, 6, 7, 8, 9, 10, 11, 12] }}, data={list}) on #direct3d_11::Device@0"
        ));
        held_of(
            "direct3d_11",
            data,
            &lines(
                &[&format!("{data} -> Ok(())")],
                &format!(
                    "{data} on direct3d_11::Device with every object element and optional list none"
                ),
                &line,
            ),
        )
    };
    assert_eq!(given("None"), []);
    assert_eq!(
        given("Some([2, 3])").first(),
        Some(&("data".to_string(), Said::NeverNone))
    );
    assert!(
        may_be_nulled(&typed("Option<&[u8]>"))
            && may_be_nulled(&typed("&[Option<UnknownRef<'_, Self::Api>>]"))
    );
    assert!(
        !may_be_nulled(&typed("Option<u32>"))
            && !may_be_nulled(&typed("&[u32]"))
            && !may_be_nulled(&typed("Result<&[u8], HResult>"))
    );
}

#[test]
fn lists_counted_together_are_named() {
    let interfaces = Interfaces::of_every_api();
    let methods: BTreeMap<String, _> = ["direct3d_11", "direct3d_12"]
        .iter()
        .flat_map(|alias| methods_of(&interfaces, alias))
        .collect();
    for (places, lists) in COUNTED_TOGETHER {
        assert!(!places.is_empty() && lists.len() > 1, "{places:?}");
        for place in *places {
            let (method, _) = methods[&key_of(place)];
            let mut of_it = Vec::new();
            method
                .parameters
                .iter()
                .for_each(|(parameter, ty)| lists_of(&interfaces, parameter, ty, &mut of_it));
            lists_of(&interfaces, ANSWER, &method.answer, &mut of_it);
            assert!(
                lists.iter().all(|one| of_it.iter().any(|list| list == one)
                    && lists
                        .iter()
                        .all(|other| counted_together(place, one, other))),
                "{place}"
            );
        }
    }
    assert!(!counted_together(
        "ID3D11Device::CreateInputLayout",
        "input_element_descs",
        "shader_bytecode_with_input_signature"
    ));
    // The lists of one method, named of another; and one of them beside a list of another count.
    assert!(!counted_together(
        "ID3D11Device::CreateInputLayout",
        "range_flags",
        "range_tile_counts"
    ));
    let tiled = "ID3D11DeviceContext2::UpdateTileMappings";
    assert!(
        !counted_together(tiled, "range_flags", "tiled_resource_region_sizes")
            && !counted_together(tiled, "tiled_resource_region_sizes", "range_flags")
    );
}

#[test]
fn bytes_lent_are_written_with_known_bytes() {
    let interfaces = Interfaces::of_every_api();
    let methods = methods_of(&interfaces, "direct3d_11");
    let (method, _) = methods[&key_of("ID3D11CryptoSession::GetCertificate")];
    let place = "ID3D11CryptoSession::GetCertificate";
    let label = "ID3D11CryptoSession::GetCertificate on direct3d_11::CryptoSession";
    let logged_as = |wrote: &[&str], shown: &str| {
        let mut found = Found::default();
        let answers: Vec<String> = [format!("{place} -> Ok(())")]
            .into_iter()
            .chain(wrote.iter().map(|wrote| format!("{place} wrote {wrote}")))
            .collect();
        let lines = lines(
            &answers.iter().map(String::as_str).collect::<Vec<_>>(),
            label,
            &format!("[\"{place}(certificate={shown}) on #direct3d_11::CryptoSession@0\"]"),
        );
        hold(&interfaces, &calls(&lines), method, &mut found);
        found
            .0
            .into_iter()
            .map(|finding| (finding.part, finding.said))
            .collect::<Vec<_>>()
    };
    let of = |wrote: &[&str]| logged_as(wrote, "\\\"2 bytes\\\"");
    let short = [("certificate".to_string(), Said::BytesNotWritten)];
    assert_eq!(of(&["[2, 31]"]), []);
    assert_eq!(of(&[]), short);
    assert_eq!(of(&["[2, 0]"]), short);
    assert_eq!(of(&["[]"]), short);
    let another = ("certificate".to_string(), Said::BytesOfAnotherLength);
    for shown in ["1 bytes", "3 bytes", "12 bytes", "22 bytes"] {
        assert_eq!(logged_as(&["[2, 31]"], shown), [another.clone()], "{shown}");
    }
    // (Bytes that may be none are shown as some: here of a parameter that is always given, so that they are not shown whole.)
    let unread = ("certificate".to_string(), Said::ArgumentNotShown);
    assert_eq!(logged_as(&["[2, 31]"], "Some(2 bytes)"), [unread.clone()]);
    assert_eq!(logged_as(&["[2, 31]"], "Some(3 bytes)"), [unread, another]);
}

#[test]
fn each_list_of_a_value_is_named_by_its_part() {
    let interfaces = Interfaces::of_every_api();
    let lists = |ty: &str| {
        let mut lists = Vec::new();
        lists_of(&interfaces, "a", &typed(ty), &mut lists);
        lists
    };
    assert_eq!(lists("Option<&[u8]>"), ["a"]);
    assert_eq!(
        lists("Result<(Vec<u32>, Option<Vec<Vec<u8>>>), HResult>"),
        ["a.0", "a.1", "a.1[]"]
    );
    assert_eq!(
        lists("&structures::GraphicsPipelineStateDesc<'_, Self::Api>"),
        [
            "a.vs.shader_bytecode",
            "a.ps.shader_bytecode",
            "a.ds.shader_bytecode",
            "a.hs.shader_bytecode",
            "a.gs.shader_bytecode",
            "a.stream_output.so_declaration",
            "a.stream_output.buffer_strides",
            "a.input_layout.input_element_descs",
            "a.cached_pso.cached_blob"
        ]
    );
    assert_eq!(
        lists("&[structures::ResourceBarrier<'_, Self::Api>]"),
        ["a"]
    );
    assert_eq!(lists("&[u32; 4]"), Vec::<String>::new());
    assert_eq!(
        lists("component_object_model::structures::HeldBytesMut<'_, impl VolatileBytesMut>"),
        Vec::<String>::new()
    );
}

#[test]
fn each_list_of_a_line_is_counted() {
    let interfaces = Interfaces::of_every_api();
    let methods = methods_of(&interfaces, "direct3d_12");
    let listed = |line: &str| limited_lists(line, &methods, &interfaces);
    let place = "ID3D12Device::CreateRootSignature";
    let blob = |bytes: &str| {
        format!(
            "{place} count blobLengthInBytes: the implementation received [\"{place}(node_mask=1, blob_with_root_signature=[{bytes}], riid=Guid {{ data1: 1 }})\"]"
        )
    };
    let found = |count: usize| {
        vec![(
            key_of(place),
            "blob_with_root_signature".to_string(),
            count,
            false,
        )]
    };
    assert_eq!(listed(&blob("2, 2")), found(2));
    // (The cut falls inside an element, and what the digest tells is read as one more.)
    assert_eq!(
        listed(&format!(
            "{place} count blobLengthInBytes: the implementation received [\"{place}(node_mask=1, blob_with_root_signature=[2, 2, 2, 23, 1048577 bytes of digest 0123456789abcdef], riid=Guid {{ data1: 1 }}) on #direct3d_12::Device@0\"]"
        )),
        found(5)
    );
    let tiles = "ID3D11DeviceContext1::ClearView";
    let of_eleven = methods_of(&interfaces, "direct3d_11");
    let cleared = format!(
        "{tiles} count NumRects: the implementation received [\"{tiles}(view=\\\"#direct3d_11::RenderTargetView@0\\\", color=[1, 2, 3 bytes of digest 0], rect=[]) on #direct3d_11::DeviceContext@0\"]"
    );
    assert_eq!(
        limited_lists(&cleared, &of_eleven, &interfaces),
        [(key_of(tiles), "rect".to_string(), 0, false)],
        "what follows a list cut short is read"
    );
    let footprints = "ID3D12Device::GetCopyableFootprints";
    let of = |part: &str, count: usize| (key_of(footprints), part.to_string(), count, false);
    assert_eq!(
        listed(&format!("{footprints} -> ([], [1, 2, 3], [1, 2], 4)")),
        [
            of("the answer.0", 0),
            of("the answer.1", 3),
            of("the answer.2", 2)
        ]
    );
    // Two elements that are one object are told.
    let lists = "ID3D12CommandQueue::ExecuteCommandLists";
    let executed = |second: u32| {
        listed(&format!(
            "{lists} count NumCommandLists: the implementation received {}",
            logged(&format!(
                "{lists}(command_lists=[\"#direct3d_12::GraphicsCommandList@0\", \"#direct3d_12::GraphicsCommandList@{second}\"])"
            ))
        ))
    };
    assert_eq!(
        [executed(1), executed(0)],
        [false, true].map(|twice| vec![(key_of(lists), "command_lists".to_string(), 2, twice)])
    );
    // One object in a list and beside it is in the list once.
    let made_up = Interfaces::read([(
        "direct3d_12",
        "pub trait Device { fn draw(&self, all: &[&<Self::Api as Direct3D12>::Buffer], one: &<Self::Api as Direct3D12>::Buffer); }",
    )]);
    let draw = &made_up.traits["direct3d_12::Device"].methods[0];
    let drawn = |second: u32| {
        limited_lists(
            &format!(
                "I::Draw count All: the implementation received [\"I::Draw(all=[#direct3d_12::Buffer@0, #direct3d_12::Buffer@{second}], one=#direct3d_12::Buffer@0)\"]"
            ),
            &BTreeMap::from([(key_of("I::Draw"), (draw, vec![None]))]),
            &made_up,
        )
    };
    assert_eq!(
        [drawn(1), drawn(0)],
        [false, true].map(|twice| vec![(key_of("I::Draw"), "all".to_string(), 2, twice)])
    );
    // Its values are read and not noted: a line at a limit holds millions.
    let numbers = typed("Vec<u32>");
    let [whole, counted] = [
        Shown::new(&interfaces, "[2, 3]"),
        Shown::counting(&interfaces, "[2, 3]"),
    ]
    .map(|shown| read_answer_into(shown, &numbers));
    assert_eq!([whole.leaves.len(), counted.leaves.len()], [2, 0]);
    assert_eq!([whole.counted.len(), counted.counted.len()], [1, 1]);
    let nothing = read_answer_into(Shown::counting(&interfaces, "[0, 3]"), &numbers);
    assert!(
        nothing.short.is_empty() && nothing.given.is_empty() && !whole.given.is_empty(),
        "{:?} {:?}",
        nothing.short,
        nothing.given
    );
    assert_eq!(listed("NoInterface::NoMethod -> [1, 2, 3]"), []);
    assert_eq!(listed(&format!("{place} wrote [1, 2, 3]")), []);
}

#[test]
fn a_method_is_answered_by_each_kind_that_extends_its_trait() {
    let interfaces = Interfaces::of_every_api();
    let methods = methods_of(&interfaces, "direct3d_12");
    let kinds = |place: &str| methods[&key_of(place)].1.clone();
    assert_eq!(kinds("D3D12CreateDevice"), [None]);
    assert_eq!(
        kinds("ID3D12Fence::GetCompletedValue"),
        [Some("direct3d_12::Fence".to_string())]
    );
    assert_eq!(
        kinds("ID3DBlob::GetBufferSize"),
        [Some("direct3d_common::Blob".to_string())]
    );
    let of_eleven = methods_of(&interfaces, "direct3d_11");
    let resources = ["Buffer", "Texture1D", "Texture2D", "Texture3D"]
        .map(|kind| Some(format!("direct3d_11::{kind}")));
    assert_eq!(of_eleven[&key_of("ID3D11Resource::GetType")].1, resources);
    assert_eq!(
        kinds_of(&interfaces, "direct3d_12").len(),
        12,
        "Direct3D 12's ten kinds and the two of d3dcommon.h; Mapped is memory"
    );
    assert!(
        methods_of(&interfaces, "component_object_model").is_empty()
            && kinds_of(&interfaces, "component_object_model").is_empty()
    );
}

#[test]
fn a_shortage_is_told_where_it_is_not_named_and_where_it_is_not_so() {
    let found = || {
        let mut found = Found::default();
        found.say("ID3D12Fence::Signal", "value", Said::IsZero);
        found
    };
    assert_eq!(
        differences_from(found(), &[("ID3D12Fence::Signal", "value", Said::IsZero)]),
        Vec::<String>::new()
    );
    assert_eq!(
        differences_from(found(), &[]),
        ["id3d12fence::signal value is zero, and nothing says why"]
    );
    let named = [
        ("ID3D12Fence::Signal", "value", Said::IsZero),
        ("ID3D12Fence::Signal", "value", Said::IsNone),
    ];
    assert_eq!(
        differences_from(found(), &named),
        ["id3d12fence::signal value is none, as is said with a reason, and it is not so"]
    );
}

#[test]
fn a_drive_of_no_call_leaves_out_everything() {
    let told = differences(
        "direct3d_12",
        &[],
        &[],
        &[
            ("direct3d_12::Fence", 1, ""),
            ("direct3d_12::Device", 2, "D3D12CreateDevice for Device"),
        ],
    );
    for line in [
        "id3d12fence::getcompletedvalue is not compared, and nothing says why",
        "d3d12createdevice is not compared, and nothing says why",
        "direct3d12::fence is made once, and nothing says why",
        "direct3d12::queryheap is never made, and nothing says why",
    ] {
        assert!(told.iter().any(|told| told == line), "{line}: {told:?}");
    }
    assert!(
        !told.iter().any(
            |told| told.contains("direct3d12::device ") || told.contains("id3d12resource::map")
        ),
        "made twice, and left out by name: {told:?}"
    );
    let told = differences(
        "directx_graphics_infrastructure",
        &[],
        &[],
        &[("directx_graphics_infrastructure::Device", 2, "")],
    );
    assert!(
        told.iter()
            .any(|told| told.starts_with("idxgidevice::getgputhreadpriority "))
            && !told
                .iter()
                .any(|told| told.starts_with("idxgidevice::queryresourceresidency ")),
        "both glues refuse the second: {told:?}"
    );
}

#[test]
fn a_list_is_found_through_what_holds_it() {
    let mut interfaces = Interfaces::default();
    let list = || {
        Type::Named(
            LIST.to_string(),
            vec![Type::Named(NUMBERS[0].to_string(), Vec::new())],
        )
    };
    interfaces.shapes.insert(
        "x::Several".to_string(),
        Shape::Members(vec![
            ("One".to_string(), list()),
            (
                "Other".to_string(),
                Type::Named(BOOL.to_string(), Vec::new()),
            ),
        ]),
    );
    interfaces.shapes.insert(
        "x::Whole".to_string(),
        Shape::Fields(vec![
            (
                "several".to_string(),
                Type::Named("x::Several".to_string(), Vec::new()),
            ),
            ("bytes".to_string(), list()),
        ]),
    );
    let mut found = Vec::new();
    lists_of(
        &interfaces,
        "a",
        &Type::List(Box::new(Type::Named("x::Whole".to_string(), Vec::new()))),
        &mut found,
    );
    assert_eq!(found, ["a", "a[].several.One", "a[].bytes"]);
}

#[test]
fn a_shortage_is_of_the_kinds_the_suite_made() {
    let place = "ID3D12Fence::GetCompletedValue";
    let call = lines(
        &[&format!("{place} -> 1")],
        &format!("{place} on direct3d_12::Fence"),
        "[]",
    );
    let of_the_fence = |lines: &[String], made: usize| -> Vec<String> {
        differences(
            "direct3d_12",
            lines,
            &[],
            &[("direct3d_12::Fence", made, "")],
        )
        .into_iter()
        .filter(|told| told.starts_with("id3d12fence::getcompletedvalue "))
        .collect()
    };
    assert_eq!(
        of_the_fence(&call, 1),
        ["id3d12fence::getcompletedvalue is not logged, and nothing says why"]
    );
    assert_eq!(of_the_fence(&call, 2), of_the_fence(&call, 1));
    assert_eq!(
        of_the_fence(&call, 0),
        Vec::<String>::new(),
        "a call on a kind never made"
    );
    assert_eq!(
        of_the_fence(&[], 0),
        Vec::<String>::new(),
        "no call on a kind never made"
    );
    let another = [
        ("direct3d_12::Fence", 0, ""),
        ("direct3d_12::Device", 2, ""),
    ];
    assert!(
        !differences("direct3d_12", &call, &[], &another)
            .iter()
            .any(|told| told.starts_with("id3d12fence::getcompletedvalue ")),
        "another kind is made"
    );
    assert_eq!(
        of_the_fence(&[], 1),
        ["id3d12fence::getcompletedvalue is not compared, and nothing says why"]
    );
    let evicted = "ID3D11Resource::GetEvictionPriority";
    let call = lines(
        &[&format!("{evicted} -> 1")],
        &format!("{evicted} on direct3d_11::Buffer"),
        &format!("[\"{evicted}() on #direct3d_11::Buffer@0\"]"),
    );
    let made = [
        ("direct3d_11::Buffer", 1, ""),
        ("direct3d_11::Texture1D", 1, ""),
    ];
    let told: Vec<String> = differences("direct3d_11", &call, &[], &made)
        .into_iter()
        .filter(|told| told.starts_with("id3d11resource::getevictionpriority "))
        .collect();
    assert_eq!(
        told,
        [
            "id3d11resource::getevictionpriority direct3d_11::Texture1D is not compared, and nothing says why"
        ]
    );
}

#[test]
fn a_list_is_long_where_the_limit_drive_shows_it_longer() {
    let place = "ID3D12CommandQueue::ExecuteCommandLists";
    let lists = |count: usize| {
        format!(
            "[\"{place}(command_lists=[{}])\"]",
            (0..count)
                .map(|at| format!("\\\"#direct3d_12::GraphicsCommandList@{at}\\\""))
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    let call = lines(
        &[&format!("{place} -> nothing")],
        &format!("{place} on direct3d_12::CommandQueue"),
        &lists(3),
    );
    let told = |calls: &[String], limits: &[String]| {
        differences("direct3d_12", calls, limits, &[("direct3d_12::CommandQueue", 2, "")]).iter().any(|told| told == "id3d12commandqueue::executecommandlists command_lists is never as long as a limit, and nothing says why")
    };
    let limits = |count: usize| {
        lines(
            &[],
            &format!("{place} count NumCommandLists"),
            &lists(count),
        )
    };
    assert!(told(&call, &[]) && told(&call, &limits(3)));
    assert!(!told(&call, &limits(4)), "shown longer");
    let shorter = lines(
        &[&format!("{place} -> nothing")],
        &format!("{place} on direct3d_12::CommandQueue"),
        &lists(2),
    );
    assert!(
        told(&[&call[..], &shorter].concat(), &limits(3)),
        "as long as the longest of its calls"
    );
    // A list answered is held to a limit as one given is.
    let answered = "ID3D11DeviceContext::VSGetConstantBuffers";
    let call = lines(
        &[&format!("{answered} -> [an object, an object]")],
        &format!("{answered} on direct3d_11::DeviceContext"),
        &format!("[\"{answered}(start_slot=2, num_buffers=3) on #direct3d_11::DeviceContext@0\"]"),
    );
    assert!(differences("direct3d_11", &call, &[], &[("direct3d_11::DeviceContext", 2, "")]).contains(&"id3d11devicecontext::vsgetconstantbuffers the answer is never as long as a limit, and nothing says why".to_string()));
    assert!(!told(&[], &[]), "never called, which is told of the method");
}

#[test]
fn a_second_object_is_of_a_methods_own_making_where_there_is_one() {
    let made = [
        (
            "direct3d_11::VideoDecoder",
            2,
            "ID3D11Device5::CreateFence for VideoDecoder",
        ),
        (
            "direct3d_11::Debug",
            2,
            "ID3D11Device5::CreateFence for Debug",
        ),
        ("direct3d_11::Buffer", 2, "ID3D11Device::CreateBuffer"),
    ];
    let told: Vec<String> = differences("direct3d_11", &[], &[], &made)
        .into_iter()
        .filter(|told| told.contains(&Said::MadeById.to_string()))
        .collect();
    assert_eq!(
        told,
        [
            "direct3d11::videodecoder is made again only by its interface id, though a method creates one, and nothing says why"
        ]
    );
    let interfaces = Interfaces::of_every_api();
    let creating = |place: &str, kind: &str| {
        methods_of(&interfaces, "direct3d_11")
            .get(place)
            .is_some_and(|(method, _)| creates(method, kind))
    };
    assert!(
        creating("id3d11device::createbuffer", "direct3d_11::Buffer")
            && creating(
                "idxgifactory1::enumadapters1",
                "directx_graphics_infrastructure::Adapter"
            )
    );
    // Another kind's creation, one that hands out several objects, and one that hands out what is there already.
    for (place, kind) in [
        ("id3d11device::createbuffer", "direct3d_11::Texture2D"),
        ("d3d11createdeviceandswapchain", "direct3d_11::Device"),
        ("id3d11devicechild::getdevice", "direct3d_11::Device"),
    ] {
        assert!(!creating(place, kind), "{place} {kind}");
    }
}

#[test]
fn each_shortage_is_named_once_with_a_reason() {
    let mut named: Vec<(&str, Shortage<'_>)> = SHORT
        .iter()
        .flat_map(|(suites, shortage, _)| suites.iter().map(move |suite| (*suite, *shortage)))
        .collect();
    let count = named.len();
    named.sort_unstable();
    named.dedup();
    assert_eq!(named.len(), count);
    assert!(
        SHORT
            .iter()
            .all(|(suites, _, why)| !suites.is_empty() && why.split(' ').count() > 3)
    );
}

#[test]
fn every_interface_and_export_an_api_answers_is_named() {
    let answered = interfaces_answered("direct3d_11");
    for name in [
        "ID3D11Device5",
        "ID3D11DeviceChild",
        "ID3DDestructionNotifier",
        "IDXGISurface2",
        "ID3DUserDefinedAnnotation",
        "D3D11CreateDevice",
        "D3D11CreateDeviceAndSwapChain",
        "CreateDXGIFactory",
    ] {
        assert!(answered.contains(name), "{name}");
    }
    assert!(
        !answered.contains("ID3D12Device") && !answered.contains("D3D12CreateDevice"),
        "another API's"
    );
    assert!(
        !answered.contains("ID3D11Asynchronous1") && !answered.contains("ID3D12CommandList"),
        "no such interface, or one of no method"
    );
    assert!(
        !answered.contains("ID3D11Predicate"),
        "one that adds no method to the one it extends"
    );
}

#[test]
fn a_method_no_answer_of_is_compared_is_told() {
    let answered = not_compared("direct3d_11");
    for place in [
        "ID3D11Buffer::GetDesc",
        "ID3D11Device::CreateDeferredContext",
        "ID3DBlob::GetBufferPointer",
        "IDXGISurface::GetDesc",
    ] {
        assert!(answered.contains(&key_of(place)), "{place}");
    }
    assert!(
        !answered.contains(&key_of("ID3D11Device::GetImmediateContext")),
        "compared, though the glue holds it"
    );
    assert!(
        !answered.contains(&key_of("ID3D11Device::CreateBuffer"))
            && !answered.contains(&key_of("ID3D12Resource::Map"))
    );
    assert!(
        is_long_elsewhere("id3d11device::createbuffer", "initial_data.sys_mem")
            && !is_long_elsewhere("id3d11device::createbuffer", "desc")
    );
}
