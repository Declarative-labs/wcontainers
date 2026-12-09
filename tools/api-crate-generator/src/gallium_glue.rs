//! Gallium's serving glue (AC8), first layer: the plain data. Mesa hands a driver its structures with bit-fields and
//! unions, which Rust cannot read without unsafe code; so the direct crate's C (generated here, `flat.h` and the
//! flattening functions of `serve.c`) reads each structure a planned pointer takes into a flat copy of our own (every
//! bit-field a whole field, every union's members each a field, every object a key: the address Mesa knows it by), and
//! the Rust side (`flat.rs`) mirrors those flat copies, lists the keys and client memory each names, and turns a flat
//! copy into the trait's owned structure once the objects it names are held. The layouts of the flat copies are ours
//! (no bit-field, no union), each checked at run time against C's `sizeof`.
//!
//! Written with the trait layer by `api-crate-generator gallium` into `crates/gallium/implementation/direct/`.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use crate::cheader::{CParam, Header};
use crate::gallium::COUNTED;
use crate::gallium_interface::{HANDLE_KINDS, client_memory, declared_type, field_name, kinds_named, left_out, number, type_name};

/// The first line of every file written.
const HEADER_RUST: &str = "// Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit.\n";
const HEADER_C: &str = "/* Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit. */\n";

/// How many bytes of client memory a field names, read by the glue during the call (`gallium_interface::CLIENT_MEMORY`
/// says why each is carried): an expression over the flat copy's fields, or the length the call gives.
const MEMORY_LENGTH: &[(&str, MemoryLength)] = &[
    ("pipe_draw_info.index.user", MemoryLength::IndexBytes),
    // (From its start: Mesa's own reader copies `buffer_size` bytes from `user_buffer`, u_inlines.h:754; `buffer_offset` is
    // the resource's.)
    ("pipe_constant_buffer.user_buffer", MemoryLength::FromStart("buffer_size")),
];

#[derive(Clone, Copy)]
enum MemoryLength {
    /// The indices the draws of the call read, from index 0 (draw_vbo computes it from its draws).
    IndexBytes,
    /// `size` bytes from its start, a field of the structure.
    FromStart(&'static str),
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

/// The flat name of a structure: `pipe_draw_info.index` to `wc_flat_pipe_draw_info__index`.
pub(crate) fn c_flat(name: &str) -> String {
    format!("wc_flat_{}", name.replace('.', "__"))
}

/// Whether a structure's flat copy has Mesa's own layout: every field a whole number (no bit-field, no declared value,
/// no flag, object, client memory or nested structure), so the copy holds Mesa's bytes as they are.
///
/// A trampoline passing Mesa's own structures in place of its copy would then give the same values: only a change of
/// Mesa's memory while the call is served shows the copy (the recording's `during` hook).
pub(crate) fn mesa_layout(name: &str, header: &Header) -> Result<bool, String> {
    Ok(fields(name, header)?.iter().all(|field| matches!(field.kind, Kind::Number { bits: None, value: None, .. })))
}

/// Its Rust mirror: `FlatDrawInfoIndex`.
pub(crate) fn rust_flat(name: &str) -> String {
    format!("Flat{}", type_name(name))
}

fn c_number(rust: &str) -> &'static str {
    match rust {
        "u8" => "uint8_t",
        "u16" => "uint16_t",
        "i16" => "int16_t",
        "u32" => "uint32_t",
        "i32" => "int32_t",
        "u64" => "uint64_t",
        "f32" => "float",
        "f64" => "double",
        _ => "uintptr_t",
    }
}

fn array_length(header: &Header, text: &str) -> Option<usize> {
    if let Ok(number) = text.parse() {
        return Some(number);
    }
    if let Some(known) = header.known_numbers.get(text) {
        return usize::try_from(*known).ok();
    }
    let mut value = header.defines.get(text)?.trim().trim_start_matches('(').trim_end_matches(')').to_string();
    for _ in 0..4 {
        if let Ok(number) = value.parse() {
            return Some(number);
        }
        value = header.defines.get(&value)?.clone();
    }
    None
}

/// The fields of a structure as its flat copy holds them (the fields the trait leaves out are left out here too).
fn fields(name: &str, header: &Header) -> Result<Vec<Field>, String> {
    let Some(declared) = header.structures.get(name) else { return Err(format!("{name}: no structure read")) };
    let mut out = Vec::new();
    for field in declared {
        if left_out(name, &field.name).is_some() {
            continue;
        }
        let kind = kind_of(name, field, header)?;
        let dims = match &field.array {
            Some(array) => array.split("][").map(|length| array_length(header, length.trim()).ok_or_else(|| format!("{name}.{}: array length {array}", field.name))).collect::<Result<Vec<_>, _>>()?,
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
        Some(bits) => Some(array_length(header, bits.trim()).and_then(|bits| u32::try_from(bits).ok()).ok_or_else(|| format!("{structure}.{}: bits {bits}", field.name))?),
        None => None,
    };
    Ok(match field.pointers {
        0 => {
            if let Some((ty, rust)) = header.field_value_type(structure, &field.name).or_else(|| header.value_type(base)) {
                Kind::Number { rust, bits, value: Some(ty) }
            } else if let Some(rust) = number(base) {
                if rust == "bool" { Kind::Flag } else { Kind::Number { rust, bits, value: None } }
            } else if let Some(inner) = base.strip_prefix("struct ").or_else(|| base.strip_prefix("union ")) {
                if inner == "pipe_color_union" {
                    Kind::Color
                } else {
                    Kind::Nested(inner.to_string())
                }
            } else {
                return Err(format!("{structure}.{}: {base}", field.name));
            }
        }
        1 if client_memory(structure, &field.name).is_some() => {
            let place = format!("{structure}.{}", field.name);
            let length = MEMORY_LENGTH.iter().find(|(at, _)| *at == place).map(|(_, length)| *length).ok_or_else(|| format!("{place}: client memory of no length"))?;
            Kind::Memory(length)
        }
        1 => match HANDLE_KINDS.iter().find(|(handle, _)| *handle == base) {
            Some((_, kind)) => Kind::Object(kind),
            None => return Err(format!("{structure}.{}: {base}*", field.name)),
        },
        _ => return Err(format!("{structure}.{}: {base} with {} pointers", field.name, field.pointers)),
    })
}

/// The Rust type of a flat field.
fn rust_field_type(field: &Field) -> String {
    let mut ty = match &field.kind {
        Kind::Number { rust, .. } => (*rust).to_string(),
        Kind::Flag => "u8".to_string(),
        Kind::Object(_) | Kind::Memory(_) => "usize".to_string(),
        Kind::Color => "[u32; 4]".to_string(),
        Kind::Nested(inner) => rust_flat(inner),
    };
    for length in field.dims.iter().rev() {
        ty = format!("[{ty}; {length}]");
    }
    ty
}

/// The C declaration of a flat field.
fn c_field(field: &Field) -> String {
    let ty = match &field.kind {
        Kind::Number { rust, .. } => c_number(rust).to_string(),
        Kind::Flag => "uint8_t".to_string(),
        Kind::Object(_) | Kind::Memory(_) => "uintptr_t".to_string(),
        Kind::Color => "uint32_t".to_string(),
        Kind::Nested(inner) => format!("struct {}", c_flat(inner)),
    };
    let mut dims: String = field.dims.iter().map(|length| format!("[{length}]")).collect();
    if matches!(field.kind, Kind::Color) {
        dims.push_str("[4]");
    }
    format!("{ty} {}{dims};", field.c)
}

/// What the generator writes, gathered structure by structure (nested ones first).
struct Writer<'h> {
    header: &'h Header,
    /// The structures a served pointer takes from Mesa, and those nested in them: only these are read from Mesa, so
    /// only these have an `owned` (and, for the served ones, a `_from` in flat.c).
    taken: BTreeSet<String>,
    done: BTreeSet<String>,
    c_types: String,
    rust: String,
    failures: Vec<String>,
}

impl Writer<'_> {
    fn structure(&mut self, name: &str) {
        if !self.done.insert(name.to_string()) {
            return;
        }
        let fields = match fields(name, self.header) {
            Ok(fields) => fields,
            Err(error) => {
                self.failures.push(error);
                return;
            }
        };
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
            keys_of(field, &format!("self.{}", field.rust), &fields, 0, &mut keys);
        }
        let keys_parameter = if keys.is_empty() { "_keys" } else { "keys" };
        let _ = writeln!(self.rust, "impl {flat} {{\n    /// Lists the objects and the client memory this copy names.\n    pub fn keys(&self, {keys_parameter}: &mut Keys) {{\n{keys}    }}\n");
        // Rust: the owned structure.
        let mut kinds = Vec::new();
        kinds_named(name, self.header, &mut kinds);
        let owned = if kinds.is_empty() {
            format!("wcontainers_gallium::{}", type_name(name))
        } else {
            format!("wcontainers_gallium::{}<'a, {}>", type_name(name), kinds.iter().map(|kind| format!("G::{kind}")).collect::<Vec<_>>().join(", "))
        };
        // The owned structure borrows exactly when it names objects (client memory sits beside an object in each).
        let borrows = !kinds.is_empty();
        let held = if borrows || fields.iter().any(|field| matches!(field.kind, Kind::Nested(_))) { "held" } else { "_held" };
        let (lifetime, lent) = if borrows { ("'a, ", "&'a ") } else { ("", "&") };
        let mut body = String::new();
        let header = self.header;
        self.failures.extend(counts_missing(name, &fields, COUNTS));
        for field in &fields {
            let (mut value, _) = owned_value(field, &format!("self.{}", field.rust), &fields, 0, &|inner| refuses(inner, header));
            if let Some((_, _, array)) = COUNTS.iter().find(|(structure, count, _)| *structure == name && *count == field.c) {
                let counted = fields.iter().find(|field| field.c == *array).map(|field| field.rust.clone()).unwrap_or_default();
                value = format!("counting({value}, self.{counted}.len())?");
            }
            let _ = writeln!(body, "            {}: {value},", field.rust);
        }
        // A structure the driver fills (G5) also goes back: the flat copy of the trait's owned structure, which serve.c
        // writes into Mesa's screen.
        let back = if filled_or_held(name) {
            let mut fields_back = String::new();
            for field in &fields {
                let _ = writeln!(fields_back, "            {}: {},", field.rust, flat_value(field, &format!("owned.{}", field.rust), 0));
            }
            format!("\n    /// The flat copy of the trait's owned structure (what serve.c writes into Mesa's screen).\n    pub fn of(owned: &{owned}) -> {flat} {{\n        {flat} {{\n{fields_back}        }}\n    }}\n")
        } else {
            String::new()
        };
        // (A structure the driver fills only goes toward Mesa, and one no served pointer takes is read by nothing: neither
        // has an `owned`.)
        let owned_from = if filled_or_held(name) || !self.taken.contains(name) {
            String::new()
        } else if !refuses(name, self.header) {
            // (No field of it can be refused: its owned structure is made whatever Mesa passes, and the entries taking it
            // have no refusal to answer.)
            format!(
                "    /// The trait's owned structure (no value of it is refused).\n    pub fn owned<{lifetime}G: Gallium>(&self, {held}: {lent}Held<G>) -> {owned} {{\n        wcontainers_gallium::{} {{\n{body}        }}\n    }}\n",
                type_name(name)
            )
        } else {
            format!(
                "    /// The trait's owned structure, each object a handle `held` holds.\n    ///\n    /// None where a value is out of its range or names an object not held.\n    pub fn owned<{lifetime}G: Gallium>(&self, {held}: {lent}Held<G>) -> Option<{owned}> {{\n        Some(wcontainers_gallium::{} {{\n{body}        }})\n    }}\n",
                type_name(name)
            )
        };
        let _ = writeln!(self.rust, "{owned_from}{back}}}\n");
    }
}

/// Whether a structure is one the driver fills (G5), or held by value inside one: it goes back to Mesa too.
fn filled_or_held(name: &str) -> bool {
    crate::gallium::FILLED.iter().any(|filled| filled.structure == name) || crate::gallium_interface::HELD_IN_FILLED.contains(&name)
}

/// The flat value of one field of the trait's owned structure (`place` its Rust expression; inside a closure, the
/// element).
fn flat_value(field: &Field, place: &str, depth: usize) -> String {
    if depth < field.dims.len() {
        if matches!(field.kind, Kind::Number { value: None, .. } | Kind::Color) {
            return place.to_string();
        }
        let element = format!("element{depth}");
        return format!("{place}.map(|{element}| {})", flat_value(field, &element, depth + 1));
    }
    match &field.kind {
        Kind::Number { value: Some(_), .. } => format!("{place}.0"),
        Kind::Flag => format!("u8::from({place})"),
        Kind::Nested(inner) => format!("{}::of(&{place})", rust_flat(inner)),
        _ => place.to_string(),
    }
}

/// Whether a structure names any object or client memory (its flat copy lists keys).
pub(crate) fn names_objects(name: &str, header: &Header) -> bool {
    names_keys(&Kind::Nested(name.to_string()), header, &[])
}

/// Whether a field names any object or client memory (else its flat copy lists no keys); `inside`: the structures
/// around it, each entered once, so that a header whose structure holds itself ends.
fn names_keys(kind: &Kind, header: &Header, inside: &[&str]) -> bool {
    match kind {
        Kind::Object(_) | Kind::Memory(_) => true,
        Kind::Nested(inner) => {
            !inside.contains(&inner.as_str()) && fields(inner, header).is_ok_and(|fields| fields.iter().any(|field| names_keys(&field.kind, header, &[inside, &[inner.as_str()]].concat())))
        }
        _ => false,
    }
}

/// The statements listing one field's keys (`place` the field's Rust expression; inside a loop, a reference).
fn keys_of(field: &Field, place: &str, siblings: &[Field], depth: usize, out: &mut String) {
    let indent = "        ".to_string() + &"    ".repeat(depth);
    if depth < field.dims.len() {
        let element = format!("element{depth}");
        let from = if depth == 0 { format!("&{place}") } else { place.to_string() };
        let _ = writeln!(out, "{indent}for {element} in {from} {{");
        keys_of(field, &element, siblings, depth + 1, out);
        let _ = writeln!(out, "{indent}}}");
        return;
    }
    let value = if depth > 0 { format!("*{place}") } else { place.to_string() };
    match &field.kind {
        Kind::Object(kind) => {
            let _ = writeln!(out, "{indent}keys.object(ObjectKind::{kind}, {value});");
        }
        Kind::Memory(MemoryLength::IndexBytes) => {
            let _ = writeln!(out, "{indent}keys.memory({value}, 0, keys.index_bytes);");
        }
        Kind::Memory(MemoryLength::FromStart(size)) => {
            let sibling = |name: &str| siblings.iter().find(|field| field.c == name).map(|field| field.rust.clone()).unwrap_or_default();
            let _ = writeln!(out, "{indent}keys.memory({value}, 0, usize::try_from(self.{}).unwrap_or(usize::MAX));", sibling(size));
        }
        Kind::Nested(_) => {
            let _ = writeln!(out, "{indent}{place}.keys(keys);");
        }
        _ => {}
    }
}

/// Whether the owned structure of a flat copy can be refused: some field of it is a value the glue checks (a bit-field
/// past its width, a flag, an object, client memory) or a structure that can be refused. A structure not read refuses
/// (its failure is reported where it is written).
pub(crate) fn refuses(name: &str, header: &Header) -> bool {
    refuses_inside(name, header, &[])
}

/// `refuses`, `inside` the structures around it, each entered once, so that a header whose structure holds itself ends
/// (as `names_keys`).
fn refuses_inside(name: &str, header: &Header, inside: &[&str]) -> bool {
    let around = [inside, &[name]].concat();
    COUNTS.iter().any(|(structure, ..)| *structure == name) || fields(name, header).map_or(true, |fields| fields.iter().any(|field| owned_value(field, "self.x", &fields, 0, &|inner| !around.contains(&inner) && refuses_inside(inner, header, &around)).1))
}

/// The expression of one field's owned value (`place` its Rust expression; inside a closure, a reference), and whether
/// it can be refused (the expression then holds a `?`); `refusing` says whether a structure held by value can be.
fn owned_value(field: &Field, place: &str, siblings: &[Field], depth: usize, refusing: &dyn Fn(&str) -> bool) -> (String, bool) {
    if depth < field.dims.len() {
        // A plain array of numbers without a width to check is copied whole.
        if depth == 0 && matches!(field.kind, Kind::Number { bits: None, value: None, .. } | Kind::Color) {
            return (place.to_string(), false);
        }
        let element = format!("element{depth}");
        let (inner, inner_refuses) = owned_value(field, &element, siblings, depth + 1, refusing);
        if !inner_refuses {
            // (No element can be refused: each is made, a reference to it given.)
            return (format!("{place}.each_ref().map(|{element}| {inner})"), false);
        }
        // (`each` takes each element's value or its refusal.)
        let made = match inner.strip_suffix('?') {
            Some(fallible) => fallible.to_string(),
            None => format!("Some({inner})"),
        };
        let from = if depth == 0 { format!("&{place}") } else { place.to_string() };
        return (format!("each({from}, |{element}| {made})?"), true);
    }
    let value = if depth > 0 { format!("*{place}") } else { place.to_string() };
    match &field.kind {
        Kind::Number { rust, bits: Some(bits), value: declared } if !rust.starts_with('i') && *bits < 64 => match declared {
            Some(ty) => (format!("wcontainers_gallium::{ty}(within({value}, {bits})?)"), true),
            None => (format!("within({value}, {bits})?"), true),
        },
        Kind::Number { value: Some(ty), .. } => (format!("wcontainers_gallium::{ty}({value})"), false),
        Kind::Number { .. } | Kind::Color => (value, false),
        Kind::Flag => (format!("flag({value})?"), true),
        Kind::Object(kind) => (format!("held.{}({value})?", crate::names::snake_case(kind)), true),
        Kind::Memory(MemoryLength::IndexBytes) => (format!("held.memory({value}, 0, held.index_bytes)?"), true),
        Kind::Memory(MemoryLength::FromStart(size)) => {
            let sibling = |name: &str| siblings.iter().find(|field| field.c == name).map(|field| field.rust.clone()).unwrap_or_default();
            (format!("held.memory({value}, 0, usize::try_from(self.{}).unwrap_or(usize::MAX))?", sibling(size)), true)
        }
        Kind::Nested(inner) if refusing(inner) => (format!("{place}.owned(held)?"), true),
        Kind::Nested(_) => (format!("{place}.owned(held)"), false),
    }
}

/// The C statements copying one field into its flat copy (`from` and `to` its C expressions, `indent` how deep the
/// loops around it go, which also names their indices); each line that copies a flag is also added to `flags`.
fn c_copy(field: &Field, from: &str, to: &str, header: &Header, indent: usize, out: &mut String, flags: &mut Vec<String>) -> Result<(), String> {
    c_copy_at(field, from, to, header, 0, indent, out, flags)
}

#[expect(clippy::too_many_arguments, reason = "c_copy's arguments and the dimension reached, passed down each nested copy")]
fn c_copy_at(field: &Field, from: &str, to: &str, header: &Header, dim: usize, indent: usize, out: &mut String, flags: &mut Vec<String>) -> Result<(), String> {
    let pad = "    ".repeat(indent + 1);
    if dim < field.dims.len() {
        let index = format!("i{indent}");
        let _ = writeln!(out, "{pad}for (unsigned {index} = 0; {index} < {}; {index}++) {{", field.dims[dim]);
        c_copy_at(field, &format!("{from}[{index}]"), &format!("{to}[{index}]"), header, dim + 1, indent + 1, out, flags)?;
        let _ = writeln!(out, "{pad}}}");
        return Ok(());
    }
    match &field.kind {
        Kind::Number { .. } => {
            let _ = writeln!(out, "{pad}{to} = {from};");
        }
        Kind::Flag => {
            let line = format!("{pad}{to} = {from};");
            let _ = writeln!(out, "{line}");
            flags.push(line);
        }
        Kind::Object(kind) => {
            // (An object is named by the key C keeps beside Mesa's object of it, serve.c's `wc_key_of_*`; none is 0.)
            if crate::gallium_serve::is_counted(kind) {
                let _ = writeln!(out, "{pad}{to} = wc_key_of_{}({from});", crate::names::snake_case(kind));
            } else {
                return Err(format!("an object of {kind}: no key C keeps of it"));
            }
        }
        Kind::Memory(_) => {
            let _ = writeln!(out, "{pad}{to} = (uintptr_t){from};");
        }
        Kind::Color => {
            // (By address on both sides: a color is Mesa's union one way and the flat form's words the other.)
            let _ = writeln!(out, "{pad}memcpy(&{to}, &{from}, sizeof {to});");
        }
        Kind::Nested(inner) if header.unions.contains(inner) => {
            // A union: the one member the structure around it selects, the others left zero.
            let UnionSelected { none, conditions, otherwise, .. } = UNION_SELECTED.iter().find(|rule| rule.union == inner).ok_or_else(|| format!("{inner}: a union no rule of UNION_SELECTED says the member of"))?;
            // (Its conditions read the flat copy's fields, copied before it: C decides from its copy, never from Mesa's
            // structure read again.)
            let around = to.strip_suffix(field.c.as_str()).ok_or_else(|| format!("{to}: not the field {}", field.c))?;
            let source = from.strip_suffix(field.c.as_str()).ok_or_else(|| format!("{from}: not the field {}", field.c))?;
            // (An object a condition reads is read from Mesa's structure once, here: its key and the member selected both
            // come from that one read, so a pointer Mesa changes meanwhile, even to none, is never read twice. The
            // structure's own copy of the field is left to this line: see `read_by_union`.)
            if let Some(object) = object_read(conditions) {
                let outer = inner.rsplit_once('.').map(|(outer, _)| outer).ok_or_else(|| format!("{inner}: an object condition in a union outside a structure"))?;
                let Some(Kind::Object(kind)) = fields(outer, header)?.into_iter().find(|sibling| sibling.c == object).map(|sibling| sibling.kind) else {
                    return Err(format!("{inner}: its condition reads {object}, which is no object of {outer}"));
                };
                let base = HANDLE_KINDS.iter().find(|(_, handle)| *handle == kind).map(|(base, _)| *base).ok_or_else(|| format!("{kind}: no C type"))?;
                let _ = writeln!(out, "{pad}const {base} *read_{object} = {source}{object};");
                let _ = writeln!(out, "{pad}{around}{object} = wc_key_of_{}(read_{object});", crate::names::snake_case(kind));
            }
            let members = fields(inner, header)?;
            let member = |name: &str| members.iter().find(|member| member.c == name).ok_or_else(|| format!("{inner}: no member {name}"));
            // (Where the structure around it selects no member, none is read: every member stays zero.)
            if let Some(none) = none {
                let _ = writeln!(out, "{pad}if ({around}{none}) {{\n{pad}    /* No member selected: none read, each left zero. */");
            }
            for (at, (condition, name)) in conditions.iter().enumerate() {
                let opening = if at == 0 && none.is_none() { "if" } else { "} else if" };
                // (A condition on an object the structure names reads that field of Mesa's structure: see OBJECT_CONDITION.)
                let condition = condition.strip_prefix(OBJECT_CONDITION).map_or_else(|| format!("{around}{condition}"), |object| format!("read_{object}"));
                let _ = writeln!(out, "{pad}{opening} ({condition}) {{");
                c_copy(member(name)?, &format!("{from}.{name}"), &format!("{to}.{name}"), header, indent + 1, out, flags)?;
            }
            let _ = writeln!(out, "{pad}}} else {{");
            c_copy(member(otherwise)?, &format!("{from}.{otherwise}"), &format!("{to}.{otherwise}"), header, indent + 1, out, flags)?;
            let _ = writeln!(out, "{pad}}}");
        }
        Kind::Nested(inner) => {
            for nested in fields(inner, header)?.iter().filter(|nested| !read_by_union(inner, nested, header)) {
                c_copy(nested, &format!("{from}.{}", nested.c), &format!("{to}.{}", nested.c), header, indent, out, flags)?;
            }
        }
    }
    Ok(())
}

/// The member of a union a served structure holds that the structure around it selects, as Mesa's header says.
///
/// The glue copies that member alone; the others stay zero, as the trait says.
struct UnionSelected {
    /// The union.
    union: &'static str,
    /// A condition on the structure around it (C, of its fields) under which it selects no member, first.
    none: Option<&'static str>,
    /// Each condition on the structure around it (C, of its fields) with the member it selects, in order. A condition
    /// that starts with OBJECT_CONDITION reads an object a field of Mesa's structure names (C, from that field).
    conditions: &'static [(&'static str, &'static str)],
    /// The member selected where no condition holds.
    otherwise: &'static str,
}

/// What starts a union's condition on an object its structure names (UnionSelected): `*field->member`.
///
/// The field naming the object is read from Mesa's structure once, where the union is copied, and both its key and the
/// condition come from that read (`read_field->member`): whatever Mesa does to the field meanwhile, the member selected
/// is that of the object whose key the copy holds, and no pointer is read twice (none is read where the key is 0).
const OBJECT_CONDITION: &str = "*";

/// The object field a union's conditions read (`resource` of `*resource->target`), if any.
fn object_read(conditions: &[(&str, &str)]) -> Option<String> {
    conditions.iter().find_map(|(condition, _)| condition.strip_prefix(OBJECT_CONDITION).and_then(|object| object.split_once("->")).map(|(field, _)| field.to_string()))
}

/// Whether a field of a structure is an object a union of the same structure reads in a condition: the union's copy
/// copies its key, from the one read of it, so the structure's copy leaves it out.
fn read_by_union(structure: &str, field: &Field, header: &Header) -> bool {
    matches!(field.kind, Kind::Object(_))
        && UNION_SELECTED.iter().any(|rule| rule.union.rsplit_once('.').is_some_and(|(outer, _)| outer == structure) && header.unions.iter().any(|union| union == rule.union) && object_read(rule.conditions).as_deref() == Some(field.c.as_str()))
}

/// Each union a served structure holds, with the member selected.
const UNION_SELECTED: &[UnionSelected] = &[
    // (No resource: Mesa's st_atom_image.c:74 and :89 zero the whole view, so none is selected. A view of a texture reads
    // `tex`; of a buffer, `tex2d_from_buf` where its access says PIPE_IMAGE_ACCESS_TEX2D_FROM_BUFFER, else `buf`: llvmpipe's
    // lp_jit.c:633 to 669, the reader of all three. The target is the resource's as the driver made it.)
    UnionSelected { union: "pipe_image_view.u", none: Some("resource == 0"), conditions: &[("*resource->target != PIPE_BUFFER", "tex"), ("access & PIPE_IMAGE_ACCESS_TEX2D_FROM_BUFFER", "tex2d_from_buf")], otherwise: "buf" },
    // ("true if union is tex2d_from_buf", p_state.h:510; a view of a buffer reads `buf`, llvmpipe_create_sampler_view
    // and st_sampler_view.c alike; any other view `tex`.)
    UnionSelected { union: "pipe_sampler_view.u", none: None, conditions: &[("is_tex2d_from_buf", "tex2d_from_buf"), ("target == PIPE_BUFFER", "buf")], otherwise: "tex" },
    // ("If has_user_indices, use index.user, else use index.resource", p_state.h:896; "if 0, the draw is not indexed",
    // :870, and st/mesa then leaves the union unwritten, main/draw.c:1153 to 1171.)
    UnionSelected { union: "pipe_draw_info.index", none: Some("index_size == 0"), conditions: &[("has_user_indices", "user")], otherwise: "resource" },
    // (`is_user_buffer` selects `user`, p_state.h's pipe_vertex_buffer, else `resource`. `user` is client memory the trait
    // does not carry, so a user buffer selects no member the glue reads: its resource is none.)
    UnionSelected { union: "pipe_vertex_buffer.buffer", none: Some("is_user_buffer"), conditions: &[], otherwise: "resource" },
];

/// Each count a served structure holds of an array of its own: structure, count, array.
///
/// The owned structure is refused where the count is past the array's length, so no implementation reads entries Mesa
/// does not have.
pub(crate) const COUNTS: &[(&str, &str, &str)] = &[
    // ("multiple color buffers for multiple render targets", p_state.h:442: nr_cbufs of the PIPE_MAX_COLOR_BUFS cbufs.)
    ("pipe_framebuffer_state", "nr_cbufs", "cbufs"),
    // (p_state.h:281 to 291: num_outputs of the PIPE_MAX_SO_OUTPUTS outputs.)
    ("pipe_stream_output_info", "num_outputs", "output"),
    // (p_state.h:940 to 941: num_window_rectangles of the PIPE_MAX_WINDOW_RECTANGLES window_rectangles.)
    ("pipe_blit_info", "num_window_rectangles", "window_rectangles"),
];

/// The rows of `rows` (as COUNTS) for structure `name` that name a count or an array it has not, each as a failure.
fn counts_missing(name: &str, fields: &[Field], rows: &[(&str, &str, &str)]) -> Vec<String> {
    let has = |wanted: &str| fields.iter().any(|field| field.c == wanted);
    rows.iter().filter(|(structure, count, array)| *structure == name && !(has(count) && has(array))).map(|(structure, count, array)| format!("COUNTS: {structure} has no field {count} or {array}")).collect()
}

/// Writes flat.h, flat.c (the flattening functions) and flat.rs for the structures the trait layer wrote.
pub fn generate(header: &Header, written: &BTreeSet<String>, values: &crate::gallium_values::Values, crate_folder: &Path) -> Result<String, String> {
    let mut taken = BTreeSet::new();
    let mut nested: Vec<String> = crate::gallium_serve::served_structures().into_iter().map(str::to_string).collect();
    while let Some(name) = nested.pop() {
        if taken.insert(name.clone()) {
            nested.extend(fields(&name, header)?.into_iter().filter_map(|field| match field.kind {
                Kind::Nested(inner) => Some(inner),
                _ => None,
            }));
        }
    }
    let served: BTreeSet<&str> = crate::gallium_serve::served_structures().into_iter().collect();
    let mut writer = Writer { header, taken, done: BTreeSet::new(), c_types: String::new(), rust: String::new(), failures: Vec::new() };
    for name in written {
        writer.structure(name);
    }
    // The flattening functions, one per structure a pointer takes by pointer (the named ones: an inner structure or a
    // union is copied inside the function of the structure holding it).
    let mut functions = String::new();
    // Each copy function's opening and the lines in it that copy a flag (`flag_plants`).
    let mut flag_copies: Vec<(String, Vec<String>)> = Vec::new();
    let mut sizes = String::new();
    let mut size_names = Vec::new();
    for name in &writer.done {
        let _ = writeln!(sizes, "        case {}: return sizeof(struct {});", size_names.len(), c_flat(name));
        size_names.push(name.clone());
        if name.contains('.') {
            continue;
        }
        let fields = fields(name, header)?;
        // A structure the driver fills only goes to Mesa (its `_to` below), and one no served pointer takes is copied by
        // nothing: no copy from Mesa.
        if !filled_or_held(name) && served.contains(name.as_str()) {
            let mut body = String::new();
            let mut flags = Vec::new();
            for field in fields.iter().filter(|field| !read_by_union(name, field, header)) {
                c_copy(field, &format!("in->{}", field.c), &format!("out->{}", field.c), header, 0, &mut body, &mut flags)?;
            }
            flag_copies.push((format!("void {}_from(", c_flat(name)), flags));
            let _ = writeln!(functions, "void {}_from(const struct {name} *in, struct {} *out)\n{{\n    memset(out, 0, sizeof *out);\n{body}}}\n", c_flat(name), c_flat(name));
        }
        if back_copied(name, header, &served) {
            let mut back = String::new();
            let mut flags = Vec::new();
            for field in &fields {
                c_copy(field, &format!("in->{}", field.c), &format!("out->{}", field.c), header, 0, &mut back, &mut flags)?;
            }
            flag_copies.push((format!("void {}_to(", c_flat(name)), flags));
            let _ = writeln!(functions, "void {}_to(const struct {} *in, struct {name} *out)\n{{\n{back}}}\n", c_flat(name), c_flat(name));
        }
    }
    let (layout_cases, field_rows, left_rows, field_count) = field_layouts(header, &writer.done)?;
    if !writer.failures.is_empty() {
        return Err(format!("GALLIUM GLUE FAILED {}:\n  {}", writer.failures.len(), writer.failures.join("\n  ")));
    }
    let direct = crate_folder.join("implementation").join("direct");
    std::fs::create_dir_all(&direct).map_err(|error| error.to_string())?;
    let write = |path: std::path::PathBuf, text: &str| std::fs::write(&path, text).map_err(|error| format!("{}: {error}", path.display()));
    let mut prototypes = String::new();
    for name in writer.done.iter().filter(|name| !name.contains('.') && !filled_or_held(name) && served.contains(name.as_str())) {
        let _ = writeln!(prototypes, "void {}_from(const struct {name} *in, struct {} *out);", c_flat(name), c_flat(name));
    }
    write(
        direct.join("flat.h"),
        &format!("{HEADER_C}/* Mesa's structures as the glue copies them: no bit-field, no union, every object its address. */\n#ifndef WC_GALLIUM_FLAT_H\n#define WC_GALLIUM_FLAT_H\n\n#include <stddef.h>\n#include <stdint.h>\n\n{}\n/* The key C keeps beside Mesa's object of each counted kind (serve.c), by which a flat copy names it; 0 for none. */\n{}\n/* Each structure Mesa passes, flattened (flat.c). */\n{}\n#endif\n", writer.c_types, crate::gallium_serve::key_declarations(header), writer.done.iter().filter(|name| !name.contains('.')).map(|name| { let back = if back_copied(name, header, &served) { format!("void {}_to(const struct {} *in, struct {name} *out);\n", c_flat(name), c_flat(name)) } else { String::new() }; let from = if filled_or_held(name) || !served.contains(name.as_str()) { String::new() } else { format!("void {}_from(const struct {name} *in, struct {} *out);\n", c_flat(name), c_flat(name)) }; format!("struct {name};\n{from}{back}") }).collect::<String>()),
    )?;
    let flat_c = format!("{HEADER_C}/* Each structure Mesa passes, copied into its flat form; and each flat form's size, which the Rust side checks. */\n#include <string.h>\n\n#include \"pipe/p_context.h\"\n#include \"pipe/p_defines.h\"\n#include \"pipe/p_screen.h\"\n#include \"pipe/p_state.h\"\n#include \"util/u_transfer_helper.h\"\n#include \"util/blend.h\"\n#include \"compiler/shader_enums.h\"\n\n#include \"flat.h\"\n\n{prototypes}\nsize_t wc_flat_size(unsigned which);\nsize_t wc_flat_layout(unsigned which, unsigned what);\nint64_t wc_value(unsigned which);\n\n{functions}size_t wc_flat_size(unsigned which)\n{{\n    switch (which) {{\n{sizes}        default: return 0;\n    }}\n}}\n\n/* Field `which` of FIELDS in flat.rs: `what` 0 its offset in the flat form, 1 its size there, 2 its offset in Mesa's\n * structure (from the structure holding it, for a nested one), 3 its size there; a bit-field's Mesa offset and size are\n * WC_BIT_FIELD (no offsetof); a field not listed, WC_NO_FIELD. */\n#define WC_BIT_FIELD ((size_t)-1)\n#define WC_NO_FIELD ((size_t)-2)\nsize_t wc_flat_layout(unsigned which, unsigned what)\n{{\n    switch (which * 4 + what) {{\n{layout_cases}        default: return WC_NO_FIELD;\n    }}\n}}\n\n/* Value `which` of values() in flat.rs, as C computes it from Mesa's headers. */\nint64_t wc_value(unsigned which)\n{{\n    switch (which) {{\n{}        default: return INT64_MIN;\n    }}\n}}\n", crate::gallium_values::c_cases(values));
    write(direct.join("flat.c"), &flat_c)?;
    let mut size_checks = String::new();
    for (at, name) in size_names.iter().enumerate() {
        let _ = writeln!(size_checks, "    ({at}, core::mem::size_of::<{}>()),", rust_flat(name));
    }
    let flat_rs = format!("{HEADER_RUST}//! Mesa's structures as the glue's C copies them (flat.h): mirrors with C's layout (no bit-field, no union, each\n//! object its key), the keys and client memory each names, and the trait's owned structure made from each.\n\nuse wcontainers_gallium::Gallium;\n\nuse crate::FieldLayout;\nuse crate::held::{{Held, Keys, ObjectKind, counting, each, flag, within}};\n\n{}/// Each flat form's index in flat.c's `wc_flat_size` and its size in Rust.\npub const SIZES: &[(u32, usize)] = &[\n{size_checks}];\n\n/// Every field of every flat form, in flat.c's `wc_flat_layout` order: its Mesa structure, its name, its offset and size\n/// in the Rust mirror, its width if Mesa declares it a bit-field, and whether its size in Mesa is its size here (a\n/// number, a flag, an object, client memory or a color; not a structure, flattened, nor a bit-field), or at least its\n/// size there (an enumeration, which Mesa may pack).\npub const FIELDS: &[FieldLayout] = &[\n{field_rows}];\n\n/// The fields of Mesa's structures the flat forms do not carry (`FIELDS_LEFT_OUT` of the generator, each with its reason\n/// in interface.rs): with FIELDS, every field of each structure.\npub const LEFT_OUT: &[(&str, &str)] = &[\n{left_rows}];\n\n/// Every declared value of the trait (values.rs) with its C name, in flat.c's `wc_value` order.\npub fn values() -> Vec<(&'static str, i64)> {{\n    vec![\n{}    ]\n}}\n", writer.rust, crate::gallium_values::rust_list(values));
    write(direct.join("flat.rs"), &flat_rs)?;
    write(direct.join("implementation.rs"), &format!("{HEADER_RUST}{}", include_str!("../templates/gallium/implementation.rs")))?;
    std::fs::create_dir_all(direct.join("tests")).map_err(|error| error.to_string())?;
    write(direct.join("held.rs"), &format!("{HEADER_RUST}{}", include_str!("../templates/gallium/held.rs")))?;
    write(direct.join("registry.rs"), &format!("{HEADER_RUST}{}", include_str!("../templates/gallium/registry.rs")))?;
    let (serve_rust, serve_c, table_h, served) = crate::gallium_serve::generate(header, values)?;
    write(direct.join("serve.rs"), &serve_rust)?;
    write(direct.join("serve.c"), &serve_c)?;
    write(direct.join("table.h"), &table_h)?;
    let (fills_c, fills_rust) = caller_fills(header)?;
    let (resource_c, resource_rust) = resource_fills(header)?;
    let (caps_c, _) = caps_filled(header)?;
    let (programs_c, programs_rust) = program_fills(header)?;
    // (Each structure with a flattening function: `served` here is the serving glue's report, so the structures are asked
    // again.)
    let served_structures: BTreeSet<&str> = crate::gallium_serve::served_structures().into_iter().collect();
    let copied: Vec<&String> = writer.done.iter().filter(|name| !name.contains('.') && !filled_or_held(name) && served_structures.contains(name.as_str())).collect();
    let (flat_c_filled, flat_rust_filled, flat_report) = flat_filled(header, &copied)?;
    write(direct.join("caller.c"), &format!("{HEADER_C}{}", include_str!("../templates/gallium/caller.c").replace("/* FUZZ FILLED */\n", &fuzz_fills(header, &copied)?).replace("/* FILLED */\n", &fills_c).replace("/* CAPS FILLED */\n", &caps_c).replace("/* RESOURCE FILLED */\n", &resource_c).replace("/* PROGRAMS FILLED */\n", &programs_c).replace("/* FLAT FILLED */\n", &flat_c_filled)))?;
    write(direct.join("tests").join("served.rs"), &format!("{HEADER_RUST}{}", include_str!("../templates/gallium/served.rs").replace("// FILLED\n", &fills_rust).replace("// RESOURCE FILLED\n", &resource_rust).replace("// PROGRAMS FILLED\n", &programs_rust).replace("// FLAT FILLED\n", &flat_rust_filled)))?;
    // The plant list goes beside the crates written, never into a crate: only source is kept in the repository.
    let plants = crate_folder.ancestors().nth(2).ok_or("the crate's folder is under <out>/crates")?.join("plants");
    std::fs::create_dir_all(&plants).map_err(|error| error.to_string())?;
    let caps = caps_plants(&flat_c, &flat_rs, &serve_c, &serve_rust)?;
    write(plants.join("gallium-caps.txt"), &caps)?;
    let flags = flag_plants(&flat_c, &flat_rs, &flag_copies)?;
    write(plants.join("gallium-flags.txt"), &flags)?;
    let cleanup = format!("{CLEANUP_PLANTS_HEAD}{}", crate::plants::cleanups("crates/gallium/implementation/direct/serve.c", &serve_c)?);
    write(plants.join("gallium-cleanup.txt"), &cleanup)?;
    write(direct.join("build.rs"), &format!("{HEADER_RUST}{}", include_str!("../templates/gallium/build.rs")))?;
    write(direct.join("Cargo.toml"), include_str!("../templates/gallium/direct.toml"))?;
    write(direct.join("tests").join("layouts.rs"), &format!("{HEADER_RUST}{}", include_str!("../templates/gallium/layouts.rs")))?;
    write(direct.join("tests").join("linked.rs"), &format!("{HEADER_RUST}{}", include_str!("../templates/gallium/linked.rs")))?;
    std::fs::create_dir_all(direct.join("tests").join("clang_layouts")).map_err(|error| error.to_string())?;
    write(direct.join("tests").join("clang_layouts").join("mod.rs"), &format!("{HEADER_RUST}{}", include_str!("../templates/gallium/clang_layouts.rs")))?;
    std::fs::create_dir_all(direct.join("tests").join("own_process")).map_err(|error| error.to_string())?;
    write(direct.join("tests").join("own_process").join("mod.rs"), &format!("{HEADER_RUST}{}", include_str!("../templates/own_process.rs")))?;
    let counted: Vec<&str> = COUNTED.to_vec();
    Ok(crate::plants::reported("gallium-caps", &caps) + &crate::plants::reported("gallium-flags", &flags) + &crate::plants::reported("gallium-cleanup", &cleanup) + &flat_report + &format!("GALLIUM GLUE: {} flat structures ({} with a flattening function), {field_count} fields; counted kinds {}\n{served}", writer.done.len(), writer.done.iter().filter(|name| !name.contains('.')).count(), counted.join(" ")))
}

/// Whether flat.c copies a structure's flat form back into Mesa's (`_to`): one the driver fills (Mesa reads it from the
/// implementation), and every plain one Mesa passes, whose copy back the plain copies' test holds to its copy from Mesa
/// (the calling glue's way, an implementation's structure to Mesa's).
fn back_copied(name: &str, header: &Header, served: &BTreeSet<&str>) -> bool {
    crate::gallium::FILLED.iter().any(|filled| filled.structure == name) || (!filled_or_held(name) && served.contains(name) && plain(name, header))
}

/// Whether a structure's flat copy holds numbers, flags and colors alone, through structures held by value (no object,
/// client memory or union): its copy and its owned structure need nothing but its own values.
fn plain(name: &str, header: &Header) -> bool {
    fields(name, header).is_ok_and(|fields| {
        fields.iter().all(|field| match &field.kind {
            Kind::Number { .. } | Kind::Flag | Kind::Color => true,
            Kind::Nested(inner) => !header.unions.contains(inner) && plain(inner, header),
            Kind::Object(_) | Kind::Memory(_) => false,
        })
    })
}

/// For the fuzzing test: caller.c's `wc_fuzz_<structure>` for each plain structure Mesa passes (numbers and flags
/// alone), each field a value the fuzzer draws (`gallium_interface::fuzz_filled`). Unused ones are kept: which the
/// fuzzer's hand-written calls use is theirs.
fn fuzz_fills(header: &Header, copied: &[&String]) -> Result<String, String> {
    let mut c = String::from("/* Each plain structure Mesa passes filled as the fuzzer draws it (written by the generator). */\n");
    for name in copied.iter().filter(|name| plain(name, header)) {
        let assignments = crate::gallium_interface::fuzz_filled(header, name, "in->")?;
        let _ = writeln!(c, "static __attribute__((unused)) void wc_fuzz_{name}(struct wc_fuzz *f, struct {name} *in)\n{{\n    memset(in, 0, sizeof *in);\n{assignments}}}\n");
    }
    Ok(c)
}

/// For the plain copies' test: caller.c's `wc_caller_flat_filled`, which fills each plain structure Mesa passes for a
/// seed of `filled_seeded` and copies it by its flat.c function into the test's bytes; served.rs's FLAT_FILLED (each
/// case with the owned structure it must reach the trait as) and `flat_filled_owned` (each case's owned structure made
/// by flat.rs); and the report's line. A structure `filled_seeded` cannot fill is named in the report as left out.
fn flat_filled(header: &Header, copied: &[&String]) -> Result<(String, String, String), String> {
    let seeds = crate::gallium_interface::NARROW_SEEDS + 1;
    let mut c = "/* Each plain structure Mesa passes (numbers and flags alone) filled for a seed of the generator's filled_seeded and\n * copied by its flat.c function into `flat`, `room` bytes of the test's (tests/served.rs's FLAT_FILLED says what each must\n * reach the trait as), then copied back by its flat.c `_to` into a structure of Mesa's, which must equal the one filled:\n * 0, 2 where the copy back differs, or 1 where `room` is short or no case is `which` and `seed` (a seed past the SEEDS\n * seeds is none). */\nint wc_caller_flat_filled(unsigned which, unsigned seed, uint8_t *flat, size_t room);\nint wc_caller_flat_filled(unsigned which, unsigned seed, uint8_t *flat, size_t room)\n{\n    if (seed >= SEEDS)\n        return 1;\n    switch (which * SEEDS + seed) {\n".replace("SEEDS", &seeds.to_string());
    let mut cases = String::from("/// Each case of caller.c's `wc_caller_flat_filled`: the structure, its number, the seed, and the owned structure it must\n/// reach the trait as (its Debug text), every field the value caller.c set.\nconst FLAT_FILLED: &[(&str, u32, u32, &str)] = &[\n");
    let mut owned = String::from("/// The owned structure flat.rs makes of case `which`'s flat copy in `bytes`, as its Debug text; none for no case.\nfn flat_filled_owned(which: u32, bytes: &[u8]) -> Option<String> {\n    use wcontainers_gallium_direct::flat;\n    let held = wcontainers_gallium_direct::held::Held::<Recording>::new();\n    match which {\n");
    let (mut which, mut left) = (0_u32, Vec::new());
    for name in copied {
        if !plain(name, header) {
            continue;
        }
        // (Past every value the other fillings take.)
        let mut text = String::new();
        let mut expected = Vec::new();
        let mut failed = None;
        for seed in 0..seeds {
            let mut counter = 9000_u64;
            match crate::gallium_interface::filled_seeded(header, name, "in.", &mut counter, seed) {
                Ok((assignments, debug, _)) => {
                    let indented: String = assignments.lines().map(|line| format!("    {line}\n")).collect();
                    let flat = c_flat(name);
                    let _ = writeln!(text, "    case {}: {{\n        struct {name} in;\n        struct {flat} out;\n        memset(&in, 0, sizeof in);\n{indented}        if (room < sizeof out)\n            return 1;\n        {flat}_from(&in, &out);\n        memcpy(flat, &out, sizeof out);\n        struct {name} back;\n        memset(&back, 0, sizeof back);\n        {flat}_to(&out, &back);\n        return memcmp(&in, &back, sizeof in) == 0 ? 0 : 2;\n    }}", which * seeds + seed);
                    expected.push(if refuses(name, header) { format!("Some({debug})") } else { debug });
                }
                Err(problem) => {
                    failed = Some(problem);
                    break;
                }
            }
        }
        if let Some(problem) = failed {
            left.push(format!("{name} ({problem})"));
            continue;
        }
        c.push_str(&text);
        for (seed, debug) in expected.iter().enumerate() {
            let _ = writeln!(cases, "    ({name:?}, {which}, {seed}, {debug:?}),");
        }
        let _ = writeln!(owned, "        {which} => Some(format!(\"{{:?}}\", read_flat::<flat::{}>(bytes).owned(&held))),", rust_flat(name));
        which += 1;
    }
    c.push_str("    default:\n        return 1;\n    }\n}\n");
    cases.push_str("];\n\n");
    owned.push_str("        _ => None,\n    }\n}\n");
    let report = format!("FLAT FILLED: {which} plain structures, {seeds} seeds each; left out {}{}\n", left.len(), left.iter().map(|line| format!("\n  {line}")).collect::<String>());
    Ok((c, cases + &owned, report))
}

/// The served states the hostile caller's first case makes, each filled field by field: (the C function, its
/// parameter, the structure, how many it fills, the method and argument the trait receives them as).
const FILLED_STATES: &[(&str, &str, &str, usize, &str)] = &[
    ("filled_blend", "blend", "pipe_blend_state", 1, "create_blend_state arg1"),
    ("filled_depth_stencil_alpha", "dsa", "pipe_depth_stencil_alpha_state", 1, "create_depth_stencil_alpha_state arg1"),
    ("filled_rasterizer", "rasterizer", "pipe_rasterizer_state", 1, "create_rasterizer_state arg1"),
    ("filled_sampler_first", "sampler", "pipe_sampler_state", 1, "create_sampler_state arg1"),
    ("filled_sampler_second", "sampler", "pipe_sampler_state", 1, "create_sampler_state arg1"),
    ("filled_vertex_elements", "elements", "pipe_vertex_element", 2, "create_vertex_elements_state arg2"),
    ("filled_blend_color", "color", "pipe_blend_color", 1, "set_blend_color arg1"),
    ("filled_stencil_ref", "stencil", "pipe_stencil_ref", 1, "set_stencil_ref ref_"),
    ("filled_clip_state", "clip", "pipe_clip_state", 1, "set_clip_state arg1"),
    ("filled_poly_stipple", "stipple", "pipe_poly_stipple", 1, "set_polygon_stipple arg1"),
    // (caller.c sets the scissors from slot 5 and the viewports from slot 6, each first slot a value of its own.)
    ("filled_scissors", "scissors", "pipe_scissor_state", 2, "set_scissor_states start_slot 5 arg3"),
    ("filled_viewports", "viewports", "pipe_viewport_state", 2, "set_viewport_states start_slot 6 arg3"),
];

/// The hostile caller's filling functions (caller.c) and the calls the implementation must receive for them
/// (tests/served.rs's `FILLED`): every field the trait carries a value of its own, stated in full.
fn caller_fills(header: &Header) -> Result<(String, String), String> {
    let mut c = String::from("/* Every field the trait carries of each served state set to a value of its own (written by the generator, which\n * states in tests/served.rs the owned structure each must reach the implementation as). */\n");
    let mut rust = String::from("/// The calls the first case's states must reach the implementation as, in full: every field caller.c's `filled_*`\n/// sets, with the value it sets.\nconst FILLED: &[&str] = &[\n");
    let mut counter = 0_u64;
    for (function, parameter, structure, count, call) in FILLED_STATES {
        let mut body = String::new();
        let mut debugs = Vec::new();
        for at in 0..*count {
            let path = if *count == 1 { format!("{parameter}->") } else { format!("{parameter}[{at}].") };
            let (assignments, debug, _) = crate::gallium_interface::filled(header, structure, &path, &mut counter)?;
            body.push_str(&assignments);
            debugs.push(debug);
        }
        let (declared, size) = if *count == 1 { (format!("struct {structure} *{parameter}"), format!("sizeof *{parameter}")) } else { (format!("struct {structure} {parameter}[{count}]"), format!("{count} * sizeof {parameter}[0]")) };
        let _ = writeln!(c, "static void {function}({declared})\n{{\n    memset({parameter}, 0, {size});\n{body}}}\n");
        let received = if *count == 1 { debugs.join("") } else { format!("[{}]", debugs.join(", ")) };
        let _ = writeln!(rust, "    {:?},", format!("{call} {received}"));
    }
    rust.push_str("];\n");
    Ok((c, rust))
}

/// The plain data beside a program, each structure that carries one (C function, Rust constant, structure).
const PROGRAM_FILLS: &[(&str, &str, &str)] = &[("filled_shader_state", "SHADER_FILLED", "pipe_shader_state"), ("filled_compute_state", "COMPUTE_FILLED", "pipe_compute_state")];

/// The hostile caller's plain data beside a program, each field the trait carries a value of its own.
///
/// caller.c's `filled_shader_state` and `filled_compute_state` (which leave the program to their caller), and the owned
/// structure each must reach the implementation as (tests/served.rs's `SHADER_FILLED` and `COMPUTE_FILLED`).
fn program_fills(header: &Header) -> Result<(String, String), String> {
    // (Past every value the resource template takes.)
    let mut counter = 7000_u64;
    let mut c = String::from("/* The plain data beside a program with every field the trait carries set to a value of its own (written by the\n * generator, which states in tests/served.rs the structure the implementation must receive); the program is the\n * caller's to set. */\n");
    let mut rust = String::new();
    for (function, constant, structure) in PROGRAM_FILLS {
        let (assignments, debug, _) = crate::gallium_interface::filled(header, structure, "state->", &mut counter)?;
        let _ = writeln!(c, "static void {function}(struct {structure} *state)\n{{\n    memset(state, 0, sizeof *state);\n{assignments}}}\n");
        let _ = writeln!(rust, "/// The `{structure}` caller.c's `{function}` fills, as the implementation must receive it.\nconst {constant}: &str = {debug:?};\n");
    }
    Ok((c, rust))
}

/// The hostile caller's resource template, every field the trait carries a value of its own (`filled_resource`), and
/// its check that a resource made from it holds those values (`resource_as_templated`, each check numbered, the number
/// its status); and served.rs's `RESOURCE_FILLED` (the call the implementation must receive).
fn resource_fills(header: &Header) -> Result<(String, String), String> {
    // (Past every value the first case's states take, so no two fields of the two share one.)
    let mut counter = 5000_u64;
    let (assignments, debug, _) = crate::gallium_interface::filled(header, "pipe_resource", "templat->", &mut counter)?;
    let mut c = format!("/* A resource template with every field the trait carries set to a value of its own (written by the generator, which\n * states in tests/served.rs the template the implementation must receive). */\nstatic void filled_resource(struct pipe_resource *templat)\n{{\n    memset(templat, 0, sizeof *templat);\n{assignments}}}\n\n/* 0 when a resource made from filled_resource's template holds every value it set, else the number of the first it\n * does not, in the order of filled_resource's assignments. */\nstatic int resource_as_templated(const struct pipe_resource *made)\n{{\n    int status = 0;\n");
    let mut number = 0_usize;
    for line in assignments.lines() {
        if let Some((place, value)) = line.trim().strip_suffix(';').and_then(|statement| statement.split_once(" = ")) {
            number += 1;
            let made = place.replacen("templat->", "made->", 1);
            let _ = writeln!(c, "    if (status == 0 && {made} != {value})\n        status = {number};");
        }
    }
    c.push_str("    return status;\n}\n\n");
    let rust = format!("/// The call a resource made from caller.c's `filled_resource` must reach the implementation as.\nconst RESOURCE_FILLED: &str = {:?};\n", format!("resource_create templat {debug}"));
    Ok((c, rust))
}

/// The C type of a Mesa structure by the generator's name (`pipe_draw_info.index` is reached from `struct pipe_draw_info`).
fn mesa_top(header: &Header, name: &str) -> (String, String) {
    let (top, path) = name.split_once('.').map_or((name, ""), |(top, path)| (top, path));
    let keyword = if header.unions.iter().any(|union| union == top) { "union" } else { "struct" };
    (format!("{keyword} {top}"), path.to_string())
}

/// For every field of every flat form: flat.c's `wc_flat_layout` cases (offset and size in the flat form and in Mesa's
/// structure, by C's own offsetof and sizeof), flat.rs's FIELDS rows (the same in Rust by offset_of and size_of) and
/// LEFT_OUT rows, and the count of fields.
fn field_layouts(header: &Header, done: &BTreeSet<String>) -> Result<(String, String, String, usize), String> {
    let (mut cases, mut rows, mut left) = (String::new(), String::new(), String::new());
    let mut which = 0_usize;
    for name in done {
        let (mesa, path) = mesa_top(header, name);
        let flat = c_flat(name);
        let declared = header.structures.get(name).ok_or_else(|| format!("{name}: no structure read"))?;
        for field in declared.iter().filter(|field| left_out(name, &field.name).is_some()) {
            let _ = writeln!(left, "    (\"{name}\", \"{}\"),", field.name);
        }
        for field in fields(name, header)? {
            let bits = declared.iter().find(|declared| declared.name == field.c).and_then(|declared| declared.bits.as_ref()).and_then(|bits| array_length(header, bits.trim()));
            let member = if path.is_empty() { field.c.clone() } else { format!("{path}.{}", field.c) };
            let mesa_offset = if path.is_empty() { format!("offsetof({mesa}, {member})") } else { format!("offsetof({mesa}, {member}) - offsetof({mesa}, {path})") };
            let at = which * 4;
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
            let at_least = declared_base.starts_with("enum ") || declared_base == "mesa_shader_stage" || declared_base == "gl_shader_stage";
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

/// The seeds of the capabilities test, each the counter's start and the filling's seed: every field of every capability
/// structure takes a value of its own, the second seed's two past the first's, so that each flag is true in one seed and
/// false in the other (`filled` turns a flag every second field); and then one seed for each of `filled_seeded`'s later
/// seeds, in which each flag and narrow number takes a bit of its own number, so that any two differ in some seed.
const CAPS_SEEDS: [(u64, u32); 2 + crate::gallium_interface::NARROW_SEEDS as usize] = {
    let mut seeds = [(2, 0); 2 + crate::gallium_interface::NARROW_SEEDS as usize];
    seeds[0] = (0, 0);
    let mut later = 1;
    while later <= crate::gallium_interface::NARROW_SEEDS {
        seeds[1 + later as usize] = (2, later);
        later += 1;
    }
    seeds
};

/// One numbered check of caller.c's `wc_caller_caps_filled` for each assignment `filled` wrote.
fn caps_checks(assignments: &str, number: &mut usize, c: &mut String) {
    for line in assignments.lines() {
        if let Some((place, value)) = line.trim().strip_suffix(';').and_then(|statement| statement.split_once(" = ")) {
            *number += 1;
            let _ = writeln!(c, "        if (status == 0 && {place} != {value})\n            status = {number};");
        }
    }
}

/// For the capabilities test: caller.c's `wc_caller_caps_filled`, which holds Mesa's screen to the values the
/// recording implementation sets for a seed, each check numbered (a seed past the seeds refused); and the recording
/// crate's functions giving those values (`filled_shader_caps`, `filled_caps`, `filled_compute_caps`).
pub(crate) fn caps_filled(header: &Header) -> Result<(String, String), String> {
    let stages = header.known_numbers.get("MESA_SHADER_MESH_STAGES").copied().ok_or("no value for MESA_SHADER_MESH_STAGES")?;
    let mut c = "/* Mesa's screen held, field by field, to the capabilities the recording implementation sets for `seed`\n * (Recording::filling_caps): 0 when every field holds its value, else the number of the first that does not, in\n * the order of the seed's assignments; -1 for a seed past the seeds. The screen is destroyed. */\nint wc_caller_caps_filled(uintptr_t address, int seed);\nint wc_caller_caps_filled(uintptr_t address, int seed)\n{\n    struct pipe_screen *screen = (struct pipe_screen *)address;\n    int status = seed < 0 || seed >= SEEDS ? -1 : 0;\n".replace("SEEDS", &CAPS_SEEDS.len().to_string());
    let (mut shader, mut caps, mut compute) = (String::new(), String::new(), String::new());
    let mut number = 0;
    for (seed, (start, filling)) in CAPS_SEEDS.iter().enumerate() {
        let mut counter = *start;
        let _ = writeln!(c, "    if (seed == {seed}) {{");
        for stage in 0..stages {
            let (assignments, _, rust) = crate::gallium_interface::filled_seeded(header, "pipe_shader_caps", &format!("screen->shader_caps[{stage}]."), &mut counter, *filling)?;
            caps_checks(&assignments, &mut number, &mut c);
            let _ = writeln!(shader, "        ({seed}, {stage}) => {rust},");
        }
        let (assignments, _, rust) = crate::gallium_interface::filled_seeded(header, "pipe_caps", "screen->caps.", &mut counter, *filling)?;
        caps_checks(&assignments, &mut number, &mut c);
        let _ = writeln!(caps, "        {seed} => {rust},");
        let (assignments, _, rust) = crate::gallium_interface::filled_seeded(header, "pipe_compute_caps", "screen->compute_caps.", &mut counter, *filling)?;
        caps_checks(&assignments, &mut number, &mut c);
        let _ = writeln!(compute, "        {seed} => {rust},");
        let _ = writeln!(c, "    }}");
    }
    c.push_str("    screen->destroy(screen);\n    return status;\n}\n");
    let rust = format!(
        "\n/// The seeds `filling_caps` takes.\npub const CAPS_SEEDS: usize = {};\n\n/// Every field of a stage's `ShaderCaps` set to a value of its own, by seed (the direct crate's caller.c holds Mesa's\n/// screen to the same values); Mesa's defaults past the seeds and the stages.\npub fn filled_shader_caps(seed: usize, stage: usize) -> ShaderCaps {{\n    match (seed, stage) {{\n{shader}        _ => ShaderCaps::default(),\n    }}\n}}\n\n/// Every field of `Caps` set to a value of its own, by seed; Mesa's defaults past the seeds.\npub fn filled_caps(seed: usize) -> Caps {{\n    match seed {{\n{caps}        _ => Caps::default(),\n    }}\n}}\n\n/// Every field of `ComputeCaps` set to a value of its own, by seed; Mesa's defaults past the seeds.\npub fn filled_compute_caps(seed: usize) -> ComputeCaps {{\n    match seed {{\n{compute}        _ => ComputeCaps::default(),\n    }}\n}}\n",
        CAPS_SEEDS.len()
    );
    Ok((c, rust))
}

/// The head of the capabilities' plant list.
const CAPS_PLANTS_HEAD: &str = "# Gallium's capabilities glue, its plant list (written by tools/api-crate-generator, src/gallium_glue.rs `caps_plants`):\n# one plant per field of each copy toward Mesa's screen (flat.c's wc_flat_*_to: the field dropped; flat.rs's `of`: its\n# value replaced by its default), one per argument of the capabilities' glue (serve.c's asks and copies, serve.rs's\n# functions) and one per place serve.c reads a stage's capability. Every plant must make tests/served.rs fail\n# (every_cap_reaches_mesas_screen holds every field of Mesa's screen to the values the implementation set, in two seeds,\n# and the two capabilities Mesa computes from the stages to Mesa's rule). Run from the repository's root, with\n# WCONTAINERS_MESA set, by the plant runner (kept with the evidence, outside the repository): run-plants.py <this list>\ntest: cargo test -q --features hostile -p wcontainers-gallium-direct --test served\n";

/// The capabilities' glue arguments and the places serve.c reads a stage's capability, each a plant: (file, name, the
/// text, its replacement).
const CAPS_GLUE_PLANTS: &[(&str, &str, &str, &str)] = &[
    ("serve.c", "the stage asked of the implementation", "table->shader_caps(key, 0, stage)", "table->shader_caps(key, 0, 0)"),
    ("serve.c", "the screen's key in each stage's ask", "table->shader_caps(key, 0, stage)", "table->shader_caps(0, 0, stage)"),
    ("serve.c", "each stage's copy from the implementation's", "wc_flat_pipe_shader_caps_to(&flat,", "wc_flat_pipe_shader_caps_to(&(const struct wc_flat_pipe_shader_caps){0},"),
    ("serve.c", "each stage written into its own place", "(struct pipe_shader_caps *)&screen->shader_caps[stage]", "(struct pipe_shader_caps *)&screen->shader_caps[0]"),
    ("serve.c", "the fragment stage's first constant buffer size", "screen->shader_caps[MESA_SHADER_FRAGMENT].max_const_buffer0_size", "screen->shader_caps[MESA_SHADER_VERTEX].max_const_buffer0_size"),
    ("serve.c", "hardware selection needs both of the geometry stage's", "geometry->indirect_temp_addr && geometry->max_shader_buffers", "geometry->indirect_temp_addr || geometry->max_shader_buffers"),
    ("serve.c", "the screen's key in the caps' ask", "table->caps(key, 0,", "table->caps(0, 0,"),
    ("serve.c", "the caps' copy from the implementation's", "wc_flat_pipe_caps_to(&caps,", "wc_flat_pipe_caps_to(&(const struct wc_flat_pipe_caps){0},"),
    ("serve.c", "the screen's key in the compute caps' ask", "table->compute_caps(key, 0)", "table->compute_caps(0, 0)"),
    ("serve.c", "the compute caps' copy from the implementation's", "wc_flat_pipe_compute_caps_to(&compute,", "wc_flat_pipe_compute_caps_to(&(const struct wc_flat_pipe_compute_caps){0},"),
    ("serve.rs", "the stage handed to the implementation", "served.screen.shader_caps(values::MesaShaderStage(stage), &mut caps);", "served.screen.shader_caps(values::MesaShaderStage(0), &mut caps);"),
    (
        "serve.rs",
        "the screen's key in shader_caps",
        "        let mut caps = wcontainers_gallium::ShaderCaps::default();\n        if let Some(served) = registry::screen::<Served<G>>(screen) {",
        "        let mut caps = wcontainers_gallium::ShaderCaps::default();\n        if let Some(served) = registry::screen::<Served<G>>(0) {",
    ),
    ("serve.rs", "the screen's key in caps", "        let mut caps = defaults();\n        if let Some(served) = registry::screen::<Served<G>>(screen) {", "        let mut caps = defaults();\n        if let Some(served) = registry::screen::<Served<G>>(0) {"),
    (
        "serve.rs",
        "the screen's key in compute_caps",
        "        let mut caps = wcontainers_gallium::ComputeCaps::default();\n        if let Some(served) = registry::screen::<Served<G>>(screen) {",
        "        let mut caps = wcontainers_gallium::ComputeCaps::default();\n        if let Some(served) = registry::screen::<Served<G>>(0) {",
    ),
    ("serve.rs", "the fragment stage's constant buffer size handed on", "max_constant_buffer_size: constant_buffer0_size,", "max_constant_buffer_size: 0,"),
    ("serve.rs", "hardware selection handed on as false", "hardware_gl_select: hardware_select != 0,", "hardware_gl_select: false,"),
    ("serve.rs", "hardware selection handed on as true", "hardware_gl_select: hardware_select != 0,", "hardware_gl_select: true,"),
    ("serve.rs", "each stage's caps as the implementation set them", "FlatShaderCaps::of(&caps)", "FlatShaderCaps::of(&wcontainers_gallium::ShaderCaps::default())"),
    ("serve.rs", "the caps as the implementation set them", "FlatCaps::of(&caps)", "FlatCaps::of(&wcontainers_gallium::Caps::default())"),
    ("serve.rs", "the compute caps as the implementation set them", "FlatComputeCaps::of(&caps)", "FlatComputeCaps::of(&wcontainers_gallium::ComputeCaps::default())"),
];

/// One plant changing line `at` of `text` (the file `file` of the direct crate) to `new`: the text changed is that line
/// with as many lines before it as make it occur once in the file.
fn line_plant(out: &mut String, file: &str, name: &str, text: &str, lines: &[&str], at: usize, new: &str) -> Result<(), String> {
    let mut first = at;
    while text.matches(&lines[first..=at].join("\n")).count() != 1 {
        first = first.checked_sub(1).ok_or_else(|| format!("{file}: {name}: no text before it makes it occur once"))?;
    }
    let before: String = lines[first..at].iter().map(|line| format!("{line}\n")).collect();
    let _ = writeln!(out, "\nplant: {file} {name}\nfile: crates/gallium/implementation/direct/{file}\nold:\n{before}{}\nnew:\n{before}{new}\nend", lines[at]);
    Ok(())
}

/// The capabilities' plant list (<out>/plants/gallium-caps.txt), from the files written.
fn caps_plants(flat_c: &str, flat_rs: &str, serve_c: &str, serve_rs: &str) -> Result<String, String> {
    let mut out = String::from(CAPS_PLANTS_HEAD);
    let c_lines: Vec<&str> = flat_c.lines().collect();
    for filled in crate::gallium::FILLED {
        let opening = format!("void {}_to(", c_flat(filled.structure));
        let start = c_lines.iter().position(|line| line.starts_with(&opening)).ok_or_else(|| format!("flat.c: no {opening}"))?;
        for at in start + 2..c_lines.len() {
            let line = c_lines[at];
            if line == "}" {
                break;
            }
            if line.ends_with(';') {
                let indent = &line[..line.len() - line.trim_start().len()];
                line_plant(&mut out, "flat.c", &format!("{}_to drops {}", c_flat(filled.structure), line.trim()), flat_c, &c_lines, at, &format!("{indent}/* dropped */"))?;
            }
        }
    }
    let rust_lines: Vec<&str> = flat_rs.lines().collect();
    let structures = crate::gallium::FILLED.iter().map(|filled| filled.structure).chain(crate::gallium_interface::HELD_IN_FILLED.iter().copied());
    for structure in structures {
        let opening = format!("    pub fn of(owned: &wcontainers_gallium::{}) -> {} {{", type_name(structure), rust_flat(structure));
        let start = rust_lines.iter().position(|line| *line == opening).ok_or_else(|| format!("flat.rs: no {opening}"))?;
        for at in start + 2..rust_lines.len() {
            let line = rust_lines[at];
            let Some((field, value)) = line.trim().strip_suffix(',').and_then(|field| field.split_once(": ")) else { break };
            let replaced = if value.contains("::of(&owned.") { value.replace(&format!("&owned.{field}"), "&Default::default()") } else { "Default::default()".to_string() };
            line_plant(&mut out, "flat.rs", &format!("{}::of takes no {field}", rust_flat(structure)), flat_rs, &rust_lines, at, &format!("            {field}: {replaced},"))?;
        }
    }
    for (file, name, old, new) in CAPS_GLUE_PLANTS {
        let text = if *file == "serve.c" { serve_c } else { serve_rs };
        if text.matches(old).count() != 1 {
            return Err(format!("{file}: {name}: its text is not there once"));
        }
        let _ = writeln!(out, "\nplant: {file} {name}\nfile: crates/gallium/implementation/direct/{file}\nold:\n{old}\nnew:\n{new}\nend");
    }
    Ok(out)
}

/// The head of the serving glue's cleanups' plant list: its test runs the served test under AddressSanitizer with leak
/// detection, which reports memory a dropped cleanup leaves.
const CLEANUP_PLANTS_HEAD: &str = "# Gallium's serving glue's cleanups before an early return, their plant list (written by tools/api-crate-generator,\n# src/plants.rs `cleanups`): each statement of serve.c giving memory back before a return, dropped. Every plant must\n# make tests/served.rs fail under AddressSanitizer with leak detection. Run from the repository's root, with\n# WCONTAINERS_MESA set, by the plant runner (kept with the evidence, outside the repository): run-plants.py <this list>\ntest: T=$(rustc -vV | sed -n 's/^host: //p') && export \"CFLAGS_${T//-/_}=-fsanitize=address -fno-omit-frame-pointer\" && ASAN_OPTIONS=detect_leaks=1:halt_on_error=1:abort_on_error=1 RUSTFLAGS=\"-Zcrate-attr=feature(register_tool) -Zcrate-attr=register_tool(reviewable) -Zsanitizer=address -C force-frame-pointers=yes\" RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=$CARGO_TARGET_DIR/asan cargo test -q --features hostile -p wcontainers-gallium-direct --target $T --test served\n";

/// The head of the flags' plant list.
const FLAGS_PLANTS_HEAD: &str = "# Gallium's flags, their plant list (written by tools/api-crate-generator, src/gallium_glue.rs `flag_plants`): every\n# flag of every structure the glue copies, forced false and forced true in each copy: flat.c's wc_flat_*_from (from\n# Mesa) and wc_flat_*_to (toward Mesa's screen), flat.rs's `owned` (each `flag`) and `of` (each `u8::from`). Every plant\n# must make tests/served.rs fail. Run from the repository's root, with WCONTAINERS_MESA set, by the plant runner (kept\n# with the evidence, outside the repository): run-plants.py <this list>\ntest: cargo test -q --features hostile -p wcontainers-gallium-direct --test served\n";

/// The calls of `function` in `line`, each as (its start, its end past the closing parenthesis, its argument).
fn calls_in<'a>(line: &'a str, function: &str) -> Vec<(usize, usize, &'a str)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = line[from..].find(function).map(|at| from + at) {
        let open = at + function.len();
        let mut depth = 1_usize;
        let mut close = None;
        for (offset, character) in line[open..].char_indices() {
            match character {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        close = Some(open + offset);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(close) = close else { break };
        let end = close + 1;
        found.push((at, end, &line[open..close]));
        from = end;
    }
    found
}

/// The flags' plant list (<out>/plants/gallium-flags.txt): each line of `copies` (a copy function's opening and its lines
/// copying a flag) forced to 0 and to 1, and each `flag(..)` and `u8::from(..)` of flat.rs forced to false and to true.
fn flag_plants(flat_c: &str, flat_rs: &str, copies: &[(String, Vec<String>)]) -> Result<String, String> {
    let mut out = String::from(FLAGS_PLANTS_HEAD);
    let c_lines: Vec<&str> = flat_c.lines().collect();
    for (opening, flags) in copies {
        // (Its definition, not the prototype before it.)
        let start = c_lines.iter().position(|line| line.starts_with(opening.as_str()) && !line.ends_with(';')).ok_or_else(|| format!("flat.c: no {opening}"))?;
        let end = (start..c_lines.len()).find(|at| c_lines[*at] == "}").ok_or_else(|| format!("flat.c: {opening} has no end"))?;
        let function = opening.trim_start_matches("void ").trim_end_matches('(');
        for flag in flags {
            let at = (start..end).find(|at| c_lines[*at] == flag.as_str()).ok_or_else(|| format!("flat.c: {function} has no {flag}"))?;
            let to = flag.split_once(" = ").map(|(to, _)| to).ok_or_else(|| format!("flat.c: {flag} copies nothing"))?;
            for value in [0, 1] {
                line_plant(&mut out, "flat.c", &format!("{function} {} forced {value}", to.trim()), flat_c, &c_lines, at, &format!("{to} = {value};"))?;
            }
        }
    }
    let rust_lines: Vec<&str> = flat_rs.lines().collect();
    for (at, line) in rust_lines.iter().enumerate() {
        let field = line.trim().split_once(": ").map_or("", |(field, _)| field);
        for (function, values) in [("flag(", ["Some(false)", "Some(true)"]), ("u8::from(", ["0_u8", "1_u8"])] {
            for (start, end, argument) in calls_in(line, function) {
                // (A call's argument is still read, so that no binding of the line is left unused.)
                for value in values {
                    let new = format!("{}{{ let _ = {argument}; {value} }}{}", &line[..start], &line[end..]);
                    line_plant(&mut out, "flat.rs", &format!("line {} {field} {function}{argument}) forced {value}", at + 1), flat_rs, &rust_lines, at, &new)?;
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{Field, Kind, MemoryLength, c_copy, calls_in, counts_missing, field_layouts, fields, flag_plants, flat_value, keys_of, names_keys, object_read, owned_value, read_by_union, refuses};
    use crate::cheader::read;

    fn field(kind: Kind, dims: &[usize]) -> Field {
        Field { c: "x".to_string(), rust: "x".to_string(), kind, dims: dims.to_vec() }
    }

    /// An array of flags goes back to Mesa element by element, is read element by element (each refused past 1), and
    /// an array of objects lists each element's key.
    #[test]
    fn arrays_element_by_element() {
        let flags = field(Kind::Flag, &[2]);
        assert_eq!(flat_value(&flags, "owned.x", 0), "owned.x.map(|element0| u8::from(element0))");
        assert_eq!(owned_value(&flags, "self.x", &[], 0, &|_| true), ("each(&self.x, |element0| flag(*element0))?".to_string(), true));
        let mut keys = String::new();
        keys_of(&field(Kind::Object("Resource"), &[2]), "self.x", &[], 0, &mut keys);
        assert_eq!(keys, "        for element0 in &self.x {\n            keys.object(ObjectKind::Resource, *element0);\n        }\n");
    }

    /// A count row naming a field the structure has not is a failure; one naming both, or another structure, is none.
    #[test]
    fn counts_name_fields_their_structure_has() {
        let header = read(&["struct s { unsigned n; unsigned a[4]; unsigned b; };".to_string()]);
        let fields = fields("s", &header).expect("s read");
        assert_eq!(counts_missing("s", &fields, &[("s", "n", "a"), ("t", "x", "y")]), Vec::<String>::new());
        assert_eq!(counts_missing("s", &fields, &[("s", "x", "a")]), ["COUNTS: s has no field x or a"]);
        assert_eq!(counts_missing("s", &fields, &[("s", "n", "x")]), ["COUNTS: s has no field n or x"]);
    }

    /// A union is copied as the one member the structure around it selects.
    ///
    /// pipe_sampler_view's `u`: tex2d_from_buf where is_tex2d_from_buf, buf for a buffer, else tex; each member's fields
    /// as any structure's. A union no rule names is refused.
    #[test]
    fn a_union_copied_as_the_member_selected() {
        let header = read(&["enum pipe_texture_target { PIPE_BUFFER, PIPE_TEXTURE_2D };\nstruct pipe_tex2d_from_buf { unsigned offset; };\nstruct pipe_sampler_view { bool is_tex2d_from_buf:1; enum pipe_texture_target target:5; union { struct { unsigned first_layer:16; } tex; struct { unsigned size; } buf; struct pipe_tex2d_from_buf tex2d_from_buf; } u; };\nstruct other { union { unsigned a; float b; } u; };".to_string()]);
        let copied = |name: &str| -> Result<String, String> {
            let mut out = String::new();
            for field in fields(name, &header)? {
                c_copy(&field, &format!("in->{}", field.c), &format!("out->{}", field.c), &header, 0, &mut out, &mut Vec::new())?;
            }
            Ok(out)
        };
        let union = "    if (out->is_tex2d_from_buf) {\n        out->u.tex2d_from_buf.offset = in->u.tex2d_from_buf.offset;\n    } else if (out->target == PIPE_BUFFER) {\n        out->u.buf.size = in->u.buf.size;\n    } else {\n        out->u.tex.first_layer = in->u.tex.first_layer;\n    }\n";
        assert_eq!(copied("pipe_sampler_view"), Ok(format!("    out->is_tex2d_from_buf = in->is_tex2d_from_buf;\n    out->target = in->target;\n{union}")));
        assert!(copied("other").is_err_and(|problem| problem.contains("other.u: a union no rule")), "a union with no rule");
    }

    /// An object of a counted kind is copied as its key, and an object of any other kind fails.
    ///
    /// The key is the one C keeps beside Mesa's object (a stream output target's too, now held).
    #[test]
    fn objects_copied_as_their_keys() {
        let header = read(&[String::new()]);
        let mut out = String::new();
        assert_eq!(c_copy(&field(Kind::Object("Resource"), &[]), "in->x", "out->x", &header, 0, &mut out, &mut Vec::new()), Ok(()));
        assert_eq!(c_copy(&field(Kind::Object("StreamOutputTarget"), &[]), "in->y", "out->y", &header, 0, &mut out, &mut Vec::new()), Ok(()));
        assert_eq!(out, "    out->x = wc_key_of_resource(in->x);\n    out->y = wc_key_of_stream_output_target(in->y);\n");
        assert!(c_copy(&field(Kind::Object("Context"), &[]), "in->x", "out->x", &header, 0, &mut String::new(), &mut Vec::new()).is_err(), "a kind C keeps no key of");
    }

    /// A union whose structure selects no member under a condition copies none there.
    ///
    /// That condition first, then each member's, then the member otherwise; each read from the flat copy's fields.
    #[test]
    fn a_union_copies_no_member_where_none_is_selected() {
        let header = read(&["struct pipe_resource; struct pipe_draw_info { uint16_t index_size; bool has_user_indices; union { struct pipe_resource *resource; const void *user; } index; };".to_string()]);
        let mut out = String::new();
        for field in fields("pipe_draw_info", &header).expect("fields") {
            c_copy(&field, &format!("in->{}", field.c), &format!("out->{}", field.c), &header, 0, &mut out, &mut Vec::new()).expect("copied");
        }
        assert_eq!(out, "    out->index_size = in->index_size;\n    out->has_user_indices = in->has_user_indices;\n    if (out->index_size == 0) {\n        /* No member selected: none read, each left zero. */\n    } else if (out->has_user_indices) {\n        out->index.user = (uintptr_t)in->index.user;\n    } else {\n        out->index.resource = wc_key_of_resource(in->index.resource);\n    }\n");
    }

    /// A union whose condition reads an object its structure names reads that object from Mesa's structure once: the
    /// key and the condition come from the one read, and the structure's own copy of the field is left to it.
    #[test]
    fn an_object_a_union_reads_is_read_once() {
        let header = read(&["struct pipe_resource { int target; };\nstruct pipe_image_view { struct pipe_resource *resource; unsigned access; union { struct { unsigned a; } tex; struct { unsigned b; } tex2d_from_buf; struct { unsigned c; } buf; } u; };".to_string()]);
        let mut out = String::new();
        for field in fields("pipe_image_view", &header).expect("fields").iter().filter(|field| !read_by_union("pipe_image_view", field, &header)) {
            c_copy(field, &format!("in->{}", field.c), &format!("out->{}", field.c), &header, 0, &mut out, &mut Vec::new()).expect("copied");
        }
        assert_eq!(
            out,
            "    out->access = in->access;\n    const struct pipe_resource *read_resource = in->resource;\n    out->resource = wc_key_of_resource(read_resource);\n    if (out->resource == 0) {\n        /* No member selected: none read, each left zero. */\n    } else if (read_resource->target != PIPE_BUFFER) {\n        out->u.tex.a = in->u.tex.a;\n    } else if (out->access & PIPE_IMAGE_ACCESS_TEX2D_FROM_BUFFER) {\n        out->u.tex2d_from_buf.b = in->u.tex2d_from_buf.b;\n    } else {\n        out->u.buf.c = in->u.buf.c;\n    }\n"
        );
        assert_eq!(object_read(&[("x", "a"), ("*resource->target != 0", "b")]).as_deref(), Some("resource"));
        assert_eq!(object_read(&[("x", "a")]), None);
    }

    /// Each call of a function in a line is found with its argument, nested parentheses kept inside it.
    #[test]
    fn calls_found() {
        assert_eq!(calls_in("a: flag(self.x)?, b: flag(f(y))?", "flag("), [(3, 15, "self.x"), (21, 31, "f(y)")]);
        assert_eq!(calls_in("each(&x, |e| u8::from(e))", "u8::from("), [(13, 24, "e")]);
        assert!(calls_in("flag(unclosed", "flag(").is_empty());
    }

    /// Every flag copy of flat.c is forced to 0 and to 1 in its function alone (a line the same in two functions takes
    /// the opening of its own), and each conversion of flat.rs to false and to true.
    #[test]
    fn flags_planted_both_ways() {
        let flat_c = "void wc_flat_b_from(const struct b *in, struct wc_flat_b *out);\n\nvoid wc_flat_a_from(const struct a *in, struct wc_flat_a *out)\n{\n    out->x = in->x;\n    out->n = in->n;\n}\n\nvoid wc_flat_b_from(const struct b *in, struct wc_flat_b *out)\n{\n    out->x = in->x;\n}\n";
        let flat_rs = "            x: flag(self.x)?,\n            y: u8::from(owned.y),\n";
        let copies = vec![("void wc_flat_a_from(".to_string(), vec!["    out->x = in->x;".to_string()]), ("void wc_flat_b_from(".to_string(), vec!["    out->x = in->x;".to_string()])];
        let listed = flag_plants(flat_c, flat_rs, &copies).expect("listed");
        assert_eq!(listed.matches("\nplant: ").count(), 8);
        assert!(listed.contains("\nplant: flat.c wc_flat_a_from out->x forced 0\nfile: crates/gallium/implementation/direct/flat.c\nold:\nvoid wc_flat_a_from(const struct a *in, struct wc_flat_a *out)\n{\n    out->x = in->x;\nnew:\nvoid wc_flat_a_from(const struct a *in, struct wc_flat_a *out)\n{\n    out->x = 0;\nend\n"));
        assert!(listed.contains("\nplant: flat.c wc_flat_b_from out->x forced 1\n"));
        assert!(listed.contains("\nnew:\n            x: { let _ = self.x; Some(true) }?,\nend\n"));
        assert!(listed.contains("\nplant: flat.rs line 2 y u8::from(owned.y) forced 0_u8\nfile: crates/gallium/implementation/direct/flat.rs\nold:\n            y: u8::from(owned.y),\nnew:\n            y: { let _ = owned.y; 0_u8 },\nend\n"));
        assert!(flag_plants(flat_c, flat_rs, &[("void wc_flat_c_from(".to_string(), Vec::new())]).is_err(), "a function not written");
        assert!(flag_plants(flat_c, flat_rs, &[("void wc_flat_b_from(".to_string(), vec!["    out->n = in->n;".to_string()])]).is_err(), "a line not in its function");
    }

    /// A bit-field's value is checked against its width only where the width is narrower than the number and the
    /// number unsigned (a signed bit-field's value is the number's own).
    #[test]
    fn widths_checked() {
        let number = |rust, bits| field(Kind::Number { rust, bits: Some(bits), value: None }, &[]);
        assert_eq!(owned_value(&number("u32", 3), "self.x", &[], 0, &|_| true), ("within(self.x, 3)?".to_string(), true));
        assert_eq!(owned_value(&number("i32", 3), "self.x", &[], 0, &|_| true), ("self.x".to_string(), false));
        assert_eq!(owned_value(&number("u64", 64), "self.x", &[], 0, &|_| true), ("self.x".to_string(), false));
    }

    /// An enumeration (and the two stage types) may be packed by the compiler: its size in Mesa is at most the flat one.
    #[test]
    fn declared_values_are_at_least() {
        let header = read(&["enum e { A };\nstruct s { enum e a; mesa_shader_stage b; gl_shader_stage c; unsigned d; };".to_string()]);
        let (_, rows, _, count) = field_layouts(&header, &BTreeSet::from(["s".to_string()])).expect("laid out");
        assert_eq!(count, 4);
        let at_least: Vec<bool> = rows.lines().map(|row| row.ends_with("at_least: true },")).collect();
        assert_eq!(at_least, [true, true, true, false]);
    }

    /// Keys are found through structures held by value, and a structure holding itself (a header outside C) ends.
    #[test]
    fn keys_through_structures_held() {
        let header = read(&["struct a { struct a again; int n; };\nstruct b { struct a inner; struct pipe_resource *r; };".to_string()]);
        assert!(!names_keys(&Kind::Nested("a".to_string()), &header, &[]));
        assert!(names_keys(&Kind::Nested("b".to_string()), &header, &[]));
    }

    /// An object of each kind is listed by its kind and its key.
    #[test]
    fn objects_listed_by_kind_and_key() {
        let mut keys = String::new();
        keys_of(&field(Kind::Object("Resource"), &[]), "self.x", &[], 0, &mut keys);
        keys_of(&field(Kind::Object("StreamOutputTarget"), &[]), "self.y", &[], 0, &mut keys);
        assert_eq!(keys, "        keys.object(ObjectKind::Resource, self.x);\n        keys.object(ObjectKind::StreamOutputTarget, self.y);\n");
    }

    /// A structure held by value is made with `?` exactly where it can be refused; an array whose elements cannot be refused
    /// is made element by element with no refusal, one whose elements can with `each` and `?`.
    #[test]
    fn refusals_only_where_a_value_can_be_refused() {
        let nested = |dims: &[usize]| field(Kind::Nested("n".to_string()), dims);
        assert_eq!(owned_value(&nested(&[]), "self.x", &[], 0, &|_| false), ("self.x.owned(held)".to_string(), false));
        assert_eq!(owned_value(&nested(&[]), "self.x", &[], 0, &|_| true), ("self.x.owned(held)?".to_string(), true));
        assert_eq!(owned_value(&nested(&[2]), "self.x", &[], 0, &|_| false), ("self.x.each_ref().map(|element0| element0.owned(held))".to_string(), false));
        assert_eq!(owned_value(&nested(&[2]), "self.x", &[], 0, &|_| true), ("each(&self.x, |element0| element0.owned(held))?".to_string(), true));
        assert_eq!(owned_value(&nested(&[2, 3]), "self.x", &[], 0, &|_| false), ("self.x.each_ref().map(|element0| element0.each_ref().map(|element1| element1.owned(held)))".to_string(), false));
        assert_eq!(owned_value(&nested(&[2, 3]), "self.x", &[], 0, &|_| true), ("each(&self.x, |element0| each(element0, |element1| element1.owned(held)))?".to_string(), true));
        let declared = field(Kind::Number { rust: "u32", bits: None, value: Some("values::V".to_string()) }, &[2]);
        let declared_width = |dims: &[usize]| field(Kind::Number { rust: "u32", bits: Some(8), value: Some("values::V".to_string()) }, dims);
        assert_eq!(owned_value(&declared_width(&[]), "self.x", &[], 0, &|_| false), ("wcontainers_gallium::values::V(within(self.x, 8)?)".to_string(), true));
        assert_eq!(owned_value(&declared_width(&[2]), "self.x", &[], 0, &|_| false), ("each(&self.x, |element0| Some(wcontainers_gallium::values::V(within(*element0, 8)?)))?".to_string(), true));
        assert_eq!(owned_value(&declared, "self.x", &[], 0, &|_| true), ("self.x.each_ref().map(|element0| wcontainers_gallium::values::V(*element0))".to_string(), false));
    }

    /// Client memory whose length is a field of its structure is read from its start by that field's own name.
    #[test]
    fn memory_by_its_siblings() {
        let named = |c: &str, rust: &str| Field { c: c.to_string(), rust: rust.to_string(), kind: Kind::Number { rust: "u32", bits: None, value: None }, dims: Vec::new() };
        let siblings = [named("first", "first_rust"), named("offset", "offset_rust"), named("size", "size_rust")];
        let memory = field(Kind::Memory(MemoryLength::FromStart("size")), &[]);
        let expected = "held.memory(self.x, 0, usize::try_from(self.size_rust).unwrap_or(usize::MAX))?";
        assert_eq!(owned_value(&memory, "self.x", &siblings, 0, &|_| true), (expected.to_string(), true));
        let mut keys = String::new();
        keys_of(&memory, "self.x", &siblings, 0, &mut keys);
        assert_eq!(keys, "        keys.memory(self.x, 0, usize::try_from(self.size_rust).unwrap_or(usize::MAX));\n");
    }

    /// A structure can be refused exactly when a field of it can, through structures held by value; a structure holding
    /// itself (a header outside C) ends, and a structure not read is taken to refuse.
    #[test]
    fn structures_that_refuse() {
        let header = read(&["struct p { unsigned a; float b[2]; int c : 3; };\nenum w { W0 };\nstruct u { enum w e : 2; };\nstruct q { struct p inner; unsigned d : 1; };\nstruct r { struct p inner[2]; };\nstruct s { struct q inner; };\nstruct t { bool f; };\nstruct a { struct a again; int n; };".to_string()]);
        let refusing: Vec<bool> = ["p", "q", "r", "s", "t", "u", "a", "missing"].iter().map(|name| refuses(name, &header)).collect();
        assert_eq!(refusing, [false, true, false, true, true, true, false, true]);
    }
}
