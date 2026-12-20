//! Writes Gallium's recording implementation, `crates/gallium/implementation/recording` (AC8 step 2).
//!
//! It implements both traits, records every call with its arguments as the implementation received them (Debug text)
//! and makes a plain object for every object asked for, so the serving glue's tests can see what reached it.
//!
//! Written by `api-crate-generator gallium` from the methods the trait layer wrote.

use std::fmt::Write as _;
use std::path::Path;

use crate::cheader::{NAME_LIST_SEPARATOR, WORD_SEPARATOR};
use crate::names::PATH_SEPARATOR;
use crate::rust_types;

const HEADER: &str = "// Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit.\n";
/// The recording crate's source up to its two trait implementations.
const RECORDING_TEMPLATE: &str = include_str!("../templates/gallium/recording.rs");
/// The recording crate's manifest.
const RECORDING_MANIFEST: &str = include_str!("../templates/gallium/recording.toml");
/// The start of the screen's implementation, before its kinds and methods.
const SCREEN_IMPLEMENTATION_START: &str = "impl Gallium for Recording {\n    type Compiler = wcontainers_mesa_compiler_direct::Bridge;\n    type Context = RecordingContext;\n";
/// The end of the screen's implementation and the start of the context's, before its methods.
const CONTEXT_IMPLEMENTATION_START: &str = "}\n\nimpl GalliumContext for RecordingContext {\n    type Screen = Recording;\n\n";
/// The end of the context's implementation.
const IMPLEMENTATION_END: &str = "}\n";
/// The folder of a crate's implementations.
const IMPLEMENTATIONS_FOLDER: &str = "implementation";
/// The recording implementation's folder.
const RECORDING_FOLDER: &str = "recording";
/// The recording implementation's source file.
const SOURCE_FILE: &str = "implementation.rs";
/// The recording implementation's manifest file.
const MANIFEST_FILE: &str = "Cargo.toml";
/// The kind the screen's trait is, which is no `Object`.
const SCREEN_KIND: &str = "Screen";
/// The kind the context's trait is, which is no `Object`.
const CONTEXT_KIND: &str = "Context";
/// The start of generic arguments, a comma inside which is the type's.
const GENERIC_OPEN: char = '<';
/// The end of generic arguments.
const GENERIC_CLOSE: char = '>';
/// The start of a tuple or of a function's parameters, a comma inside which is the type's.
const GROUP_OPEN: char = '(';
/// The end of a tuple or of a function's parameters.
const GROUP_CLOSE: char = ')';
/// The mark between two parameters.
const PARAM_SEPARATOR: char = ',';
/// The mark between a parameter's name and its type.
const PARAM_TYPE_SEPARATOR: &str = ": ";
/// The start of a reference type.
const REFERENCE: char = '&';
/// The return type of a yes or no answer, and the recording's answer.
const YES_RETURN: (&str, &str) = (rust_types::BOOL, "true");
/// The return type of bytes, and the recording's bytes.
const BYTES_RETURN: (&str, &str) = ("Vec<u8>", "b\"recording\".to_vec()");
/// The return type of a count, and the recording's count.
const COUNT_RETURN: (&str, &str) = (rust_types::U64, "0");
/// The screen's return of a new context, and the recording's context; only the screen's trait has `Self::Context`.
const CONTEXT_RETURN: (&str, &str) = ("Option<Self::Context>", "Some(RecordingContext { log: Arc::clone(&self.log) })");
/// The start of a plain data module's type, and the end of the recording's value of it: its zero.
const VALUES_RETURN: (&str, &str) = ("values::", "(0)");
/// The start of a mapping's return type, and the recording's mapping.
const MAPPED_RETURN: (&str, &str) = ("Option<Mapped<", "Some(Mapped { mapping: self.log.made(\"Mapping\"), bytes: vec![0; MAPPED_BYTES], stride: 0, layer_stride: 0 })");
/// The start of an optional type, which is a new object's.
const OPTION_START: &str = "Option<";
/// The text before and after the kind in the recording's new object.
const MADE_RETURN: (&str, &str) = ("Some(self.log.made(\"", "\"))");
/// The start of a turn's return type.
const RESULT_START: &str = "Result<";
/// The text before and after the parameter a turn hands on.
const TURNED_RETURN: (&str, &str) = ("Ok(", ")");
/// The type of the Mesa compiler's program, which has no Debug text.
const PROGRAM_TYPE: &str = "MesaCompiler";
/// A method's receiver.
const RECEIVER: &str = "&self";

/// Splits parameter texts at their top-level commas.
///
/// `program: P, state: &S` is two. A comma inside `<>` or `()` is the type's; no Rust type has a comma directly inside
/// `[]`.
fn split_params(params: &[String]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for text in params {
        let mut depth = i32::default();
        let mut current = String::new();
        for character in text.chars() {
            match character {
                GENERIC_OPEN | GROUP_OPEN => depth += 1,
                GENERIC_CLOSE | GROUP_CLOSE => depth -= 1,
                PARAM_SEPARATOR if depth == 0 => {
                    out.push(std::mem::take(&mut current));
                    continue;
                }
                _ => {}
            }
            current.push(character);
        }
        out.push(current);
    }
    out.iter().filter_map(|param| param.trim().split_once(PARAM_TYPE_SEPARATOR).map(|(name, ty)| (name.to_string(), ty.to_string()))).collect()
}

/// Returns the value a recording method returns for a return type, or none where no rule makes one.
fn returned(ret: &str, params: &[(String, String)]) -> Option<String> {
    let last = |text: &str| text.trim_end_matches(GENERIC_CLOSE).rsplit(PATH_SEPARATOR).next().unwrap_or_default().to_string();
    let fixed = [YES_RETURN, BYTES_RETURN, COUNT_RETURN, CONTEXT_RETURN];
    if ret.is_empty() {
        return Some(String::new());
    }
    if let Some((_, value)) = fixed.iter().find(|(ty, _)| *ty == ret) {
        return Some((*value).to_string());
    }
    Some(match ret {
        values if values.starts_with(VALUES_RETURN.0) => format!("{values}{}", VALUES_RETURN.1),
        mapped if mapped.starts_with(MAPPED_RETURN.0) => MAPPED_RETURN.1.to_string(),
        made if made.starts_with(OPTION_START) => format!("{}{}{}", MADE_RETURN.0, last(made), MADE_RETURN.1),
        turned if turned.starts_with(RESULT_START) => {
            // A turn: the object taken by value, handed on as the turned kind (every kind but the context is `Object`).
            let (name, _) = params.iter().find(|(_, ty)| !ty.starts_with(REFERENCE) && !ty.starts_with(OPTION_START) && ty.contains(PATH_SEPARATOR))?;
            format!("{}{name}{}", TURNED_RETURN.0, TURNED_RETURN.1)
        }
        _ => return None,
    })
}

fn method(name: &str, params: &[String], ret: &str) -> Result<String, String> {
    let split = split_params(params);
    let value = returned(ret, &split).ok_or_else(|| format!("recording: no value for {name}'s return {ret}"))?;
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
    let receiver = std::iter::once(RECEIVER.to_string()).chain(params.iter().cloned()).collect::<Vec<_>>().join(NAME_LIST_SEPARATOR);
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
        .filter(|(kind, _)| *kind != SCREEN_KIND && *kind != CONTEXT_KIND)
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
    use super::{returned, split_params};

    /// Checks that parameter texts split only at their top-level commas, each into its name and its type.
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
        let params = [("seen", "&<S as G>::Query"), ("maybe", "Option<<S as G>::Query>"), ("count", crate::rust_types::U32), ("taken", "<S as G>::Query")].map(|(name, ty)| (name.to_string(), ty.to_string()));
        let value = |ret: &str| returned(ret, &params);
        assert_eq!(value(""), Some(String::new()));
        assert_eq!(value(crate::rust_types::BOOL), Some("true".to_string()));
        assert_eq!(value(crate::rust_types::U64), Some("0".to_string()));
        assert_eq!(value("Option<Self::Context>"), Some("Some(RecordingContext { log: Arc::clone(&self.log) })".to_string()));
        assert_eq!(value("values::PipeFormat"), Some("values::PipeFormat(0)".to_string()));
        assert_eq!(value("Option<<Self::Screen as Gallium>::Fence>"), Some("Some(self.log.made(\"Fence\"))".to_string()));
        assert_eq!(value("Result<<S as G>::ActiveQuery, <S as G>::Query>"), Some("Ok(taken)".to_string()));
        assert_eq!(returned("Result<A, B>", &params[..3]), None);
        assert_eq!(value("[f32; 2]"), None);
        assert_eq!(value("char"), None);
        // A fixed value is for its type exactly, not for a longer type that starts with it.
        assert_eq!([value("boolean"), value("u64x2"), value("Vec<u8>s")], [None, None, None]);
    }
}
