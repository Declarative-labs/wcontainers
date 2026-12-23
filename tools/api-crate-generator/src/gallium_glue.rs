//! Gallium's serving glue (AC8), first layer: the plain data.
//!
//! Mesa hands a driver its structures with bit-fields and unions, which Rust cannot read without unsafe code; so the
//! direct crate's C (generated here, `flat.h` and the flattening functions of `serve.c`) reads each structure a planned
//! pointer takes into a flat copy of our own (every bit-field a whole field, every union's members each a field, every
//! object a key: the address Mesa knows it by), and the Rust side (`flat.rs`) mirrors those flat copies, lists the keys
//! and client memory each names, and turns a flat copy into the trait's owned structure once the objects it names are
//! held. The layouts of the flat copies are ours (no bit-field, no union), each checked at run time against C's
//! `sizeof`.
//!
//! Written with the trait layer by `api-crate-generator gallium` into `crates/gallium/implementation/direct/`.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use crate::c_types;
use crate::cheader::{CParam, ENUM_PREFIX, Header, NAME_LIST_SEPARATOR, NESTED_NAME_SEPARATOR, STRUCT_PREFIX, UNION_PREFIX, WORD_SEPARATOR};
use crate::complete::TESTS_FOLDER;
use crate::gallium::{COUNTED, SHADER_STAGE};
use crate::gallium_interface::{COLOR_UNION, COLOR_WORDS, GL_SHADER_STAGE, HANDLE_KINDS, client_memory, declared_type, field_name, kinds_named, left_out, number, type_name};
use crate::rust_types::{self, GROUP_CLOSE, GROUP_OPEN};
use crate::tree::{DIRECT_FOLDER, IMPLEMENTATIONS_FOLDER, MANIFEST_FILE, SOURCE_FILE};

/// The first line of every file written.
pub(crate) const HEADER_RUST: &str = "// Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit.\n";
pub(crate) const HEADER_C: &str = "/* Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit. */\n";

/// The text of flat.h, flat.c and flat.rs but what the structures add, whose places markers hold.
const FLAT_H: &str = include_str!("../templates/gallium/flat.h");
const FLAT_C: &str = include_str!("../templates/gallium/flat.c");
const FLAT_RUST: &str = include_str!("../templates/gallium/flat.rs");
/// The markers of flat.h, of flat.c and of flat.rs.
const STRUCTURES: &str = "@STRUCTURES@";
const FLATTENED: &str = "@FLATTENED@";
const PROTOTYPES: &str = "@PROTOTYPES@";
const FUNCTIONS: &str = "@FUNCTIONS@";
const SIZES: &str = "@SIZES@";
const LAYOUTS: &str = "@LAYOUTS@";
const VALUES: &str = "@VALUES@";
const STRUCTURES_LINE: &str = "// @STRUCTURES@\n";
const SIZES_LINE: &str = "    // @SIZES@\n";
const FIELDS_LINE: &str = "    // @FIELDS@\n";
const LEFT_OUT_LINE: &str = "    // @LEFT_OUT@\n";
const VALUES_LINE: &str = "        // @VALUES@\n";
/// The files written from what the headers declare.
const FLAT_H_FILE: &str = "flat.h";
const FLAT_C_FILE: &str = "flat.c";
const FLAT_RUST_FILE: &str = "flat.rs";
const SERVE_C_FILE: &str = "serve.c";
const SERVE_RUST_FILE: &str = "serve.rs";
/// The files written as the templates hold them: each one's path in the crate, its first line and its text.
const UNCHANGED_FILES: [(&str, &str, &str); 8] = [
    (SOURCE_FILE, HEADER_RUST, include_str!("../templates/gallium/implementation.rs")),
    ("held.rs", HEADER_RUST, include_str!("../templates/gallium/held.rs")),
    ("registry.rs", HEADER_RUST, include_str!("../templates/gallium/registry.rs")),
    ("caller.c", HEADER_C, include_str!("../templates/gallium/caller.c")),
    ("tests/served.rs", HEADER_RUST, include_str!("../templates/gallium/served.rs")),
    ("build.rs", HEADER_RUST, include_str!("../templates/gallium/build.rs")),
    (MANIFEST_FILE, "", include_str!("../templates/gallium/direct.toml")),
    ("tests/layouts.rs", HEADER_RUST, include_str!("../templates/gallium/layouts.rs")),
];
/// What a flat copy's name adds before Mesa's, in C and in Rust, and what stands for the mark of a nested structure in C.
const FLAT_C_PREFIX: &str = "wc_flat_";
const FLAT_RUST_PREFIX: &str = "Flat";
const NESTED_IN_C: &str = "__";
/// The mark between two lengths of an array of arrays, as the header's reader keeps them.
const BETWEEN_LENGTHS: &str = "][";
/// The four words of a color as a C array.
const COLOR_WORDS_IN_C: &str = "[4]";
/// The path of the trait's crate, and the start of a field of the copy itself.
const TRAIT_CRATE: &str = "wcontainers_gallium::";
const OWN: &str = "self.";
/// The name of an array's element, before the depth of its loop.
const ELEMENT: &str = "element";
/// What the functions of a flat copy are passed, and its name where nothing reads it.
const KEYS: &str = "keys";
const UNREAD_KEYS: &str = "_keys";
const HELD: &str = "held";
const UNREAD_HELD: &str = "_held";
/// The lifetime and the reference of what an owned structure borrows from, and of what it does not.
const BORROWED: (&str, &str) = ("'a, ", "&'a ");
const NOT_BORROWED: (&str, &str) = ("", "&");
/// The path of a kind of the implementation `G`.
const KIND_START: &str = "G::";
/// What reads through a reference, and what ends an expression that may give none.
const DEREFERENCE: char = '*';
const FALLIBLE: char = '?';
/// The structure a flattening function reads from, and the copy it writes.
const COPIED_FROM: &str = "in->";
const COPIED_TO: &str = "out->";
/// The depth outside every loop.
const OUTERMOST: usize = 0;
/// One level of indentation in the text written.
const INDENT: &str = "    ";
/// Rust's signed integers a bit-field may be read into, which no width checks (C extends the sign).
const SIGNED: [&str; 4] = [rust_types::I8, rust_types::I16, rust_types::I32, rust_types::I64];
/// The answers flat.c's `wc_flat_layout` gives of each field.
const LAYOUTS_PER_FIELD: usize = 4;

/// How many bytes of client memory a field names, read by the glue during the call.
///
/// Each is an expression over the flat copy's fields, or the length the call gives; `gallium_interface::CLIENT_MEMORY`
/// says why each is carried.
const MEMORY_LENGTH: &[(&str, &str, MemoryLength)] = &[
    ("pipe_draw_info.index", "user", MemoryLength::IndexBytes),
    ("pipe_constant_buffer", "user_buffer", MemoryLength::Fields("buffer_offset", "buffer_size")),
];

/// Returns the length of `structure`'s client memory field `field`, by `MEMORY_LENGTH`.
fn memory_length(structure: &str, field: &str) -> Option<MemoryLength> {
    MEMORY_LENGTH.iter().find(|(s, f, _)| (*s, *f) == (structure, field)).map(|(_, _, length)| *length)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MemoryLength {
    /// The indices the draws of the call read, from index 0 (draw_vbo computes it from its draws).
    IndexBytes,
    /// `size` bytes from `offset`, both fields of the structure.
    Fields(&'static str, &'static str),
}

/// What one field of a flat copy holds.
#[derive(Clone)]
enum Kind {
    /// A number of the Rust type, a bit-field's width if it is one, and the trait's type of a declared value it holds.
    Number { rust: &'static str, bits: Option<u32>, value: Option<String> },
    /// A C `bool` (a byte, 0 or 1).
    Flag,
    /// An object of the kind, by its key.
    Object(&'static str),
    /// Client memory, by its address.
    Memory(MemoryLength),
    /// `union pipe_color_union`: its four words.
    Color,
    /// A structure held by value (or a union's members).
    Nested(String),
}

struct Field {
    c: String,
    rust: String,
    kind: Kind,
    /// Array lengths, outermost first.
    dims: Vec<usize>,
}

/// Returns the flat name of a structure: `pipe_draw_info.index` to `wc_flat_pipe_draw_info__index`.
pub(crate) fn c_flat(name: &str) -> String {
    format!("{FLAT_C_PREFIX}{}", name.replace(NESTED_NAME_SEPARATOR, NESTED_IN_C))
}

/// Returns the name of its Rust mirror: `FlatDrawInfoIndex`.
pub(crate) fn rust_flat(name: &str) -> String {
    format!("{FLAT_RUST_PREFIX}{}", type_name(name))
}

/// Returns the lengths of an array of arrays (`A][B`, as the reader keeps `[A][B]`), outermost first.
///
/// Each is read as `array_length` reads it; none where one is not a number.
pub(crate) fn array_lengths(header: &Header, array: &str) -> Option<Vec<usize>> {
    array.split(BETWEEN_LENGTHS).map(|length| array_length(header, length.trim())).collect()
}

/// Returns an array length or a bit-field width as a number.
///
/// It is written as one, an evaluated value, or a define naming one (in parentheses, or through other defines; a loop
/// of defines names none).
pub(crate) fn array_length(header: &Header, text: &str) -> Option<usize> {
    if let Ok(number) = text.parse() {
        return Some(number);
    }
    if let Some(known) = header.known_numbers.get(text) {
        return usize::try_from(*known).ok();
    }
    let mut value = header.defines.get(text)?.trim_start_matches(GROUP_OPEN).trim_end_matches(GROUP_CLOSE).to_string();
    // The defines followed so far: a loop is met again once it is in them (the define asked for need not be).
    let mut followed: Vec<String> = Vec::new();
    loop {
        if let Ok(number) = value.parse() {
            return Some(number);
        }
        if followed.contains(&value) {
            return None;
        }
        let next = header.defines.get(&value)?.clone();
        followed.push(std::mem::replace(&mut value, next));
    }
}

/// Returns the fields of a structure as its flat copy holds them (the fields the trait leaves out are left out too).
fn fields(name: &str, header: &Header) -> Result<Vec<Field>, String> {
    let Some(declared) = header.structures.get(name) else { return Err(format!("{name}: no structure read")) };
    let mut out = Vec::new();
    for field in declared {
        if left_out(name, &field.name).is_some() {
            continue;
        }
        let kind = kind_of(name, field, header)?;
        let dims = match &field.array {
            Some(array) => array_lengths(header, array).ok_or_else(|| format!("{name}.{}: array length {array}", field.name))?,
            None => Vec::new(),
        };
        out.push(Field { c: field.name.clone(), rust: field_name(&field.name), kind, dims });
    }
    Ok(out)
}

fn kind_of(structure: &str, field: &CParam, header: &Header) -> Result<Kind, String> {
    let base = declared_type(&field.base);
    let base = base.as_str();
    let bits = match &field.bits {
        Some(bits) => Some(array_length(header, bits).and_then(|bits| u32::try_from(bits).ok()).ok_or_else(|| format!("{structure}.{}: bits {bits}", field.name))?),
        None => None,
    };
    Ok(match field.pointers {
        0 => {
            if let Some((ty, rust)) = header.field_value_type(structure, &field.name).or_else(|| header.value_type(base)) {
                Kind::Number { rust, bits, value: Some(ty) }
            } else if let Some(rust) = number(base) {
                if rust == rust_types::BOOL { Kind::Flag } else { Kind::Number { rust, bits, value: None } }
            } else if let Some(inner) = base.strip_prefix(STRUCT_PREFIX).or_else(|| base.strip_prefix(UNION_PREFIX)) {
                if inner == COLOR_UNION || (header.unions.iter().any(|union| union == inner) && !inner.contains(NESTED_NAME_SEPARATOR)) {
                    Kind::Color
                } else {
                    Kind::Nested(inner.to_string())
                }
            } else {
                return Err(format!("{structure}.{}: {base}", field.name));
            }
        }
        1 if client_memory(structure, &field.name).is_some() => {
            let length = memory_length(structure, &field.name).ok_or_else(|| format!("{structure}.{}: client memory of no length", field.name))?;
            Kind::Memory(length)
        }
        1 => match HANDLE_KINDS.iter().find(|(handle, _)| *handle == base) {
            Some((_, kind)) => Kind::Object(kind),
            None => return Err(format!("{structure}.{}: {base}*", field.name)),
        },
        _ => return Err(format!("{structure}.{}: {base} with {} pointers", field.name, field.pointers)),
    })
}

/// Returns the Rust type of a flat field.
fn rust_field_type(field: &Field) -> String {
    let mut ty = match &field.kind {
        Kind::Number { rust, .. } => (*rust).to_string(),
        Kind::Flag => rust_types::U8.to_string(),
        Kind::Object(_) | Kind::Memory(_) => rust_types::USIZE.to_string(),
        Kind::Color => COLOR_WORDS.to_string(),
        Kind::Nested(inner) => rust_flat(inner),
    };
    for length in field.dims.iter().rev() {
        ty = format!("[{ty}; {length}]");
    }
    ty
}

/// Returns the C declaration of a flat field.
fn c_field(field: &Field) -> String {
    let ty = match &field.kind {
        Kind::Number { rust, .. } => c_types::of_rust(rust).unwrap_or_default().to_string(),
        Kind::Flag => c_types::U8.to_string(),
        Kind::Object(_) | Kind::Memory(_) => c_types::USIZE.to_string(),
        Kind::Color => c_types::U32.to_string(),
        Kind::Nested(inner) => format!("{STRUCT_PREFIX}{}", c_flat(inner)),
    };
    let mut dims: String = field.dims.iter().map(|&length| indexed("", length)).collect();
    if matches!(field.kind, Kind::Color) {
        dims.push_str(COLOR_WORDS_IN_C);
    }
    format!("{ty} {}{dims};", field.c)
}

/// What the generator writes, gathered structure by structure (nested ones first).
struct Writer<'h> {
    header: &'h Header,
    done: BTreeSet<String>,
    c_types: String,
    rust: String,
}

impl Writer<'_> {
    fn structure(&mut self, name: &str) {
        if !self.done.insert(name.to_string()) {
            return;
        }
        // A structure `fields` refuses is left in `done` and written nowhere: the generation's own `fields` of it fails,
        // named.
        let Ok(fields) = fields(name, self.header) else { return };
        for field in &fields {
            if let Kind::Nested(inner) = &field.kind {
                self.structure(inner);
            }
        }
        // C.
        let _ = writeln!(self.c_types, "/* Mesa's `{name}`, flat. */\nstruct {} {{", c_flat(name));
        if fields.is_empty() {
            let _ = writeln!(self.c_types, "    uint8_t empty;");
        }
        for field in &fields {
            let _ = writeln!(self.c_types, "    {}", c_field(field));
        }
        let _ = writeln!(self.c_types, "}};\n");
        // Rust: the mirror.
        let flat = rust_flat(name);
        let _ = writeln!(self.rust, "/// Mesa's `{name}` as the glue's C copies it (`struct {}` of flat.h).\n#[repr(C)]\n#[derive(Clone, Copy, Debug)]\npub struct {flat} {{", c_flat(name));
        if fields.is_empty() {
            let _ = writeln!(self.rust, "    pub empty: u8,");
        }
        for field in &fields {
            let _ = writeln!(self.rust, "    pub {}: {},", field.rust, rust_field_type(field));
        }
        let _ = writeln!(self.rust, "}}\n");
        // Rust: the keys and client memory it names.
        let mut keys = String::new();
        for field in fields.iter().filter(|field| names_keys(&field.kind, self.header, &[])) {
            keys_of(field, &format!("{OWN}{}", field.rust), &fields, OUTERMOST, &mut keys);
        }
        let keys_parameter = if keys.is_empty() { UNREAD_KEYS } else { KEYS };
        let _ = writeln!(self.rust, "impl {flat} {{\n    /// Lists the objects and the client memory this copy names.\n    pub fn keys(&self, {keys_parameter}: &mut Keys) {{\n{keys}    }}\n");
        // Rust: the owned structure.
        let mut kinds = Vec::new();
        kinds_named(name, self.header, &mut kinds, &[]);
        let owned = if kinds.is_empty() {
            format!("{TRAIT_CRATE}{}", type_name(name))
        } else {
            format!("{TRAIT_CRATE}{}<'a, {}>", type_name(name), kinds.iter().map(|kind| format!("{KIND_START}{kind}")).collect::<Vec<_>>().join(NAME_LIST_SEPARATOR))
        };
        let borrows = !kinds.is_empty() || fields.iter().any(|field| names_keys(&field.kind, self.header, &[]));
        let held = if borrows || fields.iter().any(|field| matches!(field.kind, Kind::Nested(_))) { HELD } else { UNREAD_HELD };
        let (lifetime, lent) = if borrows { BORROWED } else { NOT_BORROWED };
        let mut body = String::new();
        for field in &fields {
            let value = owned_value(field, &format!("{OWN}{}", field.rust), &fields, OUTERMOST);
            let _ = writeln!(body, "            {}: {value},", field.rust);
        }
        let _ = writeln!(
            self.rust,
            "    /// The trait's owned structure, each object a handle `held` holds; None where a value is out of its range or names\n    /// an object not held.\n    pub fn owned<{lifetime}G: Gallium>(&self, {held}: {lent}Held<G>) -> Option<{owned}> {{\n        Some({TRAIT_CRATE}{} {{\n{body}        }})\n    }}\n}}\n",
            type_name(name)
        );
    }
}

/// Returns whether a field names any object or client memory (else its flat copy lists no keys).
///
/// `within`: the structures the walk is inside, never entered again (a structure holding itself, which C forbids).
fn names_keys(kind: &Kind, header: &Header, within: &[&str]) -> bool {
    match kind {
        Kind::Object(_) | Kind::Memory(_) => true,
        Kind::Nested(inner) if !within.contains(&inner.as_str()) => {
            let within: Vec<&str> = within.iter().copied().chain([inner.as_str()]).collect();
            fields(inner, header).is_ok_and(|fields| fields.iter().any(|field| names_keys(&field.kind, header, &within)))
        }
        _ => false,
    }
}

/// Returns the arguments naming a client memory field's offset and size.
///
/// They are of the indices the call reads, as `reader` holds them, or of the structure's two fields, each found among its
/// `siblings`.
fn memory_range(length: MemoryLength, siblings: &[Field], reader: &str) -> String {
    match length {
        MemoryLength::IndexBytes => format!("0, {reader}.index_bytes"),
        MemoryLength::Fields(offset, size) => {
            let of = |name: &str| siblings.iter().filter(|field| field.c == name).map(|field| format!("usize::try_from({OWN}{}).unwrap_or(usize::MAX)", field.rust)).collect::<String>();
            format!("{}, {}", of(offset), of(size))
        }
    }
}

/// Writes the statements listing one field's keys (`place` the field's Rust expression; inside a loop, a reference).
fn keys_of(field: &Field, place: &str, siblings: &[Field], depth: usize, out: &mut String) {
    let indent = INDENT.repeat(depth + 2);
    if depth < field.dims.len() {
        let element = format!("{ELEMENT}{depth}");
        let from = if depth == OUTERMOST { format!("{}{place}", rust_types::REFERENCE) } else { place.to_string() };
        let _ = writeln!(out, "{indent}for {element} in {from} {{");
        keys_of(field, &element, siblings, depth + 1, out);
        let _ = writeln!(out, "{indent}}}");
        return;
    }
    let value = if depth == OUTERMOST { place.to_string() } else { format!("{DEREFERENCE}{place}") };
    match &field.kind {
        Kind::Object(kind) => {
            let _ = writeln!(out, "{indent}keys.object(ObjectKind::{kind}, {value});");
        }
        Kind::Memory(length) => {
            let _ = writeln!(out, "{indent}keys.memory({value}, {});", memory_range(*length, siblings, KEYS));
        }
        Kind::Nested(_) => {
            let _ = writeln!(out, "{indent}{place}.keys(keys);");
        }
        _ => {}
    }
}

/// Returns the expression of one field's owned value (`place` its Rust expression; inside a closure, a reference).
fn owned_value(field: &Field, place: &str, siblings: &[Field], depth: usize) -> String {
    if depth < field.dims.len() {
        // A plain array of numbers without a width to check is copied whole.
        if depth == OUTERMOST && matches!(field.kind, Kind::Number { bits: None, value: None, .. }) {
            return place.to_string();
        }
        let element = format!("{ELEMENT}{depth}");
        let inner = owned_value(field, &element, siblings, depth + 1);
        let from = if depth == OUTERMOST { format!("{}{place}", rust_types::REFERENCE) } else { place.to_string() };
        let made = match inner.strip_suffix(FALLIBLE) {
            Some(fallible) => fallible.to_string(),
            None => format!("Some({inner})"),
        };
        return format!("each({from}, |{element}| {made})?");
    }
    let value = if depth == OUTERMOST { place.to_string() } else { format!("{DEREFERENCE}{place}") };
    match &field.kind {
        Kind::Number { rust, bits: Some(bits), value: declared } if !SIGNED.contains(rust) && *bits < u64::BITS => match declared {
            Some(ty) => format!("{TRAIT_CRATE}{ty}(within({value}, {bits})?)"),
            None => format!("within({value}, {bits})?"),
        },
        Kind::Number { value: Some(ty), .. } => format!("{TRAIT_CRATE}{ty}({value})"),
        Kind::Number { .. } | Kind::Color => value,
        Kind::Flag => format!("flag({value})?"),
        Kind::Object(kind) => format!("held.{}({value})?", crate::names::snake_case(kind)),
        Kind::Memory(length) => format!("held.memory({value}, {})?", memory_range(*length, siblings, HELD)),
        Kind::Nested(_) => format!("{place}.owned(held)?"),
    }
}

/// Writes the C statements copying one field into its flat copy.
///
/// `from` and `to` are its C expressions, `indent` how deep the loops around it go, which also names their indices.
fn c_copy(field: &Field, from: &str, to: &str, header: &Header, indent: usize, out: &mut String) -> Result<(), String> {
    c_copy_at(field, from, to, header, OUTERMOST, indent, out)
}

fn c_copy_at(field: &Field, from: &str, to: &str, header: &Header, dim: usize, indent: usize, out: &mut String) -> Result<(), String> {
    let pad = INDENT.repeat(indent + 1);
    if dim < field.dims.len() {
        let index = format!("i{indent}");
        let _ = writeln!(out, "{pad}for (unsigned {index} = 0; {index} < {}; {index}++) {{", field.dims[dim]);
        c_copy_at(field, &indexed(from, &index), &indexed(to, &index), header, dim + 1, indent + 1, out)?;
        let _ = writeln!(out, "{pad}}}");
        return Ok(());
    }
    match &field.kind {
        Kind::Number { .. } | Kind::Flag => {
            let _ = writeln!(out, "{pad}{to} = {from};");
        }
        Kind::Object(_) | Kind::Memory(_) => {
            let _ = writeln!(out, "{pad}{to} = (uintptr_t){from};");
        }
        Kind::Color => {
            let _ = writeln!(out, "{pad}memcpy({to}, &{from}, sizeof {to});");
        }
        Kind::Nested(inner) => {
            for nested in fields(inner, header)? {
                c_copy(&nested, &member_of(from, &nested.c), &member_of(to, &nested.c), header, indent, out)?;
            }
        }
    }
    Ok(())
}

/// Returns the expression of the element `index` of `whole`, or with no `whole` the length of an array as C declares it.
fn indexed(whole: &str, index: impl std::fmt::Display) -> String {
    format!("{whole}[{index}]")
}

/// Returns the C expression or path of the member `name` of `whole`.
fn member_of(whole: &str, name: &str) -> String {
    format!("{whole}{NESTED_NAME_SEPARATOR}{name}")
}

/// Returns the declaration of the C function flattening the structure `name`, without its end.
fn flattener(name: &str) -> String {
    format!("void {0}_from(const struct {name} *in, struct {0} *out)", c_flat(name))
}

/// Writes flat.h, flat.c (the flattening functions) and flat.rs for the structures the trait layer wrote.
pub fn generate(header: &Header, written: &BTreeSet<String>, values: &crate::gallium_values::Values, crate_folder: &Path) -> Result<String, String> {
    let mut writer = Writer { header, done: BTreeSet::new(), c_types: String::new(), rust: String::new() };
    for name in written {
        writer.structure(name);
    }
    // The flattening functions, one per structure a pointer takes by pointer (the named ones: an inner structure or a
    // union is copied inside the function of the structure holding it).
    let mut functions = String::new();
    let mut sizes = String::new();
    for (at, name) in writer.done.iter().enumerate() {
        let _ = writeln!(sizes, "        case {at}: return sizeof(struct {});", c_flat(name));
        if name.contains(NESTED_NAME_SEPARATOR) {
            continue;
        }
        let mut body = String::new();
        let fields = fields(name, header)?;
        for field in &fields {
            c_copy(field, &format!("{COPIED_FROM}{}", field.c), &format!("{COPIED_TO}{}", field.c), header, OUTERMOST, &mut body)?;
        }
        let _ = writeln!(functions, "{}\n{{\n    memset(out, 0, sizeof *out);\n{body}}}\n", flattener(name));
    }
    // A structure the writer could not write is in `done` and fails `fields` here, named, before anything is written.
    let (layout_cases, field_rows, left_rows, field_count) = field_layouts(header, &writer.done)?;
    let direct = crate_folder.join(IMPLEMENTATIONS_FOLDER).join(DIRECT_FOLDER);
    std::fs::create_dir_all(direct.join(TESTS_FOLDER)).map_err(|error| error.to_string())?;
    let write = |name: &str, first: &str, text: &str| {
        let path = direct.join(name);
        std::fs::write(&path, format!("{first}{text}")).map_err(|error| format!("{}: {error}", path.display()))
    };
    let flattened: Vec<&String> = writer.done.iter().filter(|name| !name.contains(NESTED_NAME_SEPARATOR)).collect();
    let prototypes: Vec<(&String, String)> = flattened.iter().map(|name| (*name, format!("{};\n", flattener(name)))).collect();
    let declared: String = prototypes.iter().map(|(name, prototype)| format!("{STRUCT_PREFIX}{name};\n{prototype}")).collect();
    let prototypes: String = prototypes.into_iter().map(|(_, prototype)| prototype).collect();
    write(FLAT_H_FILE, HEADER_C, &FLAT_H.replace(STRUCTURES, &writer.c_types).replace(FLATTENED, &declared))?;
    let flat_c = FLAT_C
        .replace(PROTOTYPES, &prototypes)
        .replace(FUNCTIONS, &functions)
        .replace(SIZES, &sizes)
        .replace(LAYOUTS, &layout_cases)
        .replace(VALUES, &crate::gallium_values::c_cases(values));
    write(FLAT_C_FILE, HEADER_C, &flat_c)?;
    let size_checks: String = writer.done.iter().enumerate().map(|(at, name)| format!("    ({at}, core::mem::size_of::<{}>()),\n", rust_flat(name))).collect();
    let flat_rust = FLAT_RUST
        .replace(STRUCTURES_LINE, &writer.rust)
        .replace(SIZES_LINE, &size_checks)
        .replace(FIELDS_LINE, &field_rows)
        .replace(LEFT_OUT_LINE, &left_rows)
        .replace(VALUES_LINE, &crate::gallium_values::rust_list(values));
    write(FLAT_RUST_FILE, HEADER_RUST, &flat_rust)?;
    let (serve_rust, serve_c, served) = crate::gallium_serve::generate(header)?;
    write(SERVE_RUST_FILE, "", &serve_rust)?;
    write(SERVE_C_FILE, "", &serve_c)?;
    for (name, first, text) in UNCHANGED_FILES {
        write(name, first, text)?;
    }
    Ok(format!("GALLIUM GLUE: {} flat structures ({} with a flattening function), {field_count} fields; counted kinds {}\n{served}", writer.done.len(), flattened.len(), COUNTED.join(WORD_SEPARATOR)))
}

/// Returns the C type of a Mesa structure by the generator's name, and the path inside it (`pipe_draw_info.index`).
fn mesa_top(header: &Header, name: &str) -> (String, String) {
    let (top, path) = name.split_once(NESTED_NAME_SEPARATOR).unwrap_or((name, ""));
    let keyword = if header.unions.iter().any(|union| union == top) { UNION_PREFIX } else { STRUCT_PREFIX };
    (format!("{keyword}{top}"), path.to_string())
}

/// Returns the layout checks of every field of every flat form, and the count of fields.
///
/// They are flat.c's `wc_flat_layout` cases (offset and size in the flat form and in Mesa's structure, by C's own
/// offsetof and sizeof), flat.rs's FIELDS rows (the same in Rust by offset_of and size_of) and LEFT_OUT rows.
fn field_layouts(header: &Header, done: &BTreeSet<String>) -> Result<(String, String, String, usize), String> {
    let (mut cases, mut rows, mut left) = (String::new(), String::new(), String::new());
    let mut which = usize::MIN;
    for name in done {
        let (mesa, path) = mesa_top(header, name);
        let flat = c_flat(name);
        let declared = header.structures.get(name).ok_or_else(|| format!("{name}: no structure read"))?;
        for field in declared.iter().filter(|field| left_out(name, &field.name).is_some()) {
            let _ = writeln!(left, "    (\"{name}\", \"{}\"),", field.name);
        }
        for field in fields(name, header)? {
            let bits = declared.iter().find(|declared| declared.name == field.c).and_then(|declared| declared.bits.as_ref()).and_then(|bits| array_length(header, bits));
            let member = if path.is_empty() { field.c.clone() } else { member_of(&path, &field.c) };
            let mesa_offset = if path.is_empty() { format!("offsetof({mesa}, {member})") } else { format!("offsetof({mesa}, {member}) - offsetof({mesa}, {path})") };
            let at = which * LAYOUTS_PER_FIELD;
            let _ = writeln!(cases, "        case {}: return offsetof(struct {flat}, {});", at, field.c);
            let _ = writeln!(cases, "        case {}: return sizeof(((struct {flat} *)0)->{});", at + 1, field.c);
            if bits.is_some() {
                let _ = writeln!(cases, "        case {}: case {}: return WC_BIT_FIELD;", at + 2, at + 3);
            } else {
                let _ = writeln!(cases, "        case {}: return {mesa_offset};", at + 2);
                let _ = writeln!(cases, "        case {}: return sizeof((({mesa} *)0)->{member});", at + 3);
            }
            let same_size = bits.is_none() && !matches!(field.kind, Kind::Nested(_));
            // An enumeration's size is the compiler's (Mesa packs some: `enum mesa_prim` is one byte under GCC and
            // Clang, p_state.h:864); the flat form holds it in 32 bits, so its size there is at least Mesa's.
            let declared_base = declared.iter().find(|declared| declared.name == field.c).map(|declared| declared_type(&declared.base)).unwrap_or_default();
            let at_least = declared_base.starts_with(ENUM_PREFIX) || declared_base == SHADER_STAGE || declared_base == GL_SHADER_STAGE;
            let _ = writeln!(
                rows,
                "    FieldLayout {{ structure: \"{name}\", field: \"{}\", flat_offset: core::mem::offset_of!({}, {}), flat_size: core::mem::size_of::<{}>(), bits: {}, same_size: {same_size}, at_least: {at_least} }},",
                field.c,
                rust_flat(name),
                field.rust,
                rust_field_type(&field),
                bits.unwrap_or(0)
            );
            which += 1;
        }
    }
    Ok((cases, rows, left, which))
}

#[cfg(test)]
mod made_up_lengths {
    use super::{Kind, array_length, array_lengths, names_keys};
    use crate::cheader::read;
    use crate::gallium_interface::{declared_type, kinds_named};

    /// Checks that a length is a number, a value, or a define of one, in parentheses or through other defines.
    #[test]
    fn a_length_is_a_number_a_value_or_a_define_of_one() {
        let mut header = read(&["#define WRAPPED (4)\n#define NAMED WRAPPED_NOT\n#define CHAINED INNER\n#define INNER 8\n".to_string()]);
        header.known_numbers.insert("KNOWN".to_string(), 16);
        let found: Vec<Option<usize>> = ["2", "KNOWN", "WRAPPED", "CHAINED", "NAMED", "MISSING"].iter().map(|text| array_length(&header, text)).collect();
        assert_eq!(found, [Some(2), Some(16), Some(4), Some(8), None, None]);
    }

    /// Checks that a chain of defines is followed and a loop of defines names no length.
    ///
    /// The lookup starts in the loop, or one or two defines before it. It runs in a process of its own, so that a
    /// lookup that never ends fails this test.
    #[test]
    fn a_chain_of_defines_is_followed_and_a_loop_names_none() {
        crate::own_process::run(module_path!(), "a_chain_of_defines_is_followed_and_a_loop_names_none", || {
            let mut text: String = (1..9).map(|at| format!("#define D{at} D{}\n", at + 1)).collect();
            text.push_str("#define D9 12\n#define LOOP_A LOOP_B\n#define LOOP_B LOOP_A\n#define WC_X LOOP_A\n#define WC_Y WC_X\n");
            let header = read(&[text]);
            assert_eq!(["D1", "LOOP_A", "WC_X", "WC_Y"].map(|text| array_length(&header, text)), [Some(12), None, None, None]);
        });
    }

    /// Checks that a field names keys through structures held by value at any depth.
    ///
    /// A structure holding one it is inside is not entered again, whether the walk starts in the loop or above it. Run
    /// in a process of its own, so that a walk that never ends fails this test.
    #[test]
    fn keys_are_found_at_any_depth_and_a_loop_ends() {
        crate::own_process::run(module_path!(), "keys_are_found_at_any_depth_and_a_loop_ends", || {
            let header = read(&[DEEP.to_string()]);
            let nested = |name: &str| names_keys(&Kind::Nested(name.to_string()), &header, &[]);
            assert_eq!(
                ["pipe_l1", "pipe_loop", "pipe_plain_loop", "pipe_none", "pipe_start", "pipe_plain_start"].map(nested),
                [true, true, false, false, true, false]
            );
        });
    }

    /// Checks that a structure's handles name their kinds at any depth, and a loop of structures ends.
    ///
    /// The walk starts in the loop or above it. It runs in a process of its own, so that a walk that never ends fails
    /// this test.
    #[test]
    fn kinds_are_found_at_any_depth_and_a_loop_ends() {
        crate::own_process::run(module_path!(), "kinds_are_found_at_any_depth_and_a_loop_ends", || {
            let header = read(&[DEEP.to_string()]);
            let named = |name: &str| {
                let mut kinds = Vec::new();
                kinds_named(name, &header, &mut kinds, &[]);
                kinds
            };
            assert_eq!(
                ["pipe_l1", "pipe_loop", "pipe_plain_loop", "pipe_start", "pipe_plain_start"].map(named),
                [vec![crate::gallium::RESOURCE], vec![crate::gallium::SAMPLER_VIEW], vec![], vec![crate::gallium::SAMPLER_VIEW], vec![]]
            );
        });
    }

    /// Nine structures held by value in a chain, two loops, and a structure above each loop.
    ///
    /// Each of the nine is held in the one before, and the last holds a handle.
    ///
    /// C forbids the loops; one of them holds a handle.
    const DEEP: &str = "struct pipe_l1 { struct pipe_l2 a; };\nstruct pipe_l2 { struct pipe_l3 b; };\nstruct pipe_l3 { struct pipe_l4 c; };\n\
        struct pipe_l4 { struct pipe_l5 d; };\nstruct pipe_l5 { struct pipe_l6 e; };\nstruct pipe_l6 { struct pipe_l7 f; };\nstruct pipe_l7 { struct pipe_l8 g; };\n\
        struct pipe_l8 { struct pipe_l9 h; };\nstruct pipe_l9 { struct pipe_resource *deep; };\n\
        struct pipe_loop { struct pipe_back back; };\nstruct pipe_back { struct pipe_loop again; struct pipe_sampler_view *view; };\n\
        struct pipe_plain_loop { struct pipe_plain_back back; unsigned count; };\nstruct pipe_plain_back { struct pipe_plain_loop again; };\n\
        struct pipe_start { struct pipe_loop l; };\nstruct pipe_plain_start { struct pipe_plain_loop p; };\n";

    /// Checks that an array of arrays gives each length, outermost first, white space around each dropped.
    #[test]
    fn an_array_of_arrays_gives_each_length() {
        let header = read(&["#define WIDE 8\n".to_string()]);
        assert_eq!([array_lengths(&header, "4"), array_lengths(&header, "4 ][ WIDE"), array_lengths(&header, "4][NONE")], [Some(vec![4]), Some(vec![4, 8]), None]);
    }

    /// Checks that a structure's handles name their kinds, a const handle too.
    #[test]
    fn a_structures_handles_name_their_kinds() {
        let header = read(&["struct pipe_made_up { const struct pipe_resource *read; struct pipe_sampler_view *view; unsigned count; };\n".to_string()]);
        let mut kinds = Vec::new();
        kinds_named("pipe_made_up", &header, &mut kinds, &[]);
        assert_eq!(kinds, [crate::gallium::RESOURCE, crate::gallium::SAMPLER_VIEW]);
    }

    /// Checks that a field's declared type drops its `const`, and only that.
    #[test]
    fn a_declared_type_drops_its_const() {
        assert_eq!([declared_type("const struct pipe_box"), declared_type(crate::c_types::UNSIGNED)], ["struct pipe_box", crate::c_types::UNSIGNED]);
    }
}

#[cfg(test)]
mod made_up_fields {
    use std::collections::BTreeSet;

    use super::{Field, Kind, MemoryLength, Writer, c_field, field_layouts, fields, keys_of, memory_length, owned_value};
    use crate::cheader::read;

    /// Returns a made-up field of a kind and array lengths.
    fn field(name: &str, kind: Kind, dims: Vec<usize>) -> Field {
        Field { c: name.to_string(), rust: name.to_string(), kind, dims }
    }

    /// Returns a kind's short form, for comparing.
    fn shown(kind: &Kind) -> String {
        match kind {
            Kind::Number { rust, bits, value } => format!("number {rust} {bits:?} {value:?}"),
            Kind::Flag => "flag".to_string(),
            Kind::Object(kind) => format!("object {kind}"),
            Kind::Memory(_) => "memory".to_string(),
            Kind::Color => "color".to_string(),
            Kind::Nested(inner) => format!("nested {inner}"),
        }
    }

    /// Checks that a client memory field's length is found by its structure and its field together.
    ///
    /// `pipe_draw_info.index`'s `user` holds the indices and `pipe_constant_buffer`'s `user_buffer` the bytes its
    /// offset and size fields state; neither field of the other structure has a length.
    #[test]
    fn a_memory_length_is_found_by_structure_and_field() {
        let found = [("pipe_draw_info.index", "user"), ("pipe_constant_buffer", "user_buffer"), ("pipe_constant_buffer", "user"), ("pipe_draw_info.index", "user_buffer")].map(|(structure, field)| memory_length(structure, field));
        assert_eq!(found, [Some(MemoryLength::IndexBytes), Some(MemoryLength::Fields("buffer_offset", "buffer_size")), None, None]);
    }

    /// Checks that a number's C field has the C type of its Rust one, and a number C has no type of has none.
    ///
    /// A field of no type is no C, so flat.h does not compile.
    #[test]
    fn a_number_is_declared_by_its_c_type_or_none() {
        let declared = |rust: &'static str| c_field(&field("x", Kind::Number { rust, bits: None, value: None }, vec![]));
        assert_eq!([crate::rust_types::I16, "u128"].map(declared), ["int16_t x;", " x;"]);
    }

    /// Checks the kind of each field.
    ///
    /// Mesa's color union and any union declared on its own are colors (four words); a union declared inside a
    /// structure and a structure are nested.
    #[test]
    fn each_field_has_its_kind() {
        let header = read(&["union pipe_any { unsigned a; float b; };\nstruct pipe_box2 { unsigned x; };\nstruct pipe_holder { union pipe_color_union color; union pipe_any any; struct pipe_box2 box; union { unsigned c; float d; } u; bool on; };\n".to_string()]);
        let kinds: Vec<String> = fields("pipe_holder", &header).expect("every field has a kind").iter().map(|field| shown(&field.kind)).collect();
        assert_eq!(kinds, ["color", "color", "nested pipe_box2", "nested pipe_holder.u", "flag"]);
    }

    /// Checks the owned value of an array of arrays of objects: a check of each element, by reference inside.
    #[test]
    fn an_array_of_objects_is_checked_element_by_element() {
        let views = field("views", Kind::Object(crate::gallium::SAMPLER_VIEW), vec![2, 3]);
        assert_eq!(owned_value(&views, "self.views", &[], 0), "each(&self.views, |element0| each(element0, |element1| held.sampler_view(*element1)))?");
        let mut keys = String::new();
        keys_of(&views, "self.views", &[], 0, &mut keys);
        assert_eq!(keys, "        for element0 in &self.views {\n            for element1 in element0 {\n                keys.object(ObjectKind::SamplerView, *element1);\n            }\n        }\n");
    }

    /// Checks that only an unsigned bit-field narrower than 64 bits is checked against its width.
    #[test]
    fn only_a_narrow_unsigned_bit_field_is_checked() {
        let number = |rust: &'static str, bits: u32, value: Option<&str>| owned_value(&field("x", Kind::Number { rust, bits: Some(bits), value: value.map(str::to_string) }, vec![]), "self.x", &[], 0);
        assert_eq!(number(crate::rust_types::U32, 5, None), "within(self.x, 5)?");
        assert_eq!(number(crate::rust_types::U32, 5, Some("values::Kind")), "wcontainers_gallium::values::Kind(within(self.x, 5)?)");
        assert_eq!(number(crate::rust_types::I32, 5, None), "self.x");
        assert_eq!(number(crate::rust_types::U64, 64, None), "self.x");
        assert_eq!(number(crate::rust_types::U64, 63, None), "within(self.x, 63)?");
    }

    /// Checks that only an array of plain numbers is copied whole; a width or a declared type is applied to each element.
    #[test]
    fn only_an_array_of_plain_numbers_is_copied_whole() {
        let array = |bits: Option<u32>, value: Option<&str>| owned_value(&field("x", Kind::Number { rust: crate::rust_types::U32, bits, value: value.map(str::to_string) }, vec![4]), "self.x", &[], 0);
        assert_eq!(array(None, None), "self.x");
        assert_eq!(array(Some(3), None), "each(&self.x, |element0| within(*element0, 3))?");
        assert_eq!(array(None, Some("values::Kind")), "each(&self.x, |element0| Some(wcontainers_gallium::values::Kind(*element0)))?");
    }

    /// Checks that a structure's owned form names its `held` where it lists keys or holds a structure, and only then.
    #[test]
    fn held_is_named_only_where_it_is_read() {
        let header = read(&["struct pipe_inner2 { unsigned a; };\nstruct pipe_outer { struct pipe_inner2 in; };\n".to_string()]);
        let mut writer = Writer { header: &header, done: BTreeSet::new(), c_types: String::new(), rust: String::new() };
        writer.structure("pipe_outer");
        let owned: Vec<&str> = writer.rust.lines().filter(|line| line.contains("pub fn owned")).collect();
        assert_eq!(owned, ["    pub fn owned<G: Gallium>(&self, _held: &Held<G>) -> Option<wcontainers_gallium::Inner2> {", "    pub fn owned<G: Gallium>(&self, held: &Held<G>) -> Option<wcontainers_gallium::Outer> {"]);
    }

    /// Checks that a structure naming client memory, and no object, borrows from `held` for the life of its owned form.
    #[test]
    fn client_memory_borrows_from_held() {
        let header = read(&["struct pipe_constant_buffer { unsigned buffer_offset; unsigned buffer_size; const void *user_buffer; };\n".to_string()]);
        let mut writer = Writer { header: &header, done: BTreeSet::new(), c_types: String::new(), rust: String::new() };
        writer.structure("pipe_constant_buffer");
        let owned: Vec<&str> = writer.rust.lines().filter(|line| line.contains("pub fn owned")).collect();
        assert_eq!(owned, ["    pub fn owned<'a, G: Gallium>(&self, held: &'a Held<G>) -> Option<wcontainers_gallium::ConstantBuffer> {"]);
    }

    /// Checks that a structure with a field of no kind is done and written nowhere, and `fields` names the field.
    #[test]
    fn a_field_of_no_kind_fails_its_structure() {
        let header = read(&["struct pipe_bad { unsigned a; struct wc_thing *thing; };\n".to_string()]);
        let mut writer = Writer { header: &header, done: BTreeSet::new(), c_types: String::new(), rust: String::new() };
        writer.structure("pipe_bad");
        assert_eq!((writer.done.contains("pipe_bad"), writer.rust, writer.c_types), (true, String::new(), String::new()));
        assert_eq!(fields("pipe_bad", &header).err(), Some("pipe_bad.thing: struct wc_thing*".to_string()));
    }

    /// Checks that a structure with a field of no kind fails the generation by that field's name and writes nothing.
    #[test]
    fn one_failing_structure_fails_the_generation() {
        let header = read(&["struct pipe_good { unsigned a; };\nstruct pipe_bad { unsigned a; struct wc_thing *thing; };\n".to_string()]);
        let values = crate::gallium_values::Values { enumerations: Vec::new(), loose: Vec::new(), known: std::collections::BTreeMap::new() };
        let folder = std::env::temp_dir().join(format!("gac-gallium-glue-{}-{:?}", std::process::id(), std::thread::current().id()));
        let written = BTreeSet::from(["pipe_good".to_string(), "pipe_bad".to_string()]);
        let answer = super::generate(&header, &written, &values, &folder);
        let made = folder.exists();
        let _ = std::fs::remove_dir_all(&folder);
        assert_eq!(answer, Err("pipe_bad.thing: struct wc_thing*".to_string()));
        assert!(!made, "nothing is written when a structure fails");
    }

    /// Checks that an enumeration or a shader stage is at least its size in Mesa, and a plain number its size.
    ///
    /// Mesa may pack an enumeration.
    #[test]
    fn an_enumeration_is_at_least_its_size() {
        let header = read(&["struct pipe_staged { mesa_shader_stage stage; gl_shader_stage old; enum pipe_kind kind; unsigned count; };\n".to_string()]);
        let (_, rows, _, count) = field_layouts(&header, &BTreeSet::from(["pipe_staged".to_string()])).expect("every field laid out");
        let at_least: Vec<bool> = rows.lines().map(|row| row.ends_with("at_least: true },")).collect();
        assert_eq!((count, at_least), (4, vec![true, true, true, false]));
    }
}
