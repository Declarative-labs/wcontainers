//! The served form of one API's traits: `implementation/served`.
//!
//! An implementation of our own (a `translated` front) serves the API by implementing one trait, `Serve`: a type per
//! object kind (`Infallible` for a kind it never makes), and one function per method of every kind and export, each of
//! which it may leave out. A function left out refuses as the API lets a method refuse (src/glue_served.rs `refusal`):
//! E_NOTIMPL, no result, no object, or a value that holds nothing. `Served<S>` and one wrapper per kind implement every
//! trait of the API (and of the APIs it extends) by calling those functions, so that an implementation writes only what
//! it serves.

use std::fmt::Write as _;
use std::path::Path;

use super::Writer;
use crate::api::Exception;
use crate::emit::{HEADER, Key, alias, package};
use crate::metadata::Method;
use crate::names::{NAME_LIST_SEPARATOR, PATH_SEPARATOR};
use crate::rust_types::{self, API_ITSELF, API_OF_AN_OBJECT};
use crate::tree::{IMPLEMENTATIONS_FOLDER, MANIFEST_FILE};

/// The served crate's library and its folder, and what its package's name adds to the API's.
const SERVED_FILE: &str = "served.rs";
const SERVED_FOLDER: &str = "served";
/// What a wrapper's name starts with, before its kind's.
const SERVED_PREFIX: &str = "Served";
/// The name each top-level trait gives the type of the memory a Map lends.
const MAPPED: &str = "Mapped";
/// The API value where a trait of an object, or a top-level trait itself, names it.
/// The implementation, or its object, that a wrapper holds.
const WRAPPED: &str = "&self.0";
/// What a function left out answers where the method has a status.
const NOT_IMPLEMENTED: &str = "Err(E_NOTIMPL)";
/// The start of every served crate, after its doc comment.
const SERVED_HEAD: &str = "#![allow(unused_variables, clippy::too_many_arguments, clippy::let_unit_value, clippy::unit_arg, reason = \"generated: every method has the same shape\")]\n\nuse core::hash::{Hash, Hasher};\n\nuse wcontainers_component_object_model::constants::E_NOTIMPL;\n";
/// The end of every served crate's manifest.
const SERVED_MANIFEST_END: &str = "wcontainers-volatile-bytes = { path = \"../../../volatile-bytes\" }\n\n[lints]\nworkspace = true\n";

/// The stand-in for the API value in a signature written for `Serve`, replaced once the signature is written.
const SERVED_API: &str = "SERVED_API";

/// The served crate's base, the same in every served crate.
///
/// (A kind an implementation never makes is `core::convert::Infallible`, of which no value exists, so no method of it is
/// ever called.)
const SERVED_BASE: &str = r#"
/// The API value of an implementation `S`: every trait of the API, each method calling `S`'s function for it.
pub struct Served<S>(pub S);
"#;

/// Returns a kind's name in the served crate, another API's prefixed with its top-level trait's name.
///
/// (Two APIs may name a kind alike: DXGI's `Device` and Direct3D 11's.)
fn kind_prefix(writer: &Writer<'_, '_>, kind: usize, api: usize) -> String {
    let k = &writer.g.kinds[kind];
    if k.api == api { k.name.clone() } else { format!("{}{}", writer.g.apis[k.api].top_trait.unwrap_or_default(), k.name) }
}

/// Returns the name of the type for the memory a Map lends, of API `of` in the served crate of API `api`.
fn mapped_name(writer: &Writer<'_, '_>, of: usize, api: usize) -> String {
    if of == api { MAPPED.to_string() } else { format!("{}{MAPPED}", writer.g.apis[of].top_trait.unwrap_or_default()) }
}

/// Returns whether API `api` lends memory for a Map, so that its top-level trait names a `Mapped` type.
fn lends(writer: &Writer<'_, '_>, api: usize) -> bool {
    writer.g.apis[api].exceptions.iter().any(|exception| matches!(exception, Exception::Lent { .. } | Exception::Mapped { .. }))
}

/// Returns what a function left out answers.
///
/// It is E_NOTIMPL for a method with a status, nothing for one without a result, or a value that holds nothing
/// (`nothing`); none for a type of which no such value can be made, which fails the generator rather than write a panic.
fn refusal(writer: &Writer<'_, '_>, result: &str) -> Option<String> {
    if result.starts_with(rust_types::RESULT_START) {
        Some(NOT_IMPLEMENTED.to_string())
    } else if result == rust_types::UNIT {
        Some(String::new())
    } else {
        nothing(writer, result)
    }
}

/// Returns a value of `ty` that holds nothing, written with no literal.
///
/// It is no object, an empty list, and every number, flag and enumeration its type's default (a structure's or C union's
/// every field so, a union's members all reading the same zero bytes).
fn nothing(writer: &Writer<'_, '_>, ty: &str) -> Option<String> {
    rust_types::holding_nothing(ty, &|ty| nothing_of_one(writer, ty))
}

/// Returns `nothing`'s value of a type that is no list, optional value, tuple or fixed array.
fn nothing_of_one(writer: &Writer<'_, '_>, ty: &str) -> Option<String> {
    if writer.struct_values.borrow().get(ty).is_some_and(|value| value == rust_types::DEFAULT_VALUE) {
        return Some(rust_types::DEFAULT_VALUE.to_string());
    }
    let members = writer.shapes.borrow().members_of(ty);
    if let Some(members) = members {
        let parts: Option<Vec<String>> = members.iter().map(|(name, field)| nothing(writer, field).map(|value| format!("{name}: {value}"))).collect();
        return parts.map(|parts| format!("{ty} {{ {} }}", parts.join(NAME_LIST_SEPARATOR)));
    }
    if ty.contains(rust_types::STRUCTURES_MODULE) {
        return writer.made_value(ty);
    }
    Some(rust_types::DEFAULT_VALUE.to_string())
}

/// One method to serve.
///
/// It is its trait's method name, its inputs and result as the trait writes them (`Self::Api`), and as `Serve` writes
/// them (`SERVED_API`).
struct ServedMethod {
    rust_name: String,
    inputs: Vec<(String, String)>,
    result: String,
    serve_inputs: Vec<(String, String)>,
    serve_result: String,
    place: String,
}

impl Writer<'_, '_> {
    /// Returns the APIs a served crate of API `api` implements: its own, then each it extends.
    ///
    /// Each is named once, and never its own: `supertraits_of` refuses both.
    fn served_apis(&self, api: usize) -> Vec<usize> {
        let mut apis = vec![api];
        apis.extend(&self.g.supertraits[api]);
        apis
    }

    /// Returns the traits a kind's object implements, each with the API whose trait it is.
    ///
    /// They are the chains of its newest interfaces, then those of the faces it answers.
    fn served_traits(&self, kind: usize) -> Vec<(Key, usize)> {
        let g = self.g;
        let k = &g.kinds[kind];
        let mut traits: Vec<(Key, usize)> = g.kind_traits(k).into_iter().map(|base| (base, k.api)).collect();
        let faces = g.face_keys(k);
        for face in &faces {
            let face_api = g.interface_api[face];
            for interface_key in self.chain(face) {
                if !traits.iter().any(|(key, _)| *key == interface_key) {
                    traits.push((interface_key, face_api));
                }
            }
        }
        traits
    }

    /// Returns the methods of one trait a kind implements, each with both signatures.
    fn served_methods(&self, interface_key: &Key, trait_api: usize) -> Vec<ServedMethod> {
        let mut methods = Vec::new();
        for slot in self.slots(interface_key).iter().filter(|slot| self.own_method(slot, interface_key)) {
            let place = format!("{}{PATH_SEPARATOR}{}", interface_key.1, slot.method.name);
            methods.push(self.served_method(slot.method, &Self::method_name(slot.method), trait_api, API_OF_AN_OBJECT, place));
        }
        methods
    }

    /// Returns both signatures of one method or export of API `api`, whose trait names the API value `api_type`.
    fn served_method(&self, method: &Method, rust_name: &str, api: usize, api_type: &str, place: String) -> ServedMethod {
        let (inputs, result) = self.trait_signature(method, api, api_type, &place);
        let (serve_inputs, serve_result) = self.trait_signature(method, api, SERVED_API, &place);
        ServedMethod { rust_name: rust_name.to_string(), inputs, result, serve_inputs, serve_result, place }
    }

    /// Returns a type as written for `Serve`.
    ///
    /// Each kind of the API value is named by its wrapper, the memory a Map lends by `Serve`'s type, and the API value as
    /// `Served<Self>`.
    fn serve_type(&self, ty: &str, api: usize) -> String {
        let g = self.g;
        // Each name a top-level trait gives a type, by the path it is written through: the type `Serve` writes for it.
        let mut named: Vec<(String, String)> = Vec::new();
        for &of in &self.served_apis(api) {
            let top = format!("<{SERVED_API} as {}::{}>::", alias(g.apis[of]), g.apis[of].top_trait.unwrap_or_default());
            for kind in (0..g.kinds.len()).filter(|&kind| g.kinds[kind].api == of) {
                named.push((format!("{top}{}", g.kinds[kind].name), format!("{SERVED_PREFIX}{}<Self>", kind_prefix(self, kind, api))));
            }
            for (name, kind) in self.bound_names(of, api) {
                named.push((format!("{top}{name}"), format!("{SERVED_PREFIX}{}<Self>", kind_prefix(self, kind, api))));
            }
            named.push((format!("{top}{MAPPED}"), format!("Self::{}", mapped_name(self, of, api))));
        }
        // Each path is replaced only where the name ends there (`Device` is not the start of `DeviceContext`).
        let mut out = String::new();
        let mut rest = ty;
        'scan: while !rest.is_empty() {
            for (path, written) in &named {
                if let Some(after) = rest.strip_prefix(path.as_str())
                    && !after.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
                {
                    out.push_str(written);
                    rest = after;
                    continue 'scan;
                }
            }
            let mut chars = rest.chars();
            if let Some(c) = chars.next() {
                out.push(c);
            }
            rest = chars.as_str();
        }
        out.replace(SERVED_API, "Served<Self>")
    }

    /// Returns the names API `of`'s top-level trait binds to a kind in the served crate of API `api`, each with its kind.
    ///
    /// They are the API's own bound objects, or (an API it extends) the names `api` binds in it, as the recorder binds
    /// them.
    fn bound_names(&self, of: usize, api: usize) -> Vec<(&'static str, usize)> {
        let g = self.g;
        let kind_named = |kind: &str| g.interface_api.keys().find(|k| k.1 == kind).and_then(|k| g.kind_of.get(k)).copied();
        g.apis[api]
            .exceptions
            .iter()
            .filter_map(|exception| match exception {
                Exception::BoundObject { name, kind, .. } if of == api => kind_named(kind).map(|kind| (*name, kind)),
                Exception::Binds { api: bound, name, kind } if of != api && *bound == g.apis[of].folder => kind_named(kind).map(|kind| (*name, kind)),
                _ => None,
            })
            .collect()
    }

    /// Returns the text of API `api`'s served crate.
    pub(super) fn served(&self, api: usize) -> String {
        let g = self.g;
        let spec = g.apis[api];
        let apis = self.served_apis(api);
        let kinds: Vec<usize> = apis.iter().flat_map(|&of| (0..g.kinds.len()).filter(move |&kind| g.kinds[kind].api == of)).collect();
        let mut text = String::new();
        let _ = writeln!(text, "//! {HEADER}\n//!\n//! The served form of {}'s traits: an implementation implements `Serve`, a type per object kind", spec.folder);
        let _ = writeln!(text, "//! (`core::convert::Infallible` for a kind it never makes) and a function per method it serves; `Served<S>` implements");
        let _ = writeln!(text, "//! every trait of the API by calling");
        let _ = writeln!(text, "//! them. A function left out refuses: E_NOTIMPL, no result, no object, or a value that holds nothing.\n");
        text.push_str(SERVED_HEAD);
        text.push_str(SERVED_BASE);
        let mut serve_types = String::new();
        let mut serve_functions = String::new();
        let mut wrappers = String::new();
        for &kind in &kinds {
            let prefix = kind_prefix(self, kind, api);
            let wrapper = format!("{SERVED_PREFIX}{prefix}");
            let _ = writeln!(serve_types, "    /// The object of the kind `{}` (`Infallible` if none is made).\n    type {prefix}: Clone + Eq + Hash + Send + Sync + 'static;", g.kinds[kind].name);
            let _ = writeln!(wrappers, "\n/// An object of the kind `{}`, as the implementation made it.\npub struct {wrapper}<S: Serve>(pub S::{prefix});\n", g.kinds[kind].name);
            let _ = writeln!(wrappers, "impl<S: Serve> Clone for {wrapper}<S> {{\n    fn clone(&self) -> {wrapper}<S> {{\n        {wrapper}(self.0.clone())\n    }}\n}}\n");
            let _ = writeln!(wrappers, "impl<S: Serve> PartialEq for {wrapper}<S> {{\n    fn eq(&self, other: &{wrapper}<S>) -> bool {{\n        self.0 == other.0\n    }}\n}}\n\nimpl<S: Serve> Eq for {wrapper}<S> {{}}\n");
            let _ = writeln!(wrappers, "impl<S: Serve> Hash for {wrapper}<S> {{\n    fn hash<H: Hasher>(&self, state: &mut H) {{\n        self.0.hash(state);\n    }}\n}}\n");
            for (interface_key, trait_api) in self.served_traits(kind) {
                let root_has_api = !g.apiless.borrow().contains(&g.chain_root(&interface_key));
                let is_root = g.chain_root(&interface_key) == interface_key;
                let _ = writeln!(wrappers, "impl<S: Serve> {} for {wrapper}<S> {{", self.trait_path(&interface_key));
                if is_root && root_has_api {
                    let _ = writeln!(wrappers, "    type Api = Served<S>;\n");
                }
                let trait_part = if trait_api == g.kinds[kind].api { super::snake(&g.trait_names[&interface_key]) } else { format!("{}_{}", alias(g.apis[trait_api]), super::snake(&g.trait_names[&interface_key])) };
                for method in self.served_methods(&interface_key, trait_api) {
                    let function = format!("{}_{trait_part}_{}", super::snake(&prefix), method.rust_name);
                    self.served_function(&mut wrappers, &mut serve_functions, &method, &function, &format!("object: &Self::{prefix}"), WRAPPED, api);
                }
                let _ = writeln!(wrappers, "}}\n");
            }
        }
        for &of in &apis {
            if lends(self, of) {
                let _ = writeln!(serve_types, "    /// Memory a Map of `{}` lends until its Unmap.\n    type {}: wcontainers_volatile_bytes::VolatileBytesMut + Send + Sync + 'static;", g.apis[of].folder, mapped_name(self, of, api));
            }
        }
        // The API value: the library's exports, and those of the APIs it extends.
        let mut tops = String::new();
        for &of in &apis {
            let Some(top_name) = g.apis[of].top_trait else { continue };
            let top = format!("{}{PATH_SEPARATOR}{top_name}", alias(g.apis[of]));
            let mut bindings: Vec<String> = (0..g.kinds.len()).filter(|&kind| g.kinds[kind].api == of).map(|kind| format!("    type {} = Served{}<S>;", g.kinds[kind].name, kind_prefix(self, kind, api))).collect();
            for (name, kind) in self.bound_names(of, api) {
                if kinds.contains(&kind) {
                    bindings.push(format!("    type {name} = Served{}<S>;", kind_prefix(self, kind, api)));
                }
            }
            if lends(self, of) {
                bindings.push(format!("    type {MAPPED} = S::{};", mapped_name(self, of, api)));
            }
            let _ = writeln!(tops, "impl<S: Serve> {top} for Served<S> {{\n{}\n", bindings.join("\n"));
            let of_spec = g.apis[of];
            for function in self.exported(of) {
                let stripped = crate::names::strip_first(&function.name, of_spec.function_prefixes);
                let rust_name = crate::names::escaped(super::snake(stripped));
                let method = self.served_method(function, &rust_name, of, API_ITSELF, function.name.clone());
                let serve_name = format!("{}_{}", super::snake(top_name), rust_name);
                self.served_function(&mut tops, &mut serve_functions, &method, &serve_name, rust_types::RECEIVER, WRAPPED, api);
            }
            let _ = writeln!(tops, "}}\n");
        }
        let _ = writeln!(text, "\n/// What an implementation serves: a type per object kind, a function per method it serves (each one left out\n/// refuses).\npub trait Serve: Sized + Send + Sync + 'static {{\n{serve_types}\n{serve_functions}}}");
        text.push_str(&wrappers);
        text.push_str(&tops);
        text
    }

    /// Writes one method of a trait impl, calling `Serve`'s function `function`, and that function with its refusal.
    #[allow(clippy::too_many_arguments, reason = "the method's own parts")]
    fn served_function(&self, impl_text: &mut String, serve_text: &mut String, method: &ServedMethod, function: &str, receiver: &str, target: &str, api: usize) {
        let parameters: String = method.inputs.iter().map(|(name, ty)| format!(", {name}: {ty}")).collect();
        let returns = if method.result == rust_types::UNIT { String::new() } else { format!(" -> {}", method.result) };
        let arguments: String = method.inputs.iter().map(|(name, _)| format!(", {name}")).collect();
        let _ = writeln!(impl_text, "    fn {}(&self{parameters}){returns} {{\n        S::{function}({target}{arguments})\n    }}", method.rust_name);
        let serve_parameters: String = method.serve_inputs.iter().map(|(name, ty)| format!(", {name}: {}", self.serve_type(ty, api))).collect();
        let serve_result = self.serve_type(&method.serve_result, api);
        let serve_returns = if serve_result == rust_types::UNIT { String::new() } else { format!(" -> {serve_result}") };
        let Some(body) = refusal(self, &method.serve_result) else {
            self.failures.borrow_mut().push(format!("PANIC BODY served {}: no refusal of {}", method.place, method.serve_result));
            return;
        };
        let _ = writeln!(serve_text, "    /// `{}`: left out, it refuses.\n    fn {function}({receiver}{serve_parameters}){serve_returns} {{\n        {body}\n    }}", method.place);
    }
}

/// Writes API `api`'s served crate under its folder, and returns the report's line.
pub(in crate::emit) fn write_served(writer: &Writer<'_, '_>, api: usize, crate_folder: &Path) -> Result<String, String> {
    let g = writer.g;
    let spec = g.apis[api];
    let crates = crate_folder.parent().ok_or("no crates folder")?;
    // The structures a refusal makes from zero bytes (src/glue_hostile.rs `struct_values`).
    super::hostile::struct_values(writer, crates);
    let text = writer.served(api);
    writer.struct_values.borrow_mut().clear();
    let text = super::write::with_aliases(&text, &super::write::interface_aliases(g));
    let folder = crate_folder.join(IMPLEMENTATIONS_FOLDER).join(SERVED_FOLDER);
    std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    std::fs::write(folder.join(SERVED_FILE), &text).map_err(|error| error.to_string())?;
    let mut manifest = format!(
        "[package]\nname = \"{}-served\"\ndescription = \"The served form of {}'s traits: an implementation serves what it implements, the rest refuses.\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"served.rs\"\n\n[dependencies]\n",
        package(spec),
        spec.folder
    );
    let _ = writeln!(manifest, "{} = {{ path = \"../..\" }}", package(spec));
    // Every other API of the set.
    for (other, other_spec) in g.apis.iter().enumerate() {
        if other != api {
            let _ = writeln!(manifest, "{} = {{ path = \"../../../{}\" }}", package(other_spec), other_spec.folder);
        }
    }
    manifest.push_str(SERVED_MANIFEST_END);
    std::fs::write(folder.join(MANIFEST_FILE), manifest).map_err(|error| error.to_string())?;
    Ok(format!("SERVED {}: written\n", spec.folder))
}

#[cfg(test)]
mod failure_tests {
    use super::super::with_writer_of;
    use super::ServedMethod;

    /// Checks that a served function answering a type it can write no refusal of fails generation, naming its place.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_served_answer_of_no_refusal_fails_generation() {
        with_writer_of(&[&crate::api::COMPONENT_OBJECT_MODEL], |writer| {
            let unknown = "a::structures::Unknown".to_string();
            let method = ServedMethod { rust_name: "get".to_string(), inputs: Vec::new(), result: unknown.clone(), serve_inputs: Vec::new(), serve_result: unknown, place: "A::Get".to_string() };
            writer.served_function(&mut String::new(), &mut String::new(), &method, "get", crate::rust_types::RECEIVER, "target", 0);
            assert_eq!(*writer.failures.borrow(), vec!["PANIC BODY served A::Get: no refusal of a::structures::Unknown".to_string()]);
        });
    }

    /// Checks that a tuple's parts are its own, each whole: a comma inside a part's brackets parts nothing.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_tuple_holding_nothing_holds_nothing_in_each_whole_part() {
        with_writer_of(&[&crate::api::COMPONENT_OBJECT_MODEL], |writer| {
            assert_eq!(super::nothing(writer, "(Option<Pair<u8, u16>>, Vec<u32>)").as_deref(), Some("(None, Vec::new())"));
        });
    }

    /// Checks that the memory of another API's Map is named with that API's top trait, and the served API's own is not.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn another_apis_mapped_memory_is_named_with_its_top_trait() {
        with_writer_of(&[&crate::api::COMPONENT_OBJECT_MODEL, &crate::api::DIRECT3D_COMMON, &crate::api::DIRECTX_GRAPHICS_INFRASTRUCTURE], |writer| {
            assert_eq!([2, 0].map(|api| super::mapped_name(writer, 2, api)), ["Mapped", "DirectXGraphicsInfrastructureMapped"]);
        });
    }

    /// A made-up DXGI that extends d3dcommon and binds one object of its own, `Buffer`, a surface (`BoundObject`).
    const BINDING: crate::api::Api = crate::api::Api {
        supertraits: &["direct3d-common"],
        exceptions: &[crate::api::Exception::BoundObject { method: "A::Get", name: "Buffer", kind: "IDXGISurface" }],
        ..crate::api::DIRECTX_GRAPHICS_INFRASTRUCTURE
    };

    /// Checks that an API's bound object is a name of its own top trait, never of the top trait of an API it extends.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_bound_object_is_named_in_its_own_apis_top_trait_only() {
        with_writer_of(&[&crate::api::COMPONENT_OBJECT_MODEL, &crate::api::DIRECT3D_COMMON, &BINDING], |writer| {
            let names = |of: usize| writer.bound_names(of, 2).into_iter().map(|(name, _)| name).collect::<Vec<&str>>();
            assert_eq!((names(2), names(1)), (vec!["Buffer"], Vec::new()));
        });
    }
}
