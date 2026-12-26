//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of the reader of the interfaces, on declarations made up here.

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

pub fn made_up() -> Interfaces {
    Interfaces::read([
        ("direct3d_12", MADE_UP),
        (
            "component_object_model",
            "pub struct Foreign { identity: usize, object: std::sync::Arc<dyn core::any::Any + Send> }",
        ),
    ])
}

pub fn named(name: &str) -> Type {
    Type::Named(name.to_string(), Vec::new())
}

/// Reads `text` as a type of the made-up API.
pub fn typed(text: &str) -> Type {
    Reader::new("direct3d_12", text).read_type()
}

/// Reads `text`, a file of the crate `alias` names, into `interfaces` too.
pub fn read_more(interfaces: &mut Interfaces, alias: &str, text: &str) {
    Reader::new(alias, text).read_into(interfaces);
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
        typed("Held<'_, u32>"),
        Type::Named("direct3d_12::Held".to_string(), vec![named("u32")]),
        "a lifetime and the comma after it are no type"
    );
    assert_eq!(
        typed("(u32, Vec<bool>,)"),
        Type::Tuple(vec![
            named("u32"),
            Type::Named("Vec".to_string(), vec![named("bool")])
        ])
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
    assert_eq!(
        shape("direct3d_12::Level"),
        Some(Shape::Number("i32".to_string()))
    );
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
    let kinds = |kinds: &[(&str, &[&str])]| {
        kinds
            .iter()
            .map(|(kind, bounds)| {
                (
                    kind.to_string(),
                    bounds.iter().map(|bound| bound.to_string()).collect(),
                )
            })
            .collect::<Vec<(String, Vec<String>)>>()
    };
    assert_eq!(
        library.kinds,
        kinds(&[
            ("Device", &["direct3d_12::Device1", "direct3d_common::Blob"]),
            ("Mapped", &["Debug"])
        ])
    );
    let [create] = library.methods.as_slice() else {
        panic!("one method, not {}", library.methods.len())
    };
    assert_eq!(
        (create.name.as_str(), create.parameters.len()),
        ("create_device", 2)
    );
    assert_eq!(
        create.answer,
        Type::Named(
            "Result".to_string(),
            vec![
                Type::Array(Box::new(named("u32"))),
                named("direct3d_12::HResult")
            ]
        )
    );
    let device = &read.traits["direct3d_12::Device"];
    assert_eq!(
        (device.bases.len(), device.kinds.len(), device.methods.len()),
        (0, 0, 2),
        "its own Api is no kind of object"
    );
    assert_eq!(
        device.methods[0].answer,
        Type::Tuple(Vec::new()),
        "a method that answers nothing"
    );
    assert_eq!(
        read.traits["direct3d_12::Device1"].bases,
        ["direct3d_12::Device"]
    );
}

#[test]
fn numbers_of_as_many_bits_are_one_type_in_c() {
    let read = Interfaces::read([(
        "a",
        "pub struct Level(pub i32); pub struct Flags(pub u32); pub struct Handle(pub usize); pub struct Pair { pub x: u32 }",
    )]);
    assert_eq!(
        ["a::Level", "a::Flags", "u32", "i32", "bool"].map(|name| read.passed_as(name)),
        ["32 bits"; 5]
    );
    assert_eq!(
        ["a::Handle", "u64", "i64", "usize", "isize"].map(|name| read.passed_as(name)),
        ["64 bits"; 5]
    );
    assert_eq!(
        ["u8", "i8", "u16", "i16"].map(|name| read.passed_as(name)),
        ["8 bits", "8 bits", "16 bits", "16 bits"]
    );
    let as_named = ["f32", "f64", "CStr", "a::Pair", "a::Absent"];
    assert_eq!(as_named.map(|name| read.passed_as(name)), as_named);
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
        interface_of("direct3d_11::DeviceContextState"),
        "ID3DDeviceContextState"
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

#[test]
fn a_trait_is_followed_to_all_it_extends() {
    let mut read = made_up();
    read_more(
        &mut read,
        "direct3d_common",
        "pub trait Blob: Base + Sized {} pub trait Base: direct3d_12::Device {}",
    );
    let names: Vec<&str> = read
        .extended(["direct3d_common::Blob", "direct3d_12::Device1", "Debug"])
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        names,
        [
            "direct3d_12::Device",
            "direct3d_12::Device1",
            "direct3d_common::Base",
            "direct3d_common::Blob"
        ]
    );
    assert_eq!(
        read.library("direct3d_12").map(|(name, _)| name),
        Some("direct3d_12::Library")
    );
    assert_eq!(
        read.library("direct3d_common"),
        None,
        "no trait of it declares a kind"
    );
}

#[test]
#[should_panic(expected = "a declaration of direct3d_12 never ends")]
fn a_declaration_that_never_ends_fails() {
    Reader::new("direct3d_12", "pub struct Pair { pub x: u32,")
        .read_into(&mut Interfaces::default());
}
