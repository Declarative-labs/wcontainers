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
/// The end of the context's implementation, and the tests of the answers' values after it.
const IMPLEMENTATION_END: &str = concat!("}\n\n", include_str!("../templates/gallium/recording_tests.rs"));
/// The recording implementation's folder.
const RECORDING_FOLDER: &str = "recording";
/// The mark between a parameter's name and its type.
const PARAM_TYPE_SEPARATOR: &str = ": ";
/// The return type of a yes or no answer, and the recording's answer.
const YES_RETURN: (&str, &str) = (rust_types::BOOL, "true");
/// The text before and after the method's name in the recording's bytes, which are each method's own.
const TEXT_RETURN: (&str, &str) = ("b\"recording ", "\".to_vec()");
/// The return type of a count, and the recording's count.
const COUNT_RETURN: (&str, &str) = (rust_types::U64, "u64::from(self.log.number())");
/// The screen's return of a new context, and the recording's context; only the screen's trait has `Self::Context`.
const CONTEXT_RETURN: (&str, &str) = ("Option<Self::Context>", "Some(RecordingContext { log: Arc::clone(&self.log) })");
/// The start of a plain data module's type, and the end of the recording's value of it: the next number.
const VALUES_RETURN: (&str, &str) = ("values::", "(self.log.number())");
/// The start of a mapping's return type, and the recording's mapping.
const MAPPED_RETURN: (&str, &str) = (MAPPED_START, "Some(Mapped { mapping: self.log.made(\"Mapping\"), bytes: self.log.bytes(), stride: self.log.number(), layer_stride: u64::from(self.log.number()) })");
/// The text before and after the kind in the recording's new object.
const MADE_RETURN: (&str, &str) = ("Some(self.log.made(\"", "\"))");
/// The text before and after the parameter a turn hands on.
const TURNED_RETURN: (&str, &str) = ("Ok(", ")");
/// The type of the Mesa compiler's program, which has no Debug text.
const PROGRAM_TYPE: &str = "MesaCompiler";

/// Splits parameter texts at their top-level commas, each into its name and its type: `program: P, state: &S` is two.
fn split_params(params: &[String]) -> Vec<(String, String)> {
    let split = params.iter().flat_map(|text| rust_types::split_types(text));
    split.filter_map(|param| param.split_once(PARAM_TYPE_SEPARATOR).map(|(name, ty)| (name.to_string(), ty.to_string()))).collect()
}

/// Returns the value the recording method `name` returns for a return type, or none where no rule makes one.
///
/// No two answers of one type are alike, so that a glue answering one for another is seen.
fn returned(name: &str, ret: &str, params: &[(String, String)]) -> Option<String> {
    let last = |text: &str| text.trim_end_matches(rust_types::GENERIC_CLOSE).rsplit(PATH_SEPARATOR).next().unwrap_or_default().to_string();
    let fixed = [YES_RETURN, COUNT_RETURN, CONTEXT_RETURN];
    if ret.is_empty() {
        return Some(String::new());
    }
    if let Some((_, value)) = fixed.iter().find(|(ty, _)| *ty == ret) {
        return Some((*value).to_string());
    }
    Some(match ret {
        rust_types::OWNED_BYTES => format!("{}{name}{}", TEXT_RETURN.0, TEXT_RETURN.1),
        values if values.starts_with(VALUES_RETURN.0) => format!("{values}{}", VALUES_RETURN.1),
        mapped if mapped.starts_with(MAPPED_RETURN.0) => MAPPED_RETURN.1.to_string(),
        made if made.starts_with(rust_types::OPTION_START) => format!("{}{}{}", MADE_RETURN.0, last(made), MADE_RETURN.1),
        turned if turned.starts_with(rust_types::RESULT_START) => {
            // A turn: the object taken by value, handed on as the turned kind (every kind but the context is `Object`).
            let (name, _) = params.iter().find(|(_, ty)| !ty.starts_with(rust_types::REFERENCE) && !ty.starts_with(rust_types::OPTION_START) && ty.contains(PATH_SEPARATOR))?;
            format!("{}{name}{}", TURNED_RETURN.0, TURNED_RETURN.1)
        }
        _ => return None,
    })
}

fn method(name: &str, params: &[String], ret: &str) -> Result<String, String> {
    let split = split_params(params);
    let value = returned(name, ret, &split).ok_or_else(|| format!("recording: no value for {name}'s return {ret}"))?;
    let shown: Vec<String> = split.iter().map(|(param, ty)| if ty.contains(PROGRAM_TYPE) { format!("{param} <program>") } else { format!("{param} {{{param}:?}}") }).collect();
    let mut body = String::new();
    for (param, ty) in &split {
        if ty.contains(PROGRAM_TYPE) {
            let _ = writeln!(body, "        let _ = &{param};");
        }
    }
    if shown.is_empty() {
        let _ = writeln!(body, "        self.log.record(\"{name}\".to_string());");
    } else {
        let _ = writeln!(body, "        self.log.record(format!(\"{name} {}\"));", shown.join(WORD_SEPARATOR));
    }
    if !value.is_empty() {
        let _ = writeln!(body, "        {value}");
    }
    let receiver = std::iter::once(rust_types::RECEIVER.to_string()).chain(params.iter().cloned()).collect::<Vec<_>>().join(NAME_LIST_SEPARATOR);
    let arrow = if ret.is_empty() { String::new() } else { format!(" -> {ret}") };
    Ok(format!("    fn {name}({receiver}){arrow} {{\n{body}    }}\n\n"))
}

/// Writes the recording crate from the methods (on the screen's trait or not, name, parameters, return).
pub fn generate(methods: &[(bool, String, Vec<String>, String)], crate_folder: &Path) -> Result<String, String> {
    let mut screen = String::new();
    let mut context = String::new();
    for (on_screen, name, params, ret) in methods {
        let text = method(name, params, ret)?;
        if *on_screen { screen.push_str(&text) } else { context.push_str(&text) }
    }
    let kinds: String = crate::gallium::KINDS
        .iter()
        .filter(|(kind, _)| *kind != SCREEN && *kind != CONTEXT)
        .map(|(kind, _)| format!("    type {kind} = Object;\n"))
        .collect();
    let source = format!("{HEADER}{RECORDING_TEMPLATE}{SCREEN_IMPLEMENTATION_START}{kinds}\n{screen}{CONTEXT_IMPLEMENTATION_START}{context}{IMPLEMENTATION_END}");
    let folder = crate_folder.join(IMPLEMENTATIONS_FOLDER).join(RECORDING_FOLDER);
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    std::fs::write(folder.join(SOURCE_FILE), source).map_err(|error| error.to_string())?;
    std::fs::write(folder.join(MANIFEST_FILE), RECORDING_MANIFEST).map_err(|error| error.to_string())?;
    Ok(format!("GALLIUM RECORDING: {} methods\n", methods.len()))
}

#[cfg(test)]
mod tests {
    use super::{method, returned, split_params};

    #[test]
    fn parameters_split_at_top_level_commas() {
        let split = split_params(&["dst: &Surface<'_, Resource>, x: u32".to_string(), "list: &[(u8, u8)], y: u32".to_string()]);
        let expected = [("dst", "&Surface<'_, Resource>"), ("x", crate::rust_types::U32), ("list", "&[(u8, u8)]"), ("y", crate::rust_types::U32)].map(|(name, ty)| (name.to_string(), ty.to_string()));
        assert_eq!(split, expected);
    }

    /// Checks the value returned for each form of return, and none for a form no rule makes or a longer type.
    ///
    /// A turn hands on the one parameter taken by value whose type is a path: not a reference, not an Option.
    #[test]
    fn each_return_has_its_value() {
        let params = [("seen", "&<S as G>::Query"), ("maybe", "Option<<S as G>::Query>"), ("count", crate::rust_types::U32), (crate::cheader::TAKEN, "<S as G>::Query")].map(|(name, ty)| (name.to_string(), ty.to_string()));
        let value = |ret: &str| returned("ask", ret, &params);
        assert_eq!(value(""), Some(String::new()));
        assert_eq!(value(crate::rust_types::BOOL), Some("true".to_string()));
        assert_eq!(value(crate::rust_types::U64), Some("u64::from(self.log.number())".to_string()));
        assert_eq!(value("Vec<u8>"), Some("b\"recording ask\".to_vec()".to_string()));
        assert_eq!(value("Option<Self::Context>"), Some("Some(RecordingContext { log: Arc::clone(&self.log) })".to_string()));
        assert_eq!(value("values::PipeFormat"), Some("values::PipeFormat(self.log.number())".to_string()));
        assert_eq!(value("Option<Mapped<<Self::Screen as Gallium>::Mapping>>"), Some("Some(Mapped { mapping: self.log.made(\"Mapping\"), bytes: self.log.bytes(), stride: self.log.number(), layer_stride: u64::from(self.log.number()) })".to_string()));
        assert_eq!(value("Option<<Self::Screen as Gallium>::Fence>"), Some("Some(self.log.made(\"Fence\"))".to_string()));
        assert_eq!(value("Result<<S as G>::ActiveQuery, <S as G>::Query>"), Some("Ok(taken)".to_string()));
        assert_eq!(returned("ask", "Result<A, B>", &params[..3]), None);
        assert_eq!(value("[f32; 2]"), None);
        assert_eq!(value(crate::c_types::CHAR), None);
        // A fixed value is for its type exactly, not for a longer type that starts with it.
        assert_eq!([value("boolean"), value("u64x2"), value("Vec<u8>s")], [None, None, None]);
    }

    /// Checks a recording method whole: it logs its name and each argument by `Debug`, a program only as one, then answers.
    #[test]
    fn a_method_logs_what_it_received_then_answers() {
        let written = |name: &str, params: &[&str], ret: &str| method(name, &params.iter().map(|param| param.to_string()).collect::<Vec<_>>(), ret);
        assert_eq!(written(crate::gallium::DESTROY, &[], ""), Ok("    fn destroy(&self) {\n        self.log.record(\"destroy\".to_string());\n    }\n\n".to_string()));
        assert_eq!(
            written("finish", &["fence: &F", "timeout: u64"], crate::rust_types::BOOL),
            Ok("    fn finish(&self, fence: &F, timeout: u64) -> bool {\n        self.log.record(format!(\"finish fence {fence:?} timeout {timeout:?}\"));\n        true\n    }\n\n".to_string())
        );
        assert_eq!(
            written("create", &["program: <C as MesaCompiler>::Received, state: &S"], ""),
            Ok("    fn create(&self, program: <C as MesaCompiler>::Received, state: &S) {\n        let _ = &program;\n        self.log.record(format!(\"create program <program> state {state:?}\"));\n    }\n\n".to_string())
        );
        assert_eq!(written("odd", &[], "[f32; 2]"), Err("recording: no value for odd's return [f32; 2]".to_string()));
    }
}
