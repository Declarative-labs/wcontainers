//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of the reference the hostile crates' lists are held to, on declarations made up here and on known methods.

use super::super::interfaces::interfaces_tests::{made_up, read_more, typed};
use super::*;

/// Returns what an argument `a` of type `text` allows, each part from the argument's name down with its choices.
fn allowed(text: &str) -> (Vec<(String, String)>, Vec<String>) {
    let mut allowed = Allowed::default();
    made_up().allow("a", &typed(text), None, &mut allowed);
    (allowed.choices.into_iter().collect(), allowed.unknown)
}

/// Returns `rows` as `allowed` gives them, in their order.
fn rows(rows: &[(&str, &[&str])]) -> Vec<(String, String)> {
    let set: BTreeSet<(String, String)> = rows
        .iter()
        .flat_map(|(part, choices)| {
            choices
                .iter()
                .map(move |choice| (part.to_string(), choice.to_string()))
        })
        .collect();
    set.into_iter().collect()
}

#[test]
fn each_form_of_argument_allows_what_its_type_says() {
    let number: &[&str] = &["0", "other"];
    let forms: [(&str, &[(&str, &[&str])]); 19] = [
        ("u32", &[("a", number)]),
        ("&f64", &[("a", number)]),
        ("bool", &[("a", &["false", "true"])]),
        ("enumerations::Level", &[("a", number)]),
        ("&core::ffi::CStr", &[("a", &["empty", "text"])]),
        ("std::ffi::CString", &[("a", &["empty", "text"])]),
        (
            "Option<&core::ffi::CStr>",
            &[("a", &["none", "empty", "text"])],
        ),
        (
            "Option<std::ffi::CString>",
            &[("a", &["none", "empty", "text"])],
        ),
        (
            "Option<&structures::Pair>",
            &[
                ("a", &["none", "given"]),
                ("a.x", number),
                ("a.y", &["false", "true"]),
            ],
        ),
        (
            "&[u8]",
            &[
                ("a.len()", &["0", "1", "more"]),
                ("a[]", &["unlike the first", "0", "other"]),
            ],
        ),
        (
            "Vec<bool>",
            &[
                ("a.len()", &["0", "1", "more"]),
                ("a[]", &["unlike the first", "false", "true"]),
            ],
        ),
        ("&[i8; 4]", &[("a[]", &["unlike the first", "0", "other"])]),
        ("&<Self::Api as Library>::Device", &[]),
        ("AnyRef<'_, Self::Api>", &[("a", &["direct3d_12::Device"])]),
        (
            "structures::Picked<'_, Self::Api>",
            &[
                ("a", &["Whole", "Text"]),
                ("a.Whole.x", number),
                ("a.Whole.y", &["false", "true"]),
                ("a.Text", &["empty", "text"]),
            ],
        ),
        (
            "component_object_model::structures::HeldBytesMut<'_, impl VolatileBytesMut>",
            &[("a.len()", number)],
        ),
        (
            "GpuAddress<'_, Self::Api>",
            &[("a.resource", &["unlike the last"]), ("a.offset", number)],
        ),
        ("Descriptor<'_, Self::Api>", &[("a.index", number)]),
        (
            "&structures::View<Option<GpuAddress<'_, Self::Api>>>",
            &[
                ("a.at", &["none", "given"]),
                ("a.at.resource", &["unlike the last"]),
                ("a.at.offset", number),
                ("a.pair.x", number),
                ("a.pair.y", &["false", "true"]),
            ],
        ),
    ];
    for (ty, expected) in forms {
        assert_eq!(allowed(ty), (rows(expected), Vec::new()), "{ty}");
    }
}

#[test]
fn a_type_of_no_form_is_named() {
    assert_eq!(
        allowed("structures::Missing"),
        (Vec::new(), vec!["a: direct3d_12::Missing".to_string()])
    );
    assert_eq!(
        allowed("structures::View"),
        (
            rows(&[
                ("a.pair.x", &["0", "other"]),
                ("a.pair.y", &["false", "true"])
            ]),
            vec!["a.at: direct3d_12::Address".to_string()]
        )
    );
    // Only the structure's own `Address` stands for the address given.
    assert_eq!(
        allowed("structures::Odd<u32>"),
        (
            rows(&[("a.address", &["0", "other"])]),
            vec!["a.at: direct3d_12::Absent".to_string()]
        )
    );
}

/// The library's own methods, every trait's of the API, a kind's bases and what it answers of another API; no more.
#[test]
fn an_api_answers_its_own_traits_and_what_its_kinds_extend() {
    let mut read = made_up();
    read_more(
        &mut read,
        "direct3d_common",
        "pub trait Blob: Base { fn size(&self); } pub trait Base { fn base(&self); } pub trait Other { fn other(&self); } pub trait Direct3DCommon { type Blob: Blob; fn common(&self); }",
    );
    let methods = read.allowed("direct3d_12");
    assert_eq!(
        methods.keys().collect::<Vec<_>>(),
        [
            "d3d12createdevice",
            "id3d12device1::draw1",
            "id3d12device::draw",
            "id3d12device::reset",
            "id3d12unanswered::wait",
            "id3dbase::base",
            "id3dblob::size"
        ]
    );
    assert_eq!(
        methods["id3d12device::reset"]
            .choices
            .iter()
            .cloned()
            .collect::<Vec<_>>(),
        rows(&[("", &["called"])])
    );
    assert_eq!(
        methods["d3d12createdevice"]
            .choices
            .iter()
            .cloned()
            .collect::<Vec<_>>(),
        rows(&[
            ("", &["called"]),
            ("adapter", &["none", "given"]),
            ("level", &["0", "other"])
        ])
    );
}

/// Each way a list differs from the interfaces is told, and a list that does not differ is told nothing.
#[test]
fn each_difference_is_told() {
    let methods = made_up().allowed("direct3d_12");
    let draw: [Choice<'_>; 3] = [
        ("ID3D12Device::Draw", "", "called"),
        ("ID3D12Device::Draw", "count", "0"),
        ("ID3D12Device::Draw", "count", "other"),
    ];
    let left_out = [
        ("ID3D12Device::Reset", "why"),
        ("ID3D12Device1::Draw1", "why"),
        ("D3D12CreateDevice", "why"),
        ("ID3D12Unanswered::Wait", "why"),
    ];
    let differ = |left_out: &[(&str, &str)], listed: &[Choice<'_>], never: &[Choice<'_>]| {
        differences_from(&methods, left_out, listed, never)
    };
    assert_eq!(differ(&left_out, &draw, &[]), Vec::<String>::new());
    assert_eq!(
        differ(&left_out[1..], &draw, &[]),
        ["id3d12device::reset is not listed, and nothing says why"]
    );
    assert_eq!(
        differ(&left_out, &draw[..2], &[]),
        ["id3d12device::draw count may be other, which is not listed"]
    );
    assert_eq!(
        differ(&left_out, &draw[1..], &[]),
        ["id3d12device::draw  may be called, which is not listed"]
    );
    let more = |choice: Choice<'static>| [draw.as_slice(), &[choice]].concat();
    assert_eq!(
        differ(&left_out, &more(("ID3D12Device::Draw", "count", "1")), &[]),
        ["id3d12device::draw count is listed as 1, which it may not be"]
    );
    assert_eq!(
        differ(&left_out, &more(("ID3D12Device::Reset", "", "called")), &[]),
        ["id3d12device::reset is listed, and left out"]
    );
    assert_eq!(
        differ(&left_out, &more(("ID3D12Device::Stop", "", "called")), &[]),
        ["id3d12device::stop is listed, and is no method"]
    );
    let never = [draw[1]];
    assert_eq!(
        differ(&left_out, &[draw[0], draw[2]], &never),
        ["(\"ID3D12Device::Draw\", \"count\", \"0\") is said never to cross in one list alone"]
    );
}

/// A method whose argument is of no form known here is told so.
#[test]
fn an_argument_of_no_form_is_told() {
    let mut read = Interfaces::default();
    read_more(
        &mut read,
        "direct3d_12",
        "pub trait Device { fn draw(&self, count: Missing); fn both(&self, pair: (u32, u32)); }",
    );
    assert_eq!(
        differences_from(
            &read.allowed("direct3d_12"),
            &[],
            &[
                ("ID3D12Device::Draw", "", "called"),
                ("ID3D12Device::Both", "", "called")
            ],
            &[]
        ),
        [
            "id3d12device::both pair: 2 values at once is of no form known here",
            "id3d12device::draw count: direct3d_12::Missing is of no form known here"
        ]
    );
}

/// A choice said here never to cross is looked for in the crate whose API has the method, and in no other.
#[test]
fn a_choice_that_never_crosses_is_held_to_its_own_api() {
    let mut read = Interfaces::default();
    read_more(
        &mut read,
        "direct3d_11",
        "pub trait DeviceContext { fn map(&self, map_type: i32); }",
    );
    let methods = read.allowed("direct3d_11");
    let map = "ID3D11DeviceContext::Map";
    let listed = [(map, "", "called"), (map, "map_type", "other")];
    assert_eq!(
        differences_from(&methods, &[], &listed, &[(map, "map_type", "0")]),
        Vec::<String>::new()
    );
    let all = [
        (map, "", "called"),
        (map, "map_type", "0"),
        (map, "map_type", "other"),
    ];
    assert_eq!(
        differences_from(&methods, &[], &all, &[]),
        [
            "(\"ID3D11DeviceContext::Map\", \"map_type\", \"0\") is said never to cross in one list alone"
        ]
    );
}

/// Every method named here is one of an API's own interface, once, and every choice one its argument may be.
#[test]
fn every_method_and_choice_named_here_is_one_of_the_interfaces() {
    let interfaces = Interfaces::of_every_api();
    let mut methods = BTreeMap::new();
    for alias in [
        "direct3d_common",
        "directx_graphics_infrastructure",
        "direct3d_11",
        "direct3d_12",
    ] {
        methods.append(&mut interfaces.allowed(alias));
    }
    let named: BTreeSet<String> = LEFT_OUT.iter().map(|(place, _)| key_of(place)).collect();
    assert_eq!(
        (
            named.len(),
            named
                .iter()
                .filter(|method| !methods.contains_key(*method))
                .collect::<Vec<_>>()
        ),
        (LEFT_OUT.len(), Vec::new())
    );
    let wrong: Vec<_> = NEVER_CROSSING
        .iter()
        .filter(|((place, part, choice), _)| {
            !methods.get(&key_of(place)).is_some_and(|allowed| {
                allowed
                    .choices
                    .contains(&((*part).to_string(), (*choice).to_string()))
            })
        })
        .collect();
    assert_eq!(wrong, Vec::<&(Choice<'_>, &str)>::new());
    assert!(named.contains(&key_of(CALLED_BY_THE_GLUE)));
}

/// What a public caller asks: an API's lists that hold nothing differ at each of its methods that is not left out.
#[test]
fn an_empty_list_differs_at_every_method() {
    // d3dcommon.h's four methods, two of which are left out.
    assert_eq!(
        differences("direct3d_common", &[], &[]),
        [
            "id3dblob::getbuffersize is not listed, and nothing says why",
            "id3ddestructionnotifier::unregisterdestructioncallback is not listed, and nothing says why"
        ]
    );
}

#[test]
fn an_arm_is_what_it_matches_and_what_it_notes() {
    let notes = "match &a { b::AnyRef::Texture1D(_) => b::names::TEXTURE_1D_KIND, b::AnyRef::Buffer(_) => {\n    b::names::DEVICE_KIND\n} b::AnyRef::Unknown(_) => FOREIGN, b::AnyRef::Unknown(_) => EMPTY, c::Err(_) => { self.calls += 1; } c::Err(_) => None, }\nmatch &p { b::P::Whole(member) => { chose(PLACE, \"p\", \"Text\"); } b::P::Whole(member) => format!(\"Whole({})\", 1), b::P::Text(member) => {\n chose(\n PLACE,\n \"p\",\n \"Text\",\n ); } }";
    assert_eq!(
        arms_noted(notes),
        [
            ("Texture1D", "TEXTURE_1D"),
            ("Buffer", "DEVICE"),
            ("Unknown", "FOREIGN"),
            ("Unknown", "EMPTY"),
            ("Whole", "Text"),
            ("Text", "Text")
        ]
    );
    assert_eq!(
        arms_misnamed(notes),
        (
            6,
            vec![
                ("Buffer", "DEVICE"),
                ("Unknown", "EMPTY"),
                ("Whole", "Text")
            ]
        )
    );
}
