//! The generator's front end for a C header (AC11's Mesa compiler bridge, and AC8's Gallium headers next): reads the
//! subset of C those headers are written in (functions, structures, enumerations, numeric defines) and classifies
//! every parameter and return of every function by one row of the Mesa compiler's mapping rule, or lists it unmapped.
//!
//!   api-crate-generator c-header <header>...

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// One parameter (or a function's return, named `return`) as C writes it.
#[derive(Clone, Debug, Default)]
pub struct CParam {
    pub name: String,
    /// The type with `const`, `struct` and `enum` kept, stars and array length removed (`const struct nir_shader`).
    pub base: String,
    pub pointers: usize,
    /// `[N]` after the name: the number or the define's name.
    pub array: Option<String>,
    /// A bit-field's width (`bool primitive_restart:1`).
    pub bits: Option<String>,
}

#[derive(Clone, Debug)]
pub struct CFunction {
    pub name: String,
    pub ret: CParam,
    pub params: Vec<CParam>,
}

#[derive(Debug, Default)]
pub struct Header {
    pub functions: Vec<CFunction>,
    pub structures: BTreeMap<String, Vec<CParam>>,
    pub enumerations: BTreeMap<String, Vec<String>>,
    pub defines: BTreeMap<String, String>,
    /// The structures declared without a body (`struct wc_spirv_shader;`): each a shader at one place of the bridge's
    /// typed chain, opaque to Rust.
    pub handles: Vec<String>,
    /// Function pointer types (`typedef void (*pipe_draw_func)(...)`), by name.
    pub function_types: BTreeMap<String, CFunction>,
    /// A structure's function pointer members (Gallium's `struct pipe_screen`, `struct pipe_context`), each a function
    /// named by its member.
    pub callbacks: BTreeMap<String, Vec<CFunction>>,
    /// The structures that are unions (a member `union { ... } index;` is recorded as the structure
    /// `pipe_draw_info.index`, a union).
    pub unions: Vec<String>,
    /// Every member declaration naming several fields (`float min_lod, max_lod;`): the structure and the names, each a
    /// field of its own. Before 2026-11-27 the reader kept only the last name of such a declaration.
    pub several_names: Vec<(String, Vec<String>)>,
    /// Every enumeration's enumerators with the expression each is given (None where it takes the one before plus
    /// one), in order; an anonymous enumeration is named `anonymous` with its place (`anonymous 3`), a `typedef enum
    /// { ... } name;` by its typedef name, and `enum ENUM_PACKED mesa_prim` by its tag.
    pub enumerators: Vec<(String, Enumerators)>,
    /// Each define's whole text after its name (`(PIPE_FACE_FRONT | PIPE_FACE_BACK)`), for a define without arguments.
    pub define_texts: BTreeMap<String, String>,
    /// The type an API crate gives a C type that names one of its declared values (`enum pipe_format` to
    /// `values::Format`), with the number it holds; filled by that crate's writer after reading.
    pub value_types: BTreeMap<String, (String, &'static str)>,
    /// Every enumerator and define whose value the API crate's writer evaluated, for array lengths such as
    /// `MESA_SHADER_MESH_STAGES` (`(MESA_SHADER_MESH + 1)`).
    pub known_numbers: BTreeMap<String, i64>,
    /// Fields declared `unsigned` whose comment names the values they hold (`unsigned func:3; /**< PIPE_FUNC_x */`):
    /// the structure, the field and the values' common prefix (`PIPE_FUNC_`).
    pub field_families: Vec<(String, String, String)>,
    /// The type an API crate gives such a field, by (structure, field), with its number; filled by that crate's writer.
    pub field_value_types: BTreeMap<(String, String), (String, &'static str)>,
}

/// An enumeration's enumerators, each with the expression it is given (None: the one before plus one).
pub type Enumerators = Vec<(String, Option<String>)>;

impl Header {
    /// The API crate's type of a C type naming one of its declared values, with its number.
    /// The API crate's type of a field declared `unsigned` whose comment names its values.
    pub fn field_value_type(&self, structure: &str, field: &str) -> Option<(String, &'static str)> {
        self.field_value_types.get(&(structure.to_string(), field.to_string())).cloned()
    }

    pub fn value_type(&self, base: &str) -> Option<(String, &'static str)> {
        let name = base.trim_start_matches(CONST_PREFIX).trim_start_matches(ENUM_PREFIX);
        self.value_types.get(name).cloned()
    }
}

impl Header {
    /// The handle a type names (`struct wc_made` or `const struct wc_made`), if it is one.
    pub fn handle(&self, base: &str) -> Option<&str> {
        let name = base.trim_start_matches(CONST_PREFIX).strip_prefix(STRUCT_PREFIX)?;
        self.handles.iter().find(|handle| handle.as_str() == name).map(String::as_str)
    }

    /// Whether the bridge declares `<name>_free`, which gives back what it filled into a structure of that name.
    pub fn freed(&self, name: &str) -> bool {
        let free = format!("{name}{FREE_SUFFIX}");
        self.functions.iter().any(|function| function.name == free)
    }
}

/// What a block comment becomes, as the C preprocessor makes it (C11 5.1.1.2 phase 3).
const COMMENT_SPACE: char = ' ';

/// The end of a line, which ends a line comment and a preprocessor line.
const LINE_END: char = '\n';

/// The keyword that declares a structure (C11 6.7.2.1).
const STRUCT: &str = "struct";
/// The keyword that declares a union (C11 6.7.2.1).
const UNION: &str = "union";
/// The keyword that declares an enumeration (C11 6.7.2.2).
const ENUM: &str = "enum";
/// The keyword that names a type (C11 6.7.8).
const TYPEDEF: &str = "typedef";
/// The type word of a field whose comment may name its values (C11 6.7.2).
const UNSIGNED: &str = "unsigned";
/// The directive whose branch holds when its condition does (C11 6.10.1).
const IF: &str = "#if";
/// The directive whose branch holds when a name is defined (C11 6.10.1).
const IFDEF: &str = "#ifdef";
/// The directive whose branch holds when a name is not defined (C11 6.10.1).
const IFNDEF: &str = "#ifndef";
/// The directive of a further branch with its own condition (C11 6.10.1).
const ELIF: &str = "#elif";
/// The condition an `#ifndef` is read as: it holds, since no header read here defines its name before it.
const ALWAYS_HOLDS: &str = "1";
/// The directive of the branch read when no branch before it held (C11 6.10.1).
const ELSE: &str = "#else";
/// The directive that closes a conditional (C11 6.10.1).
const ENDIF: &str = "#endif";
/// The directive that names a replacement text (C11 6.10.3).
const DEFINE: &str = "#define";
/// The character that starts a preprocessor line (C11 6.10).
const DIRECTIVE_START: char = '#';
/// The operator a condition asks whether a name is defined with (C11 6.10.1).
const DEFINED: &str = "defined";
/// The names that are not defined where the headers are built (x86-64 and ARM64 Linux, by GCC or Clang, as C), and the
/// condition `0`, which never holds (C11 6.10.1).
const NOT_DEFINED_ON_LINUX: &[&str] = &["__cplusplus", "UTIL_ARCH_BIG_ENDIAN", "_WIN32", "_MSC_VER", "DETECT_OS_WINDOWS", "0"];

/// The start of a block comment (C11 6.4.9).
const BLOCK_COMMENT_START: &str = "/*";
/// The end of a block comment (C11 6.4.9).
const BLOCK_COMMENT_END: &str = "*/";
/// The start of a line comment (C11 6.4.9).
const LINE_COMMENT_START: &str = "//";
/// A backslash before a Windows line end, which continues the line (C11 5.1.1.2 phase 2).
const CONTINUED_WINDOWS_LINE: &str = "\\\r\n";
/// A backslash before a line end, which continues the line (C11 5.1.1.2 phase 2).
const CONTINUED_LINE: &str = "\\\n";
/// The text that separates two words when the reader writes them together.
const WORD_SEPARATOR: &str = " ";

/// The parenthesis that opens a parameter list, a condition's name or a function pointer's name (C11 6.7.6).
const OPEN_PARENTHESIS: char = '(';
/// The parenthesis that closes what [`OPEN_PARENTHESIS`] opens (C11 6.7.6).
const CLOSE_PARENTHESIS: char = ')';
/// What opens a function pointer's name: a parenthesis and the pointer's star (C11 6.7.6.3).
const FUNCTION_POINTER_START: &str = "(*";
/// The character that separates parameters, declarators and enumerators (C11 6.7).
const LIST_SEPARATOR: char = ',';
/// The character before a bit-field's width (C11 6.7.2.1).
const BIT_FIELD_WIDTH: char = ':';
/// The bracket that opens an array's length (C11 6.7.6.2).
const ARRAY_START: char = '[';
/// The bracket that closes an array's length (C11 6.7.6.2).
const ARRAY_END: char = ']';
/// The character that declares a pointer (C11 6.7.6.1).
const POINTER: char = '*';
/// The brace that opens a body (C11 6.7.2.1, 6.9.1).
const BODY_START: char = '{';
/// The brace that closes a body (C11 6.7.2.1, 6.9.1).
const BODY_END: char = '}';
/// The character before an enumerator's value (C11 6.7.2.2).
const ENUMERATOR_VALUE: char = '=';
/// The qualifier `const` with the space after it, as a type's text starts with it (C11 6.7.3).
const CONST_PREFIX: &str = "const ";
/// The keyword `enum` with the space after it, as an enumeration type's text starts with it (C11 6.7.2.2).
const ENUM_PREFIX: &str = "enum ";
/// The keyword `struct` with the space after it, as a structure type's text starts with it (C11 6.7.2.1).
const STRUCT_PREFIX: &str = "struct ";
/// A `const` after a pointer's stars, which qualifies the pointer itself (C11 6.7.6.1).
const POINTER_CONST_SUFFIX: &str = " const";
/// The name the reader gives a function's return, as if it were a parameter.
const RETURN: &str = "return";
/// The type of nothing: a return of nothing, and a lone parameter that says the list takes nothing (C11 6.7.6.3).
const VOID: &str = "void";
/// The basic types a parameter's last word may be when the parameter has no name (C11 6.7.2).
const BASIC_TYPES: &[&str] = &[VOID, "int", UNSIGNED, CHAR, "bool", "float", "double", "long", "short"];
/// The keywords a tag follows (C11 6.7.2.3).
const TAG_KEYWORDS: &[&str] = &[STRUCT, ENUM, UNION];
/// The keywords a definition with a body ending at the semicolon after it starts with (C11 6.7).
const TYPE_DEFINING_KEYWORDS: &[&str] = &[STRUCT, UNION, ENUM, TYPEDEF];
/// The start of the name of every handle the bridge declares (crates/nir's bridge.h).
const HANDLE_PREFIX: &str = "wc_";
/// The ending of the name of a function that gives back what the bridge filled in (crates/nir's bridge.h).
const FREE_SUFFIX: &str = "_free";
/// The start of every name of Gallium's declared values a field's comment names (p_defines.h).
const GALLIUM_VALUE_PREFIX: &str = "PIPE_";
/// The character between an outer structure's name and a nested body's member name (`pipe_draw_info.index`).
const NESTED_NAME_SEPARATOR: char = '.';
/// Mesa's macro that puts a declaration in its own cache line (util/u_memory.h:103), with its opening parenthesis.
const EXCLUSIVE_CACHELINE: &str = "EXCLUSIVE_CACHELINE(";
/// The member Mesa's `EXCLUSIVE_CACHELINE` declares beside the one it is given (util/u_memory.h:103).
const CACHE_LINE_SPACE: &str = "char __cl_space[MESA_CACHE_LINE_SIZE]";

/// Returns the words after a leading `keyword`: the text after it, without the white space at either end.
///
/// C separates words by any white space: a line end as well as a space or a tab (C11 6.4).
fn after_keyword<'a>(text: &'a str, keyword: &str) -> Option<&'a str> {
    let rest = text.strip_prefix(keyword)?;
    rest.starts_with(char::is_whitespace).then(|| rest.trim())
}

/// The text without comments, preprocessor lines (the defines kept apart) and `extern "C"` braces.
fn clean(text: &str, defines: &mut BTreeMap<String, String>, define_texts: &mut BTreeMap<String, String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(character) = rest.chars().next() {
        // As the C preprocessor does, a comment becomes one space; a line comment's line end, kept, is that space.
        if let Some(after) = rest.strip_prefix(BLOCK_COMMENT_START) {
            out.push(COMMENT_SPACE);
            rest = after.split_once(BLOCK_COMMENT_END).map_or("", |(_, after)| after);
        } else if let Some(after) = rest.strip_prefix(LINE_COMMENT_START) {
            rest = after.find(LINE_END).map_or("", |end| &after[end..]);
        } else {
            out.push(character);
            rest = &rest[character.len_utf8()..];
        }
    }
    // A backslash at a line's end continues it (a define over several lines, p_defines.h:178): the lines are one, as
    // the preprocessor joins them before anything else; else the continuation would be read as code.
    let out = out.replace(CONTINUED_WINDOWS_LINE, WORD_SEPARATOR).replace(CONTINUED_LINE, WORD_SEPARATOR);
    let mut kept = String::new();
    // The conditionals' branches kept: a stack of (this branch kept, a branch of this conditional taken).
    let mut branches: Vec<(bool, bool)> = Vec::new();
    for line in out.lines() {
        let trimmed = line.trim();
        let outer = branches.iter().all(|(kept, _)| *kept);
        if let Some(condition) = after_keyword(trimmed, IFDEF).or_else(|| after_keyword(trimmed, IF)).or_else(|| after_keyword(trimmed, IFNDEF).map(|_| ALWAYS_HOLDS)) {
            let holds = condition_holds(condition);
            branches.push((holds, holds));
            continue;
        }
        if let Some(condition) = after_keyword(trimmed, ELIF) {
            if let Some((kept, taken)) = branches.last_mut() {
                let holds = !*taken && condition_holds(condition);
                *kept = holds;
                *taken |= holds;
            }
            continue;
        }
        // C allows only `#endif` after `#else` (C11 6.10), so `#else` leaves what was taken as it is.
        if trimmed.starts_with(ELSE) {
            if let Some((kept, taken)) = branches.last_mut() {
                *kept = !*taken;
            }
            continue;
        }
        if trimmed.starts_with(ENDIF) {
            branches.pop();
            continue;
        }
        if !outer {
            continue;
        }
        if let Some(define) = trimmed.strip_prefix(DEFINE) {
            let mut words = define.split_whitespace();
            if let (Some(name), Some(value)) = (words.next(), words.next()) {
                defines.insert(name.to_string(), value.to_string());
                // A define with arguments (`NAME(x)`) has no value of its own.
                if !name.contains(OPEN_PARENTHESIS) {
                    let text = define.trim_start().strip_prefix(name).unwrap_or_default().trim();
                    define_texts.insert(name.to_string(), text.to_string());
                }
            }
            continue;
        }
        // `extern "C" {` and its brace are inside `#ifdef __cplusplus`, which is dropped above.
        if trimmed.starts_with(DIRECTIVE_START) {
            continue;
        }
        kept.push_str(line);
        kept.push(LINE_END);
    }
    kept
}

/// Whether a conditional's condition holds where the headers are built (x86-64 and ARM64 Linux, by GCC or Clang, as C):
/// `__GNUC__`, little-endian and POSIX hold; C++, big-endian and Windows do not; any other condition is taken as
/// holding, so that its first branch is read (the headers read here have none).
fn condition_holds(condition: &str) -> bool {
    let name = condition.trim_start_matches(DEFINED).trim_matches(|c: char| c == OPEN_PARENTHESIS || c == CLOSE_PARENTHESIS || c.is_whitespace());
    !NOT_DEFINED_ON_LINUX.contains(&name)
}

/// `void (*name)(struct pipe_context *, unsigned)` to a function named by the pointer's name.
fn function_pointer(text: &str) -> Option<CFunction> {
    let star = text.find(FUNCTION_POINTER_START)?;
    let close = star + text[star..].find(CLOSE_PARENTHESIS)?;
    let name = text[star + 2..close].trim().to_string();
    let open = close + text[close..].find(OPEN_PARENTHESIS)?;
    let end = text.rfind(CLOSE_PARENTHESIS)?;
    let mut ret = declaration(&format!("{}{WORD_SEPARATOR}{RETURN}", &text[..star]));
    ret.name = RETURN.to_string();
    let params = split_parameters(&text[open + 1..end])
        .iter()
        .map(|p| declaration(p))
        .filter(|p| !(p.base == VOID && p.pointers == 0 && p.name.is_empty()))
        .collect();
    Some(CFunction { name, ret, params })
}

/// A parameter list split at its top-level commas.
fn split_parameters(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = i32::default();
    let mut current = String::new();
    for character in text.chars() {
        match character {
            OPEN_PARENTHESIS => depth += 1,
            CLOSE_PARENTHESIS => depth -= 1,
            LIST_SEPARATOR if depth == 0 => {
                out.push(std::mem::take(&mut current));
                continue;
            }
            _ => {}
        }
        current.push(character);
    }
    if !current.trim().is_empty() {
        out.push(current);
    }
    out
}

/// `const struct nir_shader *const sources[WC_STAGES]` to its parts.
fn declaration(text: &str) -> CParam {
    let text = text.trim();
    let (text, bits) = match text.rsplit_once(BIT_FIELD_WIDTH).map(|(before, width)| (before, width.trim())) {
        Some((before, width)) if !width.is_empty() && width.chars().all(|c| c.is_ascii_alphanumeric() || c == IDENTIFIER_UNDERSCORE) && !before.contains(OPEN_PARENTHESIS) => (before, Some(width.to_string())),
        _ => (text, None),
    };
    let (text, array) = match text.split_once(ARRAY_START) {
        Some((before, after)) => (before, Some(after.trim_end_matches(ARRAY_END).trim().to_string())),
        None => (text, None),
    };
    let pointers = text.matches(POINTER).count();
    let words: Vec<&str> = text.split(|c: char| c.is_whitespace() || c == POINTER).filter(|w| !w.is_empty()).collect();
    // An unnamed parameter (`struct pipe_context *`, `unsigned`, `const struct pipe_box *`): its last word is the
    // type's own: a basic type's name, or a tag after `struct`, `enum` or `union`.
    let unnamed = |name: &str, base: &[&str]| {
        BASIC_TYPES.contains(&name) || base.last().is_some_and(|word| TAG_KEYWORDS.contains(word))
    };
    let (name, base) = match words.split_last() {
        Some((name, base)) if !base.is_empty() && !unnamed(name, base) => (name.to_string(), base.join(WORD_SEPARATOR)),
        _ => (String::new(), words.join(WORD_SEPARATOR)),
    };
    // A `const` after the stars (`*const`) is the pointer's own and says nothing of what it points at.
    let base = base.trim_end_matches(POINTER_CONST_SUFFIX).to_string();
    CParam { name, base, pointers, array, bits }
}

pub fn read(texts: &[String]) -> Header {
    let mut header = Header::default();
    for text in texts {
        header.field_families.extend(field_families(text));
        let cleaned = clean(text, &mut header.defines, &mut header.define_texts);
        let mut rest = cleaned.as_str();
        loop {
            rest = rest.trim_start();
            if rest.is_empty() {
                break;
            }
            // The statement up to its `;` (the last needs none); a `{` inside it opens a body.
            let (statement, after) = rest.split_once(DECLARATION_END).unwrap_or((rest, ""));
            let Some(open) = statement.find(BODY_START) else {
                rest = after;
                if let Some(name) = after_keyword(statement, STRUCT)
                    && name.starts_with(HANDLE_PREFIX)
                    && !name.contains(char::is_whitespace)
                {
                    header.handles.push(name.to_string());
                    continue;
                }
                if let Some(typedef) = after_keyword(statement, TYPEDEF) {
                    if let Some(function) = function_pointer(typedef) {
                        header.function_types.insert(function.name.clone(), function);
                    }
                    continue;
                }
                if let (Some(paren), Some(close)) = (statement.find(OPEN_PARENTHESIS), statement.rfind(CLOSE_PARENTHESIS)) {
                    let mut ret = declaration(&statement[..paren]);
                    let name = std::mem::take(&mut ret.name);
                    ret.name = RETURN.to_string();
                    let params = statement[paren + 1..close]
                        .split(LIST_SEPARATOR)
                        .map(declaration)
                        .filter(|p| !(p.base == VOID && p.pointers == 0 && p.name.is_empty()))
                        .collect();
                    header.functions.push(CFunction { name, ret, params });
                }
                continue;
            };
            let head = rest[..open].trim().to_string();
            let close = matching_brace(rest, open);
            let rest_before = rest;
            let body = &rest[open + 1..close];
            // A definition ends at the semicolon after its body; a function's body (a header's `static inline`) at
            // its brace.
            let defines_a_type = TYPE_DEFINING_KEYWORDS.iter().any(|word| head.starts_with(word));
            rest = if defines_a_type { rest[close..].split_once(DECLARATION_END).map_or("", |(_, after)| after) } else { rest.get(close + 1..).unwrap_or("") };
            let enum_head = after_keyword(&head, TYPEDEF).unwrap_or(&head);
            if enum_head == ENUM || after_keyword(enum_head, ENUM).is_some() {
                let enumerators: Vec<(String, Option<String>)> = body
                    .split(LIST_SEPARATOR)
                    .filter_map(|item| {
                        let (name, value) = item.split_once(ENUMERATOR_VALUE).map_or((item, None), |(name, value)| (name, Some(value.trim().to_string())));
                        let name = name.trim();
                        (!name.is_empty()).then(|| (name.to_string(), value))
                    })
                    .collect();
                // The tag, else the typedef's name (between the closing brace and the semicolon), else its place.
                let tag = enum_head.trim_start_matches(ENUM).split_whitespace().last().map(str::to_string);
                let typedef = if after_keyword(&head, TYPEDEF).is_some() {
                    rest_before.get(close + 1..).and_then(|after| after.split(DECLARATION_END).next()).map(|name| name.trim().to_string()).filter(|name| !name.is_empty())
                } else {
                    None
                };
                let name = tag.or(typedef).unwrap_or_else(|| format!("anonymous {}", header.enumerators.len()));
                header.enumerators.push((name, enumerators));
            }
            if let Some(name) = after_keyword(&head, ENUM) {
                let values = body.split(LIST_SEPARATOR).map(|v| v.split(ENUMERATOR_VALUE).next().unwrap_or_default().trim().to_string()).filter(|v| !v.is_empty()).collect();
                header.enumerations.insert(name.to_string(), values);
            } else if let Some((union, name)) = after_keyword(&head, STRUCT).map(|name| (false, name)).or_else(|| after_keyword(&head, UNION).map(|name| (true, name))) {
                if union {
                    header.unions.push(name.to_string());
                }
                let fields = members(&mut header, name, body);
                header.structures.insert(name.to_string(), fields);
            }
        }
    }
    header
}

/// The keywords the scan for fields' values reads: the two that open a named body and the type of such a field.
const SCANNED_KEYWORDS: &[&str] = &[STRUCT, UNION, UNSIGNED];

/// The character that ends a declaration (C11 6.7).
const DECLARATION_END: char = ';';

/// The one character besides letters and digits that an identifier may hold (C11 6.4.2.1).
const IDENTIFIER_UNDERSCORE: char = '_';

/// Says whether `character` may be part of an identifier (C11 6.4.2.1).
fn is_identifier_character(character: char) -> bool {
    character.is_alphanumeric() || character == IDENTIFIER_UNDERSCORE
}

/// The `unsigned` fields of the text whose comment names the values they hold, by a scan of its lines before the
/// comments are dropped: the structure each sits in (the innermost named one around it), its name, and the prefix the
/// comment names (`PIPE_FUNC_` of `/**< PIPE_FUNC_x */`).
fn field_families(text: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    let mut stack: Vec<Option<String>> = Vec::new();
    let mut named: Option<String> = None;
    // A keyword alone on its line (`struct` with its tag on the next): C reads it with the next line's words (C11 6.4).
    let mut alone: Option<&str> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        let (code, comment) = trimmed.split_once(BLOCK_COMMENT_START).map_or((trimmed, ""), |(code, comment)| (code.trim(), comment));
        if SCANNED_KEYWORDS.contains(&code) {
            alone = Some(code);
            continue;
        }
        let code = &alone.take().map_or_else(|| code.to_string(), |keyword| format!("{keyword} {code}"));
        if let Some(name) = after_keyword(code, STRUCT).or_else(|| after_keyword(code, UNION)).map(|rest| rest.split(|c: char| !is_identifier_character(c)).next().unwrap_or_default()) {
            named = (!name.is_empty()).then(|| name.to_string());
        }
        // A tag names the body that opens before its declaration ends (C11 6.7.2.3): the next `{` takes the name, and a
        // `;` before any `{` (`struct wc_ahead;`, or a return type `struct pipe_x *` on the line before its function's
        // name) leaves no name for a later body.
        for character in code.chars() {
            match character {
                BODY_START => stack.push(named.take()),
                BODY_END => {
                    stack.pop();
                }
                DECLARATION_END => named = None,
                _ => {}
            }
        }
        let Some(declared) = after_keyword(code, UNSIGNED).and_then(|rest| rest.strip_suffix(DECLARATION_END)) else { continue };
        let name = declared.split(BIT_FIELD_WIDTH).next().unwrap_or_default().trim();
        let Some(at) = comment.find(GALLIUM_VALUE_PREFIX) else { continue };
        let prefix: String = comment[at..].chars().take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == IDENTIFIER_UNDERSCORE).collect();
        if let Some(structure) = stack.iter().rev().flatten().next()
            && !name.is_empty()
            && name.chars().all(is_identifier_character)
        {
            out.push((structure.clone(), name.to_string(), prefix));
        }
    }
    out
}

/// The place of the brace closing the one at `open`.
fn matching_brace(text: &str, open: usize) -> usize {
    let mut depth = usize::MIN;
    for (at, character) in text[open..].char_indices() {
        match character {
            BODY_START => depth += 1,
            BODY_END => {
                depth -= 1;
                if depth == 0 {
                    return open + at;
                }
            }
            _ => {}
        }
    }
    text.len()
}

/// A body's members split at its top-level semicolons.
fn split_members(body: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (i32::default(), usize::MIN);
    for (at, character) in body.char_indices() {
        match character {
            BODY_START | OPEN_PARENTHESIS => depth += 1,
            BODY_END | CLOSE_PARENTHESIS => depth -= 1,
            DECLARATION_END if depth == 0 => {
                out.push(body[start..at].trim());
                start = at + 1;
            }
            _ => {}
        }
    }
    out.push(body[start..].trim());
    out.into_iter().filter(|member| !member.is_empty()).collect()
}

/// A structure's (or union's) fields, its function pointer members recorded as callbacks, and each nested `struct {
/// ... } name` or `union { ... } name` recorded as the structure `outer.name` (an anonymous one's fields are the outer
/// structure's own).
fn members(header: &mut Header, name: &str, body: &str) -> Vec<CParam> {
    let mut fields = Vec::new();
    let mut callbacks = Vec::new();
    for member in split_members(body) {
        if let Some(open) = member.find(BODY_START) {
            let close = matching_brace(member, open);
            let kind = &member[..open];
            let union = kind.starts_with(UNION);
            let inner_name = &member[close + 1..];
            if inner_name.is_empty() {
                let inner = members(header, name, &member[open + 1..close]);
                fields.extend(inner);
                continue;
            }
            // One body may declare several members (`struct { ... } dst, src;`): each gets its own copy.
            for declarator in inner_name.split(LIST_SEPARATOR) {
                let declared = declaration(&format!("x {declarator}"));
                let nested = format!("{name}{NESTED_NAME_SEPARATOR}{}", declared.name);
                let inner = members(header, &nested, &member[open + 1..close]);
                header.structures.insert(nested.clone(), inner);
                if union {
                    header.unions.push(nested.clone());
                }
                fields.push(CParam { base: format!("{}{WORD_SEPARATOR}{nested}", if union { UNION } else { STRUCT }), ..declared });
            }
            continue;
        }
        // Mesa's EXCLUSIVE_CACHELINE(decl) (util/u_memory.h:103) is `union { char __cl_space[MESA_CACHE_LINE_SIZE];
        // decl; }`, an anonymous union: its two members are the structure's own (p_state.h:572, pipe_resource's count).
        if let Some(inner) = member.strip_prefix(EXCLUSIVE_CACHELINE).and_then(|rest| rest.strip_suffix(CLOSE_PARENTHESIS)) {
            fields.push(declaration(CACHE_LINE_SPACE));
            fields.push(declaration(inner));
            continue;
        }
        if let Some(function) = function_pointer(member) {
            callbacks.push(function);
            continue;
        }
        // One declaration may name several fields (`float min_lod, max_lod;`, `unsigned a:1, b:2;`, `int *p, n;`): each
        // later declarator takes the first one's type words, not its stars, array or width.
        let declarators = split_parameters(member);
        let first = declaration(&declarators[0]);
        let type_words = first.base.clone();
        let declared: Vec<CParam> = declarators
            .iter()
            .enumerate()
            .map(|(at, declarator)| if at == 0 { first.clone() } else { declaration(&format!("{type_words} {declarator}")) })
            .collect();
        if declared.len() > 1 {
            header.several_names.push((name.to_string(), declared.iter().map(|field| field.name.clone()).collect()));
        }
        for field in declared {
            if field.pointers == 0
                && let Some(typed) = header.function_types.get(&field.base)
            {
                callbacks.push(CFunction { name: field.name.clone(), ..typed.clone() });
                continue;
            }
            fields.push(field);
        }
    }
    if !callbacks.is_empty() {
        header.callbacks.entry(name.to_string()).or_default().extend(callbacks);
    }
    fields
}

/// One row of the Mesa compiler's mapping rule, for the crate writer.
pub fn row_of(function: &CFunction, param: &CParam, header: &Header) -> Option<&'static str> {
    row(function, param, header)
}

/// The stars of a type passed by value: none.
///
/// https://en.cppreference.com/w/c/language/pointer
const BY_VALUE: usize = 0;
/// The stars of a pointer to one value or to the first of several: one.
///
/// https://en.cppreference.com/w/c/language/pointer
const ONE_POINTER: usize = 1;
/// The name the bridge gives a shader parameter it takes by value (crates/nir's bridge.h).
const TAKEN: &str = "taken";
/// The structure of a Gallium screen's compiler options (Mesa's nir.h).
const COMPILER_OPTIONS: &str = "struct nir_shader_compiler_options";
/// The type of a byte of text (C11 6.2.5).
const CHAR: &str = "char";
/// The type of a word the bridge passes as a run with its count beside it (C11 7.20.1.1).
const WORD: &str = "uint32_t";
/// The number and bool types passed by value (C11 6.2.5, 7.20.1.1, 7.19).
const NUMBER_TYPES: &[&str] = &["bool", WORD, "uint64_t", "int32_t", UNSIGNED, "float", "size_t", "uint8_t"];

/// The mapping rule's row for a shader the bridge returns.
const ROW_SHADER_MADE: &str = "shader made: an owned shader of its place, given back by its free on drop, or None";
/// The mapping rule's row for a shader read during the call.
const ROW_SHADER_READ: &str = "shader read: &Shader of its place";
/// The mapping rule's row for the shader a free function gives back.
const ROW_SHADER_GIVEN_BACK: &str = "shader given back: the shader type's drop";
/// The mapping rule's row for a shader the bridge takes by value.
const ROW_SHADER_TAKEN: &str = "shader taken: the shader of its place by value, given back by the bridge";
/// The mapping rule's row for the compiler options of a Gallium screen.
const ROW_COMPILER_OPTIONS: &str = "the compiler's options for a Gallium screen: AC8's Gallium trait";
/// The mapping rule's row for no value.
const ROW_NOTHING: &str = "nothing";
/// The mapping rule's row for a number or bool by value.
const ROW_NUMBER: &str = "number or bool by value";
/// The mapping rule's row for a declared value returned.
const ROW_DECLARED_VALUE_RETURNED: &str = "a declared value returned: read as a number and checked";
/// The mapping rule's row for a declared value passed.
const ROW_DECLARED_VALUE: &str = "a declared value: a Rust enumeration";
/// The mapping rule's row for plain data by value.
const ROW_PLAIN_DATA: &str = "plain data by value: a #[repr(C)] mirror";
/// The mapping rule's row for a zero-ended text read during the call.
const ROW_TEXT: &str = "zero-ended text read during the call: &CStr";
/// The mapping rule's row for texts by stage.
const ROW_TEXTS_BY_STAGE: &str = "texts by stage, each zero-ended or none: [Option<&CStr>; N]";
/// The mapping rule's row for words read during the call.
const ROW_WORDS_READ: &str = "words read during the call, with the count beside them: &[u32]";
/// The mapping rule's row for words written during the call.
const ROW_WORDS_WRITTEN: &str = "words written during the call, as many as the count beside them: &mut [u32]";
/// The mapping rule's row for plain data read during the call, with its count.
const ROW_PLAIN_DATA_READ: &str = "plain data read during the call, with the count beside it: &[Mirror]";
/// The mapping rule's row for an array of plain data read during the call.
const ROW_PLAIN_DATA_ARRAY_READ: &str = "plain data read during the call: [Mirror; N]";
/// The mapping rule's row for the bridge's memory a free function gives back.
const ROW_MEMORY_GIVEN_BACK: &str = "the bridge's memory given back: inside the copy that reads it";
/// The mapping rule's row for the bridge's memory copied out.
const ROW_MEMORY_COPIED_OUT: &str = "the bridge's memory, copied out whole into owned Rust values, then given back once: Vec or an owned structure";
/// The mapping rule's row for plain data written during the call.
const ROW_PLAIN_DATA_WRITTEN: &str = "plain data written during the call, as many as the capacity beside it: &mut [Mirror]";

/// One row of the Mesa compiler's mapping rule.
fn row(function: &CFunction, param: &CParam, header: &Header) -> Option<&'static str> {
    let base = param.base.trim_start_matches(CONST_PREFIX);
    let is_const = param.base.starts_with(CONST_PREFIX);
    if let Some(handle) = header.handle(base) {
        return Some(match (param.pointers, param.array.is_some(), is_const) {
            (ONE_POINTER, false, false) if param.name == RETURN => ROW_SHADER_MADE,
            (ONE_POINTER, false, true) if param.name != RETURN => ROW_SHADER_READ,
            (ONE_POINTER, false, false) if function.name == format!("{handle}{FREE_SUFFIX}") => ROW_SHADER_GIVEN_BACK,
            (ONE_POINTER, false, false) if param.name == TAKEN => ROW_SHADER_TAKEN,
            _ => return None,
        });
    }
    Some(match (base, param.pointers, param.array.is_some(), is_const) {
        (COMPILER_OPTIONS, ONE_POINTER, false, true) => ROW_COMPILER_OPTIONS,
        (nothing, BY_VALUE, false, _) if nothing == VOID || nothing.is_empty() => ROW_NOTHING,
        (number, BY_VALUE, false, _) if NUMBER_TYPES.contains(&number) => ROW_NUMBER,
        (enumeration, BY_VALUE, false, _) if enumeration.starts_with(ENUM_PREFIX) && header.enumerations.contains_key(enumeration.trim_start_matches(ENUM_PREFIX)) => {
            if param.name == RETURN { ROW_DECLARED_VALUE_RETURNED } else { ROW_DECLARED_VALUE }
        }
        (structure, BY_VALUE, false, _) if structure.starts_with(STRUCT_PREFIX) && header.structures.contains_key(structure.trim_start_matches(STRUCT_PREFIX)) => ROW_PLAIN_DATA,
        (CHAR, ONE_POINTER, false, true) => ROW_TEXT,
        (CHAR, ONE_POINTER, true, true) => ROW_TEXTS_BY_STAGE,
        (WORD, ONE_POINTER, false, true) => ROW_WORDS_READ,
        (WORD, ONE_POINTER, false, false) => ROW_WORDS_WRITTEN,
        (structure, ONE_POINTER, false, true) if header.structures.contains_key(structure.trim_start_matches(STRUCT_PREFIX)) => ROW_PLAIN_DATA_READ,
        (structure, BY_VALUE, true, true) if header.structures.contains_key(structure.trim_start_matches(STRUCT_PREFIX)) => ROW_PLAIN_DATA_ARRAY_READ,
        (structure, ONE_POINTER, false, false) if header.freed(structure.trim_start_matches(STRUCT_PREFIX)) && function.name.ends_with(FREE_SUFFIX) => ROW_MEMORY_GIVEN_BACK,
        (structure, ONE_POINTER, false, false) if header.freed(structure.trim_start_matches(STRUCT_PREFIX)) => ROW_MEMORY_COPIED_OUT,
        (structure, ONE_POINTER, false, false) if header.structures.contains_key(structure.trim_start_matches(STRUCT_PREFIX)) => ROW_PLAIN_DATA_WRITTEN,
        _ => return None,
    })
}

/// The character between a parameter's name and its type in Gallium's census.
const NAME_TYPE_SEPARATOR: char = ':';
/// The character that ends a row's head, the words the census and the crate writer name the row by.
const ROW_HEAD_END: char = ':';
/// The heading of the census's count of parameters by row.
const ROWS_HEADING: &str = "ROWS";
/// The text between two names in a list of the census.
const NAME_LIST_SEPARATOR: &str = ", ";

/// Gallium's census (AC8): every function pointer member of the structures that hold them, with its parameters'
/// types, and how often each type is taken across them (the driver's objects among them are the kinds a stage-typed
/// trait gives each its own type).
pub fn gallium_census(header: &Header) -> String {
    let mut report = String::new();
    let mut types: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = usize::MIN;
    for (structure, callbacks) in &header.callbacks {
        let _ = writeln!(report, "STRUCTURE {structure}: {} function pointers", callbacks.len());
        total += callbacks.len();
        for function in callbacks {
            let shown: Vec<String> = std::iter::once(&function.ret)
                .chain(&function.params)
                .map(|param| {
                    let ty = format!("{}{}{}", param.base, POINTER.to_string().repeat(param.pointers), param.array.as_ref().map(|a| format!("{ARRAY_START}{a}{ARRAY_END}")).unwrap_or_default());
                    *types.entry(ty.clone()).or_default() += 1;
                    format!("{}{NAME_TYPE_SEPARATOR}{ty}", param.name)
                })
                .collect();
            let _ = writeln!(report, "  {}.{} {}", structure, function.name, shown.join(WORD_SEPARATOR));
        }
    }
    let _ = writeln!(report, "FUNCTION POINTERS {total}");
    let mut by_count: Vec<(&String, &usize)> = types.iter().collect();
    by_count.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    let _ = writeln!(report, "TYPES {}", by_count.len());
    for (ty, count) in by_count {
        let _ = writeln!(report, "  {count} {ty}");
    }
    report
}

pub fn census(header: &Header) -> String {
    let mut report = String::new();
    let _ = writeln!(
        report,
        "C HEADER: functions {}, structures {}, enumerations {}, defines {}",
        header.functions.len(),
        header.structures.len(),
        header.enumerations.len(),
        header.defines.len()
    );
    let mut rows: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut unmapped = Vec::new();
    for function in &header.functions {
        let mut line = format!("FUNCTION {}:", function.name);
        for param in std::iter::once(&function.ret).chain(&function.params) {
            match row(function, param, header) {
                Some(row) => {
                    *rows.entry(row).or_default() += 1;
                    let _ = write!(line, " {}={}", param.name, row.split(ROW_HEAD_END).next().unwrap_or(row));
                }
                None => {
                    unmapped.push(format!("{}({}): {} pointers {} array {:?}", function.name, param.name, param.base, param.pointers, param.array));
                    let _ = write!(line, " {}=UNMAPPED", param.name);
                }
            }
        }
        let _ = writeln!(report, "{line}");
    }
    let _ = writeln!(report, "{ROWS_HEADING}");
    for (row, count) in &rows {
        let _ = writeln!(report, "  {count} {row}");
    }
    let _ = writeln!(report, "UNMAPPED {}", unmapped.len());
    for line in &unmapped {
        let _ = writeln!(report, "  {line}");
    }
    for (name, fields) in &header.structures {
        let _ = writeln!(report, "STRUCTURE {name}: {} fields", fields.len());
    }
    report.push_str(&several_names(header));
    report
}

/// Every member declaration naming several fields, with the names the reader kept only the last of before 2026-11-27.
pub fn several_names(header: &Header) -> String {
    let mut report = String::new();
    let dropped: usize = header.several_names.iter().map(|(_, names)| names.len() - 1).sum();
    let _ = writeln!(report, "SEVERAL NAMES: {} declarations, {dropped} fields the reader dropped before (all but the last of each)", header.several_names.len());
    for (structure, names) in &header.several_names {
        let _ = writeln!(report, "  {structure}: {} (dropped before: {})", names.join(NAME_LIST_SEPARATOR), names[..names.len() - 1].join(NAME_LIST_SEPARATOR));
    }
    report
}

#[cfg(test)]
mod tests {
    use super::read;

    /// Every name of a declaration naming several fields is a field of its own, with the type words of the first and
    /// its own stars, array and width (the defect of p_state.h:487, `float min_lod, max_lod;`, which lost min_lod).
    #[test]
    fn a_declaration_of_several_names_is_a_field_each() {
        let header = read(&["struct s { float min_lod, max_lod; unsigned a:1, b:3; const int *p, n[4]; struct inner x, *y; bool last; };".to_string()]);
        type Read = (String, String, usize, Option<String>, Option<String>);
        let fields: Vec<Read> =
            header.structures["s"].iter().map(|field| (field.name.clone(), field.base.clone(), field.pointers, field.array.clone(), field.bits.clone())).collect();
        let expected: Vec<Read> = [
            ("min_lod", "float", 0, None, None),
            ("max_lod", "float", 0, None, None),
            ("a", "unsigned", 0, None, Some("1")),
            ("b", "unsigned", 0, None, Some("3")),
            ("p", "const int", 1, None, None),
            ("n", "const int", 0, Some("4"), None),
            ("x", "struct inner", 0, None, None),
            ("y", "struct inner", 1, None, None),
            ("last", "bool", 0, None, None),
        ]
        .iter()
        .map(|(name, base, pointers, array, bits)| (name.to_string(), base.to_string(), *pointers, array.map(str::to_string), bits.map(str::to_string)))
        .collect();
        assert_eq!(fields, expected);
        assert_eq!(header.several_names.len(), 4);
    }
}

#[cfg(test)]
mod continued {
    use super::{clean, read};
    use std::collections::BTreeMap;

    /// Checks that the cleaned text keeps each line that is no preprocessor line, with its line end, and no other.
    #[test]
    fn each_line_that_is_no_preprocessor_line_is_kept_with_its_line_end() {
        let (mut defines, mut define_texts) = (BTreeMap::new(), BTreeMap::new());
        let cleaned = clean("int first;\n#define NAME 1\n#ifdef __cplusplus\nint dropped;\n#endif\nint second;\nint third;\n", &mut defines, &mut define_texts);
        assert_eq!(cleaned, "int first;\nint second;\nint third;\n");
    }

    /// Checks that a define continued over lines hides no statement after it.
    ///
    /// The define of p_defines.h:178 hid `enum pipe_map_flags`; a field's comment naming its values is read with the
    /// structure it sits in.
    #[test]
    fn a_continued_define_hides_nothing() {
        let header = read(&["#define BOTH (A | \\\n   B)\nenum flags\n{\n   FLAG_A = 1,\n};\nstruct s\n{\n   unsigned func:3;   /**< PIPE_FUNC_x */\n};\n".to_string()]);
        assert_eq!(header.define_texts.get("BOTH").map(String::as_str), Some("(A |     B)"));
        assert!(header.enumerators.iter().any(|(name, values)| name == "flags" && values.len() == 1));
        assert_eq!(header.field_families, vec![("s".to_string(), "func".to_string(), "PIPE_FUNC_".to_string())]);
    }

    /// Checks that a character of several bytes outside a comment is kept, with all the text after it.
    ///
    /// A line comment ends at its line's end, which ends the define before it; a comment between two words parts them.
    #[test]
    fn a_character_of_several_bytes_is_kept_with_the_text_after_it() {
        let header = read(&["/* c */\n#define NAME \"\u{e9}\" // \u{fc}\nint after(void);\nint/* c */later(void);\n".to_string()]);
        assert_eq!(header.define_texts.get("NAME").map(String::as_str), Some("\"\u{e9}\""));
        let names: Vec<&str> = header.functions.iter().map(|function| function.name.as_str()).collect();
        assert_eq!(names, ["after", "later"]);
    }

    /// Checks that a block comment inside a define is one space and the define goes on after it.
    ///
    /// C11 5.1.1.2 phase 3: each comment becomes one space, before the defines are read, so a comment over two lines
    /// ends no define either.
    #[test]
    fn a_block_comment_inside_a_define_is_one_space() {
        let header = read(&["#define NAME 1/* c */+ 2\n#define OTHER 3/* a\n b */+ 4\nint after(void);\n".to_string()]);
        assert_eq!(header.define_texts.get("NAME").map(String::as_str), Some("1 + 2"));
        assert_eq!(header.define_texts.get("OTHER").map(String::as_str), Some("3 + 4"));
        let names: Vec<&str> = header.functions.iter().map(|function| function.name.as_str()).collect();
        assert_eq!(names, ["after"]);
    }
}

#[cfg(test)]
mod made_up_headers {
    use super::{CParam, read};

    /// A parameter or field as a tuple: name, type words, stars, array length and bit-field width.
    type Parts = (String, String, usize, Option<String>, Option<String>);

    /// Returns `param` as its parts.
    fn parts(param: &CParam) -> Parts {
        (param.name.clone(), param.base.clone(), param.pointers, param.array.clone(), param.bits.clone())
    }

    /// Parts written by hand: name, type words, stars, array length and width.
    type Written<'a> = (&'a str, &'a str, usize, Option<&'a str>, Option<&'a str>);

    /// Returns the parts written by hand as parts.
    fn expected(rows: &[Written<'_>]) -> Vec<Parts> {
        rows.iter().map(|(name, base, pointers, array, bits)| (name.to_string(), base.to_string(), *pointers, array.map(str::to_string), bits.map(str::to_string))).collect()
    }

    /// Checks that only the branches the C preprocessor takes on Linux with GCC or Clang are read.
    ///
    /// `__cplusplus`, `_WIN32` and big-endian do not hold, `__GNUC__` and an undefined `#ifndef` do; an `#elif` is taken
    /// only when no branch before it was, and `#else` only when none was.
    #[test]
    fn only_the_branches_taken_on_linux_are_read() {
        let text = "#ifdef __cplusplus\nint cpp_only(void);\n#endif\n#if defined(_WIN32)\nint windows(void);\n#elif defined(__GNUC__)\nint gnu(void);\n#else\nint other(void);\n#endif\n#if defined(__GNUC__)\nint first(void);\n#elif defined(__linux__)\nint second(void);\n#else\nint third(void);\n#endif\n#if UTIL_ARCH_BIG_ENDIAN\nint big(void);\n#else\nint little(void);\n#endif\n#ifndef NOT_DEFINED\nint not_defined(void);\n#endif\n";
        let header = read(&[text.to_string()]);
        let names: Vec<&str> = header.functions.iter().map(|function| function.name.as_str()).collect();
        assert_eq!(names, ["gnu", "first", "little", "not_defined"]);
        assert!(header.functions.iter().all(|function| function.params.is_empty() && function.ret.base == "int"));
    }

    /// Checks each name that is not defined on Linux: its `#ifndef` branch is read, its `#ifdef` or `#if` branch is not.
    ///
    /// C11 6.10.1: `#ifndef NAME` holds when `NAME` is not defined, `defined NAME` needs no parentheses, and `#if 0`
    /// never holds.
    #[test]
    fn a_name_not_defined_on_linux_holds_under_ifndef_only() {
        let text = "#ifndef _WIN32\nint not_windows(void);\n#endif\n#ifndef __cplusplus\nint not_cpp(void);\n#endif\n#ifndef _MSC_VER\nint not_msc(void);\n#endif\n#ifndef DETECT_OS_WINDOWS\nint not_detect(void);\n#endif\n#ifndef UTIL_ARCH_BIG_ENDIAN\nint not_big(void);\n#endif\n#ifdef _MSC_VER\nint msc(void);\n#endif\n#if defined DETECT_OS_WINDOWS\nint detect(void);\n#endif\n#if 0\nint zero(void);\n#endif\n#if defined(__cplusplus)\nint cpp(void);\n#else\nint c(void);\n#endif\nint after(void);\n";
        let header = read(&[text.to_string()]);
        let names: Vec<&str> = header.functions.iter().map(|function| function.name.as_str()).collect();
        assert_eq!(names, ["not_windows", "not_cpp", "not_msc", "not_detect", "not_big", "c", "after"]);
    }

    /// Checks that of a chain of branches only the first whose condition holds is read, and `#else` only when none held.
    ///
    /// C11 6.10.1: each condition is checked in order and only the first group whose condition holds is processed;
    /// the `#else` group is processed when none holds. A chain of three or more branches, a branch taken first, in the
    /// middle or last, and a nested chain closed before its outer `#elif`.
    #[test]
    fn only_the_first_branch_that_holds_is_read() {
        let text = "#if 1\nint first(void);\n#elif 1\nint second(void);\n#elif 1\nint third(void);\n#else\nint fourth(void);\n#endif\n#if 0\nint skipped(void);\n#elif 0\nint also_skipped(void);\n#elif 1\nint last_but_one(void);\n#elif 1\nint after_last_but_one(void);\n#else\nint else_after_last_but_one(void);\n#endif\n#if 0\nint zero(void);\n#elif 1\nint middle(void);\n#elif 0\nint after_middle(void);\n#else\nint else_after_middle(void);\n#endif\n#if 0\nint none(void);\n#elif 0\nint none_either(void);\n#else\nint none_held(void);\n#endif\n#if 1\n#if 0\nint inner_zero(void);\n#elif 1\nint inner_middle(void);\n#else\nint inner_else(void);\n#endif\nint outer_first(void);\n#elif 1\nint outer_second(void);\n#endif\nint after(void);\n";
        let header = read(&[text.to_string()]);
        let names: Vec<&str> = header.functions.iter().map(|function| function.name.as_str()).collect();
        assert_eq!(names, ["first", "last_but_one", "middle", "none_held", "inner_middle", "outer_first", "after"]);
    }

    /// Checks that a name with a digit or a letter beyond ASCII, a prefix with a digit and a `;` inside a line are read.
    ///
    /// C11 6.4.2.1: an identifier holds letters, digits and `_`, and GCC and Clang take letters beyond ASCII written as
    /// UTF-8. A prefix (`PIPE_FMT2_`) is an identifier's start; a structure whose line holds a whole member before the
    /// next body is still named.
    #[test]
    fn every_identifier_character_is_read() {
        let text = "struct holder2 {\n   unsigned mode0:2; /**< PIPE_MODE_x */\n   unsigned format:8; /**< PIPE_FMT2_x */\n};\nstruct größe {\n   unsigned wert:1; /**< PIPE_WERT_x */\n};\nstruct holder { int pad; union {\n   unsigned mode:2; /**< PIPE_MODE_x */\n};\n};\n";
        let family = |structure: &str, name: &str, prefix: &str| (structure.to_string(), name.to_string(), prefix.to_string());
        let expected = vec![family("holder2", "mode0", "PIPE_MODE_"), family("holder2", "format", "PIPE_FMT2_"), family("größe", "wert", "PIPE_WERT_"), family("holder", "mode", "PIPE_MODE_")];
        assert_eq!(read(&[text.to_string()]).field_families, expected);
    }

    /// Checks a structure's members: function pointers, a typedef'd function pointer, bit-fields, arrays and nested bodies.
    ///
    /// Each function pointer member is a callback named by its member, a `(void)` list taking nothing and a parameter's
    /// own parentheses kept inside it (also when it comes first); a `:` inside an array's length makes no bit-field; a
    /// nested named body is a structure `outer.name` (a union listed as one), one
    /// body declaring two members gives each its copy, and an anonymous body's fields are the outer structure's.
    #[test]
    fn a_structures_members_are_read_as_c_declares_them() {
        let text = "typedef void (*draw_func)(struct screen *screen, unsigned count, void (*done)(int, int));\nstruct screen {\n   int (*create)(struct screen *, const char *name, unsigned flags);\n   draw_func draw;\n   void (*flush)(void);\n   void (*resize)(struct screen *, unsigned);\n   void (*each)(void (*visit)(int, int), unsigned count);\n   unsigned width : 4;\n   unsigned mode : MODE_BITS;\n   int sizes[8];\n   int picked[WIDE ? 4 : 2];\n   union { int a; float b; } value;\n   struct { int x; int y; } dst, src;\n   struct { int inner_a; };\n};\n";
        let header = read(&[text.to_string()]);
        let typed = &header.function_types["draw_func"];
        assert_eq!((typed.name.as_str(), typed.ret.base.as_str(), typed.params.len()), ("draw_func", "void", 3));
        assert_eq!(typed.params[..2].iter().map(parts).collect::<Vec<_>>(), expected(&[("screen", "struct screen", 1, None, None), ("count", "unsigned", 0, None, None)]));
        let callbacks = &header.callbacks["screen"];
        let names: Vec<&str> = callbacks.iter().map(|function| function.name.as_str()).collect();
        assert_eq!(names, ["create", "draw", "flush", "resize", "each"]);
        assert_eq!(
            callbacks[0].params.iter().map(parts).collect::<Vec<_>>(),
            expected(&[("", "struct screen", 1, None, None), ("name", "const char", 1, None, None), ("flags", "unsigned", 0, None, None)])
        );
        assert_eq!(callbacks[0].ret.base, "int");
        assert_eq!(callbacks[1].params.len(), 3);
        assert!(callbacks[2].params.is_empty());
        assert_eq!(callbacks[3].params.iter().map(parts).collect::<Vec<_>>(), expected(&[("", "struct screen", 1, None, None), ("", "unsigned", 0, None, None)]));
        assert_eq!(callbacks[4].params.len(), 2);
        assert_eq!(parts(&callbacks[4].params[1]), ("count".to_string(), "unsigned".to_string(), 0, None, None));
        let fields: Vec<Parts> = header.structures["screen"].iter().map(parts).collect();
        assert_eq!(
            fields,
            expected(&[
                ("width", "unsigned", 0, None, Some("4")),
                ("mode", "unsigned", 0, None, Some("MODE_BITS")),
                ("sizes", "int", 0, Some("8"), None),
                ("picked", "int", 0, Some("WIDE ? 4 : 2"), None),
                ("value", "union screen.value", 0, None, None),
                ("dst", "struct screen.dst", 0, None, None),
                ("src", "struct screen.src", 0, None, None),
                ("inner_a", "int", 0, None, None),
            ])
        );
        assert_eq!(header.structures["screen.value"].iter().map(parts).collect::<Vec<_>>(), expected(&[("a", "int", 0, None, None), ("b", "float", 0, None, None)]));
        let point = expected(&[("x", "int", 0, None, None), ("y", "int", 0, None, None)]);
        assert_eq!(header.structures["screen.dst"].iter().map(parts).collect::<Vec<_>>(), point);
        assert_eq!(header.structures["screen.src"].iter().map(parts).collect::<Vec<_>>(), point);
        assert_eq!(header.unions, ["screen.value"]);
    }

    /// Checks enumerations, handles, frees and a function after an inline body.
    ///
    /// An enumeration is named by its tag, else its typedef name, else its place; each enumerator keeps the expression
    /// it is given. A body-less `struct wc_...` is a handle (another body-less structure is not), freed when
    /// `<name>_free` is declared; a `static inline`
    /// function's body ends at its brace; only a lone `void` is a list of no parameters; the last declaration needs no
    /// `;`.
    #[test]
    fn enumerations_handles_and_functions_are_read_as_c_declares_them() {
        let text = "typedef enum { RED, GREEN = 4, BLUE } color;\nenum shape { SQUARE = 1, ROUND };\nenum { LONE };\ntypedef enum tagged { SHIFTED = 1 << 3 } named;\nstruct wc_made;\nstruct other;\nstruct wc_kept;\nvoid wc_made_free(struct wc_made *made);\nstatic inline int twice(int x) { return x + x; }\nint after(void);\nint sum(int, unsigned, void *)\n";
        let header = read(&[text.to_string()]);
        let given = |value: Option<&str>| value.map(str::to_string);
        let expected_enumerators = vec![
            ("color".to_string(), vec![("RED".to_string(), None), ("GREEN".to_string(), given(Some("4"))), ("BLUE".to_string(), None)]),
            ("shape".to_string(), vec![("SQUARE".to_string(), given(Some("1"))), ("ROUND".to_string(), None)]),
            ("anonymous 2".to_string(), vec![("LONE".to_string(), None)]),
            ("tagged".to_string(), vec![("SHIFTED".to_string(), given(Some("1 << 3")))]),
        ];
        assert_eq!(header.enumerators, expected_enumerators);
        assert_eq!(header.enumerations.keys().collect::<Vec<_>>(), ["shape"]);
        assert_eq!(header.handles, ["wc_made", "wc_kept"]);
        assert!(header.freed("wc_made") && !header.freed("wc_kept"));
        let functions: Vec<(&str, &str, usize)> = header.functions.iter().map(|function| (function.name.as_str(), function.ret.base.as_str(), function.params.len())).collect();
        assert_eq!(functions, [("wc_made_free", "void", 1), ("after", "int", 0), ("sum", "int", 3)]);
    }

    /// Checks that a field's values are found in the innermost named structure around it.
    ///
    /// The field `logic` sits in both `outer_state` and `inner_state` and belongs to the inner one. A declaration ending
    /// in `;` names no body, so the union opened on the lines after `*link;` is not `inner_state`; and a nested named
    /// structure that has closed no longer holds the fields after it.
    #[test]
    fn a_fields_values_are_found_in_the_innermost_named_structure() {
        let text = "struct outer_state {\n   struct inner_state {\n      unsigned a;\n      unsigned logic:4; /**< PIPE_LOGICOP_x */\n   } inner;\n   struct inner_state *link;\n   union\n   {\n      unsigned blend_mode:2; /**< PIPE_BLEND_x */\n   };\n   unsigned func:3; /**< PIPE_FUNC_x */\n};\n";
        let header = read(&[text.to_string()]);
        let family = |name: &str, prefix: &str| ("outer_state".to_string(), name.to_string(), prefix.to_string());
        let inner = ("inner_state".to_string(), "logic".to_string(), "PIPE_LOGICOP_".to_string());
        assert_eq!(header.field_families, vec![inner, family("blend_mode", "PIPE_BLEND_"), family("func", "PIPE_FUNC_")]);
    }

    /// Checks that only a whole declaration of one plain `unsigned` field names its values.
    ///
    /// A structure declared without a body names none, so a function body after it holds no fields; a parameter whose
    /// line has no `;` is no field; a pointer is no plain field.
    #[test]
    fn only_a_whole_field_declaration_names_its_values() {
        let text = "struct wc_ahead;\nstatic inline unsigned wc_first(void)\n{\n   unsigned mode; /**< PIPE_MODE_x */\n   return mode;\n}\nstruct holder {\n   void (*set)(struct holder *holder,\n               unsigned flags /**< PIPE_FLAG_x */);\n   unsigned *counts; /**< PIPE_COUNT_x */\n   unsigned kept:2; /**< PIPE_KEPT_x */\n};\n";
        let expected = vec![("holder".to_string(), "kept".to_string(), "PIPE_KEPT_".to_string())];
        assert_eq!(read(&[text.to_string()]).field_families, expected);
    }

    /// Checks that a tag whose declaration ends before any body names no later body.
    ///
    /// C11 6.7.2.3: `struct pipe_x *` on the line before a function's name is that function's return type, and its
    /// declaration ends at the `;`; the body of a later function belongs to no structure.
    #[test]
    fn a_tag_whose_declaration_has_ended_names_no_body() {
        let text = "struct pipe_x *\nwc_make(void);\nstatic inline unsigned wc_after(void)\n{\n   unsigned mode; /**< PIPE_MODE_x */\n   return mode;\n}\nstruct holder\n{\n   unsigned kept:2; /**< PIPE_KEPT_x */\n};\n";
        let expected = vec![("holder".to_string(), "kept".to_string(), "PIPE_KEPT_".to_string())];
        assert_eq!(read(&[text.to_string()]).field_families, expected);
    }

    /// Checks that a comment's prefix is its first `PIPE_` identifier up to the first character no identifier holds.
    ///
    /// C11 6.4.2.1: an identifier ends at the first character that is no letter, digit or `_`; the text after it, and a
    /// second `PIPE_` name further on, are no part of the prefix.
    #[test]
    fn a_prefix_ends_where_its_identifier_ends() {
        let text = "struct holder {\n   unsigned mode:2; /**< PIPE_MODE_x, as PIPE_X says */\n   unsigned func:3; /**< PIPE_FUNC_x (PIPE_OTHER_y) */\n   unsigned colormask:4; /**< PIPE_MASK_R,G,B,A */\n};\n";
        let family = |name: &str, prefix: &str| ("holder".to_string(), name.to_string(), prefix.to_string());
        assert_eq!(read(&[text.to_string()]).field_families, vec![family("mode", "PIPE_MODE_"), family("func", "PIPE_FUNC_"), family("colormask", "PIPE_MASK_R")]);
    }

    /// Checks that a structure's name holds for its own body only, not for a body that opens after it has closed.
    ///
    /// C11 6.7.2.3: the tag names the structure whose body follows it; a function body after the structure's end is
    /// inside no structure, so a field declared in it names no values.
    #[test]
    fn a_structures_name_names_its_own_body_only() {
        let text = "struct holder {\n   int pad;\n};\nstatic inline unsigned wc_after(void)\n{\n   unsigned mode; /**< PIPE_MODE_x */\n   return mode;\n}\n";
        assert_eq!(read(&[text.to_string()]).field_families, Vec::<(String, String, String)>::new());
    }

    /// Checks the census of a header.
    ///
    /// It gives the header's counts, each function's rows by parameter (a shader returned is made, so a const one has
    /// no row), the rows' totals, what no row maps, its structures, and the declarations naming several fields.
    #[test]
    fn a_census_counts_what_the_header_declares() {
        let text = "#define WC_SIZE 4\nenum wc_kind { WC_KIND_A };\nstruct wc_flat;\nstruct wc_pair { float min_lod, max_lod; unsigned a:1, b:2, c:3; };\nconst struct nir_shader_compiler_options *wc_compiler_options(void);\nvoid wc_go(uint32_t count, bool on);\nstruct wc_flat *wc_make(void);\nfloat *wc_odd(void);\nconst struct wc_flat *wc_peek(void);\n";
        let expected = "C HEADER: functions 5, structures 1, enumerations 1, defines 1\n\
            FUNCTION wc_compiler_options: return=the compiler's options for a Gallium screen\n\
            FUNCTION wc_go: return=nothing count=number or bool by value on=number or bool by value\n\
            FUNCTION wc_make: return=shader made\n\
            FUNCTION wc_odd: return=UNMAPPED\n\
            FUNCTION wc_peek: return=UNMAPPED\n\
            ROWS\n  1 nothing\n  2 number or bool by value\n  1 shader made: an owned shader of its place, given back by its free on drop, or None\n  1 the compiler's options for a Gallium screen: AC8's Gallium trait\n\
            UNMAPPED 2\n  wc_odd(return): float pointers 1 array None\n  wc_peek(return): const struct wc_flat pointers 1 array None\n\
            STRUCTURE wc_pair: 5 fields\n\
            SEVERAL NAMES: 2 declarations, 3 fields the reader dropped before (all but the last of each)\n  wc_pair: min_lod, max_lod (dropped before: min_lod)\n  wc_pair: a, b, c (dropped before: a, b)\n";
        assert_eq!(super::census(&read(&[text.to_string()])), expected);
    }

    /// Checks that an unnamed parameter whose type words end in a basic type is read with no name.
    ///
    /// C11 6.7.2: `void`, `int`, `unsigned`, `char`, `bool`, `float`, `double`, `long` and `short` are type specifiers,
    /// never a parameter's name, also after another word (`const void *`, `unsigned int`, `long double`).
    #[test]
    fn a_basic_type_after_another_word_is_no_name() {
        let text = "typedef void (*every)(const void *, unsigned int, const unsigned, const char *, const bool, const float, long double, unsigned long, unsigned short, struct pipe_box *box);\n";
        let header = read(&[text.to_string()]);
        let params: Vec<Parts> = header.function_types["every"].params.iter().map(parts).collect();
        assert_eq!(
            params,
            expected(&[
                ("", "const void", 1, None, None),
                ("", "unsigned int", 0, None, None),
                ("", "const unsigned", 0, None, None),
                ("", "const char", 1, None, None),
                ("", "const bool", 0, None, None),
                ("", "const float", 0, None, None),
                ("", "long double", 0, None, None),
                ("", "unsigned long", 0, None, None),
                ("", "unsigned short", 0, None, None),
                ("box", "struct pipe_box", 1, None, None),
            ])
        );
    }

    /// Checks that a definition's body ends at the `;` after it, also when an attribute with parentheses comes between.
    ///
    /// GCC's `__attribute__((...))` may follow the closing brace of a structure, union or enumeration, and the body of a
    /// typedef's structure; it is part of the definition, never a function.
    #[test]
    fn an_attribute_after_a_body_is_part_of_its_definition() {
        let text = "struct s { int x; } __attribute__((aligned(8)));\nunion u { int a; float b; } __attribute__((aligned(8)));\nenum e { E_A } __attribute__((packed));\ntypedef struct { int y; } __attribute__((aligned(8))) t;\nint after(void);\n";
        let header = read(&[text.to_string()]);
        assert_eq!(header.functions.iter().map(|function| function.name.as_str()).collect::<Vec<_>>(), ["after"]);
        assert_eq!(header.structures.keys().collect::<Vec<_>>(), ["s", "u"]);
        assert_eq!(header.enumerations.keys().collect::<Vec<_>>(), ["e"]);
    }

    /// Checks the row of every number and bool type, of a declared value passed and returned, and of an unnamed union.
    ///
    /// The Mesa compiler's mapping rule: `bool`, `uint8_t`, `uint32_t`, `uint64_t`, `int32_t`, `unsigned`, `float` and
    /// `size_t` by value are numbers or bools; an enumeration the header declares is a declared value, read and checked
    /// when returned. C11 6.7.2.3: the word after `union` is a tag, never a parameter's name.
    #[test]
    fn every_number_type_and_declared_value_has_its_row() {
        let text = "enum wc_kind { WC_KIND_A };\nenum wc_kind wc_numbers(bool a, uint8_t b, uint32_t c, uint64_t d, int32_t e, unsigned f, float g, size_t h, enum wc_kind kind);\ntypedef void (*colored)(union pipe_color_union *);\n";
        let header = read(&[text.to_string()]);
        let function = &header.functions[0];
        let rows: Vec<Option<&str>> = std::iter::once(&function.ret).chain(&function.params).map(|param| super::row_of(function, param, &header)).collect();
        let number = Some("number or bool by value");
        let wanted = vec![Some("a declared value returned: read as a number and checked"), number, number, number, number, number, number, number, number, Some("a declared value: a Rust enumeration")];
        assert_eq!(rows, wanted);
        assert_eq!(header.function_types["colored"].params.iter().map(parts).collect::<Vec<_>>(), expected(&[("", "union pipe_color_union", 1, None, None)]));
    }

    /// Checks that Mesa's `EXCLUSIVE_CACHELINE(decl)` gives the structure its cache line space and the member it names.
    ///
    /// util/u_memory.h:103: the macro is `union { char __cl_space[MESA_CACHE_LINE_SIZE]; decl; }`, an anonymous union
    /// whose two members are the structure's own.
    #[test]
    fn an_exclusive_cache_line_gives_its_space_and_its_member() {
        let header = read(&["struct counted {\n   int before;\n   EXCLUSIVE_CACHELINE(unsigned count);\n};\n".to_string()]);
        let fields: Vec<Parts> = header.structures["counted"].iter().map(parts).collect();
        assert_eq!(fields, expected(&[("before", "int", 0, None, None), ("__cl_space", "char", 0, Some("MESA_CACHE_LINE_SIZE"), None), ("count", "unsigned", 0, None, None)]));
    }

    /// Checks that an empty parameter list is read as one parameter of no type, which maps to the row of nothing.
    ///
    /// `wc_none()` names no parameter; the reader gives it one with no type words and no name, as it gives `void`.
    #[test]
    fn an_empty_parameter_list_maps_to_nothing() {
        let header = read(&["int32_t wc_none();\nvoid wc_void(void);\n".to_string()]);
        let rows: Vec<(String, Vec<Option<&str>>)> = header
            .functions
            .iter()
            .map(|function| (function.name.clone(), std::iter::once(&function.ret).chain(&function.params).map(|param| super::row_of(function, param, &header)).collect()))
            .collect();
        let expected = vec![("wc_none".to_string(), vec![Some("number or bool by value"), Some("nothing")]), ("wc_void".to_string(), vec![Some("nothing")])];
        assert_eq!(rows, expected);
    }

    /// Checks Gallium's census of function pointers.
    ///
    /// It gives each structure's function pointers with their parameters' types, their total, and each type with how
    /// often it is taken, the most taken first.
    #[test]
    fn a_gallium_census_counts_each_function_pointers_types() {
        let text = "struct pipe_screen { void (*destroy)(struct pipe_screen *); int (*get)(struct pipe_screen *, unsigned cap); };\nstruct pipe_context { void (*draw)(struct pipe_context *ctx, unsigned count); };\n";
        let expected = "STRUCTURE pipe_context: 1 function pointers\n  pipe_context.draw return:void ctx:struct pipe_context* count:unsigned\n\
            STRUCTURE pipe_screen: 2 function pointers\n  pipe_screen.destroy return:void :struct pipe_screen*\n  pipe_screen.get return:int :struct pipe_screen* cap:unsigned\n\
            FUNCTION POINTERS 3\nTYPES 5\n  2 struct pipe_screen*\n  2 unsigned\n  2 void\n  1 int\n  1 struct pipe_context*\n";
        assert_eq!(super::gallium_census(&read(&[text.to_string()])), expected);
    }

    /// Checks that a C type's declared value type is found with or without `const` and `enum`, and a field's by its place.
    #[test]
    fn a_declared_values_type_is_found_by_its_name() {
        let mut header = read(&[]);
        header.value_types.insert("pipe_format".to_string(), ("values::Format".to_string(), "u32"));
        header.field_value_types.insert(("pipe_blend".to_string(), "func".to_string()), ("values::Func".to_string(), "u8"));
        let format = Some(("values::Format".to_string(), "u32"));
        assert_eq!((header.value_type("const enum pipe_format"), header.value_type("pipe_format"), header.value_type("enum other")), (format.clone(), format, None));
        assert_eq!(header.field_value_type("pipe_blend", "func"), Some(("values::Func".to_string(), "u8")));
        assert_eq!(header.field_value_type("pipe_blend", "mode"), None);
    }

    /// Checks that white space C allows changes nothing that is read.
    ///
    /// A line continued by a backslash before a Windows line end is joined; a preprocessor line may be indented and its
    /// condition spaced; a function pointer's name may be spaced in its parentheses and its list hold only a space; an
    /// array's length and a bit-field's width may be spaced; a body-less structure and the tag of an enumeration, a union
    /// or a structure may be spaced.
    #[test]
    fn white_space_c_allows_changes_nothing() {
        let text = "#define JOINED (1 | \\\r\n   2)\r\n   #define INDENTED 4\n#if  defined(_WIN32)\n#define IF_WINDOWS 1\n#endif\n#if 0\n#elif  defined(_WIN32)\n#define ELIF_WINDOWS 1\n#endif\nstruct wc_spaced ;\nenum  wide { WIDE_A };\nunion  either { int a; };\nstruct  twice { struct { int x; } inner; };\nstruct spaced {\n   void (* named)(struct spaced *s, unsigned v[4] , unsigned n);\n   void (*none)( );\n   unsigned bits : 1;\n   int sizes[ 8 ];\n   unsigned func :3; /**< PIPE_FUNC_x */\n};\n";
        let header = read(&[text.to_string()]);
        assert_eq!(header.define_texts.get("JOINED").map(String::as_str), Some("(1 |     2)"));
        assert_eq!(header.defines.get("INDENTED").map(String::as_str), Some("4"));
        assert!(!header.defines.contains_key("IF_WINDOWS") && !header.defines.contains_key("ELIF_WINDOWS"), "{:?}", header.defines);
        assert_eq!(header.handles, ["wc_spaced"]);
        assert_eq!(header.enumerations.keys().collect::<Vec<_>>(), ["wide"]);
        let callbacks = &header.callbacks["spaced"];
        assert_eq!(callbacks.iter().map(|function| function.name.as_str()).collect::<Vec<_>>(), ["named", "none"]);
        assert_eq!(
            callbacks[0].params.iter().map(parts).collect::<Vec<_>>(),
            expected(&[("s", "struct spaced", 1, None, None), ("v", "unsigned", 0, Some("4"), None), ("n", "unsigned", 0, None, None)])
        );
        assert!(callbacks[1].params.is_empty(), "{:?}", callbacks[1].params);
        assert_eq!(header.structures["spaced"].iter().map(parts).collect::<Vec<_>>(), expected(&[("bits", "unsigned", 0, None, Some("1")), ("sizes", "int", 0, Some("8"), None), ("func", "unsigned", 0, None, Some("3"))]));
        assert_eq!(header.unions, ["either"]);
        assert_eq!(header.structures.keys().collect::<Vec<_>>(), ["either", "spaced", "twice", "twice.inner"]);
        assert_eq!(header.field_families, vec![("spaced".to_string(), "func".to_string(), "PIPE_FUNC_".to_string())]);
    }

    /// Checks that a keyword followed by a line end or a tab is read as one followed by a space.
    ///
    /// Any white space separates words (C11 6.4). The `__cplusplus` branch is dropped with the `#ifndef` nested in it, which closes nothing of it; the Windows
    /// branch is dropped and the GNU one read; a body-less `struct` is a handle; an
    /// enumeration, a typedef'd enumeration, a structure, a union and a typedef'd function pointer are each read.
    #[test]
    fn a_keyword_ending_its_line_is_read_as_one_followed_by_a_space() {
        let text = "#ifdef\t__cplusplus\n#ifndef\tNOT_DEFINED\nint cpp_nested(void);\n#endif\nint cpp_only(void);\n#endif\n#ifndef\tNOT_DEFINED\nint not_defined(void);\n#endif\n#if\tdefined(_WIN32)\nint windows(void);\n#elif\tdefined(__GNUC__)\nint gnu(void);\n#endif\nstruct\nwc_made;\nenum\nflags { FLAG_A = 1 };\ntypedef\nenum\n{ TYPED_A } typed;\nstruct\npoint { int x; };\nunion\tvalue { int i; float f; };\ntypedef\tvoid (*callback)(int);\nint after(void);\n";
        let header = read(&[text.to_string()]);
        assert_eq!(header.functions.iter().map(|function| function.name.as_str()).collect::<Vec<_>>(), ["not_defined", "gnu", "after"]);
        assert_eq!(header.handles, ["wc_made"]);
        assert_eq!(header.enumerations.keys().collect::<Vec<_>>(), ["flags"]);
        let expected_enumerators = vec![("flags".to_string(), vec![("FLAG_A".to_string(), Some("1".to_string()))]), ("typed".to_string(), vec![("TYPED_A".to_string(), None)])];
        assert_eq!(header.enumerators, expected_enumerators);
        assert_eq!(header.structures.keys().collect::<Vec<_>>(), ["point", "value"]);
        assert_eq!(header.unions, ["value"]);
        assert_eq!(header.function_types.keys().collect::<Vec<_>>(), ["callback"]);
        let fields = "struct\nouter {\n   union\ninner {\n      unsigned\tlogic:4; /**< PIPE_LOGICOP_x */\n   } in;\n   unsigned\n   func:3; /**< PIPE_FUNC_x */\n};\nstruct\tsecond {\n   union\tthird {\n      unsigned mode:1; /**< PIPE_MODE_x */\n   } t;\n   unsigned blend:2; /**< PIPE_BLEND_x */\n};\n";
        let family = |structure: &str, name: &str, prefix: &str| (structure.to_string(), name.to_string(), prefix.to_string());
        assert_eq!(read(&[fields.to_string()]).field_families, vec![family("inner", "logic", "PIPE_LOGICOP_"), family("outer", "func", "PIPE_FUNC_"), family("third", "mode", "PIPE_MODE_"), family("second", "blend", "PIPE_BLEND_")]);
    }

    /// Checks that a handle is found by its type with or without `const`, and a structure that is no handle is not.
    #[test]
    fn a_handle_is_found_by_its_type() {
        let header = read(&["struct wc_made;\nstruct wc_other { int a; };\n".to_string()]);
        assert_eq!((header.handle("struct wc_made"), header.handle("const struct wc_made"), header.handle("struct wc_other"), header.handle("wc_made")), (Some("wc_made"), Some("wc_made"), None, None));
    }
}
