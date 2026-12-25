//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of what a whole call is, on lines made up here of known methods.

use super::super::interfaces::interfaces_tests::typed;
use super::*;

/// Returns what is said of the value `text` shows of the made-up API's type `ty` at `a`; what is left of a value not read is said too.
fn said(ty: &str, text: &str) -> Vec<(String, &'static str)> {
    let interfaces = Interfaces::of_every_api();
    let mut shown = Shown::new(&interfaces, text);
    let read = shown.read("a", &typed(ty), None);
    let mut short = shown.short.clone();
    if read.is_none() || !shown.rest.is_empty() {
        short.push((shown.rest.to_string(), NOT_SHOWN));
    }
    short
}

/// Each form a value is shown in is whole where it holds more than nothing, and says each part that holds nothing.
#[test]
fn each_form_of_value_is_read_by_its_type() {
    let object = "&<Self::Api as Direct3D12>::Resource";
    let forms: [(&str, &str, &[(&str, &str)]); 40] = [
        ("u32", "7", &[]),
        ("i32", "-7", &[]),
        ("f32", "1.52943e16", &[]),
        ("f32", "2.5e-7", &[]),
        ("u32", "0", &[("a", ZERO)]),
        ("f32", "0.0", &[("a", ZERO)]),
        ("u32", "seven", &[("", NOT_SHOWN)]),
        ("bool", "true", &[]),
        ("bool", "false", &[("a", FALSE)]),
        ("bool", "1", &[("1", NOT_SHOWN)]),
        ("enumerations::CommandListType", "CommandListType(1)", &[]),
        (
            "enumerations::CommandListType",
            "CommandListType(0)",
            &[("a", ZERO)],
        ),
        ("Option<u32>", "Some(7)", &[]),
        ("Option<u32>", "None", &[("a", NONE)]),
        ("&core::ffi::CStr", "known", &[]),
        ("&core::ffi::CStr", "", &[("a", EMPTY)]),
        ("&[u32]", "[1, 2]", &[]),
        ("&[u32]", "[]", &[("a", EMPTY)]),
        ("&[u32]", "[1, x]", &[("]", NOT_SHOWN)]),
        ("&[u32]", "[1 2]", &[(" 2]", NOT_SHOWN)]),
        ("[u32; 2]", "[1, 0]", &[("a[]", ZERO)]),
        ("Vec<bool>", "[true]", &[]),
        ("(u32, bool)", "(1, false)", &[("a.1", FALSE)]),
        ("Result<u32, HResult>", "Ok(7)", &[]),
        ("Result<(), HResult>", "Ok(())", &[]),
        (
            "Result<u32, HResult>",
            "Err(HResult(-1))",
            &[("a", FAILURE)],
        ),
        (object, "#direct3d_12::Resource@0", &[]),
        (object, "an object", &[]),
        (object, "#direct3d_12::Fence@0", &[("a", ANOTHER_KIND)]),
        (object, "none", &[("none", NOT_SHOWN)]),
        (
            "Option<&<Self::Api as Direct3D12>::Resource>",
            "none",
            &[("a", NONE)],
        ),
        ("UnknownRef<'_, Self::Api>", "#direct3d_12::Fence@3", &[]),
        (
            "UnknownRef<'_, Self::Api>",
            "#direct3d_11::Buffer@3",
            &[("a", ANOTHER_KIND)],
        ),
        (
            "GpuAddress<'_, Self::Api>",
            "#direct3d_12::Resource@2 at byte 16",
            &[],
        ),
        (
            "GpuAddress<'_, Self::Api>",
            "#direct3d_12::Resource@2 at byte 0",
            &[("a.offset", ZERO)],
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
            &[("a", ZERO)],
        ),
        ("structures::Missing", "Missing", &[("Missing", NOT_SHOWN)]),
        (
            "&structures::VertexBufferView<GpuAddress<'_, Self::Api>>",
            "VertexBufferView { buffer_location: #direct3d_12::Resource@2 at byte 16, size_in_bytes: 32, stride_in_bytes: 0 }",
            &[("a.stride_in_bytes", ZERO)],
        ),
    ];
    for (ty, text, expected) in forms {
        let expected: Vec<(String, &str)> = expected
            .iter()
            .map(|(part, what)| (part.to_string(), *what))
            .collect();
        assert_eq!(said(ty, text), expected, "{ty}: {text}");
    }
}

/// A structure says each field its text leaves out, and reads the rest; a union picked by a field says its member's.
#[test]
fn a_structure_says_each_field_it_does_not_show() {
    let barrier = "structures::ResourceBarrier<'_, Self::Api>";
    let shown = |text: &str| said(barrier, text);
    let whole = "ResourceBarrier { flags: ResourceBarrierFlags(1), anonymous: Uav(ResourceUavBarrier { resource: #direct3d_12::Resource@0 }) }";
    assert_eq!(shown(whole), []);
    assert_eq!(
        shown(&whole.replace("flags: ResourceBarrierFlags(1), ", "")),
        [("a.flags".to_string(), NOT_SHOWN)]
    );
    assert_eq!(
        shown(&whole.replace("#direct3d_12::Resource@0", "none")),
        [("a.anonymous.Uav.resource".to_string(), NONE)]
    );
    assert_eq!(
        shown(&whole.replace("Uav(", "Other("))
            .last()
            .map(|(_, what)| *what),
        Some(NOT_SHOWN)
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

/// Returns what one call of `ID3D12CommandQueue::Signal`, `ExecuteCommandLists` or the like leaves out.
fn held(place: &str, lines: &[String]) -> Vec<(String, &'static str)> {
    let interfaces = Interfaces::of_every_api();
    let methods = methods_of(&interfaces, "direct3d_12");
    let mut found = Found::default();
    calls(lines)
        .iter()
        .for_each(|call| hold(&interfaces, call, methods[&key_of(place)].0, &mut found));
    found
        .0
        .into_iter()
        .map(|(_, part, what)| (part, what))
        .collect()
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

#[test]
fn a_call_says_what_it_leaves_out() {
    let place = "ID3D12CommandQueue::Signal";
    let label = "ID3D12CommandQueue::Signal on direct3d_12::CommandQueue";
    let answer = "ID3D12CommandQueue::Signal -> Ok(())";
    let received = |arguments: &str| format!("[\"{place}({arguments})\"]");
    let whole = received("fence=\\\"#direct3d_12::Fence@0\\\", value=1");
    assert_eq!(held(place, &lines(&[answer], label, &whole)), []);
    assert_eq!(
        held(place, &lines(&[], label, &whole)),
        [(ANSWER.to_string(), NOT_COMPARED)]
    );
    assert_eq!(
        held(
            place,
            &lines(
                &["ID3D12CommandQueue::Signal -> Err(HResult(-1))"],
                label,
                &whole
            )
        ),
        [(ANSWER.to_string(), FAILURE)]
    );
    assert_eq!(
        held(
            place,
            &lines(
                &["ID3D12CommandQueue::Signal -> Ok(()) more"],
                label,
                &whole
            )
        ),
        [(ANSWER.to_string(), NOT_SHOWN)]
    );
    assert_eq!(
        held(place, &lines(&[answer], label, "[]")),
        [(String::new(), NOT_LOGGED)]
    );
    assert_eq!(
        held(
            place,
            &lines(
                &[answer],
                label,
                "[\"ID3D12CommandQueue::Signal2(value=1)\"]"
            )
        ),
        [(String::new(), NOT_LOGGED)]
    );
    // Among the calls the glue makes of its own, the method's is the one read.
    let among = format!("[\"Other::Call(a=1)\", {}", &whole[1..]);
    assert_eq!(held(place, &lines(&[answer], label, &among)), []);
    // Nothing follows the arguments, whether there is one or none.
    let more = [(ARGUMENTS.to_string(), NOT_SHOWN)];
    assert_eq!(
        held(
            place,
            &lines(
                &[answer],
                label,
                &received("fence=#direct3d_12::Fence@0, value=1, more=2")
            )
        ),
        more
    );
    let (none, on) = (
        "ID3D12GraphicsCommandList::Close",
        "ID3D12GraphicsCommandList::Close on direct3d_12::GraphicsCommandList",
    );
    let closed = |arguments: &str| {
        held(
            none,
            &lines(
                &["ID3D12GraphicsCommandList::Close -> Ok(())"],
                on,
                &format!("[\"{none}({arguments})\"]"),
            ),
        )
    };
    assert_eq!(closed(""), []);
    assert_eq!(closed("more"), more);
    // An argument not shown leaves the next ones read.
    let unshown = received("fence=an object or the caller's bytes, value=0");
    assert_eq!(
        held(place, &lines(&[answer], label, &unshown)),
        [
            ("fence".to_string(), NOT_SHOWN),
            ("value".to_string(), ZERO)
        ]
    );
    assert_eq!(
        held(place, &lines(&[answer], label, &received("value=1"))),
        [
            ("fence".to_string(), NOT_SHOWN),
            ("value".to_string(), NOT_SHOWN)
        ]
    );
}

#[test]
fn a_method_that_answers_nothing_says_so_and_no_more() {
    let place = "ID3D12GraphicsCommandList::CopyBufferRegion";
    let label = "ID3D12GraphicsCommandList::CopyBufferRegion on direct3d_12::GraphicsCommandList";
    let received = |other: u32| {
        format!(
            "[\"{place}(dst_buffer=\\\"#direct3d_12::Resource@0\\\", dst_offset=1, src_buffer=\\\"#direct3d_12::Resource@{other}\\\", src_offset=2, num_bytes=3)\"]"
        )
    };
    let answer = format!("{place} -> nothing");
    assert_eq!(held(place, &lines(&[&answer], label, &received(1))), []);
    assert_eq!(
        held(
            place,
            &lines(&[&format!("{place} -> 1")], label, &received(1))
        ),
        [(ANSWER.to_string(), NOT_SHOWN)]
    );
    // One object passed for both.
    assert_eq!(
        held(place, &lines(&[&answer], label, &received(0))),
        [("src_buffer".to_string(), SAME)]
    );
}

#[test]
fn the_null_element_drive_passes_each_list_none() {
    let place = "ID3D12CommandQueue::ExecuteCommandLists";
    let label = "ID3D12CommandQueue::ExecuteCommandLists on direct3d_12::CommandQueue with every object element and optional list none";
    let answer = format!("{place} -> nothing");
    let received = |lists: &str| format!("[\"{place}(command_lists=[\\\"{lists}\\\"])\"]");
    assert_eq!(
        held(place, &lines(&[&answer], label, &received("none"))),
        []
    );
    assert_eq!(
        held(
            place,
            &lines(
                &[&answer],
                label,
                &received("#direct3d_12::GraphicsCommandList@0")
            )
        ),
        [("command_lists".to_string(), NEVER_NONE)]
    );
    assert_eq!(
        held(
            place,
            &lines(
                &[&answer],
                label,
                &format!("[\"{place}(command_lists=[])\"]")
            )
        ),
        [("command_lists".to_string(), NEVER_NONE)],
        "a list of nothing is none of none"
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

/// The caller's bytes are written whole with known bytes, none zero, and logged by how many the suite lent.
#[test]
fn bytes_lent_are_written_with_known_bytes() {
    let interfaces = Interfaces::of_every_api();
    let methods = methods_of(&interfaces, "direct3d_11");
    let (method, _) = methods["id3d11cryptosession::getcertificate"];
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
            &format!("[\"{place}(certificate={shown})\"]"),
        );
        calls(&lines)
            .iter()
            .for_each(|call| hold(&interfaces, call, method, &mut found));
        found
            .0
            .into_iter()
            .map(|(_, part, what)| (part, what))
            .collect::<Vec<_>>()
    };
    let of = |wrote: &[&str]| logged_as(wrote, "\\\"2 bytes\\\"");
    let short = [("certificate".to_string(), NOT_WRITTEN)];
    assert_eq!(of(&["[2, 31]"]), []);
    assert_eq!(of(&[]), short);
    assert_eq!(of(&["[2, 0]"]), short);
    assert_eq!(of(&["[]"]), short);
    let another = ("certificate".to_string(), ANOTHER_LENGTH);
    for shown in ["1 bytes", "3 bytes", "12 bytes", "22 bytes"] {
        assert_eq!(logged_as(&["[2, 31]"], shown), [another.clone()], "{shown}");
    }
    // (Bytes that may be none are shown as some: here of a parameter that is always given, so that they are not shown whole.)
    let unread = ("certificate".to_string(), NOT_SHOWN);
    assert_eq!(logged_as(&["[2, 31]"], "Some(2 bytes)"), [unread.clone()]);
    assert_eq!(logged_as(&["[2, 31]"], "Some(3 bytes)"), [another, unread]);
}

/// Every list a value holds is looked for at a limit, each by its part.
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

/// A list is long past the ordinary two elements, in an answer or in what was received, whole or cut short by its digest.
#[test]
fn a_list_at_a_limit_is_told_from_an_ordinary_one() {
    let interfaces = Interfaces::of_every_api();
    let methods = methods_of(&interfaces, "direct3d_12");
    let long = |line: &str| long_lists(line, &methods, &interfaces);
    let place = "ID3D12Device::CreateRootSignature";
    let blob = |bytes: &str| {
        format!(
            "{place} count blobLengthInBytes: the implementation received [\"{place}(node_mask=1, blob_with_root_signature=[{bytes}], riid=Guid {{ data1: 1 }})\"]"
        )
    };
    let found = vec![(key_of(place), "blob_with_root_signature".to_string())];
    assert_eq!(long(&blob("2, 2")), []);
    assert_eq!(long(&blob("2, 2, 2")), found);
    // (The cut falls inside an element: "2, 23" is all there is of the list.)
    assert_eq!(
        long(&format!(
            "{place} count blobLengthInBytes: the implementation received [\"{place}(node_mask=1, blob_with_root_signature=[2, 2, 2, 23, 1048577 bytes of digest 0123456789abcdef\"]"
        )),
        found
    );
    let footprints = "ID3D12Device::GetCopyableFootprints";
    assert_eq!(
        long(&format!("{footprints} -> ([], [1, 2, 3], [1, 2], 4)")),
        [(key_of(footprints), "the answer.1".to_string())]
    );
    assert_eq!(long("NoInterface::NoMethod -> [1, 2, 3]"), []);
    assert_eq!(long(&format!("{place} wrote [1, 2, 3]")), []);
}

/// A kind answers the methods of its traits and of all they extend, and an export is of no kind.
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
        found.say("ID3D12Fence::Signal", "value", ZERO);
        found
    };
    assert_eq!(
        differences_from(found(), &[("ID3D12Fence::Signal", "value", ZERO)], "SHORT"),
        Vec::<String>::new()
    );
    assert_eq!(
        differences_from(found(), &[], "SHORT"),
        ["id3d12fence::signal value is zero, and nothing says why"]
    );
    let named = [
        ("ID3D12Fence::Signal", "value", ZERO),
        ("ID3D12Fence::Signal", "value", NONE),
    ];
    assert_eq!(
        differences_from(found(), &named, "SHORT"),
        ["id3d12fence::signal value is none, as SHORT says, and it is not so"]
    );
}

/// What a suite's test asks: a drive that notes nothing leaves out each method and kind, but for what is named.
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
        "id3d12fence::getcompletedvalue  is not compared, and nothing says why",
        "d3d12createdevice  is not compared, and nothing says why",
        "direct3d12::fence  is made once, and nothing says why",
        "direct3d12::queryheap  is never made, and nothing says why",
        "id3d12graphicscommandlist::sosettargets views[].buffer_filled_size_location is the object of another part, as SHORT says, and it is not so",
    ] {
        assert!(told.iter().any(|told| told == line), "{line}: {told:?}");
    }
    assert!(
        !told.iter().any(
            |told| told.contains("direct3d12::device ") || told.contains("id3d12resource::map")
        ),
        "made twice, and left out by name: {told:?}"
    );
}

/// Each list of a value is found through each form that holds one: a structure's field, a member of several, a list's own elements.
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

/// What the calls of a drive leave out is told of the kinds the suite made alone, each kind by its name where only some are called.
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
        ["id3d12fence::getcompletedvalue  is not logged, and nothing says why"]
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
    assert_eq!(
        of_the_fence(&[], 1),
        ["id3d12fence::getcompletedvalue  is not compared, and nothing says why"]
    );
    let evicted = "ID3D11Resource::GetEvictionPriority";
    let call = lines(
        &[&format!("{evicted} -> 1")],
        &format!("{evicted} on direct3d_11::Buffer"),
        &format!("[\"{evicted}()\"]"),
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

/// A list is told as never long where its method is called and no line of the limit drive shows it long.
#[test]
fn a_list_is_long_where_the_limit_drive_shows_it() {
    let place = "ID3D12CommandQueue::ExecuteCommandLists";
    let lists = |count: usize| {
        format!(
            "[\"{place}(command_lists=[{}])\"]",
            vec!["\\\"#direct3d_12::GraphicsCommandList@0\\\""; count].join(", ")
        )
    };
    let call = lines(
        &[&format!("{place} -> nothing")],
        &format!("{place} on direct3d_12::CommandQueue"),
        &lists(1),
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
    assert!(told(&call, &[]) && told(&call, &limits(ORDINARY)));
    assert!(!told(&call, &limits(ORDINARY + 1)), "shown long");
    assert!(!told(&[], &[]), "never called, which is told of the method");
}

/// A kind some method creates has its second object from such a method; one no method creates, by its interface id.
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
        .filter(|told| told.contains(MADE_BY_ID))
        .collect();
    assert_eq!(
        told,
        [
            "direct3d11::videodecoder  is made again only by its interface id, though a method creates one, and nothing says why"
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

/// Each shortage is named once a suite, with a reason.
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

/// Each interface is named as the headers name it, those a kind answers of another API too, and each export.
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
}

/// The methods no answer of is compared are those left out by name and those answered by the glue, of the API's own suite.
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
