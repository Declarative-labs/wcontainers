//! Gallium's serving glue (AC8 step 2), its first slice: the screen's and the context's life and the five states.
//!
//! The states are made, bound and given back. For each pointer, a C trampoline (serve.c) that Mesa calls, which
//! flattens what Mesa passes into plain data of our own and calls one Rust function through the screen's table, by
//! value: keys and flat copies, never a pointer Rust follows (a bounded list goes as a fixed array with its count,
//! refused past its bound in C); and that Rust function (serve.rs), which finds the screen and the objects by key in
//! the registry, refuses a key it does not hold, makes the trait's owned values, and calls the implementation with no
//! lock held. C frees an object it allocated only when Rust answers that it was live.
//!
//! Written with the rest of the direct crate by `api-crate-generator gallium`.

use std::fmt::Write as _;

use crate::cheader::Header;
use crate::gallium::{Entry, PLAN, Role};
use crate::gallium_glue::{HEADER_RUST, c_flat, rust_flat};
use crate::rust_types;

/// Mesa's screen and context structures, whose pointers the slice serves.
const SCREEN: &str = "pipe_screen";
const CONTEXT: &str = "pipe_context";
/// The pointer both structures name for their end, and the table's entries for each.
const DESTROY: &str = "destroy";
const SCREEN_DESTROY: &str = "screen_destroy";
const CONTEXT_DESTROY: &str = "context_destroy";
/// The structure of one vertex element, and the bounds of the two lists serve.c copies (p_state.h).
const VERTEX_ELEMENT: &str = "pipe_vertex_element";
const MAX_SAMPLERS: &str = "PIPE_MAX_SAMPLERS";
const MAX_ATTRIBUTES: &str = "PIPE_MAX_ATTRIBS";
/// The trait's kind of a context, whose map of the registry serve.rs declares by itself.
const CONTEXT_KIND: &str = "Context";
/// The registry's maps of the states Mesa holds.
const BLEND: &str = "blend";
const DEPTH_STENCIL_ALPHA: &str = "depth_stencil_alpha";
const RASTERIZER: &str = "rasterizer";
const SAMPLER: &str = "sampler";
const VERTEX_ELEMENTS: &str = "vertex_elements";
/// C's integer as wide as an address (stdint.h), which a key and an object made are.
const C_ADDRESS: &str = "uintptr_t";
/// C's byte (stdint.h), which an entry answers whether it held the key with.
const C_ANSWER: &str = "uint8_t";
/// C's 32-bit integers (stdint.h).
const C_U32: &str = "uint32_t";
const C_I32: &str = "int32_t";
/// serve.c's bounded lists, in C and in Rust.
const KEYS_C: &str = "struct wc_keys";
const KEYS_RUST: &str = "KeysList";
const VERTEX_ELEMENTS_C: &str = "struct wc_vertex_elements";
const VERTEX_ELEMENTS_RUST: &str = "VertexElementsList";
/// The names of the parameters after the two keys.
const PRIVATE_C: &str = "priv";
const PRIVATE_RUST: &str = "private";
const FLAGS: &str = "flags";
const STATE: &str = "state";
const LIST: &str = "list";
const SHADER: &str = "shader";
const START_SLOT: &str = "start_slot";
const SLOTS: &str = "slots";
/// The C parameter names of the screen and the context in serve.c.
const C_SCREEN: &str = "screen";
const C_CONTEXT: &str = "pipe";
/// The two keys of a Rust entry, the context's unused where the entry is the screen's.
const KEYS_OF_SCREEN: &str = "screen: usize, _context: usize";
const KEYS_OF_CONTEXT: &str = "screen: usize, context: usize";
/// A Rust entry's lookups of the screen and of the context by key, each answering 0 for a key not held.
const FIND_SCREEN: &str = "    let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };\n";
const FIND_CONTEXT: &str = "    let Some(context) = served.contexts.get(context) else { return 0 };\n";
/// The screen's destroy: the screen taken from the registry, so that it ends with this call.
const SCREEN_DESTROY_BODY: &str = "    let Some(served) = registry::take_screen::<Served<G>>(screen) else { return 0 };\n    served.screen.destroy();\n    1\n";

/// How the slice's pointers are served.
#[derive(Clone, Copy)]
enum Served {
    /// `pipe_screen.context_create`.
    ContextCreate,
    /// `pipe_screen.destroy`.
    ScreenDestroy,
    /// `pipe_context.destroy`.
    ContextDestroy,
    /// A state made from one plain structure: (the registry's map of its kind, structure).
    Make(&'static str, &'static str),
    /// A state made from a bounded list of plain structures: (the registry's map of its kind, structure, bound).
    MakeList(&'static str, &'static str, &'static str),
    /// A state bound (or none): the registry's map of its kind.
    Bind(&'static str),
    /// States bound at slots, a bounded list: (the registry's map of their kind, bound).
    BindSlots(&'static str, &'static str),
    /// A state given back.
    Delete(&'static str),
}

/// The slice, in the table's order: (structure, pointer, how).
const SLICE: &[(&str, &str, Served)] = &[
    (SCREEN, "context_create", Served::ContextCreate),
    (SCREEN, DESTROY, Served::ScreenDestroy),
    (CONTEXT, DESTROY, Served::ContextDestroy),
    (CONTEXT, "create_blend_state", Served::Make(BLEND, "pipe_blend_state")),
    (CONTEXT, "bind_blend_state", Served::Bind(BLEND)),
    (CONTEXT, "delete_blend_state", Served::Delete(BLEND)),
    (CONTEXT, "create_depth_stencil_alpha_state", Served::Make(DEPTH_STENCIL_ALPHA, "pipe_depth_stencil_alpha_state")),
    (CONTEXT, "bind_depth_stencil_alpha_state", Served::Bind(DEPTH_STENCIL_ALPHA)),
    (CONTEXT, "delete_depth_stencil_alpha_state", Served::Delete(DEPTH_STENCIL_ALPHA)),
    (CONTEXT, "create_rasterizer_state", Served::Make(RASTERIZER, "pipe_rasterizer_state")),
    (CONTEXT, "bind_rasterizer_state", Served::Bind(RASTERIZER)),
    (CONTEXT, "delete_rasterizer_state", Served::Delete(RASTERIZER)),
    (CONTEXT, "create_sampler_state", Served::Make(SAMPLER, "pipe_sampler_state")),
    (CONTEXT, "bind_sampler_states", Served::BindSlots(SAMPLER, MAX_SAMPLERS)),
    (CONTEXT, "delete_sampler_state", Served::Delete(SAMPLER)),
    (CONTEXT, "create_vertex_elements_state", Served::MakeList(VERTEX_ELEMENTS, VERTEX_ELEMENT, MAX_ATTRIBUTES)),
    (CONTEXT, "bind_vertex_elements_state", Served::Bind(VERTEX_ELEMENTS)),
    (CONTEXT, "delete_vertex_elements_state", Served::Delete(VERTEX_ELEMENTS)),
];

/// The kinds of state the slice holds, each a map of the registry: (kind, field). A context is held too, in a map
/// serve.rs declares by itself.
const HELD: &[(&str, &str)] = &[
    ("Blend", BLEND),
    ("DepthStencilAlpha", DEPTH_STENCIL_ALPHA),
    ("Rasterizer", RASTERIZER),
    ("Sampler", SAMPLER),
    ("VertexElements", VERTEX_ELEMENTS),
];

/// Returns the table entry's name: the pointer's, the screen's destroy `screen_destroy`, the context's `context_destroy`.
fn entry_name(structure: &str, pointer: &str) -> String {
    match (structure, pointer) {
        (SCREEN, DESTROY) => SCREEN_DESTROY.to_string(),
        (CONTEXT, DESTROY) => CONTEXT_DESTROY.to_string(),
        _ => pointer.to_string(),
    }
}

/// The C and Rust types of one table entry: the C return, the C parameters after the two keys (type, name), the Rust
/// parameters after the two keys (name, type), and the Rust return.
struct EntryTypes {
    c_return: &'static str,
    c_params: Vec<(String, &'static str)>,
    rust_params: Vec<(&'static str, String)>,
    rust_return: &'static str,
}

/// Returns the C and Rust types of one table entry.
fn entry_types(how: Served) -> EntryTypes {
    let (c_return, c_params, rust_params, rust_return) = match how {
        Served::ContextCreate => (C_ADDRESS, vec![(C_ADDRESS.to_string(), PRIVATE_C), (C_U32.to_string(), FLAGS)], vec![(PRIVATE_RUST, rust_types::USIZE.to_string()), (FLAGS, rust_types::U32.to_string())], rust_types::USIZE),
        Served::ScreenDestroy | Served::ContextDestroy => (C_ANSWER, Vec::new(), Vec::new(), rust_types::U8),
        Served::Make(_, structure) => (C_ADDRESS, vec![(format!("struct {}", c_flat(structure)), STATE)], vec![(STATE, rust_flat(structure))], rust_types::USIZE),
        Served::MakeList(..) => (C_ADDRESS, vec![(VERTEX_ELEMENTS_C.to_string(), LIST)], vec![(LIST, VERTEX_ELEMENTS_RUST.to_string())], rust_types::USIZE),
        Served::Bind(_) | Served::Delete(_) => (C_ANSWER, vec![(C_ADDRESS.to_string(), STATE)], vec![(STATE, rust_types::USIZE.to_string())], rust_types::U8),
        Served::BindSlots(..) => (
            C_ANSWER,
            vec![(C_I32.to_string(), SHADER), (C_U32.to_string(), START_SLOT), (KEYS_C.to_string(), SLOTS)],
            vec![(SHADER, rust_types::I32.to_string()), (START_SLOT, rust_types::U32.to_string()), (SLOTS, KEYS_RUST.to_string())],
            rust_types::U8,
        ),
    };
    EntryTypes { c_return, c_params, rust_params, rust_return }
}

/// Returns the Rust function one entry points at, generic over the implementation.
fn rust_function(structure: &str, pointer: &str, how: Served) -> String {
    let name = entry_name(structure, pointer);
    let types = entry_types(how);
    let ret = types.rust_return;
    let params: String = types.rust_params.iter().map(|(param, ty)| format!(", {param}: {ty}")).collect();
    let (key_params, find_context) = match how {
        Served::ContextCreate | Served::ScreenDestroy => (KEYS_OF_SCREEN, ""),
        _ => (KEYS_OF_CONTEXT, FIND_CONTEXT),
    };
    let find_screen = FIND_SCREEN;
    let body = match how {
        Served::ContextCreate => format!("{find_screen}    let Ok(private) = u64::try_from(private) else {{ return 0 }};\n    served.screen.context_create(private, flags).map_or(0, |made| served.contexts.insert(made))\n"),
        Served::ScreenDestroy => SCREEN_DESTROY_BODY.to_string(),
        Served::ContextDestroy => format!("{find_screen}    let Some(context) = served.contexts.take(context) else {{ return 0 }};\n    context.destroy();\n    1\n"),
        Served::Make(map, _) => format!(
            "{find_screen}{find_context}    let held = Held::<G>::new();\n    let Some(owned) = state.owned(&held) else {{ return 0 }};\n    context.{pointer}(&owned).map_or(0, |made| served.{}.insert(made))\n",
            map
        ),
        Served::MakeList(map, _, _) => format!(
            "{find_screen}{find_context}    let held = Held::<G>::new();\n    let Some(elements) = list.elements.get(..usize::try_from(list.count).unwrap_or(usize::MAX)) else {{ return 0 }};\n    let Some(owned) = elements.iter().map(|element| element.owned(&held)).collect::<Option<Vec<_>>>() else {{ return 0 }};\n    context.{pointer}(&owned).map_or(0, |made| served.{}.insert(made))\n",
            map
        ),
        Served::Bind(map) => format!(
            "{find_screen}{find_context}    let object = if state == 0 {{ None }} else {{\n        let Some(object) = served.{}.get(state) else {{ return 0 }};\n        Some(object)\n    }};\n    context.{pointer}(object.as_deref());\n    1\n",
            map
        ),
        Served::BindSlots(map, _) => format!(
            "{find_screen}{find_context}    let Some(keys) = slots.keys.get(..usize::try_from(slots.count).unwrap_or(usize::MAX)) else {{ return 0 }};\n    let mut objects = Vec::with_capacity(keys.len());\n    for &key in keys {{\n        if key == 0 {{\n            objects.push(None);\n        }} else {{\n            let Some(object) = served.{}.get(key) else {{ return 0 }};\n            objects.push(Some(object));\n        }}\n    }}\n    let lent: Vec<_> = objects.iter().map(Option::as_deref).collect();\n    context.{pointer}(values::MesaShaderStage(shader), start_slot, &lent);\n    1\n",
            map
        ),
        Served::Delete(map) => format!("{find_screen}{find_context}    let Some(object) = served.{}.take(state) else {{ return 0 }};\n    context.{pointer}(object);\n    1\n", map),
    };
    format!("/// Mesa's `{structure}.{pointer}`, from its trampoline in serve.c.\nextern \"C\" fn {name}<G: Servable>({key_params}{params}) -> {ret} {{\n{body}}}\n")
}

/// Returns the C trampoline of one pointer.
fn c_trampoline(structure: &str, pointer: &str, how: Served) -> String {
    let name = entry_name(structure, pointer);
    match how {
        Served::ContextCreate => format!(
            "static struct pipe_context *wc_{name}(struct pipe_screen *screen, void *priv, unsigned flags)\n{{\n    struct wc_screen *s = (struct wc_screen *)screen;\n    const uintptr_t key = s->table->context_create(s->key, 0, (uintptr_t)priv, flags);\n    if (!key)\n        return NULL;\n    struct wc_context *c = calloc(1, sizeof *c);\n    if (!c) {{\n        s->table->context_destroy(s->key, key);\n        return NULL;\n    }}\n    c->key = key;\n    c->screen = s;\n    c->base.screen = screen;\n    c->base.priv = priv;\n    wc_context_pointers(&c->base);\n    return &c->base;\n}}\n"
        ),
        Served::ScreenDestroy => format!("static void wc_{name}(struct pipe_screen *screen)\n{{\n    struct wc_screen *s = (struct wc_screen *)screen;\n    /* The table is Rust's and ends with the screen: nothing of it is read after the call. */\n    if (s->table->screen_destroy(s->key, 0))\n        free(s);\n}}\n"),
        Served::ContextDestroy => format!("static void wc_{name}(struct pipe_context *pipe)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (c->screen->table->context_destroy(c->screen->key, c->key))\n        free(c);\n}}\n"),
        Served::Make(_, structure) => format!(
            "static void *wc_{name}(struct pipe_context *pipe, const struct {structure} *state)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (!state)\n        return NULL;\n    struct {flat} flat;\n    {flat}_from(state, &flat);\n    return (void *)c->screen->table->{name}(c->screen->key, c->key, flat);\n}}\n",
            flat = c_flat(structure)
        ),
        Served::MakeList(_, structure, bound) => format!(
            "static void *wc_{name}(struct pipe_context *pipe, unsigned count, const struct {structure} *elements)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (count > {bound} || (count && !elements))\n        return NULL;\n    struct wc_vertex_elements list;\n    memset(&list, 0, sizeof list);\n    list.count = count;\n    for (unsigned i = 0; i < count; i++)\n        {flat}_from(&elements[i], &list.elements[i]);\n    return (void *)c->screen->table->{name}(c->screen->key, c->key, list);\n}}\n",
            flat = c_flat(structure)
        ),
        Served::Bind(_) | Served::Delete(_) => format!("static void wc_{name}(struct pipe_context *pipe, void *state)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    c->screen->table->{name}(c->screen->key, c->key, (uintptr_t)state);\n}}\n"),
        Served::BindSlots(_, bound) => format!(
            "static void wc_{name}(struct pipe_context *pipe, mesa_shader_stage shader, unsigned start_slot, unsigned count, void **states)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (count > {bound})\n        return;\n    struct wc_keys slots;\n    memset(&slots, 0, sizeof slots);\n    slots.count = count;\n    for (unsigned i = 0; i < count; i++)\n        slots.keys[i] = states ? (uintptr_t)states[i] : 0;\n    c->screen->table->{name}(c->screen->key, c->key, (int32_t)shader, start_slot, slots);\n}}\n"
        ),
    }
}

/// Checks that every pointer of the slice is in the plan and is a method of the implementation's.
///
/// A pointer Mesa's own function fills, or one the same as another, is not.
fn slice_is_planned(plan: &[Entry]) -> Result<(), String> {
    for (structure, pointer, _) in SLICE {
        let planned = plan.iter().find(|entry| entry.structure == *structure && entry.pointer == *pointer).ok_or_else(|| format!("{structure}.{pointer}: not planned"))?;
        if planned.roles.iter().any(|role| matches!(role, Role::MesaFills(_) | Role::SameAs(_))) {
            return Err(format!("{structure}.{pointer}: not the implementation's"));
        }
    }
    Ok(())
}

/// Returns serve.rs, serve.c and the report line.
pub fn generate(header: &Header) -> Result<(String, String, String), String> {
    let bound = |name: &str| header.known_numbers.get(name).copied().ok_or_else(|| format!("no value for {name}"));
    slice_is_planned(PLAN)?;
    let samplers = bound(MAX_SAMPLERS)?;
    let attributes = bound(MAX_ATTRIBUTES)?;
    // Rust.
    let mut rust = String::new();
    let mut table = String::new();
    let mut filled = String::new();
    for (structure, pointer, how) in SLICE {
        let name = entry_name(structure, pointer);
        let types = entry_types(*how);
        let params: String = types.rust_params.iter().map(|(_, ty)| format!(", {ty}")).collect();
        let _ = writeln!(table, "    /// `{structure}.{pointer}`.\n    {name}: extern \"C\" fn(usize, usize{params}) -> {},", types.rust_return);
        let _ = writeln!(filled, "            {name}: {name}::<G>,");
        let _ = writeln!(rust, "{}", rust_function(structure, pointer, *how));
    }
    let kinds_bound: Vec<String> = std::iter::once(CONTEXT_KIND).chain(HELD.iter().map(|(kind, _)| *kind)).map(|kind| format!("{kind}: Send + Sync")).collect();
    let maps: String = HELD.iter().map(|(kind, field)| format!("    /// Each {kind} Mesa holds, by key.\n    pub {field}: Map<G::{kind}>,\n")).collect();
    let new_maps: String = HELD.iter().map(|(_, field)| format!("            {field}: Map::default(),\n")).collect();
    let header_rust = HEADER_RUST;
    let rust_file = format!(
        "{header_rust}//! The serving glue's first slice: the screen's and the context's life and the five states. Each entry of `Table` is\n//! called by its trampoline in serve.c with keys and flat copies by value; it finds the screen and the objects by key,\n//! refuses a key not held, and calls the implementation with no lock held. Rust follows no pointer of Mesa's.\n\nuse wcontainers_gallium::{{Gallium, GalliumContext, values}};\n\nuse crate::flat::*;\nuse crate::held::Held;\nuse crate::registry::{{self, Map}};\n\n/// An implementation the glue can serve: its objects may be used from Mesa's threads.\npub trait Servable: Gallium<{}> + Send + Sync + 'static {{}}\n\nimpl<G: Gallium<{}> + Send + Sync + 'static> Servable for G {{}}\n\n/// A bounded list of keys (states at slots), as serve.c's `struct wc_keys`: `count` of them, at most {samplers}.\n#[repr(C)]\n#[derive(Clone, Copy, Debug)]\npub struct KeysList {{\n    /// How many keys are given.\n    pub count: u32,\n    /// The keys (zero names none).\n    pub keys: [usize; {samplers}],\n}}\n\n/// A bounded list of vertex elements, as serve.c's `struct wc_vertex_elements`: `count` of them, at most {attributes}.\n#[repr(C)]\n#[derive(Clone, Copy, Debug)]\npub struct VertexElementsList {{\n    /// How many elements are given.\n    pub count: u32,\n    /// The elements.\n    pub elements: [{}; {attributes}],\n}}\n\n/// The Rust functions serve.c's trampolines call, as serve.c's `struct wc_table` (the same order).\n#[repr(C)]\npub struct Table {{\n{table}}}\n\n/// A screen being served: the implementation, the objects Mesa holds by key, and the table its trampolines call.\npub struct Served<G: Servable> {{\n    /// The implementation.\n    pub screen: G,\n    /// Each context Mesa holds, by key.\n    pub contexts: Map<G::Context>,\n{maps}    /// The table serve.c's trampolines call; it lives as long as the screen is served.\n    pub table: Table,\n}}\n\nimpl<G: Servable> Served<G> {{\n    /// A screen of the implementation, with nothing held yet.\n    pub fn new(screen: G) -> Served<G> {{\n        Served {{\n            screen,\n            contexts: Map::default(),\n{new_maps}            table: Table {{\n{filled}            }},\n        }}\n    }}\n}}\n\n#[cfg(mesa)]\n#[expect(unsafe_code, reason = \"serve.c defines wc_screen_create as declared here\")]\nunsafe extern \"C\" {{\n    fn wc_screen_create(key: usize, table: *const Table) -> usize;\n}}\n\n/// Serves an implementation: the address of the `struct pipe_screen` Mesa calls (a number Rust never follows), or None\n/// where C could not allocate it.\n#[cfg(mesa)]\npub fn serve<G: Servable>(screen: G) -> Option<usize> {{\n    let served = std::sync::Arc::new(Served::new(screen));\n    let key = registry::keep_screen(std::sync::Arc::clone(&served));\n    #[expect(unsafe_code, reason = \"serve.c: wc_screen_create takes the screen's key and a pointer to its table, which lives as long as the screen is served (the Arc kept in the registry until the screen's destroy), reads only the table's address and allocates the C screen\")]\n    // SAFETY: our own C function, given a number and a pointer to our own table, kept alive by the registry.\n    let address = unsafe {{ wc_screen_create(key, &raw const served.table) }};\n    if address == 0 {{\n        let _ = registry::take_screen::<Served<G>>(key);\n        return None;\n    }}\n    Some(address)\n}}\n\n{rust}",
        kinds_bound.join(", "),
        kinds_bound.join(", "),
        rust_flat(VERTEX_ELEMENT),
    );
    // C.
    let mut c = String::new();
    let _ = writeln!(c, "/* Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit. */\n/* The serving glue's first slice: one trampoline per pointer, flattening what Mesa passes and calling Rust's table\n * by value; C frees what it allocated only when Rust answers that it was live. */\n#include <stdint.h>\n#include <stdlib.h>\n#include <string.h>\n\n#include \"pipe/p_context.h\"\n#include \"pipe/p_defines.h\"\n#include \"pipe/p_screen.h\"\n#include \"pipe/p_state.h\"\n\n#include \"flat.h\"\n");
    let _ = writeln!(c, "struct wc_keys {{\n    uint32_t count;\n    uintptr_t keys[PIPE_MAX_SAMPLERS];\n}};\n\nstruct wc_vertex_elements {{\n    uint32_t count;\n    struct {} elements[PIPE_MAX_ATTRIBS];\n}};\n", c_flat(VERTEX_ELEMENT));
    let mut c_table = String::new();
    for (structure, pointer, how) in SLICE {
        let name = entry_name(structure, pointer);
        let types = entry_types(*how);
        let params: String = types.c_params.iter().map(|(ty, param)| format!(", {ty} {param}")).collect();
        let _ = writeln!(c_table, "    {} (*{name})(uintptr_t screen, uintptr_t context{params});", types.c_return);
    }
    let _ = writeln!(c, "/* Rust's table (serve.rs `Table`, the same order). */\nstruct wc_table {{\n{c_table}}};\n\nstruct wc_screen {{\n    struct pipe_screen base;\n    uintptr_t key;\n    const struct wc_table *table;\n}};\n\nstruct wc_context {{\n    struct pipe_context base;\n    uintptr_t key;\n    struct wc_screen *screen;\n}};\n\nstatic void wc_context_pointers(struct pipe_context *pipe);\nuintptr_t wc_screen_create(uintptr_t key, const struct wc_table *table);\nsize_t wc_table_size(void);\n");
    let mut context_pointers = String::new();
    let mut screen_pointers = String::new();
    for (structure, pointer, how) in SLICE {
        let _ = writeln!(c, "{}", c_trampoline(structure, pointer, *how));
        let (receiver, pointers) = if *structure == SCREEN { (C_SCREEN, &mut screen_pointers) } else { (C_CONTEXT, &mut context_pointers) };
        let _ = writeln!(pointers, "    {receiver}->{pointer} = wc_{};", entry_name(structure, pointer));
    }
    let _ = writeln!(c, "static void wc_context_pointers(struct pipe_context *pipe)\n{{\n{context_pointers}}}\n\nuintptr_t wc_screen_create(uintptr_t key, const struct wc_table *table)\n{{\n    struct wc_screen *s = calloc(1, sizeof *s);\n    if (!s || !table)\n        return 0;\n    s->key = key;\n    s->table = table;\n    struct pipe_screen *screen = &s->base;\n{screen_pointers}    return (uintptr_t)screen;\n}}\n\n/* The table's size, which the Rust side checks against its own. */\nsize_t wc_table_size(void)\n{{\n    return sizeof(struct wc_table);\n}}");
    Ok((rust_file, c, format!("GALLIUM SERVED: {} pointers of the slice (of {} planned)\n", SLICE.len(), PLAN.len())))
}

#[cfg(test)]
mod made_up_plans {
    use super::{SLICE, slice_is_planned};
    use crate::gallium::{Entry, Role};

    /// Returns a planned pointer of a made-up plan.
    fn entry(structure: &'static str, pointer: &'static str, roles: &'static [Role]) -> Entry {
        Entry { structure, pointer, roles, caller: "made up" }
    }

    /// Checks that each pointer of the slice is looked up by its structure and its name, and is the implementation's.
    ///
    /// Before the slice's own entries the made-up plan holds, for each, the same name in another structure, and in
    /// each structure another name, all the same as some other pointer: none of them is the slice's pointer.
    #[test]
    fn each_pointer_of_the_slice_is_planned_as_the_implementations() {
        const SAME: &[Role] = &[Role::SameAs("pipe_screen.other")];
        const READS: &[Role] = &[Role::Reads(&[])];
        const FILLS: &[Role] = &[Role::MesaFills("u_default_it")];
        // The decoys, then the slice's own entries, the first with `first` roles or none.
        let plan = |first: Option<&'static [Role]>| -> Vec<Entry> {
            let decoys = SLICE.iter().map(|&(_, pointer, _)| entry("u_transfer_vtbl", pointer, SAME)).chain([entry("pipe_screen", "other", SAME), entry("pipe_context", "other", SAME)]);
            let own = SLICE.iter().enumerate().filter_map(|(at, &(structure, pointer, _))| if at == 0 { first.map(|roles| entry(structure, pointer, roles)) } else { Some(entry(structure, pointer, READS)) });
            decoys.chain(own).collect()
        };
        let (structure, pointer, _) = SLICE[0];
        assert_eq!(slice_is_planned(&plan(Some(READS))), Ok(()));
        assert_eq!(slice_is_planned(&plan(None)), Err(format!("{structure}.{pointer}: not planned")));
        assert_eq!(slice_is_planned(&plan(Some(FILLS))), Err(format!("{structure}.{pointer}: not the implementation's")));
        assert_eq!(slice_is_planned(&plan(Some(SAME))), Err(format!("{structure}.{pointer}: not the implementation's")));
    }
}
