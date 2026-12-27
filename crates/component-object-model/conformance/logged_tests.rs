//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of what a log leaves out, on implementations made up here.

use super::super::interfaces::interfaces_tests::typed;
use super::*;

/// Two of d3dcommon.h's methods, as a recorder writes them once rustfmt has set the text.
pub(crate) const RECORDED: &str = r#"
trait Recorded: direct3d_common::Direct3DCommon {
    fn record(call: String);
}
impl<A: Recorded> direct3d_common::Blob for RecordedBlob<A> {
    fn get_buffer_pointer(&self) -> u8 {
        <A as Recorded>::record_arguments(called(direct3d_common::names::GET_BUFFER_POINTER), &format!(" on {}", named(direct3d_common::names::BLOB_KIND, self.identity())));
    }
    fn get_buffer_size(&self) -> usize {
        <A as Recorded>::record_arguments(called(direct3d_common::names::GET_BUFFER_SIZE), &format!(" on {}", named(direct3d_common::names::BLOB_KIND, self.identity())));
    }
}

impl<A: Recorded> direct3d_common::DestructionNotifier
    for RecordedDestructionNotifier<A>
{
    fn register_destruction_callback(&self, callback_fn: usize) -> Result<u32, HResult> {
        Err(E_NOTIMPL)
    }
    fn unregister_destruction_callback(&self, callback_id: u32) -> Result<(), HResult> {
        <A as Recorded>::record(format!(
            "{}(callback_id={:?})",
            direct3d_common::names::UNREGISTER, callback_id
        ));
        <A as Recorded>::record_arguments(format!(
            "{}(callback_id={:?})",
            direct3d_common::names::UNREGISTER, callback_id
        ), &format!(" on {}", named(direct3d_common::names::DESTRUCTION_NOTIFIER_KIND, self.identity())));
        Ok(())
    }
}

impl Clone for Other {
    fn clone(&self) -> Other {
        Other
    }
}
"#;

const UNREGISTER: &str = "id3ddestructionnotifier::unregisterdestructioncallback";

#[test]
fn a_log_of_every_argument_leaves_nothing_out() {
    assert_eq!(unlogged("direct3d_common", RECORDED), Vec::<String>::new());
    assert_eq!(unused("direct3d_common", RECORDED), Vec::<String>::new());
}

#[test]
fn an_argument_logged_otherwise_is_told() {
    let otherwise = |from: &str, to: &str| unlogged("direct3d_common", &RECORDED.replace(from, to));
    let arguments = |to: &str| {
        otherwise(
            "UNREGISTER, callback_id\n        ), ",
            &format!("UNREGISTER, {to}\n        ), "),
        )
    };
    assert_eq!(
        arguments("0"),
        [format!(
            "{UNREGISTER} callback_id: 0 is what is logged for it"
        )]
    );
    assert_eq!(
        arguments("callback_id + 1"),
        [format!(
            "{UNREGISTER} callback_id: callback_id+1 is what is logged for it"
        )]
    );
    // The object called on is of the block's own kind, and is this one.
    let on =
        |kind: &str| format!("{UNREGISTER} {kind} is not logged with the object it is called on");
    assert_eq!(
        otherwise("DESTRUCTION_NOTIFIER_KIND", "BLOB_KIND"),
        [on("DestructionNotifier")]
    );
    assert_eq!(
        otherwise(
            "DESTRUCTION_NOTIFIER_KIND, self.identity()",
            "DESTRUCTION_NOTIFIER_KIND, other.identity()"
        ),
        [on("DestructionNotifier")]
    );
    let calls = RECORDED.replacen("callback_id={:?}", "callback_id", 1);
    assert_eq!(
        unlogged("direct3d_common", &calls),
        [format!(
            "{UNREGISTER} callback_id is not in the log of calls"
        )]
    );
    assert_eq!(
        unused("direct3d_common", &calls),
        [format!("{UNREGISTER} callback_id is not used")]
    );
}

#[test]
fn a_method_not_written_is_told() {
    let without = RECORDED.replace("fn get_buffer_size", "fn get_buffer_sizes");
    assert_eq!(
        unlogged("direct3d_common", &without),
        ["direct3d_common::Blob::get_buffer_size is not written"]
    );
}

#[test]
fn a_method_is_read_by_its_trait_and_its_name() {
    let methods = written(RECORDED);
    let named: Vec<(&str, &str)> = methods
        .iter()
        .map(|method| (method.of, method.name))
        .collect();
    let common = [
        ("direct3d_common::Blob", "get_buffer_pointer"),
        ("direct3d_common::Blob", "get_buffer_size"),
        (
            "direct3d_common::DestructionNotifier",
            "register_destruction_callback",
        ),
        (
            "direct3d_common::DestructionNotifier",
            "unregister_destruction_callback",
        ),
        ("Clone", "clone"),
    ];
    assert_eq!(named, common);
    assert_eq!(
        methods.iter().map(|method| method.kind).collect::<Vec<_>>(),
        [
            "Blob",
            "Blob",
            "DestructionNotifier",
            "DestructionNotifier",
            "Other"
        ]
    );
    assert_eq!(
        methods[2].body,
        "register_destruction_callback(&self,callback_fn:usize)->Result<u32,HResult>{Err(E_NOTIMPL)}"
    );
}

#[test]
fn a_bracket_is_closed_by_its_own() {
    assert_eq!(inside("f(g(a),(b))+h(c)", "f("), Some("g(a),(b)"));
    assert_eq!(inside("f(g(a)", "f("), None);
    assert_eq!(
        inside(r#"f(")\")",a)"#, "f("),
        Some(r#"")\")",a"#),
        "a bracket in a text closes nothing"
    );
    assert_eq!(inside("f(a)", "g("), None);
}

#[test]
fn a_list_is_split_only_outside_brackets_and_texts() {
    assert_eq!(
        split(r#""a,(b",c(d,e),[f,g],{h,i},j"#),
        [r#""a,(b""#, "c(d,e)", "[f,g]", "{h,i}", "j"]
    );
    assert_eq!(
        arguments("a,f(b,c),"),
        ["a", "f(b,c)"],
        "a last comma ends the last argument"
    );
}

/// Checks that the caller's bytes are lent whole or are none: no list and no answer holds them.
#[test]
fn bytes_lent_are_told_by_their_type() {
    let bytes = || Type::Named(HELD_BYTES.to_string(), Vec::new());
    let of = |name: &str| Type::Named(name.to_string(), vec![bytes()]);
    assert_eq!(
        [
            bytes(),
            of(OPTION),
            of("Result"),
            Type::List(Box::new(bytes()))
        ]
        .map(|ty| lent(&ty)),
        [Some(false), Some(true), None, None]
    );
}

#[test]
fn each_value_logged_is_the_parameters_its_name_stands_before() {
    let body = r#"record(called(P));record_arguments(format!("{}(a={:?},b=xx,c={:?})",P,a,named(K,c.identity())));"#;
    assert_eq!(
        logged(body, LOG_OF_ARGUMENTS),
        BTreeMap::from([("a", "a"), ("c", "named(K,c.identity())")])
    );
    assert_eq!(logged(body, LOG_OF_CALLS), BTreeMap::new());
}

#[test]
fn each_form_of_argument_is_shown_as_its_type_says() {
    let interfaces = Interfaces::of_every_api();
    let shown = |ty: &str| shown_whole(&interfaces, "a", &typed(ty));
    let whole = Some("a".to_string());
    assert_eq!(
        [
            "u32",
            "Option<&core::ffi::CStr>",
            "&[directx_graphics_infrastructure::structures::ModeDesc]",
            "component_object_model::structures::Foreign"
        ]
        .map(shown),
        [const { None::<String> }; 4].map(|_| whole.clone())
    );
    assert_eq!(
        shown("component_object_model::structures::HeldBytesMut<'_, impl VolatileBytesMut>"),
        Some("byte_count(&a)".to_string())
    );
    assert_eq!(
        shown(
            "Option<component_object_model::structures::HeldBytesMut<'_, impl VolatileBytesMut>>"
        ),
        Some("a.as_ref().map(|held|byte_count(held))".to_string())
    );
    let objects = [
        "&<Self::Api as Direct3D12>::Resource",
        "Option<UnknownRef<'_, Self::Api>>",
        "&[Option<&<Self::Api as Direct3D12>::Resource>]",
        "&[structures::ResourceBarrier<'_, Self::Api>]",
        "GpuAddress<'_, Self::Api>",
    ];
    assert_eq!(objects.map(shown), [const { None::<String> }; 5]);
}

#[test]
fn an_object_is_named_by_its_identity_alone() {
    assert!(names_its_objects(
        "a.iter().map(|object|named(K,object.identity()))",
        "a"
    ));
    assert!(
        !names_its_objects("b.iter().map(|object|named(K,object.identity()))", "a"),
        "another parameter"
    );
    assert!(!names_its_objects("a.len()", "a"), "no object named");
    assert!(
        !names_its_objects("(named(K,a.identity()),named(K,5))", "a"),
        "an object named otherwise"
    );
}

#[test]
fn bytes_lent_and_not_used_are_told() {
    let method = |parameter: &str, body: &str| {
        format!(
            "\nimpl<A: Hostile> direct3d_11::DeviceContext for HostileDeviceContext<A> {{\n    fn get_data(&self, {parameter}) {{\n        {body}\n    }}\n}}\n"
        )
    };
    let told = |body: &str| {
        unused("direct3d_11", &method("data: D", body))
            .into_iter()
            .filter(|told| !told.ends_with("is not written"))
            .collect::<Vec<_>>()
    };
    let used = "record(format!(\"{}(get_data_flags={:?})\", P, get_data_flags)); if let Some(bytes) = data { touch(bytes); }";
    assert_eq!(told(used), Vec::<String>::new());
    assert_eq!(
        told(&used.replace("touch(bytes)", "drop(bytes)")),
        ["id3d11devicecontext::getdata data is not used"]
    );
    assert_eq!(
        told(&used.replace(" = data", " = other")),
        ["id3d11devicecontext::getdata data is not used"]
    );
}

#[test]
fn a_field_shown_by_another_is_told() {
    let told =
        |expression: &str| fields_misnamed(&expression.split_whitespace().collect::<String>());
    let text = "format!(\"Desc {{ root: {}, mask: {:?}, node: {:?} }}\", desc.root.as_ref().map_or_else(|| \"none\".to_string(), |object| named(K, object.identity())), desc.mask, desc.node)";
    assert_eq!(told(text), Vec::<String>::new());
    assert_eq!(
        told(&text.replace("desc.mask, desc.node", "desc.node, desc.node")),
        ["mask: desc.node"]
    );
    assert_eq!(
        told(&text.replace("desc.mask, desc.node", "desc.node, desc.mask")),
        ["mask: desc.node", "node: desc.mask"]
    );
    assert_eq!(told(&text.replace("desc.root.", "desc.other.")).len(), 1);
    let made = "views.iter().map(|value| format!(\"{:?}\", a::View { at: format!(\"{} at byte {}\", named(K, value.at.resource.identity()), value.at.offset), size: value.size })).collect::<Vec<_>>()";
    assert_eq!(told(made), Vec::<String>::new());
    assert_eq!(
        told(&made.replace("size: value.size", "size: value.stride")),
        ["size: value.stride"]
    );
    assert_eq!(
        told(&made.replace("named(K, value.at.", "named(K, value.end.")).len(),
        1
    );
    let member = "format!(\"Barrier {{ flags: {:?}, of: {} }}\", object.flags, match &object.of { a::Of::Uav(member) => format!(\"Uav(Uav {{ resource: {} }})\", member.resource.as_ref()) })";
    assert_eq!(told(member), Vec::<String>::new());
    assert_eq!(
        told(&member.replace("member.resource", "member.before")),
        ["resource: member.before.as_ref()"]
    );
    assert_eq!(told("named(K, a.identity())"), Vec::<String>::new());
}

#[test]
fn an_address_or_a_descriptor_shown_by_another_is_told() {
    let told =
        |expression: &str| places_misnamed(&expression.split_whitespace().collect::<String>());
    let address = "format!(\"{} at byte {}\", named(K, a.resource.identity()), a.offset)";
    let descriptor = "list.iter().map(|object| format!(\"{} at {}\", named(K, object.heap.identity()), object.index)).collect::<Vec<_>>()";
    assert_eq!(
        [told(address), told(descriptor)],
        [Vec::<String>::new(), Vec::new()]
    );
    assert_eq!(
        told(&address.replace("a.offset", "b.offset")),
        ["named(K,a.resource.identity()),b.offset"]
    );
    assert_eq!(told(&address.replace("a.resource", "b.resource")).len(), 1);
    assert_eq!(told(&address.replace("a.offset", "16")).len(), 1);
    assert_eq!(
        told(&descriptor.replace("object.index", "1")),
        ["named(K,object.heap.identity()),1"]
    );
    assert_eq!(
        told(&descriptor.replace("named(K, object.heap.identity())", "0")).len(),
        1
    );
}
