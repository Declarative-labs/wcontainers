//! Gallium's serving glue (AC8 step 2), its first slice: the screen's and the context's life, the five states (made,
//! bound, given back) and the setters of plain values (a structure pointed at, one by value, a bounded list at slots, a
//! number). For each pointer, a C trampoline (serve.c) that Mesa calls, which flattens what Mesa
//! passes into plain data of our own and calls one Rust function through the screen's table, by value: keys and flat
//! copies, never a pointer Rust follows (a bounded list goes as a fixed array with its count, refused past its bound in
//! C); and that Rust function (serve.rs), which finds the screen and the objects by key in the registry, refuses a key
//! it does not hold, makes the trait's owned values, and calls the implementation with no lock held. C frees an object
//! it allocated only when Rust answers that it was live.
//!
//! Written with the rest of the direct crate by `api-crate-generator gallium`.

use std::fmt::Write as _;

use crate::cheader::Header;
use crate::gallium::PLAN;
use crate::gallium_glue::{c_flat, rust_flat};

/// How the slice's pointers are served.
#[derive(Clone, Copy)]
enum Served {
    /// pipe_screen.context_create.
    ContextCreate,
    /// pipe_screen.destroy.
    ScreenDestroy,
    /// pipe_context.destroy.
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
    /// A value set from one plain structure Mesa points at: (structure).
    Set(&'static str),
    /// A value set from one plain structure Mesa passes by value: (structure).
    SetValue(&'static str),
    /// Values set at slots from a bounded list of plain structures: (structure, bound, the list's name).
    SetSlots(&'static str, &'static str, &'static str),
    /// A value set from one number Mesa passes: (its C type, the trait's Rust type, the trait's parameter). A `bool` crosses
    /// the table as a byte, any other value of which C could pass is true.
    SetNumber(&'static str, &'static str, &'static str),
    /// Bytes the screen gives (a name): asked once while serve.c makes the screen, kept by C for the screen's life and
    /// given to Mesa from there.
    ScreenBytes,
    /// pipe_screen.is_format_supported: the format, the target and three numbers, answered as a flag.
    FormatSupported,
    /// A value the context gives: (its C type, the Rust type that carries it across the table, the answer where the
    /// implementation is refused or panics, and for a declared value its type and the constant of that answer). A
    /// declared value Mesa does not declare is answered as that constant too.
    ContextAnswer(&'static str, &'static str, &'static str, Option<(&'static str, &'static str)>),
    /// A counted object the screen makes from one plain structure Mesa points at (its template): (kind, structure). C
    /// makes Mesa's object from the template, with Mesa's count at one reference, and keeps the object's key in it.
    ScreenMake(&'static str, &'static str),
    /// A counted object Mesa lets go of (its count reached zero): (kind, structure). The glue's handle is let go; the
    /// object ends with its last handle.
    Release(&'static str, &'static str),
}

/// The slice, in the table's order: (structure, pointer, how).
const SLICE: &[(&str, &str, Served)] = &[
    ("pipe_screen", "context_create", Served::ContextCreate),
    ("pipe_screen", "destroy", Served::ScreenDestroy),
    ("pipe_context", "destroy", Served::ContextDestroy),
    ("pipe_screen", "get_name", Served::ScreenBytes),
    ("pipe_screen", "get_vendor", Served::ScreenBytes),
    ("pipe_screen", "get_device_vendor", Served::ScreenBytes),
    ("pipe_screen", "is_format_supported", Served::FormatSupported),
    ("pipe_screen", "resource_create", Served::ScreenMake("Resource", "pipe_resource")),
    // (Mesa's last reference let go: pipe_resource_reference, u_inlines.h:183.)
    ("pipe_screen", "resource_destroy", Served::Release("Resource", "pipe_resource")),
    ("pipe_context", "create_blend_state", Served::Make("Blend", "pipe_blend_state")),
    ("pipe_context", "bind_blend_state", Served::Bind("Blend")),
    ("pipe_context", "delete_blend_state", Served::Delete("Blend")),
    ("pipe_context", "create_depth_stencil_alpha_state", Served::Make("DepthStencilAlpha", "pipe_depth_stencil_alpha_state")),
    ("pipe_context", "bind_depth_stencil_alpha_state", Served::Bind("DepthStencilAlpha")),
    ("pipe_context", "delete_depth_stencil_alpha_state", Served::Delete("DepthStencilAlpha")),
    ("pipe_context", "create_rasterizer_state", Served::Make("Rasterizer", "pipe_rasterizer_state")),
    ("pipe_context", "bind_rasterizer_state", Served::Bind("Rasterizer")),
    ("pipe_context", "delete_rasterizer_state", Served::Delete("Rasterizer")),
    ("pipe_context", "create_sampler_state", Served::Make("Sampler", "pipe_sampler_state")),
    ("pipe_context", "bind_sampler_states", Served::BindSlots("Sampler", "PIPE_MAX_SAMPLERS")),
    ("pipe_context", "delete_sampler_state", Served::Delete("Sampler")),
    ("pipe_context", "create_vertex_elements_state", Served::MakeList("VertexElements", "pipe_vertex_element", "PIPE_MAX_ATTRIBS")),
    ("pipe_context", "bind_vertex_elements_state", Served::Bind("VertexElements")),
    ("pipe_context", "delete_vertex_elements_state", Served::Delete("VertexElements")),
    ("pipe_context", "set_blend_color", Served::Set("pipe_blend_color")),
    ("pipe_context", "set_stencil_ref", Served::SetValue("pipe_stencil_ref")),
    ("pipe_context", "set_clip_state", Served::Set("pipe_clip_state")),
    ("pipe_context", "set_polygon_stipple", Served::Set("pipe_poly_stipple")),
    ("pipe_context", "set_scissor_states", Served::SetSlots("pipe_scissor_state", "PIPE_MAX_VIEWPORTS", "scissor")),
    ("pipe_context", "set_viewport_states", Served::SetSlots("pipe_viewport_state", "PIPE_MAX_VIEWPORTS", "viewport")),
    ("pipe_context", "set_sample_mask", Served::SetNumber("unsigned", "u32", "sample_mask")),
    ("pipe_context", "set_patch_vertices", Served::SetNumber("uint8_t", "u8", "patch_vertices")),
    ("pipe_context", "set_active_query_state", Served::SetNumber("bool", "bool", "enable")),
    ("pipe_context", "texture_barrier", Served::SetNumber("unsigned", "u32", "flags")),
    ("pipe_context", "memory_barrier", Served::SetNumber("unsigned", "u32", "flags")),
    ("pipe_context", "get_timestamp", Served::ContextAnswer("uint64_t", "u64", "0", None)),
    // (A reset of unknown cause where the implementation fails: Mesa then treats the context as lost, st_cb_flush.c:162.)
    ("pipe_context", "get_device_reset_status", Served::ContextAnswer("enum pipe_reset_status", "u32", "values::ResetStatus::PIPE_UNKNOWN_CONTEXT_RESET.0", Some(("ResetStatus", "PIPE_UNKNOWN_CONTEXT_RESET")))),
];

/// The structures a served pointer takes from Mesa (each copied by serve.c through its `_from`), in the slice's order.
pub fn served_structures() -> Vec<&'static str> {
    SLICE
        .iter()
        .filter_map(|(_, _, how)| match how {
            Served::Make(_, structure) | Served::MakeList(_, structure, _) | Served::Set(structure) | Served::SetValue(structure) | Served::SetSlots(structure, _, _) | Served::ScreenMake(_, structure) => Some(*structure),
            Served::ContextCreate | Served::ScreenDestroy | Served::ContextDestroy | Served::Bind(_) | Served::BindSlots(..) | Served::Delete(_) | Served::SetNumber(..) | Served::ScreenBytes | Served::FormatSupported | Served::ContextAnswer(..) | Served::Release(..) => None,
        })
        .collect()
}

/// The Rust name of a list of `SetSlots`: `scissor` is `ScissorList`.
fn list_type(list: &str) -> String {
    let mut name: String = list.chars().take(1).flat_map(char::to_uppercase).chain(list.chars().skip(1)).collect();
    name.push_str("List");
    name
}

/// The kinds the slice holds, each a map of the registry: (kind, field).
const HELD: &[(&str, &str)] = &[
    ("Context", "contexts"),
    ("Blend", "blend"),
    ("DepthStencilAlpha", "depth_stencil_alpha"),
    ("Rasterizer", "rasterizer"),
    ("Sampler", "sampler"),
    ("VertexElements", "vertex_elements"),
];

/// The counted kinds the slice holds (Mesa counts its references to them; the glue holds one handle for all of them),
/// each a map of the registry holding the glue's handle: (kind, field, Mesa's structure). They end after the contexts,
/// which may use them, and before the screen that made them.
const COUNTED_HELD: &[(&str, &str, &str)] = &[("Resource", "resources", "pipe_resource")];

fn field_of(kind: &str) -> &'static str {
    HELD.iter().map(|(held, field)| (*held, *field)).chain(COUNTED_HELD.iter().map(|(held, field, _)| (*held, *field))).find(|(held, _)| *held == kind).map_or("contexts", |(_, field)| field)
}

/// serve.c's structure of a counted object of `kind`: Mesa's structure, then its key (`Resource` is `wc_resource`).
fn c_counted(kind: &str) -> String {
    format!("wc_{}", crate::names::snake_case(kind))
}

/// The table entry's name: the pointer's, the screen's destroy `screen_destroy`, the context's `context_destroy`.
fn entry_name(structure: &str, pointer: &str) -> String {
    match (structure, pointer) {
        ("pipe_screen", "destroy") => "screen_destroy".to_string(),
        ("pipe_context", "destroy") => "context_destroy".to_string(),
        _ => pointer.to_string(),
    }
}

/// The C and Rust types of one table entry: (C return, C parameters after the two keys, Rust parameters after the two
/// keys, Rust return). An entry whose answer C reads returns it: a key made, or whether the object destroyed was live
/// (C frees its own part only then); every other returns nothing, as the pointer Mesa calls does.
fn entry_types(how: Served) -> (String, String, String, &'static str) {
    match how {
        Served::ContextCreate => ("uintptr_t".into(), "uintptr_t priv, uint32_t flags".into(), "private: usize, flags: u32".into(), "usize"),
        Served::ScreenDestroy | Served::ContextDestroy => ("uint8_t".into(), String::new(), String::new(), "u8"),
        Served::Make(_, structure) => ("uintptr_t".into(), format!("struct {} state", c_flat(structure)), format!("state: {}", rust_flat(structure)), "usize"),
        Served::MakeList(..) => ("uintptr_t".into(), "struct wc_vertex_elements list".into(), "list: VertexElementsList".into(), "usize"),
        Served::Bind(_) | Served::Delete(_) => ("void".into(), "uintptr_t state".into(), "state: usize".into(), ""),
        Served::BindSlots(..) => ("void".into(), "int32_t shader, uint32_t start_slot, struct wc_keys slots".into(), "shader: i32, start_slot: u32, slots: KeysList".into(), ""),
        Served::Set(structure) | Served::SetValue(structure) => ("void".into(), format!("struct {} state", c_flat(structure)), format!("state: {}", rust_flat(structure)), ""),
        Served::SetSlots(_, _, list) => ("void".into(), format!("uint32_t start_slot, struct wc_{list}_list list"), format!("start_slot: u32, list: {}", list_type(list)), ""),
        Served::SetNumber(_, rust, parameter) => ("void".into(), format!("{} {parameter}", c_fixed(rust)), format!("{parameter}: {}", across(rust)), ""),
        Served::ScreenBytes => ("struct wc_bytes".into(), String::new(), String::new(), "Bytes"),
        Served::FormatSupported => (
            "uint8_t".into(),
            "uint32_t format, uint32_t target, uint32_t sample_count, uint32_t storage_sample_count, uint32_t bindings".into(),
            "format: u32, target: u32, sample_count: u32, storage_sample_count: u32, bindings: u32".into(),
            "u8",
        ),
        Served::ContextAnswer(_, rust, _, _) => (c_carried(rust).into(), String::new(), String::new(), rust),
        Served::ScreenMake(_, structure) => ("uintptr_t".into(), format!("struct {} state", c_flat(structure)), format!("state: {}", rust_flat(structure)), "usize"),
        Served::Release(..) => ("uint8_t".into(), "uintptr_t object".into(), "object: usize".into(), "u8"),
    }
}

/// ` -> {ret}`, or nothing for an entry that returns nothing.
fn returning(ret: &str) -> String {
    if ret.is_empty() { String::new() } else { format!(" -> {ret}") }
}

/// The C type of fixed size that carries a number of a Rust type across the table.
fn c_fixed(rust: &str) -> &'static str {
    match rust {
        "u8" | "bool" => "uint8_t",
        _ => "uint32_t",
    }
}

/// The C type that carries a value of a Rust type across the table.
fn c_carried(rust: &str) -> &'static str {
    match rust {
        "u64" => "uint64_t",
        _ => "uint32_t",
    }
}

/// The Rust type that carries a number of a Rust type across the table: a `bool` as a byte.
fn across(rust: &str) -> &str {
    if rust == "bool" { "u8" } else { rust }
}

/// The statement making the owned value of the one structure an entry takes (`state`), refused only where it can be
/// (`refusing`: whether the structure's owned value can be refused, `gallium_glue::refuses`).
fn owned_one(refusing: bool) -> &'static str {
    if refusing { "    let Some(owned) = state.owned(&held) else { return 0 };\n" } else { "    let owned = state.owned(&held);\n" }
}

/// The statement making the owned values of a bounded list's `elements`, refused only where one can be.
fn owned_list(refusing: bool) -> &'static str {
    if refusing {
        "    let Some(owned) = elements.iter().map(|element| element.owned(&held)).collect::<Option<Vec<_>>>() else { return 0 };\n"
    } else {
        "    let owned: Vec<_> = elements.iter().map(|element| element.owned(&held)).collect();\n"
    }
}

/// The answer of an entry where it refuses (a key not held) or the implementation panics.
fn failed(how: Served, ret: &str) -> String {
    match how {
        Served::ScreenBytes => "Bytes::of(&[])".to_string(),
        Served::ContextAnswer(_, _, failed, _) => failed.to_string(),
        _ if ret.is_empty() => "()".to_string(),
        _ => "0".to_string(),
    }
}

/// The Rust function one entry points at, generic over the implementation; `refusing` says whether a structure's owned
/// value can be refused; `declared` gives the C names of a declared value type's values.
fn rust_function(structure: &str, pointer: &str, how: Served, refusing: &dyn Fn(&str) -> bool, declared: &dyn Fn(&str) -> Vec<String>) -> String {
    let name = entry_name(structure, pointer);
    let (_, _, params, ret) = entry_types(how);
    let params = if params.is_empty() { String::new() } else { format!(", {params}") };
    let (key_params, find_context) = match how {
        Served::ContextCreate | Served::ScreenDestroy | Served::ScreenBytes | Served::FormatSupported | Served::ScreenMake(..) | Served::Release(..) => ("screen: usize, _context: usize", ""),
        _ => ("screen: usize, context: usize", "    let Some(context) = served.contexts.get(context) else { return 0 };\n"),
    };
    let find_screen = "    let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };\n";
    let body = match how {
        Served::ContextCreate => format!("{find_screen}    let Ok(private) = u64::try_from(private) else {{ return 0 }};\n    served.screen.context_create(private, flags).map_or(0, |made| served.contexts.insert(made))\n"),
        Served::ScreenDestroy => "    let Some(served) = registry::take_screen::<Served<G>>(screen) else { return 0 };\n    registry::guarded((), || served.screen.destroy());\n    1\n".to_string(),
        Served::ContextDestroy => format!("{find_screen}    let Some(context) = served.contexts.take(context) else {{ return 0 }};\n    registry::guarded((), || context.destroy());\n    1\n"),
        Served::Make(kind, taken) => format!(
            "{find_screen}{find_context}    let held = Held::<G>::new();\n{}    context.{pointer}(&owned).map_or(0, |made| served.{}.insert(made))\n",
            owned_one(refusing(taken)),
            field_of(kind)
        ),
        Served::MakeList(kind, taken, _) => format!(
            "{find_screen}{find_context}    let held = Held::<G>::new();\n    let Some(elements) = list.elements.get(..usize::try_from(list.count).unwrap_or(usize::MAX)) else {{ return 0 }};\n{}    context.{pointer}(&owned).map_or(0, |made| served.{}.insert(made))\n",
            owned_list(refusing(taken)),
            field_of(kind)
        ),
        Served::Bind(kind) => format!(
            "{find_screen}{find_context}    let object = if state == 0 {{ None }} else {{\n        let Some(object) = served.{}.get(state) else {{ return 0 }};\n        Some(object)\n    }};\n    context.{pointer}(object.as_deref().map(Shield::get));\n    1\n",
            field_of(kind)
        ),
        Served::BindSlots(kind, _) => format!(
            "{find_screen}{find_context}    let Some(keys) = slots.keys.get(..usize::try_from(slots.count).unwrap_or(usize::MAX)) else {{ return 0 }};\n    let mut objects = Vec::with_capacity(keys.len());\n    for &key in keys {{\n        if key == 0 {{\n            objects.push(None);\n        }} else {{\n            let Some(object) = served.{}.get(key) else {{ return 0 }};\n            objects.push(Some(object));\n        }}\n    }}\n    let lent: Vec<_> = objects.iter().map(|object| object.as_deref().map(Shield::get)).collect();\n    context.{pointer}(values::MesaShaderStage(shader), start_slot, &lent);\n    1\n",
            field_of(kind)
        ),
        Served::Delete(kind) => format!("{find_screen}{find_context}    let Some(object) = served.{}.take(state) else {{ return 0 }};\n    context.{pointer}(object.into_inner());\n    1\n", field_of(kind)),
        Served::Set(taken) => format!("{find_screen}{find_context}    let held = Held::<G>::new();\n{}    context.{pointer}(&owned);\n    1\n", owned_one(refusing(taken))),
        Served::SetValue(taken) => format!("{find_screen}{find_context}    let held = Held::<G>::new();\n{}    context.{pointer}(owned);\n    1\n", owned_one(refusing(taken))),
        Served::SetNumber(_, rust, parameter) => format!("{find_screen}{find_context}    context.{pointer}({parameter}{});\n    1\n", if rust == "bool" { " != 0" } else { "" }),
        Served::SetSlots(taken, _, _) => format!(
            "{find_screen}{find_context}    let held = Held::<G>::new();\n    let Some(elements) = list.elements.get(..usize::try_from(list.count).unwrap_or(usize::MAX)) else {{ return 0 }};\n{}    context.{pointer}(start_slot, &owned);\n    1\n",
            owned_list(refusing(taken))
        ),
        Served::ScreenBytes => format!("{find_screen}    Bytes::of(&served.screen.{pointer}())\n"),
        Served::FormatSupported => format!(
            "{find_screen}    u8::from(served.screen.{pointer}(values::Format(format), values::TextureTarget(target), sample_count, storage_sample_count, bindings))\n"
        ),
        Served::ContextAnswer(_, _, _, None) => format!("{find_screen}{find_context}    context.{pointer}()\n"),
        Served::ContextAnswer(_, _, failed, Some((ty, failure))) => {
            // (Every other value Mesa declares answered as it is; the failure's own constant is answered as itself
            // either way, so it is not listed.)
            let listed: Vec<String> = declared(ty).into_iter().filter(|value| value != failure).map(|value| format!("values::{ty}::{value}")).collect();
            format!("{find_screen}{find_context}    let answer = context.{pointer}();\n    if [{}].contains(&answer) {{ answer.0 }} else {{ {failed} }}\n", listed.join(", "))
        }
        // (The object made is held by the glue's one handle, which the implementation's own handles share.)
        Served::ScreenMake(kind, taken) => format!(
            "{find_screen}    let held = Held::<G>::new();\n{}    served.screen.{pointer}(&owned).map_or(0, |made| served.{}.insert(Arc::new(made)))\n",
            owned_one(refusing(taken)),
            field_of(kind)
        ),
        // (The glue's handle is let go whoever else holds one: the object ends with the last, its drop under the shield's
        // guard. C frees its own part when the key was held.)
        Served::Release(kind, _) => format!("{find_screen}    u8::from(served.{}.remove(object).is_some())\n", field_of(kind)),
    };
    // (An entry that returns nothing refuses by returning, and ends with the call; one that answers refuses with its
    // failure.)
    let failed = failed(how, ret);
    let body = if ret.is_empty() { body.replace("{ return 0 }", "{ return }").strip_suffix("    1\n").map(str::to_string).unwrap_or(body) } else { body.replace("{ return 0 }", &format!("{{ return {failed} }}")) };
    // (The whole entry under `guarded`: a panic of the implementation answers as a refusal and never reaches C. An entry
    // that takes a key out guards the implementation's call alone, since it answers that it took the key whatever the
    // call does; nothing else in it can panic: the values it ends are each dropped under a guard of their own.)
    let body = match how {
        Served::ScreenDestroy | Served::ContextDestroy | Served::Release(..) => body,
        _ => format!("    registry::guarded({failed}, || {{\n{}    }})\n", body.lines().map(|line| format!("    {line}\n")).collect::<String>()),
    };
    format!("/// Mesa's `{structure}.{pointer}`, from its trampoline in serve.c.\nextern \"C\" fn {name}<G: Servable>({key_params}{params}){} {{\n{body}}}\n", returning(ret))
}

/// The C trampoline of one pointer.
fn c_trampoline(structure: &str, pointer: &str, how: Served) -> String {
    let name = entry_name(structure, pointer);
    match how {
        Served::ContextCreate => format!(
            "static struct pipe_context *wc_{name}(struct pipe_screen *screen, void *priv, unsigned flags)\n{{\n    struct wc_screen *s = (struct wc_screen *)screen;\n    /* C's context first: once the implementation has made one, nothing can fail before C holds it. */\n    struct wc_context *c = wc_calloc(1, sizeof *c);\n    if (!c)\n        return NULL;\n    const uintptr_t key = s->table->context_create(s->key, 0, (uintptr_t)priv, flags);\n    if (!key) {{\n        free(c);\n        return NULL;\n    }}\n    c->key = key;\n    c->screen = s;\n    c->base.screen = screen;\n    c->base.priv = priv;\n    wc_context_pointers(&c->base);\n    wc_hold(s, &c->link, c);\n    return &c->base;\n}}\n"
        ),
        Served::ScreenDestroy => format!("static void wc_{name}(struct pipe_screen *screen)\n{{\n    struct wc_screen *s = (struct wc_screen *)screen;\n    /* The table is Rust's and ends with the screen: nothing of it is read after the call. */\n    if (s->table->screen_destroy(s->key, 0)) {{\n        wc_let_go_all(s);\n        free(s);\n    }}\n}}\n"),
        Served::ContextDestroy => format!("static void wc_{name}(struct pipe_context *pipe)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (c->screen->table->context_destroy(c->screen->key, c->key))\n        wc_let_go(c->screen, &c->link);\n}}\n"),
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
        Served::Set(structure) => format!(
            "static void wc_{name}(struct pipe_context *pipe, const struct {structure} *state)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (!state)\n        return;\n    struct {flat} flat;\n    {flat}_from(state, &flat);\n    c->screen->table->{name}(c->screen->key, c->key, flat);\n}}\n",
            flat = c_flat(structure)
        ),
        Served::SetValue(structure) => format!(
            "static void wc_{name}(struct pipe_context *pipe, const struct {structure} state)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    struct {flat} flat;\n    {flat}_from(&state, &flat);\n    c->screen->table->{name}(c->screen->key, c->key, flat);\n}}\n",
            flat = c_flat(structure)
        ),
        Served::ScreenBytes => {
            let at = SLICE.iter().filter(|(_, _, how)| matches!(how, Served::ScreenBytes)).position(|(structure, pointer, _)| entry_name(structure, pointer) == name).unwrap_or_default();
            format!("static const char *wc_{name}(struct pipe_screen *screen)\n{{\n    return ((struct wc_screen *)screen)->names[{at}];\n}}\n")
        }
        Served::FormatSupported => format!(
            "static bool wc_{name}(struct pipe_screen *screen, enum pipe_format format, enum pipe_texture_target target, unsigned sample_count, unsigned storage_sample_count, unsigned bindings)\n{{\n    struct wc_screen *s = (struct wc_screen *)screen;\n    return s->table->{name}(s->key, 0, (uint32_t)format, (uint32_t)target, sample_count, storage_sample_count, bindings) != 0;\n}}\n"
        ),
        Served::ContextAnswer(c, ..) => format!("static {c} wc_{name}(struct pipe_context *pipe)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    return ({c})c->screen->table->{name}(c->screen->key, c->key);\n}}\n"),
        Served::SetNumber(c, rust, parameter) => format!(
            "static void wc_{name}(struct pipe_context *pipe, {c} {parameter})\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    c->screen->table->{name}(c->screen->key, c->key, ({fixed}){parameter});\n}}\n",
            fixed = c_fixed(rust)
        ),
        // (Mesa reads its object back as the template made it, with its own count at one reference (the caller's), this
        // screen, and no next plane or client heap: the trait carries neither, st_texture.c:106.)
        Served::ScreenMake(kind, structure) => format!(
            "static struct {structure} *wc_{name}(struct pipe_screen *screen, const struct {structure} *templat)\n{{\n    struct wc_screen *s = (struct wc_screen *)screen;\n    if (!templat)\n        return NULL;\n    /* C's object first: once the implementation has made one, nothing can fail before C holds it. */\n    struct {counted} *made = wc_calloc(1, sizeof *made);\n    if (!made)\n        return NULL;\n    struct {flat} flat;\n    {flat}_from(templat, &flat);\n    const uintptr_t key = s->table->{name}(s->key, 0, flat);\n    if (!key) {{\n        free(made);\n        return NULL;\n    }}\n    made->base = *templat;\n    made->base.reference.count = 1;\n    made->base.screen = screen;\n    made->base.next = NULL;\n    made->base.clientptr_heap = NULL;\n    made->key = key;\n    wc_hold(s, &made->link, made);\n    return &made->base;\n}}\n",
            counted = c_counted(kind),
            flat = c_flat(structure)
        ),
        Served::Release(kind, structure) => format!(
            "static void wc_{name}(struct pipe_screen *screen, struct {structure} *object)\n{{\n    struct wc_screen *s = (struct wc_screen *)screen;\n    if (!object)\n        return;\n    struct {counted} *held = (struct {counted} *)object;\n    if (s->table->{name}(s->key, 0, held->key))\n        wc_let_go(s, &held->link);\n}}\n",
            counted = c_counted(kind)
        ),
        // (The slots past the bound are refused as the count past it: start_slot + count at most the bound.)
        Served::SetSlots(structure, bound, list) => format!(
            "static void wc_{name}(struct pipe_context *pipe, unsigned start_slot, unsigned count, const struct {structure} *states)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (count > {bound} || start_slot > {bound} - count || (count && !states))\n        return;\n    struct wc_{list}_list list;\n    memset(&list, 0, sizeof list);\n    list.count = count;\n    for (unsigned i = 0; i < count; i++)\n        {flat}_from(&states[i], &list.elements[i]);\n    c->screen->table->{name}(c->screen->key, c->key, start_slot, list);\n}}\n",
            flat = c_flat(structure)
        ),
    }
}

/// serve.c's allocations, each through `wc_calloc`, which a test can ask to refuse as if the system had no memory
/// (`wc_gallium_refuse_allocation`, the hostile caller's): each allocation refused must leave nothing behind and give Mesa none.
const ALLOCATION_C: &str = "/* The allocation a test asked refused (wc_gallium_refuse_allocation), counted down to it on this thread; negative for none.\n * Every allocation of serve.c goes through wc_calloc. */\nstatic _Thread_local int64_t wc_refused_allocation = -1;\n\nvoid wc_gallium_refuse_allocation(int64_t count);\n\n/* Asks for serve.c's allocation `count` from now on this thread (0: the next) to be refused and the others made; a\n * negative count refuses none. */\nvoid wc_gallium_refuse_allocation(int64_t count)\n{\n    wc_refused_allocation = count;\n}\n\nstatic void *wc_calloc(size_t count, size_t size)\n{\n    if (wc_refused_allocation >= 0 && wc_refused_allocation-- == 0)\n        return NULL;\n    return calloc(count, size);\n}\n";

/// serve.c's list of what a screen holds of C's: each context and resource made is put in it, taken out and freed when
/// let go of, and those Mesa left behind are freed at the screen's end (after Rust has ended their objects).
const HELD_C: &str = "static void wc_held_lock(struct wc_screen *s)\n{\n    while (atomic_flag_test_and_set_explicit(&s->held_lock, memory_order_acquire))\n        ;\n}\n\nstatic void wc_held_unlock(struct wc_screen *s)\n{\n    atomic_flag_clear_explicit(&s->held_lock, memory_order_release);\n}\n\n/* Puts `link`, of the allocation `whole`, in the screen's list. */\nstatic void wc_hold(struct wc_screen *s, struct wc_link *link, void *whole)\n{\n    link->whole = whole;\n    wc_held_lock(s);\n    link->prev = &s->held;\n    link->next = s->held.next;\n    s->held.next->prev = link;\n    s->held.next = link;\n    wc_held_unlock(s);\n}\n\n/* Takes `link` out of the screen's list and frees its allocation. */\nstatic void wc_let_go(struct wc_screen *s, struct wc_link *link)\n{\n    wc_held_lock(s);\n    link->prev->next = link->next;\n    link->next->prev = link->prev;\n    wc_held_unlock(s);\n    free(link->whole);\n}\n\n/* How many objects of C's the screen at `address` holds (for the tests: one let go of is held no longer). */\nsize_t wc_gallium_held(uintptr_t address);\n\nsize_t wc_gallium_held(uintptr_t address)\n{\n    struct wc_screen *s = (struct wc_screen *)address;\n    size_t count = 0;\n    wc_held_lock(s);\n    for (const struct wc_link *link = s->held.next; link != &s->held; link = link->next)\n        count++;\n    wc_held_unlock(s);\n    return count;\n}\n\n/* Frees everything the screen still holds (what Mesa left behind), at its end. */\nstatic void wc_let_go_all(struct wc_screen *s)\n{\n    while (s->held.next != &s->held)\n        wc_let_go(s, s->held.next);\n}\n";

/// The table's entries for the screen's capabilities (G5): Rust's, then C's.
const CAPS_TABLE_RUST: &str = "    /// `pipe_screen.shader_caps`, by stage.\n    shader_caps: extern \"C\" fn(usize, usize, i32) -> FlatShaderCaps,\n    /// `pipe_screen.caps`, with the two values Mesa computes from the stages' capabilities.\n    caps: extern \"C\" fn(usize, usize, u32, u8) -> FlatCaps,\n    /// `pipe_screen.compute_caps`.\n    compute_caps: extern \"C\" fn(usize, usize) -> FlatComputeCaps,\n";
const CAPS_TABLE_C: &str = "    struct wc_flat_pipe_shader_caps (*shader_caps)(uintptr_t screen, uintptr_t context, int32_t stage);\n    struct wc_flat_pipe_caps (*caps)(uintptr_t screen, uintptr_t context, uint32_t constant_buffer0_size, uint8_t hardware_select);\n    struct wc_flat_pipe_compute_caps (*compute_caps)(uintptr_t screen, uintptr_t context);\n";

/// The Rust entries of the screen's capabilities: each starts from Mesa's defaults (the trait's `Default`, which the
/// direct crate's test compares with what u_init_pipe_screen_caps writes) and hands them to the implementation.
const CAPS_RUST: &str = "/// Mesa's `pipe_screen.shader_caps[stage]`, asked once by serve.c while it makes the screen: zero (Mesa sets no default)\n/// as the implementation changes it; zero where the implementation panics.\nextern \"C\" fn shader_caps<G: Servable>(screen: usize, _context: usize, stage: i32) -> FlatShaderCaps {\n    registry::guarded(FlatShaderCaps::of(&wcontainers_gallium::ShaderCaps::default()), || {\n        let mut caps = wcontainers_gallium::ShaderCaps::default();\n        if let Some(served) = registry::screen::<Served<G>>(screen) {\n            served.screen.shader_caps(values::MesaShaderStage(stage), &mut caps);\n        }\n        FlatShaderCaps::of(&caps)\n    })\n}\n\n/// Mesa's `pipe_screen.caps`, asked once by serve.c after the stages': Mesa's defaults (u_init_pipe_screen_caps's), with\n/// the two it computes from the stages' capabilities (the fragment stage's first constant buffer's size; the\n/// geometry stage's indirect addressing and storage buffers, for selection by a hardware geometry program), as the\n/// implementation changes them; those defaults where it panics. Mesa's MESA_HW_ACCEL_SELECT is not read: selection is\n/// as Mesa's default.\nextern \"C\" fn caps<G: Servable>(screen: usize, _context: usize, constant_buffer0_size: u32, hardware_select: u8) -> FlatCaps {\n    let defaults = || wcontainers_gallium::Caps { max_constant_buffer_size: constant_buffer0_size, hardware_gl_select: hardware_select != 0, ..wcontainers_gallium::Caps::default() };\n    registry::guarded(FlatCaps::of(&defaults()), || {\n        let mut caps = defaults();\n        if let Some(served) = registry::screen::<Served<G>>(screen) {\n            served.screen.caps(&mut caps);\n        }\n        FlatCaps::of(&caps)\n    })\n}\n\n/// Mesa's `pipe_screen.compute_caps`, asked once by serve.c.\n///\n/// Zero (Mesa sets no default) as the implementation changes it; zero where the implementation panics.\nextern \"C\" fn compute_caps<G: Servable>(screen: usize, _context: usize) -> FlatComputeCaps {\n    registry::guarded(FlatComputeCaps::of(&wcontainers_gallium::ComputeCaps::default()), || {\n        let mut caps = wcontainers_gallium::ComputeCaps::default();\n        if let Some(served) = registry::screen::<Served<G>>(screen) {\n            served.screen.compute_caps(&mut caps);\n        }\n        FlatComputeCaps::of(&caps)\n    })\n}\n\n";

/// serve.c's part of making the screen: the capabilities written into Mesa's screen (its const fields, which a driver
/// fills once), each stage's first, as u_init_pipe_screen_caps reads them.
const CAPS_C: &str = "    for (int32_t stage = 0; stage < MESA_SHADER_MESH_STAGES; stage++) {\n        const struct wc_flat_pipe_shader_caps flat = table->shader_caps(key, 0, stage);\n        wc_flat_pipe_shader_caps_to(&flat, (struct pipe_shader_caps *)&screen->shader_caps[stage]);\n    }\n    const struct pipe_shader_caps *geometry = &screen->shader_caps[MESA_SHADER_GEOMETRY];\n    const struct wc_flat_pipe_caps caps = table->caps(key, 0, screen->shader_caps[MESA_SHADER_FRAGMENT].max_const_buffer0_size, geometry->indirect_temp_addr && geometry->max_shader_buffers);\n    wc_flat_pipe_caps_to(&caps, (struct pipe_caps *)&screen->caps);\n    const struct wc_flat_pipe_compute_caps compute = table->compute_caps(key, 0);\n    wc_flat_pipe_compute_caps_to(&compute, (struct pipe_compute_caps *)&screen->compute_caps);\n";

/// serve.rs's own tests, calling the entries directly: a destroy of a key not held (which serve.c's trampolines pass only after a destroy of the same
/// object, or one racing it) answers that nothing was live, so C frees nothing; the capabilities of an implementation
/// whose calls panic are Mesa's defaults; a served screen ends what Mesa left behind in Mesa's order.
const UNIT_TESTS: &str = "\n#[cfg(test)]\nmod tests {\n    use std::sync::Arc;\n\n    use wcontainers_gallium_recording::{Drops, Recording, RecordingContext};\n\n    use super::{Served, caps, compute_caps, context_destroy, get_device_reset_status, get_device_vendor, get_name, get_timestamp, get_vendor, is_format_supported, resource_create, resource_destroy, screen_destroy, shader_caps};\n    use crate::flat::{FlatCaps, FlatComputeCaps, FlatShaderCaps};\n    use crate::registry;\n\n    /// A key no call handed out.\n    const NEVER_HANDED_OUT: usize = usize::MAX;\n\n    /// The bytes C keeps of a name.\n    ///\n    /// All of a short one (a zero byte in it too), at most BYTES of a long one; zero after them.\n    #[test]\n    fn bytes_kept_within_their_room() {\n        let mut short = [0; super::BYTES];\n        short[..6].copy_from_slice(b\"na\\0me!\");\n        assert_eq!(super::Bytes::of(b\"na\\0me!\").bytes, short);\n        assert_eq!(super::Bytes::of(&[b'x'; super::BYTES + 1]).bytes, [b'x'; super::BYTES]);\n        assert_eq!(super::Bytes::of(&[]).bytes, [0; super::BYTES]);\n    }\n\n    /// A destroy of a key not held answers 0 (nothing live; C frees nothing) and reaches no implementation.\n    ///\n    /// A context's on a screen being served, a screen's; the screen's own destroy then answers 1 and reaches its\n    /// implementation once.\n    #[test]\n    fn a_destroy_of_a_key_not_held_answers_nothing_live() {\n        let recording = Recording::new();\n        let log = Arc::clone(&recording.log);\n        let key = registry::keep_screen(Arc::new(Served::new(recording)));\n        assert_eq!(context_destroy::<Recording>(key, NEVER_HANDED_OUT), 0, \"a context's destroy of a key not held\");\n        assert_eq!(screen_destroy::<Recording>(NEVER_HANDED_OUT, 0), 0, \"a screen's destroy of a key not held\");\n        assert_eq!(screen_destroy::<Recording>(key, 0), 1, \"the screen's own destroy\");\n        assert_eq!(log.calls(), [\"destroy\"], \"the implementation received the screen's destroy alone\");\n        assert_eq!(log.alive(), 0, \"the screen died with its destroy\");\n    }\n\n    /// An implementation whose every capability call panics leaves Mesa's defaults.\n    ///\n    /// Each stage's and the compute capabilities zero (Mesa sets none), the screen's the trait's defaults\n    /// (u_init_pipe_screen_caps's, which `caps_are_mesas_defaults` holds them to) with the two Mesa computes from\n    /// the stages' as serve.c passed them.\n    #[test]\n    fn capabilities_of_a_panicking_implementation_are_mesas_defaults() {\n        let recording = Recording::panicking(0, usize::MAX, Drops::Quiet);\n        let log = Arc::clone(&recording.log);\n        let key = registry::keep_screen(Arc::new(Served::new(recording)));\n        let zero_stage = FlatShaderCaps::of(&wcontainers_gallium::ShaderCaps::default());\n        assert_eq!(format!(\"{:?}\", shader_caps::<Recording>(key, 0, 1)), format!(\"{zero_stage:?}\"), \"a stage's capabilities\");\n        let defaults = FlatCaps::of(&wcontainers_gallium::Caps { max_constant_buffer_size: 4096, hardware_gl_select: true, ..wcontainers_gallium::Caps::default() });\n        assert_eq!(format!(\"{:?}\", caps::<Recording>(key, 0, 4096, 1)), format!(\"{defaults:?}\"), \"the screen's capabilities\");\n        let zero_compute = FlatComputeCaps::of(&wcontainers_gallium::ComputeCaps::default());\n        assert_eq!(format!(\"{:?}\", compute_caps::<Recording>(key, 0)), format!(\"{zero_compute:?}\"), \"the compute capabilities\");\n        assert_eq!(log.calls().len(), 3, \"each capability call reached the implementation (and panicked)\");\n        assert_eq!(screen_destroy::<Recording>(key, 0), 1, \"the screen's own destroy\");\n    }\n\n    /// A reader given a key not held answers its failure and reaches no implementation.\n    ///\n    /// The names of a screen not served are empty, a format of one unsupported; a context not held has timestamp 0 and a\n    /// reset of unknown cause.\n    #[test]\n    fn readers_of_keys_not_held_answer_their_failures() {\n        let recording = Recording::new();\n        let log = Arc::clone(&recording.log);\n        let key = registry::keep_screen(Arc::new(Served::new(recording)));\n        for (which, named) in [get_name::<Recording>, get_vendor::<Recording>, get_device_vendor::<Recording>].into_iter().enumerate() {\n            assert_eq!(named(NEVER_HANDED_OUT, 0).bytes, [0; super::BYTES], \"name {which} of a screen not served\");\n        }\n        assert_eq!(is_format_supported::<Recording>(NEVER_HANDED_OUT, 0, 1, 2, 3, 4, 5), 0, \"a format of a screen not served\");\n        assert_eq!(get_timestamp::<Recording>(key, NEVER_HANDED_OUT), 0, \"the timestamp of a context not held\");\n        assert_eq!(get_device_reset_status::<Recording>(key, NEVER_HANDED_OUT), wcontainers_gallium::values::ResetStatus::PIPE_UNKNOWN_CONTEXT_RESET.0, \"the reset status of a context not held\");\n        assert_eq!(get_timestamp::<Recording>(NEVER_HANDED_OUT, NEVER_HANDED_OUT), 0, \"the timestamp on a screen not served\");\n        assert_eq!(get_device_reset_status::<Recording>(NEVER_HANDED_OUT, NEVER_HANDED_OUT), wcontainers_gallium::values::ResetStatus::PIPE_UNKNOWN_CONTEXT_RESET.0, \"the reset status on a screen not served\");\n        assert!(log.calls().is_empty(), \"no implementation reached: {:?}\", log.calls());\n        assert_eq!(screen_destroy::<Recording>(key, 0), 1, \"the screen's own destroy\");\n    }\n\n    /// A resource is let go of once, and a resource of a key not held, or not made, reaches no implementation.\n    ///\n    /// A resource let go of by a key not held answers 0 (nothing live; C frees nothing), and one asked of a screen not\n    /// served, or from a template with a bit-field past its width (as C cannot pass it), is none (0). A resource made is\n    /// let go of once: its key answers 1, then 0, and the resource ends with the glue's handle.\n    #[test]\n    fn resources_let_go_once() {\n        let recording = Recording::new();\n        let log = Arc::clone(&recording.log);\n        let key = registry::keep_screen(Arc::new(Served::new(recording)));\n        assert_eq!(resource_destroy::<Recording>(key, 0, NEVER_HANDED_OUT), 0, \"a resource of a key not held\");\n        assert_eq!(resource_destroy::<Recording>(NEVER_HANDED_OUT, 0, NEVER_HANDED_OUT), 0, \"a resource on a screen not served\");\n        let template = crate::flat::FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 };\n        assert_eq!(resource_create::<Recording>(NEVER_HANDED_OUT, 0, template), 0, \"a resource asked of a screen not served\");\n        let past = [crate::flat::FlatResourceTemplate { format: 1 << 16, ..template }, crate::flat::FlatResourceTemplate { target: 1 << 8, ..template }, crate::flat::FlatResourceTemplate { compression_rate: 1 << 4, ..template }, crate::flat::FlatResourceTemplate { usage: 1 << 4, ..template }];\n        for (which, refused) in past.into_iter().enumerate() {\n            assert_eq!(resource_create::<Recording>(key, 0, refused), 0, \"template {which}: a bit-field past its width (format 16 bits, target 8, compression_rate 4, usage 4)\");\n        }\n        assert!(log.calls().is_empty(), \"no implementation reached: {:?}\", log.calls());\n        let made = resource_create::<Recording>(key, 0, template);\n        let expected = wcontainers_gallium::ResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: wcontainers_gallium::values::Format(0), target: wcontainers_gallium::values::TextureTarget(0), last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: wcontainers_gallium::values::ResourceUsage(0), bind: 0, flags: 0 };\n        assert_eq!(log.calls(), [format!(\"resource_create templat {expected:?}\")], \"the template as given\");\n        assert_eq!(log.alive(), 2, \"the screen and the resource live\");\n        assert_eq!(resource_destroy::<Recording>(key, 0, made), 1, \"the resource let go\");\n        assert_eq!(log.deaths(), [\"Resource\"], \"the resource ended with the glue's handle\");\n        assert_eq!(resource_destroy::<Recording>(key, 0, made), 0, \"the resource let go again\");\n        assert_eq!(screen_destroy::<Recording>(key, 0), 1, \"the screen's own destroy\");\n    }\n\n    /// What Mesa left behind ends with the screen served as Mesa ends it.\n    ///\n    /// Each state (in the order `Served` declares their maps), then the contexts, then the resources they may use,\n    /// then the screen.\n    #[test]\n    fn a_served_screen_ends_its_states_then_its_contexts_then_itself() {\n        let recording = Recording::new();\n        let log = Arc::clone(&recording.log);\n        let served = Served::new(recording);\n        served.contexts.insert(RecordingContext::new(&log));\n        served.vertex_elements.insert(log.made(\"VertexElements\"));\n        served.sampler.insert(log.made(\"Sampler\"));\n        served.rasterizer.insert(log.made(\"Rasterizer\"));\n        served.depth_stencil_alpha.insert(log.made(\"DepthStencilAlpha\"));\n        served.blend.insert(log.made(\"Blend\"));\n        served.resources.insert(Arc::new(log.made(\"Resource\")));\n        drop(served);\n        assert_eq!(log.deaths(), [\"Blend\", \"DepthStencilAlpha\", \"Rasterizer\", \"Sampler\", \"VertexElements\", \"context\", \"Resource\", \"screen\"]);\n        assert_eq!(log.alive(), 0, \"everything of the screen died\");\n    }\n}\n";

pub fn generate(header: &Header, values: &crate::gallium_values::Values) -> Result<(String, String, String), String> {
    let declared = |ty: &str| values.enumerations.iter().find(|enumeration| enumeration.rust == ty).map(|enumeration| enumeration.values.iter().map(|(name, _)| name.clone()).collect()).unwrap_or_default();
    let bound = |name: &str| header.known_numbers.get(name).copied().ok_or_else(|| format!("no value for {name}"));
    // That each pointer of the slice is planned and the implementation's is a fact of the two tables: a test holds it.
    let samplers = bound("PIPE_MAX_SAMPLERS")?;
    let attributes = bound("PIPE_MAX_ATTRIBS")?;
    // The bounded lists of the setters at slots: Rust's mirrors and C's structures.
    let mut lists_rust = String::new();
    let mut lists_c = String::new();
    for (_, pointer, how) in SLICE {
        if let Served::SetSlots(structure, bound_name, list) = how {
            let most = bound(bound_name)?;
            let _ = writeln!(lists_rust, "/// A bounded list of `{structure}` for `{pointer}`, as serve.c's `struct wc_{list}_list`: `count` of them, at most\n/// {most} ({bound_name}).\n#[repr(C)]\n#[derive(Clone, Copy, Debug)]\npub struct {} {{\n    /// How many are given.\n    pub count: u32,\n    /// The structures.\n    pub elements: [{}; {most}],\n}}\n", list_type(list), rust_flat(structure));
            let _ = writeln!(lists_c, "struct wc_{list}_list {{\n    uint32_t count;\n    struct {} elements[{bound_name}];\n}};\n", c_flat(structure));
        }
    }
    // Rust.
    let mut rust = String::new();
    let mut table = String::new();
    let mut filled = String::new();
    for (structure, pointer, how) in SLICE {
        let name = entry_name(structure, pointer);
        let (_, _, params, ret) = entry_types(*how);
        let params = if params.is_empty() { String::new() } else { format!(", {}", params.split(", ").map(|param| param.split(": ").nth(1).unwrap_or_default()).collect::<Vec<_>>().join(", ")) };
        let _ = writeln!(table, "    /// `{structure}.{pointer}`.\n    {name}: extern \"C\" fn(usize, usize{params}){},", returning(ret));
        let _ = writeln!(filled, "            {name}: {name}::<G>,");
        rust.push_str(&rust_function(structure, pointer, *how, &|taken| crate::gallium_glue::refuses(taken, header), &declared));
        rust.push('\n');
    }
    // The screen's capabilities (G5), asked once while serve.c makes the screen.
    table.push_str(CAPS_TABLE_RUST);
    filled.push_str("            shader_caps: shader_caps::<G>,\n            caps: caps::<G>,\n            compute_caps: compute_caps::<G>,\n");
    rust.push_str(CAPS_RUST);
    let kinds_bound: Vec<String> = HELD.iter().map(|(kind, _)| *kind).chain(COUNTED_HELD.iter().map(|(kind, _, _)| *kind)).map(|kind| format!("{kind}: Send + Sync")).collect();
    let counted_maps: String = COUNTED_HELD.iter().map(|(kind, field, _)| format!("    /// The glue's handle of each {kind} Mesa holds (one for all of Mesa's references), by key.\n    pub {field}: Map<Arc<G::{kind}>>,\n")).collect();
    let new_counted: String = COUNTED_HELD.iter().map(|(_, field, _)| format!("            {field}: Map::default(),\n")).collect();
    let maps: String = HELD.iter().skip(1).map(|(kind, field)| format!("    /// Each {kind} Mesa holds, by key.\n    pub {field}: Map<G::{kind}>,\n")).collect();
    let new_maps: String = HELD.iter().skip(1).map(|(_, field)| format!("            {field}: Map::default(),\n")).collect();
    let header_rust = "// Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit.\n";
    let rust_file = format!(
        "{header_rust}//! The serving glue's first slice: the screen's and the context's life, the five states, the setters of plain values and of numbers, the\n//! screen's names, the readers of plain answers, and the resources made and let go. Each entry of\n//! `Table` is called by its trampoline in serve.c with keys and flat copies by value; it finds the screen and the objects by key,\n//! refuses a key not held, and calls the implementation with no lock held. Rust follows no pointer of Mesa's.\n//! Every entry runs under `registry::guarded` (a destroy, which answers that it took its key out, guards the\n//! implementation's call alone), and every value of the implementation is dropped under a guard: a panic of the\n//! implementation is answered as a refusal and never reaches C.\n\nuse std::sync::Arc;\n\nuse wcontainers_gallium::{{Gallium, GalliumContext, values}};\n\nuse crate::flat::*;\nuse crate::held::Held;\nuse crate::registry::{{self, Map, Shield}};\n\n/// An implementation the glue can serve: its objects may be used from Mesa's threads.\npub trait Servable: Gallium<{}> + Send + Sync + 'static {{}}\n\nimpl<G: Gallium<{}> + Send + Sync + 'static> Servable for G {{}}\n\n/// A bounded list of keys (states at slots), as serve.c's `struct wc_keys`: `count` of them, at most {samplers}.\n#[repr(C)]\n#[derive(Clone, Copy, Debug)]\npub struct KeysList {{\n    /// How many keys are given.\n    pub count: u32,\n    /// The keys (zero names none).\n    pub keys: [usize; {samplers}],\n}}\n\n/// A bounded list of vertex elements, as serve.c's `struct wc_vertex_elements`: `count` of them, at most {attributes}.\n#[repr(C)]\n#[derive(Clone, Copy, Debug)]\npub struct VertexElementsList {{\n    /// How many elements are given.\n    pub count: u32,\n    /// The elements.\n    pub elements: [{}; {attributes}],\n}}\n\n/// The most bytes of a name the glue gives Mesa (serve.c's WC_BYTES).\n///\n/// Mesa's own drivers keep their names in buffers of fixed size too.\npub const BYTES: usize = 256;\n\n/// Bytes the implementation gives Mesa (a name), as serve.c's `struct wc_bytes`.\n///\n/// C keeps all BYTES and reads them as text, which ends at the first zero byte.\n#[repr(C)]\n#[derive(Clone, Copy, Debug)]\npub struct Bytes {{\n    /// The bytes, zero after those given.\n    pub bytes: [u8; BYTES],\n}}\n\nimpl Bytes {{\n    /// The first BYTES of `given`, zero after them.\n    pub fn of(given: &[u8]) -> Bytes {{\n        let mut bytes = [0; BYTES];\n        for (to, from) in bytes.iter_mut().zip(given) {{\n            *to = *from;\n        }}\n        Bytes {{ bytes }}\n    }}\n}}\n\n{lists_rust}/// The Rust functions serve.c's trampolines call, as serve.c's `struct wc_table` (the same order).\n#[repr(C)]\npub struct Table {{\n{table}}}\n\n/// A screen being served.\n///\n/// The objects Mesa holds by key, the implementation, and the table its trampolines call. Its fields drop in this\n/// order (Rust drops them as declared): what Mesa left behind ends as Mesa ends it, each state before the contexts,\n/// the contexts before the objects they may use, and those before the screen that made them.\npub struct Served<G: Servable> {{\n{maps}    /// Each context Mesa holds, by key.\n    pub contexts: Map<G::Context>,\n{counted_maps}    /// The implementation (dropped under a guard).\n    pub screen: Shield<G>,\n    /// The table serve.c's trampolines call; it lives as long as the screen is served.\n    pub table: Table,\n}}\n\nimpl<G: Servable> Served<G> {{\n    /// A screen of the implementation, with nothing held yet.\n    pub fn new(screen: G) -> Served<G> {{\n        Served {{\n{new_maps}            contexts: Map::default(),\n{new_counted}            screen: Shield::new(screen),\n            table: Table {{\n{filled}            }},\n        }}\n    }}\n}}\n\n#[cfg(mesa)]\n#[expect(unsafe_code, reason = \"serve.c defines wc_screen_create as declared here\")]\nunsafe extern \"C\" {{\n    fn wc_screen_create(key: usize, table: *const Table) -> usize;\n}}\n\n/// Serves an implementation: the address of the `struct pipe_screen` Mesa calls (a number Rust never follows), or None\n/// where C could not allocate it.\n#[cfg(mesa)]\npub fn serve<G: Servable>(screen: G) -> Option<usize> {{\n    let served = Arc::new(Served::new(screen));\n    let key = registry::keep_screen(Arc::clone(&served));\n    #[expect(unsafe_code, reason = \"serve.c: wc_screen_create takes the screen's key and a pointer to its table, which lives as long as the screen is served (the Arc kept in the registry until the screen's destroy), reads only the table's address and allocates the C screen\")]\n    // SAFETY: our own C function, given a number and a pointer to our own table, kept alive by the registry.\n    let address = unsafe {{ wc_screen_create(key, &raw const served.table) }};\n    if address == 0 {{\n        let _ = registry::take_screen::<Served<G>>(key);\n        return None;\n    }}\n    Some(address)\n}}\n\n{rust}",
        kinds_bound.join(", "),
        kinds_bound.join(", "),
        rust_flat("pipe_vertex_element"),
    ) + UNIT_TESTS;
    // C.
    let mut c = String::new();
    let _ = writeln!(c, "/* Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit. */\n/* The serving glue's first slice: one trampoline per pointer, flattening what Mesa passes and calling Rust's table\n * by value; C frees what it allocated only when Rust answers that it was live. */\n#include <stdatomic.h>\n#include <stdint.h>\n#include <stdlib.h>\n#include <string.h>\n\n#include \"pipe/p_context.h\"\n#include \"pipe/p_defines.h\"\n#include \"pipe/p_screen.h\"\n#include \"pipe/p_state.h\"\n\n#include \"flat.h\"\n");
    let _ = writeln!(c, "/* The most bytes of a name kept (serve.rs BYTES), and the bytes Rust gives (serve.rs `Bytes`). */\n#define WC_BYTES 256\n\nstruct wc_bytes {{\n    uint8_t bytes[WC_BYTES];\n}};\n");
    let _ = writeln!(c, "{ALLOCATION_C}");
    let _ = writeln!(c, "/* One object of C's that a screen holds (a context, a resource): in the screen's list until let go of, and freed at the\n * screen's end if Mesa left it behind. `whole` is the allocation it is in. */\nstruct wc_link {{\n    struct wc_link *prev;\n    struct wc_link *next;\n    void *whole;\n}};\n");
    let counted: String = COUNTED_HELD.iter().map(|(kind, _, structure)| format!("/* Mesa's `{structure}` as serve.c makes it, and the key of the implementation's object. */\nstruct {} {{\n    struct {structure} base;\n    uintptr_t key;\n    struct wc_link link;\n}};\n\n", c_counted(kind))).collect();
    c.push_str(&counted);
    let _ = writeln!(c, "struct wc_keys {{\n    uint32_t count;\n    uintptr_t keys[PIPE_MAX_SAMPLERS];\n}};\n\nstruct wc_vertex_elements {{\n    uint32_t count;\n    struct {} elements[PIPE_MAX_ATTRIBS];\n}};\n", c_flat("pipe_vertex_element"));
    c.push_str(&lists_c);
    // The names the screen keeps, one array of them, each with room for its end (the screen is zeroed by calloc, so the
    // byte after a name copied is already its end), and their copies while serve.c makes the screen.
    let names: Vec<String> = SLICE.iter().filter(|(_, _, how)| matches!(how, Served::ScreenBytes)).map(|(structure, pointer, _)| entry_name(structure, pointer)).collect();
    let kept_fields = if names.is_empty() { String::new() } else { format!("    /* The names, in the table's order ({}). */\n    char names[{}][WC_BYTES + 1];\n", names.join(", "), names.len()) };
    let mut kept_asked = String::new();
    for (at, name) in names.iter().enumerate() {
        let _ = writeln!(kept_asked, "    wc_bytes_kept(table->{name}(key, 0), s->names[{at}]);");
    }
    let mut c_table = String::new();
    for (structure, pointer, how) in SLICE {
        let name = entry_name(structure, pointer);
        let (ret, params, _, _) = entry_types(*how);
        let params = if params.is_empty() { String::new() } else { format!(", {params}") };
        let _ = writeln!(c_table, "    {ret} (*{name})(uintptr_t screen, uintptr_t context{params});");
    }
    c_table.push_str(CAPS_TABLE_C);
    let _ = writeln!(c, "/* Rust's table (serve.rs `Table`, the same order). */\nstruct wc_table {{\n{c_table}}};\n\nstruct wc_screen {{\n    struct pipe_screen base;\n    uintptr_t key;\n    const struct wc_table *table;\n    /* What the screen holds of C's (its list's first and last), and the lock of that list alone, held while a link is\n     * put in or taken out, never while code of either side runs. */\n    struct wc_link held;\n    atomic_flag held_lock;\n{kept_fields}}};\n\nstruct wc_context {{\n    struct pipe_context base;\n    uintptr_t key;\n    struct wc_screen *screen;\n    struct wc_link link;\n}};\n\nstatic void wc_context_pointers(struct pipe_context *pipe);\nuintptr_t wc_screen_create(uintptr_t key, const struct wc_table *table);\nsize_t wc_table_size(void);\n\n/* Bytes Rust gave, copied into `kept` (WC_BYTES + 1 bytes, zero, so the text ends there at the latest). */\nstatic void wc_bytes_kept(const struct wc_bytes given, char *kept)\n{{\n    memcpy(kept, given.bytes, WC_BYTES);\n}}\n");
    let _ = writeln!(c, "{HELD_C}");
    let mut context_pointers = String::new();
    let mut screen_pointers = String::new();
    for (structure, pointer, how) in SLICE {
        c.push_str(&c_trampoline(structure, pointer, *how));
        c.push('\n');
        let line = format!("    pipe->{pointer} = wc_{};\n", entry_name(structure, pointer));
        if *structure == "pipe_screen" { screen_pointers.push_str(&line.replace("pipe->", "screen->")) } else { context_pointers.push_str(&line) }
    }
    let _ = writeln!(c, "static void wc_context_pointers(struct pipe_context *pipe)\n{{\n{context_pointers}}}\n\nuintptr_t wc_screen_create(uintptr_t key, const struct wc_table *table)\n{{\n    struct wc_screen *s = wc_calloc(1, sizeof *s);\n    if (!s)\n        return 0;\n    s->key = key;\n    s->table = table;\n    /* (The list's own prev is written as links come and go, and never read: zero.) */\n    s->held.next = &s->held;\n    atomic_flag_clear(&s->held_lock);\n    struct pipe_screen *screen = &s->base;\n{screen_pointers}{CAPS_C}{kept_asked}    return (uintptr_t)screen;\n}}\n\n/* The table's size, which the Rust side checks against its own. */\nsize_t wc_table_size(void)\n{{\n    return sizeof(struct wc_table);\n}}");
    Ok((rust_file, c, format!("GALLIUM SERVED: {} pointers of the slice (of {} planned)\n", SLICE.len(), PLAN.len())))
}

#[cfg(test)]
mod tests {
    use super::{SLICE, Served, rust_function};
    use crate::gallium::{PLAN, Role};

    /// An entry refuses a structure exactly where its owned value can be refused: answering 0 where the entry answers,
    /// returning where it answers nothing, one structure or a list of them; where none can be, it has no refusal.
    #[test]
    fn refused_only_where_a_structure_can_be() {
        let one = |how, refusing: bool| rust_function("pipe_context", "p", how, &|_| refusing, &|_| Vec::new());
        assert!(one(Served::Set("s"), true).contains("        let Some(owned) = state.owned(&held) else { return };\n        context.p(&owned);\n"));
        assert!(one(Served::Set("s"), false).contains("        let owned = state.owned(&held);\n        context.p(&owned);\n"));
        assert!(one(Served::SetValue("s"), false).contains("        let owned = state.owned(&held);\n        context.p(owned);\n"));
        assert!(one(Served::Make("Blend", "s"), true).contains("        let Some(owned) = state.owned(&held) else { return 0 };\n        context.p(&owned).map_or(0,"));
        assert!(one(Served::Make("Blend", "s"), false).contains("        let owned = state.owned(&held);\n        context.p(&owned).map_or(0,"));
        let listed = "elements.iter().map(|element| element.owned(&held))";
        assert!(one(Served::SetSlots("s", "B", "l"), true).contains(&format!("        let Some(owned) = {listed}.collect::<Option<Vec<_>>>() else {{ return }};\n        context.p(start_slot, &owned);\n")));
        assert!(one(Served::SetSlots("s", "B", "l"), false).contains(&format!("        let owned: Vec<_> = {listed}.collect();\n        context.p(start_slot, &owned);\n")));
        assert!(one(Served::MakeList("VertexElements", "s", "B"), true).contains(&format!("        let Some(owned) = {listed}.collect::<Option<Vec<_>>>() else {{ return 0 }};\n")));
        assert!(one(Served::MakeList("VertexElements", "s", "B"), false).contains(&format!("        let owned: Vec<_> = {listed}.collect();\n        context.p(&owned).map_or(0, |made| served.vertex_elements.insert(made))\n")));
        for refusing in [true, false] {
            assert_eq!(one(Served::Set("s"), refusing).matches("else { return }").count(), if refusing { 3 } else { 2 }, "the screen's and the context's refusals, and the structure's where it can be");
        }
    }

    /// The readers: a name is given as the bytes C keeps; a flag as a byte; a value of the context as it is, refused with
    /// its failure; a declared value Mesa declares as itself and any other (and a refusal or a panic) as the failure's
    /// constant, which is not listed.
    #[test]
    fn readers_answer_or_fail() {
        let none = |_: &str| Vec::new();
        let named = rust_function("pipe_screen", "get_name", Served::ScreenBytes, &|_| false, &none);
        assert!(named.contains("extern \"C\" fn get_name<G: Servable>(screen: usize, _context: usize) -> Bytes {\n    registry::guarded(Bytes::of(&[]), || {\n        let Some(served) = registry::screen::<Served<G>>(screen) else { return Bytes::of(&[]) };\n        Bytes::of(&served.screen.get_name())\n"), "{named}");
        let supported = rust_function("pipe_screen", "is_format_supported", Served::FormatSupported, &|_| false, &none);
        assert!(supported.contains("format: u32, target: u32, sample_count: u32, storage_sample_count: u32, bindings: u32) -> u8 {\n    registry::guarded(0, || {"), "{supported}");
        assert!(supported.contains("u8::from(served.screen.is_format_supported(values::Format(format), values::TextureTarget(target), sample_count, storage_sample_count, bindings))"), "{supported}");
        let timestamp = rust_function("pipe_context", "get_timestamp", Served::ContextAnswer("uint64_t", "u64", "0", None), &|_| false, &none);
        assert!(timestamp.contains("-> u64 {\n    registry::guarded(0, || {") && timestamp.contains("else { return 0 };\n        context.get_timestamp()\n"), "{timestamp}");
        let declared = |ty: &str| if ty == "S" { vec!["A".to_string(), "B".to_string(), "F".to_string()] } else { Vec::new() };
        let status = rust_function("pipe_context", "s", Served::ContextAnswer("enum s", "u32", "values::S::F.0", Some(("S", "F"))), &|_| false, &declared);
        assert!(status.contains("-> u32 {\n    registry::guarded(values::S::F.0, || {"), "{status}");
        assert_eq!(status.matches("else { return values::S::F.0 };").count(), 2, "{status}");
        assert!(status.contains("        let answer = context.s();\n        if [values::S::A, values::S::B].contains(&answer) { answer.0 } else { values::S::F.0 }\n"), "{status}");
    }

    /// A counted object the screen makes: its template refused only where it can be, the object made kept by the glue's
    /// one handle (an `Arc`) in its kind's map, 0 for none, all under the guard. One let go of: the glue's handle taken
    /// out whoever else holds one, answering 1 where the key was held; no guard around it, as nothing of the
    /// implementation runs there but the handle's drop, which its shield guards.
    #[test]
    fn counted_objects_made_and_let_go() {
        let flat = crate::gallium_glue::rust_flat("pipe_resource");
        let made = rust_function("pipe_screen", "resource_create", Served::ScreenMake("Resource", "pipe_resource"), &|_| true, &|_| Vec::new());
        let expected = format!("extern \"C\" fn resource_create<G: Servable>(screen: usize, _context: usize, state: {flat}) -> usize {{\n    registry::guarded(0, || {{\n        let Some(served) = registry::screen::<Served<G>>(screen) else {{ return 0 }};\n        let held = Held::<G>::new();\n        let Some(owned) = state.owned(&held) else {{ return 0 }};\n        served.screen.resource_create(&owned).map_or(0, |made| served.resources.insert(Arc::new(made)))\n    }})\n}}\n");
        assert!(made.ends_with(&expected), "{made}");
        let released = rust_function("pipe_screen", "resource_destroy", Served::Release("Resource", "pipe_resource"), &|_| true, &|_| Vec::new());
        assert!(released.ends_with("extern \"C\" fn resource_destroy<G: Servable>(screen: usize, _context: usize, object: usize) -> u8 {\n    let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };\n    u8::from(served.resources.remove(object).is_some())\n}\n"), "{released}");
        assert_eq!(super::c_counted("Resource"), "wc_resource");
        assert_eq!(super::field_of("Resource"), "resources");
        assert_eq!(super::field_of("Blend"), "blend");
    }

    /// Every pointer the slice serves is planned, and is the implementation's (not Mesa's own function, not the same as
    /// another pointer).
    #[test]
    fn the_slice_is_planned_and_the_implementations() {
        for (structure, pointer, _) in SLICE {
            let planned = PLAN.iter().find(|entry| entry.structure == *structure && entry.pointer == *pointer);
            let planned = planned.unwrap_or_else(|| panic!("{structure}.{pointer}: not planned"));
            assert!(!planned.roles.iter().any(|role| matches!(role, Role::MesaFills(_) | Role::SameAs(_))), "{structure}.{pointer}");
        }
    }
}
