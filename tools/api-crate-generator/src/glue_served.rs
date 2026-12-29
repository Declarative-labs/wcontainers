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
use super::write::Head;
use crate::api::Exception;
use crate::emit::{HEADER, Key, alias, package};
use crate::metadata::Method;
use crate::names::{self, LINE_BREAK, NAME_LIST_SEPARATOR, PATH_SEPARATOR};
use crate::rust_types::{self, API_ITSELF, API_OF_AN_OBJECT};
use crate::tree::{IMPLEMENTATIONS_FOLDER, MANIFEST_FILE};

/// The served crate's library and its folder, and what its package's name adds to the API's.
const SERVED_FILE: &str = "served.rs";
pub(crate) const SERVED_FOLDER: &str = "served";
/// What a wrapper's name starts with, before its kind's.
const SERVED_PREFIX: &str = "Served";
/// The name each top-level trait gives the type of the memory a Map lends.
const MAPPED: &str = "Mapped";
/// The implementation, or its object, that a wrapper holds.
const WRAPPED: &str = "&self.0";
/// What a function left out answers where the method has a status.
pub(crate) const NOT_IMPLEMENTED: &str = "Err(E_NOTIMPL)";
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

/// How this glue implements a trait.
const HEAD: Head = Head { implemented: "impl<S: Serve>", generic: "S", api: "Served<S>" };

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
            for kind in g.kinds_of(of) {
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
                    && !after.starts_with(names::in_a_word)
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

    /// Returns the names API `of`'s top-level trait binds to a kind in a crate of API `api`, each with its kind.
    ///
    /// They are the API's own bound objects, or (an API it extends) the names `api` binds in it, as the recorder binds
    /// them.
    pub(super) fn bound_names(&self, of: usize, api: usize) -> Vec<(&'static str, usize)> {
        let g = self.g;
        g.apis[api]
            .exceptions
            .iter()
            .filter_map(|exception| match exception {
                Exception::BoundObject { name, kind, .. } if of == api => g.kind_named(kind).map(|kind| (*name, kind)),
                Exception::Binds { api: bound, name, kind } if of != api && *bound == g.apis[of].folder => g.kind_named(kind).map(|kind| (*name, kind)),
                _ => None,
            })
            .collect()
    }

    /// Returns the text of API `api`'s served crate.
    pub(super) fn served(&self, api: usize) -> String {
        let g = self.g;
        let spec = g.apis[api];
        let apis = self.served_apis(api);
        let kinds: Vec<usize> = apis.iter().flat_map(|&of| g.kinds_of(of)).collect();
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
                wrappers.push_str(&self.trait_head(&interface_key, &HEAD, &wrapper));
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
            let mut bindings: Vec<String> = g.kinds_of(of).map(|kind| format!("    type {} = Served{}<S>;", g.kinds[kind].name, kind_prefix(self, kind, api))).collect();
            for (name, kind) in self.bound_names(of, api) {
                if kinds.contains(&kind) {
                    bindings.push(format!("    type {name} = Served{}<S>;", kind_prefix(self, kind, api)));
                }
            }
            if lends(self, of) {
                bindings.push(format!("    type {MAPPED} = S::{};", mapped_name(self, of, api)));
            }
            let _ = writeln!(tops, "impl<S: Serve> {top} for Served<S> {{\n{}\n", bindings.join(LINE_BREAK));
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

    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_tuple_holding_nothing_holds_nothing_in_each_whole_part() {
        with_writer_of(&[&crate::api::COMPONENT_OBJECT_MODEL], |writer| {
            assert_eq!(super::nothing(writer, "(Option<Pair<u8, u16>>, Vec<u32>)").as_deref(), Some("(None, Vec::new())"));
        });
    }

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

    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_bound_object_is_named_in_its_own_apis_top_trait_only() {
        with_writer_of(&[&crate::api::COMPONENT_OBJECT_MODEL, &crate::api::DIRECT3D_COMMON, &BINDING], |writer| {
            let names = |of: usize| writer.bound_names(of, 2).into_iter().map(|(name, _)| name).collect::<Vec<&str>>();
            assert_eq!((names(2), names(1)), (vec!["Buffer"], Vec::new()));
        });
    }
}

#[cfg(test)]
mod placed_tests {
    use super::super::{Writer, api_in, writing};
    use super::{kind_prefix, lends, nothing_of_one};
    use crate::rust_types;

    const FOLDERS: [&str; 3] = ["directx-graphics-infrastructure", "direct3d-11", "direct3d-12"];

    fn kind(writer: &Writer<'_, '_>, name: &str) -> usize {
        writer.g.kind_named(name).expect("a kind")
    }

    /// Checks that a kind keeps its own name in its own API's crate, and takes its API's before it in another's: two may name a kind alike.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_kind_of_another_api_is_named_with_its_api() {
        writing("direct3d-11", |writer| {
            let devices = ["IDXGIDevice", "ID3D11Device"].map(|name| kind_prefix(writer, kind(writer, name), api_in(writer, "direct3d-11")));
            assert_eq!(devices, ["DirectXGraphicsInfrastructureDevice", "Device"]);
        });
    }

    /// Checks which APIs lend memory by a Map: Direct3D 11 by its context's and Direct3D 12 by its resource's; DXGI's own Map is of neither form.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_api_lends_where_one_of_its_lines_says_so() {
        writing("direct3d-11", |writer| {
            let said = FOLDERS.map(|folder| writer.g.apis[api_in(writer, folder)].exceptions.iter().any(|exception| format!("{exception:?}").starts_with("Lent {") || format!("{exception:?}").starts_with("Mapped {")));
            assert_eq!(FOLDERS.map(|folder| lends(writer, api_in(writer, folder))), said);
            assert_eq!([said[1], said[2]], [true, true]);
        });
    }

    /// Checks what a swap chain's buffer is in the crate of each API.
    ///
    /// It is DXGI's surface in DXGI's, Direct3D 11's texture in Direct3D 11's, and nothing in one that binds none
    /// (<https://learn.microsoft.com/windows/win32/api/dxgi/nf-dxgi-idxgiswapchain-getbuffer>)
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_swap_chains_buffer_is_what_the_api_built_on_it_binds() {
        writing("direct3d-11", |writer| {
            let [graphics, eleven, twelve] = FOLDERS.map(|folder| api_in(writer, folder));
            let bound = |of: usize, api: usize| writer.bound_names(of, api).into_iter().map(|(name, kind)| (name, writer.g.kinds[kind].name.as_str())).collect::<Vec<_>>();
            assert_eq!([bound(graphics, graphics), bound(graphics, eleven), bound(graphics, twelve), bound(eleven, eleven)], [vec![("Buffer", "Surface")], vec![("Buffer", "Texture2D")], vec![], vec![]]);
            assert_eq!(bound(api_in(writer, "direct3d-common"), eleven), vec![], "the name is bound in the API it is of alone");
            // A type of the trait is the crate's own for it, whole: `Device` is not the start of `DeviceContext`.
            let own = |ty: &str| writer.serve_type(&ty.replace('@', &format!("<{} as direct3d_11::Direct3D11>::", super::SERVED_API)), eleven);
            assert_eq!(own("Option<@Device>"), "Option<ServedDevice<Self>>");
            assert_eq!(own("&@DeviceContext"), "&ServedDeviceContext<Self>");
            assert_eq!(own("@Mapped"), "Self::Mapped");
            assert_eq!(own(rust_types::U32), rust_types::U32);
        });
    }

    /// Checks the traits of an object: each of its interfaces', from the newest, then each of another interface it answers, once.
    ///
    /// A buffer is an `ID3D11Buffer`, an `ID3D11Resource` and an `ID3D11DeviceChild`; it answers `IDXGIResource1`, an `IDXGIDeviceSubObject`, and
    /// `ID3DDestructionNotifier` (<https://learn.microsoft.com/windows/win32/api/d3d11/nn-d3d11-id3d11buffer>).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_object_has_the_trait_of_each_interface_it_answers_once() {
        writing("direct3d-11", |writer| {
            let traits: Vec<(String, &str)> = writer.served_traits(kind(writer, "ID3D11Buffer")).into_iter().map(|(key, api)| (key.1, writer.g.apis[api].folder)).collect();
            let names: Vec<&str> = traits.iter().map(|(name, _)| name.as_str()).collect();
            assert_eq!(names, ["ID3D11Buffer", "ID3D11Resource", "ID3D11DeviceChild", "IDXGIObject", "IDXGIDeviceSubObject", "IDXGIResource", "IDXGIResource1", "ID3DDestructionNotifier"]);
            assert!(traits.iter().all(|(name, folder)| *folder == if name.starts_with("ID3D11") { FOLDERS[1] } else if name.starts_with("IDXGI") { FOLDERS[0] } else { "direct3d-common" }), "{traits:?}");
        });
    }

    /// Checks a method of the served form: each kind's trait calls the implementation's own function, which refuses where it is left out.
    ///
    /// `UINT64 GetCompletedValue()` has no status and answers 0, `HRESULT Reset()` answers E_NOTIMPL, and `void ExecuteCommandLists(...)` nothing
    /// (<https://learn.microsoft.com/windows/win32/api/d3d12>, the page of each).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_served_method_calls_the_implementations_own_and_refuses_where_it_has_none() {
        writing("direct3d-12", |writer| {
            let text = writer.served(api_in(writer, "direct3d-12"));
            for line in [
                "pub trait Serve: Sized + Send + Sync + 'static {",
                "    type Fence: Clone + Eq + Hash + Send + Sync + 'static;",
                "impl<S: Serve> direct3d_12::Fence for ServedFence<S> {",
                "    fn get_completed_value(&self) -> u64 {",
                "        S::fence_fence_get_completed_value(&self.0)",
                "    fn fence_fence_get_completed_value(object: &Self::Fence) -> u64 {",
                "    fn command_allocator_command_allocator_reset(object: &Self::CommandAllocator) -> Result<(), component_object_model::structures::HResult> {",
            ] {
                assert_eq!(text.lines().filter(|written| *written == line).count(), 1, "{line}");
            }
            let refusal = |function: &str| text.split_once(&format!("    fn {function}(object")).and_then(|(_, rest)| rest.lines().nth(1)).unwrap_or_default().trim().to_string();
            let execute = "command_queue_command_queue_execute_command_lists";
            assert_eq!(["fence_fence_get_completed_value", "command_allocator_command_allocator_reset", execute].map(refusal), [rust_types::DEFAULT_VALUE, super::NOT_IMPLEMENTED, ""]);
            assert!(text.lines().any(|line| line.starts_with(&format!("    fn {execute}(object: &Self::CommandQueue, ")) && line.ends_with(") {")), "a method of no result answers none");
        });
    }

    /// Checks the value that holds nothing of a type the recorder's table has: its default where the table says so, else not one of the table's.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_type_that_holds_nothing_by_default_is_its_default() {
        writing("direct3d-11", |writer| {
            writer.struct_values.borrow_mut().extend([("a::structures::Zero".to_string(), rust_types::DEFAULT_VALUE.to_string()), ("a::structures::Read".to_string(), "read(&[])".to_string())]);
            assert_eq!(nothing_of_one(writer, "a::structures::Zero").as_deref(), Some(rust_types::DEFAULT_VALUE));
            assert_eq!(nothing_of_one(writer, "a::structures::Read"), writer.made_value("a::structures::Read"));
            assert_eq!(nothing_of_one(writer, "a::structures::Read").as_deref(), Some("read(&[])"));
        });
    }
}
