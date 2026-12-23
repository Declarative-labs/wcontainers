//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of the reference the hostile crates' lists are held to, on declarations made up here and on known methods.

use super::*;

/// The declarations of a made-up API, of each form a declaration takes.
const MADE_UP: &str = r#"
//! A file; its text is no `struct Comment { x: u32 }`.
use other::structures::HResult;
pub mod structures;
#[allow(lint::name, reason = "a } brace and // a mark")]
pub trait Library: Sized + direct3d_common::Direct3DCommon {
    type Device: Device1<Api = Self> + direct3d_common::Blob;
    type Mapped: core::fmt::Debug + 'static;
    /// Makes one.
    #[allow(clippy::too_many_arguments, reason = "one to one")]
    fn create_device(&self, adapter: Option<&<Self as direct3d_common::Direct3DCommon>::Blob>, level: enumerations::Level) -> Result<[u32; 2], HResult>;
}
pub trait Device {
    type Api: Library;
    fn draw(&self, count: u32);
    fn reset(&self);
}
pub trait Device1: Device {
    fn draw_1(&self, names: &[Option<std::ffi::CString>], held: component_object_model::structures::HeldBytesMut<
        '_,
        impl wcontainers_volatile_bytes::VolatileBytesMut,
    >,
    ) -> Result<(), HResult>;
}
pub trait Unanswered { fn wait(&self, scale: f32); }
impl<'a> Device for &'a Pair { fn draw(&self, count: u32) { let _ = Pair { x: 1 << count, y: count < 1 }; } }
#[derive(Clone, Copy)]
pub struct Level(pub i32);
pub const LEVEL_ONE: Level = Level(1);
pub struct Pair { #[cfg(all())] pub x: u32, pub y: bool, }
fn hides() { if true { return; } struct Hidden { x: u32 } }
pub struct View<Address> { pub at: Address, pub pair: crate::structures::Pair }
pub struct Odd<Address> { pub at: Absent, pub address: Address }
pub enum AnyRef<'a, A: Library> { Device(&'a <A as Library>::Device), Unknown(&'a component_object_model::structures::Foreign) }
pub enum Picked<'a, A: Library> {
    /// `Type` 0.
    Whole(crate::structures::Pair),
    Text(std::ffi::CString),
}
"#;

fn made_up() -> Interfaces {
    Interfaces::read([
        ("direct3d_12", MADE_UP),
        (
            "component_object_model",
            "pub struct Foreign { identity: usize, object: std::sync::Arc<dyn core::any::Any + Send> }",
        ),
    ])
}

fn named(name: &str) -> Type {
    Type::Named(name.to_string(), Vec::new())
}

/// Reads `text` as a type of the made-up API.
fn typed(text: &str) -> Type {
    Reader::new("direct3d_12", text).read_type()
}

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
fn text_is_words_and_marks_without_comments_texts_and_lifetimes() {
    assert_eq!(
        words("a::b<'_, &'a [u8; 4]> -> \"text // no\" /// c\n// d\n'static e_1"),
        [
            "a", "::", "b", "<", ",", "&", "[", "u8", ";", "4", "]", ">", "->", "e_1"
        ]
    );
}

#[test]
fn a_type_is_read_without_its_references() {
    let list = |element: Type| Type::List(Box::new(element));
    assert_eq!(
        typed("&'a mut structures::Pair"),
        named("direct3d_12::Pair")
    );
    assert_eq!(typed("crate::structures::Pair"), named("direct3d_12::Pair"));
    assert_eq!(
        typed("direct3d_11::structures::Pair"),
        named("direct3d_11::Pair")
    );
    assert_eq!(
        typed("&[Option<&core::ffi::CStr>]"),
        list(Type::Named("Option".to_string(), vec![named("CStr")]))
    );
    assert_eq!(
        typed("&[f32; crate::constants::FOUR]"),
        Type::Array(Box::new(named("f32")))
    );
    assert_eq!(
        typed("&<<Self as Object>::Api as Direct3D12>::Buffer"),
        Type::Object("direct3d_12::Buffer".to_string())
    );
    assert_eq!(
        typed("&'a <A as direct3d_11::Direct3D11>::Buffer"),
        Type::Object("direct3d_11::Buffer".to_string())
    );
}

#[test]
fn each_declaration_is_read_as_what_it_is() {
    let read = made_up();
    let shape = |name: &str| read.shapes.get(name).cloned();
    assert_eq!(
        read.shapes.keys().collect::<Vec<_>>(),
        [
            "component_object_model::Foreign",
            "direct3d_12::AnyRef",
            "direct3d_12::Level",
            "direct3d_12::Odd",
            "direct3d_12::Pair",
            "direct3d_12::Picked",
            "direct3d_12::View"
        ]
    );
    assert_eq!(shape("direct3d_12::Level"), Some(Shape::Number));
    assert_eq!(
        shape("direct3d_12::Pair"),
        Some(Shape::Fields(vec![
            ("x".to_string(), named("u32")),
            ("y".to_string(), named("bool"))
        ]))
    );
    assert_eq!(
        shape("direct3d_12::Picked"),
        Some(Shape::Members(vec![
            ("Whole".to_string(), named("direct3d_12::Pair")),
            ("Text".to_string(), named("CString"))
        ]))
    );
    let library = &read.traits["direct3d_12::Library"];
    assert_eq!(
        library.answered,
        ["direct3d_12::Device1", "direct3d_common::Blob", "Debug"]
    );
    assert_eq!(
        library
            .methods
            .iter()
            .map(|(name, parameters)| (name.as_str(), parameters.len()))
            .collect::<Vec<_>>(),
        [("create_device", 2)]
    );
    let device = &read.traits["direct3d_12::Device"];
    assert_eq!(
        (
            device.bases.len(),
            device.answered.len(),
            device.methods.len()
        ),
        (0, 0, 2),
        "its own Api is no kind of object"
    );
    assert_eq!(
        read.traits["direct3d_12::Device1"].bases,
        ["direct3d_12::Device"]
    );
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
    Reader::new("direct3d_common", "pub trait Blob: Base { fn size(&self); } pub trait Base { fn base(&self); } pub trait Other { fn other(&self); } pub trait Direct3DCommon { type Blob: Blob; fn common(&self); }").read_into(&mut read);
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

#[test]
fn a_place_and_a_trait_s_method_share_their_key() {
    assert_eq!(
        key_of("ID3D11DeviceContext::IASetVertexBuffers"),
        key(
            &interface_of("direct3d_11::DeviceContext"),
            "ia_set_vertex_buffers"
        )
    );
    assert_eq!(
        key_of("IDXGraphicsAnalysis::BeginCapture"),
        key(
            &interface_of("directx_graphics_infrastructure::GraphicsAnalysis"),
            "begin_capture"
        )
    );
    assert_eq!(
        key_of("ID3DUserDefinedAnnotation::GetStatus"),
        key(
            &interface_of("direct3d_11::UserDefinedAnnotation"),
            "get_status"
        )
    );
    assert_eq!(
        [
            export_key("direct3d_11", "create_device"),
            export_key("direct3d_12", "create_device")
        ],
        ["D3D11CreateDevice", "D3D12CreateDevice"].map(key_of)
    );
    assert_eq!(export_key("direct3d_11", "made_up"), "direct3d_11::made_up");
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
    Reader::new(
        "direct3d_12",
        "pub trait Device { fn draw(&self, count: Missing); }",
    )
    .read_into(&mut read);
    assert_eq!(
        differences_from(
            &read.allowed("direct3d_12"),
            &[],
            &[("ID3D12Device::Draw", "", "called")],
            &[]
        ),
        ["id3d12device::draw count: direct3d_12::Missing is of no form known here"]
    );
}

/// A choice said here never to cross is looked for in the crate whose API has the method, and in no other.
#[test]
fn a_choice_that_never_crosses_is_held_to_its_own_api() {
    let mut read = Interfaces::default();
    Reader::new(
        "direct3d_11",
        "pub trait DeviceContext { fn map(&self, map_type: i32); }",
    )
    .read_into(&mut read);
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
    let interfaces = Interfaces::read(
        SOURCES
            .iter()
            .flat_map(|(alias, texts)| texts.iter().map(move |text| (*alias, *text))),
    );
    let mut methods = BTreeMap::new();
    for (alias, _) in INTERFACE_PREFIXES {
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
    let notes = "match &a { b::AnyRef::Texture1D(_) => b::names::TEXTURE_1D_KIND, b::AnyRef::Buffer(_) => {\n    b::names::DEVICE_KIND\n} b::AnyRef::Unknown(_) => FOREIGN, c::Err(_) => { self.calls += 1; } c::Err(_) => None, }\nmatch &p { b::P::Whole(member) => { chose(PLACE, \"p\", \"Text\"); } b::P::Whole(member) => format!(\"Whole({})\", 1), b::P::Text(member) => {\n chose(\n PLACE,\n \"p\",\n \"Text\",\n ); } }";
    assert_eq!(
        arms_noted(notes),
        [
            ("Texture1D", "TEXTURE_1D"),
            ("Buffer", "DEVICE"),
            ("Unknown", "FOREIGN"),
            ("Whole", "Text"),
            ("Text", "Text")
        ]
    );
    assert_eq!(
        arms_misnamed(notes),
        (5, vec![("Buffer", "DEVICE"), ("Whole", "Text")])
    );
}

#[test]
#[should_panic(expected = "a declaration of direct3d_12 never ends")]
fn a_declaration_that_never_ends_fails() {
    Reader::new("direct3d_12", "pub struct Pair { pub x: u32,")
        .read_into(&mut Interfaces::default());
}
