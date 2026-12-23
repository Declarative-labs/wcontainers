//! Default deny for a Khronos API: every parameter and return of every command a set carries gets one kind.
//!
//! The kind comes from its C type and the registry's attributes (`len`, `class`) or from an exception line of
//! src/khronos/sets.rs. A parameter of no kind fails the generator.

use std::collections::BTreeMap;

use super::registry::{Command, Param, Registry};
use super::sets::{Form, Set};

use crate::c_types;
use crate::names::LINE_BREAK;
use crate::rust_types::{self, BLOCK_OPEN, GROUP_OPEN};

/// A plain C value and the Rust type the trait gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scalar {
    pub rust: &'static str,
    pub c: &'static str,
}

/// Returns the plain value type of both registries a type is; anything else is a handle, a pointer or unknown.
pub fn scalar(ptype: &str) -> Option<Scalar> {
    let same = |t: &'static str| Some(Scalar { rust: t, c: t });
    match ptype {
        "GLenum" | "GLbitfield" | "GLuint" | "EGLenum" => same(rust_types::U32),
        "GLint" | "GLsizei" | "GLfixed" | "GLclampx" | "EGLint" => same(rust_types::I32),
        "GLbyte" => same(rust_types::I8),
        "GLubyte" | "GLchar" | c_types::CHAR => same(rust_types::U8),
        "GLshort" => same(rust_types::I16),
        "GLushort" | "GLhalf" => same(rust_types::U16),
        "GLfloat" | "GLclampf" => same(rust_types::F32),
        "GLdouble" | "GLclampd" => same(rust_types::F64),
        "GLint64" | "GLint64EXT" => same(rust_types::I64),
        "GLuint64" | "GLuint64EXT" | "EGLTime" => same(rust_types::U64),
        "GLboolean" => Some(Scalar { rust: rust_types::BOOL, c: rust_types::U8 }),
        "EGLBoolean" => Some(Scalar { rust: rust_types::BOOL, c: rust_types::U32 }),
        // Pointer-sized offsets and sizes: i64 in the trait (the same on every target), checked into isize.
        "GLintptr" | "GLsizeiptr" | "GLintptrARB" | "GLsizeiptrARB" => Some(Scalar { rust: rust_types::I64, c: rust_types::ISIZE }),
        _ => None,
    }
}

/// Returns the handle kind a type is: an opaque pointer the implementation makes, held as a value of the glue's type.
fn handle(ptype: &str) -> Option<&'static str> {
    match ptype {
        "GLsync" => Some("Fence"),
        "EGLDisplay" => Some("Display"),
        "EGLConfig" => Some("Config"),
        "EGLContext" => Some("Context"),
        "EGLSurface" => Some("Surface"),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub enum Part {
    /// A value passed as it is (a bool as C's 0 or 1, an offset checked into isize).
    Value(Scalar),
    /// A handle of the glue's kind; `optional` when the caller may leave it out.
    Handle { kind: &'static str, optional: bool },
    /// Left out of the trait: the count of the slice at `slice`, its length over `multiplier`, a value of `scalar`.
    CountOf { slice: usize, multiplier: usize, scalar: Scalar },
    /// Values the call reads: `count` names the parameter that tells C how many.
    SliceIn { elem: Scalar },
    /// Values the call writes, at most as many as `count` tells C.
    SliceOut { elem: Scalar },
    /// One value the call writes; returned.
    SingleOut(Scalar),
    /// A zero-ended text the call reads.
    TextIn,
    /// Texts the call reads: with their lengths in the parameter `lengths`, or zero-ended.
    TextsIn { lengths: Option<usize> },
    /// Left out: the lengths of the texts at `texts`.
    LengthsOf { texts: usize },
    /// Bytes the call reads, as many as `count` says.
    BytesIn,
    GuardedOut { elem: Scalar, by: usize, guard: usize, refused: Vec<String> },
    BoundedIn { elem: Scalar, most: usize },
    PixelUnpack { width: usize, height: usize, depth: Option<usize>, format: usize, type_: usize },
    PixelPack { width: usize, height: usize, format: usize, type_: usize },
    CompressedUnpack,
    /// Left out: the size of the compressed bytes at `data`, a value of `scalar`.
    SizeOf { data: usize, scalar: Scalar },
    ArrayBufferOffset,
    ElementBufferOffset,
    /// Bytes that may be absent; `size` names the size parameter, which the trait keeps.
    OptionalBytes { size: usize },
    AttributeList,
    HandlesOut { kind: &'static str, count: usize, written: usize },
    /// Left out: how many handles the call wrote, returned.
    WrittenOf,
    NullOnly,
}

#[derive(Clone, Debug)]
pub enum Return {
    Unit,
    Value(Scalar),
    /// EGL's EGLBoolean: success, which the method returns as `bool`, or as `Option` of what the call wrote.
    Success,
    Handle(&'static str),
    /// A zero-ended text the implementation keeps (`glGetString`): copied out.
    Text,
}

#[derive(Clone, Debug)]
pub struct Method {
    pub command: Command,
    pub parts: Vec<Part>,
    pub ret: Return,
    /// The extensions that carry the command when it is not in the core of the set's version.
    pub extensions: Vec<String>,
    /// Checked before the call: each enabled vertex attribute has a buffer.
    pub draw: bool,
}

pub struct Classified {
    pub methods: Vec<Method>,
    /// The count of parts per kind and of returns per kind, for the report.
    pub counts: BTreeMap<String, usize>,
}

fn position(command: &Command, name: &str) -> Result<usize, String> {
    command.params.iter().position(|p| p.name == name).ok_or_else(|| format!("{}: no parameter {name}", command.name))
}

/// Returns the parameter a `len` (`count`, `count*4`, `n`) names and its multiplier.
fn len_of(command: &Command, len: &str) -> Option<(usize, usize)> {
    let (name, multiplier) = match len.split_once('*') {
        Some((name, by)) => (name, by.parse().ok()?),
        None => (len, 1),
    };
    let at = command.params.iter().position(|p| p.name == name)?;
    Some((at, multiplier))
}

fn form_of(set: &Set, command: &str, param: &str) -> Option<Form> {
    set.forms.iter().find(|(c, p, _)| *c == command && *p == param).map(|(_, _, form)| *form)
}

fn classify_param(set: &Set, command: &Command, index: usize, parts: &mut [Option<Part>]) -> Result<(), String> {
    let param: &Param = &command.params[index];
    let unmapped = || format!("UNMAPPED {}({}): {} pointers {} const {} len {:?}", command.name, param.name, param.ptype, param.pointers, param.is_const, param.len);
    // The value type of the parameter at `at`, which counts or sizes this one.
    let scalar_at = |at: usize| scalar(&command.params[at].ptype).ok_or_else(unmapped);
    if let Some(form) = form_of(set, &command.name, &param.name) {
        let part = match form {
            Form::GuardedOut { by, guard, refused } => {
                let elem = scalar(&param.ptype).ok_or_else(unmapped)?;
                Part::GuardedOut { elem, by: position(command, by)?, guard, refused: refused.iter().map(|r| r.to_string()).collect() }
            }
            Form::BoundedIn { most } => Part::BoundedIn { elem: scalar(&param.ptype).ok_or_else(unmapped)?, most },
            Form::PixelUnpack { depth } => Part::PixelUnpack {
                width: position(command, "width")?,
                height: position(command, "height")?,
                depth: if depth { Some(position(command, "depth")?) } else { None },
                format: position(command, "format")?,
                type_: position(command, "type")?,
            },
            Form::PixelPack => Part::PixelPack {
                width: position(command, "width")?,
                height: position(command, "height")?,
                format: position(command, "format")?,
                type_: position(command, "type")?,
            },
            Form::CompressedUnpack => {
                let size = position(command, param.len.as_deref().ok_or_else(unmapped)?)?;
                parts[size] = Some(Part::SizeOf { data: index, scalar: scalar_at(size)? });
                Part::CompressedUnpack
            }
            Form::ArrayBufferOffset => Part::ArrayBufferOffset,
            Form::ElementBufferOffset => Part::ElementBufferOffset,
            Form::OptionalBytes => Part::OptionalBytes { size: position(command, param.len.as_deref().ok_or_else(unmapped)?)? },
            Form::AttributeList => Part::AttributeList,
            Form::SingleOut => Part::SingleOut(scalar(&param.ptype).ok_or_else(unmapped)?),
            Form::HandlesOut { count, written } => {
                let kind = handle(&param.ptype).ok_or_else(unmapped)?;
                let (count, written) = (position(command, count)?, position(command, written)?);
                parts[count] = Some(Part::CountOf { slice: index, multiplier: 1, scalar: scalar_at(count)? });
                parts[written] = Some(Part::WrittenOf);
                Part::HandlesOut { kind, count, written }
            }
            Form::OptionalHandle => Part::Handle { kind: handle(&param.ptype).ok_or_else(unmapped)?, optional: true },
            Form::NullOnly => Part::NullOnly,
        };
        parts[index] = Some(part);
        return Ok(());
    }
    if parts[index].is_some() {
        return Ok(());
    }
    let part = match (param.pointers, param.ptype.as_str()) {
        (0, ptype) => {
            if let Some(kind) = handle(ptype) {
                Part::Handle { kind, optional: false }
            } else {
                Part::Value(scalar(ptype).ok_or_else(unmapped)?)
            }
        }
        // A zero-ended text with no length: `const GLchar *name`.
        (1, "GLchar" | c_types::CHAR) if param.is_const && matches!(param.len.as_deref(), None | Some("COMPSIZE()")) => Part::TextIn,
        // Texts: `const GLchar *const*string` of `count`, with `const GLint *length` of the same count, or alone.
        (2, "GLchar") if param.is_const && param.inner_const => {
            let (count, _) = len_of(command, param.len.as_deref().ok_or_else(unmapped)?).ok_or_else(unmapped)?;
            let lengths = command.params.iter().position(|p| p.name == "length" && p.is_const && p.pointers == 1 && p.len == param.len);
            if let Some(lengths) = lengths {
                parts[lengths] = Some(Part::LengthsOf { texts: index });
            }
            parts[count] = Some(Part::CountOf { slice: index, multiplier: 1, scalar: scalar_at(count)? });
            Part::TextsIn { lengths }
        }
        // Bytes read with a size: `const void *data` of `size`.
        (1, c_types::VOID) if param.is_const => {
            let (count, multiplier) = len_of(command, param.len.as_deref().ok_or_else(unmapped)?).ok_or_else(unmapped)?;
            if multiplier != 1 {
                return Err(unmapped());
            }
            parts[count] = Some(Part::CountOf { slice: index, multiplier: 1, scalar: scalar_at(count)? });
            Part::BytesIn
        }
        (1, ptype) => {
            let elem = scalar(ptype).ok_or_else(unmapped)?;
            let len = param.len.as_deref().ok_or_else(unmapped)?;
            if len == "1" && !param.is_const {
                Part::SingleOut(elem)
            } else {
                let (count, multiplier) = len_of(command, len).ok_or_else(unmapped)?;
                parts[count] = Some(Part::CountOf { slice: index, multiplier, scalar: scalar_at(count)? });
                if param.is_const { Part::SliceIn { elem } } else { Part::SliceOut { elem } }
            }
        }
        _ => return Err(unmapped()),
    };
    parts[index] = Some(part);
    Ok(())
}

fn classify_return(command: &Command) -> Result<Return, String> {
    let ret = &command.ret;
    let unmapped = || format!("UNMAPPED {}(return): {} pointers {}", command.name, ret.ptype, ret.pointers);
    Ok(match (ret.pointers, ret.ptype.as_str()) {
        (0, c_types::VOID) | (0, "") => Return::Unit,
        (0, "EGLBoolean") => Return::Success,
        (0, ptype) => match handle(ptype) {
            Some(kind) => Return::Handle(kind),
            None => Return::Value(scalar(ptype).ok_or_else(unmapped)?),
        },
        (1, "GLubyte" | c_types::CHAR) if ret.is_const => Return::Text,
        _ => return Err(unmapped()),
    })
}

/// Classifies every command of the set, in the set's order; every failure is listed, then the generator fails.
pub fn classify(registry: &Registry, set: &Set) -> Result<Classified, String> {
    let mut methods = Vec::new();
    let mut failures = Vec::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for name in set.commands {
        let Some(command) = registry.commands.get(*name) else {
            failures.push(format!("{name}: not in the registry"));
            continue;
        };
        let extensions = if registry.in_core(name, set.api, set.core_up_to) { Vec::new() } else { registry.extensions_of(name, set.api) };
        if extensions.is_empty() && !registry.in_core(name, set.api, set.core_up_to) {
            failures.push(format!("{name}: neither in {} {} nor in an extension of it", set.api, set.core_up_to));
            continue;
        }
        let mut parts: Vec<Option<Part>> = vec![None; command.params.len()];
        let mut failed = false;
        // Forms and arrays first mark the parameters they take over (counts, lengths, sizes).
        for index in 0..command.params.len() {
            if let Err(error) = classify_param(set, command, index, &mut parts) {
                failures.push(error);
                failed = true;
            }
        }
        // A count left of an array seen later was classified as a value first: the array's pass marks it again.
        for index in 0..command.params.len() {
            if matches!(parts[index], Some(Part::SliceIn { .. } | Part::SliceOut { .. } | Part::TextsIn { .. } | Part::BytesIn)) {
                let _ = classify_param(set, command, index, &mut parts);
            }
        }
        let ret = match classify_return(command) {
            Ok(ret) => ret,
            Err(error) => {
                failures.push(error);
                continue;
            }
        };
        if failed {
            continue;
        }
        let Some(parts) = parts.into_iter().collect::<Option<Vec<Part>>>() else {
            failures.push(format!("{name}: a parameter of no kind"));
            continue;
        };
        for part in &parts {
            let kind = format!("{part:?}");
            let kind = kind.split([' ', GROUP_OPEN, BLOCK_OPEN]).next().unwrap_or_default().to_string();
            *counts.entry(format!("part {kind}")).or_default() += 1;
        }
        let ret_kind = format!("{ret:?}");
        *counts.entry(format!("return {}", ret_kind.split([GROUP_OPEN, ' ']).next().unwrap_or_default())).or_default() += 1;
        methods.push(Method { command: command.clone(), parts, ret, extensions, draw: set.draws.contains(name) });
    }
    // Every exception line must name a command and a parameter of the set.
    for (command, param, _) in set.forms {
        if !set.commands.contains(command) || registry.commands.get(*command).is_none_or(|c| !c.params.iter().any(|p| p.name == *param)) {
            failures.push(format!("stale exception line: {command}({param})"));
        }
    }
    if failures.is_empty() { Ok(Classified { methods, counts }) } else { Err(failures.join(LINE_BREAK)) }
}

#[cfg(test)]
mod made_up_registries {
    use super::super::registry;
    use super::super::sets::{Form, Set};
    use super::{Part, Return, Scalar, classify, scalar};

    /// Returns a set carrying `commands`, with `forms` as its exception lines.
    fn set(commands: &'static [&'static str], forms: &'static [(&'static str, &'static str, Form)]) -> Set {
        Set {
            folder: "made-up",
            top: "MadeUp",
            summary: "A made-up set.",
            api: "gles2",
            core_up_to: "2.0",
            command_prefix: "gl",
            value_prefix: "GL_",
            commands,
            inside: &[],
            extensions: &[],
            values: &[],
            forms,
            forced: &[],
            composed: &[],
            draws: &[],
            left_out: &[],
        }
    }

    /// Returns a registry of `commands`, each the inside of a `<command>` element, all in GL ES 2.0.
    fn registry_of(commands: &[&str]) -> registry::Registry {
        let names: String = commands
            .iter()
            .filter_map(|command| command.split("<name>").nth(1)?.split("</name>").next())
            .map(|name| format!("<command name=\"{name}\"/>"))
            .collect();
        let body: String = commands.iter().map(|command| format!("<command>{command}</command>")).collect();
        let text = format!("<registry><commands>{body}</commands><feature api=\"gles2\" number=\"2.0\"><require>{names}</require></feature></registry>");
        registry::read(&text, "gles2").expect("the made-up registry reads")
    }

    /// Returns the parts of the one command of a made-up registry, or the generator's failure.
    fn parts_of(command: &str, forms: &'static [(&'static str, &'static str, Form)], commands: &'static [&'static str]) -> Result<Vec<Part>, String> {
        classify(&registry_of(&[command]), &set(commands, forms)).map(|classified| classified.methods[0].parts.clone())
    }

    /// Checks that each plain value type is its C type's Rust type, as khrplatform.h declares it.
    ///
    /// The trait's bool is C's GLboolean (an unsigned char) or EGLBoolean (an unsigned int).
    #[test]
    fn each_value_type_is_its_c_types_rust_type() {
        let cases = [
            ("GLbyte", crate::rust_types::I8, crate::rust_types::I8),
            ("GLubyte", crate::rust_types::U8, crate::rust_types::U8),
            (crate::c_types::CHAR, crate::rust_types::U8, crate::rust_types::U8),
            ("GLshort", crate::rust_types::I16, crate::rust_types::I16),
            ("GLushort", crate::rust_types::U16, crate::rust_types::U16),
            ("GLhalf", crate::rust_types::U16, crate::rust_types::U16),
            ("GLdouble", crate::rust_types::F64, crate::rust_types::F64),
            ("GLclampd", crate::rust_types::F64, crate::rust_types::F64),
            ("GLfloat", crate::rust_types::F32, crate::rust_types::F32),
            ("GLboolean", crate::rust_types::BOOL, crate::rust_types::U8),
            ("EGLBoolean", crate::rust_types::BOOL, crate::rust_types::U32),
            ("EGLint", crate::rust_types::I32, crate::rust_types::I32),
        ];
        for (ptype, rust, c) in cases {
            assert_eq!(scalar(ptype), Some(Scalar { rust, c }), "{ptype}");
        }
        assert_eq!(scalar("GLsync"), None);
    }

    /// Checks that a text is a const char pointer of no length.
    ///
    /// A writable one with no length fails; a const one with a count is an array.
    #[test]
    fn a_text_is_a_const_char_pointer_of_no_length() {
        let made = parts_of("<proto>void <name>glNamed</name></proto><param>const <ptype>GLchar</ptype> *<name>name</name></param>", &[], &["glNamed"]);
        assert!(matches!(made.as_deref(), Ok([Part::TextIn])), "{made:?}");
        // C's own `char`, as egl.xml writes it, with no `<ptype>`.
        let plain = parts_of("<proto>void <name>glNamed</name></proto><param>const char *<name>name</name></param>", &[], &["glNamed"]);
        assert!(matches!(plain.as_deref(), Ok([Part::TextIn])), "{plain:?}");
        let written = parts_of("<proto>void <name>glNamed</name></proto><param><ptype>GLchar</ptype> *<name>name</name></param>", &[], &["glNamed"]);
        assert!(written.is_err_and(|error| error.contains("UNMAPPED glNamed(name)")));
        let counted = parts_of(
            "<proto>void <name>glNamed</name></proto><param><ptype>GLsizei</ptype> <name>count</name></param><param len=\"count\">const <ptype>GLchar</ptype> *<name>name</name></param>",
            &[],
            &["glNamed"],
        );
        assert!(matches!(counted.as_deref(), Ok([Part::CountOf { slice: 1, multiplier: 1, .. }, Part::SliceIn { .. }])), "{counted:?}");
    }

    /// Checks that texts are `const GLchar *const*`, with lengths only from a const `length` of the same count.
    #[test]
    fn texts_are_const_pointers_to_const_with_their_own_lengths() {
        const TEXTS: &str = "<proto>void <name>glSource</name></proto><param><ptype>GLsizei</ptype> <name>count</name></param><param len=\"count\">const <ptype>GLchar</ptype> *const*<name>string</name></param>";
        let with = format!("{TEXTS}<param len=\"count\">const <ptype>GLint</ptype> *<name>length</name></param>");
        let made = parts_of(&with, &[], &["glSource"]);
        assert!(matches!(made.as_deref(), Ok([Part::CountOf { slice: 1, .. }, Part::TextsIn { lengths: Some(2) }, Part::LengthsOf { texts: 1 }])), "{made:?}");
        // A const array of the same count not named `length` is no lengths.
        let sizes = format!("{TEXTS}<param len=\"count\">const <ptype>GLint</ptype> *<name>sizes</name></param>");
        let made = parts_of(&sizes, &[], &["glSource"]);
        assert!(matches!(made.as_deref(), Ok([_, Part::TextsIn { lengths: None }, Part::SliceIn { .. }])), "{made:?}");
        // A `length` of another count is no lengths.
        let other = "<proto>void <name>glSource</name></proto><param><ptype>GLsizei</ptype> <name>count</name></param><param><ptype>GLsizei</ptype> <name>other</name></param><param len=\"count\">const <ptype>GLchar</ptype> *const*<name>string</name></param><param len=\"other\">const <ptype>GLint</ptype> *<name>length</name></param>";
        let made = parts_of(other, &[], &["glSource"]);
        assert!(matches!(made.as_deref(), Ok([_, _, Part::TextsIn { lengths: None }, Part::SliceIn { .. }])), "{made:?}");
        // Pointers to pointers that are not both const fail.
        for written in ["<ptype>GLchar</ptype> **", "const <ptype>GLchar</ptype> **", "<ptype>GLchar</ptype> *const*"] {
            let text = format!("<proto>void <name>glSource</name></proto><param><ptype>GLsizei</ptype> <name>count</name></param><param len=\"count\">{written}<name>string</name></param>");
            assert!(parts_of(&text, &[], &["glSource"]).is_err_and(|error| error.contains("UNMAPPED glSource(string)")), "{written}");
        }
    }

    /// Checks that bytes the call reads are a const void pointer, and a writable one fails.
    #[test]
    fn bytes_read_are_a_const_void_pointer() {
        const BYTES: &str = "<proto>void <name>glData</name></proto><param><ptype>GLsizeiptr</ptype> <name>size</name></param>";
        let made = parts_of(&format!("{BYTES}<param len=\"size\">const void *<name>data</name></param>"), &[], &["glData"]);
        assert!(matches!(made.as_deref(), Ok([Part::CountOf { slice: 1, .. }, Part::BytesIn])), "{made:?}");
        let written = parts_of(&format!("{BYTES}<param len=\"size\">void *<name>data</name></param>"), &[], &["glData"]);
        assert!(written.is_err_and(|error| error.contains("UNMAPPED glData(data)")));
    }

    /// Checks that a count or a size is a value of its own parameter's type, never of the type it counts.
    ///
    /// Each count here is a GLuint (C's unsigned int) or a GLsizeiptr (C's signed pointer-sized integer), never the
    /// GLsizei of the pinned registries.
    #[test]
    fn a_count_or_a_size_is_a_value_of_its_own_parameters_type() {
        let unsigned = Scalar { rust: crate::rust_types::U32, c: crate::rust_types::U32 };
        let pointer_sized = Scalar { rust: crate::rust_types::I64, c: crate::rust_types::ISIZE };
        let float = Scalar { rust: crate::rust_types::F32, c: crate::rust_types::F32 };
        let signed = Scalar { rust: crate::rust_types::I32, c: crate::rust_types::I32 };
        // Compressed bytes sized by a GLuint.
        let made = parts_of(
            "<proto>void <name>glPacked</name></proto><param><ptype>GLuint</ptype> <name>size</name></param><param len=\"size\">const void *<name>data</name></param>",
            &[("glPacked", "data", Form::CompressedUnpack)],
            &["glPacked"],
        );
        assert!(matches!(made.as_deref(), Ok([Part::SizeOf { data: 1, scalar }, Part::CompressedUnpack]) if *scalar == unsigned), "{made:?}");
        // Handles written, as many as a GLuint says room for.
        let made = parts_of(
            "<proto><ptype>EGLBoolean</ptype> <name>eglPick</name></proto><param><ptype>EGLSurface</ptype> *<name>configs</name></param><param><ptype>GLuint</ptype> <name>room</name></param><param><ptype>EGLint</ptype> *<name>written</name></param>",
            &[("eglPick", "configs", Form::HandlesOut { count: "room", written: "written" })],
            &["eglPick"],
        );
        assert!(
            matches!(made.as_deref(), Ok([Part::HandlesOut { kind: "Surface", count: 1, written: 2 }, Part::CountOf { slice: 0, multiplier: 1, scalar }, Part::WrittenOf]) if *scalar == unsigned),
            "{made:?}"
        );
        // Texts counted by a GLuint.
        let made = parts_of(
            "<proto>void <name>glSource</name></proto><param><ptype>GLuint</ptype> <name>count</name></param><param len=\"count\">const <ptype>GLchar</ptype> *const*<name>string</name></param>",
            &[],
            &["glSource"],
        );
        assert!(matches!(made.as_deref(), Ok([Part::CountOf { slice: 1, multiplier: 1, scalar }, Part::TextsIn { lengths: None }]) if *scalar == unsigned), "{made:?}");
        // Bytes counted by a GLuint and by a GLsizeiptr.
        for (ptype, expected) in [("GLuint", unsigned), ("GLsizeiptr", pointer_sized)] {
            let text = format!("<proto>void <name>glData</name></proto><param><ptype>{ptype}</ptype> <name>size</name></param><param len=\"size\">const void *<name>data</name></param>");
            let made = parts_of(&text, &[], &["glData"]);
            assert!(matches!(made.as_deref(), Ok([Part::CountOf { slice: 1, multiplier: 1, scalar }, Part::BytesIn]) if *scalar == expected), "{ptype}: {made:?}");
        }
        // Values read, four per GLuint count, and values written, as many as a GLsizeiptr says.
        let made = parts_of(
            "<proto>void <name>glValues</name></proto><param><ptype>GLuint</ptype> <name>count</name></param><param len=\"count*4\">const <ptype>GLfloat</ptype> *<name>values</name></param>",
            &[],
            &["glValues"],
        );
        assert!(matches!(made.as_deref(), Ok([Part::CountOf { slice: 1, multiplier: 4, scalar }, Part::SliceIn { elem }]) if *scalar == unsigned && *elem == float), "{made:?}");
        let made = parts_of(
            "<proto>void <name>glGetValues</name></proto><param><ptype>GLsizeiptr</ptype> <name>count</name></param><param len=\"count\"><ptype>GLint</ptype> *<name>values</name></param>",
            &[],
            &["glGetValues"],
        );
        assert!(matches!(made.as_deref(), Ok([Part::CountOf { slice: 1, multiplier: 1, scalar }, Part::SliceOut { elem }]) if *scalar == pointer_sized && *elem == signed), "{made:?}");
        // A count after the values it counts keeps the mark the values gave it, in its own type.
        let made = parts_of(
            "<proto>void <name>glLate</name></proto><param len=\"count\">const <ptype>GLfloat</ptype> *<name>values</name></param><param><ptype>GLuint</ptype> <name>count</name></param>",
            &[],
            &["glLate"],
        );
        assert!(matches!(made.as_deref(), Ok([Part::SliceIn { elem }, Part::CountOf { slice: 0, multiplier: 1, scalar }]) if *scalar == unsigned && *elem == float), "{made:?}");
    }

    /// Checks that a value a form takes is of its own parameter's type.
    #[test]
    fn a_value_a_form_takes_is_of_its_own_parameters_type() {
        let made = parts_of(
            "<proto>void <name>glGetMade</name></proto><param><ptype>GLenum</ptype> <name>pname</name></param><param len=\"COMPSIZE(pname)\"><ptype>GLint64</ptype> *<name>params</name></param>",
            &[("glGetMade", "params", Form::GuardedOut { by: "pname", guard: 4, refused: &[] })],
            &["glGetMade"],
        );
        let enumerant = Scalar { rust: crate::rust_types::U32, c: crate::rust_types::U32 };
        let wide = Scalar { rust: crate::rust_types::I64, c: crate::rust_types::I64 };
        assert!(
            matches!(made.as_deref(), Ok([Part::Value(by), Part::GuardedOut { elem, by: 0, guard: 4, refused }]) if *by == enumerant && *elem == wide && refused.is_empty()),
            "{made:?}"
        );
        let made = parts_of(
            "<proto>void <name>glMade</name></proto><param><ptype>GLenum</ptype> <name>pname</name></param><param len=\"COMPSIZE(pname)\">const <ptype>GLshort</ptype> *<name>params</name></param>",
            &[("glMade", "params", Form::BoundedIn { most: 4 })],
            &["glMade"],
        );
        let short = Scalar { rust: crate::rust_types::I16, c: crate::rust_types::I16 };
        assert!(matches!(made.as_deref(), Ok([Part::Value(_), Part::BoundedIn { elem, most: 4 }]) if *elem == short), "{made:?}");
        let made = parts_of(
            "<proto>void <name>eglQueryMade</name></proto><param><ptype>EGLTime</ptype> *<name>time</name></param>",
            &[("eglQueryMade", "time", Form::SingleOut)],
            &["eglQueryMade"],
        );
        let time = Scalar { rust: crate::rust_types::U64, c: crate::rust_types::U64 };
        assert!(matches!(made.as_deref(), Ok([Part::SingleOut(elem)]) if *elem == time), "{made:?}");
        // One value written, marked by a length of 1.
        let made = parts_of("<proto>void <name>glGetOne</name></proto><param len=\"1\"><ptype>GLushort</ptype> *<name>value</name></param>", &[], &["glGetOne"]);
        let half = Scalar { rust: crate::rust_types::U16, c: crate::rust_types::U16 };
        assert!(matches!(made.as_deref(), Ok([Part::SingleOut(elem)]) if *elem == half), "{made:?}");
    }

    /// Checks that a returned text is a const GLubyte or char pointer, and a writable one fails.
    #[test]
    fn a_returned_text_is_const() {
        let text = |ret: &str| registry_of(&[&format!("<proto>{ret}<name>glString</name></proto>")]);
        let made = classify(&text("const <ptype>GLubyte</ptype> *"), &set(&["glString"], &[]));
        assert!(made.is_ok_and(|classified| matches!(classified.methods[0].ret, Return::Text)));
        let written = classify(&text("<ptype>GLubyte</ptype> *"), &set(&["glString"], &[]));
        assert!(written.is_err_and(|error| error.contains("UNMAPPED glString(return)")));
    }

    /// Checks that an exception line naming a command or a parameter the set lacks fails as stale.
    #[test]
    fn an_exception_line_outside_the_set_is_stale() {
        const COMMANDS: [&str; 2] = [
            "<proto>void <name>glKept</name></proto><param><ptype>GLuint</ptype> <name>value</name></param>",
            "<proto>void <name>glOther</name></proto><param>const void *<name>pointer</name></param>",
        ];
        let registry = registry_of(&COMMANDS);
        assert!(classify(&registry, &set(&["glKept"], &[])).is_ok());
        let outside = classify(&registry, &set(&["glKept"], &[("glOther", "pointer", Form::ArrayBufferOffset)]));
        assert!(outside.is_err_and(|error| error == "stale exception line: glOther(pointer)"));
        let lacking = classify(&registry, &set(&["glKept"], &[("glKept", "pointer", Form::ArrayBufferOffset)]));
        assert!(lacking.is_err_and(|error| error == "stale exception line: glKept(pointer)"));
    }
}
