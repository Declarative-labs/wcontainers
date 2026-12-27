//! Writes Gallium's trait layer (AC8) from the plan (gallium.rs) and the pinned Mesa's headers.
//!
//! `crates/gallium/ interface.rs`, with the trait `Gallium` (the screen: the library, holding every kind of object as
//! an associated type, the shader kinds made from mesa-compiler's received program of their stage) and `GalliumContext`
//! (a rendering context), one method per planned pointer (a pointer taking objects of several kinds is one method per
//! kind), and every plain structure a pointer reads as owned data, each handle in it a reference of its kind.
//!
//!   api-crate-generator gallium <in-scope list> <headers...> <output folder>
//!
//! A parameter or a field no rule maps fails the generator, listed.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::c_types;
use crate::cheader::{CFunction, CONST_PREFIX, CParam, ENUM_PREFIX, Header, NESTED_NAME_SEPARATOR, STRUCT, STRUCT_PREFIX, UNION, UNION_PREFIX};
use crate::complete::FIELD_SEPARATOR;
use crate::gallium::{
    COMPUTE_STATE, CONTEXT, CONTEXT_HANDLE, COUNTED, Entry, FENCE_HANDLE, GALLIUM_STRUCTURE_PREFIX, MAP_SUFFIX, PIPE_SCREEN, PLAN, QUERY_HANDLE, QUERY_RESULT, RESOURCE_HANDLE, Role, SAMPLER_VIEW_HANDLE, SCREEN,
    SHADER_STAGE, SHADER_STATE, STREAM_OUTPUT_HANDLE, TRANSFER_HANDLE, TRANSFER_TABLE, FENCE, MAPPING, QUERY, RESOURCE, SAMPLER_VIEW, STREAM_OUTPUT_TARGET, is_mesa_data,
};
use crate::names::{NAME_LIST_SEPARATOR, WORD_SEPARATOR};
use crate::rust_types::{self, GENERIC_CLOSE, OWN_KIND, OWNED_BYTES, RESULT_START};
use crate::tree::{CRATES_FOLDER, INTERFACE_FILE, MANIFEST_FILE};
use crate::undo::FAILURE_SEPARATOR;

/// The first line of every file written.
const HEADER: &str = "// Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers (p_defines.h, p_state.h, p_screen.h, p_context.h, u_transfer_helper.h; blend.h, shader_enums.h, u_formats.h and the build's u_format_gen.h for the values) and the plan in src/gallium.rs. Do not edit.\n";

/// The marks a C name's words part at, a nested structure's from the one around it among them.
const NAME_SEPARATORS: [char; 2] = [NESTED_NAME_SEPARATOR, WORD_SEPARATOR];
/// The one name of Rust's prelude a structure of Mesa's would take, and what its Rust name starts with instead.
const PRELUDE_NAME: &str = "Box";
const PRELUDE_NAME_PREFIX: &str = "Pipe";
/// What the Rust name of a kind's own structure, a template for one, ends with.
const TEMPLATE_SUFFIX: &str = "Template";
/// What the methods of the transfer helper's table start with.
const HELPER_PREFIX: &str = "helper_";
/// The starts of a counted handle's type, and of a mapping's as a method returns it.
const COUNTED_START: &str = "Arc<";
pub(crate) const MAPPED_START: &str = "Option<Mapped<";
/// How Mesa names the count of a list.
const COUNT_PREFIX: &str = "num_";
const COUNT_NAMES: [&str; 2] = ["count", "nboxes"];
/// Mesa's older name of `mesa_shader_stage`.
pub(crate) const GL_SHADER_STAGE: &str = "gl_shader_stage";
/// A color: a union of four-byte values, and the words the trait carries it as.
pub(crate) const COLOR_UNION: &str = "pipe_color_union";
pub(crate) const COLOR_HANDLE: &str = "union pipe_color_union";
pub(crate) const COLOR_WORDS: &str = "[u32; 4]";
/// The structures a method names in place of a handle.
pub(crate) const RESOURCE_STRUCTURE: &str = "pipe_resource";
pub(crate) const SAMPLER_VIEW_STRUCTURE: &str = "pipe_sampler_view";
/// The parameter that says how many bytes a pointer reads.
const BYTES_READ: &str = "size";
/// The pointers whose `void *` is the frontend's own value, carried as a number (src/gallium.rs `EXCEPTIONS`).
const CARRIED_AS_A_NUMBER: [&str; 2] = ["context_create", "flush_frontbuffer"];
/// Client memory in plain data, and a text a method returns.
const CLIENT_BYTES: &str = "Option<&'a [u8]>";
/// What an owned structure derives: one of plain data alone, and one of references to objects.
const DERIVED_BY_PLAIN_DATA: &str = "#[derive(Clone, Copy, Debug, PartialEq)]";
const DERIVED_BY_REFERENCES: &str = "#[derive(Debug)]";
/// What the comment of an owned structure adds for a union, and for one naming objects.
const UNION_NOTE: &str = " A union in C: the glue fills the one member the structure around it selects, the others zero.";
const REFERENCES_NOTE: &str = ", each object it names a reference of its kind";
/// The shader compiler among the screen's types.
pub(crate) const COMPILER: &str = "Compiler";
/// The parameter naming a shader's stage, and what a method taking it says of itself.
const STAGE_PARAMETER: &str = "stage: values::MesaShaderStage";
const STAGE_NOTE: &str = ", one by shader stage (MESA_SHADER_*, up to MESA_SHADER_MESH_STAGES)";
/// The path of a kind in the screen's own trait, and in the context's.
const SCREENS_KIND: &str = "<Self::Screen as Gallium>::";
/// The bound tying a context to its screen.
const CONTEXT_BOUND: &str = ": GalliumContext<Screen = Self>";
/// The crate's folder and files.
pub(crate) const GALLIUM_FOLDER: &str = "gallium";
pub(crate) const VALUES_FILE: &str = "values.rs";
/// The interface's doc comment and imports.
const INTERFACE_HEAD: &str = "//! Gallium, the driver interface Mesa's OpenGL calls in our driver, as safe traits: `Gallium` (the screen) and\n//! `GalliumContext` (a rendering context), limited to the function pointers our driver sets. Every object Mesa\n//! passes is a value of one of the implementation's kinds, made only by the methods that make it and given back only\n//! by those that take it by value; a shader of one stage is a type of its own, made from mesa-compiler's received\n//! program of that stage. Plain data is owned, each object it names a reference of its kind. A kind Mesa counts\n//! (Resource, Fence, SamplerView, StreamOutputTarget) is passed as an `Arc` of it: an implementation keeps one past\n//! the call by cloning the handle, and the object ends where its last handle is dropped. Declared values are\n//! `u32`, checked by the glue.\n\nuse std::sync::Arc;\n\npub mod values;\n\n";
/// The type of a mapping made.
const MAPPED_TYPE: &str = "/// A resource's bytes mapped for the CPU: the implementation's mapping and the bytes, a copy the glue lends Mesa until the unmap.\n#[derive(Debug)]\npub struct Mapped<Mapping> {\n    /// The implementation's mapping, given back at the unmap.\n    pub mapping: Mapping,\n    /// The mapped bytes as the implementation has them.\n    pub bytes: Vec<u8>,\n    /// Bytes from one row to the next.\n    pub stride: u32,\n    /// Bytes from one layer to the next.\n    pub layer_stride: u64,\n}\n\n";
/// The end of the screen's trait and the start of the context's, before its methods.
const CONTEXT_TRAIT_START: &str = "}\n\n/// A rendering context of a screen.\npub trait GalliumContext: Sized {\n    /// The screen it was made on.\n    type Screen: Gallium<Context = Self>;\n\n";
/// The end of a trait.
const TRAIT_END: &str = "}\n";
/// The start of the screen's trait, before its kinds.
const SCREEN_TRAIT_START: &str = "/// The screen: the library Mesa's frontend loads, holding the kinds of its objects.\npub trait Gallium: Sized {\n    /// The shader compiler the programs come from.\n    type Compiler: wcontainers_mesa_compiler::MesaCompiler;\n\n";
/// The interface crate's manifest.
const MANIFEST: &str = "[package]\nname = \"wcontainers-gallium\"\ndescription = \"Gallium, the driver interface Mesa's OpenGL calls, as safe traits.\"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\nlicense.workspace = true\nrepository.workspace = true\npublish = false\n\n[lib]\npath = \"interface.rs\"\n\n[dependencies]\nwcontainers-mesa-compiler = { path = \"../mesa-compiler\" }\n\n[lints]\nworkspace = true\n";

/// The C handle of each kind's objects, as Mesa passes it inside plain data.
pub(crate) const HANDLE_KINDS: &[(&str, &str)] = &[
    (RESOURCE_HANDLE, RESOURCE),
    (STREAM_OUTPUT_HANDLE, STREAM_OUTPUT_TARGET),
    (SAMPLER_VIEW_HANDLE, SAMPLER_VIEW),
];

/// Each shader kind's received program, by the mesa-compiler trait's type.
const SHADERS: &[(&str, &str)] = &[
    ("VertexShader", "ReceivedVertex"),
    ("FragmentShader", "ReceivedFragment"),
    ("GeometryShader", "ReceivedGeometry"),
    ("TessControlShader", "ReceivedTessControl"),
    ("TessEvaluationShader", "ReceivedTessEvaluation"),
    ("ComputeShader", "ReceivedCompute"),
];

/// Fields of the plain structures the trait does not carry, each with its reason.
///
/// (READ in p_state.h and at the callers the plan names.)
const FIELDS_LEFT_OUT: &[(&str, &str, &str)] = &[
    ("pipe_caps", "buffer_map_persistent_coherent", "never reported, Mesa's screen holds false: a mapping lends Mesa a copy of the implementation's bytes, which reach it only at a flush or an unmap (serve.c's wc_lend), so no mapping is persistent or coherent"),
    ("pipe_caps", "user_vertex_buffers", "never reported, Mesa's screen holds false: client memory as a vertex buffer is not carried (`pipe_vertex_buffer.buffer`'s `user`), so st/mesa uploads it into a buffer first"),
    (crate::gallium_interface::RESOURCE_STRUCTURE, "screen", "the screen that made it: the glue's own, the implementation is the screen"),
    (crate::gallium_interface::RESOURCE_STRUCTURE, "reference", "Mesa's count: the glue's, as every count (Role::Counts)"),
    (crate::gallium_interface::RESOURCE_STRUCTURE, "__cl_space", "the padding of the EXCLUSIVE_CACHELINE macro around the count (util/u_memory.h:103): no value"),
    (crate::gallium_interface::RESOURCE_STRUCTURE, "clientptr_heap", "the frontend's heap of client pointers, which the driver never reads (the glue's, zero)"),
    (crate::gallium_interface::RESOURCE_STRUCTURE, "next", "a chain of planes the driver makes itself; resource_create's template has none (st_texture.c:106)"),
    (crate::gallium_interface::SAMPLER_VIEW_STRUCTURE, "reference", "Mesa's count: the glue's"),
    (crate::gallium_interface::SAMPLER_VIEW_STRUCTURE, "context", "the context the view is made on: the method's receiver"),
    (crate::gallium_interface::SAMPLER_VIEW_STRUCTURE, "texture", "the resource viewed: create_sampler_view's own parameter"),
    ("pipe_grid_info", "globals", "global buffers of OpenCL's frontend (none from st/mesa)"),
    ("pipe_grid_info", "num_globals", "the count of `globals`, left out with it"),
    ("pipe_shader_state", "ir", "the program: the method's received program of its stage"),
    ("pipe_shader_state", "type", "the program's form: always NIR from st/mesa (PIPE_SHADER_IR_NIR), the received program's"),
    ("pipe_shader_state", "tokens", "TGSI tokens, which st/mesa does not pass with NIR"),
    ("pipe_shader_state", "error_message", "a text the driver allocates for Mesa: the glue writes none"),
    ("pipe_compute_state", "ir_type", "always NIR from st/mesa, the received program's"),
    ("pipe_compute_state", "prog", "the program: the method's received program"),
    ("pipe_vertex_buffer.buffer", "user", "client memory as a vertex buffer, never read: the driver reports no user vertex buffers (cso's u_vbuf uploads them first), and a buffer marked `is_user_buffer` reaches the implementation with no resource"),
];

/// Fields holding client memory that Mesa may pass whatever the driver reports, each with the reason it is not refused.
///
/// Each is carried as the bytes read during the call (the glue copies them: their length from the call, as given).
const CLIENT_MEMORY: &[(&str, &str, &str)] = &[
    (
        "pipe_draw_info.index",
        "user",
        "the indices in client memory, when `has_user_indices`: from index 0 to the end of the furthest draw (start plus count, times index_size). No capability turns them off: st/mesa sets has_user_indices whenever no element buffer is bound (main/draw.c:1662, 2043; MEASURED on llvmpipe)",
    ),
    (
        "pipe_constant_buffer",
        "user_buffer",
        "the constants in client memory, `buffer_size` bytes from its start (as Mesa's own reader copies them, u_inlines.h:754; `buffer_offset` is the resource's). st/mesa uploads its own when the driver reports prefer_real_buffer_in_constbuf0 (u_inlines.h:749, st_atom_constbuf.c:124), but Mesa's blitter, a helper the driver calls, passes its clear color so (u_blitter.c:1607, 2501, 2939)",
    ),
];

pub(crate) fn client_memory(structure: &str, field: &str) -> Option<&'static str> {
    CLIENT_MEMORY.iter().find(|(s, f, _)| *s == structure && *f == field).map(|(_, _, reason)| *reason)
}

/// Returns the handle of an object of a kind as plain data and the methods name it.
///
/// It is a counted kind's `Arc`, which the implementation may clone to keep, any other by reference for the call.
fn handle(kind: &str, ty: &str) -> String {
    if COUNTED.contains(&kind) { format!("{COUNTED_START}{ty}{GENERIC_CLOSE}") } else { ty.to_string() }
}

/// Returns a field's declared type, its `const` dropped.
pub(crate) fn declared_type(base: &str) -> String {
    base.trim_start_matches(CONST_PREFIX).to_string()
}

/// Parameters Mesa passes as NULL (READ at the callers).
///
/// A single value becomes an `Option`, a list `Option<&[T]>` with its count kept (None unbinds that many slots).
const NULLABLE: &[(&str, &str, &str)] = &[
    ("draw_vbo", "indirect", "NULL for a direct draw (cso_context.h:314)"),
    ("clear", "scissor_state", "NULL for an unscissored clear (st_cb_clear.c:521)"),
    ("set_constant_buffer", "buf", "NULL unbinds the slot (st_atom_constbuf.c)"),
    ("set_shader_buffers", "buffers", "NULL unbinds the slots (st_atom_storagebuf.c)"),
    ("set_shader_images", "images", "NULL unbinds the slots (st_atom_image.c)"),
    ("set_sampler_views", "views", "NULL unbinds the slots (st_atom_texture.c)"),
    // A query of the pointer's first kind only: render_condition's method for a Query takes None, which ends the
    // condition; its method for an EndOnlyQuery always has one.
    ("render_condition", "query", "NULL ends the condition (main/condrender.c:99, st_cb_readpixels.c:148)"),
];

/// Parameters declared `unsigned` that hold an enumeration's values (READ at each in Mesa 26.3.1's headers).
///
/// Each takes that enumeration's type in the trait.
const PARAM_VALUES: &[(&str, &str, &str, &str)] = &[
    ("create_query", "query_type", "pipe_query_type", "PIPE_QUERY_x (p_context.h:253, the values of enum pipe_query_type)"),
    ("buffer_map", "usage", "pipe_map_flags", "a combination of PIPE_MAP_x (p_context.h:920)"),
    ("buffer_subdata", "usage", "pipe_map_flags", "a combination of PIPE_MAP_x (p_context.h:979)"),
    ("texture_subdata", "usage", "pipe_map_flags", "a combination of PIPE_MAP_x (p_context.h:987)"),
    ("transfer_map", "usage", "pipe_map_flags", "a combination of PIPE_MAP_x (u_transfer_helper.h, as pipe_context's)"),
    ("flush", "flags", "pipe_flush_flags", "PIPE_FLUSH_x (p_context.h:840, the values of enum pipe_flush_flags)"),
];

/// Returns the trait's type of a parameter `PARAM_VALUES` names.
fn param_value(header: &Header, pointer: &str, param: &str) -> Option<String> {
    let (_, _, enumeration, _) = PARAM_VALUES.iter().find(|(p, name, _, _)| *p == pointer && *name == param)?;
    header.value_type(enumeration).map(|(ty, _)| ty)
}

fn nullable(pointer: &str, param: &str) -> bool {
    NULLABLE.iter().any(|(p, name, _)| *p == pointer && *name == param)
}

/// Tells whether a parameter counts a list given later in the same call.
///
/// The list is `counted_list`'s.
fn is_count(function: &CFunction, at: usize) -> bool {
    let param = &function.params[at];
    (param.name.starts_with(COUNT_PREFIX) || COUNT_NAMES.contains(&param.name.as_str())) && counted_list(function, at).is_some()
}

/// Returns the list a count counts.
///
/// It is the first parameter after the count that points at something other than numbers.
fn counted_list(function: &CFunction, at: usize) -> Option<&CParam> {
    function.params[at + 1..].iter().find(|later| later.pointers >= 1 && !later.base.contains(c_types::UNSIGNED))
}

/// Returns whether a parameter is the count of the list just before it (draw_vbo's `draws, num_draws`), which the first never is.
fn counts_the_list_before(function: &CFunction, at: usize) -> bool {
    let param = &function.params[at];
    param.pointers == 0 && param.name.starts_with(COUNT_PREFIX) && at > 1 && function.params[at - 1].pointers == 1 && !function.params[at - 1].base.strip_prefix(CONST_PREFIX).is_some_and(|base| base.starts_with(c_types::UNSIGNED))
}

/// Returns the number type of a C scalar.
pub(crate) fn number(base: &str) -> Option<&'static str> {
    Some(match base {
        c_types::UNSIGNED | c_types::U32 | c_types::UINT | c_types::UNSIGNED_INT => rust_types::U32,
        c_types::INT | c_types::I32 => rust_types::I32,
        c_types::U8 | c_types::UNSIGNED_CHAR => rust_types::U8,
        c_types::I8 => rust_types::I8,
        c_types::U16 | c_types::UNSIGNED_SHORT => rust_types::U16,
        c_types::I16 | c_types::SHORT => rust_types::I16,
        c_types::U64 | c_types::USIZE | c_types::SIZE => rust_types::U64,
        c_types::I64 => rust_types::I64,
        c_types::F32 => rust_types::F32,
        c_types::F64 => rust_types::F64,
        crate::rust_types::BOOL => rust_types::BOOL,
        declared if declared.starts_with(ENUM_PREFIX) || declared == SHADER_STAGE || declared == GL_SHADER_STAGE => rust_types::U32,
        _ => return None,
    })
}

/// Returns a structure's Rust name: `pipe_draw_info.index`'s is `DrawInfoIndex`.
///
/// A name Rust's prelude has (`pipe_box`) keeps the `Pipe`.
pub(crate) fn type_name(c: &str) -> String {
    let bare = c.trim_start_matches(GALLIUM_STRUCTURE_PREFIX);
    let name: String = bare
        .split(NAME_SEPARATORS)
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut letters = word.chars();
            letters.next().map(|first| first.to_ascii_uppercase().to_string() + letters.as_str()).unwrap_or_default()
        })
        .collect();
    if name == PRELUDE_NAME {
        format!("{PRELUDE_NAME_PREFIX}{name}")
    } else if crate::gallium::KINDS.iter().any(|(kind, _)| *kind == name) {
        // Mesa's structure of a kind's own handle, passed as const, is a template for one (resource_create's).
        format!("{name}{TEMPLATE_SUFFIX}")
    } else {
        name
    }
}

/// Returns a field's Rust name: a Rust keyword gets a trailing underscore.
pub(crate) fn field_name(c: &str) -> String {
    crate::names::escaped(c.to_string())
}

/// Lists the kinds a structure's handles name, in the order met (its type parameters).
///
/// `within`: the structures the walk is inside, never entered again (a structure holding itself, which C forbids).
pub(crate) fn kinds_named(name: &str, header: &Header, out: &mut Vec<&'static str>, within: &[&str]) {
    let Some(fields) = header.structures.get(name) else { return };
    let within: Vec<&str> = within.iter().copied().chain([name]).collect();
    for field in fields {
        if left_out(name, &field.name).is_some() {
            continue;
        }
        let base = field.base.trim_start_matches(CONST_PREFIX);
        if field.pointers == 1
            && client_memory(name, &field.name).is_none()
            && let Some((_, kind)) = HANDLE_KINDS.iter().find(|(handle, _)| *handle == base)
        {
            if !out.contains(kind) {
                out.push(kind);
            }
        } else if field.pointers == 0
            && let Some(inner) = base.strip_prefix(STRUCT_PREFIX).or_else(|| base.strip_prefix(UNION_PREFIX))
            && !within.contains(&inner)
        {
            kinds_named(inner, header, out, &within);
        }
    }
}

pub(crate) fn left_out(structure: &str, field: &str) -> Option<&'static str> {
    FIELDS_LEFT_OUT.iter().find(|(s, f, _)| *s == structure && *f == field).map(|(_, _, reason)| *reason)
}

/// Returns the owned type of a structure, its handles named `prefix` + kind.
///
/// (`Self::Resource` in the trait, `Resource` inside another structure.)
fn owned(name: &str, header: &Header, prefix: &str) -> String {
    let mut kinds = Vec::new();
    kinds_named(name, header, &mut kinds, &[]);
    if kinds.is_empty() {
        type_name(name)
    } else {
        let params: Vec<String> = kinds.iter().map(|kind| format!("{prefix}{kind}")).collect();
        format!("{}<'a, {}>", type_name(name), params.join(NAME_LIST_SEPARATOR))
    }
}

/// Writes the owned structures reached from `name`, once each.
struct Structures<'h> {
    header: &'h Header,
    written: BTreeSet<String>,
    text: String,
    unmapped: Vec<String>,
    filling: Filling,
}

/// How the structures a C caller passes are filled (`filled_seeded`, `fuzz_filled`).
#[derive(Debug, Default)]
struct Filling {
    /// The seed: 0 the counter's values alone, a later one each narrow field a bit of its own index.
    seed: u32,
    /// How many narrow fields were given a value.
    narrow: u64,
    /// Whether each field is a value caller.c's fuzzer draws.
    fuzz: bool,
}

impl Structures<'_> {
    /// Returns the Rust type of one field, writing the structures it holds.
    fn field_type(&mut self, structure: &str, field: &CParam) -> Option<String> {
        let base = declared_type(&field.base);
        let base = base.as_str();
        let mut ty = match field.pointers {
            0 => {
                if let Some((ty, _)) = self.header.field_value_type(structure, &field.name).or_else(|| self.header.value_type(base)) {
                    ty
                } else if let Some(ty) = number(base) {
                    ty.to_string()
                } else if let Some(inner) = base.strip_prefix(STRUCT_PREFIX).or_else(|| base.strip_prefix(UNION_PREFIX)) {
                    if inner == COLOR_UNION {
                        // A union of four-byte values (pipe_color_union): its words.
                        COLOR_WORDS.to_string()
                    } else {
                        self.write(inner);
                        owned(inner, self.header, "")
                    }
                } else {
                    self.unmapped.push(format!("{structure}.{}: {base}", field.name));
                    return None;
                }
            }
            1 if client_memory(structure, &field.name).is_some() => CLIENT_BYTES.to_string(),
            1 => match HANDLE_KINDS.iter().find(|(handle, _)| *handle == base) {
                Some((_, kind)) => format!("Option<&'a {}>", handle(kind, kind)),
                None => {
                    self.unmapped.push(format!("{structure}.{}: {base}*", field.name));
                    return None;
                }
            },
            _ => {
                self.unmapped.push(format!("{structure}.{}: {base} with {} pointers", field.name, field.pointers));
                return None;
            }
        };
        if let Some(array) = &field.array {
            // `A][B` is an array of arrays: the last length innermost.
            let Some(lengths) = crate::gallium_glue::array_lengths(self.header, array) else {
                self.unmapped.push(format!("{structure}.{}: array length {array}", field.name));
                return None;
            };
            for length in lengths.into_iter().rev() {
                ty = format!("[{ty}; {length}]");
            }
        }
        Some(ty)
    }

    fn write(&mut self, name: &str) {
        if !self.written.insert(name.to_string()) {
            return;
        }
        let Some(fields) = self.header.structures.get(name).cloned() else {
            self.unmapped.push(format!("{name}: no structure read"));
            return;
        };
        let mut kinds = Vec::new();
        kinds_named(name, self.header, &mut kinds, &[]);
        let generics = if kinds.is_empty() { String::new() } else { format!("<'a, {}>", kinds.join(NAME_LIST_SEPARATOR)) };
        let union = self.header.unions.iter().any(|union| union == name);
        let mut body = String::new();
        let mut carried: Vec<(String, String)> = Vec::new();
        for field in &fields {
            if let Some(reason) = left_out(name, &field.name) {
                let _ = writeln!(body, "    // `{}` is not carried: {reason}.", field.name);
                continue;
            }
            let Some(ty) = self.field_type(name, field) else { continue };
            carried.push((field_name(&field.name), ty.clone()));
            let bits = field.bits.as_ref().map(|bits| format!(" ({bits} bits in C: a value past them is refused)")).unwrap_or_default();
            let memory = client_memory(name, &field.name).map(|reason| format!(": {reason}")).unwrap_or_default();
            let _ = writeln!(body, "    /// The `{}` of `{name}`{bits}{memory}.\n    pub {}: {ty},", field.name, field_name(&field.name));
        }
        let what = if union { UNION } else { STRUCT };
        let union_note = if union { UNION_NOTE } else { "" };
        let derive = if kinds.is_empty() { DERIVED_BY_PLAIN_DATA } else { DERIVED_BY_REFERENCES };
        let _ = writeln!(
            self.text,
            "/// Mesa's `{what} {name}`, owned{}.{union_note}\n{derive}\npub struct {}{generics} {{\n{body}}}\n",
            if kinds.is_empty() { "" } else { REFERENCES_NOTE },
            type_name(name)
        );
        if let Some(filled) = crate::gallium::FILLED.iter().find(|filled| filled.structure == name) {
            self.write_defaults(filled.structure, filled.defaults, &carried);
        } else if HELD_IN_FILLED.contains(&name) {
            self.write_defaults(name, "zero (Mesa sets none)", &carried);
        }
    }

    /// `impl Default` of a structure the driver fills (G5): Mesa's defaults, from `inputs/gallium/caps-defaults.txt`
    /// for pipe_caps (u_init_pipe_screen_caps's values), zero for the others (Mesa sets none).
    fn write_defaults(&mut self, structure: &str, defaults: &str, carried: &[(String, String)]) {
        let table: BTreeMap<&str, &str> = if structure == "pipe_caps" {
            CAPS_DEFAULTS.lines().filter(|line| !line.starts_with('#') && !line.trim().is_empty()).filter_map(|line| line.split_once(" = ")).map(|(field, value)| (field.trim(), value.trim())).collect()
        } else {
            BTreeMap::new()
        };
        // (A field left out, FIELDS_LEFT_OUT, has its own reason: Mesa's default of it is not carried.)
        for field in table.keys().filter(|field| left_out(structure, field).is_none()) {
            if !carried.iter().any(|(name, _)| name == field) {
                self.unmapped.push(format!("{structure}: the default of {field}, which the structure does not carry"));
            }
        }
        let name = type_name(structure);
        let mut fields = String::new();
        for (field, ty) in carried {
            let value = table.get(field.as_str()).map_or_else(|| zero_of(ty), |value| (*value).to_string());
            let _ = writeln!(fields, "            {field}: {value},");
        }
        let _ = writeln!(self.text, "/// Mesa's defaults of `{structure}`: {defaults}.\nimpl Default for {name} {{\n    fn default() -> {name} {{\n        {name} {{\n{fields}        }}\n    }}\n}}\n");
    }
}

/// For the hostile C caller (caller.c) and its test (tests/served.rs): C assignments that set every field of Mesa's
/// structure `name` the trait carries, through `path` (`blend.`), to a value of its own (each value from its counter's
/// next, within the field's width and past every narrower C type: a bit-field of one bit is 1), the Debug text of the owned structure the trait must
/// receive for it, and the owned structure as a Rust expression (in a crate that names the trait's types). The fields
/// left out are left zero by the caller's memset.
pub fn filled(header: &Header, name: &str, path: &str, counter: &mut u64) -> Result<(String, String, String), String> {
    filled_seeded(header, name, path, counter, 0)
}

/// How many seeds past 0 `filled_seeded` takes: each narrow field (a flag, a bit-field of 8 bits or fewer, a byte) is
/// numbered from 1 in the order filled, and in seed `s` takes bit `s - 1` of its number, so that any two of up to
/// 2^NARROW_SEEDS - 2 narrow fields differ in some seed, and each is 0 in one seed and 1 in another.
pub const NARROW_SEEDS: u32 = 9;

/// `filled` for a seed: seed 0 is `filled`'s values; a later seed (1 to NARROW_SEEDS) gives every narrow field (a flag,
/// a bit-field of 8 bits or fewer, a byte) bit `seed - 1` of its number, every other field `filled`'s value. A copy that
/// takes one field's value from another of the same structure shows in some seed.
pub fn filled_seeded(header: &Header, name: &str, path: &str, counter: &mut u64, seed: u32) -> Result<(String, String, String), String> {
    let mut structures = Structures { header, written: BTreeSet::new(), text: String::new(), unmapped: Vec::new(), filling: Filling { seed, ..Filling::default() } };
    let mut assignments = String::new();
    let (debug, rust) = structures.filled(name, path, counter, &mut assignments)?;
    Ok((assignments, debug, rust))
}

/// The C assignments that fill every field of the structure `name` at `path` with a value caller.c's fuzzer draws from
/// its state `f` (`struct wc_fuzz`): each number and declared value any bits of its width, each flag either, each float
/// any of `wc_fuzz_float`'s, and each count of the structure's own array from none to one past the array.
pub fn fuzz_filled(header: &Header, name: &str, path: &str) -> Result<String, String> {
    let mut structures = Structures { header, written: BTreeSet::new(), text: String::new(), unmapped: Vec::new(), filling: Filling { fuzz: true, ..Filling::default() } };
    let mut assignments = String::new();
    let mut counter = 0;
    structures.filled(name, path, &mut counter, &mut assignments)?;
    Ok(assignments)
}

impl Structures<'_> {
    fn filled(&mut self, name: &str, path: &str, counter: &mut u64, assignments: &mut String) -> Result<(String, String), String> {
        let fields = self.header.structures.get(name).cloned().ok_or_else(|| format!("{name}: no structure read"))?;
        let mut parts = Vec::new();
        let mut rust_parts = Vec::new();
        for field in &fields {
            if left_out(name, &field.name).is_some() {
                continue;
            }
            let ty = self.field_type(name, field).ok_or_else(|| format!("{name}.{}: no type", field.name))?;
            let lengths: Vec<usize> = match &field.array {
                Some(array) => crate::gallium_glue::array_lengths(self.header, array).ok_or_else(|| format!("{name}.{}: array length {array}", field.name))?,
                None => Vec::new(),
            };
            let element = ty.trim_start_matches('[').split(';').next().unwrap_or_default().trim_start_matches('[').to_string();
            let base = declared_type(&field.base);
            let nested = base.strip_prefix("struct ").or_else(|| base.strip_prefix("union ")).map(str::to_string);
            // A width may be a define's name (`clip_plane_enable:PIPE_MAX_CLIP_PLANES`).
            let width: Option<u32> = match &field.bits {
                Some(bits) => Some(crate::gallium_glue::array_length(self.header, bits).and_then(|width| u32::try_from(width).ok()).ok_or_else(|| format!("{name}.{}: width {bits}", field.name))?),
                None => None,
            };
            let (debug, rust) = self.filled_value(name, &field.name, &format!("{path}{}", field.name), &lengths, &element, nested.as_deref(), width, counter, assignments)?;
            parts.push(format!("{}: {debug}", field_name(&field.name)));
            rust_parts.push(format!("{}: {rust}", field_name(&field.name)));
        }
        Ok((format!("{} {{ {} }}", type_name(name), parts.join(", ")), format!("{} {{ {} }}", type_name(name), rust_parts.join(", "))))
    }

    /// Returns how many elements the array holds that `field` of `structure` counts (COUNTS), if it counts one.
    fn counted_length(&self, structure: &str, field: &str) -> Option<usize> {
        let (_, _, array) = crate::gallium_glue::COUNTS.iter().find(|(counting, count, _)| *counting == structure && *count == field)?;
        let array = self.header.structures.get(structure)?.iter().find(|candidate| candidate.name == *array)?;
        crate::gallium_glue::array_length(self.header, array.array.as_deref()?)
    }

    /// One field (not a structure held by value) filled as the fuzzer draws it (`fuzz_filled`).
    #[expect(clippy::too_many_arguments, reason = "the field, where it is and its shape, as `filled_value` has them")]
    fn fuzzed(&self, structure: &str, field: &str, place: &str, element: &str, nested: Option<&str>, width: Option<u32>, assignments: &mut String) {
        if nested.is_some() {
            // (The color union, by its four words.)
            for at in 0..4 {
                let _ = writeln!(assignments, "    {place}.ui[{at}] = (uint32_t)wc_fuzz_next(f);");
            }
            return;
        }
        let length = self.counted_length(structure, field);
        let numeric = element.trim();
        let value = match (length, numeric) {
            (Some(length), _) => format!("wc_fuzz_below(f, {})", length + 2),
            (None, "f32" | "f64") => "wc_fuzz_float(f)".to_string(),
            (None, "bool") => "wc_fuzz_bits(f, 1)".to_string(),
            (None, _) => format!("wc_fuzz_bits(f, {})", width.or_else(|| number_bits(numeric)).unwrap_or(u8::BITS)),
        };
        let _ = writeln!(assignments, "    {place} = {value};");
    }

    /// The Rust type carrying the declared value a field of a structure holds (`u32` or `i32`), as the header says.
    fn carrier(&self, structure: &str, field: &str) -> Option<&'static str> {
        let declared = self.header.structures.get(structure)?.iter().find(|candidate| candidate.name == field)?;
        self.header.field_value_type(structure, field).or_else(|| self.header.value_type(&declared.base)).map(|(_, rust)| rust)
    }

    /// One field (an element of it where `lengths` remain): the C assignments, the Debug text and the Rust expression.
    #[expect(clippy::too_many_arguments, reason = "the field, where it is, its shape and the counter")]
    fn filled_value(&mut self, structure: &str, field: &str, place: &str, lengths: &[usize], element: &str, nested: Option<&str>, width: Option<u32>, counter: &mut u64, assignments: &mut String) -> Result<(String, String), String> {
        if let Some((first, rest)) = lengths.split_first() {
            let mut items = Vec::new();
            let mut rust_items = Vec::new();
            for at in 0..*first {
                let (debug, rust) = self.filled_value(structure, field, &format!("{place}[{at}]"), rest, element, nested, width, counter, assignments)?;
                items.push(debug);
                rust_items.push(rust);
            }
            return Ok((format!("[{}]", items.join(", ")), format!("[{}]", rust_items.join(", "))));
        }
        if self.filling.fuzz && nested.is_none_or(|inner| inner == "pipe_color_union") {
            self.fuzzed(structure, field, place, element, nested, width, assignments);
            return Ok((String::new(), String::new()));
        }
        if nested == Some("pipe_color_union") {
            // A union of four words (pipe_color_union): its words, each past every narrower type.
            let mut words = Vec::new();
            for at in 0..4 {
                *counter += 1;
                let word = past_narrower(u32::BITS) + *counter;
                let _ = writeln!(assignments, "    {place}.ui[{at}] = {word}u;");
                words.push(word.to_string());
            }
            let words = format!("[{}]", words.join(", "));
            return Ok((words.clone(), words));
        }
        if let Some(inner) = nested {
            return self.filled(inner, &format!("{place}."), counter, assignments);
        }
        *counter += 1;
        // (A count of the structure's own array counts all of it: COUNTS refuses one past it.)
        let length = self.counted_length(structure, field);
        let numeric = element.trim();
        // (A number wider than a byte takes a value past every narrower type, so that a copy through one loses it.)
        let value = match (length, width.or_else(|| number_bits(numeric))) {
            (Some(length), _) => u64::try_from(length).unwrap_or(u64::MAX),
            (None, Some(bits)) => {
                // (A bit-field's values are all within its width; a whole number's are below its sign bit here, whether
                // its type is signed or not, as a declared value's may be; the sign bit is given below, by type.)
                let top = if width.is_some() { bits } else { bits - 1 };
                let (least, most) = (past_narrower(bits), u64::MAX >> (64 - top.clamp(1, 64)));
                least + *counter % (most - least + 1)
            }
            (None, None) => 1000 + *counter,
        };
        // (A later seed gives a narrow field a bit of its own number instead: see `filled_seeded`. A count keeps its array's
        // length.)
        let narrow = length.is_none() && (numeric == "bool" || numeric == "u8" || numeric == "i8" || width.is_some_and(|bits| bits <= u8::BITS));
        if narrow {
            self.filling.narrow += 1;
        }
        if narrow && self.filling.seed > 0 {
            let bit = (self.filling.narrow >> (self.filling.seed - 1)) & 1;
            let (c, shown) = match (numeric, values_name(numeric)) {
                ("bool", _) => (bit.to_string(), (bit == 1).to_string()),
                (_, Some(name)) => (bit.to_string(), format!("{name}({bit})")),
                _ => (bit.to_string(), bit.to_string()),
            };
            let rust = match values_name(numeric) {
                Some(_) => format!("{numeric}({bit})"),
                None => shown.clone(),
            };
            let _ = writeln!(assignments, "    {place} = {c};");
            return Ok((shown, rust));
        }
        let (c, debug, rust) = match numeric {
            "f32" | "f64" => (format!("{value}.25f"), format!("{value}.25"), format!("{value}.25")),
            // Flags change every second field, so that both values cross the glue (the two vertex elements, six fields
            // apart, take one each).
            "bool" if *counter % 4 < 2 => ("0".to_string(), "false".to_string(), "false".to_string()),
            "bool" => ("1".to_string(), "true".to_string(), "true".to_string()),
            // (A declared value that is not a bit-field takes its carrier's sign bit as a whole number does.)
            values if values.starts_with("values::") => {
                let name = values.trim_start_matches("values::");
                match self.carrier(structure, field).filter(|_| width.is_none() && length.is_none()) {
                    Some("u32") => {
                        let signed = value + (1 << (u32::BITS - 1));
                        (format!("{signed}u"), format!("{name}({signed})"), format!("{values}({signed})"))
                    }
                    Some("i32") => (format!("-{value}"), format!("{name}(-{value})"), format!("{values}(-{value})")),
                    _ => (value.to_string(), format!("{name}({value})"), format!("{values}({value})")),
                }
            }
            // (A whole number wider than a byte that is not a bit-field nor a count takes its sign bit too: an unsigned
            // one the value with its top bit set, a signed one the value negated; so a copy or a check wrong only at the
            // sign bit changes it. Every lower bit still varies with the counter.)
            "u16" | "u32" | "u64" if width.is_none() && length.is_none() => {
                let top = number_bits(numeric).map_or(0, |bits| 1_u64 << (bits - 1));
                let signed = value + top;
                let suffix = if numeric == "u64" { "ull" } else { "u" };
                (format!("{signed}{suffix}"), signed.to_string(), signed.to_string())
            }
            "i16" | "i32" | "i64" if width.is_none() && length.is_none() => (format!("-{value}"), format!("-{value}"), format!("-{value}")),
            "u8" | "i8" | "u16" | "i16" | "u32" | "i32" | "u64" | "i64" => (value.to_string(), value.to_string(), value.to_string()),
            other => return Err(format!("{structure}.{field}: no value for a field of {other}")),
        };
        let _ = writeln!(assignments, "    {place} = {c};");
        Ok((debug, rust))
    }
}

/// The name of a declared value's type (`Format` of `values::Format`), or none for any other type.
fn values_name(ty: &str) -> Option<&str> {
    ty.strip_prefix("values::")
}

/// The structures a filled structure holds by value, which take defaults too (pipe_caps holds pipe_mesh_caps).
pub(crate) const HELD_IN_FILLED: &[&str] = &["pipe_mesh_caps"];

/// Mesa's defaults of pipe_caps (u_init_pipe_screen_caps), one field a line.
const CAPS_DEFAULTS: &str = include_str!("../inputs/gallium/caps-defaults.txt");

/// Returns the bits of a whole number of a Rust type, a declared value's its number's (every one of values.rs is 32 bits).
fn number_bits(ty: &str) -> Option<u32> {
    match ty {
        "u8" | "i8" => Some(u8::BITS),
        "u16" | "i16" => Some(u16::BITS),
        "u32" | "i32" => Some(u32::BITS),
        "u64" | "i64" => Some(u64::BITS),
        declared if declared.starts_with("values::") => Some(u32::BITS),
        _ => None,
    }
}

/// The least value a number `bits` wide holds that no narrower C type holds (2^8 past 8 bits, 2^16 past 16, 2^32 past
/// 32); 1 for 8 or fewer, the least value that is not zero.
fn past_narrower(bits: u32) -> u64 {
    match bits {
        0..=8 => 1,
        9..=16 => 1 << u8::BITS,
        17..=32 => 1 << u16::BITS,
        _ => 1 << u32::BITS,
    }
}

/// Whether a Rust type is one of the numbers `number` gives.
fn is_number(ty: &str) -> bool {
    matches!(ty, "u8" | "i8" | "u16" | "i16" | "u32" | "i32" | "u64" | "i64")
}

/// The zero of a field's Rust type.
fn zero_of(ty: &str) -> String {
    if let Some(inner) = ty.strip_prefix('[').and_then(|rest| rest.strip_suffix(']'))
        && let Some((element, length)) = inner.rsplit_once("; ")
    {
        return format!("[{}; {length}]", zero_of(element));
    }
    match ty {
        "bool" => "false".to_string(),
        "f32" | "f64" => "0.0".to_string(),
        values if values.starts_with("values::") => format!("{values}(0)"),
        number if is_number(number) => "0".to_string(),
        // A structure held by value: its own defaults (written with it).
        structure => format!("{structure}::default()"),
    }
}

/// Returns whether a pointer's method goes on the screen's trait, not on the context's.
fn on_screen(entry: &Entry) -> bool {
    entry.structure == PIPE_SCREEN
}

/// Returns the kinds of objects a method reads or takes in place of a C handle: one method per kind.
fn split_kinds(entry: &Entry) -> Vec<Option<&'static str>> {
    // A turn that also reads another kind (end_query: an active query turned back, an end-only query only ended) is one
    // method for the turned kind and one for the read kind.
    let turned = entry.roles.iter().find_map(|role| if let Role::TurnsOrGivesBack(from, _, _) = role { Some(*from) } else { None });
    let read = entry.roles.iter().find_map(|role| if let Role::Reads([kind]) = role { Some(*kind) } else { None });
    if let (Some(turned), Some(read)) = (turned, read) {
        return vec![Some(turned), Some(read)];
    }
    for role in entry.roles {
        match role {
            Role::GivesBack(kinds) | Role::Makes(kinds) if kinds.len() > 1 => return kinds.iter().map(|kind| Some(*kind)).collect(),
            Role::Reads(kinds) if kinds.len() > 1 => return kinds.iter().map(|kind| Some(*kind)).collect(),
            _ => {}
        }
    }
    vec![None]
}

/// Returns a method's name for one of its kinds: the pointer's, with the kind for the kinds after the first.
///
/// The transfer helper's vtable (u_transfer_helper.h), whose names are pipe_context's own, is named `helper_`.
fn method_name(entry: &Entry, kind: Option<&str>, first: bool) -> String {
    let pointer = if entry.structure == TRANSFER_TABLE { format!("{HELPER_PREFIX}{}", entry.pointer) } else { entry.pointer.to_string() };
    match kind {
        Some(kind) if !first => format!("{pointer}{WORD_SEPARATOR}{}", crate::names::snake_case(kind)),
        _ => pointer,
    }
}

/// Returns a kind's type in a method: `Self::Resource` in the screen's trait.
///
/// In the context's trait it is `<Self::Screen as Gallium>::Resource`.
fn kind_type(kind: &str, screen: bool) -> String {
    if screen { format!("{OWN_KIND}{kind}") } else { format!("{SCREENS_KIND}{kind}") }
}

/// Returns a kind's handle in a method: `Arc<..>` for a counted kind.
fn handle_type(kind: &str, screen: bool) -> String {
    handle(kind, &kind_type(kind, screen))
}

/// Returns an owned structure's type in a method, with its handles' type parameters.
fn owned_in_method(name: &str, header: &Header, screen: bool) -> String {
    let mut kinds = Vec::new();
    kinds_named(name, header, &mut kinds, &[]);
    if kinds.is_empty() {
        type_name(name)
    } else {
        let params: Vec<String> = kinds.iter().map(|kind| kind_type(kind, screen)).collect();
        format!("{}<'_, {}>", type_name(name), params.join(NAME_LIST_SEPARATOR))
    }
}

/// Returns one method's parameters and return, from the pointer's C form and roles.
fn signature(entry: &Entry, function: &CFunction, kind: Option<&str>, header: &Header, structures: &mut Structures<'_>) -> Result<(Vec<String>, String), String> {
    let screen = on_screen(entry);
    let mut params = Vec::new();
    let mut ret = String::new();
    let made_kind = || {
        entry.roles.iter().find_map(|role| match role {
            Role::Makes(kinds) => Some(kind.unwrap_or(kinds[0])),
            _ => None,
        })
    };
    // The kind a turn takes by value, when this method is the turn's (not the read kind's of the same pointer).
    let turns = entry.roles.iter().find_map(|role| match role {
        Role::TurnsOrGivesBack(from, to, _) if kind.is_none_or(|k| k == *from) => Some((*from, *to)),
        _ => None,
    });
    let names: Vec<String> = function
        .params
        .iter()
        .enumerate()
        .map(|(at, param)| if param.name.is_empty() { format!("arg{at}") } else { field_name(&param.name) })
        .collect();
    // Bytes read are a slice whose length is the `size` parameter, wherever it stands: no parameter of its own.
    let reads_bytes = function.params.iter().any(|param| param.pointers == 1 && param.base.strip_prefix(CONST_PREFIX) == Some(c_types::VOID));
    for (at, param) in function.params.iter().enumerate() {
        let base = param.base.trim_start_matches(CONST_PREFIX);
        let is_const = param.base.starts_with(CONST_PREFIX);
        let name = &names[at];
        if at == 0 || (reads_bytes && param.name == BYTES_READ) {
            continue;
        }
        // A value: of the enumeration a line names, of a type the header gives, or a number.
        if param.pointers == 0 {
            if let Some(ty) = param_value(header, entry.pointer, &param.name).or_else(|| header.value_type(base).map(|(ty, _)| ty)) {
                params.push(format!("{name}: {ty}"));
                continue;
            }
            if let Some(ty) = number(base) {
                // A count is its list's length, unless the list may be NULL (then None unbinds that many slots). The count
                // itself, a number, is no list.
                let list_nullable = counted_list(function, at).is_some_and(|list| nullable(entry.pointer, &list.name));
                let left_out = (is_count(function, at) && !list_nullable) || counts_the_list_before(function, at);
                if !left_out {
                    params.push(format!("{name}: {ty}"));
                }
                continue;
            }
        }
        let param_text = match (base, param.pointers) {
            (c_types::VOID, 1) if !is_const && CARRIED_AS_A_NUMBER.contains(&entry.pointer) => {
                format!("{name}: u64")
            }
            (c_types::VOID, 1) if is_const => format!("{name}: &[u8]"),
            (c_types::VOID, 1) => {
                // An object of the pointer's kind: given back by value, bound as an option.
                let role_kind = entry.roles.iter().find_map(|role| match role {
                    Role::GivesBack(kinds) => Some((kind.unwrap_or(kinds[0]), true)),
                    Role::Binds(of) => Some((*of, false)),
                    _ => None,
                });
                match role_kind {
                    Some((k, true)) => format!("{name}: {}", kind_type(k, screen)),
                    Some((k, false)) => format!("{name}: Option<&{}>", kind_type(k, screen)),
                    None => return Err(format!("{}.{} {name}: void* with no kind", entry.structure, entry.pointer)),
                }
            }
            (c_types::VOID, 2) | (SAMPLER_VIEW_HANDLE | STREAM_OUTPUT_HANDLE, 2) => {
                let k = entry.roles.iter().find_map(|role| if let Role::Binds(of) = role { Some(*of) } else { None }).ok_or("slots of no kind")?;
                if nullable(entry.pointer, &param.name) {
                    format!("{name}: Option<&[Option<&{}>]>", handle_type(k, screen))
                } else {
                    format!("{name}: &[Option<&{}>]", handle_type(k, screen))
                }
            }
            (FENCE_HANDLE, 2) => {
                ret = rust_types::optional(&kind_type(FENCE, screen));
                continue;
            }
            (TRANSFER_HANDLE, 2) => continue,
            (TRANSFER_HANDLE, 1) => {
                if entry.roles.iter().any(|role| matches!(role, Role::GivesBack(_))) {
                    format!("{name}: {}, written: &[u8]", kind_type(MAPPING, screen))
                } else {
                    format!("{name}: &{}, written: &[u8]", kind_type(MAPPING, screen))
                }
            }
            (FENCE_HANDLE, 1) => format!("{name}: &{}", handle_type(FENCE, screen)),
            (CONTEXT_HANDLE, 1) => format!("{name}: Option<&{}>", kind_type(CONTEXT, screen)),
            (QUERY_HANDLE, 1) => {
                let gives = entry.roles.iter().any(|role| matches!(role, Role::GivesBack(_)));
                match (turns, kind) {
                    (Some((from, _)), _) => format!("{name}: {}", kind_type(from, screen)),
                    (None, Some(k)) if gives => format!("{name}: {}", kind_type(k, screen)),
                    (None, Some(k)) if nullable(entry.pointer, &param.name) && split_kinds(entry).first() == Some(&Some(k)) => format!("{name}: Option<&{}>", kind_type(k, screen)),
                    (None, Some(k)) => format!("{name}: &{}", kind_type(k, screen)),
                    (None, None) => format!("{name}: &{}", kind_type(QUERY, screen)),
                }
            }
            (RESOURCE_HANDLE, 1) if is_const => {
                structures.write(RESOURCE_STRUCTURE);
                format!("{name}: &{}", owned_in_method(RESOURCE_STRUCTURE, header, screen))
            }
            (RESOURCE_HANDLE, 1) => {
                format!("{name}: &{}", handle_type(RESOURCE, screen))
            }
            (SAMPLER_VIEW_HANDLE, 1) if is_const => {
                structures.write(SAMPLER_VIEW_STRUCTURE);
                format!("{name}: &{}", owned_in_method(SAMPLER_VIEW_STRUCTURE, header, screen))
            }
            (SAMPLER_VIEW_HANDLE, 1) => {
                format!("{name}: &{}", handle_type(SAMPLER_VIEW, screen))
            }
            (STREAM_OUTPUT_HANDLE, 1) => format!("{name}: &{}", handle_type(STREAM_OUTPUT_TARGET, screen)),
            (SHADER_STATE | COMPUTE_STATE, 1) => {
                let shader = made_kind().ok_or("a program for no shader kind")?;
                let received = SHADERS.iter().find(|(kind, _)| *kind == shader).map(|(_, received)| *received).ok_or("no received program")?;
                let inner = base.trim_start_matches(STRUCT_PREFIX);
                structures.write(inner);
                let compiler = kind_type(COMPILER, screen);
                format!("program: <{compiler} as wcontainers_mesa_compiler::MesaCompiler>::{received}, {name}: &{}", owned_in_method(inner, header, screen))
            }
            (c_types::UNSIGNED, 1) if is_const => format!("{name}: &[u32]"),
            (QUERY_RESULT, 1) => format!("{name}: &mut [u8]"),
            (COLOR_HANDLE, 1) => format!("{name}: &{COLOR_WORDS}"),
            (plain, 1) if is_mesa_data(plain) => {
                let inner = plain.trim_start_matches(STRUCT_PREFIX).trim_start_matches(UNION_PREFIX);
                structures.write(inner);
                let counted = (0..at).any(|before| function.params[before].pointers == 0 && is_count(function, before))
                    || (at + 1 < function.params.len() && counts_the_list_before(function, at + 1));
                let ty = owned_in_method(inner, header, screen);
                match (counted, nullable(entry.pointer, &param.name)) {
                    (true, true) => format!("{name}: Option<&[{ty}]>"),
                    (true, false) => format!("{name}: &[{ty}]"),
                    (false, true) => format!("{name}: Option<&{ty}>"),
                    (false, false) => format!("{name}: &{ty}"),
                }
            }
            (plain, 0) if plain.starts_with(STRUCT_PREFIX) && is_mesa_data(plain) => {
                let inner = plain.trim_start_matches(STRUCT_PREFIX);
                structures.write(inner);
                format!("{name}: {}", owned_in_method(inner, header, screen))
            }
            _ => return Err(format!("{}.{} {name}: {base} with {} pointers: no rule", entry.structure, entry.pointer, param.pointers)),
        };
        params.push(param_text);
    }
    // The return.
    let rbase = function.ret.base.trim_start_matches(CONST_PREFIX);
    if ret.is_empty() {
        ret = match (rbase, function.ret.pointers) {
            (c_types::VOID, 0) => String::new(),
            (c_types::CHAR, 1) => OWNED_BYTES.to_string(),
            (c_types::VOID, 1) if entry.pointer.ends_with(MAP_SUFFIX) => format!("{MAPPED_START}{}{GENERIC_CLOSE}{GENERIC_CLOSE}", kind_type(MAPPING, screen)),
            (_, 1) => rust_types::optional(&kind_type(made_kind().ok_or_else(|| format!("{}: returns an object of no kind", entry.pointer))?, screen)),
            // A turn that fails hands back what it took: Mesa keeps its handle (each turn's reason in the plan).
            (rust_types::BOOL, 0) => match turns {
                Some((from, to)) => format!("{RESULT_START}{}{NAME_LIST_SEPARATOR}{}{GENERIC_CLOSE}", kind_type(to, screen), kind_type(from, screen)),
                None => rust_types::BOOL.to_string(),
            },
            (b, 0) => match header.value_type(b) {
                Some((ty, _)) => ty,
                None => number(b).ok_or_else(|| format!("{}: returns {b}", entry.pointer))?.to_string(),
            },
            (b, n) => return Err(format!("{}: returns {b} with {n} pointers", entry.pointer)),
        };
    }
    Ok((params, ret))
}

/// The methods of a plan's pointers, as the trait layer writes them, and what failed.
struct Methods {
    /// The screen's trait's methods.
    screen: String,
    /// The context's trait's methods.
    context: String,
    /// Each method as written, for the recording implementation.
    ///
    /// On the screen's trait or the context's, its name, its parameters and its return.
    written: Vec<(bool, String, Vec<String>, String)>,
    /// How many methods.
    count: usize,
    /// Each pointer not in the headers and each parameter no rule maps.
    failures: Vec<String>,
}

/// Writes the method of each pointer of the plan, one per kind it reads.
///
/// A count, a pointer Mesa's own function fills and one the same as another have none.
fn methods_of(plan: &[Entry], header: &Header, structures: &mut Structures<'_>) -> Methods {
    let mut screen_methods = String::new();
    let mut context_methods = String::new();
    let mut failures = Vec::new();
    let mut methods = usize::MIN;
    // Each method as written (on the screen's trait or the context's, name, parameters, return), for the recording
    // implementation.
    let mut written: Vec<(bool, String, Vec<String>, String)> = Vec::new();
    for entry in plan {
        // A count is the kind's Clone and Drop, kept by the glue.
        // A pointer Mesa's own function fills, or the same function as another, is the direct crate's, not a method.
        if entry.roles.iter().all(|role| matches!(role, Role::Counts(_) | Role::MesaFills(_) | Role::SameAs(_))) {
            continue;
        }
        let Some(function) = header.callbacks.get(entry.structure).and_then(|callbacks| callbacks.iter().find(|function| function.name == entry.pointer)) else {
            failures.push(format!("{}.{}: not in the headers", entry.structure, entry.pointer));
            continue;
        };
        for (at, kind) in split_kinds(entry).into_iter().enumerate() {
            match signature(entry, function, kind, header, structures) {
                Ok((params, ret)) => {
                    let name = method_name(entry, kind, at == 0);
                    // Clippy counts every parameter, the receiver among them, and each `a: A, b: B` of one param text.
                    let arguments = 1 + params.iter().map(|param| param.matches(FIELD_SEPARATOR).count()).sum::<usize>();
                    written.push((on_screen(entry), name.clone(), params.clone(), ret.clone()));
                    let receiver = std::iter::once(rust_types::RECEIVER.to_string()).chain(params).collect::<Vec<_>>().join(NAME_LIST_SEPARATOR);
                    let arrow = if ret.is_empty() { String::new() } else { format!(" -> {ret}") };
                    let target = if on_screen(entry) { &mut screen_methods } else { &mut context_methods };
                    let of_kind = kind.map(|kind| format!(", on a {kind}")).unwrap_or_default();
                    let _ = writeln!(target, "    /// Mesa's `{}.{}`{of_kind}, called first at {}.", entry.structure, entry.pointer, entry.caller);
                    if let Some(why) = entry.roles.iter().find_map(|role| match role {
                        Role::TurnsOrGivesBack(from, _, why) if kind.is_none_or(|k| k == *from) => Some(*why),
                        _ => None,
                    }) {
                        let _ = writeln!(target, "    ///\n    /// A failure hands back what it took: {why}.");
                    }
                    if arguments > rust_types::MOST_ARGUMENTS {
                        let _ = writeln!(target, "    #[expect(clippy::too_many_arguments, reason = \"the pointer's parameters, as Mesa's header declares them\")]");
                    }
                    let _ = writeln!(target, "    fn {name}({receiver}){arrow};\n");
                    methods += 1;
                }
                Err(error) => failures.push(error),
            }
        }
    }
    Methods { screen: screen_methods, context: context_methods, written, count: methods, failures }
}

pub fn generate(in_scope: &str, texts: &[String], out: &std::path::Path) -> Result<String, String> {
    crate::gallium::check(PLAN, in_scope, &crate::cheader::read(texts))?;
    let mut header = crate::cheader::read(texts);
    let values = crate::gallium_values::collect(&header)?;
    header.value_types = values.types();
    header.known_numbers = values.known.clone();
    header.field_value_types = values.field_types(&header.field_families);
    let header = header;
    let mut structures = Structures { header: &header, written: BTreeSet::new(), text: String::new(), unmapped: Vec::new(), filling: Filling::default() };
    let Methods { screen: mut screen_methods, context: context_methods, mut written, count: mut methods, mut failures } = methods_of(PLAN, &header, &mut structures);
    // The fields the driver fills once (G5), each a method changing Mesa's defaults in place.
    for filled in crate::gallium::FILLED {
        structures.write(filled.structure);
        let name = type_name(filled.structure);
        let mut filled_params: Vec<String> = Vec::new();
        if filled.by_stage {
            filled_params.push(STAGE_PARAMETER.to_string());
        }
        filled_params.push(format!("caps: &mut {name}"));
        let of_stage = if filled.by_stage { STAGE_NOTE } else { "" };
        let _ = writeln!(
            screen_methods,
            "    /// Mesa's `pipe_screen.{}`{of_stage}, filled once when the screen is made and read from then on (first at {}): `caps`\n    /// holds {} for the implementation to change.\n    fn {}(&self, {});\n",
            filled.field, filled.reader, filled.defaults, filled.field, filled_params.join(NAME_LIST_SEPARATOR)
        );
        written.push((true, filled.field.to_string(), filled_params, String::new()));
        methods += 1;
    }
    failures.extend(structures.unmapped.iter().cloned());
    if !failures.is_empty() {
        return Err(format!("GALLIUM INTERFACE FAILED {}:{FAILURE_SEPARATOR}{}", failures.len(), failures.join(FAILURE_SEPARATOR)));
    }
    let mut interface = String::from(HEADER);
    interface.push_str(INTERFACE_HEAD);
    let _ = writeln!(interface, "{}", structures.text);
    interface.push_str(MAPPED_TYPE);
    let kinds: Vec<&str> = crate::gallium::KINDS.iter().map(|(kind, _)| *kind).filter(|kind| *kind != SCREEN).collect();
    interface.push_str(SCREEN_TRAIT_START);
    for (kind, what) in crate::gallium::KINDS.iter().filter(|(kind, _)| *kind != SCREEN) {
        let bound = if *kind == CONTEXT { CONTEXT_BOUND } else { "" };
        let _ = writeln!(interface, "    /// {}{}.\n    type {kind}{bound};\n", what[..1].to_uppercase(), &what[1..]);
    }
    interface.push_str(&screen_methods);
    interface.push_str(CONTEXT_TRAIT_START);
    interface.push_str(&context_methods);
    interface.push_str(TRAIT_END);
    let crate_folder = out.join(CRATES_FOLDER).join(GALLIUM_FOLDER);
    std::fs::create_dir_all(&crate_folder).map_err(|error| error.to_string())?;
    let glue_report = crate::gallium_glue::generate(&header, &structures.written, &values, &crate_folder)?;
    let recording_report = crate::gallium_recording::generate(&written, &header, &crate_folder, &crate::gallium_serve::lending_copies(&header)?)?;
    std::fs::write(crate_folder.join(INTERFACE_FILE), &interface).map_err(|error| error.to_string())?;
    std::fs::write(crate_folder.join(VALUES_FILE), crate::gallium_values::rust(&values, HEADER)).map_err(|error| error.to_string())?;
    std::fs::write(
        crate_folder.join(MANIFEST_FILE),
        MANIFEST,
    )
    .map_err(|error| error.to_string())?;
    let value_count: usize = values.enumerations.iter().map(|enumeration| enumeration.values.len()).sum::<usize>() + values.loose.len();
    Ok(format!(
        "GALLIUM INTERFACE: {methods} methods, {} structures, {} kinds; left out {} fields; values: {} enumerations, {value_count} values\n{glue_report}{recording_report}",
        structures.written.len(),
        kinds.len() + 1,
        FIELDS_LEFT_OUT.len(),
        values.enumerations.len()
    ))
}

/// The generation over Mesa's pinned headers with one field no rule maps added.
#[cfg(test)]
pub(crate) mod pinned_headers {
    /// Mesa's headers the generation reads, in the generator's order, under the folder fetch-mesa.sh prints.
    pub(crate) const HEADERS: [&str; 10] = [
        "source/src/compiler/shader_enums.h",
        "build/src/util/format/u_format_gen.h",
        "source/src/util/format/u_formats.h",
        "source/src/util/blend.h",
        "source/src/util/box.h",
        "source/src/gallium/include/pipe/p_defines.h",
        "source/src/gallium/include/pipe/p_state.h",
        "source/src/gallium/include/pipe/p_screen.h",
        "source/src/gallium/include/pipe/p_context.h",
        "source/src/gallium/auxiliary/util/u_transfer_helper.h",
    ];

    /// Checks that one field no rule maps, in box.h's `pipe_box`, fails the generation alone and writes nothing.
    ///
    /// It needs `GAC_MESA` (the folder fetch-mesa.sh prints), and fails when asked for without it.
    #[test]
    #[ignore = "needs GAC_MESA"]
    fn one_unmapped_field_fails_the_generation() {
        let Some(mesa) = std::env::var_os("GAC_MESA") else {
            panic!("GAC_MESA (the pinned Mesa inputs) must be set");
        };
        let in_scope = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs").join(crate::gallium_interface::GALLIUM_FOLDER).join("in-scope.txt")).expect("the scope");
        let mut texts: Vec<String> = HEADERS.iter().map(|header| std::fs::read_to_string(std::path::Path::new(&mesa).join(header)).expect("a pinned header")).collect();
        let box_header = &mut texts[4];
        assert_eq!(box_header.matches("struct pipe_box\n{\n").count(), 1, "box.h declares pipe_box once");
        *box_header = box_header.replace("struct pipe_box\n{\n", "struct pipe_box\n{\n   wc_mystery made_up;\n");
        let out = std::env::temp_dir().join(format!("gac-gallium-one-{}-{:?}", std::process::id(), std::thread::current().id()));
        let answer = super::generate(&in_scope, &texts, &out);
        let written = out.exists();
        let _ = std::fs::remove_dir_all(&out);
        assert_eq!(answer, Err("GALLIUM INTERFACE FAILED 1:\n  pipe_box.made_up: wc_mystery".to_string()));
        assert!(!written, "nothing is written when a field fails");
    }
}

/// What the crate written from Mesa's pinned headers says of a few structures and pointers, stated here from those headers.
#[cfg(test)]
mod written_crate {
    use std::collections::BTreeMap;

    /// Every file of the crate, by its path from the crate's folder.
    type Files = BTreeMap<String, String>;

    /// Returns the crate the generation writes over Mesa's pinned headers (`GAC_MESA`).
    fn written() -> Files {
        let mesa = std::env::var_os("GAC_MESA").expect("GAC_MESA (the pinned Mesa inputs) must be set");
        let in_scope = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs").join(crate::gallium_interface::GALLIUM_FOLDER).join("in-scope.txt")).expect("the scope");
        let texts: Vec<String> = super::pinned_headers::HEADERS.iter().map(|header| std::fs::read_to_string(std::path::Path::new(&mesa).join(header)).expect("a pinned header")).collect();
        let out = std::env::temp_dir().join(format!("gac-gallium-written-{}-{:?}", std::process::id(), std::thread::current().id()));
        super::generate(&in_scope, &texts, &out).expect("the generation succeeds");
        let root = out.join(crate::tree::CRATES_FOLDER).join(crate::gallium_interface::GALLIUM_FOLDER);
        let mut files = Files::new();
        let mut folders = vec![root.clone()];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder).expect("a folder").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    files.insert(path.strip_prefix(&root).expect("under the crate").to_string_lossy().into_owned(), std::fs::read_to_string(&path).expect("a text"));
                }
            }
        }
        std::fs::remove_dir_all(&out).expect("the folder is removed");
        files
    }

    /// Returns the lines of `text` from the one that is `first` to the first after it that is `last`, both kept.
    fn block(text: &str, first: &str, last: &str) -> String {
        let mut lines = text.lines().skip_while(|line| *line != first).peekable();
        assert!(lines.peek().is_some(), "no line {first}");
        let mut found = Vec::new();
        for line in lines {
            found.push(line);
            if line == last {
                break;
            }
        }
        found.join("\n")
    }

    #[test]
    #[ignore = "needs GAC_MESA"]
    fn the_crates_files_are_these_and_no_marker_is_left() {
        let files = written();
        let direct = [crate::tree::MANIFEST_FILE, "build.rs", "caller.c", crate::gallium_glue::FLAT_C_FILE, crate::gallium_glue::FLAT_H_FILE, crate::gallium_glue::FLAT_RUST_FILE, "held.rs", crate::tree::SOURCE_FILE, "registry.rs", crate::gallium_glue::SERVE_C_FILE, crate::gallium_glue::SERVE_RUST_FILE, "table.h", "tests/clang_layouts/mod.rs", "tests/layouts.rs", "tests/linked.rs", "tests/own_process/mod.rs", "tests/served.rs"];
        let mut expected: Vec<String> = direct.map(|file| format!("implementation/direct/{file}")).to_vec();
        expected.extend([crate::tree::MANIFEST_FILE, "implementation/recording/Cargo.toml", "implementation/recording/implementation.rs", crate::tree::INTERFACE_FILE, crate::gallium_interface::VALUES_FILE].map(str::to_string));
        expected.sort();
        assert_eq!(files.keys().cloned().collect::<Vec<_>>(), expected);
        for (path, text) in &files {
            let marker = text.split('@').find(|piece| !piece.is_empty() && piece.chars().all(|c| c.is_ascii_uppercase() || c == '_'));
            assert_eq!(marker, None, "{path} holds a marker of its template");
        }
    }

    /// Checks `pipe_constant_buffer` (p_state.h) flat, copied, read for its keys and owned.
    ///
    /// It holds a resource, an offset, a size and the client memory `user_buffer`, `buffer_size` bytes from its start: `buffer_offset` is
    /// the resource's (Mesa's own reader copies them so, u_inlines.h:754).
    #[test]
    #[ignore = "needs GAC_MESA"]
    fn a_constant_buffer_is_copied_field_by_field() {
        let files = written();
        let direct = |file: &str| files[&format!("implementation/direct/{file}")].as_str();
        assert_eq!(
            block(direct(crate::gallium_glue::FLAT_H_FILE), "/* Mesa's `pipe_constant_buffer`, flat. */", "};"),
            "/* Mesa's `pipe_constant_buffer`, flat. */\nstruct wc_flat_pipe_constant_buffer {\n    uintptr_t buffer;\n    uint32_t buffer_offset;\n    uint32_t buffer_size;\n    uintptr_t user_buffer;\n};"
        );
        let copier = "void wc_flat_pipe_constant_buffer_from(const struct pipe_constant_buffer *in, struct wc_flat_pipe_constant_buffer *out)";
        assert_eq!(block(direct(crate::gallium_glue::FLAT_H_FILE), "struct pipe_constant_buffer;", &format!("{copier};")), format!("struct pipe_constant_buffer;\n{copier};"));
        assert_eq!(
            block(direct(crate::gallium_glue::FLAT_C_FILE), copier, "}"),
            format!("{copier}\n{{\n    memset(out, 0, sizeof *out);\n    out->buffer = wc_key_of_resource(in->buffer);\n    out->buffer_offset = in->buffer_offset;\n    out->buffer_size = in->buffer_size;\n    out->user_buffer = (uintptr_t)in->user_buffer;\n}}")
        );
        // Each function of serve.c that gives an object's key is declared where the copies call it, and no other is.
        let declared: std::collections::BTreeSet<&str> = direct(crate::gallium_glue::FLAT_H_FILE).lines().filter_map(|line| line.strip_prefix("uintptr_t wc_key_of_")?.split('(').next()).collect();
        let called: std::collections::BTreeSet<&str> = direct(crate::gallium_glue::FLAT_C_FILE).split("wc_key_of_").skip(1).filter_map(|call| call.split('(').next()).collect();
        assert!(called.contains("resource") && called == declared, "{called:?} called, {declared:?} declared");
        let range = "0, usize::try_from(self.buffer_size).unwrap_or(usize::MAX)";
        let flat = block(direct(crate::gallium_glue::FLAT_RUST_FILE), "impl FlatConstantBuffer {", "}");
        let code: Vec<&str> = flat.lines().map(str::trim).filter(|line| !line.starts_with("///")).collect();
        assert_eq!(
            code,
            [
                "impl FlatConstantBuffer {",
                "pub fn keys(&self, keys: &mut Keys) {",
                "keys.object(ObjectKind::Resource, self.buffer);",
                &format!("keys.memory(self.user_buffer, {range});"),
                "}",
                "",
                "pub fn owned<'a, G: Gallium>(&self, held: &'a Held<G>) -> Option<wcontainers_gallium::ConstantBuffer<'a, G::Resource>> {",
                "Some(wcontainers_gallium::ConstantBuffer {",
                "buffer: held.resource(self.buffer)?,",
                "buffer_offset: self.buffer_offset,",
                "buffer_size: self.buffer_size,",
                &format!("user_buffer: held.memory(self.user_buffer, {range})?,"),
                "})",
                "}",
                "}",
            ]
        );
    }

    /// Checks what flat.c and flat.rs say of a field's place and size, four numbers each, for the test that compares them.
    ///
    /// `pipe_blend_color` (p_state.h) holds only `color`, four floats, the first field of all; the next is a bit-field of one bit,
    /// which C gives no offset; `pipe_blit_info`'s `dst.format` is an enumeration, whose size is the compiler's.
    #[test]
    #[ignore = "needs GAC_MESA"]
    fn a_fields_place_and_size_are_told_in_both_languages() {
        let files = written();
        let c = &files["implementation/direct/flat.c"];
        let first = block(c, "        case 0: return offsetof(struct wc_flat_pipe_blend_color, color);", "        case 6: case 7: return WC_BIT_FIELD;");
        assert_eq!(
            first.lines().map(str::trim).collect::<Vec<_>>(),
            [
                "case 0: return offsetof(struct wc_flat_pipe_blend_color, color);",
                "case 1: return sizeof(((struct wc_flat_pipe_blend_color *)0)->color);",
                "case 2: return offsetof(struct pipe_blend_color, color);",
                "case 3: return sizeof(((struct pipe_blend_color *)0)->color);",
                "case 4: return offsetof(struct wc_flat_pipe_blend_state, independent_blend_enable);",
                "case 5: return sizeof(((struct wc_flat_pipe_blend_state *)0)->independent_blend_enable);",
                "case 6: case 7: return WC_BIT_FIELD;",
            ]
        );
        let row = |structure: &str, field: &str| {
            let start = format!("    FieldLayout {{ structure: \"{structure}\", field: \"{field}\", ");
            let rows: Vec<&str> = files["implementation/direct/flat.rs"].lines().filter_map(|line| line.strip_prefix(&start)).collect();
            assert_eq!(rows.len(), 1, "{structure}.{field}");
            rows[0].split("flat_size: ").nth(1).unwrap_or_default().to_string()
        };
        assert_eq!(row("pipe_blend_color", "color"), "core::mem::size_of::<[f32; 4]>(), bits: 0, same_size: true, at_least: false },");
        assert_eq!(row("pipe_blend_state", "independent_blend_enable"), "core::mem::size_of::<u32>(), bits: 1, same_size: false, at_least: false },");
        assert_eq!(row("pipe_blend_state", "rt"), "core::mem::size_of::<[FlatRtBlendState; 8]>(), bits: 0, same_size: false, at_least: false },");
        assert_eq!(row("pipe_blit_info.dst", "format"), "core::mem::size_of::<u32>(), bits: 0, same_size: true, at_least: true },");
    }

    /// Checks how a flat copy holds an array of structures, a structure and a value of a declared width.
    ///
    /// `pipe_framebuffer_state` (p_state.h) holds eight `pipe_surface` colors, a depth one, a resource and `_pad`, a bit-field of 6;
    /// `pipe_blend_color` holds only four floats, so its copy names no key, holds nothing and is never refused.
    #[test]
    #[ignore = "needs GAC_MESA"]
    fn an_array_of_structures_is_copied_element_by_element() {
        assert_eq!([crate::gallium_glue::c_flat("pipe_draw_info.index"), crate::gallium_glue::rust_flat("pipe_draw_info.index")], ["wc_flat_pipe_draw_info__index", "FlatDrawInfoIndex"]);
        let files = written();
        let direct = |file: &str| files[&format!("implementation/direct/{file}")].as_str();
        let copy = block(direct(crate::gallium_glue::FLAT_C_FILE), "void wc_flat_pipe_framebuffer_state_from(const struct pipe_framebuffer_state *in, struct wc_flat_pipe_framebuffer_state *out)", "}");
        for line in ["    for (unsigned i0 = 0; i0 < 8; i0++) {", "        out->cbufs[i0].level = in->cbufs[i0].level;", "        out->cbufs[i0].texture = wc_key_of_resource(in->cbufs[i0].texture);", "    out->zsbuf.texture = wc_key_of_resource(in->zsbuf.texture);", "    out->viewmask = in->viewmask;"] {
            assert!(copy.lines().any(|copied| copied == line), "{line}\n{copy}");
        }
        // `pipe_clip_state` (p_state.h) holds `float ucp[PIPE_MAX_CLIP_PLANES][4]`, an array of arrays: a loop inside a loop.
        let clip = block(direct(crate::gallium_glue::FLAT_C_FILE), "void wc_flat_pipe_clip_state_from(const struct pipe_clip_state *in, struct wc_flat_pipe_clip_state *out)", "}");
        let loops: Vec<&str> = clip.lines().skip(3).collect();
        assert_eq!(loops, ["    for (unsigned i0 = 0; i0 < 8; i0++) {", "        for (unsigned i1 = 0; i1 < 4; i1++) {", "            out->ucp[i0][i1] = in->ucp[i0][i1];", "        }", "    }", "}"]);
        let flat = block(direct(crate::gallium_glue::FLAT_RUST_FILE), "impl FlatFramebufferState {", "}");
        for line in [
            "        for element0 in &self.cbufs {",
            "            element0.keys(keys);",
            "        self.zsbuf.keys(keys);",
            "            _pad: within(self._pad, 6)?,",
            "            pls_enabled: flag(self.pls_enabled)?,",
            "            cbufs: each(&self.cbufs, |element0| element0.owned(held))?,",
            "            zsbuf: self.zsbuf.owned(held)?,",
        ] {
            assert!(flat.lines().any(|written| written == line), "{line}\n{flat}");
        }
        let color = block(direct(crate::gallium_glue::FLAT_RUST_FILE), "impl FlatBlendColor {", "}");
        for line in ["    pub fn keys(&self, _keys: &mut Keys) {", "    pub fn owned<G: Gallium>(&self, _held: &Held<G>) -> wcontainers_gallium::BlendColor {", "            color: self.color,"] {
            assert!(color.lines().any(|written| written == line), "{line}\n{color}");
        }
        let index = block(direct(crate::gallium_glue::FLAT_RUST_FILE), "impl FlatDrawInfoIndex {", "}");
        for line in ["        keys.memory(self.user, 0, keys.index_bytes);", "            user: held.memory(self.user, 0, held.index_bytes)?,"] {
            assert!(index.lines().any(|written| written == line), "{line}\n{index}");
        }
    }

    /// Checks the methods of the pointers whose answer hands an object back, as the interface and the recording write them.
    ///
    /// A begin turns a query into an active one or gives the query back, and an end the other way; a map gives a mapping or none.
    #[test]
    #[ignore = "needs GAC_MESA"]
    fn a_query_is_turned_or_given_back_and_a_map_may_give_none() {
        let files = written();
        let of = |kind: &str| format!("<Self::Screen as Gallium>::{kind}");
        let (query, active) = (of(crate::gallium::QUERY), of("ActiveQuery"));
        let methods = [
            format!("fn begin_query(&self, q: {query}) -> Result<{active}, {query}>"),
            format!("fn end_query(&self, q: {active}) -> Result<{query}, {active}>"),
            format!("fn buffer_map(&self, resource: &Arc<{}>, level: u32, usage: values::MapFlags, arg4: &PipeBox) -> Option<Mapped<{}>>", of(crate::gallium::RESOURCE), of(crate::gallium::MAPPING)),
            // A number whose values Mesa declares apart (p_defines.h `pipe_query_type`, `pipe_flush_flags`) is of their type.
            format!("fn create_query(&self, query_type: values::QueryType, index: u32) -> Option<{query}>"),
            format!("fn flush(&self, flags: values::FlushFlags) -> Option<{}>", of(crate::gallium::FENCE)),
            // The screen's own: a resource is made from a template of its fields, and `nboxes` counts the boxes of `subbox`, none among them.
            "fn resource_create(&self, templat: &ResourceTemplate) -> Option<Self::Resource>".to_string(),
            "fn flush_frontbuffer(&self, ctx: Option<&Self::Context>, resource: &Arc<Self::Resource>, level: u32, layer: u32, winsys_drawable_handle: u64, subbox: &[PipeBox])".to_string(),
        ];
        // Every kind of object but the screen and its context, whose types are its own, is one plain object of the recording.
        let recorded: Vec<&str> = files["implementation/recording/implementation.rs"].lines().filter_map(|line| line.strip_prefix("    type ")?.strip_suffix(" = Object;")).collect();
        let kinds = [crate::gallium::RESOURCE, crate::gallium::FENCE, "Blend", "DepthStencilAlpha", "Rasterizer", "Sampler", "VertexElements", "VertexShader", "FragmentShader", "GeometryShader", "TessControlShader", "TessEvaluationShader", "ComputeShader", crate::gallium::SAMPLER_VIEW, crate::gallium::STREAM_OUTPUT_TARGET, crate::gallium::QUERY, "ActiveQuery", "EndOnlyQuery", crate::gallium::MAPPING];
        assert_eq!(recorded, kinds);
        for method in &methods {
            assert_eq!(files[crate::tree::INTERFACE_FILE].lines().filter(|line| line.trim() == format!("{method};")).count(), 1, "{method}");
        }
    }

    /// Checks a method of each form p_context.h gives a pointer, whole, with what is said before it.
    ///
    /// A caller's bytes are `const void *` with a size, which is their length; a `struct pipe_transfer *` is a mapping, given back by an unmap and only read by
    /// a flush; a `struct pipe_query *` is of the kind each caller holds; a shader comes with the compiler's program of its stage; a
    /// `union pipe_color_union` is four words; and more than seven parameters, the context among them, are said to be Mesa's.
    #[test]
    #[ignore = "needs GAC_MESA"]
    fn a_method_of_each_form_is_mesas_pointer() {
        let files = written();
        let interface = &files[crate::tree::INTERFACE_FILE];
        let of = |kind: &str| format!("<Self::Screen as Gallium>::{kind}");
        let received = |stage: &str| format!("<{} as wcontainers_mesa_compiler::MesaCompiler>::Received{stage}", of(crate::gallium_interface::COMPILER));
        let (resource, query, end_only) = (of(crate::gallium::RESOURCE), of(crate::gallium::QUERY), of("EndOnlyQuery"));
        let methods = [
            format!("fn buffer_subdata(&self, arg1: &Arc<{resource}>, usage: values::MapFlags, offset: u32, data: &[u8])"),
            format!("fn buffer_unmap(&self, transfer: {}, written: &[u8])", of(crate::gallium::MAPPING)),
            format!("fn helper_transfer_flush_region(&self, ptrans: &{}, written: &[u8], box_: &PipeBox)", of(crate::gallium::MAPPING)),
            format!("fn destroy_query(&self, q: {query})"),
            format!("fn destroy_query_end_only_query(&self, q: {end_only})"),
            format!("fn end_query_end_only_query(&self, q: &{end_only}) -> bool"),
            format!("fn get_query_result(&self, q: &{query}, wait: bool, result: &mut [u8]) -> bool"),
            format!("fn render_condition(&self, query: Option<&{query}>, condition: bool, mode: values::RenderCondFlag)"),
            format!("fn render_condition_end_only_query(&self, query: &{end_only}, condition: bool, mode: values::RenderCondFlag)"),
            format!("fn create_sampler_view(&self, texture: &Arc<{resource}>, templat: &SamplerViewTemplate) -> Option<{}>", of(crate::gallium::SAMPLER_VIEW)),
            format!("fn create_vs_state(&self, program: {}, arg1: &ShaderState) -> Option<{}>", received("Vertex"), of("VertexShader")),
            format!("fn create_compute_state(&self, program: {}, arg1: &ComputeState) -> Option<{}>", received("Compute"), of("ComputeShader")),
            format!("fn delete_blend_state(&self, arg1: {})", of("Blend")),
            format!("fn bind_blend_state(&self, arg1: Option<&{}>)", of("Blend")),
            format!("fn clear_render_target(&self, dst: &Surface<'_, {resource}>, color: &[u32; 4], dstx: u32, dsty: u32, width: u32, height: u32, render_condition_enabled: bool)"),
            // Its count, `num_draws`, comes after its list.
            format!("fn draw_vbo(&self, info: &DrawInfo<'_, {resource}>, drawid_offset: u32, indirect: Option<&DrawIndirectInfo<'_, {resource}, {}>>, draws: &[DrawStartCountBias])", of(crate::gallium::STREAM_OUTPUT_TARGET)),
            "fn create_vertex_elements_state(&self, arg2: &[VertexElement]) -> Option<<Self::Screen as Gallium>::VertexElements>".to_string(),
            "fn set_scissor_states(&self, start_slot: u32, arg3: &[ScissorState])".to_string(),
            "fn set_blend_color(&self, arg1: &BlendColor)".to_string(),
            "fn get_name(&self) -> Vec<u8>".to_string(),
        ];
        for method in &methods {
            assert_eq!(interface.lines().filter(|line| line.trim() == format!("{method};")).count(), 1, "{method}");
        }
        // The methods of more than seven parameters, the receiver among them, and no other.
        let mut marked = Vec::new();
        let mut before = "";
        for line in interface.lines() {
            if let Some(method) = line.strip_prefix("    fn ") {
                let parameters = method.split_once('(').map(|(_, rest)| rest.split(") -> ").next().unwrap_or_default().matches(": ").count() + 1).unwrap_or_default();
                assert_eq!(before.starts_with("    #[expect(clippy::too_many_arguments, "), parameters > 7, "{method} has {parameters}");
                marked.extend((parameters > 7).then(|| method.split('(').next().unwrap_or_default()));
            }
            before = line;
        }
        assert_eq!(marked, ["clear", "clear_depth_stencil", "clear_render_target", "resource_copy_region", "texture_subdata"]);
        // What a turn hands back is said of the turn alone, not of the method of the kind only ended.
        let said: Vec<&str> = interface.split("\n\n").filter(|text| text.contains("A failure hands back what it took: ")).filter_map(|text| text.split("    fn ").nth(1)?.split('(').next()).collect();
        assert_eq!(said, ["begin_query", "end_query"]);
        // The report counts the methods written, and every kind (gallium.rs `KINDS`), the screen among them.
        let kinds = interface.lines().filter(|line| line.starts_with("    type ") && !line.starts_with("    type Screen: ")).count();
        let traits = interface.split_once("\npub trait Gallium").map_or("", |(_, traits)| traits);
        let methods = traits.lines().filter(|line| line.starts_with("    fn ")).count();
        assert_eq!(kinds, 21, "each of the twenty kinds but the screen, and Mesa's compiler");
        assert_eq!(methods, 97);
        assert!(interface.contains("    type Context: GalliumContext<Screen = Self>;\n"), "only the context is bound");
        // The recording has a method for each, in the implementations of the two traits.
        let recording = &files["implementation/recording/implementation.rs"];
        let recorded = |of: &str| block(recording, &format!("impl {of} {{"), "}").lines().filter(|line| line.starts_with("    fn ")).count();
        assert_eq!(recorded("Gallium for Recording") + recorded("GalliumContext for RecordingContext"), methods);
    }

    /// Checks the table's entries in Rust and in C, each with the same parameters in the same order, and who fills them.
    ///
    /// The screen's own two calls leave the context's key unread; a list holds at most Mesa's 32 samplers or attributes.
    #[test]
    #[ignore = "needs GAC_MESA"]
    fn the_served_table_is_the_same_in_rust_and_in_c() {
        let files = written();
        let (rust, c) = (&files["implementation/direct/serve.rs"], &files["implementation/direct/serve.c"]);
        let has = |text: &str, lines: &[&str]| {
            for line in lines {
                assert_eq!(text.lines().filter(|written| written == line).count(), 1, "{line}");
            }
        };
        has(rust, &[
            "    context_create: extern \"C\" fn(usize, usize, usize, u32) -> usize,",
            "    screen_destroy: extern \"C\" fn(usize, usize) -> u8,",
            "    create_blend_state: extern \"C\" fn(usize, usize, FlatBlendState) -> usize,",
            "    bind_sampler_states: extern \"C\" fn(usize, usize, i32, u32, *const usize, usize),",
            "    create_vertex_elements_state: extern \"C\" fn(usize, usize, *const FlatVertexElement, usize) -> usize,",
            "extern \"C\" fn context_create<G: Servable>(screen: usize, _context: usize, private: usize, flags: u32) -> usize {",
            "extern \"C\" fn screen_destroy<G: Servable>(screen: usize, _context: usize) -> u8 {",
            "extern \"C\" fn context_destroy<G: Servable>(screen: usize, context: usize) -> u8 {",
            "extern \"C\" fn delete_blend_state<G: Servable>(screen: usize, context: usize, state: usize) {",
            "extern \"C\" fn bind_sampler_states<G: Servable>(screen: usize, context: usize, shader: i32, start_slot: u32, keys: *const usize, count: usize) {",
            "extern \"C\" fn create_vertex_elements_state<G: Servable>(screen: usize, context: usize, elements: *const FlatVertexElement, count: usize) -> usize {",
            "    pub depth_stencil_alpha: Map<G::DepthStencilAlpha>,",
            "            vertex_elements: Map::default(),",
        ]);
        has(&files["implementation/direct/table.h"], &[
            "    uintptr_t (*context_create)(uintptr_t screen, uintptr_t context, uintptr_t priv, uint32_t flags);",
            "    uint8_t (*context_destroy)(uintptr_t screen, uintptr_t context);",
            "    uintptr_t (*create_blend_state)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_blend_state state);",
            "    void (*bind_blend_state)(uintptr_t screen, uintptr_t context, uintptr_t state);",
            "    void (*bind_sampler_states)(uintptr_t screen, uintptr_t context, int32_t shader, uint32_t start_slot, const uintptr_t *keys, uintptr_t count);",
            "    uintptr_t (*create_vertex_elements_state)(uintptr_t screen, uintptr_t context, const struct wc_flat_pipe_vertex_element *elements, uintptr_t count);",
        ]);
        has(c, &[
            "    pipe->destroy = wc_context_destroy;",
            "    pipe->bind_sampler_states = wc_bind_sampler_states;",
            "    screen->context_create = wc_context_create;",
            "    screen->destroy = wc_screen_destroy;",
            "    if (count > PIPE_MAX_SAMPLERS || start_slot > PIPE_MAX_SAMPLERS - count)",
            "    uintptr_t keys[PIPE_MAX_SAMPLERS];",
            "    if (count > PIPE_MAX_ATTRIBS || (count && !elements))",
        ]);
    }
}

/// The lookups of a pointer's parameter or a structure's field in the hand-written tables, each by both names.
#[cfg(test)]
mod pair_lookups {
    use super::{client_memory, nullable};

    /// Checks that a client memory field is found by its structure and its field together.
    ///
    /// `pipe_draw_info.index`'s `user` and `pipe_constant_buffer`'s `user_buffer` are client memory; neither field of
    /// the other structure is.
    #[test]
    fn client_memory_is_found_by_structure_and_field() {
        let found = [("pipe_draw_info.index", "user"), ("pipe_constant_buffer", "user_buffer"), ("pipe_constant_buffer", "user"), ("pipe_draw_info.index", "user_buffer")].map(|(structure, field)| client_memory(structure, field).is_some());
        assert_eq!(found, [true, true, false, false]);
    }

    /// Checks that a parameter that may be null is found by its pointer and its name together.
    ///
    /// `draw_vbo`'s `indirect` and `clear`'s `scissor_state` may be null; neither name of the other pointer may be.
    #[test]
    fn a_nullable_parameter_is_found_by_pointer_and_name() {
        let found = [("draw_vbo", "indirect"), ("clear", "scissor_state"), ("clear", "indirect"), ("draw_vbo", "scissor_state")].map(|(pointer, param)| nullable(pointer, param));
        assert_eq!(found, [true, true, false, false]);
    }
}

#[cfg(test)]
mod made_up_structures {
    use std::collections::BTreeSet;

    use super::{Filling, Methods, Structures, counted_list, counts_the_list_before, is_count, methods_of, number};
    use crate::cheader::{CFunction, CParam};
    use crate::gallium::{Entry, PIPE_CONTEXT, PIPE_SCREEN, Role};

    /// Returns a planned pointer of a made-up plan.
    const fn entry(structure: &'static str, pointer: &'static str, roles: &'static [Role]) -> Entry {
        Entry { structure, pointer, roles, caller: "made up" }
    }

    /// Checks the methods of a made-up plan, and its failures.
    ///
    /// Each pointer of the implementation's has one, on the screen's trait or the context's. A pointer not in the
    /// headers and a parameter no rule maps are failures, numbers written through a pointer among them: only numbers
    /// read, const, are a slice.
    ///
    /// A count, a pointer Mesa's own function fills and one the same as another have no method. A counted handle is
    /// passed as a reference to its `Arc`, and a turn returns the kind it turns into, or hands back the one it took.
    ///
    /// A count is no parameter when its list is its length; it is one when its own list may be NULL (another
    /// parameter that may be NULL does not make it one). A structure after a count is a slice.
    #[test]
    fn a_made_up_plans_methods_and_failures() {
        const PLAN: &[Entry] = &[
            entry(PIPE_SCREEN, "get_it", &[Role::Reads(&[])]),
            entry(PIPE_CONTEXT, "draw_it", &[Role::Reads(&[])]),
            entry(PIPE_CONTEXT, "odd", &[Role::Reads(&[])]),
            entry(PIPE_CONTEXT, "odd_value", &[Role::Reads(&[])]),
            entry(PIPE_CONTEXT, "values_in", &[Role::Reads(&[])]),
            entry(PIPE_CONTEXT, "values_out", &[Role::Reads(&[])]),
            entry(PIPE_CONTEXT, "view_it", &[Role::Reads(&[crate::gallium::SAMPLER_VIEW])]),
            entry(PIPE_CONTEXT, "turn_it", &[Role::TurnsOrGivesBack(crate::gallium::QUERY, "ActiveQuery", "its handle kept")]),
            entry(PIPE_CONTEXT, "absent", &[Role::Reads(&[])]),
            entry(PIPE_CONTEXT, "mesa_set", &[Role::MesaFills("u_default_set")]),
            entry(PIPE_CONTEXT, "counted", &[Role::Counts(crate::gallium::FENCE)]),
            entry(crate::gallium::TRANSFER_TABLE, "draw_again", &[Role::SameAs("pipe_context.draw_it")]),
            entry(PIPE_CONTEXT, "set_shader_buffers", &[Role::Reads(&[])]),
            entry(PIPE_CONTEXT, "set_constant_buffer", &[Role::Reads(&[])]),
            entry(PIPE_CONTEXT, "ask_it", &[Role::Reads(&[crate::gallium::QUERY])]),
        ];
        let header = crate::cheader::read(&[
            "struct pipe_screen { unsigned (*get_it)(struct pipe_screen *screen); };\nstruct pipe_context { void (*draw_it)(struct pipe_context *ctx, unsigned count); void (*odd)(struct pipe_context *ctx, struct wc_thing *thing); void (*odd_value)(struct pipe_context *ctx, struct wc_thing thing); void (*values_in)(struct pipe_context *ctx, const unsigned *values); void (*values_out)(struct pipe_context *ctx, unsigned *out); \
            void (*view_it)(struct pipe_context *ctx, struct pipe_sampler_view *view, struct pipe_stream_output_target *target); bool (*turn_it)(struct pipe_context *ctx, struct pipe_query *q); \
            void (*set_shader_buffers)(struct pipe_context *ctx, unsigned count, const struct pipe_shader_buffer *buffers); \
            void (*set_constant_buffer)(struct pipe_context *ctx, unsigned count, const struct pipe_shader_buffer *list, const struct pipe_constant_buffer *buf); \
            void (*ask_it)(struct pipe_context *ctx, struct pipe_query *asked, const union pipe_any *any); };\n\
            union pipe_any { unsigned a; float b; };\n\
            struct pipe_shader_buffer { unsigned offset; };\nstruct pipe_constant_buffer { unsigned size; };\n".to_string(),
        ]);
        let mut structures = Structures { header: &header, written: BTreeSet::new(), text: String::new(), unmapped: Vec::new(), filling: Filling::default() };
        let Methods { screen, context, written, count, failures } = methods_of(PLAN, &header, &mut structures);
        assert_eq!(screen, "    /// Mesa's `pipe_screen.get_it`, called first at made up.\n    fn get_it(&self) -> u32;\n\n");
        let expected = [
            "    /// Mesa's `pipe_context.draw_it`, called first at made up.\n    fn draw_it(&self, count: u32);\n\n",
            "    /// Mesa's `pipe_context.values_in`, called first at made up.\n    fn values_in(&self, values: &[u32]);\n\n",
            "    /// Mesa's `pipe_context.view_it`, called first at made up.\n",
            "    fn view_it(&self, view: &Arc<<Self::Screen as Gallium>::SamplerView>, target: &Arc<<Self::Screen as Gallium>::StreamOutputTarget>);\n\n",
            "    /// Mesa's `pipe_context.turn_it`, called first at made up.\n    ///\n    /// A failure hands back what it took: its handle kept.\n",
            "    fn turn_it(&self, q: <Self::Screen as Gallium>::Query) -> Result<<Self::Screen as Gallium>::ActiveQuery, <Self::Screen as Gallium>::Query>;\n\n",
            "    /// Mesa's `pipe_context.set_shader_buffers`, called first at made up.\n    fn set_shader_buffers(&self, count: u32, buffers: Option<&[ShaderBuffer]>);\n\n",
            "    /// Mesa's `pipe_context.set_constant_buffer`, called first at made up.\n",
            "    fn set_constant_buffer(&self, list: &[ShaderBuffer], buf: Option<&[ConstantBuffer]>);\n\n",
            "    /// Mesa's `pipe_context.ask_it`, called first at made up.\n    fn ask_it(&self, asked: &<Self::Screen as Gallium>::Query, any: &Any);\n\n",
        ];
        assert_eq!(context, expected.concat());
        let shown: Vec<(bool, &str, Vec<&str>, &str)> = written.iter().map(|(screen, name, params, ret)| (*screen, name.as_str(), params.iter().map(String::as_str).collect(), ret.as_str())).collect();
        assert_eq!(shown, [(true, "get_it", vec![], crate::rust_types::U32), (false, "draw_it", vec!["count: u32"], ""), (false, "values_in", vec!["values: &[u32]"], ""), (false, "view_it", vec!["view: &Arc<<Self::Screen as Gallium>::SamplerView>", "target: &Arc<<Self::Screen as Gallium>::StreamOutputTarget>"], ""), (false, "turn_it", vec!["q: <Self::Screen as Gallium>::Query"], "Result<<Self::Screen as Gallium>::ActiveQuery, <Self::Screen as Gallium>::Query>"), (false, "set_shader_buffers", vec!["count: u32", "buffers: Option<&[ShaderBuffer]>"], ""), (false, "set_constant_buffer", vec!["list: &[ShaderBuffer]", "buf: Option<&[ConstantBuffer]>"], ""), (false, "ask_it", vec!["asked: &<Self::Screen as Gallium>::Query", "any: &Any"], "")]);
        assert_eq!(count, 8);
        assert_eq!(
            failures,
            [
                "pipe_context.odd thing: struct wc_thing with 1 pointers: no rule",
                "pipe_context.odd_value thing: struct wc_thing with 0 pointers: no rule",
                "pipe_context.values_out out: unsigned with 1 pointers: no rule",
                "pipe_context.absent: not in the headers",
            ]
        );
    }

    /// Checks the methods a pointer is: one for each kind it takes in place of one C handle, named for each but the first.
    ///
    /// The transfer helper's own pointers, named as the context's, are told apart by `helper_`.
    #[test]
    fn a_pointer_of_several_kinds_is_a_method_each() {
        use super::{method_name, split_kinds};
        let (query, active) = (crate::gallium::QUERY, "ActiveQuery");
        const TURNS: &[Role] = &[Role::TurnsOrGivesBack(crate::gallium::QUERY, "ActiveQuery", "kept"), Role::Reads(&["EndOnlyQuery"])];
        const GIVES: &[Role] = &[Role::GivesBack(&[crate::gallium::QUERY, "ActiveQuery"])];
        const READS: &[Role] = &[Role::Reads(&[crate::gallium::QUERY, "ActiveQuery"])];
        const ONE: &[Role] = &[Role::Makes(&[crate::gallium::QUERY]), Role::Reads(&[crate::gallium::FENCE])];
        let kinds = [TURNS, GIVES, READS, ONE].map(|roles| split_kinds(&entry(PIPE_CONTEXT, "ask", roles)));
        assert_eq!(kinds, [vec![Some(query), Some("EndOnlyQuery")], vec![Some(query), Some(active)], vec![Some(query), Some(active)], vec![None]]);
        let ask = entry(PIPE_CONTEXT, "ask", READS);
        assert_eq!([method_name(&ask, Some(query), true), method_name(&ask, Some(active), false), method_name(&ask, None, true)], ["ask", "ask_active_query", "ask"]);
        assert_eq!(method_name(&entry(crate::gallium::TRANSFER_TABLE, "ask", READS), Some(active), false), "helper_ask_active_query");
    }

    /// Returns a made-up parameter.
    fn param(name: &str, base: &str, pointers: usize) -> CParam {
        CParam { name: name.to_string(), base: base.to_string(), pointers, array: None, bits: None }
    }

    /// Checks the Rust number of each C scalar, a declared value's too, and none for any other type.
    #[test]
    fn each_scalar_has_its_number() {
        let scalars = [
            crate::c_types::UNSIGNED, crate::c_types::U32, crate::c_types::UINT, crate::c_types::UNSIGNED_INT, crate::c_types::INT, crate::c_types::I32, crate::c_types::U8, crate::c_types::UNSIGNED_CHAR, crate::c_types::I8, crate::c_types::U16, crate::c_types::UNSIGNED_SHORT, crate::c_types::I16, crate::c_types::SHORT, crate::c_types::U64, crate::c_types::USIZE, crate::c_types::SIZE,
            crate::c_types::I64, crate::c_types::F32, crate::c_types::F64, crate::rust_types::BOOL, "enum pipe_format", crate::gallium::SHADER_STAGE, super::GL_SHADER_STAGE, crate::c_types::CHAR, "struct pipe_box", "pipe_format",
        ];
        let found = scalars.map(number);
        let expected = [
            Some(crate::rust_types::U32), Some(crate::rust_types::U32), Some(crate::rust_types::U32), Some(crate::rust_types::U32), Some(crate::rust_types::I32), Some(crate::rust_types::I32), Some(crate::rust_types::U8), Some(crate::rust_types::U8), Some(crate::rust_types::I8), Some(crate::rust_types::U16), Some(crate::rust_types::U16), Some(crate::rust_types::I16), Some(crate::rust_types::I16), Some(crate::rust_types::U64), Some(crate::rust_types::U64), Some(crate::rust_types::U64),
            Some(crate::rust_types::I64), Some(crate::rust_types::F32), Some(crate::rust_types::F64), Some(crate::rust_types::BOOL), Some(crate::rust_types::U32), Some(crate::rust_types::U32), Some(crate::rust_types::U32), None, None, None,
        ];
        assert_eq!(found, expected);
    }

    /// Checks which numbers count a list.
    ///
    /// A count has a pointer to something other than numbers after it, and counts the first such; a `num_` right after
    /// a pointer to plain data (not to numbers) counts that one; a count is not its own list.
    #[test]
    fn a_count_counts_its_list() {
        let function = |params: Vec<CParam>| CFunction { name: "made_up".to_string(), ret: param(crate::cheader::RETURN, crate::c_types::VOID, 0), params };
        let made_up = function(vec![
            param("num_views", crate::c_types::UNSIGNED, 0),
            param("views", crate::gallium::SAMPLER_VIEW_HANDLE, 1),
            param("draws", "const struct pipe_draw_start_count_bias", 1),
            param("num_draws", crate::c_types::UNSIGNED, 0),
            param("count", crate::c_types::UNSIGNED, 0),
            param("masks", "const unsigned", 1),
            param("values", "const unsigned", 1),
            param("num_values", crate::c_types::UNSIGNED, 0),
        ]);
        let counts: Vec<usize> = (0..made_up.params.len()).filter(|at| is_count(&made_up, *at)).collect();
        assert_eq!(counts, [0]);
        let lists: Vec<Option<&str>> = [0, 3].map(|at| counted_list(&made_up, at).map(|list| list.name.as_str())).to_vec();
        assert_eq!(lists, [Some("views"), None]);
        let counts_before: Vec<usize> = (0..made_up.params.len()).filter(|at| counts_the_list_before(&made_up, *at)).collect();
        assert_eq!(counts_before, [3]);
        assert!(!is_count(&function(vec![param("num_out", crate::gallium::QUERY_HANDLE, 2)]), 0));
    }

    /// Checks that Mesa's color union is four words, and that any other union is an owned structure of its members.
    ///
    /// One declared on its own is so as one declared inside a structure is, and as a structure.
    #[test]
    fn a_union_is_a_structure_of_its_members() {
        let header = crate::cheader::read(&["union pipe_any { unsigned a; float b; };\nstruct pipe_box2 { unsigned x; };\nstruct pipe_holder { union pipe_color_union color; union pipe_any any; struct pipe_box2 box; union { unsigned c; float d; } u; };\n".to_string()]);
        let mut structures = Structures { header: &header, written: BTreeSet::new(), text: String::new(), unmapped: Vec::new(), filling: Filling::default() };
        structures.write("pipe_holder");
        assert!(structures.unmapped.is_empty(), "{:?}", structures.unmapped);
        let fields: Vec<&str> = structures.text.lines().filter(|line| line.starts_with("    pub ") || line.starts_with(crate::rust_types::PUBLIC_STRUCT)).collect();
        assert_eq!(
            fields,
            [
                "pub struct Any {",
                "    pub a: u32,",
                "    pub b: f32,",
                "pub struct Box2 {",
                "    pub x: u32,",
                "pub struct HolderU {",
                "    pub c: u32,",
                "    pub d: f32,",
                "pub struct Holder {",
                "    pub color: [u32; 4],",
                "    pub any: Any,",
                "    pub box_: Box2,",
                "    pub u: HolderU,",
            ]
        );
    }

    #[test]
    fn a_union_is_said_to_be_one() {
        let header = crate::cheader::read(&["union pipe_any { unsigned a; float b; };\nstruct pipe_two { unsigned a; };\n".to_string()]);
        let mut structures = Structures { header: &header, written: BTreeSet::new(), text: String::new(), unmapped: Vec::new(), filling: Filling::default() };
        structures.write("pipe_any");
        structures.write("pipe_two");
        let said: Vec<&str> = structures.text.lines().filter(|line| line.starts_with("/// Mesa's `")).collect();
        assert_eq!((said.len(), said[0].starts_with("/// Mesa's `union pipe_any`, owned."), said[1]), (2, true, "/// Mesa's `struct pipe_two`, owned."));
        assert_eq!(said[0], format!("/// Mesa's `union pipe_any`, owned.{}", super::UNION_NOTE));
    }

    /// Checks that a structure naming objects of two kinds is written over both, in the order met, wherever it is held.
    #[test]
    fn a_structure_of_two_kinds_is_written_over_both() {
        let header = crate::cheader::read(&["struct pipe_pair { struct pipe_sampler_view *view; struct pipe_resource *held; };\nstruct pipe_outer { struct pipe_pair pair; };\n".to_string()]);
        let mut structures = Structures { header: &header, written: BTreeSet::new(), text: String::new(), unmapped: Vec::new(), filling: Filling::default() };
        structures.write("pipe_outer");
        let written: Vec<&str> = structures.text.lines().filter(|line| line.contains("pub ")).collect();
        let expected = [
            "pub struct Pair<'a, SamplerView, Resource> {",
            "    pub view: Option<&'a Arc<SamplerView>>,",
            "    pub held: Option<&'a Arc<Resource>>,",
            "pub struct Outer<'a, SamplerView, Resource> {",
            "    pub pair: Pair<'a, SamplerView, Resource>,",
        ];
        assert_eq!(written, expected);
    }

    /// Checks that each field no rule maps is recorded as unmapped and left out, and the others are written.
    ///
    /// An array length that names no define, a pointer to a structure that is no handle, a pointer to a pointer, a
    /// structure the headers do not hold and a type of no kind are each recorded; numbers, an array of arrays (the
    /// last length innermost), a handle and a structure held by value are written.
    #[test]
    fn a_field_no_rule_maps_is_recorded() {
        let header = crate::cheader::read(&[
            "#define WC_ROWS 2\nstruct pipe_inner { unsigned a; };\nstruct pipe_odd { unsigned count; unsigned lengths[WC_UNKNOWN]; struct wc_thing *thing; void **pointers; struct wc_missing whole; wc_mystery value; unsigned grid[WC_ROWS][3]; struct pipe_resource *held; struct pipe_inner inner; };\n".to_string(),
        ]);
        let mut structures = Structures { header: &header, written: BTreeSet::new(), text: String::new(), unmapped: Vec::new(), filling: Filling::default() };
        structures.write("pipe_odd");
        assert_eq!(
            structures.unmapped,
            [
                "pipe_odd.lengths: array length WC_UNKNOWN",
                "pipe_odd.thing: struct wc_thing*",
                "pipe_odd.pointers: void with 2 pointers",
                "wc_missing: no structure read",
                "pipe_odd.value: wc_mystery",
            ]
        );
        let fields: Vec<&str> = structures.text.lines().filter(|line| line.starts_with("    pub ") || line.starts_with(crate::rust_types::PUBLIC_STRUCT)).collect();
        assert_eq!(
            fields,
            [
                "pub struct Inner {",
                "    pub a: u32,",
                "pub struct Odd<'a, Resource> {",
                "    pub count: u32,",
                "    pub whole: WcMissing,",
                "    pub grid: [[u32; 3]; 2],",
                "    pub held: Option<&'a Arc<Resource>>,",
                "    pub inner: Inner,",
            ]
        );
    }
}

#[cfg(test)]
mod filled_structures {
    use std::collections::BTreeSet;

    use super::{Filling, Structures, filled, filled_seeded, fuzz_filled, number, number_bits, signature, values_name, zero_of};
    use crate::cheader::{Header, read};
    use crate::gallium::{Entry, Role};

    fn structures(header: &Header) -> Structures<'_> {
        Structures { header, written: BTreeSet::new(), text: String::new(), unmapped: Vec::new(), filling: Filling::default() }
    }

    /// The method of pipe_context's pointer `pointer`, declared `declaration` (a member of the structure), with `roles`.
    fn signed(pointer: &'static str, roles: &'static [Role], declaration: &str) -> Result<(Vec<String>, String), String> {
        let header = read(&[format!("struct pipe_context {{ {declaration}; }};")]);
        let function = header.callbacks["pipe_context"][0].clone();
        let entry = Entry { structure: "pipe_context", pointer, roles, caller: "" };
        let mut structures = structures(&header);
        signature(&entry, &function, None, &header, &mut structures)
    }

    fn params(list: &[&str]) -> Vec<String> {
        list.iter().map(|param| (*param).to_string()).collect()
    }

    const READS: &[Role] = &[Role::Reads(&[])];

    /// Each form of a parameter the rule maps, by its own declaration, and the forms it does not map refused.
    #[test]
    fn signatures_of_each_form() {
        let ok = |pointer, roles, declaration: &str, expected: &[&str], ret: &str| {
            assert_eq!(signed(pointer, roles, declaration), Ok((params(expected), ret.to_string())), "{declaration}");
        };
        let refused = |pointer, roles, declaration: &str, said: &str| {
            let failed = signed(pointer, roles, declaration).expect_err(declaration);
            assert!(failed.contains(said), "{declaration}: {failed}");
        };
        ok("f", &[Role::Reads(&["StreamOutputTarget"])], "void (*f)(struct pipe_context *ctx, struct pipe_stream_output_target *t)", &["t: &Arc<<Self::Screen as Gallium>::StreamOutputTarget>"], "");
        ok("f", &[Role::Reads(&["SamplerView"])], "void (*f)(struct pipe_context *ctx, struct pipe_sampler_view *v)", &["v: &Arc<<Self::Screen as Gallium>::SamplerView>"], "");
        ok("f", READS, "void (*f)(struct pipe_context *ctx, unsigned size, const void *data)", &["data: &[u8]"], "");
        ok("f", READS, "void (*f)(struct pipe_context *ctx, unsigned size, const struct pipe_y *y)", &["size: u32", "y: &Y"], "");
        ok("f", READS, "void (*f)(struct pipe_context *ctx, unsigned x, const struct pipe_y *ys)", &["x: u32", "ys: &Y"], "");
        ok("f", READS, "void (*f)(struct pipe_context *ctx, unsigned num_ys, const struct pipe_y *ys)", &["ys: &[Y]"], "");
        ok("f", READS, "void (*f)(struct pipe_context *ctx, unsigned num_x, enum pipe_y e)", &["num_x: u32", "e: u32"], "");
        ok("f", READS, "void (*f)(struct pipe_context *ctx, const unsigned *offsets, unsigned num_targets)", &["offsets: &[u32]", "num_targets: u32"], "");
        let binds: &'static [Role] = &[Role::Binds("SamplerView")];
        ok("f", binds, "void (*f)(struct pipe_context *ctx, unsigned start, unsigned num_views, struct pipe_sampler_view **views)", &["start: u32", "views: &[Option<&Arc<<Self::Screen as Gallium>::SamplerView>>]"], "");
        ok(
            "set_sampler_views",
            binds,
            "void (*set_sampler_views)(struct pipe_context *ctx, unsigned start, unsigned num_views, struct pipe_sampler_view **views)",
            &["start: u32", "num_views: u32", "views: Option<&[Option<&Arc<<Self::Screen as Gallium>::SamplerView>>]>"],
            "",
        );
        refused("f", &[Role::TurnsOrGivesBack("Query", "ActiveQuery", "")], "struct pipe_query *(*f)(struct pipe_context *ctx, struct pipe_query *q)", "returns an object of no kind");
        refused("f", READS, "void (*f)(struct pipe_context *ctx, unsigned *numbers)", "no rule");
        refused("f", READS, "void (*f)(struct pipe_context *ctx, const struct other *o)", "no rule");
        refused("f", READS, "void (*f)(struct pipe_context *ctx, struct other o)", "no rule");
    }

    /// The numbers of C's scalar types, a declared value's among them.
    #[test]
    fn numbers_of_declared_values() {
        for declared in ["enum pipe_format", "mesa_shader_stage", "gl_shader_stage"] {
            assert_eq!(number(declared), Some("u32"), "{declared}");
        }
        assert_eq!(number("struct pipe_box"), None);
    }

    /// The zero of a declared value's type is that type holding 0.
    #[test]
    fn zero_of_a_declared_value() {
        assert_eq!(zero_of("values::Format"), "values::Format(0)");
        assert_eq!(zero_of("[values::Format; 2]"), "[values::Format(0); 2]");
    }

    /// A default of pipe_caps the structure does not carry is reported, one it carries is not.
    #[test]
    fn caps_defaults_name_carried_fields() {
        let header = Header::default();
        let mut structures = structures(&header);
        structures.write_defaults("pipe_caps", "Mesa's", &[("graphics".to_string(), "bool".to_string())]);
        assert!(structures.unmapped.contains(&"pipe_caps: the default of accelerated, which the structure does not carry".to_string()), "{:?}", structures.unmapped);
        assert!(!structures.unmapped.iter().any(|problem| problem.contains("of graphics,")));
        assert!(structures.text.contains("            graphics: true,\n"), "{}", structures.text);
    }

    /// The caller's filling: each number a value within its width (a bit-field's, else its type's, below its sign bit)
    /// that no narrower C type holds (2^8 and more past 8 bits, 2^16 past 16, 2^32 past 32), so that a copy
    /// through a narrower type loses it; a whole number that is not a bit-field takes its sign bit too (an unsigned
    /// one's top bit set, a signed one negated; a signed bit-field stays within its width); one of 8 bits or fewer a value within it that is not zero; flags
    /// change every second field, so that both values cross.
    #[test]
    fn filled_values_fit_their_fields() {
        let header = read(&["struct s { unsigned a:32; unsigned b:3; bool c; bool d; bool e; bool f; unsigned g:12; uint16_t h; uint64_t i; int j; int16_t k; unsigned l; unsigned m; int n:12; };".to_string()]);
        let mut counter = 0;
        let (assignments, debug, rust) = filled(&header, "s", "x->", &mut counter).expect("filled");
        assert_eq!(assignments, "    x->a = 65537;\n    x->b = 3;\n    x->c = 1;\n    x->d = 0;\n    x->e = 0;\n    x->f = 1;\n    x->g = 263;\n    x->h = 33032u;\n    x->i = 9223372041149743113ull;\n    x->j = -65546;\n    x->k = -267;\n    x->l = 2147549196u;\n    x->m = 2147549197u;\n    x->n = 270;\n");
        assert_eq!(debug, "S { a: 65537, b: 3, c: true, d: false, e: false, f: true, g: 263, h: 33032, i: 9223372041149743113, j: -65546, k: -267, l: 2147549196, m: 2147549197, n: 270 }");
        assert_eq!(rust, debug);
    }

    /// A later seed gives each narrow field (a flag, a bit-field of 8 bits or fewer, a byte) one bit of its own number, in
    /// filling order from 1, and every other field the value seed 0 gives: two narrow fields differ in some seed.
    #[test]
    fn later_seeds_give_narrow_fields_a_bit_of_their_number() {
        let header = read(&["struct s { unsigned a:32; unsigned b:3; bool c; bool d; uint8_t e; unsigned f:9; };".to_string()]);
        let filled_in = |seed| {
            let mut counter = 0;
            filled_seeded(&header, "s", "x->", &mut counter, seed).expect("filled")
        };
        // b, c, d and e are narrow, numbered 1 to 4; a and f take seed 0's values in every seed.
        assert_eq!(filled_in(1).0, "    x->a = 65537;\n    x->b = 1;\n    x->c = 0;\n    x->d = 1;\n    x->e = 0;\n    x->f = 262;\n");
        assert_eq!(filled_in(2).1, "S { a: 65537, b: 0, c: true, d: true, e: 0, f: 262 }");
        assert_eq!(filled_in(3).1, "S { a: 65537, b: 0, c: false, d: false, e: 1, f: 262 }");
        assert_eq!(filled_in(0), filled(&header, "s", "x->", &mut 0).expect("filled"));
    }

    /// A declared value takes its carrier's sign bit as a whole number does; a bit-field one stays within its width.
    ///
    /// An unsigned carrier's top bit is set, a signed one's value negated.
    #[test]
    fn declared_values_filled_with_their_sign_bit() {
        let mut header = read(&["enum pipe_format { PIPE_FORMAT_NONE };\nenum mesa_shader_stage { MESA_SHADER_VERTEX };\nstruct d { enum pipe_format f; enum mesa_shader_stage g; enum pipe_format h:8; };".to_string()]);
        header.value_types.insert("pipe_format".to_string(), ("values::Format".to_string(), "u32"));
        header.value_types.insert("mesa_shader_stage".to_string(), ("values::MesaShaderStage".to_string(), "i32"));
        let mut counter = 0;
        let (assignments, debug, rust) = filled(&header, "d", "x->", &mut counter).expect("filled");
        assert_eq!(assignments, "    x->f = 2147549185u;\n    x->g = -65538;\n    x->h = 4;\n");
        assert_eq!(debug, "D { f: Format(2147549185), g: MesaShaderStage(-65538), h: Format(4) }");
        assert_eq!(rust, "D { f: values::Format(2147549185), g: values::MesaShaderStage(-65538), h: values::Format(4) }");
    }

    /// Checks that each field is drawn within its own bits, a union of colors by its words, and a structure held by value by its fields.
    #[test]
    fn a_fuzzed_structure_draws_each_field() {
        let header = read(&["#define PIPE_MOST 8\nunion pipe_color_union { float f[4]; };\nstruct pipe_inner { uint16_t h; };\nstruct s { unsigned a:3; bool b; float c; uint64_t d; struct pipe_inner inner; union pipe_color_union color; unsigned e:PIPE_MOST; };".to_string()]);
        let drawn = fuzz_filled(&header, "s", "x->").expect("filled");
        let expected = ["    x->a = wc_fuzz_bits(f, 3);", "    x->b = wc_fuzz_bits(f, 1);", "    x->c = wc_fuzz_float(f);", "    x->d = wc_fuzz_bits(f, 64);", "    x->inner.h = wc_fuzz_bits(f, 16);", "    x->color.ui[0] = (uint32_t)wc_fuzz_next(f);", "    x->color.ui[1] = (uint32_t)wc_fuzz_next(f);", "    x->color.ui[2] = (uint32_t)wc_fuzz_next(f);", "    x->color.ui[3] = (uint32_t)wc_fuzz_next(f);", "    x->e = wc_fuzz_bits(f, 8);"];
        assert_eq!(drawn.lines().collect::<Vec<_>>(), expected);
    }

    /// Checks that a count is filled with its array's length and drawn from none to one past it, and no other field of its structure is.
    #[test]
    fn a_count_is_filled_by_the_array_it_counts() {
        let header = read(&["struct pipe_framebuffer_state { uint16_t width; uint8_t nr_cbufs; unsigned layers[3]; unsigned cbufs[8]; };\nstruct pipe_blit_info { uint8_t nr_cbufs; unsigned cbufs[4]; };".to_string()]);
        let counted = |structure: &str| structures(&header).counted_length(structure, "nr_cbufs");
        assert_eq!([counted("pipe_framebuffer_state"), counted("pipe_blit_info"), structures(&header).counted_length("pipe_framebuffer_state", "width")], [Some(8), None, None]);
        let line = |text: &str| text.lines().nth(1).map(str::to_string);
        assert_eq!(line(&filled(&header, "pipe_framebuffer_state", "x->", &mut 0).expect("filled").0).as_deref(), Some("    x->nr_cbufs = 8;"));
        assert_eq!(line(&fuzz_filled(&header, "pipe_framebuffer_state", "x->").expect("filled")).as_deref(), Some("    x->nr_cbufs = wc_fuzz_below(f, 10);"));
    }

    /// Checks that each word of a color is past every narrower type, that a fraction is kept, and that a narrow declared value is one of its type.
    #[test]
    fn colors_fractions_and_narrow_declared_values_are_filled() {
        let mut header = read(&["union pipe_color_union { float f[4]; };\nenum pipe_format { PIPE_FORMAT_NONE };\nstruct s { union pipe_color_union c; float f; enum pipe_format h:8; };".to_string()]);
        header.value_types.insert("pipe_format".to_string(), ("values::Format".to_string(), "u32"));
        let (assignments, debug, _) = filled(&header, "s", "x->", &mut 0).expect("filled");
        assert_eq!(assignments, "    x->c.ui[0] = 65537u;\n    x->c.ui[1] = 65538u;\n    x->c.ui[2] = 65539u;\n    x->c.ui[3] = 65540u;\n    x->f = 1005.25f;\n    x->h = 7;\n");
        assert_eq!(debug, "S { c: [65537, 65538, 65539, 65540], f: 1005.25, h: Format(7) }");
        let (assignments, debug, rust) = filled_seeded(&header, "s", "x->", &mut 0, 1).expect("filled");
        assert!(assignments.ends_with("    x->h = 1;\n") && debug.ends_with("h: Format(1) }") && rust.ends_with("h: values::Format(1) }"), "{assignments}{debug}{rust}");
    }

    #[test]
    fn each_type_has_its_bits_and_its_zero() {
        assert_eq!(["u8", "i16", "u32", "i64", "values::Format", "f32"].map(number_bits), [Some(8), Some(16), Some(32), Some(64), Some(32), None]);
        assert_eq!([values_name("values::Format"), values_name("u32")], [Some("Format"), None]);
        assert_eq!(["bool", "f32", "u16", "values::Format", "MeshCaps", "[[u32; 4]; 2]"].map(zero_of), ["false", "0.0", "0", "values::Format(0)", "MeshCaps::default()", "[[0; 4]; 2]"]);
    }

    /// Far into the counter, a bit-field of 32 bits takes a value past the sign bit, a whole number of 32 or 64 bits one
    /// still past every narrower type, with its own sign bit.
    #[test]
    fn filled_values_far_into_the_counter() {
        let header = read(&["struct t { unsigned a:32; int j; uint64_t i; };".to_string()]);
        let mut counter = (1 << 31) - (1 << 16) + 4;
        let (assignments, _, _) = filled(&header, "t", "x->", &mut counter).expect("filled");
        assert_eq!(assignments, "    x->a = 2147483653;\n    x->j = -65542;\n    x->i = 9223372043297161223ull;\n");
        // A whole byte stays within its seven bits, however far the counter is.
        let bytes = read(&["struct b { uint8_t a; int8_t c; };".to_string()]);
        assert_eq!(filled(&bytes, "b", "x->", &mut 200).expect("filled").0, "    x->a = 75;\n    x->c = 76;\n");
    }
}
