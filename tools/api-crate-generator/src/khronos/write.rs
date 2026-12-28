//! Writes a Khronos API's crates from its classified commands.
//!
//! `crates/<api>/interface.rs` with its values, the `implementation/direct` crate (the calls into the C library through
//! the entry points EGL gives, every check of src/khronos/classify.rs's kinds before them), and `conformance/` (a suite
//! generic over the traits).

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::classify::{Classified, Method, Part, Return, Scalar};
use super::registry::{Param, Registry};
use super::sets::{EGL_API, Set};
use crate::c_types;
use crate::names::{self, LINE_BREAK, LINE_END, NAME_LIST_SEPARATOR, WORD_SEPARATOR};
use crate::rust_types::{self, ANY_POINTER, BLOCK_CLOSE, BLOCK_OPEN, GROUP_CLOSE, NONE_TEXT, NULL_POINTER, OWN_KIND, READ_BYTES, RECEIVER, UNIT};
use crate::tree::{CRATES_FOLDER, DIRECT_FOLDER, IMPLEMENTATIONS_FOLDER, INTERFACE_FILE, MANIFEST_FILE, SOURCE_FILE, TESTS_FOLDER};

/// The error of a value no call may pass, in either API.
const INVALID_VALUE: &str = "INVALID_VALUE";

/// Where the pinned inputs live, named in every generated file's first line and in each value's link.
pub struct Sources {
    pub gl: &'static str,
    pub egl: &'static str,
    pub angle: &'static str,
}

pub const SOURCES: Sources = Sources {
    gl: "https://github.com/KhronosGroup/OpenGL-Registry/blob/6af574a14089ccfee87efe230ebcdd8742859813/xml/gl.xml",
    egl: "https://github.com/KhronosGroup/EGL-Registry/blob/8e56e86e65687697ef54114cdb1afabdfac756bf/api/egl.xml",
    angle: "https://github.com/google/angle/blob/6df81ae13d4ce5c42f9b158f014e862948dec678/scripts/gl_angle_ext.xml",
};

fn source_of(set: &Set) -> &'static str {
    if set.api == EGL_API { SOURCES.egl } else { SOURCES.gl }
}

fn header(set: &Set) -> String {
    format!(
        "// Written by tools/api-crate-generator from Khronos's {} (and ANGLE's gl_angle_ext.xml for ANGLE's extensions), pinned in src/khronos/write.rs. Do not edit.\n",
        if set.api == EGL_API { "egl.xml" } else { "gl.xml" }
    )
}

/// Returns `glGetShaderInfoLog` to `get_shader_info_log`, `glUniformMatrix2x3fv` to `uniform_matrix2x3fv`.
pub fn method_name(set: &Set, command: &str) -> String {
    let stripped = command.strip_prefix(set.command_prefix).unwrap_or(command);
    // The vendor suffix is a word of its own: `ClipControlEXT` to `clip_control_ext`.
    let (body, vendor) = match ["EXT", "OES", "ANGLE", "KHR"].iter().find(|v| stripped.ends_with(*v)) {
        Some(vendor) => (&stripped[..stripped.len() - vendor.len()], Some(vendor.to_ascii_lowercase())),
        None => (stripped, None),
    };
    let mut name = names::snake_case(body);
    if let Some(vendor) = vendor {
        name = format!("{}_{vendor}", name.trim_end_matches(WORD_SEPARATOR));
    }
    names::escaped(name)
}

fn param_name(param: &Param) -> String {
    names::escaped(names::snake_case(&param.name))
}

/// Returns the value's Rust name: `GL_TEXTURE_2D` to `TEXTURE_2D`; one that would start with a digit keeps its prefix.
fn value_name(set: &Set, name: &str) -> String {
    let stripped = name.strip_prefix(set.value_prefix).unwrap_or(name);
    // `EGL_COLORSPACE_sRGB` to `COLORSPACE_SRGB`, `GL_COMPRESSED_RGBA_ASTC_4x4` to `COMPRESSED_RGBA_ASTC_4X4`.
    let kept = if stripped.starts_with(|c: char| c.is_ascii_digit()) { name } else { stripped };
    kept.to_ascii_uppercase()
}

/// Returns the values of the core versions and the listed extensions, and every value a group of a carried parameter or a refusal names.
fn values(registry: &Registry, set: &Set) -> BTreeSet<String> {
    let mut wanted = BTreeSet::new();
    for feature in registry.features.iter().filter(|f| f.api == set.api && super::registry::version_at_most(&f.number, set.core_up_to)) {
        wanted.extend(feature.requires.enums.iter().cloned());
    }
    for extension in registry.extensions.iter().filter(|e| set.extensions.contains(&e.name.as_str()) || e.requires.commands.iter().any(|c| set.commands.contains(&c.as_str()))) {
        wanted.extend(extension.requires.enums.iter().cloned());
    }
    for forced in set.forced {
        wanted.insert(forced.attribute.to_string());
        wanted.insert(forced.value.to_string());
    }
    wanted.extend(set.values.iter().map(|(name, _)| (*name).to_string()));
    wanted
}

/// Returns the Rust text of a value: a number of the type the value's suffix gives, or none for a pointer or a cast this crate does not carry.
fn value_text(set: &Set, value: &str, suffix: Option<&str>) -> Option<(&'static str, String)> {
    let ty: &'static str = match (set.api, suffix) {
        (_, Some("ull")) => rust_types::U64,
        (EGL_API, _) => rust_types::I32,
        _ => rust_types::U32,
    };
    if let Some(inner) = value.strip_prefix("EGL_CAST(EGLint,").and_then(|v| v.strip_suffix(GROUP_CLOSE)) {
        return Some((rust_types::I32, inner.to_string()));
    }
    // (Any other cast, and a parenthesized value, is no number: none.)
    let number = if let Some(hex) = value.strip_prefix("0x") {
        u64::from_str_radix(hex, 16).ok()?
    } else if let Some(negative) = value.strip_prefix('-') {
        return Some((rust_types::I32, format!("-{}", negative.parse::<u64>().ok()?)));
    } else {
        value.parse::<u64>().ok()?
    };
    // A value past i32 in EGL (EGL_FOREVER is `ull`) or past u32 in GL (only `ull` ones) keeps its own width.
    let ty = match ty {
        rust_types::I32 if number > i32::MAX as u64 => rust_types::U32,
        other => other,
    };
    Some((ty, format!("{:#x}", number)))
}

fn write_constants(registry: &Registry, set: &Set, report: &mut String) -> Result<String, String> {
    let mut text = header(set);
    let _ = writeln!(text, "//! The values of {} the methods take and give, as the registry declares them.\n", set.top);
    let mut written = 0;
    let mut seen_names = BTreeSet::new();
    for name in values(registry, set) {
        let Some(value) = registry.value(&name, set.api) else { continue };
        let Some((ty, number)) = value_text(set, &value.value, value.suffix.as_deref()) else { continue };
        let rust = value_name(set, &name);
        if !seen_names.insert(rust.clone()) {
            continue;
        }
        let link = if registry.commands.keys().any(|c| c.ends_with("ANGLE")) && name.ends_with("_ANGLE") { SOURCES.angle } else { source_of(set) };
        let _ = writeln!(text, "/// Declared as [`{name}`]({link}).\npub const {rust}: {ty} = {number};");
        written += 1;
    }
    let _ = writeln!(report, "VALUES {}: {written}", set.folder);
    for (name, reason) in set.values {
        let declared = registry.value(name, set.api).ok_or_else(|| format!("{}: the value {name} carried by name is not declared", set.folder))?;
        let _ = writeln!(report, "  VALUE BY NAME {name} {}: {reason}", declared.value);
    }
    Ok(text)
}

/// Returns the trait's type of a part, or none when the part is left out of the trait.
fn trait_type(part: &Part) -> Option<String> {
    Some(match part {
        Part::Value(s) => s.rust.to_string(),
        Part::Handle { kind, optional: false } => format!("&Self::{kind}"),
        Part::Handle { kind, optional: true } => format!("Option<&Self::{kind}>"),
        Part::SliceIn { elem, .. } | Part::BoundedIn { elem, .. } => format!("&[{}]", elem.rust),
        Part::SliceOut { elem, .. } | Part::GuardedOut { elem, .. } => format!("&mut [{}]", elem.rust),
        Part::TextIn => "&core::ffi::CStr".to_string(),
        Part::TextsIn { lengths: Some(_), .. } => "&[&[u8]]".to_string(),
        Part::TextsIn { lengths: None, .. } => "&[&core::ffi::CStr]".to_string(),
        Part::BytesIn => "&[u8]".to_string(),
        Part::PixelUnpack { .. } => "PixelUnpack<'_>".to_string(),
        Part::PixelPack { .. } => "PixelPack<'_>".to_string(),
        Part::CompressedUnpack => "CompressedPixelUnpack<'_>".to_string(),
        Part::ArrayBufferOffset | Part::ElementBufferOffset => rust_types::U64.to_string(),
        Part::OptionalBytes { .. } => "Option<&[u8]>".to_string(),
        Part::AttributeList => "&[i32]".to_string(),
        Part::HandlesOut { kind, .. } => format!("&mut [Option<Self::{kind}>]"),
        Part::CountOf { .. } | Part::SingleOut(_) | Part::LengthsOf { .. } | Part::SizeOf { .. } | Part::WrittenOf | Part::NullOnly => return None,
    })
}

/// Returns the arguments of the method's trait form: the receiver, then each parameter of a trait type.
fn trait_arguments(method: &Method) -> usize {
    1 + method.parts.iter().zip(&method.command.params).filter(|(part, _)| trait_type(part).is_some()).count()
}

/// Returns what the method returns, in the trait's terms, before an extension's `Option`.
fn return_parts(method: &Method) -> (Option<String>, Vec<String>) {
    let base = match &method.ret {
        Return::Unit | Return::Success => None,
        Return::Value(s) => Some(s.rust.to_string()),
        Return::Handle(kind) => Some(format!("Option<Self::{kind}>")),
        Return::Text => Some("Option<Vec<u8>>".to_string()),
    };
    let outs = method
        .parts
        .iter()
        .filter_map(|part| match part {
            Part::SingleOut(s) => Some(s.rust.to_string()),
            Part::WrittenOf => Some(rust_types::I32.to_string()),
            _ => None,
        })
        .collect();
    (base, outs)
}

fn tuple(types: &[String]) -> String {
    if types.len() == 1 { types[0].clone() } else { format!("({})", types.join(NAME_LIST_SEPARATOR)) }
}

fn return_type(method: &Method) -> Option<String> {
    let (base, outs) = return_parts(method);
    let inner = match (&method.ret, base, outs.is_empty()) {
        (Return::Success, _, true) => Some(rust_types::BOOL.to_string()),
        (Return::Success, _, false) => Some(format!("Option<{}>", tuple(&outs))),
        (_, None, true) => None,
        (_, None, false) => Some(tuple(&outs)),
        (_, Some(base), true) => Some(base),
        (_, Some(base), false) => Some(tuple(&[vec![base], outs].concat())),
    };
    if method.extensions.is_empty() { inner } else { Some(format!("Option<{}>", inner.unwrap_or_else(|| UNIT.to_string()))) }
}

fn signature(set: &Set, method: &Method, with_self_types: bool) -> String {
    let mut params = vec![RECEIVER.to_string()];
    for (part, param) in method.parts.iter().zip(&method.command.params) {
        if let Some(ty) = trait_type(part) {
            let ty = if with_self_types { ty } else { ty.replace(OWN_KIND, "") };
            params.push(format!("{}: {ty}", param_name(param)));
        }
    }
    let ret = return_type(method).map(|r| format!(" -> {r}")).unwrap_or_default();
    format!("fn {}({}){ret}", method_name(set, &method.command.name), params.join(NAME_LIST_SEPARATOR))
}

fn doc(set: &Set, method: &Method) -> String {
    let mut notes = Vec::new();
    if !method.extensions.is_empty() {
        notes.push(format!("None where the context names none of {}", method.extensions.join(NAME_LIST_SEPARATOR)));
    }
    for part in &method.parts {
        match part {
            Part::GuardedOut { refused, .. } if !refused.is_empty() => notes.push(format!("refuses {}", refused.join(NAME_LIST_SEPARATOR))),
            Part::PixelUnpack { .. } | Part::PixelPack { .. } | Part::CompressedUnpack => {
                notes.push("bytes only with no pixel buffer bound and long enough, an offset only with one".to_string())
            }
            Part::ArrayBufferOffset => notes.push("refused with no array buffer bound".to_string()),
            Part::ElementBufferOffset => notes.push("refused with no element array buffer bound".to_string()),
            _ => {}
        }
    }
    if method.draw {
        notes.push("refused while an enabled vertex attribute has no buffer".to_string());
    }
    let notes = if notes.is_empty() { String::new() } else { format!("; {}", notes.join("; ")) };
    format!("    /// Calls [`{}`]({}){notes}.\n", method.command.name, source_of(set))
}

const PIXEL_TYPES: &str = "/// Pixels a call reads: the caller's bytes, or an offset into the pixel unpack buffer bound.
#[derive(Clone, Copy, Debug)]
pub enum PixelUnpack<'a> {
    Bytes(&'a [u8]),
    Offset(u64),
}

/// Pixels a call writes: the caller's bytes, or an offset into the pixel pack buffer bound.
#[derive(Debug)]
pub enum PixelPack<'a> {
    Bytes(&'a mut [u8]),
    Offset(u64),
}

/// Compressed pixels a call reads: the caller's bytes, or a size at an offset into the pixel unpack buffer bound.
#[derive(Clone, Copy, Debug)]
pub enum CompressedPixelUnpack<'a> {
    Bytes(&'a [u8]),
    Offset { offset: u64, size: i32 },
}
";

fn write_interface(set: &Set, classified: &Classified) -> String {
    let mut text = header(set);
    let _ = writeln!(text, "//! {}\n", set.summary);
    let _ = writeln!(text, "pub mod constants;\n");
    if set.api == "gles2" {
        text.push_str(PIXEL_TYPES);
        text.push(LINE_END);
    }
    let kinds = kinds_of(classified);
    if set.api == EGL_API {
        let _ = writeln!(text, "/// EGL's library: each entry point this set carries as a safe method, each handle a value of the implementation's own type.");
    } else {
        let _ = writeln!(text, "/// An OpenGL ES context: each command this set carries as a safe method on the context.");
    }
    // The pending glue error each implementation keeps is reported through get_error, as the registry's own.
    let _ = writeln!(text, "#[allow(reviewable::explicit_shared_error, reason = \"the API reports its errors through get_error, as its registry declares\")]");
    let _ = writeln!(text, "pub trait {}: Sized {{", set.top);
    for kind in &kinds {
        let _ = writeln!(text, "    /// A handle of the implementation's own, made only by its methods.\n    type {kind}: Clone + PartialEq + core::fmt::Debug;\n");
    }
    if set.api == EGL_API {
        let _ = writeln!(
            text,
            "    /// Loads the EGL library named libEGL in the folder, or the system's when none is named; None when it cannot be loaded or cannot give every client API's entry point by name.\n    fn load(folder: Option<&std::path::Path>) -> Option<Self>;\n"
        );
    }
    for method in &classified.methods {
        text.push_str(&doc(set, method));
        if trait_arguments(method) > rust_types::MOST_ARGUMENTS {
            let _ = writeln!(text, "    #[expect(clippy::too_many_arguments, reason = \"the command's parameters, as the registry declares them\")]");
        }
        let _ = writeln!(text, "    {};\n", signature(set, method, true));
    }
    for composed in set.composed {
        let _ = writeln!(text, "    /// {}.", composed.reason);
        let _ = writeln!(text, "    fn {}(&self, target: u32, offset: i64, data: &mut [u8]) -> bool;\n", composed.name);
    }
    if text.ends_with("\n\n") {
        text.pop();
    }
    text.push_str("}\n");
    if set.api == "gles2" {
        text.push_str(
            "\n/// An OpenGL ES context reached through EGL: made over an EGL context and the surfaces it draws to and reads\n/// from, and made current on the calling thread before each call when it is not.\npub trait OnEgl<E: wcontainers_egl::Egl>: OpenGlEs {\n    fn new(egl: &E, display: &E::Display, context: &E::Context, draw: Option<&E::Surface>, read: Option<&E::Surface>) -> Option<Self>;\n}\n",
        );
    }
    text
}

// ----- The direct crate: the C entry points and the checks before them. -----

fn c_type(scalar: &Scalar) -> &'static str {
    scalar.c
}

/// Returns the C type of a parameter in the entry point's signature.
fn c_param_type(part: &Part) -> String {
    let pointee = |is_const: bool, ty: &str| format!("*{} {ty}", if is_const { "const" } else { "mut" });
    match part {
        Part::Value(s) => c_type(s).to_string(),
        Part::Handle { .. } | Part::NullOnly => ANY_POINTER.to_string(),
        Part::CountOf { scalar, .. } | Part::SizeOf { scalar, .. } => scalar.c.to_string(),
        Part::SliceIn { elem, .. } | Part::BoundedIn { elem, .. } => pointee(true, elem.c),
        Part::SliceOut { elem, .. } | Part::GuardedOut { elem, .. } | Part::SingleOut(elem) => pointee(false, elem.c),
        Part::WrittenOf => "*mut i32".to_string(),
        Part::TextIn => READ_BYTES.to_string(),
        Part::TextsIn { .. } => "*const *const u8".to_string(),
        Part::LengthsOf { .. } => "*const i32".to_string(),
        Part::BytesIn | Part::PixelUnpack { .. } | Part::CompressedUnpack | Part::ArrayBufferOffset | Part::ElementBufferOffset | Part::OptionalBytes { .. } => {
            "*const c_void".to_string()
        }
        Part::PixelPack { .. } => ANY_POINTER.to_string(),
        Part::AttributeList => "*const i32".to_string(),
        Part::HandlesOut { .. } => "*mut *mut c_void".to_string(),
    }
}

fn c_return_type(ret: &Return) -> Option<String> {
    match ret {
        Return::Unit => None,
        Return::Value(s) => Some(s.c.to_string()),
        Return::Success => Some(rust_types::U32.to_string()),
        Return::Handle(_) => Some(ANY_POINTER.to_string()),
        Return::Text => Some(READ_BYTES.to_string()),
    }
}

fn entry_type(method: &Method) -> String {
    let params: Vec<String> = method.parts.iter().map(c_param_type).collect();
    let ret = c_return_type(&method.ret).map(|r| format!(" -> {r}")).unwrap_or_default();
    format!("unsafe extern \"system\" fn({}){ret}", params.join(NAME_LIST_SEPARATOR))
}

/// The glue's statements for one call: checks and copies before, the C arguments, and what comes back.
struct Body {
    before: Vec<String>,
    arguments: Vec<String>,
    after: Vec<String>,
    outs: Vec<String>,
    facts: Vec<String>,
}

/// The value a refused call returns: every return type of the traits has one.
const REFUSED: &str = "return Default::default()";

fn gl_body(set: &Set, method: &Method) -> Result<Body, String> {
    let command = &method.command;
    let mut body = Body { before: Vec::new(), arguments: Vec::new(), after: Vec::new(), outs: Vec::new(), facts: Vec::new() };
    let refuse = |error: &str| format!("{{ self.refuse(constants::{error}); {REFUSED}; }}");
    for (index, (part, param)) in method.parts.iter().zip(&command.params).enumerate() {
        let name = param_name(param);
        let argument = match part {
            Part::Value(s) => match (s.rust, s.c) {
                (rust_types::BOOL, c) => format!("{c}::from({name})"),
                (rust_types::I64, rust_types::ISIZE) => {
                    body.before.push(format!("let Ok({name}) = isize::try_from({name}) else {};", refuse(INVALID_VALUE)));
                    name.clone()
                }
                _ => name.clone(),
            },
            Part::Handle { optional: false, .. } => {
                body.before.push(format!("let Some({name}_address) = self.fence_address({name}) else {};", refuse(INVALID_VALUE)));
                body.facts.push(format!("{name} is a fence this context made and has not deleted"));
                if command.name == "glDeleteSync" {
                    body.after.push(format!("self.forget_fence({name});"));
                }
                format!("{name}_address")
            }
            Part::CountOf { slice, multiplier, scalar } => {
                let slice_name = param_name(&command.params[*slice]);
                let ty = scalar.c;
                body.before.push(format!(
                    "let Some({name}) = runtime::counted::<{ty}>({slice_name}.len(), {multiplier}) else {};",
                    refuse(INVALID_VALUE)
                ));
                body.facts.push(format!("{name} is {slice_name}'s length{}", if *multiplier > 1 { format!(" over {multiplier}") } else { String::new() }));
                name.clone()
            }
            Part::SliceIn { .. } | Part::BytesIn => format!("{name}.as_ptr().cast()"),
            Part::SliceOut { .. } => format!("{name}.as_mut_ptr()"),
            Part::SingleOut(s) => {
                body.before.push(format!("let mut {name}: {} = Default::default();", s.c));
                body.outs.push(if s.rust == rust_types::BOOL { format!("{name} != 0") } else { name.clone() });
                body.facts.push(format!("{name} is one {} of ours", s.c));
                format!("&raw mut {name}")
            }
            Part::TextIn => {
                body.facts.push(format!("{name} is zero-ended"));
                format!("{name}.as_ptr().cast()")
            }
            Part::TextsIn { lengths: Some(_), .. } => {
                body.before.push(format!("let {name}_pointers: Vec<*const u8> = {name}.iter().map(|text| text.as_ptr()).collect();"));
                body.before.push(format!(
                    "let Some({name}_lengths) = {name}.iter().map(|text| i32::try_from(text.len()).ok()).collect::<Option<Vec<i32>>>() else {};",
                    refuse(INVALID_VALUE)
                ));
                body.facts.push(format!("each of {name}_pointers points at as many bytes as {name}_lengths says"));
                format!("{name}_pointers.as_ptr()")
            }
            Part::TextsIn { lengths: None, .. } => {
                body.before.push(format!("let {name}_pointers: Vec<*const u8> = {name}.iter().map(|text| text.as_ptr().cast::<u8>()).collect();"));
                body.facts.push(format!("each of {name}_pointers is zero-ended"));
                format!("{name}_pointers.as_ptr()")
            }
            Part::LengthsOf { texts } => format!("{}_lengths.as_ptr()", param_name(&command.params[*texts])),
            Part::GuardedOut { elem, by, guard, refused } => {
                let by_name = param_name(&command.params[*by]);
                if !refused.is_empty() {
                    let list: Vec<String> = refused.iter().map(|r| format!("constants::{}", value_name(set, r))).collect();
                    body.before.push(format!("if [{}].contains(&{by_name}) {}", list.join(NAME_LIST_SEPARATOR), refuse("INVALID_ENUM")));
                }
                body.before.push(format!("let mut {name}_room = [{}::default(); {guard}];", elem.c));
                body.after.push(format!(
                    "for (to, from) in {name}.iter_mut().zip({name}_room) {{ *to = {}; }}",
                    if elem.rust == rust_types::BOOL { "from != 0" } else { "from" }
                ));
                body.facts.push(format!("{name}_room holds {guard} values, more than any {by_name} writes"));
                format!("{name}_room.as_mut_ptr()")
            }
            Part::BoundedIn { elem, most } => {
                body.before.push(format!("let mut {name}_room = [{}::default(); {most}];", elem.c));
                body.before.push(format!("for (to, from) in {name}_room.iter_mut().zip({name}) {{ *to = *from; }}"));
                body.facts.push(format!("{name}_room holds {most} values, the most the command reads"));
                format!("{name}_room.as_ptr()")
            }
            Part::PixelUnpack { width, height, depth, format, type_ } => {
                let depth = depth.map(|d| format!("Some({})", param_name(&command.params[d]))).unwrap_or_else(|| NONE_TEXT.to_string());
                body.before.push(format!(
                    "let Some({name}) = self.unpack_pointer({name}, {}, {}, {depth}, {}, {}) else {{ {REFUSED}; }};",
                    param_name(&command.params[*width]),
                    param_name(&command.params[*height]),
                    param_name(&command.params[*format]),
                    param_name(&command.params[*type_]),
                ));
                body.facts.push(format!("{name} is the caller's bytes, as many as the unpack state reads, or an offset into the bound unpack buffer"));
                name.clone()
            }
            Part::PixelPack { width, height, format, type_ } => {
                body.before.push(format!(
                    "let Some({name}) = self.pack_pointer({name}, {}, {}, {}, {}) else {{ {REFUSED}; }};",
                    param_name(&command.params[*width]),
                    param_name(&command.params[*height]),
                    param_name(&command.params[*format]),
                    param_name(&command.params[*type_]),
                ));
                body.facts.push(format!("{name} is the caller's bytes, as many as the pack state writes, or an offset into the bound pack buffer"));
                name.clone()
            }
            Part::CompressedUnpack => {
                body.before.push(format!("let Some(({name}, {name}_size)) = self.compressed_pointer({name}) else {{ {REFUSED}; }};"));
                body.facts.push(format!("{name} is the caller's bytes of {name}_size, or an offset into the bound unpack buffer"));
                name.clone()
            }
            Part::SizeOf { data, .. } => format!("{}_size", param_name(&command.params[*data])),
            Part::ArrayBufferOffset | Part::ElementBufferOffset => {
                let binding = if matches!(part, Part::ArrayBufferOffset) { "ARRAY_BUFFER_BINDING" } else { "ELEMENT_ARRAY_BUFFER_BINDING" };
                body.before.push(format!("let Some({name}) = self.offset_into(constants::{binding}, {name}) else {{ {REFUSED}; }};"));
                body.facts.push(format!("{name} is an offset into the bound buffer, never read as an address"));
                name.clone()
            }
            Part::OptionalBytes { size } => {
                let size_name = param_name(&command.params[*size]);
                body.before.push(format!(
                    "if {name}.is_some_and(|bytes| usize::try_from({size_name}).is_ok_and(|size| bytes.len() < size)) {}",
                    refuse(INVALID_VALUE)
                ));
                body.facts.push(format!("{name}, when there, holds at least {size_name} bytes"));
                format!("{name}.map_or(core::ptr::null(), |bytes| bytes.as_ptr().cast())")
            }
            // EGL's forms: classify.rs gives an OpenGL ES command none.
            Part::Handle { optional: true, .. } | Part::AttributeList | Part::HandlesOut { .. } | Part::WrittenOf | Part::NullOnly => {
                return Err(format!("{}: an EGL form at parameter {index}", command.name));
            }
        };
        body.arguments.push(argument);
    }
    Ok(body)
}

fn egl_body(method: &Method) -> Result<Body, String> {
    let command = &method.command;
    let mut body = Body { before: Vec::new(), arguments: Vec::new(), after: Vec::new(), outs: Vec::new(), facts: Vec::new() };
    let refuse = |error: &str| format!("{{ runtime::refuse(constants::{error}); {REFUSED}; }}");
    let display = command.params.iter().position(|p| p.ptype == "EGLDisplay").map(|at| param_name(&command.params[at]));
    for (part, param) in method.parts.iter().zip(&command.params) {
        let name = param_name(param);
        let argument = match part {
            Part::Value(s) => match s.rust {
                rust_types::BOOL => format!("{}::from({name})", s.c),
                _ => name.clone(),
            },
            Part::Handle { kind, optional } => {
                let check = |handle: &str| match *kind {
                    "Display" => format!("self.display_address({handle})"),
                    "Config" => format!("self.config_address({handle}, {})", display.clone().unwrap_or_default()),
                    _ => format!("self.held_address(&{handle}.held, {})", display.clone().unwrap_or_default()),
                };
                let error = match *kind {
                    "Display" => "BAD_DISPLAY",
                    "Config" => "BAD_CONFIG",
                    "Context" => "BAD_CONTEXT",
                    _ => "BAD_SURFACE",
                };
                if *optional {
                    body.before.push(format!(
                        "let {name} = match {name} {{ None => core::ptr::null_mut(), Some(handle) => match {} {{ Some(address) => address, None => {} }} }};",
                        check("handle"),
                        refuse(error)
                    ));
                } else {
                    body.before.push(format!("let {name}_handle = {name};"));
                    body.before.push(format!("let Some({name}) = {} else {};", check(&format!("{name}_handle")), refuse(error)));
                    // Only the handle the call destroys ends: the display it is passed with lives on.
                    if command.name.starts_with("eglDestroy") && !matches!(*kind, "Display" | "Config") {
                        body.after.push(format!("if result != 0 {{ {name}_handle.held.end(); }}"));
                    }
                }
                body.facts.push(format!("{name} is a {kind} of this library{}", if *optional { " or none" } else { "" }));
                name.clone()
            }
            Part::CountOf { slice, scalar, .. } => {
                let slice_name = param_name(&command.params[*slice]);
                body.before.push(format!("let Some({name}) = runtime::counted::<{}>({slice_name}.len(), 1) else {};", scalar.c, refuse("BAD_PARAMETER")));
                body.facts.push(format!("{name} is {slice_name}'s length"));
                name.clone()
            }
            Part::SingleOut(s) => {
                body.before.push(format!("let mut {name}: {} = Default::default();", s.c));
                body.outs.push(name.clone());
                body.facts.push(format!("{name} is one {} of ours", s.c));
                format!("&raw mut {name}")
            }
            Part::WrittenOf => {
                body.before.push(format!("let mut {name}: i32 = 0;"));
                body.outs.push(name.clone());
                format!("&raw mut {name}")
            }
            Part::AttributeList => {
                body.before.push(format!("let Some({name}) = runtime::attribute_list({name}, FORCED_{}) else {};", names::snake_case(&command.name).to_ascii_uppercase(), refuse("BAD_ATTRIBUTE")));
                body.facts.push(format!("{name} ends at a key EGL_NONE"));
                rust_types::pointer_of(&name)
            }
            Part::HandlesOut { kind, count, written } => {
                let count_name = param_name(&command.params[*count]);
                let written_name = param_name(&command.params[*written]);
                body.before.push(format!("let mut {name}_room = vec![core::ptr::null_mut::<c_void>(); {name}.len()];"));
                body.after.push(format!(
                    "let made = usize::try_from({written_name}).unwrap_or(0).min({name}.len());\n        for (slot, (at, address)) in {name}.iter_mut().zip({name}_room.iter().enumerate()) {{ *slot = (result != 0 && at < made && !address.is_null()).then(|| {kind}::new(*address, {}, self)); }}",
                    display.clone().unwrap_or_default()
                ));
                body.facts.push(format!("{name}_room holds {count_name} handles"));
                format!("{name}_room.as_mut_ptr()")
            }
            Part::NullOnly => {
                body.facts.push(format!("{name} is EGL_DEFAULT_DISPLAY"));
                NULL_POINTER.to_string()
            }
            // OpenGL ES's forms: classify.rs gives an EGL command none.
            other => return Err(format!("{}: {other:?} has no EGL glue", command.name)),
        };
        body.arguments.push(argument);
    }
    Ok(body)
}

fn result_text(method: &Method, body: &Body, egl: bool) -> String {
    let display = method.command.params.iter().position(|p| p.ptype == "EGLDisplay").map(|at| param_name(&method.command.params[at]));
    let base = match &method.ret {
        Return::Unit | Return::Success => None,
        Return::Value(s) if s.rust == rust_types::BOOL => Some("result != 0".to_string()),
        Return::Value(_) => Some("result".to_string()),
        Return::Text => Some("runtime::copied_text(result)".to_string()),
        Return::Handle(kind) if egl => Some(match *kind {
            "Display" => "(!result.is_null()).then(|| Display::new(result, self))".to_string(),
            _ => format!("(!result.is_null()).then(|| {kind}::new(result, {}, self))", display.clone().unwrap_or_default()),
        }),
        Return::Handle(_) => Some("self.keep_fence(result)".to_string()),
    };
    let inner = match (&method.ret, base, body.outs.is_empty()) {
        (Return::Success, _, true) => "result != 0".to_string(),
        (Return::Success, _, false) => format!("(result != 0).then_some({})", tuple(&body.outs)),
        (_, None, true) => UNIT.to_string(),
        (_, None, false) => tuple(&body.outs),
        (_, Some(base), true) => base,
        (_, Some(base), false) => tuple(&[vec![base], body.outs.clone()].concat()),
    };
    if method.extensions.is_empty() { inner } else { format!("Some({inner})") }
}

fn reason(set: &Set, method: &Method, body: &Body) -> String {
    let what = if body.facts.is_empty() { "plain values only".to_string() } else { body.facts.join("; ") };
    format!("{}: {} takes the C types the field declares; {what}", if set.api == EGL_API { "egl.xml" } else { "gl.xml" }, method.command.name)
}

fn method_text(set: &Set, method: &Method) -> Result<String, String> {
    let egl = set.api == EGL_API;
    let body = if egl { egl_body(method)? } else { gl_body(set, method)? };
    let field = method_name(set, &method.command.name);
    let mut text = String::new();
    let _ = writeln!(text, "    {} {{", signature(set, method, false));
    if egl {
        let gate = if method.command.name.starts_with("eglDestroy") { "writing" } else { "reading" };
        let _ = writeln!(text, "        let _gate = self.{gate}();");
        if method.command.name == "eglGetError" {
            let _ = writeln!(text, "        if let Some(error) = runtime::take_refusal() {{ return error; }}");
        }
        let _ = writeln!(text, "        let Some(entry) = self.entries().{field} else {{ runtime::refuse(constants::BAD_ACCESS); {REFUSED}; }};");
    } else {
        if method.command.name == "glGetError" {
            let _ = writeln!(text, "        if let Some(error) = self.take_refusal() {{ return error; }}");
        }
        let _ = writeln!(text, "        let Some(entries) = self.enter() else {{ {REFUSED}; }};");
        if !method.extensions.is_empty() {
            let names: Vec<String> = method.extensions.iter().map(|e| format!("c\"{e}\"")).collect();
            let _ = writeln!(text, "        if !self.has_extension(&[{}]) {{ return None; }}", names.join(NAME_LIST_SEPARATOR));
            let _ = writeln!(text, "        let entry = entries.{field}?;");
        } else {
            let _ = writeln!(text, "        let Some(entry) = entries.{field} else {{ self.refuse(constants::INVALID_OPERATION); {REFUSED}; }};");
        }
        if method.draw {
            let _ = writeln!(text, "        if !self.draw_ready() {{ self.refuse(constants::INVALID_OPERATION); {REFUSED}; }}");
        }
    }
    for line in &body.before {
        let _ = writeln!(text, "        {line}");
    }
    let _ = writeln!(text, "        #[expect(unsafe_code, reason = \"{}\")]", reason(set, method, &body).replace('"', "'"));
    let _ = writeln!(text, "        // SAFETY: the entry point is the library's own for this command, of the type gl.xml or egl.xml declares; every pointer passed is to memory of ours or the caller's, as long as the command reads or writes, and lives for the call.");
    let result_binding = if matches!(method.ret, Return::Unit) { "" } else { "let result = " };
    let _ = writeln!(text, "        {result_binding}unsafe {{ entry({}) }};", body.arguments.join(NAME_LIST_SEPARATOR));
    for line in &body.after {
        let _ = writeln!(text, "        {line}");
    }
    let result = result_text(method, &body, egl);
    if result != UNIT {
        let _ = writeln!(text, "        {result}");
    }
    text.push_str("    }\n");
    Ok(text)
}

fn entries_text(set: &Set, classified: &Classified, registry: &Registry) -> Result<String, String> {
    let mut fields = String::new();
    let mut loads = String::new();
    let mut all: Vec<(String, String, String)> = classified
        .methods
        .iter()
        .map(|m| (m.command.name.clone(), method_name(set, &m.command.name), entry_type(m)))
        .collect();
    // The commands the glue calls itself, typed by their own classification (no check of theirs is needed: the glue
    // passes only its own memory).
    for (inside, _) in set.inside {
        let command = registry.commands.get(*inside).ok_or_else(|| format!("{inside}: not in the registry"))?;
        let ty = inside_type(command)?;
        all.push((command.name.clone(), method_name(set, inside), ty));
    }
    for (c_name, field, ty) in &all {
        // (Entries is the crate's own: each field too.)
        let _ = writeln!(fields, "    pub(crate) {field}: Option<{ty}>,");
        let _ = writeln!(
            loads,
            "            {field}: {{\n                let address = load(c\"{c_name}\");\n                #[expect(unsafe_code, reason = \"{}: the address the library gives for {c_name} is of the C signature the registry declares, or null\")]\n                // SAFETY: a function pointer and a data pointer have the same size on the targets EGL runs on, and null is None.\n                unsafe {{ core::mem::transmute::<*const c_void, Option<{ty}>>(address) }}\n            }},",
            if set.api == EGL_API { "egl.xml" } else { "gl.xml" }
        );
    }
    let mut text = String::new();
    let _ = writeln!(text, "/// The library's entry points, each null when the library gives none.\npub(crate) struct Entries {{\n{fields}}}\n");
    let _ = writeln!(
        text,
        "impl Entries {{\n    /// Asks the library for every entry point by name.\n    pub(crate) fn load(load: impl Fn(&core::ffi::CStr) -> *const c_void) -> Entries {{\n        Entries {{\n{loads}        }}\n    }}\n}}"
    );
    Ok(text)
}

/// Returns the C type of a command the glue calls itself.
fn inside_type(command: &super::registry::Command) -> Result<String, String> {
    let param = |p: &Param| -> Result<String, String> {
        if p.pointers == 0 {
            return super::classify_scalar(&p.ptype).map(|s| s.c.to_string()).ok_or_else(|| format!("{}: {}", command.name, p.ptype));
        }
        Ok(if p.is_const { READ_BYTES.to_string() } else { ANY_POINTER.to_string() })
    };
    let params: Result<Vec<String>, String> = command.params.iter().map(param).collect();
    let ret = match (command.ret.pointers, command.ret.ptype.as_str()) {
        (1, c_types::VOID) | (0, "EGLContext" | "EGLSurface") | (0, "__eglMustCastToProperFunctionPointerType") => " -> *mut c_void".to_string(),
        (0, ptype) => format!(" -> {}", super::classify_scalar(ptype).map(|s| s.c).ok_or_else(|| format!("{}: returns {ptype}", command.name))?),
        _ => return Err(format!("{}: return", command.name)),
    };
    Ok(format!("unsafe extern \"system\" fn({}){ret}", params?.join(NAME_LIST_SEPARATOR)))
}

fn forced_text(set: &Set) -> String {
    let mut text = String::new();
    for command in set.commands.iter().filter(|c| set.forms.iter().any(|(fc, _, form)| fc == *c && *form == super::sets::Form::AttributeList)) {
        let pairs: Vec<String> = set
            .forced
            .iter()
            .filter(|f| f.command == *command)
            .map(|f| format!("(constants::{}, constants::{})", value_name(set, f.attribute), value_name(set, f.value)))
            .collect();
        let reasons: Vec<&str> = set.forced.iter().filter(|f| f.command == *command).map(|f| f.reason).collect();
        if !reasons.is_empty() {
            let _ = writeln!(text, "/// Forced into {command}'s attribute list: {}.", reasons.join("; "));
        } else {
            let _ = writeln!(text, "/// Forced into {command}'s attribute list: nothing.");
        }
        let _ = writeln!(text, "const FORCED_{}: &[(i32, i32)] = &[{}];", names::snake_case(command).to_ascii_uppercase(), pairs.join(NAME_LIST_SEPARATOR));
    }
    text
}

fn write_calls(set: &Set, classified: &Classified, registry: &Registry) -> Result<String, String> {
    let mut text = header(set);
    let _ = writeln!(text, "//! Every command of the set as a safe method: the checks of its parameters' kinds, then one call of its entry point.\n");
    let interface = format!("wcontainers_{}", names::crate_name(set.folder));
    let _ = writeln!(text, "use core::ffi::c_void;\n");
    let _ = writeln!(text, "use {interface}::constants;");
    if set.api == EGL_API {
        let _ = writeln!(text, "\nuse crate::{{Config, Context, Display, Library, Surface, runtime}};\n");
        text.push_str(&forced_text(set));
        text.push(LINE_END);
    } else {
        let _ = writeln!(text, "use {interface}::{{CompressedPixelUnpack, PixelPack, PixelUnpack}};\n\nuse crate::{{Fence, OpenGlEsContext, runtime}};\n");
    }
    text.push_str(&entries_text(set, classified, registry)?);
    text.push(LINE_END);
    let (implementor, kinds) = if set.api == EGL_API {
        ("Library", "    type Config = Config;\n    type Context = Context;\n    type Display = Display;\n    type Surface = Surface;\n\n    fn load(folder: Option<&std::path::Path>) -> Option<Self> {\n        Library::open(folder)\n    }\n")
    } else {
        ("OpenGlEsContext", "    type Fence = Fence;\n")
    };
    let _ = writeln!(text, "impl {interface}::{} for {implementor} {{\n{kinds}", set.top);
    for method in &classified.methods {
        text.push_str(&method_text(set, method)?);
        text.push(LINE_END);
    }
    for composed in set.composed {
        let _ = writeln!(text, "    fn {}(&self, target: u32, offset: i64, data: &mut [u8]) -> bool {{\n        self.{}_inside(target, offset, data)\n    }}\n", composed.name, composed.name);
    }
    if text.ends_with("\n\n") {
        text.pop();
    }
    text.push_str("}\n");
    Ok(text)
}

// ----- The conformance suite: every method called, generic over the traits. -----

fn sample(scalar: &Scalar, seed: &str) -> String {
    match scalar.rust {
        rust_types::BOOL => format!("{seed}.is_multiple_of(2)"),
        rust_types::F32 => format!("pick(&FLOATS, {seed})"),
        rust_types::I64 => format!("pick(&SIZES, {seed})"),
        rust_types::U64 => format!("pick(&SIZES, {seed}).unsigned_abs()"),
        rust_types::U32 => format!("pick(&WORDS, {seed})"),
        rust_types::I32 => format!("pick(&NUMBERS, {seed})"),
        other => format!("pick(&NUMBERS, {seed}) as {other}"),
    }
}

fn suite_call(set: &Set, method: &Method) -> String {
    let mut prepared = Vec::new();
    let mut arguments = Vec::new();
    for (index, (part, param)) in method.parts.iter().zip(&method.command.params).enumerate() {
        let name = param_name(param);
        let seed = format!("seed.wrapping_add({index})");
        let argument = match part {
            // A wait of no time: a picked timeout could wait for ever on a fence whose commands are never flushed.
            Part::Value(_) if method.command.name == "glClientWaitSync" && param.name == "timeout" => "0".to_string(),
            Part::Value(s) => sample(s, &seed),
            Part::Handle { .. } => "fence".to_string(),
            Part::SliceIn { elem, .. } | Part::BoundedIn { elem, .. } => {
                prepared.push(format!("let {name} = vec![{}; length({seed})];", zero(elem)));
                format!("&{name}")
            }
            Part::SliceOut { elem, .. } | Part::GuardedOut { elem, .. } => {
                prepared.push(format!("let mut {name} = vec![{}; length({seed})];", zero(elem)));
                format!("&mut {name}")
            }
            Part::TextIn => "c\"name\"".to_string(),
            Part::TextsIn { lengths: Some(_), .. } => "&[b\"void main() {}\".as_slice()]".to_string(),
            Part::TextsIn { lengths: None, .. } => "&[c\"name\"]".to_string(),
            Part::BytesIn => {
                prepared.push(format!("let {name} = vec![0_u8; length({seed})];"));
                format!("&{name}")
            }
            Part::PixelUnpack { .. } => {
                prepared.push(format!("let {name} = vec![0_u8; length({seed})];"));
                format!("if {seed}.is_multiple_of(3) {{ PixelUnpack::Offset(0) }} else {{ PixelUnpack::Bytes(&{name}) }}")
            }
            Part::PixelPack { .. } => {
                prepared.push(format!("let mut {name} = vec![0_u8; length({seed})];"));
                format!("if {seed}.is_multiple_of(3) {{ PixelPack::Offset(0) }} else {{ PixelPack::Bytes(&mut {name}) }}")
            }
            Part::CompressedUnpack => {
                prepared.push(format!("let {name} = vec![0_u8; length({seed})];"));
                format!("if {seed}.is_multiple_of(3) {{ CompressedPixelUnpack::Offset {{ offset: 0, size: 16 }} }} else {{ CompressedPixelUnpack::Bytes(&{name}) }}")
            }
            Part::ArrayBufferOffset | Part::ElementBufferOffset => format!("pick(&SIZES, {seed}).unsigned_abs()"),
            Part::OptionalBytes { .. } => {
                prepared.push(format!("let {name} = vec![0_u8; length({seed})];"));
                format!("({seed}.is_multiple_of(2)).then_some({name}.as_slice())")
            }
            Part::CountOf { .. } | Part::SingleOut(_) | Part::LengthsOf { .. } | Part::SizeOf { .. } | Part::WrittenOf | Part::NullOnly => continue,
            Part::AttributeList | Part::HandlesOut { .. } => "compile_error!(\"EGL form\")".to_string(),
        };
        arguments.push(argument);
    }
    let bind = if return_type(method).is_some() { "let _ = " } else { "" };
    let call = format!("{bind}gl.{}({});", method_name(set, &method.command.name), arguments.join(NAME_LIST_SEPARATOR));
    if prepared.is_empty() { format!("            {call}\n") } else { format!("            {{\n                {}\n                {call}\n            }}\n", prepared.join("\n                ")) }
}

fn zero(elem: &Scalar) -> &'static str {
    match elem.rust {
        rust_types::BOOL => "false",
        rust_types::F32 => "0.0_f32",
        rust_types::I64 => "0_i64",
        rust_types::U64 => "0_u64",
        rust_types::U32 => "0_u32",
        rust_types::U8 => "0_u8",
        _ => "0_i32",
    }
}

/// The handle kinds a set's methods take or make: the trait's associated types.
fn kinds_of(classified: &Classified) -> BTreeSet<&'static str> {
    classified
        .methods
        .iter()
        .flat_map(|m| {
            m.parts
                .iter()
                .filter_map(|p| match p {
                    Part::Handle { kind, .. } | Part::HandlesOut { kind, .. } => Some(*kind),
                    _ => None,
                })
                .chain(match m.ret {
                    Return::Handle(kind) => Some(kind),
                    _ => None,
                })
        })
        .collect()
}

/// The methods of the set's trait the suite counts and calls: the generated ones, then the composed ones.
fn method_count(set: &Set, classified: &Classified) -> usize {
    classified.methods.len() + set.composed.len()
}

/// The suite's wrapper `name` of the set's trait: every call that reaches a method of the wrapped implementation is
/// counted by the method's place in the trait, so the fuzzing counts calls that reached each method, not the numbers
/// it picked. The composed methods are counted too, at the places after the generated ones.
fn write_counted(set: &Set, classified: &Classified, name: &str) -> String {
    let inner = if set.api == "egl" { "E" } else { "G" };
    let mut text = String::new();
    let _ = writeln!(text, "\n/// An implementation of `{}` whose every call that reaches one of the wrapped implementation's methods is counted,\n/// by the method's place in the trait.", set.top);
    let _ = writeln!(text, "pub struct {name}<'a, {inner}> {{\n    inner: &'a {inner},\n    calls: Vec<std::cell::Cell<u64>>,\n}}\n");
    let _ = writeln!(
        text,
        "impl<'a, {inner}> {name}<'a, {inner}> {{\n    /// `inner` with no call counted.\n    pub fn new(inner: &'a {inner}) -> Self {{\n        {name} {{ inner, calls: (0..{}).map(|_| std::cell::Cell::new(0)).collect() }}\n    }}\n\n    fn reached(&self, at: usize) {{\n        if let Some(count) = self.calls.get(at) {{\n            count.set(count.get() + 1);\n        }}\n    }}\n\n    /// The calls that reached each method, by its place in the trait.\n    pub fn calls(&self) -> Vec<u64> {{\n        self.calls.iter().map(std::cell::Cell::get).collect()\n    }}\n}}\n",
        method_count(set, classified)
    );
    let _ = writeln!(text, "impl<{inner}: {}> {} for {name}<'_, {inner}> {{", set.top, set.top);
    for kind in kinds_of(classified) {
        let _ = writeln!(text, "    type {kind} = {inner}::{kind};");
    }
    if set.api == "egl" {
        let _ = writeln!(text, "\n    /// A wrapper is made only of a library already loaded.\n    fn load(_folder: Option<&std::path::Path>) -> Option<Self> {{\n        None\n    }}");
    }
    for (at, method) in classified.methods.iter().enumerate() {
        let arguments: Vec<String> = method.parts.iter().zip(&method.command.params).filter(|(part, _)| trait_type(part).is_some()).map(|(_, param)| param_name(param)).collect();
        // Clippy does not count a trait implementation's parameters: no expectation here.
        text.push('\n');
        let _ = writeln!(text, "    {} {{\n        self.reached({at});\n        self.inner.{}({})\n    }}", signature(set, method, true), method_name(set, &method.command.name), arguments.join(", "));
    }
    for (at, composed) in (classified.methods.len()..).zip(set.composed) {
        let _ = writeln!(text, "\n    fn {0}(&self, target: u32, offset: i64, data: &mut [u8]) -> bool {{\n        self.reached({at});\n        self.inner.{0}(target, offset, data)\n    }}", composed.name);
    }
    text.push_str("}\n");
    text
}

/// The suite's test implementation `name` of the set's trait, for the suite's own tests: every call logs the method's
/// name and each argument as the suite's `Shown` writes it, and answers its return type's default. A test of the calls
/// the fuzzing makes reads what each method was given from it.
fn write_logged(set: &Set, classified: &Classified, name: &str) -> String {
    let mut text = String::new();
    let _ = writeln!(
        text,
        "\n/// An implementation of `{}` for the suite's own tests: every call logs the method's name and its arguments (as\n/// `Shown` writes them, each after a bar), and answers its return type's default.\n#[cfg(test)]\n#[derive(Default)]\nstruct {name} {{\n    log: std::cell::RefCell<Vec<String>>,\n}}\n",
        set.top
    );
    let _ = writeln!(
        text,
        "#[cfg(test)]\nimpl {name} {{\n    fn logged(&self, method: &str, arguments: &[String]) {{\n        self.log.borrow_mut().push(std::iter::once(method).chain(arguments.iter().map(String::as_str)).collect::<Vec<_>>().join(\" | \"));\n    }}\n\n    /// The calls logged since the last taken, each its method's name and its arguments.\n    fn taken(&self) -> Vec<String> {{\n        self.log.take()\n    }}\n}}\n"
    );
    let _ = writeln!(text, "#[cfg(test)]\nimpl {} for {name} {{", set.top);
    for kind in kinds_of(classified) {
        // (A number, so that a test tells the handles it gives apart.)
        let _ = writeln!(text, "    type {kind} = usize;");
    }
    let body = |method: &str, arguments: &[String], ret: Option<&str>| {
        let shown: Vec<String> = arguments.iter().map(|argument| format!("{argument}.shown()")).collect();
        let answer = ret.map(|ret| format!("\n        <{ret}>::default()")).unwrap_or_default();
        format!("{{\n        self.logged(\"{method}\", &[{}]);{answer}\n    }}", shown.join(", "))
    };
    for method in &classified.methods {
        let arguments: Vec<String> = method.parts.iter().zip(&method.command.params).filter(|(part, _)| trait_type(part).is_some()).map(|(_, param)| param_name(param)).collect();
        let name = method_name(set, &method.command.name);
        let _ = writeln!(text, "\n    {} {}", signature(set, method, true), body(&name, &arguments, return_type(method).as_deref()));
    }
    for composed in set.composed {
        let arguments = ["target", "offset", "data"].map(str::to_string);
        let _ = writeln!(text, "\n    fn {}(&self, target: u32, offset: i64, data: &mut [u8]) -> bool {}", composed.name, body(composed.name, &arguments, Some("bool")));
    }
    text.push_str("}\n");
    text
}

/// The suite's lying wrapper of the set's trait: an implementation that forwards every call to the one it holds, but
/// those of the method its lie (`Dropped`) names, which reach nothing and answer their return type's default. The
/// suite's own tests run each suite function over one, which the function must refuse.
fn write_dropping(set: &Set, classified: &Classified) -> String {
    let mut text = String::new();
    let _ = writeln!(
        text,
        "\n/// An implementation of `{0}` that forwards every call to `G`, but those of the method `L` names: they reach nothing and\n/// answer their return type's default. A lie each suite function must refuse.\npub struct Dropping<G, L> {{\n    inner: G,\n    lie: core::marker::PhantomData<L>,\n}}\n\nimpl<G, L> Dropping<G, L> {{\n    /// The implementation it forwards to.\n    pub fn inner(&self) -> &G {{\n        &self.inner\n    }}\n}}\n\nimpl<E: wcontainers_egl::Egl, G: OnEgl<E>, L: Dropped> OnEgl<E> for Dropping<G, L> {{\n    fn new(egl: &E, display: &E::Display, context: &E::Context, draw: Option<&E::Surface>, read: Option<&E::Surface>) -> Option<Self> {{\n        G::new(egl, display, context, draw, read).map(|inner| Dropping {{ inner, lie: core::marker::PhantomData }})\n    }}\n}}\n",
        set.top
    );
    let _ = writeln!(text, "impl<G: {0}, L: Dropped> {0} for Dropping<G, L> {{", set.top);
    for kind in kinds_of(classified) {
        let _ = writeln!(text, "    type {kind} = G::{kind};");
    }
    // A dropped extension command (its answer `Option<()>`) answers the lie's ANSWER; every string answered passes
    // through `hidden`, which hides the lie's HIDDEN extensions' names.
    let body = |method: &str, arguments: &[String], ret: Option<&str>| {
        let dropped = match ret {
            None => "return;".to_string(),
            Some("Option<()>") => "return L::ANSWER;".to_string(),
            Some(ret) => format!("return <{ret}>::default();"),
        };
        let forwarded = format!("self.inner.{method}({})", arguments.join(", "));
        let forwarded = if ret == Some("Option<Vec<u8>>") { format!("hidden({forwarded}, L::HIDDEN)") } else { forwarded };
        format!("{{\n        if L::METHOD == \"{method}\" {{\n            {dropped}\n        }}\n        {forwarded}\n    }}")
    };
    for method in &classified.methods {
        let arguments: Vec<String> = method.parts.iter().zip(&method.command.params).filter(|(part, _)| trait_type(part).is_some()).map(|(_, param)| param_name(param)).collect();
        let name = method_name(set, &method.command.name);
        let _ = writeln!(text, "\n    {} {}", signature(set, method, true), body(&name, &arguments, return_type(method).as_deref()));
    }
    for composed in set.composed {
        let arguments = ["target", "offset", "data"].map(str::to_string);
        let _ = writeln!(text, "\n    fn {}(&self, target: u32, offset: i64, data: &mut [u8]) -> bool {}", composed.name, body(composed.name, &arguments, Some("bool")));
    }
    text.push_str("}\n");
    text
}

fn write_suite(set: &Set, classified: &Classified, egl: Option<(&Set, &Classified)>, template: &str) -> String {
    let mut calls = String::new();
    for (index, method) in classified.methods.iter().enumerate() {
        let _ = write!(calls, "        {index} => ");
        let text = suite_call(set, method);
        let _ = writeln!(calls, "{{\n{text}        }}");
    }
    // Each composed method (a target, an offset and the caller's bytes), after the generated ones.
    for (at, composed) in (classified.methods.len()..).zip(set.composed) {
        let _ = writeln!(
            calls,
            "        {at} => {{\n            let mut data = vec![0_u8; pick(&LENGTHS, seed.wrapping_add(2))];\n            let _ = gl.{}(pick(&WORDS, seed.wrapping_add(0)), pick(&SIZES, seed.wrapping_add(1)), &mut data);\n        }}",
            composed.name
        );
    }
    // Each extension's command, called with the context naming none of its extensions, must answer None; and each
    // command's own lie (it answers while its extensions are hidden), with the run that must refuse it by its name.
    let mut gated = String::new();
    let (mut lies, mut runs) = (String::new(), String::new());
    for method in classified.methods.iter().filter(|m| !m.extensions.is_empty()) {
        let names: Vec<String> = method.extensions.iter().map(|e| format!("\"{e}\"")).collect();
        let name = method_name(set, &method.command.name);
        let lie: String = name.split('_').map(|word| word[..1].to_uppercase() + &word[1..]).collect();
        let _ = writeln!(
            lies,
            "\n    /// {} answers while {} is hidden.\n    pub struct {lie};\n\n    impl super::Dropped for {lie} {{\n        const METHOD: &'static str = \"{name}\";\n        const ANSWER: Option<()> = Some(());\n        const HIDDEN: &'static [&'static str] = &[{}];\n    }}",
            method.command.name,
            method.extensions.join(" and "),
            names.join(", ")
        );
        let _ = writeln!(
            runs,
            "    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| extensions_answer_only_when_named::<E, Dropping<G, command_lies::{lie}>>(folder)));\n    if panicked_naming(refused, \"{name}\") {{\n        refused_by_name.push(\"{name}\");\n    }}"
        );
        let call = suite_call(set, method).replace("let _ = gl.", "let answered = gl.").replace(");\n", ").is_some();\n");
        let call = call.trim_end().trim_start_matches(' ').to_string();
        let call = call.strip_prefix(BLOCK_OPEN).and_then(|c| c.strip_suffix(BLOCK_CLOSE)).map_or(call.clone(), |inner| inner.trim().to_string());
        let _ = writeln!(
            gated,
            "    {{\n        {}\n        calls.push((\"{}\", &[{}], answered));\n    }}",
            call.replace("\n                ", "\n        "),
            method_name(set, &method.command.name),
            names.join(", ")
        );
    }
    let count = method_count(set, classified);
    let mut text = header(set);
    text.push_str(template);
    text.push_str(&write_counted(set, classified, "CountedGl"));
    text.push_str(&write_logged(set, classified, "LoggedGl"));
    text.push_str(&write_dropping(set, classified));
    if let Some((egl_set, egl_classified)) = egl {
        text.push_str(&write_counted(egl_set, egl_classified, "CountedEgl"));
        let _ = writeln!(text, "\n/// The EGL methods of the trait (the counting wrapper's places).\npub const EGL_TRAIT_METHODS: usize = {};", method_count(egl_set, egl_classified));
    }
    let _ = writeln!(
        text,
        "\n/// Calls each extension's command: for each, its name, its extensions and whether it answered.\nfn extension_calls<G: OpenGlEs>(gl: &G) -> Vec<ExtensionCall> {{\n    let seed = 0_usize;\n    let mut calls: Vec<ExtensionCall> = Vec::new();\n{gated}    calls\n}}"
    );
    let _ = writeln!(
        text,
        "\n/// Each extension command's own lie: the command answers while the context names none of its extensions (they are\n/// hidden).\npub mod command_lies {{{lies}}}\n\n/// `extensions_answer_only_when_named` over each extension command's own lie (`command_lies`): the commands whose lie\n/// was refused by a panic naming that command.\npub fn commands_refused<E: Egl, G: OnEgl<E>>(folder: Option<&Path>) -> Vec<&'static str> {{\n    let mut refused_by_name = Vec::new();\n{runs}    refused_by_name\n}}"
    );
    let _ = writeln!(
        text,
        "\n/// The number of the trait's methods, each of which `call_one` calls (glClientWaitSync with a timeout of 0: a picked one\n/// could wait for ever).\npub const METHODS: usize = {count};\n\n/// Calls the trait's method numbered `which`, with arguments picked by `seed`.\nfn call_one<G: OpenGlEs>(gl: &G, fence: &G::Fence, which: usize, seed: usize) {{\n    match which {{\n{calls}        _ => {{}}\n    }}\n}}"
    );
    text
}

// ----- The arguments test (tests/arguments.rs) and the calling glues' plant lists. -----

/// A value of its own for argument `at` of method `index` (each of a method's distinct, none zero or one, all below the
/// room every byte range is given), in Rust and as the stand-in logs it. A flag is the one of `variant` (`flag_value`).
fn own_value(method: &Method, scalar: &Scalar, index: usize, at: usize, variant: usize) -> (String, String) {
    let number = 1001 + 100 * (index % 60) + at;
    match scalar.rust {
        "bool" => {
            let flag = flag_value(flag_rank(method, at), variant);
            (flag.to_string(), u8::from(flag).to_string())
        }
        "f32" | "f64" => (format!("{number}.5"), format!("{number}.5")),
        // The set's plain values are 32 and 64 bits wide (no byte or short is a value parameter of its commands).
        _ => (number.to_string(), number.to_string()),
    }
}

/// Whether the parameter at `at` is a flag passed as a value.
fn is_flag(part: &Part) -> bool {
    matches!(part, Part::Value(scalar) if scalar.rust == "bool")
}

/// The flags before the parameter at `at`: its place among the method's flags.
fn flag_rank(method: &Method, at: usize) -> usize {
    method.parts.iter().take(at).filter(|part| is_flag(part)).count()
}

/// The bits that number each of `flags` flags apart (the bits of the largest number, `flags - 1`): at least one.
fn flag_bits(flags: usize) -> usize {
    usize::try_from(usize::BITS - flags.saturating_sub(1).leading_zeros()).unwrap_or(1).max(1)
}

/// The calls a method is made with: one, or two per bit numbering its flags apart, so that any two of its flags differ
/// in some call and each flag is false in one and true in another (two flags can never all differ in one call).
fn variants(method: &Method) -> usize {
    let flags = method.parts.iter().filter(|part| is_flag(part)).count();
    if flags == 0 { 1 } else { 2 * flag_bits(flags) }
}

/// The flag of rank `rank` in call `variant`: bit `variant / 2` of its rank, flipped in every second call.
fn flag_value(rank: usize, variant: usize) -> bool {
    ((rank >> (variant / 2)) & 1 == 1) != variant.is_multiple_of(2)
}

/// Element `element` of the values argument `at` of method `index` is given: one of its own (a flag both ways, no
/// number zero), in Rust and as the stand-in logs it (a float as its bits).
fn element_value(scalar: &Scalar, index: usize, at: usize, element: usize) -> Result<(String, String), String> {
    let number = 1 + 37 * index + 7 * at + element;
    Ok(match scalar.rust {
        "bool" => {
            let (text, shown) = if element.is_multiple_of(2) { ("true", "1") } else { ("false", "0") };
            (text.to_string(), shown.to_string())
        }
        "u8" => {
            let byte = number % 251 + 1;
            (format!("{byte}_u8"), byte.to_string())
        }
        "f32" => {
            let value = f32::from(u16::try_from(number).map_err(|_| format!("element {number} past a float's exact range"))?) + 0.5;
            (format!("{value}_f32"), format!("0x{:x}", value.to_bits()))
        }
        "i32" | "u32" | "i64" | "u64" => (format!("{number}_{}", scalar.rust), number.to_string()),
        other => return Err(format!("no element value of {other}")),
    })
}

/// The values given for argument `at` of method `index`: `given` of their own, then zeros up to `logged_count` (the
/// values the stand-in reads), as a Rust vector and as the stand-in logs them.
fn given_values(elem: &Scalar, index: usize, at: usize, given: usize, logged_count: usize) -> Result<(String, String), String> {
    let mut rust = Vec::new();
    let mut log = Vec::new();
    for element in 0..logged_count {
        let (text, shown) = element_value(elem, index, at, element)?;
        if element < given {
            rust.push(text);
            log.push(shown);
        } else {
            log.push(zero_logged(elem).to_string());
        }
    }
    Ok((format!("vec![{}]", rust.join(", ")), format!("[{}]", log.join(","))))
}

/// The stand-in's zero of an element as it logs it.
fn zero_logged(elem: &Scalar) -> &'static str {
    if elem.rust == "f32" { "0x0" } else { "0" }
}

/// A pixel transfer's width, height and depth here: each its own, none zero or one, so that two exchanged or one made a
/// constant is seen.
const PIXEL_WIDTH: usize = 2;
const PIXEL_HEIGHT: usize = 3;
const PIXEL_DEPTH: usize = 4;
/// The bytes of one RGBA byte pixel.
const RGBA_BYTES: usize = 4;

/// The bytes a transfer of PIXEL_WIDTH by PIXEL_HEIGHT (by PIXEL_DEPTH) RGBA bytes reaches with the stand-in's pixel
/// store state (rows of 8 bytes, which every alignment keeps): every row but the last whole, then the last's pixels.
fn pixel_bytes(three: bool) -> usize {
    let rows = PIXEL_HEIGHT * if three { PIXEL_DEPTH } else { 1 };
    rows * PIXEL_WIDTH * RGBA_BYTES
}

/// The values a pixel transfer's parameters take so that the transfer is one the glue sizes: PIXEL_WIDTH by
/// PIXEL_HEIGHT (by PIXEL_DEPTH) of RGBA bytes, within the room given.
fn pixel_value(method: &Method, at: usize) -> Option<(String, String)> {
    let value = |text: &str, logged: &str| Some((text.to_string(), logged.to_string()));
    for part in &method.parts {
        let (width, height, depth, format, type_) = match part {
            Part::PixelUnpack { width, height, depth, format, type_ } => (*width, *height, *depth, *format, *type_),
            Part::PixelPack { width, height, format, type_ } => (*width, *height, None, *format, *type_),
            _ => continue,
        };
        if at == width {
            return value(&PIXEL_WIDTH.to_string(), &PIXEL_WIDTH.to_string());
        }
        if at == height {
            return value(&PIXEL_HEIGHT.to_string(), &PIXEL_HEIGHT.to_string());
        }
        if Some(at) == depth {
            return value(&PIXEL_DEPTH.to_string(), &PIXEL_DEPTH.to_string());
        }
        if at == format {
            return value("constants::RGBA", "6408");
        }
        if at == type_ {
            return value("constants::UNSIGNED_BYTE", "5121");
        }
    }
    None
}

/// The length of the slice at `at`: its count's multiplier times 2 for the method's first counted slice, 3 for its
/// second and so on, so that no two counts of a call are equal (and none is zero or one).
fn slice_length(method: &Method, at: usize) -> usize {
    method
        .parts
        .iter()
        .filter_map(|part| match part {
            Part::CountOf { slice, multiplier, .. } => Some((*slice, *multiplier)),
            _ => None,
        })
        .enumerate()
        .find_map(|(rank, (slice, multiplier))| (slice == at).then_some((2 + rank) * multiplier))
        .unwrap_or(2)
}

/// The most values a guarded out parameter is given here: more than one, so that every value copied back is checked.
const GUARDED_GIVEN: usize = 4;

/// The line the stand-in must log for a call, as a Rust expression: its words, and the parts known only when the test
/// runs (a byte range's hash).
struct Logged {
    text: String,
    runtime: Vec<String>,
}

impl Logged {
    fn word(&mut self, word: &str) {
        self.text.push(' ');
        self.text.push_str(&word.replace('{', "{{").replace('}', "}}"));
    }

    fn at_runtime(&mut self, expression: String) {
        self.text.push_str(" {}");
        self.runtime.push(expression);
    }

    fn expression(&self) -> String {
        if self.runtime.is_empty() {
            format!("{:?}", self.text.replace("{{", "{").replace("}}", "}"))
        } else {
            format!("&format!({:?}, {})", self.text, self.runtime.join(", "))
        }
    }
}

/// What the method gives back, checked against what the stand-in logged it wrote and returned: the statements after
/// the call, binding `answer`.
fn given_back_checks(method: &Method, outs_checked: &[String]) -> String {
    let command = &method.command.name;
    let (base, _) = return_parts(method);
    let singles: Vec<usize> = method.parts.iter().enumerate().filter(|(_, part)| matches!(part, Part::SingleOut(_))).map(|(at, _)| at).collect();
    let mut names = Vec::new();
    let mut checks = Vec::new();
    if base.is_some() {
        names.push("returned".to_string());
        checks.push(match &method.ret {
            Return::Text => format!("calls.returned_text({command:?}, returned.as_deref());"),
            Return::Handle(_) => format!("calls.returned_handle({command:?}, returned.is_some());"),
            _ => format!("calls.returned({command:?}, &returned);"),
        });
    }
    for at in &singles {
        names.push(format!("out_{at}"));
        checks.push(format!("calls.wrote({command:?}, {at}, &[out_{at}]);"));
    }
    checks.extend(outs_checked.iter().cloned());
    let bind = match names.len() {
        0 => String::new(),
        1 => format!("let {} = answer;", names[0]),
        _ => format!("let ({}) = answer;", names.join(", ")),
    };
    let inner = [bind].into_iter().chain(checks).filter(|line| !line.is_empty()).collect::<Vec<_>>().join("\n        ");
    if method.extensions.is_empty() {
        inner
    } else {
        let failed = format!("calls.failed(\"{command} answered None with its extensions named\");");
        if names.is_empty() {
            format!("if answer.is_none() {{ {failed} }}\n        {inner}")
        } else {
            format!("if let Some(answer) = answer {{\n        {inner}\n        }} else {{\n            {failed}\n        }}")
        }
    }
}

/// One method's call with arguments of its own, the line the stand-in must log for it checked, then everything it
/// gives back checked against what the stand-in wrote and returned.
fn argument_call(set: &Set, method: &Method, index: usize, variant: usize, refused: bool) -> Result<String, String> {
    let command = &method.command.name;
    let mut prepared = Vec::new();
    let mut arguments = Vec::new();
    let mut outs_checked = Vec::new();
    let mut logged = Logged { text: command.clone(), runtime: Vec::new() };
    let texts = [format!("first text of {index}"), format!("the second text of {index}")];
    for (at, (part, param)) in method.parts.iter().zip(&method.command.params).enumerate() {
        let name = param_name(param);
        let values = |elem: &Scalar, given: usize, logged_count: usize| given_values(elem, index, at, given, logged_count);
        let argument = match part {
            Part::Value(scalar) => {
                let (text, log) = pixel_value(method, at).unwrap_or_else(|| own_value(method, scalar, index, at, variant));
                logged.word(&log);
                Some(text)
            }
            Part::Handle { .. } => {
                prepared.push(format!("let {name} = fence(gl);"));
                logged.word(FENCE_MADE);
                Some(format!("&{name}"))
            }
            Part::CountOf { slice, multiplier, .. } => {
                logged.word(&(slice_length(method, *slice) / multiplier).to_string());
                None
            }
            Part::SliceIn { elem } => {
                let length = slice_length(method, at);
                let (given, log) = values(elem, length, length)?;
                prepared.push(format!("let {name} = {given};"));
                logged.word(&log);
                Some(format!("&{name}"))
            }
            Part::BoundedIn { elem, most } => {
                let (given, log) = values(elem, 2.min(*most), *most)?;
                prepared.push(format!("let {name} = {given};"));
                logged.word(&log);
                Some(format!("&{name}"))
            }
            Part::SliceOut { elem } => {
                prepared.push(format!("let mut {name} = vec![{}; {}];", zero(elem), slice_length(method, at)));
                logged.word("p");
                outs_checked.push(format!("calls.wrote({command:?}, {at}, &{name});"));
                Some(format!("&mut {name}"))
            }
            Part::GuardedOut { elem, guard, .. } => {
                prepared.push(format!("let mut {name} = vec![{}; {}];", zero(elem), GUARDED_GIVEN.min(*guard)));
                logged.word("p");
                outs_checked.push(format!("calls.wrote({command:?}, {at}, &{name});"));
                Some(format!("&mut {name}"))
            }
            Part::TextIn => {
                // (No method takes two texts: a second would be given the same text, which write_plants refuses.)
                logged.word(&format!("'{}'", texts[0]));
                Some(format!("c{:?}", texts[0]))
            }
            Part::TextsIn { lengths: Some(_) } => {
                logged.word(&format!("['{}','{}']", texts[0], texts[1]));
                Some(format!("&[b{:?}.as_slice(), b{:?}.as_slice()]", texts[0], texts[1]))
            }
            Part::TextsIn { lengths: None } => {
                logged.word(&format!("['{}','{}']", texts[0], texts[1]));
                Some(format!("&[c{:?}, c{:?}]", texts[0], texts[1]))
            }
            Part::LengthsOf { .. } => {
                logged.word(&format!("[{},{}]", texts[0].len(), texts[1].len()));
                None
            }
            Part::BytesIn => {
                let (given, _) = values(&U8, slice_length(method, at), slice_length(method, at))?;
                prepared.push(format!("let {name}: Vec<u8> = {given};"));
                logged.at_runtime(format!("bytes(&{name})"));
                Some(format!("&{name}"))
            }
            Part::PixelUnpack { .. } => {
                prepared.push(format!("let {name} = patterned(ROOM, {});", index * 16 + at));
                let three = matches!(part, Part::PixelUnpack { depth: Some(_), .. });
                logged.at_runtime(format!("bytes(&{name}[..{}])", pixel_bytes(three)));
                Some(format!("PixelUnpack::Bytes(&{name})"))
            }
            Part::PixelPack { .. } => {
                prepared.push(format!("let mut {name} = vec![0_u8; ROOM];"));
                logged.word("p");
                outs_checked.push(format!("calls.wrote_bytes({command:?}, {at}, &{name});"));
                Some(format!("PixelPack::Bytes(&mut {name})"))
            }
            Part::CompressedUnpack => {
                prepared.push(format!("let {name} = patterned(COMPRESSED, {});", index * 16 + at));
                logged.at_runtime(format!("bytes(&{name})"));
                Some(format!("CompressedPixelUnpack::Bytes(&{name})"))
            }
            Part::SizeOf { .. } => {
                logged.word(&COMPRESSED.to_string());
                None
            }
            Part::ArrayBufferOffset | Part::ElementBufferOffset => {
                logged.word("16");
                Some("16".to_string())
            }
            Part::OptionalBytes { size } => {
                let size_param = &method.command.params[*size];
                let scalar = super::classify_scalar(&size_param.ptype).ok_or_else(|| format!("{command}: the size is no number"))?;
                let (size_value, _) = own_value(method, &scalar, index, *size, variant);
                prepared.push(format!("let {name} = patterned(ROOM, {});", index * 16 + at));
                logged.at_runtime(format!("bytes(&{name}[..{size_value}])"));
                Some(format!("Some({name}.as_slice())"))
            }
            Part::SingleOut(_) => {
                logged.word("p");
                None
            }
            Part::AttributeList | Part::HandlesOut { .. } | Part::WrittenOf | Part::NullOnly => return Err(format!("{command}: an EGL form at parameter {at}")),
        };
        arguments.extend(argument);
    }
    let call = format!("gl.{}({})", method_name(set, command), arguments.join(", "));
    let mut text = String::from("    {\n");
    for line in &prepared {
        let _ = writeln!(text, "        {line}");
    }
    // glGetError answers the glue's own refusal first, if one is pending: called twice, the second reaches the library.
    if command == "glGetError" {
        let _ = writeln!(text, "        let _ = {call};");
    }
    let has_answer = return_type(method).is_some();
    let _ = writeln!(text, "        {}{call};", if has_answer { "let answer = " } else { "" });
    if refused {
        // (Only an extension's command is called so: its answer an Option.)
        let _ = writeln!(text, "        calls.not_reached({command:?});\n        if answer.is_some() {{ calls.failed(\"{command} answered with none of its extensions named\"); }}\n    }}");
        return Ok(text);
    }
    let _ = writeln!(text, "        calls.expect({command:?}, {});", logged.expression());
    if command == "glDeleteSync" {
        // The fence is no longer the glue's: a second delete is refused before the library.
        let _ = writeln!(text, "        {call};\n        calls.not_reached({command:?});");
    }
    let checks = given_back_checks(method, &outs_checked);
    if !checks.is_empty() {
        let _ = writeln!(text, "        {checks}");
    }
    text.push_str("    }\n");
    Ok(text)
}

/// The byte scalar, for byte ranges given as values.
const U8: Scalar = Scalar { rust: "u8", c: "u8" };
/// The bytes a compressed transfer is given (tests/arguments.rs's COMPRESSED).
const COMPRESSED: usize = 8;
/// A fence argument in a line the stand-in must log: replaced by the test with the handle the last glFenceSync made.
const FENCE_MADE: &str = "FENCE";

/// tests/arguments.rs's `every_method`: each method called with arguments of its own (once, or once per `variants` of
/// its flags), its line and what it gives back checked.
fn write_arguments(set: &Set, classified: &Classified) -> Result<String, String> {
    let mut text = String::from(
        "\n/// Each method called with arguments of its own, no two of a call equal (a method with flags once per pattern of them,\n/// so that any two flags differ in some call and each is false in one): the line the library logged for it checked,\n/// and what it gave back.\nfn every_method(gl: &OpenGlEsContext, calls: &mut Calls) {\n",
    );
    for (index, method) in classified.methods.iter().enumerate() {
        for variant in 0..variants(method) {
            text.push_str(&argument_call(set, method, index, variant, false)?);
        }
    }
    text.push_str("}\n");
    text.push_str("\n/// Each extension's command called while the context names no extension: refused before the library, its answer\n/// None.\nfn every_extension_refused(gl: &OpenGlEsContext, calls: &mut Calls) {\n");
    for (index, method) in classified.methods.iter().enumerate().filter(|(_, method)| !method.extensions.is_empty()) {
        text.push_str(&argument_call(set, method, index, 0, true)?);
    }
    text.push_str("}\n");
    Ok(text)
}

pub fn write(registry: &Registry, sets: &[&Set], classified: &[Classified], egl: Option<(&Set, &Classified)>, out: &std::path::Path, templates: &Templates) -> Result<String, String> {
    let mut report = String::new();
    for (set, classified) in sets.iter().zip(classified) {
        let folder = out.join(CRATES_FOLDER).join(set.folder);
        let direct = folder.join(IMPLEMENTATIONS_FOLDER).join(DIRECT_FOLDER);
        let conformance = folder.join("conformance");
        for path in [&folder, &direct, &conformance] {
            std::fs::create_dir_all(path).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        let write = |path: std::path::PathBuf, text: &str| std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()));
        write(folder.join(INTERFACE_FILE), &write_interface(set, classified))?;
        write(folder.join("constants.rs"), &write_constants(registry, set, &mut report)?)?;
        let package = format!("wcontainers-{}", set.folder);
        let mut manifest = format!("[package]\nname = \"{package}\"\ndescription = \"{}\"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\nlicense.workspace = true\nrepository.workspace = true\npublish = false\n\n[lib]\npath = \"interface.rs\"\n", set.summary);
        if set.api == "gles2" {
            manifest.push_str("\n[dependencies]\nwcontainers-egl = { path = \"../egl\" }\n");
        }
        manifest.push_str("\n[lints]\nworkspace = true\n");
        write(folder.join(MANIFEST_FILE), &manifest)?;
        // The direct crate.
        let (runtime, direct_manifest) = if set.api == EGL_API { (templates.egl_direct, templates.egl_manifest) } else { (templates.gl_direct, templates.gl_manifest) };
        write(direct.join(SOURCE_FILE), &format!("{}{runtime}", header(set)))?;
        write(direct.join("calls.rs"), &write_calls(set, classified, registry)?)?;
        write(direct.join(MANIFEST_FILE), direct_manifest)?;
        if set.api == "gles2" {
            // The stand-in library fuzz-khronos.sh fuzzes the glue over (it reads and writes the most each command may).
            let fake = direct.join("fake");
            std::fs::create_dir_all(&fake).map_err(|e| e.to_string())?;
            write(fake.join("fake_egl.c"), &write_fake(set, classified, templates.fake)?)?;
            let tests = direct.join(TESTS_FOLDER);
            std::fs::create_dir_all(&tests).map_err(|e| e.to_string())?;
            write(tests.join("conformance.rs"), &format!("{}{}", header(set), templates.gl_direct_test))?;
            write(tests.join("kept.rs"), &format!("{}{}", header(set), templates.gl_direct_kept))?;
            write(tests.join("arguments.rs"), &format!("{}{}", header(set), templates.gl_direct_arguments.replace("// METHODS\n", &write_arguments(set, classified)?)))?;
            std::fs::create_dir_all(tests.join("own_process")).map_err(|e| e.to_string())?;
            write(tests.join("own_process").join("mod.rs"), &format!("{}{}", header(set), templates.own_process))?;
            write(conformance.join("suite.rs"), &write_suite(set, classified, egl, templates.gl_suite))?;
            write(conformance.join(MANIFEST_FILE), templates.gl_suite_manifest)?;
        } else {
            std::fs::remove_dir(&conformance).map_err(|e| e.to_string())?;
        }
        let marks: usize = [direct.join(SOURCE_FILE), direct.join("calls.rs")]
            .iter()
            .map(|p| std::fs::read_to_string(p).map(|t| t.matches(crate::undo::MARK).count()).unwrap_or(0))
            .sum();
        let _ = writeln!(report, "CRATE {}: methods {} (+{} composed), inside {}, marks {marks}", set.folder, classified.methods.len(), set.composed.len(), set.inside.len());
        for composed in set.composed {
            let _ = writeln!(report, "  COMPOSED {} of {}: {}", composed.name, composed.calls.join(NAME_LIST_SEPARATOR), composed.reason);
        }
        for (kind, count) in &classified.counts {
            let _ = writeln!(report, "  {kind}: {count}");
        }
        for method in classified.methods.iter().filter(|m| !m.extensions.is_empty()) {
            let _ = writeln!(report, "  EXTENSION {}: {}", method.command.name, method.extensions.join(" "));
        }
        for (command, reason) in set.left_out.iter().chain(set.inside) {
            let _ = writeln!(report, "  NOT OFFERED {command}: {reason}");
        }
        for forced in set.forced {
            let _ = writeln!(report, "  FORCED {} {}={}: {} (test {})", forced.command, forced.attribute, forced.value, forced.reason, forced.test);
        }
    }
    Ok(report)
}

pub struct Templates {
    pub egl_direct: &'static str,
    pub egl_manifest: &'static str,
    pub gl_direct: &'static str,
    pub gl_manifest: &'static str,
    pub gl_direct_test: &'static str,
    pub gl_direct_kept: &'static str,
    pub gl_suite: &'static str,
    pub gl_suite_manifest: &'static str,
    pub gl_direct_arguments: &'static str,
    /// The runner of one test alone in a process of its own, which the direct crate's test binaries share.
    pub own_process: &'static str,
    pub fake: &'static str,
}

// ----- The stand-in library the fuzzing runs on: every command reads and writes the most the registry lets it. -----

/// The OpenGL ES commands the fake's template writes by hand: those whose state the glue asks about.
const FAKE_BY_HAND: &[&str] = &[
    "glBindBuffer", "glDeleteBuffers", "glGenBuffers", "glPixelStorei", "glGetIntegerv", "glGetVertexAttribiv", "glVertexAttribPointer",
    "glVertexAttribIPointer", "glEnableVertexAttribArray", "glDisableVertexAttribArray", "glDrawArrays", "glDrawArraysInstanced",
    "glDrawElementsInstanced", "glGetString", "glGetStringi", "glMapBufferRange", "glUnmapBuffer", "glFenceSync", "glGetError",
];

/// C's spelling of a type the entry points are declared with.
fn c_of(rust: &str) -> String {
    let scalar = |t: &str| c_types::of_rust(t).unwrap_or(c_types::VOID);
    match rust {
        ANY_POINTER => "void *".to_string(),
        "*const c_void" => "const void *".to_string(),
        "*const *const u8" => "const uint8_t *const *".to_string(),
        "*mut *mut c_void" => "void **".to_string(),
        other => match (other.strip_prefix("*const "), other.strip_prefix("*mut ")) {
            (Some(inner), _) => format!("const {} *", scalar(inner)),
            (_, Some(inner)) => format!("{} *", scalar(inner)),
            _ => scalar(other).to_string(),
        },
    }
}

/// Returns the count parameter of the slice at `slice`, and the values per counted element.
fn count_of(method: &Method, slice: usize) -> Option<(usize, usize)> {
    method.parts.iter().enumerate().find_map(|(at, part)| match part {
        Part::CountOf { slice: of, multiplier, .. } if *of == slice => Some((at, *multiplier)),
        Part::SizeOf { data, .. } if *data == slice => Some((at, 1)),
        _ => None,
    })
}

/// The stand-in's letter for the kind of value a pointer reaches (template's `fake_values`).
fn log_kind(elem: &Scalar) -> Result<char, String> {
    Ok(match elem.c {
        "i32" => 'i',
        "u32" => 'u',
        "f32" => 'f',
        "i64" | "isize" => 'I',
        "u64" => 'U',
        "u8" => 'b',
        other => return Err(format!("the stand-in logs no values of {other}")),
    })
}

/// One generated command of the stand-in: the call's line logged (each argument as tests/arguments.rs expects it,
/// what each pointer reaches), the most its parameters reach read or written, each value written logged, a value
/// returned (of its own in a logged run) and logged.
fn fake_method(method: &Method) -> Result<String, String> {
    let name = &method.command.name;
    let types: Vec<String> = method.parts.iter().map(|part| c_of(&c_param_type(part))).collect();
    let params: Vec<String> = types.iter().enumerate().map(|(at, ty)| format!("{ty} p{at}")).collect();
    let ret = c_return_type(&method.ret).map_or(c_types::VOID.to_string(), |r| c_of(&r));
    let mut body = String::new();
    let counted = |at: usize| count_of(method, at).map_or("0".to_string(), |(count, by)| format!("(p{count} > 0 ? (size_t)p{count} * {by} : 0)"));
    let transfer = |width: &usize, height: &usize, depth: &Option<usize>, format: &usize, type_: &usize, pack: u8| {
        format!("fake_transfer(p{width}, p{height}, {}, p{format}, p{type_}, {pack})", depth.map_or("0".to_string(), |d| format!("p{d}")))
    };
    // The call's line in the log.
    let mut format = name.clone();
    let mut logged_values = Vec::new();
    // (The commands taking an offset into a bound buffer are the template's own, which log it as a number.)
    for (at, (part, ty)) in method.parts.iter().zip(&types).enumerate() {
        let (spec, value) = match part {
            Part::Handle { .. } => ("%s", format!("fake_handle_name(p{at})")),
            Part::SliceIn { elem } => ("%s", format!("fake_values(p{at}, {}, '{}')", counted(at), log_kind(elem)?)),
            Part::BoundedIn { elem, most } => ("%s", format!("fake_values(p{at}, {most}, '{}')", log_kind(elem)?)),
            Part::TextIn => ("%s", format!("fake_text(p{at})")),
            Part::TextsIn { lengths } => {
                let count = count_of(method, at).map_or("0".to_string(), |(count, _)| format!("p{count}"));
                ("%s", format!("fake_texts(p{at}, {count}, {})", lengths.map_or("NULL".to_string(), |l| format!("p{l}"))))
            }
            Part::LengthsOf { texts } => {
                let count = count_of(method, *texts).map_or("0".to_string(), |(count, _)| format!("(p{count} > 0 ? (size_t)p{count} : 0)"));
                ("%s", format!("fake_values(p{at}, {count}, 'i')"))
            }
            Part::BytesIn => ("%s", format!("fake_bytes(p{at}, {})", counted(at))),
            Part::PixelUnpack { width, height, depth, format, type_ } => ("%s", format!("fake_unpack_bound() ? \"offset\" : fake_bytes(p{at}, {})", transfer(width, height, depth, format, type_, 0))),
            Part::CompressedUnpack => ("%s", format!("fake_unpack_bound() ? \"offset\" : fake_bytes(p{at}, {})", counted(at))),
            Part::OptionalBytes { size } => ("%s", format!("fake_bytes(p{at}, p{size} > 0 ? (size_t)p{size} : 0)")),
            _ if ty.contains('*') => ("%s", format!("FAKE_ADDRESS(p{at})")),
            _ if ty == "float" => ("%.9g", format!("(double)p{at}")),
            _ if ty == "uint64_t" => ("%llu", format!("(unsigned long long)p{at}")),
            _ => ("%lld", format!("(long long)p{at}")),
        };
        format.push(' ');
        format.push_str(spec);
        logged_values.push(value);
    }
    let _ = writeln!(body, "    fake_log(\"{format}\"{});", logged_values.iter().map(|value| format!(", {value}")).collect::<String>());
    let mut wrote = Vec::new();
    for (at, part) in method.parts.iter().enumerate() {
        let size = |elem: &Scalar| format!("sizeof({})", c_of(elem.c));
        let counted_bytes = |bytes_each: String| {
            count_of(method, at).map(|(count, by)| format!("if (p{count} > 0) fake_{{}}(\"{name}\", p{at}, (size_t)p{count} * {by} * {bytes_each});"))
        };
        let line = match part {
            Part::SliceIn { elem } => counted_bytes(size(elem)).map(|l| l.replace("fake_{}", "fake_read")),
            Part::BytesIn => counted_bytes("1".to_string()).map(|l| l.replace("fake_{}", "fake_read")),
            Part::SliceOut { elem } => {
                wrote.push(format!("fake_log(\"  wrote {at} %s\", fake_values(p{at}, {}, '{}'));", counted(at), log_kind(elem)?));
                counted_bytes(size(elem)).map(|l| l.replace("fake_{}", "fake_write"))
            }
            Part::SingleOut(elem) => {
                wrote.push(format!("fake_log(\"  wrote {at} %s\", fake_values(p{at}, 1, '{}'));", log_kind(elem)?));
                Some(format!("fake_write(\"{name}\", p{at}, {});", size(elem)))
            }
            Part::TextIn => Some(format!("fake_read_text(\"{name}\", p{at});")),
            Part::TextsIn { lengths } => count_of(method, at).map(|(count, _)| {
                let each = match lengths {
                    Some(l) => format!(
                        "fake_read(\"{name}\", &p{l}[k], sizeof *p{l}); if (p{l}[k] < 0) fake_read_text(\"{name}\", p{at}[k]); else fake_read(\"{name}\", p{at}[k], (size_t)p{l}[k]);"
                    ),
                    None => format!("fake_read_text(\"{name}\", p{at}[k]);"),
                };
                format!("for (int32_t k = 0; k < p{count}; k++) {{ fake_read(\"{name}\", &p{at}[k], sizeof *p{at}); {each} }}")
            }),
            Part::GuardedOut { elem, guard, .. } => {
                wrote.push(format!("fake_log(\"  wrote {at} %s\", fake_values(p{at}, {guard}, '{}'));", log_kind(elem)?));
                Some(format!("fake_write(\"{name}\", p{at}, {guard} * {});", size(elem)))
            }
            Part::BoundedIn { elem, most } => Some(format!("fake_read(\"{name}\", p{at}, {most} * {});", size(elem))),
            Part::PixelUnpack { width, height, depth, format, type_ } => {
                Some(format!("if (!fake_unpack_bound()) fake_read(\"{name}\", p{at}, {});", transfer(width, height, depth, format, type_, 0)))
            }
            Part::PixelPack { width, height, format, type_ } => {
                let bytes = transfer(width, height, &None, format, type_, 1);
                wrote.push(format!("if (!fake_pack_bound()) fake_log(\"  wrote {at} %s\", fake_bytes(p{at}, {bytes}));"));
                Some(format!("if (!fake_pack_bound()) fake_write(\"{name}\", p{at}, {bytes});"))
            }
            Part::CompressedUnpack => count_of(method, at).map(|(size, _)| format!("if (!fake_unpack_bound() && p{size} > 0) fake_read(\"{name}\", p{at}, (size_t)p{size});")),
            Part::OptionalBytes { size } => Some(format!("if (p{at} && p{size} > 0) fake_read(\"{name}\", p{at}, (size_t)p{size});")),
            _ => None,
        };
        if let Some(line) = line {
            let _ = writeln!(body, "    {line}");
        }
    }
    for line in &wrote {
        let _ = writeln!(body, "    {line}");
    }
    let _ = writeln!(body, "    (void)fake_value();");
    for at in 0..types.len() {
        let _ = writeln!(body, "    (void)p{at};");
    }
    if ret != c_types::VOID {
        // (Every command returning an address is the template's own.)
        let _ = writeln!(body, "    {ret} value = fake.logging ? ({ret})fake_returned() : ({ret})fake_value();\n    fake_log(\"  returned %lld\", (long long)value);\n    return value;");
    }
    Ok(format!("static {ret} fake_{name}({}) {{\n{body}}}\n", if params.is_empty() { c_types::VOID.to_string() } else { params.join(NAME_LIST_SEPARATOR) }))
}

/// The fake's OpenGL ES part: each command not written by hand, and the table eglGetProcAddress answers from.
fn write_fake(set: &Set, classified: &Classified, template: &str) -> Result<String, String> {
    // Every extension the set names and each command names, so that each extension's command is reached.
    let all: BTreeSet<&str> = set.extensions.iter().copied().chain(classified.methods.iter().flat_map(|method| method.extensions.iter().map(String::as_str))).collect();
    let names: Vec<String> = all.iter().map(|extension| format!("\"{extension}\"")).collect();
    let template = template.replace(
        "/* EXTENSIONS */\n",
        &format!("/* Every extension the set names. */\n#define EXTENSION_COUNT {}\nstatic const char *const extensions[EXTENSION_COUNT] = {{{}}};\n", names.len(), names.join(", ")),
    );
    let mut text = format!(
        "/* Written by tools/api-crate-generator from Khronos's gl.xml and egl.xml, pinned in src/khronos/write.rs, and the template templates/khronos/fake-egl.c. Do not edit. */\n{template}\n/* ----- Every other OpenGL ES command of the set: the most its parameters reach, read or written. ----- */\n\n"
    );
    let mut table = Vec::new();
    for method in &classified.methods {
        let name = &method.command.name;
        if !FAKE_BY_HAND.contains(&name.as_str()) {
            text.push_str(&fake_method(method)?);
            text.push(LINE_END);
        }
        table.push(name.clone());
    }
    for (inside, _) in set.inside {
        table.push((*inside).to_string());
    }
    table.sort();
    table.dedup();
    let entries: Vec<String> = table.iter().map(|name| format!("        {{\"{name}\", (void *)fake_{name}}},")).collect();
    let _ = writeln!(
        text,
        "void *fake_gl_lookup(const char *name) {{\n    static const struct {{\n        const char *name;\n        void *address;\n    }} table[] = {{\n{}\n    }};\n    for (size_t at = 0; at < sizeof table / sizeof table[0]; at++)\n        if (strcmp(table[at].name, name) == 0) return table[at].address;\n    return NULL;\n}}",
        entries.join(LINE_BREAK)
    );
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::super::classify::{Method, Part, Return};
    use super::super::registry::{Command, Param};
    use super::super::sets::{EGL, OPENGL_ES};
    use super::{count_of, slice_length, value_text};

    fn method(parts: Vec<Part>) -> Method {
        let param = |name: &str| Param { name: name.to_string(), ptype: "GLsizei".to_string(), pointers: 0, is_const: false, inner_const: false, len: None };
        let params = (0..parts.len()).map(|at| param(&format!("p{at}"))).collect();
        Method { command: Command { name: "glTest".to_string(), ret: param("return"), params }, parts, ret: Return::Unit, extensions: Vec::new(), draw: false }
    }

    fn number() -> super::super::classify::Scalar {
        super::super::classify_scalar("GLint").expect("a scalar")
    }

    /// A slice's count is the parameter that names that slice, among several counts.
    #[test]
    fn each_slice_its_own_count() {
        let elem = super::super::classify_scalar("GLint").expect("a scalar");
        let counted = method(vec![Part::CountOf { slice: 2, multiplier: 1, scalar: number() }, Part::CountOf { slice: 3, multiplier: 4, scalar: number() }, Part::SliceIn { elem }, Part::SliceIn { elem }]);
        assert_eq!(count_of(&counted, 2), Some((0, 1)));
        assert_eq!(count_of(&counted, 3), Some((1, 4)));
        assert_eq!((slice_length(&counted, 2), slice_length(&counted, 3)), (2, 12));
        let sized = method(vec![Part::SizeOf { data: 1, scalar: number() }, Part::CompressedUnpack, Part::SizeOf { data: 3, scalar: number() }, Part::CompressedUnpack]);
        assert_eq!(count_of(&sized, 1), Some((0, 1)));
        assert_eq!(count_of(&sized, 3), Some((2, 1)));
    }

    /// A value keeps the width its number needs: EGL's past i32 a u32, GL's `ull` a u64; a cast to EGLint is its
    /// number, any other cast or expression none.
    #[test]
    fn values_keep_their_width() {
        assert_eq!(value_text(&EGL, "0x7fffffff", None), Some(("i32", "0x7fffffff".to_string())));
        assert_eq!(value_text(&EGL, "0x80000000", None), Some(("u32", "0x80000000".to_string())));
        assert_eq!(value_text(&EGL, "EGL_CAST(EGLint,-1)", None), Some(("i32", "-1".to_string())));
        assert_eq!(value_text(&EGL, "EGL_CAST(EGLDisplay,0)", None), None);
        assert_eq!(value_text(&EGL, "((EGLint)-1)", None), None);
        assert_eq!(value_text(&OPENGL_ES, "0xFFFFFFFFFFFFFFFF", Some("ull")), Some(("u64", "0xffffffffffffffff".to_string())));
        assert_eq!(value_text(&OPENGL_ES, "0x8000", None), Some(("u32", "0x8000".to_string())));
    }
}

#[cfg(test)]
mod argument_tests {
    use super::super::classify::{Method, Part, Return};
    use super::super::registry::{Command, Param};

    /// Checks that a method's trait form takes the receiver and each parameter the trait keeps.
    ///
    /// A count, a lengths parameter or a single value out is left out.
    #[test]
    fn a_trait_form_counts_the_receiver_and_each_kept_parameter() {
        let sizei = super::super::classify_scalar("GLsizei").expect("GLsizei is a value");
        let parts = vec![Part::TextIn, Part::CountOf { slice: 0, multiplier: 1, scalar: sizei }, Part::BytesIn, Part::LengthsOf { texts: 0 }, Part::CompressedUnpack, Part::WrittenOf];
        let params = vec![Param::default(); parts.len()];
        let method = Method { command: Command { name: "glMadeUp".to_string(), ret: Param::default(), params }, parts, ret: Return::Unit, extensions: Vec::new(), draw: false };
        assert_eq!(super::trait_arguments(&method), 4);
    }

    /// Checks that the count of a slice is the part counting it, or the part giving its size in bytes (one value per byte).
    #[test]
    fn a_slices_count_is_the_part_that_names_it() {
        let sizei = super::super::classify_scalar("GLsizei").expect("GLsizei is a value");
        let parts = vec![Part::CountOf { slice: 2, multiplier: 4, scalar: sizei }, Part::SizeOf { data: 3, scalar: sizei }, Part::BytesIn, Part::BytesIn];
        let params = vec![Param::default(); parts.len()];
        let method = Method { command: Command { name: "glMadeUp".to_string(), ret: Param::default(), params }, parts, ret: Return::Unit, extensions: Vec::new(), draw: false };
        assert_eq!([2, 3, 5].map(|slice| super::count_of(&method, slice)), [Some((0, 4)), Some((1, 1)), None]);
    }
}

/// Tests of what the suite passes to each method and of what the stand-in library logs of it.
#[cfg(test)]
mod suite_tests {
    use super::super::classify::{Classified, Method, Part, Return, Scalar};
    use super::super::registry::{Command, Param};
    use super::super::sets::{EGL, OPENGL_ES};
    use super::{Logged, U8, argument_call, element_value, entry_type, fake_method, flag_value, given_back_checks, given_values, log_kind, own_value, pixel_bytes, pixel_value, return_type, slice_length, variants, write_arguments, write_counted, write_dropping, write_logged};
    use crate::rust_types::{BOOL, F32, I32, I64, U32};

    const WORD: Scalar = Scalar { rust: U32, c: U32 };
    const SIGNED: Scalar = Scalar { rust: I32, c: I32 };
    const FRACTION: Scalar = Scalar { rust: F32, c: F32 };

    /// Returns a method `glMadeUp` of `parts`, each a parameter named by its place.
    fn made_up(parts: Vec<Part>, ret: Return) -> Method {
        let params = (0..parts.len()).map(|at| Param { name: format!("a{at}"), ptype: "GLsizei".to_string(), ..Param::default() }).collect();
        Method { command: Command { name: "glMadeUp".to_string(), ret: Param::default(), params }, parts, ret, extensions: Vec::new(), draw: false }
    }

    #[test]
    fn any_two_flags_differ_in_some_call_and_each_is_both() {
        let flag = || Part::Value(Scalar { rust: BOOL, c: U8.c });
        let calls = [0, 1, 2, 3, 5].map(|flags| variants(&made_up((0..flags).map(|_| flag()).chain([Part::Value(WORD)]).collect(), Return::Unit)));
        assert_eq!(calls, [1, 2, 2, 4, 6]);
        let of = |rank: usize| [0, 1, 2, 3].map(|variant| flag_value(rank, variant));
        assert_eq!([0, 1, 2].map(of), [[true, false, true, false], [false, true, true, false], [true, false, false, true]]);
    }

    #[test]
    fn each_element_is_its_own_and_logged_as_the_library_reads_it() {
        // One, and 37 for each method, 7 for each argument and one for each element before it: 1 + 37 + 14 + 3.
        let of = |rust: &'static str, element: usize| element_value(&Scalar { rust, c: rust }, 1, 2, element).ok();
        let told = |text: &str, logged: &str| Some((text.to_string(), logged.to_string()));
        assert_eq!([of(U32, 3), of(I64, 3), of(U8.rust, 3)], [told("55_u32", "55"), told("55_i64", "55"), told("56_u8", "56")]);
        assert_eq!([of(F32, 3), of(BOOL, 2), of(BOOL, 3), of("char", 3)], [told("55.5_f32", "0x425e0000"), told("true", "1"), told("false", "0"), None]);
        assert_eq!(element_value(&U8, 7, 0, 0).ok(), told("10_u8", "10"), "a byte counts round at 251");
        assert!(element_value(&FRACTION, 2_000, 0, 0).is_err(), "past what a float holds exactly");
        assert_eq!(given_values(&WORD, 0, 0, 2, 3), Ok(("vec![1_u32, 2_u32]".to_string(), "[1,2,0]".to_string())));
        assert_eq!(given_values(&FRACTION, 0, 0, 1, 2), Ok(("vec![1.5_f32]".to_string(), "[0x3fc00000,0x0]".to_string())));
    }

    /// Checks a transfer of 2 by 3 (by 4) pixels of four bytes; GL_RGBA is 0x1908 and GL_UNSIGNED_BYTE 0x1401 (gl.xml).
    #[test]
    fn a_transfer_is_of_rgba_bytes_of_three_unlike_sizes() {
        assert_eq!([pixel_bytes(false), pixel_bytes(true)], [24, 96]);
        let values = |parts: Vec<Part>| {
            let method = made_up(parts, Return::Unit);
            (0..method.parts.len()).map(|at| pixel_value(&method, at).map_or(String::new(), |(text, logged)| format!("{text} {logged}"))).collect::<Vec<_>>()
        };
        let word = || Part::Value(SIGNED);
        let unpack = Part::PixelUnpack { width: 1, height: 2, depth: Some(3), format: 4, type_: 5 };
        assert_eq!(values(vec![word(), word(), word(), word(), word(), word(), unpack]), ["", "2 2", "3 3", "4 4", "constants::RGBA 6408", "constants::UNSIGNED_BYTE 5121", ""]);
        let pack = Part::PixelPack { width: 0, height: 1, format: 2, type_: 3 };
        assert_eq!(values(vec![word(), word(), word(), word(), pack]), ["2 2", "3 3", "constants::RGBA 6408", "constants::UNSIGNED_BYTE 5121", ""]);
        assert_eq!(values(vec![word(), word()]), ["", ""]);
    }

    #[test]
    fn no_two_counts_of_a_call_are_equal() {
        let count = |slice: usize, multiplier: usize| Part::CountOf { slice, multiplier, scalar: SIGNED };
        let slice = || Part::SliceIn { elem: WORD };
        let method = made_up(vec![count(1, 4), slice(), count(3, 1), slice(), slice()], Return::Unit);
        assert_eq!([1, 3, 4].map(|at| slice_length(&method, at)), [8, 3, 2]);
    }

    #[test]
    fn a_logged_line_is_a_text_or_formatted_as_the_test_runs() {
        let mut logged = Logged { text: "glMadeUp".to_string(), runtime: Vec::new() };
        logged.word("{1}");
        assert_eq!(logged.expression(), "\"glMadeUp {1}\"");
        logged.at_runtime("bytes(&a1)".to_string());
        assert_eq!(logged.expression(), "&format!(\"glMadeUp {{1}} {}\", bytes(&a1))");
        assert_eq!(["i32", "u32", "f32", "i64", "isize", "u64", "u8", "char"].map(|c| log_kind(&Scalar { rust: U32, c }).ok()), [Some('i'), Some('u'), Some('f'), Some('I'), Some('I'), Some('U'), Some('b'), None]);
    }

    #[test]
    fn everything_given_back_is_checked() {
        let checks = |parts: Vec<Part>, ret: Return, extension: Option<&str>| given_back_checks(&Method { extensions: extension.map(str::to_string).into_iter().collect(), ..made_up(parts, ret) }, &["outs;".to_string()]);
        assert_eq!(checks(vec![Part::Value(WORD)], Return::Unit, None), "outs;");
        assert_eq!(checks(vec![], Return::Text, None), "let returned = answer;\n        calls.returned_text(\"glMadeUp\", returned.as_deref());\n        outs;");
        assert_eq!(checks(vec![], Return::Handle("Sync"), None), "let returned = answer;\n        calls.returned_handle(\"glMadeUp\", returned.is_some());\n        outs;");
        assert_eq!(checks(vec![Part::Value(WORD), Part::SingleOut(WORD)], Return::Unit, None), "let out_1 = answer;\n        calls.wrote(\"glMadeUp\", 1, &[out_1]);\n        outs;");
        assert_eq!(checks(vec![Part::SingleOut(WORD)], Return::Value(WORD), None), "let (returned, out_0) = answer;\n        calls.returned(\"glMadeUp\", &returned);\n        calls.wrote(\"glMadeUp\", 0, &[out_0]);\n        outs;");
        let unnamed = "calls.failed(\"glMadeUp answered None with its extensions named\");";
        assert_eq!(checks(vec![], Return::Unit, Some("GL_X")), format!("if answer.is_none() {{ {unnamed} }}\n        outs;"));
        assert_eq!(checks(vec![], Return::Value(WORD), Some("GL_X")), format!("if let Some(answer) = answer {{\n        let returned = answer;\n        calls.returned(\"glMadeUp\", &returned);\n        outs;\n        }} else {{\n            {unnamed}\n        }}"));
    }

    /// Checks that each implementation of the suite's own passes or logs every argument the trait has, a count left out, and counts by place.
    #[test]
    fn each_implementation_of_the_suite_takes_every_method_whole() {
        let methods = vec![
            made_up(vec![Part::Value(WORD), Part::CountOf { slice: 2, multiplier: 1, scalar: SIGNED }, Part::SliceIn { elem: WORD }, Part::Handle { kind: "Fence", optional: false }], Return::Unit),
            made_up(vec![], Return::Handle("Texture")),
        ];
        let classified = Classified { methods, counts: std::collections::BTreeMap::new() };
        let composed = OPENGL_ES.composed;
        let holds = |text: &str, wanted: &[&str]| wanted.iter().for_each(|wanted| assert!(text.contains(wanted), "{wanted}: {text}"));
        let counted = write_counted(&OPENGL_ES, &classified, "Counted");
        holds(&counted, &["pub struct Counted<'a, G> {", "    type Fence = G::Fence;\n    type Texture = G::Texture;\n", "        self.reached(0);\n        self.inner.made_up(a0, a2, a3)\n", "        self.reached(1);\n        self.inner.made_up()\n", "        self.reached(2);\n", &format!("calls: (0..{}).map(", 2 + composed.len())]);
        holds(&write_counted(&EGL, &classified, "Counted"), &["pub struct Counted<'a, E> {", "    fn load("]);
        assert!(!counted.contains("fn load("), "{counted}");
        holds(&write_logged(&OPENGL_ES, &classified, "Logged"), &["    type Fence = usize;\n    type Texture = usize;\n", "        self.logged(\"made_up\", &[a0.shown(), a2.shown(), a3.shown()]);\n    }", "        self.logged(\"made_up\", &[]);\n        <Option<Self::Texture>>::default()\n"]);
        holds(&write_dropping(&OPENGL_ES, &classified), &["    type Fence = G::Fence;\n    type Texture = G::Texture;\n", "        if L::METHOD == \"made_up\" {\n            return;\n        }\n        self.inner.made_up(a0, a2, a3)\n", "            return <Option<Self::Texture>>::default();\n"]);
        // Each text answered hides the names the lie hides, and nothing else passes through that.
        let read = Classified { methods: vec![made_up(vec![], Return::Text), made_up(vec![], Return::Value(WORD))], counts: std::collections::BTreeMap::new() };
        let forwarded: Vec<String> = write_dropping(&OPENGL_ES, &read).lines().filter(|line| line.contains("inner.made_up(")).map(|line| line.trim().to_string()).collect();
        assert_eq!(forwarded, ["hidden(self.inner.made_up(), L::HIDDEN)", "self.inner.made_up()"]);
    }

    /// Checks a method's own values: 1001 and the argument's place, 100 more for each method of sixty before it, and a flag by the call.
    #[test]
    fn each_plain_argument_is_of_its_own_value() {
        let flag = || Part::Value(Scalar { rust: BOOL, c: U8.c });
        let method = made_up(vec![flag(), Part::Value(WORD), flag()], Return::Unit);
        let of = |scalar: &Scalar, index: usize, at: usize, variant: usize| {
            let (text, logged) = own_value(&method, scalar, index, at, variant);
            format!("{text} {logged}")
        };
        assert_eq!([of(&WORD, 0, 1, 0), of(&WORD, 61, 2, 0), of(&FRACTION, 2, 3, 0)], ["1002 1002", "1103 1103", "1204.5 1204.5"]);
        let truth = Scalar { rust: BOOL, c: U8.c };
        assert_eq!([of(&truth, 0, 0, 0), of(&truth, 0, 2, 0), of(&truth, 0, 2, 1)], ["true 1", "false 0", "true 1"]);
    }

    #[test]
    fn each_argument_is_passed_logged_and_checked() {
        let count = |slice: usize, multiplier: usize| Part::CountOf { slice, multiplier, scalar: SIGNED };
        let method = made_up(vec![count(1, 2), Part::SliceIn { elem: WORD }, count(3, 1), Part::SliceOut { elem: WORD }, Part::TextIn, Part::BytesIn, Part::GuardedOut { elem: WORD, by: 0, guard: 3, refused: Vec::new() }, Part::BoundedIn { elem: WORD, most: 3 }, Part::ArrayBufferOffset], Return::Unit);
        let lines = [
            "    {",
            "        let a1 = vec![45_u32, 46_u32, 47_u32, 48_u32];",
            "        let mut a3 = vec![0_u32; 3];",
            "        let a5: Vec<u8> = vec![74_u8, 75_u8];",
            "        let mut a6 = vec![0_u32; 3];",
            "        let a7 = vec![87_u32, 88_u32];",
            "        gl.made_up(&a1, &mut a3, c\"first text of 1\", &a5, &mut a6, &a7, 16);",
            "        calls.expect(\"glMadeUp\", &format!(\"glMadeUp 2 [45,46,47,48] 3 p 'first text of 1' {} p [87,88,0] 16\", bytes(&a5)));",
            "        calls.wrote(\"glMadeUp\", 3, &a3);",
            "        calls.wrote(\"glMadeUp\", 6, &a6);",
            "    }",
        ];
        assert_eq!(argument_call(&OPENGL_ES, &method, 1, 0, false).expect("written").lines().collect::<Vec<_>>(), lines);
    }

    /// Checks what a method answers in Rust and in C: what it returns, then each single value out, and an `Option` of them for an extension's.
    #[test]
    fn an_answer_is_what_is_returned_and_each_value_out() {
        let out = || Part::SingleOut(WORD);
        let of = |parts: Vec<Part>, ret: Return| return_type(&made_up(parts, ret));
        assert_eq!([of(vec![Part::Value(WORD)], Return::Unit), of(vec![], Return::Value(SIGNED)), of(vec![], Return::Handle("Fence")), of(vec![], Return::Text)], [None, Some("i32".to_string()), Some("Option<Self::Fence>".to_string()), Some("Option<Vec<u8>>".to_string())]);
        assert_eq!([of(vec![out()], Return::Unit), of(vec![out(), out()], Return::Unit), of(vec![out()], Return::Value(SIGNED))].map(Option::unwrap_or_default), ["u32", "(u32, u32)", "(i32, u32)"]);
        assert_eq!([of(vec![], Return::Success), of(vec![out(), Part::WrittenOf], Return::Success)].map(Option::unwrap_or_default), ["bool", "Option<(u32, i32)>"]);
        let extension = |ret: Return| return_type(&Method { extensions: vec!["GL_X".to_string()], ..made_up(vec![], ret) }).unwrap_or_default();
        assert_eq!([extension(Return::Unit), extension(Return::Value(SIGNED))], ["Option<()>", "Option<i32>"]);
        let entry = |ret: Return| entry_type(&made_up(vec![Part::Value(FRACTION), Part::SliceIn { elem: WORD }, out()], ret));
        assert_eq!(entry(Return::Unit), "unsafe extern \"system\" fn(f32, *const u32, *mut u32)");
        assert_eq!([Return::Success, Return::Handle("Fence"), Return::Text].map(entry), ["u32", "*mut c_void", "*const u8"].map(|ret| format!("unsafe extern \"system\" fn(f32, *const u32, *mut u32) -> {ret}")));
    }

    #[test]
    fn each_extensions_method_is_called_again_with_none_named() {
        let extension = Method { extensions: vec!["GL_X".to_string()], ..made_up(vec![Part::Value(WORD)], Return::Unit) };
        let classified = Classified { methods: vec![made_up(vec![], Return::Unit), extension], counts: std::collections::BTreeMap::new() };
        let written = write_arguments(&OPENGL_ES, &classified).expect("written");
        let (every, refused) = written.split_once("fn every_extension_refused(").expect("two functions");
        let calls = |text: &str| -> Vec<String> { text.lines().filter_map(|line| line.split_once("gl.made_up(")).map(|(_, rest)| rest.to_string()).collect() };
        assert_eq!([calls(every), calls(refused)], [vec![");".to_string(), "1101);".to_string()], vec!["1101);".to_string()]]);
        assert_eq!([every.matches("calls.expect(").count(), every.matches("calls.not_reached(").count(), refused.matches("calls.not_reached(").count()], [2, 0, 1]);
    }

    #[test]
    fn each_transfer_is_passed_and_logged() {
        let word = || Part::Value(SIGNED);
        let method = made_up(vec![word(), word(), word(), word(), Part::PixelUnpack { width: 0, height: 1, depth: None, format: 2, type_: 3 }, Part::CompressedUnpack, Part::SizeOf { data: 5, scalar: SIGNED }, Part::OptionalBytes { size: 9 }, Part::SingleOut(WORD), word()], Return::Unit);
        let lines = [
            "    {",
            "        let a4 = patterned(ROOM, 20);",
            "        let a5 = patterned(COMPRESSED, 21);",
            "        let a7 = patterned(ROOM, 23);",
            "        let answer = gl.made_up(2, 3, constants::RGBA, constants::UNSIGNED_BYTE, PixelUnpack::Bytes(&a4), CompressedPixelUnpack::Bytes(&a5), Some(a7.as_slice()), 1110);",
            "        calls.expect(\"glMadeUp\", &format!(\"glMadeUp 2 3 6408 5121 {} {} 8 {} p 1110\", bytes(&a4[..24]), bytes(&a5), bytes(&a7[..1110])));",
            "        let out_8 = answer;",
            "        calls.wrote(\"glMadeUp\", 8, &[out_8]);",
            "    }",
        ];
        assert_eq!(argument_call(&OPENGL_ES, &method, 1, 0, false).expect("written").lines().collect::<Vec<_>>(), lines);
        let refused = made_up(vec![], Return::Value(WORD));
        assert_eq!(argument_call(&OPENGL_ES, &refused, 1, 0, true).as_deref(), Ok("    {\n        let answer = gl.made_up();\n        calls.not_reached(\"glMadeUp\");\n        if answer.is_some() { calls.failed(\"glMadeUp answered with none of its extensions named\"); }\n    }\n"));
    }

    #[test]
    fn the_stand_in_reads_writes_and_logs_what_each_parameter_reaches() {
        let count = |slice: usize| Part::CountOf { slice, multiplier: 4, scalar: SIGNED };
        let method = made_up(vec![count(1), Part::SliceIn { elem: WORD }, count(3), Part::SliceOut { elem: WORD }, Part::TextIn, Part::SingleOut(WORD), Part::BoundedIn { elem: WORD, most: 3 }, Part::GuardedOut { elem: WORD, by: 0, guard: 3, refused: Vec::new() }, Part::Value(FRACTION)], Return::Value(WORD));
        let lines = [
            "static uint32_t fake_glMadeUp(int32_t p0, const uint32_t * p1, int32_t p2, uint32_t * p3, const uint8_t * p4, uint32_t * p5, const uint32_t * p6, uint32_t * p7, float p8) {",
            "    fake_log(\"glMadeUp %lld %s %lld %s %s %s %s %s %.9g\", (long long)p0, fake_values(p1, (p0 > 0 ? (size_t)p0 * 4 : 0), 'u'), (long long)p2, FAKE_ADDRESS(p3), fake_text(p4), FAKE_ADDRESS(p5), fake_values(p6, 3, 'u'), FAKE_ADDRESS(p7), (double)p8);",
            "    if (p0 > 0) fake_read(\"glMadeUp\", p1, (size_t)p0 * 4 * sizeof(uint32_t));",
            "    if (p2 > 0) fake_write(\"glMadeUp\", p3, (size_t)p2 * 4 * sizeof(uint32_t));",
            "    fake_read_text(\"glMadeUp\", p4);",
            "    fake_write(\"glMadeUp\", p5, sizeof(uint32_t));",
            "    fake_read(\"glMadeUp\", p6, 3 * sizeof(uint32_t));",
            "    fake_write(\"glMadeUp\", p7, 3 * sizeof(uint32_t));",
            "    fake_log(\"  wrote 3 %s\", fake_values(p3, (p2 > 0 ? (size_t)p2 * 4 : 0), 'u'));",
            "    fake_log(\"  wrote 5 %s\", fake_values(p5, 1, 'u'));",
            "    fake_log(\"  wrote 7 %s\", fake_values(p7, 3, 'u'));",
        ];
        let written = fake_method(&method).expect("written");
        assert_eq!(written.lines().take(lines.len()).collect::<Vec<_>>(), lines);
        assert!(written.ends_with("    (void)p8;\n    uint32_t value = fake.logging ? (uint32_t)fake_returned() : (uint32_t)fake_value();\n    fake_log(\"  returned %lld\", (long long)value);\n    return value;\n}\n"), "{written}");
        let word = || Part::Value(SIGNED);
        let transfers = made_up(vec![word(), word(), word(), word(), Part::PixelUnpack { width: 0, height: 1, depth: None, format: 2, type_: 3 }, Part::PixelPack { width: 0, height: 1, format: 2, type_: 3 }, Part::CompressedUnpack, Part::SizeOf { data: 6, scalar: SIGNED }, Part::OptionalBytes { size: 0 }, Part::TextsIn { lengths: Some(11) }, Part::CountOf { slice: 9, multiplier: 1, scalar: SIGNED }, Part::LengthsOf { texts: 9 }, Part::BytesIn], Return::Unit);
        let lines = [
            "static void fake_glMadeUp(int32_t p0, int32_t p1, int32_t p2, int32_t p3, const void * p4, void * p5, const void * p6, int32_t p7, const void * p8, const uint8_t *const * p9, int32_t p10, const int32_t * p11, const void * p12) {",
            "    fake_log(\"glMadeUp %lld %lld %lld %lld %s %s %s %lld %s %s %lld %s %s\", (long long)p0, (long long)p1, (long long)p2, (long long)p3, fake_unpack_bound() ? \"offset\" : fake_bytes(p4, fake_transfer(p0, p1, 0, p2, p3, 0)), FAKE_ADDRESS(p5), fake_unpack_bound() ? \"offset\" : fake_bytes(p6, (p7 > 0 ? (size_t)p7 * 1 : 0)), (long long)p7, fake_bytes(p8, p0 > 0 ? (size_t)p0 : 0), fake_texts(p9, p10, p11), (long long)p10, fake_values(p11, (p10 > 0 ? (size_t)p10 : 0), 'i'), fake_bytes(p12, 0));",
            "    if (!fake_unpack_bound()) fake_read(\"glMadeUp\", p4, fake_transfer(p0, p1, 0, p2, p3, 0));",
            "    if (!fake_pack_bound()) fake_write(\"glMadeUp\", p5, fake_transfer(p0, p1, 0, p2, p3, 1));",
            "    if (!fake_unpack_bound() && p7 > 0) fake_read(\"glMadeUp\", p6, (size_t)p7);",
            "    if (p8 && p0 > 0) fake_read(\"glMadeUp\", p8, (size_t)p0);",
            "    for (int32_t k = 0; k < p10; k++) { fake_read(\"glMadeUp\", &p9[k], sizeof *p9); fake_read(\"glMadeUp\", &p11[k], sizeof *p11); if (p11[k] < 0) fake_read_text(\"glMadeUp\", p9[k]); else fake_read(\"glMadeUp\", p9[k], (size_t)p11[k]); }",
            "    if (!fake_pack_bound()) fake_log(\"  wrote 5 %s\", fake_bytes(p5, fake_transfer(p0, p1, 0, p2, p3, 1)));",
            "    (void)fake_value();",
        ];
        assert_eq!(fake_method(&transfers).expect("written").lines().take(lines.len()).collect::<Vec<_>>(), lines);
        // A fence is logged by its name, a number of 64 bits as one, and bytes of a count are read.
        let rest = made_up(vec![Part::Handle { kind: "Sync", optional: false }, Part::Value(Scalar { rust: crate::rust_types::U64, c: crate::rust_types::U64 }), Part::BytesIn, Part::CountOf { slice: 2, multiplier: 1, scalar: SIGNED }], Return::Unit);
        let written = fake_method(&rest).expect("written");
        assert!(written.contains("fake_log(\"glMadeUp %s %llu %s %lld\", fake_handle_name(p0), (unsigned long long)p1, fake_bytes(p2, (p3 > 0 ? (size_t)p3 * 1 : 0)), (long long)p3);\n    if (p3 > 0) fake_read(\"glMadeUp\", p2, (size_t)p3 * 1 * 1);\n"), "{written}");
    }
}

#[cfg(test)]
mod value_tests {
    use super::super::classify::Scalar;
    use super::super::sets::{EGL, OPENGL_ES};

    /// Checks that a value of a core version is carried up to the set's last version by number, not by text: 10.0 is past 3.2.
    #[test]
    fn a_value_of_a_later_version_is_not_carried() {
        let text = |number: &str| format!("<registry><feature api=\"gles2\" number=\"{number}\"><require><enum name=\"GL_MADE_UP\"/></require></feature></registry>");
        let carried = |number: &str| super::values(&super::super::registry::read(&text(number), "gles2").expect("the made-up registry reads"), &OPENGL_ES).contains("GL_MADE_UP");
        assert_eq!(["3.2", "3.3", "10.0"].map(carried), [true, false, false]);
    }

    /// Checks that a value's number keeps the type of its suffix and registry.
    ///
    /// `ull` is u64, EGL's i32 (u32 past i32's largest), GL's u32; a negative or cast EGLint is i32; any other cast or
    /// parenthesized value is none.
    #[test]
    fn a_values_number_takes_its_registrys_type() {
        let cases = [
            (&EGL, "0x7FFFFFFF", None, Some((crate::rust_types::I32, "0x7fffffff"))),
            (&EGL, "0x80000000", None, Some((crate::rust_types::U32, "0x80000000"))),
            (&EGL, "0xFFFFFFFFFFFFFFFF", Some("ull"), Some((crate::rust_types::U64, "0xffffffffffffffff"))),
            (&EGL, "-1", None, Some((crate::rust_types::I32, "-1"))),
            (&EGL, "EGL_CAST(EGLint,-2)", None, Some((crate::rust_types::I32, "-2"))),
            (&EGL, "EGL_CAST(EGLDisplay,0)", None, None),
            (&EGL, "((EGLint)-1)", None, None),
            (&OPENGL_ES, "5", None, Some((crate::rust_types::U32, "0x5"))),
            (&OPENGL_ES, "0xFFFFFFFF", None, Some((crate::rust_types::U32, "0xffffffff"))),
        ];
        for (set, value, suffix, written) in cases {
            assert_eq!(super::value_text(set, value, suffix), written.map(|(ty, text)| (ty, text.to_string())), "{value}");
        }
    }

    /// Checks that each scalar's zero is written in its own type; a type not listed is an i32 (GLint, GLenum's signed kin).
    #[test]
    fn each_scalars_zero_is_written_in_its_type() {
        let cases = [(crate::rust_types::BOOL, "false"), (crate::rust_types::F32, "0.0_f32"), (crate::rust_types::I64, "0_i64"), (crate::rust_types::U64, "0_u64"), (crate::rust_types::U32, "0_u32"), (crate::rust_types::U8, "0_u8"), (crate::rust_types::I32, "0_i32"), (crate::rust_types::I16, "0_i32")];
        for (rust, zero) in cases {
            assert_eq!(super::zero(&Scalar { rust, c: "" }), zero, "{rust}");
        }
    }

    /// C's spelling of each type (stdint.h's names, `float`, `double`, pointers to them), and `void` for any other.
    #[test]
    fn each_type_is_spelled_as_c_declares_it() {
        let cases = [
            (crate::rust_types::U32, crate::c_types::U32),
            (crate::rust_types::BOOL, crate::c_types::VOID),
            (crate::rust_types::ANY_POINTER, "void *"),
            ("*const c_void", "const void *"),
            ("*const *const u8", "const uint8_t *const *"),
            ("*mut *mut c_void", "void **"),
            ("*const f32", "const float *"),
            ("*mut i16", "int16_t *"),
        ];
        for (rust, c) in cases {
            assert_eq!(super::c_of(rust), c, "{rust}");
        }
    }
}

#[cfg(test)]
mod body_tests {
    use std::collections::BTreeMap;

    use super::super::classify::{Classified, Method, Part, Return, Scalar};
    use super::super::registry::{Command, Param};
    use super::super::sets::{EGL, OPENGL_ES};

    /// Returns a made-up method `name` of one parameter per part, named `p0`, `p1`, ..., each of the C type `ptype`.
    fn method(name: &str, parts: Vec<Part>, ptype: &str, ret: Return) -> Method {
        let params = (0..parts.len()).map(|at| Param { name: format!("p{at}"), ptype: ptype.to_string(), ..Param::default() }).collect();
        Method { command: Command { name: name.to_string(), ret: Param::default(), params }, parts, ret, extensions: Vec::new(), draw: false }
    }

    /// Returns a body of no line before or after, no value out and no fact.
    fn empty_body() -> super::Body {
        super::Body { before: Vec::new(), arguments: Vec::new(), after: Vec::new(), outs: Vec::new(), facts: Vec::new() }
    }

    /// Checks that a single bool out is handed back as its C number unequal to zero.
    ///
    /// A single value out of any other type is handed back as it is.
    #[test]
    fn a_single_bool_out_is_its_c_number_unequal_to_zero() {
        let parts = vec![Part::SingleOut(Scalar { rust: crate::rust_types::BOOL, c: crate::rust_types::U8 }), Part::SingleOut(Scalar { rust: crate::rust_types::I32, c: crate::rust_types::I32 })];
        let gl = super::gl_body(&OPENGL_ES, &method("glMadeUp", parts, "GLint", Return::Unit)).expect("its body");
        assert_eq!(gl.outs, ["p0 != 0", "p1"]);
    }

    /// Checks that a handle kind only a method's return names is still one of the trait's handle types.
    ///
    /// Made up: EGL with one method of no parameter returning a Display.
    #[test]
    fn a_handle_kind_only_returned_is_a_handle_type_of_the_trait() {
        let classified = Classified { methods: vec![method("eglGetMadeUpDisplay", Vec::new(), "", Return::Handle("Display"))], counts: BTreeMap::new() };
        let text = super::write_interface(&EGL, &classified);
        assert!(text.contains("    type Display: Clone + PartialEq + core::fmt::Debug;\n"), "{text}");
    }

    /// Checks that a form of the other registry has no glue, in either body.
    ///
    /// Made up: an OpenGL ES command whose second parameter is EGL's default display, and an EGL command whose second
    /// parameter is an OpenGL ES text.
    #[test]
    fn a_form_of_the_other_registry_has_no_glue() {
        let value = Part::Value(Scalar { rust: crate::rust_types::I32, c: crate::rust_types::I32 });
        let gl = super::gl_body(&OPENGL_ES, &method("glMadeUp", vec![value.clone(), Part::NullOnly], "GLint", Return::Unit));
        assert_eq!(gl.err().as_deref(), Some("glMadeUp: an EGL form at parameter 1"));
        let egl = super::egl_body(&method("eglMadeUp", vec![value, Part::TextIn], "EGLint", Return::Unit));
        assert_eq!(egl.err().as_deref(), Some("eglMadeUp: TextIn has no EGL glue"));
    }

    /// Checks that a count or a size crosses in its own C type, and that both bodies count a slice in the count's type.
    ///
    /// Made up: a `u32` count of the slice after it, and an `i64` size, in an OpenGL ES and an EGL command.
    #[test]
    fn a_count_crosses_and_is_counted_in_its_own_type() {
        let unsigned = Scalar { rust: crate::rust_types::U32, c: crate::rust_types::U32 };
        let wide = Scalar { rust: crate::rust_types::I64, c: crate::rust_types::I64 };
        assert_eq!(super::c_param_type(&Part::CountOf { slice: 1, multiplier: 1, scalar: unsigned }), crate::rust_types::U32);
        assert_eq!(super::c_param_type(&Part::SizeOf { data: 1, scalar: wide }), crate::rust_types::I64);
        let parts = || vec![Part::CountOf { slice: 1, multiplier: 1, scalar: unsigned }, Part::Value(Scalar { rust: crate::rust_types::I32, c: crate::rust_types::I32 })];
        let gl = super::gl_body(&OPENGL_ES, &method("glMadeUp", parts(), "GLuint", Return::Unit)).expect("its body");
        assert!(gl.before.iter().any(|line| line.starts_with("let Some(p0) = runtime::counted::<u32>(p1.len(), 1) else ")), "{:?}", gl.before);
        let egl = super::egl_body(&method("eglMadeUp", parts(), "EGLint", Return::Unit)).expect("its body");
        assert!(egl.before.iter().any(|line| line.starts_with("let Some(p0) = runtime::counted::<u32>(p1.len(), 1) else ")), "{:?}", egl.before);
    }

    /// Checks that an EGL value is passed as it is, but a bool as its C type's 0 or 1.
    #[test]
    fn an_egl_value_is_passed_as_it_is_and_a_bool_as_its_c_number() {
        let parts = vec![Part::Value(Scalar { rust: crate::rust_types::BOOL, c: crate::rust_types::U32 }), Part::Value(Scalar { rust: crate::rust_types::I32, c: crate::rust_types::I32 })];
        let body = super::egl_body(&method("eglMadeUp", parts, "EGLint", Return::Unit)).expect("its body");
        assert_eq!(body.arguments, ["u32::from(p0)", "p1"]);
    }

    /// Checks that only the handle an `eglDestroy` command destroys ends after a call that succeeds.
    ///
    /// A display or a config passed with it lives on, and nothing ends after a command of another name.
    ///
    /// Made up: commands of one handle of each kind.
    #[test]
    fn only_the_handle_a_destroy_command_destroys_ends() {
        let ends = "if result != 0 { p0_handle.held.end(); }";
        let cases = [("eglDestroyMadeUp", "Surface", vec![ends]), ("eglDestroyMadeUp", crate::gallium::CONTEXT, vec![ends]), ("eglDestroyMadeUp", "Display", Vec::new()), ("eglDestroyMadeUp", "Config", Vec::new()), ("eglMadeUp", "Surface", Vec::new())];
        for (name, kind, after) in cases {
            let body = super::egl_body(&method(name, vec![Part::Handle { kind, optional: false }], "EGLSurface", Return::Success)).expect("its body");
            assert_eq!(body.after, after, "{name} of a {kind}");
        }
    }

    #[test]
    fn a_returned_bool_is_the_result_unequal_to_zero() {
        let returned = |rust| super::result_text(&method("glMadeUp", Vec::new(), "", Return::Value(Scalar { rust, c: crate::rust_types::U8 })), &empty_body(), false);
        assert_eq!(returned(crate::rust_types::BOOL), "result != 0");
        assert_eq!(returned(crate::rust_types::U8), "result");
    }

    /// Checks the C type of a command the glue calls itself: a scalar as itself, and any pointer and a handle returned as an address.
    ///
    /// Any other type fails naming the command and the type.
    #[test]
    fn an_inside_commands_type_takes_its_scalars_and_addresses_and_fails_on_any_other() {
        let param = |ptype: &str, pointers| Param { name: "p".to_string(), ptype: ptype.to_string(), pointers, ..Param::default() };
        let command = |params, ret| Command { name: "eglMadeUp".to_string(), ret, params };
        let (int, void) = (|| param("EGLint", 0), param(crate::c_types::VOID, 0));
        assert_eq!(super::inside_type(&command(vec![int(), param("EGLint", 1)], int())), Ok("unsafe extern \"system\" fn(i32, *mut c_void) -> i32".to_string()));
        for made in ["EGLContext", "EGLSurface"] {
            assert_eq!(super::inside_type(&command(Vec::new(), param(made, 0))), Ok("unsafe extern \"system\" fn() -> *mut c_void".to_string()), "{made}");
        }
        assert_eq!(super::inside_type(&command(vec![param("EGLMadeUp", 0)], int())), Err("eglMadeUp: EGLMadeUp".to_string()));
        assert_eq!(super::inside_type(&command(Vec::new(), void)), Err("eglMadeUp: returns void".to_string()));
    }
}

/// What the written crates say of a command, held to the names and the addresses of Khronos's own registries.
#[cfg(test)]
mod said_tests {
    use super::super::{classify, files_of, read, sets};

    /// Khronos's pinned registries, where a reader of the crates finds each command.
    const GL_XML: &str = "https://github.com/KhronosGroup/OpenGL-Registry/blob/6af574a14089ccfee87efe230ebcdd8742859813/xml/gl.xml";
    const EGL_XML: &str = "https://github.com/KhronosGroup/EGL-Registry/blob/8e56e86e65687697ef54114cdb1afabdfac756bf/api/egl.xml";

    /// Returns the interface and the calls written for `set` from the pinned registries (`GAC_KHRONOS`).
    fn written(set: &sets::Set) -> (String, String) {
        let registries = std::env::var("GAC_KHRONOS").expect("GAC_KHRONOS (the pinned registries, one per line) must be set");
        let [gl, egl, angle] = registries.lines().collect::<Vec<_>>()[..] else { panic!("GAC_KHRONOS holds three paths: {registries}") };
        let (_, path, more) = files_of(gl, egl, angle).into_iter().find(|(of, ..)| of.folder == set.folder).expect("the set");
        let registry = read(set, path, &more).expect("the registry reads");
        let classified = classify::classify(&registry, set).expect("every command classifies");
        (super::write_interface(set, &classified), super::write_calls(set, &classified, &registry).expect("the calls are written"))
    }

    /// Returns the one line of `text` holding `mark`, trimmed.
    fn line_of<'t>(text: &'t str, mark: &str) -> &'t str {
        let lines: Vec<&str> = text.lines().filter(|line| line.contains(mark)).collect();
        assert_eq!(lines.len(), 1, "{mark}: {lines:?}");
        lines[0].trim()
    }

    #[test]
    #[ignore = "needs GAC_KHRONOS"]
    fn a_commands_doc_links_its_registry_and_says_what_is_refused() {
        let (gl, _) = written(&sets::OPENGL_ES);
        let (egl, _) = written(&sets::EGL);
        let pixels = "; bytes only with no pixel buffer bound and long enough, an offset only with one";
        let cases = [
            (&gl, GL_XML, "glCreateShader", ""),
            (&gl, GL_XML, "glDrawArrays", "; refused while an enabled vertex attribute has no buffer"),
            (&gl, GL_XML, "glDrawElementsInstanced", "; refused with no element array buffer bound; refused while an enabled vertex attribute has no buffer"),
            (&gl, GL_XML, "glVertexAttribPointer", "; refused with no array buffer bound"),
            (&gl, GL_XML, "glGetIntegerv", "; refuses GL_COMPRESSED_TEXTURE_FORMATS, GL_PROGRAM_BINARY_FORMATS, GL_SHADER_BINARY_FORMATS"),
            (&gl, GL_XML, "glReadPixels", pixels),
            (&gl, GL_XML, "glTexSubImage2D", pixels),
            (&gl, GL_XML, "glCompressedTexSubImage2D", pixels),
            (&gl, GL_XML, "glClipControlEXT", "; None where the context names none of GL_EXT_clip_control"),
            (&gl, GL_XML, "glEnableiOES", "; None where the context names none of GL_OES_draw_buffers_indexed, GL_OES_viewport_array"),
            (&egl, EGL_XML, "eglInitialize", ""),
        ];
        for (interface, registry, command, notes) in cases {
            assert_eq!(line_of(interface, &format!("[`{command}`]")), format!("/// Calls [`{command}`]({registry}){notes}."));
        }
        // The one command of the glue's own guard that lists no refused value says none.
        assert!(!gl.contains("refuses ."), "a refusal of nothing is not said");
    }

    /// Checks that each file's first line names the registry it is written from, and that each interface says which library it is.
    #[test]
    #[ignore = "needs GAC_KHRONOS"]
    fn each_file_names_its_registry_and_each_trait_its_library() {
        let sets = [
            (&sets::OPENGL_ES, "gl.xml", "/// An OpenGL ES context: each command this set carries as a safe method on the context."),
            (&sets::EGL, "egl.xml", "/// EGL's library: each entry point this set carries as a safe method, each handle a value of the implementation's own type."),
        ];
        for (set, registry, library) in sets {
            let (interface, calls) = written(set);
            let first = format!("// Written by tools/api-crate-generator from Khronos's {registry} (and ANGLE's gl_angle_ext.xml for ANGLE's extensions), pinned in src/khronos/write.rs. Do not edit.");
            assert_eq!([&interface, &calls].map(|text| text.lines().next()), [Some(first.as_str()); 2]);
            assert!(interface.lines().any(|line| line == library), "{library}");
        }
    }

    #[test]
    #[ignore = "needs GAC_KHRONOS"]
    fn the_reason_of_a_call_names_what_each_pointer_holds() {
        let (_, gl) = written(&sets::OPENGL_ES);
        let (_, egl) = written(&sets::EGL);
        let cases = [
            (&gl, "gl.xml: glGetError takes the C types the field declares; plain values only"),
            (&gl, "gl.xml: glClearBufferfv takes the C types the field declares; value_room holds 4 values, the most the command reads"),
            (&egl, "egl.xml: eglDestroySurface takes the C types the field declares; dpy is a Display of this library; surface is a Surface of this library"),
            (&egl, "egl.xml: the address the library gives for eglDestroySurface is of the C signature the registry declares, or null"),
            (&gl, "gl.xml: the address the library gives for glGetError is of the C signature the registry declares, or null"),
        ];
        for (calls, reason) in cases {
            assert_eq!(line_of(calls, reason), format!("#[expect(unsafe_code, reason = \"{reason}\")]"));
        }
    }

    /// Checks that each attribute list says what the glue forces into it: robust access into a context's (EGL 1.5, 3.7.1.5).
    #[test]
    #[ignore = "needs GAC_KHRONOS"]
    fn an_attribute_list_says_what_is_forced_into_it() {
        let (_, egl) = written(&sets::EGL);
        assert_eq!(line_of(&egl, "/// Forced into eglChooseConfig's"), "/// Forced into eglChooseConfig's attribute list: nothing.");
        assert_eq!(line_of(&egl, "const FORCED_EGL_CHOOSE_CONFIG:"), "const FORCED_EGL_CHOOSE_CONFIG: &[(i32, i32)] = &[];");
        assert!(line_of(&egl, "/// Forced into eglCreateContext's").starts_with("/// Forced into eglCreateContext's attribute list: OpenGL ES leaves a shader's or a draw's read outside a buffer undefined"));
        assert_eq!(line_of(&egl, "const FORCED_EGL_CREATE_CONTEXT:"), "const FORCED_EGL_CREATE_CONTEXT: &[(i32, i32)] = &[(constants::CONTEXT_OPENGL_ROBUST_ACCESS, constants::TRUE)];");
    }
}
