//! Writes Gallium's recording implementation, `crates/gallium/implementation/recording` (AC8 step 2).
//!
//! It implements both traits, records every call with its arguments as the implementation received them (Debug text)
//! and makes a plain object for every object asked for, so the serving glue's tests can see what reached it.
//!
//! Written by `api-crate-generator gallium` from the methods the trait layer wrote.

use std::fmt::Write as _;
use std::path::Path;

use crate::cheader::WORD_SEPARATOR;
use crate::gallium::{CONTEXT, SCREEN};
use crate::gallium_interface::MAPPED_START;
use crate::names::{NAME_LIST_SEPARATOR, PATH_SEPARATOR};
use crate::rust_types;
use crate::tree::{IMPLEMENTATIONS_FOLDER, MANIFEST_FILE, SOURCE_FILE};

const HEADER: &str = "// Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit.\n";
/// The recording crate's source up to its two trait implementations.
const RECORDING_TEMPLATE: &str = include_str!("../templates/gallium/recording.rs");
/// The recording crate's manifest.
const RECORDING_MANIFEST: &str = include_str!("../templates/gallium/recording.toml");
/// The start of the screen's implementation, before its kinds and methods.
const SCREEN_IMPLEMENTATION_START: &str = "impl Gallium for Recording {\n    type Compiler = wcontainers_mesa_compiler_direct::Bridge;\n    type Context = RecordingContext;\n";
/// The end of the screen's implementation and the start of the context's, before its methods.
const CONTEXT_IMPLEMENTATION_START: &str = "}\n\nimpl GalliumContext for RecordingContext {\n    type Screen = Recording;\n\n";
/// The recording implementation's folder.
const RECORDING_FOLDER: &str = "recording";
/// The mark between a parameter's name and its type.
const PARAM_TYPE_SEPARATOR: &str = ": ";
/// The text before and after the method's name in the recording's answer of yes or no.
const FLAG_RETURN: (&str, &str) = ("self.log.truth(\"", "\")");
/// The text before and after the method's name in the recording's bytes.
const TEXT_RETURN: (&str, &str) = ("self.log.bytes(\"", "\")");
/// The text before and after the method's name in the recording's number of any type.
const NUMBER_RETURN: (&str, &str) = ("self.log.number(\"", "\")");
/// The screen's return of a new context, and the recording's context; only the screen's trait has `Self::Context`.
const CONTEXT_RETURN: (&str, &str) = ("Option<Self::Context>", "(!self.refuses_contexts).then(|| RecordingContext::new(&self.log))");
/// The start of a plain data module's type.
const VALUES_START: &str = "values::";
/// The start of a mapping's return type, and the recording's mapping: its own bytes and strides, each from its number, or none where the
/// answers refuse it.
const MAPPED_RETURN: (&str, &str) = (MAPPED_START, "self.log.object(\"Mapping\").map(|mapping| mapped(mapping, &self.log))");
/// The text before and after the kind in the recording's new object, or none where the answers refuse it.
const MADE_RETURN: (&str, &str) = ("self.log.object(\"", "\")");
/// The type of a context a method may be given, which is shown by its number: its own Debug would show the whole log.
const CONTEXT_GIVEN: &str = "Option<&Self::Context>";
/// The type of bytes a method writes for its caller.
const BYTES_TO_WRITE: &str = "&mut [u8]";
/// The line a method lent a copy begins with.
const DURING: &str = "        self.log.during();\n";
/// How the type of a lent copy a method is given begins: bytes or a list, or a structure given or not that holds client
/// memory (set_constant_buffer's buffer).
const LENT_FORMS: &[&str] = &["&[", "Option<&"];

/// Splits parameter texts at their top-level commas, each into its name and its type: `program: P, state: &S` is two.
fn split_params(params: &[String]) -> Vec<(String, String)> {
    let split = params.iter().flat_map(|text| rust_types::split_types(text));
    split.filter_map(|param| param.split_once(PARAM_TYPE_SEPARATOR).map(|(name, ty)| (name.to_string(), ty.to_string()))).collect()
}

/// Returns the value the recording method `name` returns for a return type, or none where no rule makes one.
///
/// A number, a declared value, a flag or bytes are as the log's `Answers` say.
fn returned(name: &str, ret: &str, params: &[(String, String)]) -> Option<String> {
    let last = |text: &str| text.trim_end_matches(rust_types::GENERIC_CLOSE).rsplit(PATH_SEPARATOR).next().unwrap_or_default().to_string();
    if ret.is_empty() {
        return Some(String::new());
    }
    if ret == CONTEXT_RETURN.0 {
        return Some(CONTEXT_RETURN.1.to_string());
    }
    let named = |(before, after): (&str, &str)| format!("{before}{name}{after}");
    Some(match ret {
        rust_types::BOOL => named(FLAG_RETURN),
        rust_types::OWNED_BYTES => named(TEXT_RETURN),
        rust_types::U8 | rust_types::U16 | rust_types::U32 | rust_types::U64 | rust_types::I32 | rust_types::I64 => named(NUMBER_RETURN),
        values if values.starts_with(VALUES_START) => format!("{values}({})", named(NUMBER_RETURN)),
        mapped if mapped.starts_with(MAPPED_RETURN.0) => MAPPED_RETURN.1.to_string(),
        made if made.starts_with(rust_types::OPTION_START) => format!("{}{}{}", MADE_RETURN.0, last(made), MADE_RETURN.1),
        turned if turned.starts_with(rust_types::RESULT_START) => {
            // A turn: the object taken by value, handed on as the turned kind (every kind but the context is `Object`),
            // or handed back where the answers refuse this method's turns.
            let (param, _) = params.iter().find(|(_, ty)| !ty.starts_with(rust_types::REFERENCE) && !ty.starts_with(rust_types::OPTION_START) && ty.contains(PATH_SEPARATOR))?;
            format!("if self.log.refuses(\"{name}\") {{ Err({param}) }} else {{ Ok({param}) }}")
        }
        _ => return None,
    })
}

/// Returns the statement keeping each handle of a counted object a parameter gives (`Log::keep`), by the parameter's form.
///
/// One handle, one or none, a list of handles or none, a list of them or none; None for a parameter giving no handle
/// itself.
fn kept(param: &str, ty: &str) -> Option<String> {
    let forms = [
        ("&Arc<", format!("self.log.keep({param});")),
        ("Option<&Arc<", format!("if let Some(handle) = {param} {{\n            self.log.keep(handle);\n        }}")),
        ("&[Option<&Arc<", format!("for handle in {param}.iter().flatten() {{\n            self.log.keep(handle);\n        }}")),
        ("Option<&[Option<&Arc<", format!("for handle in {param}.into_iter().flatten().flatten() {{\n            self.log.keep(handle);\n        }}")),
    ];
    forms.into_iter().find(|(form, _)| ty.starts_with(form)).map(|(_, kept)| kept)
}

/// Returns one recording method's text, calling the log's `during` first where the serving glue lends it a copy of memory Mesa's
/// side may change (`lent`: client bytes, or a list).
///
/// A method lent a copy but given no bytes and no list is refused.
fn method(name: &str, params: &[String], ret: &str, lent: bool) -> Result<String, String> {
    let split = split_params(params);
    let value = returned(name, ret, &split).ok_or_else(|| format!("recording: no value for {name}'s return {ret}"))?;
    // (A program is shown as the bridge's received program shows itself: the shader it holds and its stage. It is given
    // back as the method ends.)
    let shown: Vec<String> = split.iter().map(|(param, ty)| if ty == CONTEXT_GIVEN { format!("{param} {{{param}_shown:?}}") } else { format!("{param} {{{param}:?}}") }).collect();
    let mut body = String::new();
    if lent {
        if !split.iter().any(|(_, ty)| LENT_FORMS.iter().any(|form| ty.starts_with(form))) {
            return Err(format!("recording: {name} is lent a copy but given no bytes and no list"));
        }
        body.push_str(DURING);
    }
    // (A context given is shown by its number: its own Debug would show the whole log.)
    for (param, ty) in &split {
        if ty == CONTEXT_GIVEN {
            let _ = writeln!(body, "        let {param}_shown = {param}.map(|context| context.number);");
        }
    }
    if shown.is_empty() {
        let _ = writeln!(body, "        self.log.record(\"{name}\".to_string());");
    } else {
        let _ = writeln!(body, "        self.log.record(format!(\"{name} {}\"));", shown.join(WORD_SEPARATOR));
    }
    for (param, ty) in &split {
        if let Some(kept) = kept(param, ty) {
            let _ = writeln!(body, "        {kept}");
        }
        // (Bytes the implementation writes: the log's bytes for this method, from the first, the rest left as given.)
        if ty == BYTES_TO_WRITE {
            let _ = writeln!(body, "        for (to, from) in {param}.iter_mut().zip(self.log.bytes(\"{name}\")) {{\n            *to = from;\n        }}");
        }
    }
    // A capability the driver fills (G5): set to the seed's own values when the recording fills them.
    if let Some(filled) = crate::gallium::FILLED.iter().find(|filled| filled.field == name) {
        let stage = if filled.by_stage { ", usize::try_from(stage.0).unwrap_or(usize::MAX)" } else { "" };
        let _ = writeln!(body, "        if let Some(seed) = self.caps_seed {{\n            *caps = filled_{name}(seed{stage});\n        }}");
    }
    if !value.is_empty() {
        let _ = writeln!(body, "        {value}");
    }
    let receiver = std::iter::once(rust_types::RECEIVER.to_string()).chain(params.iter().cloned()).collect::<Vec<_>>().join(NAME_LIST_SEPARATOR);
    let arrow = if ret.is_empty() { String::new() } else { format!(" -> {ret}") };
    Ok(format!("    fn {name}({receiver}){arrow} {{\n{body}    }}\n\n"))
}

/// Writes the recording crate from the methods (on the screen's trait or not, name, parameters, return).
///
/// `lent`: the methods whose glue lends a copy only a change shows (`gallium_serve::lending_copies`), each one method.
pub fn generate(methods: &[(bool, String, Vec<String>, String)], header: &crate::cheader::Header, crate_folder: &Path, lent: &[&str]) -> Result<String, String> {
    let (_, filled) = crate::gallium_glue::caps_filled(header)?;
    for name in lent {
        if methods.iter().filter(|(_, method, _, _)| method == name).count() != 1 {
            return Err(format!("recording: {name} is lent a copy but is not one method"));
        }
    }
    let mut screen = String::new();
    let mut context = String::new();
    for (on_screen, name, params, ret) in methods {
        let text = method(name, params, ret, lent.contains(&name.as_str()))?;
        if *on_screen { screen.push_str(&text) } else { context.push_str(&text) }
    }
    let kinds: String = crate::gallium::KINDS
        .iter()
        .filter(|(kind, _)| *kind != SCREEN && *kind != CONTEXT)
        .map(|(kind, _)| format!("    type {kind} = Object;\n"))
        .collect();
    // Every method by the name its log lines start with, once (a screen's and a context's `destroy` are one name).
    let names: std::collections::BTreeSet<&str> = methods.iter().map(|(_, name, _, _)| name.as_str()).collect();
    let listed: String = names.iter().map(|name| format!("    {name:?},\n")).collect();
    // The methods answering a flag or a number each have a place of their own, by which they answer apart.
    let answering = |call: &str| -> String { methods.iter().filter(|(_, name, params, ret)| returned(name, ret, &split_params(params)).is_some_and(|value| value.contains(call))).map(|(_, name, _, _)| format!("    {name:?},\n")).collect() };
    let (flags, numbers) = (answering(FLAG_RETURN.0), answering(NUMBER_RETURN.0));
    let methods_text = format!("\n/// The methods answering a flag.\npub const FLAG_METHODS: &[&str] = &[\n{flags}];\n\n/// The methods answering a number or a declared value.\npub const NUMBER_METHODS: &[&str] = &[\n{numbers}];\n\n/// Every method of the traits by the name its log line starts with, each once (the fuzzing test holds that each is\n/// reached).\npub const METHODS: &[&str] = &[\n{listed}];\n");
    let source = format!("{HEADER}{RECORDING_TEMPLATE}{SCREEN_IMPLEMENTATION_START}{kinds}\n{screen}{CONTEXT_IMPLEMENTATION_START}{context}}}\n{filled}{methods_text}");
    let folder = crate_folder.join(IMPLEMENTATIONS_FOLDER).join(RECORDING_FOLDER);
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    std::fs::write(folder.join(SOURCE_FILE), source).map_err(|error| error.to_string())?;
    std::fs::write(folder.join(MANIFEST_FILE), RECORDING_MANIFEST).map_err(|error| error.to_string())?;
    Ok(format!("GALLIUM RECORDING: {} methods, {} lent a copy\n", methods.len(), lent.len()))
}

#[cfg(test)]
mod tests {
    use super::{kept, method, returned, split_params};

    /// A method lent a copy (bytes, or a list) calls the log's `during` before anything else, and one not lent never does.
    ///
    /// One lent but given no bytes and no list is refused.
    #[test]
    fn only_methods_lent_client_bytes_call_the_hook_first() {
        let lent = method("m", &["data: &[u8]".to_string()], "", true).expect("written");
        assert_eq!(lent, "    fn m(&self, data: &[u8]) {\n        self.log.during();\n        self.log.record(format!(\"m data {data:?}\"));\n    }\n\n");
        let not_lent = method("m", &["data: &[u8]".to_string()], "", false).expect("written");
        assert_eq!(not_lent, "    fn m(&self, data: &[u8]) {\n        self.log.record(format!(\"m data {data:?}\"));\n    }\n\n");
        assert_eq!(method("m", &["n: u32".to_string()], "", true), Err("recording: m is lent a copy but given no bytes and no list".to_string()));
        let list = method("m", &["boxes: &[PipeBox]".to_string()], "", true).expect("written");
        assert_eq!(list, "    fn m(&self, boxes: &[PipeBox]) {\n        self.log.during();\n        self.log.record(format!(\"m boxes {boxes:?}\"));\n    }\n\n");
        let given = method("m", &["boxes: Option<&[PipeBox]>".to_string()], "", true).expect("written");
        assert_eq!(given, "    fn m(&self, boxes: Option<&[PipeBox]>) {\n        self.log.during();\n        self.log.record(format!(\"m boxes {boxes:?}\"));\n    }\n\n");
    }

    /// A context given is shown by its number, and bytes to write are the log's for the method, from the first.
    #[test]
    fn a_context_is_shown_by_its_number_and_bytes_are_written() {
        let written = method("m", &["ctx: Option<&Self::Context>".to_string(), "into: &mut [u8]".to_string()], "", false).expect("written");
        assert_eq!(written, "    fn m(&self, ctx: Option<&Self::Context>, into: &mut [u8]) {\n        let ctx_shown = ctx.map(|context| context.number);\n        self.log.record(format!(\"m ctx {ctx_shown:?} into {into:?}\"));\n        for (to, from) in into.iter_mut().zip(self.log.bytes(\"m\")) {\n            *to = from;\n        }\n    }\n\n");
    }

    /// A parameter text is split only at its own top-level commas.
    #[test]
    fn parameters_split_at_top_level_commas() {
        let split = split_params(&["a: Result<A, B>, b: [u8; 2]".to_string(), "c: u32".to_string()]);
        let expected = [("a", "Result<A, B>"), ("b", "[u8; 2]"), ("c", "u32")].map(|(name, ty)| (name.to_string(), ty.to_string()));
        assert_eq!(split, expected);
    }

    /// Each form of parameter that gives handles of counted objects keeps each, and no other form keeps anything.
    #[test]
    fn handles_given_are_kept() {
        assert_eq!(kept("a", "&Arc<<Self::Screen as Gallium>::Resource>").as_deref(), Some("self.log.keep(a);"));
        assert_eq!(kept("a", "Option<&Arc<R>>").as_deref(), Some("if let Some(handle) = a {\n            self.log.keep(handle);\n        }"));
        assert_eq!(kept("a", "&[Option<&Arc<R>>]").as_deref(), Some("for handle in a.iter().flatten() {\n            self.log.keep(handle);\n        }"));
        assert_eq!(kept("a", "Option<&[Option<&Arc<R>>]>").as_deref(), Some("for handle in a.into_iter().flatten().flatten() {\n            self.log.keep(handle);\n        }"));
        for given in ["&R", "Option<&R>", "&[u8]", "u32", "&FramebufferState<'_, R>", "Arc<R>"] {
            assert_eq!(kept("a", given), None, "{given}");
        }
    }

    /// A turn hands back the object it took by value (not a reference, an option or a number); numbers, declared values,
    /// flags and bytes are the log's answers by the method's name; a return no rule makes a value of has none.
    #[test]
    fn returned_values() {
        let params = [("n", "u32"), ("a", "&<Self::Screen as Gallium>::Query"), ("o", "Option<&<Self::Screen as Gallium>::Query>"), ("q", "<Self::Screen as Gallium>::Query")].map(|(name, ty)| (name.to_string(), ty.to_string()));
        assert_eq!(returned("m", "Result<<Self::Screen as Gallium>::ActiveQuery, <Self::Screen as Gallium>::Query>", &params), Some("if self.log.refuses(\"m\") { Err(q) } else { Ok(q) }".to_string()));
        assert_eq!(returned("m", "f32", &params), None);
        assert_eq!(returned("context_create", "Option<Self::Context>", &params), Some("(!self.refuses_contexts).then(|| RecordingContext::new(&self.log))".to_string()));
        assert_eq!(returned("get_name", "Vec<u8>", &params), Some("self.log.bytes(\"get_name\")".to_string()));
        assert_eq!(returned("m", "u64", &params), Some("self.log.number(\"m\")".to_string()));
        assert_eq!(returned("m", "values::ResetStatus", &params), Some("values::ResetStatus(self.log.number(\"m\"))".to_string()));
        assert_eq!(returned("m", "bool", &params), Some("self.log.truth(\"m\")".to_string()));
        assert_eq!(returned("m", "[f32; 2]", &params), None);
        assert_eq!(returned("m", "Option<<Self::Screen as Gallium>::Blend>", &params), Some("self.log.object(\"Blend\")".to_string()));
    }
}
