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

use crate::c_types;
use crate::cheader::{HANDLE_PREFIX, Header, STRUCT_PREFIX};
use crate::gallium::{CONTEXT, DESTROY, Entry, PIPE_CONTEXT, PIPE_SCREEN, PLAN, Role};
use crate::gallium_glue::{HEADER_C, HEADER_RUST, c_flat, rust_flat};
use crate::names::{self, NAME_LIST_SEPARATOR};
use crate::rust_types;

/// Mesa's bounds of the slice's two lists (p_state.h).
const MOST_SAMPLERS: &str = "PIPE_MAX_SAMPLERS";
const MOST_ATTRIBUTES: &str = "PIPE_MAX_ATTRIBS";
/// The text of serve.rs and serve.c but what each planned pointer adds, whose place a marker holds.
const SERVE_RUST: &str = include_str!("../templates/gallium/serve.rs");
const SERVE_C: &str = include_str!("../templates/gallium/serve.c");
/// The markers of serve.rs: the bounds of the kinds, the two lists' most elements, and the lines each pointer or kind adds.
const KINDS_BOUND: &str = "KindsBound";
const SAMPLERS_BOUND: &str = "SAMPLERS";
const ATTRIBUTES_BOUND: &str = "ATTRIBUTES";
const TABLE_LINE: &str = "    // @TABLE@\n";
const MAPS_LINE: &str = "    // @MAPS@\n";
const NEW_MAPS_LINE: &str = "            // @NEW_MAPS@\n";
const FILLED_LINE: &str = "                // @FILLED@\n";
/// The markers of serve.c.
const TABLE: &str = "@TABLE@";
const TRAMPOLINES: &str = "@TRAMPOLINES@";
const CONTEXT_POINTERS: &str = "@CONTEXT_POINTERS@";
const SCREEN_POINTERS: &str = "@SCREEN_POINTERS@";
/// The lines finding the screen a call names, and its context, each answering zero where the key is not held.
///
/// C reads zero as refused.
const FIND_SCREEN: &str = "    let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };\n";
const FIND_CONTEXT: &str = "    let Some(context) = served.contexts.get(context) else { return 0 };\n";
/// The lines ending a screen, which leaves the registry first.
const END_SCREEN: &str = "    let Some(served) = registry::take_screen::<Served<G>>(screen) else { return 0 };\n    served.screen.destroy();\n    1\n";
/// What serve.c calls the table's owner in the function that fills it.
const SCREEN_VARIABLE: &str = "screen";
const CONTEXT_VARIABLE: &str = "pipe";

/// A type as Rust and as C name it.
type BothTypes = (&'static str, &'static str);
/// An object's key, or a number the size of a pointer.
const KEY: BothTypes = (rust_types::USIZE, c_types::USIZE);
/// Whether a call was served.
const SERVED: BothTypes = (rust_types::U8, c_types::U8);
const UNSIGNED_NUMBER: BothTypes = (rust_types::U32, c_types::U32);
const DECLARED_VALUE: BothTypes = (rust_types::I32, c_types::I32);
/// The two bounded lists, declared in serve.rs and in serve.c.
const KEYS_LIST: BothTypes = ("KeysList", "struct wc_keys");
const VERTEX_ELEMENTS_LIST: BothTypes = ("VertexElementsList", "struct wc_vertex_elements");

/// The parameters of the table's entries after the two keys, each with its type.
const NEW_CONTEXT_PARAMETERS: [(&str, BothTypes); 2] = [("private", KEY), ("flags", UNSIGNED_NUMBER)];
const LIST_PARAMETERS: [(&str, BothTypes); 1] = [("list", VERTEX_ELEMENTS_LIST)];
const STATE_PARAMETERS: [(&str, BothTypes); 1] = [(STATE, KEY)];
const SLOTS_PARAMETERS: [(&str, BothTypes); 3] = [("shader", DECLARED_VALUE), ("start_slot", UNSIGNED_NUMBER), ("slots", KEYS_LIST)];
/// The parameter holding a state, by its key or as a flat copy.
const STATE: &str = "state";
/// The parameter holding the context's key, and its name where the screen's own two calls leave it unread.
const CONTEXT_KEY: &str = "context";
const UNREAD_CONTEXT_KEY: &str = "_context";
/// The table's entries ending a screen and a context, which Mesa both names `destroy`.
const SCREEN_DESTROY: &str = "screen_destroy";
const CONTEXT_DESTROY: &str = "context_destroy";

/// How the slice's pointers are served.
#[derive(Clone, Copy)]
enum Served {
    /// `pipe_screen.context_create`.
    ContextCreate,
    /// `pipe_screen.destroy`.
    ScreenDestroy,
    /// `pipe_context.destroy`.
    ContextDestroy,
    /// A state made from one plain structure: (kind, structure).
    Make(&'static str, &'static str),
    /// A state made from a bounded list of plain structures: (kind, structure, bound).
    MakeList(&'static str, &'static str, &'static str),
    /// A state bound (or none).
    Bind(&'static str),
    /// States bound at slots, a bounded list: (kind, bound).
    BindSlots(&'static str, &'static str),
    /// A state given back.
    Delete(&'static str),
}

/// The slice, in the table's order: (structure, pointer, how).
const SLICE: &[(&str, &str, Served)] = &[
    (PIPE_SCREEN, "context_create", Served::ContextCreate),
    (PIPE_SCREEN, DESTROY, Served::ScreenDestroy),
    (PIPE_CONTEXT, DESTROY, Served::ContextDestroy),
    (PIPE_CONTEXT, "create_blend_state", Served::Make("Blend", "pipe_blend_state")),
    (PIPE_CONTEXT, "bind_blend_state", Served::Bind("Blend")),
    (PIPE_CONTEXT, "delete_blend_state", Served::Delete("Blend")),
    (PIPE_CONTEXT, "create_depth_stencil_alpha_state", Served::Make("DepthStencilAlpha", "pipe_depth_stencil_alpha_state")),
    (PIPE_CONTEXT, "bind_depth_stencil_alpha_state", Served::Bind("DepthStencilAlpha")),
    (PIPE_CONTEXT, "delete_depth_stencil_alpha_state", Served::Delete("DepthStencilAlpha")),
    (PIPE_CONTEXT, "create_rasterizer_state", Served::Make("Rasterizer", "pipe_rasterizer_state")),
    (PIPE_CONTEXT, "bind_rasterizer_state", Served::Bind("Rasterizer")),
    (PIPE_CONTEXT, "delete_rasterizer_state", Served::Delete("Rasterizer")),
    (PIPE_CONTEXT, "create_sampler_state", Served::Make("Sampler", "pipe_sampler_state")),
    (PIPE_CONTEXT, "bind_sampler_states", Served::BindSlots("Sampler", MOST_SAMPLERS)),
    (PIPE_CONTEXT, "delete_sampler_state", Served::Delete("Sampler")),
    (PIPE_CONTEXT, "create_vertex_elements_state", Served::MakeList("VertexElements", "pipe_vertex_element", MOST_ATTRIBUTES)),
    (PIPE_CONTEXT, "bind_vertex_elements_state", Served::Bind("VertexElements")),
    (PIPE_CONTEXT, "delete_vertex_elements_state", Served::Delete("VertexElements")),
];

/// The kinds of state the slice holds, each in a map of the registry named for it (`field_of`).
///
/// The contexts' map is serve.rs's own.
const STATES: &[&str] = &["Blend", "DepthStencilAlpha", "Rasterizer", "Sampler", "VertexElements"];

/// Returns the registry's field holding the states of `kind`.
fn field_of(kind: &str) -> String {
    names::snake_case(kind)
}

/// Returns the table entry's name: the pointer's, but for the two that end a screen or a context.
fn entry_name(pointer: &'static str, how: Served) -> &'static str {
    match how {
        Served::ScreenDestroy => SCREEN_DESTROY,
        Served::ContextDestroy => CONTEXT_DESTROY,
        _ => pointer,
    }
}

/// One parameter of a table entry after the two keys: its name, and its type as Rust and as C name it.
struct Passed {
    name: &'static str,
    rust: String,
    c: String,
}

/// Returns the parameters of one table entry after the two keys.
fn passed(how: Served) -> Vec<Passed> {
    let known: &[(&'static str, BothTypes)] = match how {
        Served::Make(_, structure) => return vec![Passed { name: STATE, rust: rust_flat(structure), c: format!("{STRUCT_PREFIX}{}", c_flat(structure)) }],
        Served::ContextCreate => &NEW_CONTEXT_PARAMETERS,
        Served::ScreenDestroy | Served::ContextDestroy => &[],
        Served::MakeList(..) => &LIST_PARAMETERS,
        Served::Bind(_) | Served::Delete(_) => &STATE_PARAMETERS,
        Served::BindSlots(..) => &SLOTS_PARAMETERS,
    };
    known.iter().map(|&(name, (rust, c))| Passed { name, rust: rust.to_string(), c: c.to_string() }).collect()
}

/// Returns the type of a table entry's answer: the key of what it made, or whether it was served.
fn answered(how: Served) -> BothTypes {
    match how {
        Served::ContextCreate | Served::Make(..) | Served::MakeList(..) => KEY,
        Served::ScreenDestroy | Served::ContextDestroy | Served::Bind(_) | Served::BindSlots(..) | Served::Delete(_) => SERVED,
    }
}

/// Returns the Rust function one entry points at, generic over the implementation.
fn rust_function(structure: &str, pointer: &'static str, how: Served) -> String {
    let name = entry_name(pointer, how);
    let params: String = passed(how).iter().map(|param| format!(", {}: {}", param.name, param.rust)).collect();
    let (ret, _) = answered(how);
    let context = if structure == PIPE_SCREEN { UNREAD_CONTEXT_KEY } else { CONTEXT_KEY };
    let body = match how {
        Served::ContextCreate => format!("{FIND_SCREEN}    let Ok(private) = u64::try_from(private) else {{ return 0 }};\n    served.screen.context_create(private, flags).map_or(0, |made| served.contexts.insert(made))\n"),
        Served::ScreenDestroy => END_SCREEN.to_string(),
        Served::ContextDestroy => format!("{FIND_SCREEN}    let Some(context) = served.contexts.take(context) else {{ return 0 }};\n    context.destroy();\n    1\n"),
        Served::Make(kind, _) => format!(
            "{FIND_SCREEN}{FIND_CONTEXT}    let held = Held::<G>::new();\n    let Some(owned) = state.owned(&held) else {{ return 0 }};\n    context.{pointer}(&owned).map_or(0, |made| served.{}.insert(made))\n",
            field_of(kind)
        ),
        Served::MakeList(kind, _, _) => format!(
            "{FIND_SCREEN}{FIND_CONTEXT}    let held = Held::<G>::new();\n    let Some(elements) = list.elements.get(..usize::try_from(list.count).unwrap_or(usize::MAX)) else {{ return 0 }};\n    let Some(owned) = elements.iter().map(|element| element.owned(&held)).collect::<Option<Vec<_>>>() else {{ return 0 }};\n    context.{pointer}(&owned).map_or(0, |made| served.{}.insert(made))\n",
            field_of(kind)
        ),
        Served::Bind(kind) => format!(
            "{FIND_SCREEN}{FIND_CONTEXT}    let object = if state == 0 {{ None }} else {{\n        let Some(object) = served.{}.get(state) else {{ return 0 }};\n        Some(object)\n    }};\n    context.{pointer}(object.as_deref());\n    1\n",
            field_of(kind)
        ),
        Served::BindSlots(kind, _) => format!(
            "{FIND_SCREEN}{FIND_CONTEXT}    let Some(keys) = slots.keys.get(..usize::try_from(slots.count).unwrap_or(usize::MAX)) else {{ return 0 }};\n    let mut objects = Vec::with_capacity(keys.len());\n    for &key in keys {{\n        if key == 0 {{\n            objects.push(None);\n        }} else {{\n            let Some(object) = served.{}.get(key) else {{ return 0 }};\n            objects.push(Some(object));\n        }}\n    }}\n    let lent: Vec<_> = objects.iter().map(Option::as_deref).collect();\n    context.{pointer}(values::MesaShaderStage(shader), start_slot, &lent);\n    1\n",
            field_of(kind)
        ),
        Served::Delete(kind) => format!("{FIND_SCREEN}{FIND_CONTEXT}    let Some(object) = served.{}.take(state) else {{ return 0 }};\n    context.{pointer}(object);\n    1\n", field_of(kind)),
    };
    format!("/// Mesa's `{structure}.{pointer}`, from its trampoline in serve.c.\nextern \"C\" fn {name}<G: Servable>(screen: usize, {context}: usize{params}) -> {ret} {{\n{body}}}\n")
}

/// Returns the C trampoline of one pointer.
fn c_trampoline(pointer: &'static str, how: Served) -> String {
    let name = entry_name(pointer, how);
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
    let mut table = String::new();
    let mut filled = String::new();
    let mut functions = String::new();
    let mut c_table = String::new();
    let mut trampolines = String::new();
    let mut context_pointers = String::new();
    let mut screen_pointers = String::new();
    for (structure, pointer, how) in SLICE {
        let name = entry_name(pointer, *how);
        let (ret, c_ret) = answered(*how);
        let types: String = passed(*how).iter().map(|param| format!(", {}", param.rust)).collect();
        let c_params: String = passed(*how).iter().map(|param| format!(", {} {}", param.c, param.name)).collect();
        let _ = writeln!(table, "    /// `{structure}.{pointer}`.\n    {name}: extern \"C\" fn(usize, usize{types}) -> {ret},");
        let _ = writeln!(filled, "                {name}: {name}::<G>,");
        let _ = writeln!(functions, "\n{}", rust_function(structure, pointer, *how).trim_end());
        let _ = writeln!(c_table, "    {c_ret} (*{name})(uintptr_t screen, uintptr_t context{c_params});");
        let _ = writeln!(trampolines, "{}", c_trampoline(pointer, *how));
        let (owner, pointers) = if *structure == PIPE_SCREEN { (SCREEN_VARIABLE, &mut screen_pointers) } else { (CONTEXT_VARIABLE, &mut context_pointers) };
        let _ = writeln!(pointers, "    {owner}->{pointer} = {HANDLE_PREFIX}{name};");
    }
    let kinds_bound: Vec<String> = std::iter::once(CONTEXT).chain(STATES.iter().copied()).map(|kind| format!("{kind}: Send + Sync")).collect();
    let maps: String = STATES.iter().map(|kind| format!("    /// Each {kind} Mesa holds, by key.\n    pub {}: Map<G::{kind}>,\n", field_of(kind))).collect();
    let new_maps: String = STATES.iter().map(|kind| format!("            {}: Map::default(),\n", field_of(kind))).collect();
    let rust = SERVE_RUST
        .replace(KINDS_BOUND, &kinds_bound.join(NAME_LIST_SEPARATOR))
        .replace(SAMPLERS_BOUND, &bound(MOST_SAMPLERS)?.to_string())
        .replace(ATTRIBUTES_BOUND, &bound(MOST_ATTRIBUTES)?.to_string())
        .replace(TABLE_LINE, &table)
        .replace(MAPS_LINE, &maps)
        .replace(NEW_MAPS_LINE, &new_maps)
        .replace(FILLED_LINE, &filled);
    let c = SERVE_C
        .replace(TABLE, &c_table)
        .replace(TRAMPOLINES, &trampolines)
        .replace(CONTEXT_POINTERS, &context_pointers)
        .replace(SCREEN_POINTERS, &screen_pointers);
    let report = format!("GALLIUM SERVED: {} pointers of the slice (of {} planned)\n", SLICE.len(), PLAN.len());
    Ok((format!("{HEADER_RUST}{rust}{functions}"), format!("{HEADER_C}{c}"), report))
}

#[cfg(test)]
mod made_up_plans {
    use super::{SLICE, slice_is_planned};
    use crate::gallium::{Entry, PIPE_CONTEXT, PIPE_SCREEN, Role};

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
            let decoys = SLICE.iter().map(|&(_, pointer, _)| entry(crate::gallium::TRANSFER_TABLE, pointer, SAME)).chain([entry(PIPE_SCREEN, "other", SAME), entry(PIPE_CONTEXT, "other", SAME)]);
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
