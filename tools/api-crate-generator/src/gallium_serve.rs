//! Gallium's serving glue (AC8 step 2), its first slice: the screen's and the context's life, the five states (made,
//! bound, given back) and the setters of plain values (a structure pointed at, one by value, a bounded list at slots, a
//! number). For each pointer, a C trampoline (serve.c) that Mesa calls, which flattens what Mesa
//! passes into plain data of our own and calls one Rust function through the screen's table, by value: keys and flat
//! copies, never a pointer Rust follows but C's own arrays (a bounded list goes as C's array written for exactly its count, refused
//! past its bound in C, which Rust lends at the count); and that Rust function (serve.rs), which finds the screen and the objects by key in the registry, refuses a key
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
    ///
    /// C copies the structures, `count` of them, into an array of its own, which Rust lends: no slot past the count crosses.
    MakeList(&'static str, &'static str, &'static str),
    /// A state bound (or none).
    Bind(&'static str),
    /// States bound at slots, a bounded list: (kind, bound).
    ///
    /// C copies the keys, `count` of them (none given is key 0 at each), into an array of its own, which Rust lends.
    BindSlots(&'static str, &'static str),
    /// A state given back.
    Delete(&'static str),
    /// A value set from one plain structure Mesa points at: (structure).
    Set(&'static str),
    /// A value set from one plain structure Mesa passes by value: (structure).
    SetValue(&'static str),
    /// Values set at slots from a bounded list of plain structures: (structure, bound).
    ///
    /// C copies the structures, `count` of them, into an array of its own, which Rust lends: no slot past the count crosses.
    SetSlots(&'static str, &'static str),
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
    /// A counted object Mesa lets go of (its count reached zero), through the screen or a context as the pointer's structure says.
    ///
    /// (kind, structure). The glue's handle is let go; the object ends with its last handle. C then frees its own part
    /// and lets go of the references that part held.
    Release(&'static str, &'static str),
    /// A counted object a context makes from one plain structure Mesa points at (its template) and a counted object it reads.
    ///
    /// (kind, structure, the kind read). C makes Mesa's object from the template, with Mesa's count at one reference,
    /// a reference of the object read and this context, and keeps the object's key in it.
    ContextMake(&'static str, &'static str, &'static str),
    /// Mesa's frontend lets go of its reference of a counted object (Mesa's own default, u_default_*_release).
    ///
    /// (kind). Served by C alone: Mesa's count, which Rust never sees, one less; at zero the object is let go of as
    /// the kind's `Release` does.
    Unreference(&'static str),
    /// Counted objects bound at slots, a bounded list (or none given: the slots unbound), and the slots after them unbound.
    ///
    /// (kind, bound). C copies the keys, `count` of them (0 at each where no list is given), into an array of its own,
    /// which Rust lends, and passes whether a list was given.
    BindCounted(&'static str, &'static str),
    /// A counted object a context makes of a counted object it reads and a range of it Mesa passes (an offset and a size).
    ///
    /// (kind, the kind read). C makes Mesa's object with Mesa's count at one reference, a reference of the object read,
    /// this context and the range, and keeps the object's key in it.
    ContextMakeRange(&'static str, &'static str),
    /// Counted objects bound from the first slot, each with an offset Mesa passes, and a primitive: a bounded list.
    ///
    /// (kind, bound). A slot of none given is key 0; no list or no offsets with a count is refused. C copies the keys and
    /// the offsets, `count` of each, into arrays of its own, which Rust lends: no slot past the count crosses.
    BindTargets(&'static str, &'static str),
    /// A program made from Mesa's `nir_shader` of one stage, which the driver owns once given, and plain data beside it.
    ///
    /// (kind, structure, Mesa's stage, mesa-compiler's received type of that stage). C gives back a program of another
    /// stage; Rust takes it first, so a refusal gives it back as it drops (p_state.h:300).
    MakeProgram(&'static str, &'static str, &'static str, &'static str),
    /// A call that reads what Mesa passes and answers nothing: its arguments in Mesa's order (`Arg`), on the context, or
    /// on the screen where the pointer is the screen's.
    ///
    /// C refuses an object or a structure not given, names each object by the key it keeps beside it and copies each
    /// structure; Rust lends each object by the glue's handle (one not held refuses the call) and each structure's
    /// owned value.
    Reads(&'static [Arg]),
    /// A call that reads what Mesa passes as `Reads` does and answers a flag (`bool`).
    ///
    /// Rust answers 2 for the implementation's true, 1 for its false, and 0 where it refuses the call or the
    /// implementation panics; C gives Mesa true for 2 alone, and false where it refuses the call itself (a driver's
    /// answer that it did not do what was asked: generate_mipmap's false sends st/mesa to its own way, st_gen_mipmap.c).
    Asks(&'static [Arg]),
    /// A call on a query (`QueryCall`), held by the glue as the kind it is now (serve.rs's `HeldQuery`), by one key for its life.
    Query(QueryCall),
    /// A call making, counting or waiting on a fence (`FenceCall`): C's `struct wc_fence` is Mesa's pipe_fence_handle.
    Fence(FenceCall),
    /// A resource's bytes mapped for the CPU (`buffer_map`, and the transfer helper's `transfer_map`, through which Mesa's
    /// own texture_map maps a texture): the resource, the level, the usage and the box.
    ///
    /// Rust holds the implementation's mapping by a key and answers its length and strides; C allocates its transfer
    /// with the bytes lent to Mesa and as many again of its own in one allocation, and Rust copies the implementation's
    /// bytes into the lent ones before they are lent (where C could not allocate, Rust gives the mapping back at once,
    /// unchanged). C's transfer holds a reference of the resource until the unmap. A persistent or coherent map
    /// (PIPE_MAP_PERSISTENT, PIPE_MAP_COHERENT) is refused in C, reaching nothing: Mesa's bytes are a copy.
    Map,
    /// A mapping given back (`buffer_unmap`, the transfer helper's `transfer_unmap`): C copies the lent bytes into its
    /// own once (Mesa may still write the lent ones) and Rust gives the mapping back to the implementation with that copy,
    /// by the unmap of the map that made it. C frees the transfer where Rust held its key.
    Unmap,
    /// Part of a mapping written for the implementation to see (the transfer helper's `transfer_flush_region`): C
    /// copies the lent bytes into an allocation of its own (none: refused) and Rust lends the copy and the box.
    FlushRegion,
    /// `pipe_context.draw_vbo`: a draw, its indirect draw if given, its list of draws and its user indices.
    ///
    /// The list and the indices are client memory of any length. C copies each input once before it reads it and
    /// decides only from its copies: the draws into an allocation of their own, the indices from index 0 to the
    /// furthest end (start + count, summed in 32 bits without wrapping) times index_size into another. Rust lends both.
    Draw,
}

/// The calls on a query.
///
/// A query is begun and ended, or only ended (a timestamp or a finished query, queryobj.c:269 to 277). A turn takes it
/// out, hands it on by value and puts what comes back at its key; a call on another kind answers false.
#[derive(Clone, Copy)]
enum QueryCall {
    /// `create_query`, answering a key (the address Mesa holds), or 0 where the implementation makes none.
    Create,
    /// `destroy_query`, the query taken out and given back by its kind.
    Destroy,
    /// `begin_query`, answering whether the query was begun.
    Begin,
    /// `end_query` of an active query or an only-ended one, answering whether it was ended.
    End,
    /// `get_query_result`, the implementation's bytes copied into serve.c's own union where it answers they are ready.
    Result,
    /// `render_condition` on a query or none.
    Condition,
}

/// The calls on a fence.
///
/// Mesa's `pipe_fence_handle` is the driver's own (opaque to Mesa), so C's `struct wc_fence` is it: Mesa's count, kept
/// by C as fence_reference keeps it, and the key of the glue's handle of the implementation's fence. At Mesa's count
/// of zero the glue's handle is let go, then C's fence freed.
#[derive(Clone, Copy)]
enum FenceCall {
    /// `pipe_context.flush`, a fence kept where Mesa asks one (its old fence let go first), else dropped.
    Flush,
    /// `pipe_screen.fence_reference`, C's count one more of the fence given and one less of the old, let go at zero.
    Reference,
    /// `pipe_screen.fence_finish`, a wait on the fence through a context or none.
    Finish,
}

/// The text of serve.c's fence, which is Mesa's `pipe_fence_handle`.
const FENCE_C: &str = "/* A fence as made here: Mesa's pipe_fence_handle is the driver's own type, so this is it. Mesa's count of it (kept\n * as fence_reference keeps it, atomically) and the key of the glue's handle of the implementation's fence. */\nstruct wc_fence {\n    int32_t count;\n    uintptr_t key;\n    struct wc_link link;\n};\n\n";

/// The kinds a query is held as, each a bound of `Servable` (the glue keeps them across Mesa's threads).
const QUERY_KINDS: &[&str] = &["Query", "ActiveQuery", "EndOnlyQuery"];

/// The text of serve.rs's `HeldQuery`.
const HELD_QUERY_RUST: &str = "/// A query Mesa holds, by one key for its life, as the implementation's kind of it now.\n///\n/// Made, or ended (`Query`); between its begin and its end (`Active`); a timestamp or a finished query, only ended\n/// (`EndOnly`, queryobj.c:269 to 277).\npub enum HeldQuery<G: Gallium> {\n    /// Made or ended: begun, read, a render condition, destroyed.\n    Query(G::Query),\n    /// Begun: ended or destroyed.\n    Active(G::ActiveQuery),\n    /// Only ended: ended, read, a render condition, destroyed.\n    EndOnly(G::EndOnlyQuery),\n}\n\n";

/// One argument of a `Served::Reads` pointer, by Mesa's name of it.
#[derive(Clone, Copy)]
enum Arg {
    /// A counted object Mesa passes: (name, kind).
    Object(&'static str, &'static str),
    /// A number Mesa passes as `unsigned`: (name).
    Number(&'static str),
    /// A plain structure Mesa points at, its pointer `const` as Mesa declares it or not: (name, structure, declared).
    ///
    /// The glue only reads it either way; the trampoline's parameter is written as Mesa's own declaration of it, so the
    /// trampoline has the pointer's type.
    Structure(&'static str, &'static str, Declared),
    /// A flag Mesa passes as `bool`: (name). It crosses as a byte, 0 or 1 as C converts a `bool`; Rust refuses any other.
    Flag(&'static str),
    /// A declared value Mesa passes as `unsigned`: (name, its type in values.rs).
    Value(&'static str, &'static str),
    /// A declared value Mesa passes as an enumeration of its own: (name, its C type, its type in values.rs). It crosses
    /// as 32 bits, as `Value` does.
    Enumerated(&'static str, &'static str, &'static str),
    /// A declared value of a signed type in values.rs Mesa passes as an enumeration of its own: (name, its C type, its
    /// type in values.rs). It crosses as 32 signed bits.
    SignedEnumerated(&'static str, &'static str, &'static str),
    /// A byte Mesa passes as `uint8_t`: (name).
    Byte(&'static str),
    /// A number Mesa passes as `double`: (name).
    Double(&'static str),
    /// A plain structure Mesa points at or not (none is allowed): (name, structure).
    ///
    /// C copies it where given (a structure of zeros where not) and passes whether it was, as a byte; Rust lends its owned
    /// value or none, refusing a byte other than 0 or 1.
    Given(&'static str, &'static str),
    /// A plain structure Mesa points at or not, holding client memory read from its start: (name, structure, the field
    /// holding the memory's address, the field of its length), as gallium_glue's MEMORY_LENGTH says.
    ///
    /// As `Given`; C also copies the memory once, from its copy of the structure (none where it names none or a length of
    /// 0), and passes the copy and its length; Rust holds the copy as the memory the structure names, and lends it.
    GivenMemory(&'static str, &'static str, &'static str, &'static str),
    /// Mesa's `union pipe_color_union`, which it points at: (name). C refuses none and passes its four words (`ui`) by
    /// value; Rust lends them as the four words they are.
    Color(&'static str),
    /// Client bytes of a length Mesa passes first: (the length's name, the bytes' name).
    ///
    /// C copies them once into an allocation of its own (a length but no bytes refused); Rust lends the copy for the call.
    Bytes(&'static str, &'static str),
    /// A context Mesa passes or not: (name). It crosses as its key, 0 for none; a key not held refuses the call.
    Context(&'static str),
    /// The frontend's own pointer, carried as a number and never read: (name).
    Handle(&'static str),
    /// Plain structures of a count Mesa passes first: (the count's name, the list's name, the structure, whether Mesa
    /// declares the pointer `const`).
    ///
    /// C copies each once into an allocation of its own (a count but no list refused); Rust lends their owned values.
    Structures(&'static str, &'static str, &'static str, Declared),
    /// Plain structures Mesa points at or not (none given binds none), of the count an earlier `Number` argument names:
    /// (the count's name, the list's name, the structure, whether Mesa declares the pointer `const`).
    ///
    /// C copies each once into an allocation of its own where given and passes whether it was, as a byte; Rust lends their
    /// owned values, or none, refusing a byte other than 0 or 1.
    GivenStructures(&'static str, &'static str, &'static str, Declared),
    /// Client bytes covering a box of a resource's format, rows `stride` apart and layers `layer_stride` apart: (the
    /// resource's name, the box's name, the bytes' name, the stride's name, the layer stride's name).
    ///
    /// The bytes Mesa's own texture_subdata reads (util_copy_box from u_transfer.c:103, from x, y and z 0): the box's
    /// layers less one times the layer stride, its rows of blocks less one times the stride, and one row of blocks of the
    /// format, each block of util_format_get_blocksize's bytes (u_format.h:917: the block's bits over 8, and 1 for a
    /// format of 0 bits, as the planar ones are). C reckons that length from its copy of the box and Mesa's resource (a
    /// box of no width, height or depth reads none) and copies the bytes once; it refuses a format Mesa does not describe
    /// (the resource's 16 bits hold values past PIPE_FORMAT_COUNT, which util_format_description asserts against), a
    /// negative size, a stride past INT32_MAX (util_copy_rect takes it as an `int`; INT32_MAX itself is one), a length
    /// that wraps, and a length with no bytes. Rust lends the copy for the call, with both strides.
    BoxBytes(&'static str, &'static str, &'static str, &'static str, &'static str),
}

/// How Mesa declares a pointer to a structure it passes: `const` or not.
#[derive(Clone, Copy, PartialEq)]
enum Declared {
    /// `const struct S *`.
    Const,
    /// `struct S *` (the glue still only reads it).
    Mutable,
}

impl Declared {
    /// The qualifier written before `struct` in the trampoline's parameter.
    fn qualifier(self) -> &'static str {
        match self {
            Declared::Const => "const ",
            Declared::Mutable => "",
        }
    }
}

/// The arguments of `resource_copy_region` (p_context.h:714).
const COPY_REGION: &[Arg] = &[
    Arg::Object("dst", "Resource"),
    Arg::Number("dst_level"),
    Arg::Number("dstx"),
    Arg::Number("dsty"),
    Arg::Number("dstz"),
    Arg::Object("src", "Resource"),
    Arg::Number("src_level"),
    Arg::Structure("src_box", "pipe_box", Declared::Const),
];

/// The arguments of `clear_render_target` (p_context.h:769): the surface (Mesa's pointer is not `const`; the glue reads
/// it), the color, the rectangle and whether the render condition applies.
const CLEAR_RENDER_TARGET: &[Arg] = &[
    Arg::Structure("dst", "pipe_surface", Declared::Mutable),
    Arg::Color("color"),
    Arg::Number("dstx"),
    Arg::Number("dsty"),
    Arg::Number("width"),
    Arg::Number("height"),
    Arg::Flag("render_condition_enabled"),
];

/// The arguments of `clear_depth_stencil` (p_context.h:782): the surface, which of depth and stencil, their values, the
/// rectangle and whether the render condition applies.
const CLEAR_DEPTH_STENCIL: &[Arg] = &[
    Arg::Structure("dst", "pipe_surface", Declared::Mutable),
    Arg::Number("clear_flags"),
    Arg::Double("depth"),
    Arg::Number("stencil"),
    Arg::Number("dstx"),
    Arg::Number("dsty"),
    Arg::Number("width"),
    Arg::Number("height"),
    Arg::Flag("render_condition_enabled"),
];

/// The argument of `set_vertex_buffers` (p_context.h:660): the buffers, of a count.
const SET_VERTEX_BUFFERS: &[Arg] = &[Arg::Structures("count", "buffers", "pipe_vertex_buffer", Declared::Const)];

/// The arguments of `set_shader_buffers` (p_context.h:608): the stage, the first slot, the count, the buffers or none
/// (none: the slots unbound), and which are written.
const SET_SHADER_BUFFERS: &[Arg] = &[
    Arg::SignedEnumerated("shader", "mesa_shader_stage", "MesaShaderStage"),
    Arg::Number("start_slot"),
    Arg::Number("count"),
    Arg::GivenStructures("count", "buffers", "pipe_shader_buffer", Declared::Const),
    Arg::Number("writable_bitmask"),
];

/// The arguments of `set_shader_images` (p_context.h:645): the stage, the first slot, the count, the slots after them
/// unbound, and the views or none (none: the count's slots unbound).
const SET_SHADER_IMAGES: &[Arg] = &[
    Arg::SignedEnumerated("shader", "mesa_shader_stage", "MesaShaderStage"),
    Arg::Number("start_slot"),
    Arg::Number("count"),
    Arg::Number("unbind_num_trailing_slots"),
    Arg::GivenStructures("count", "images", "pipe_image_view", Declared::Const),
];

/// The arguments of `set_constant_buffer` (p_context.h:592): the stage, the slot, and the buffer or none (none unbinds),
/// which may name constants in client memory.
const SET_CONSTANT_BUFFER: &[Arg] = &[Arg::SignedEnumerated("shader", "mesa_shader_stage", "MesaShaderStage"), Arg::Number("index"), Arg::GivenMemory("buf", "pipe_constant_buffer", "user_buffer", "buffer_size")];

/// The argument of `launch_grid` (p_context.h:1094): the grid.
const LAUNCH_GRID: &[Arg] = &[Arg::Structure("info", "pipe_grid_info", Declared::Const)];

/// The arguments of `buffer_subdata` (p_context.h:977): the resource, the map flags, the offset, and the data of a size.
const BUFFER_SUBDATA: &[Arg] = &[Arg::Object("resource", "Resource"), Arg::Value("usage", "MapFlags"), Arg::Number("offset"), Arg::Bytes("size", "data")];

/// The arguments of `texture_subdata` (p_context.h:984): the resource, its level, the map flags, the box, and the bytes
/// covering the box, rows and layers apart by the two strides.
const TEXTURE_SUBDATA: &[Arg] = &[
    Arg::Object("resource", "Resource"),
    Arg::Number("level"),
    Arg::Value("usage", "MapFlags"),
    // (Mesa's `box`, a word Rust keeps.)
    Arg::Structure("area", "pipe_box", Declared::Const),
    Arg::BoxBytes("resource", "area", "data", "stride", "layer_stride"),
];

/// The arguments of `generate_mipmap` (p_context.h:1212): the resource, the format of its views, and the levels and the
/// layers to make.
const GENERATE_MIPMAP: &[Arg] = &[Arg::Object("resource", "Resource"), Arg::Enumerated("format", "enum pipe_format", "Format"), Arg::Number("base_level"), Arg::Number("last_level"), Arg::Number("first_layer"), Arg::Number("last_layer")];

/// The arguments of `clear` (p_context.h:756): the buffers, the color buffers' mask, the stencil's mask, the scissor or
/// none, the color, the depth and the stencil value.
const CLEAR: &[Arg] = &[
    Arg::Number("buffers"),
    Arg::Number("color_clear_mask"),
    Arg::Byte("stencil_clear_mask"),
    Arg::Given("scissor_state", "pipe_scissor_state"),
    Arg::Color("color"),
    Arg::Double("depth"),
    Arg::Number("stencil"),
];

/// The argument of `flush_resource` (p_context.h:1148).
const FLUSH_RESOURCE: &[Arg] = &[Arg::Object("resource", "Resource")];

/// The arguments of `flush_frontbuffer` (p_screen.h:383): a context or none, the resource, its level and layer, the
/// frontend's drawable, and the boxes of a count (drisw.c:173 passes `nrects` of them).
const FLUSH_FRONTBUFFER: &[Arg] = &[
    Arg::Context("ctx"),
    Arg::Object("resource", "Resource"),
    Arg::Number("level"),
    Arg::Number("layer"),
    Arg::Handle("winsys_drawable_handle"),
    Arg::Structures("nboxes", "subbox", "pipe_box", Declared::Mutable),
];

/// The structure a map and a flush take: the box.
static MAPPED_STRUCTURES: [&str; 1] = ["pipe_box"];

/// The structures pipe_context.draw_vbo takes: the draw, the indirect draw and one of its list of draws.
static DRAW_STRUCTURES: [&str; 3] = ["pipe_draw_info", "pipe_draw_indirect_info", "pipe_draw_start_count_bias"];

/// Each structure that carries a program: its field saying the program's form, and the C expression of its program.
///
/// pipe_compute_state's `prog` is NIR where `ir_type` says so, owned by the driver as pipe_shader_state's
/// (llvmpipe_create_compute_state, lp_state_cs.c:1014, keeps it and frees it at the end).
const PROGRAMS: &[(&str, &str, &str)] = &[("pipe_shader_state", "type", "state->ir.nir"), ("pipe_compute_state", "ir_type", "(struct nir_shader *)state->prog")];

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
    ("pipe_context", "set_scissor_states", Served::SetSlots("pipe_scissor_state", "PIPE_MAX_VIEWPORTS")),
    ("pipe_context", "set_viewport_states", Served::SetSlots("pipe_viewport_state", "PIPE_MAX_VIEWPORTS")),
    ("pipe_context", "set_sample_mask", Served::SetNumber("unsigned", "u32", "sample_mask")),
    ("pipe_context", "set_patch_vertices", Served::SetNumber("uint8_t", "u8", "patch_vertices")),
    ("pipe_context", "set_active_query_state", Served::SetNumber("bool", "bool", "enable")),
    ("pipe_context", "texture_barrier", Served::SetNumber("unsigned", "u32", "flags")),
    ("pipe_context", "memory_barrier", Served::SetNumber("unsigned", "u32", "flags")),
    ("pipe_context", "get_timestamp", Served::ContextAnswer("uint64_t", "u64", "0", None)),
    // (A reset of unknown cause where the implementation fails: Mesa then treats the context as lost, st_cb_flush.c:162.)
    ("pipe_context", "get_device_reset_status", Served::ContextAnswer("enum pipe_reset_status", "u32", "values::ResetStatus::PIPE_UNKNOWN_CONTEXT_RESET.0", Some(("ResetStatus", "PIPE_UNKNOWN_CONTEXT_RESET")))),
    ("pipe_context", "create_sampler_view", Served::ContextMake("SamplerView", "pipe_sampler_view", "Resource")),
    // (Mesa's last reference let go: pipe_sampler_view_reference, u_inlines.h:248.)
    ("pipe_context", "sampler_view_destroy", Served::Release("SamplerView", "pipe_sampler_view")),
    // (Mesa's frontend's reference let go: u_default_sampler_view_release, u_inlines.h:279.)
    ("pipe_context", "sampler_view_release", Served::Unreference("SamplerView")),
    // (Mesa's frontend's reference let go: u_default_resource_release, u_inlines.h:213.)
    ("pipe_context", "resource_release", Served::Unreference("Resource")),
    ("pipe_context", "set_sampler_views", Served::BindCounted("SamplerView", "PIPE_MAX_SHADER_SAMPLER_VIEWS")),
    ("pipe_context", "set_framebuffer_state", Served::Set("pipe_framebuffer_state")),
    ("pipe_context", "create_vs_state", Served::MakeProgram("VertexShader", "pipe_shader_state", "MESA_SHADER_VERTEX", "ReceivedVertex")),
    ("pipe_context", "bind_vs_state", Served::Bind("VertexShader")),
    ("pipe_context", "delete_vs_state", Served::Delete("VertexShader")),
    ("pipe_context", "create_fs_state", Served::MakeProgram("FragmentShader", "pipe_shader_state", "MESA_SHADER_FRAGMENT", "ReceivedFragment")),
    ("pipe_context", "bind_fs_state", Served::Bind("FragmentShader")),
    ("pipe_context", "delete_fs_state", Served::Delete("FragmentShader")),
    ("pipe_context", "create_gs_state", Served::MakeProgram("GeometryShader", "pipe_shader_state", "MESA_SHADER_GEOMETRY", "ReceivedGeometry")),
    ("pipe_context", "bind_gs_state", Served::Bind("GeometryShader")),
    ("pipe_context", "delete_gs_state", Served::Delete("GeometryShader")),
    ("pipe_context", "create_tcs_state", Served::MakeProgram("TessControlShader", "pipe_shader_state", "MESA_SHADER_TESS_CTRL", "ReceivedTessControl")),
    ("pipe_context", "bind_tcs_state", Served::Bind("TessControlShader")),
    ("pipe_context", "delete_tcs_state", Served::Delete("TessControlShader")),
    ("pipe_context", "create_tes_state", Served::MakeProgram("TessEvaluationShader", "pipe_shader_state", "MESA_SHADER_TESS_EVAL", "ReceivedTessEvaluation")),
    ("pipe_context", "bind_tes_state", Served::Bind("TessEvaluationShader")),
    ("pipe_context", "delete_tes_state", Served::Delete("TessEvaluationShader")),
    ("pipe_context", "create_compute_state", Served::MakeProgram("ComputeShader", "pipe_compute_state", "MESA_SHADER_COMPUTE", "ReceivedCompute")),
    ("pipe_context", "bind_compute_state", Served::Bind("ComputeShader")),
    ("pipe_context", "delete_compute_state", Served::Delete("ComputeShader")),
    ("pipe_context", "create_stream_output_target", Served::ContextMakeRange("StreamOutputTarget", "Resource")),
    // (Mesa's last reference let go: pipe_so_target_reference, u_inlines.h:293.)
    ("pipe_context", "stream_output_target_destroy", Served::Release("StreamOutputTarget", "pipe_stream_output_target")),
    ("pipe_context", "set_stream_output_targets", Served::BindTargets("StreamOutputTarget", "PIPE_MAX_SO_BUFFERS")),
    ("pipe_context", "draw_vbo", Served::Draw),
    // (Its resources held for the call as a framebuffer's; its window rectangles counted, gallium_glue's COUNTS.)
    ("pipe_context", "blit", Served::Set("pipe_blit_info")),
    ("pipe_context", "resource_copy_region", Served::Reads(COPY_REGION)),
    ("pipe_context", "flush_resource", Served::Reads(FLUSH_RESOURCE)),
    ("pipe_context", "buffer_subdata", Served::Reads(BUFFER_SUBDATA)),
    ("pipe_context", "create_query", Served::Query(QueryCall::Create)),
    ("pipe_context", "destroy_query", Served::Query(QueryCall::Destroy)),
    ("pipe_context", "begin_query", Served::Query(QueryCall::Begin)),
    ("pipe_context", "end_query", Served::Query(QueryCall::End)),
    ("pipe_context", "get_query_result", Served::Query(QueryCall::Result)),
    ("pipe_context", "render_condition", Served::Query(QueryCall::Condition)),
    ("pipe_context", "flush", Served::Fence(FenceCall::Flush)),
    ("pipe_screen", "fence_reference", Served::Fence(FenceCall::Reference)),
    ("pipe_screen", "fence_finish", Served::Fence(FenceCall::Finish)),
    ("pipe_screen", "flush_frontbuffer", Served::Reads(FLUSH_FRONTBUFFER)),
    ("pipe_context", "texture_subdata", Served::Reads(TEXTURE_SUBDATA)),
    ("pipe_context", "generate_mipmap", Served::Asks(GENERATE_MIPMAP)),
    ("pipe_context", "clear", Served::Reads(CLEAR)),
    ("pipe_context", "clear_render_target", Served::Reads(CLEAR_RENDER_TARGET)),
    ("pipe_context", "clear_depth_stencil", Served::Reads(CLEAR_DEPTH_STENCIL)),
    ("pipe_context", "launch_grid", Served::Reads(LAUNCH_GRID)),
    ("pipe_context", "set_vertex_buffers", Served::Reads(SET_VERTEX_BUFFERS)),
    ("pipe_context", "set_shader_buffers", Served::Reads(SET_SHADER_BUFFERS)),
    ("pipe_context", "set_shader_images", Served::Reads(SET_SHADER_IMAGES)),
    ("pipe_context", "set_constant_buffer", Served::Reads(SET_CONSTANT_BUFFER)),
    ("pipe_context", "buffer_map", Served::Map),
    ("pipe_context", "buffer_unmap", Served::Unmap),
    // (The transfer helper's table, which Mesa's own texture_map, texture_unmap and transfer_flush_region call:
    // u_transfer_helper.c:376, :519 and :617.)
    ("u_transfer_vtbl", "transfer_map", Served::Map),
    ("u_transfer_vtbl", "transfer_unmap", Served::Unmap),
    ("u_transfer_vtbl", "transfer_flush_region", Served::FlushRegion),
];

/// The planned pointers no call of Mesa's reaches, left unset: (structure, pointer, why).
///
/// The transfer helper calls its table's resource_create and resource_destroy only from its own
/// u_transfer_helper_resource_create and _destroy (u_transfer_helper.c:199 to 272), which a driver sets as its screen's;
/// the glue's screen has its own trampolines there, so the plan's `SameAs` pointers are never called.
const UNREACHED: &[(&str, &str, &str)] = &[
    ("u_transfer_vtbl", "resource_create", "called only from u_transfer_helper_resource_create, which the glue's screen does not use"),
    ("u_transfer_vtbl", "resource_destroy", "called only from u_transfer_helper_resource_destroy, which the glue's screen does not use"),
];

/// The planned pointers filled with Mesa's own function (the plan's `Role::MesaFills`), served without a trampoline:
/// (structure, pointer, the header of Mesa's that declares the function).
///
/// The function is the plan's. serve.c sets the pointer to it as it sets each trampoline, and links Mesa's library of it.
const MESA_FILLED: &[(&str, &str, &str)] = &[
    ("pipe_context", "get_sample_position", "util/u_sample_positions.h"),
    ("pipe_context", "texture_map", "util/u_transfer_helper.h"),
    ("pipe_context", "texture_unmap", "util/u_transfer_helper.h"),
    ("pipe_context", "transfer_flush_region", "util/u_transfer_helper.h"),
];

/// The function the plan fills a pointer with (`Role::MesaFills`).
fn mesa_function(structure: &str, pointer: &str) -> Result<&'static str, String> {
    let entry = PLAN.iter().find(|entry| entry.structure == structure && entry.pointer == pointer).ok_or_else(|| format!("{structure}.{pointer}: not planned"))?;
    entry.roles.iter().find_map(|role| if let crate::gallium::Role::MesaFills(function) = role { Some(*function) } else { None }).ok_or_else(|| format!("{structure}.{pointer}: not filled by Mesa in the plan"))
}

/// held.rs's `ObjectKind`, in its order: the kinds plain data names by key.
const OBJECT_KINDS: &[&str] = &["Resource", "StreamOutputTarget", "SamplerView", "Context"];

/// The served pointers whose glue lends a copy of memory Mesa's side may change while the implementation is called, and
/// whose copy only such a change shows, in the slice's order.
///
/// Client bytes (`Arg::Bytes`, `Arg::BoxBytes`), and a list C copies of a structure whose flat copy has Mesa's own
/// layout (`gallium_glue::mesa_layout`): a list of any other structure shows its copy in its values (keys for objects,
/// flags and bit-fields checked, members selected).
pub fn lending_copies(header: &Header) -> Result<Vec<&'static str>, String> {
    let mut lending = Vec::new();
    for (_, pointer, how) in SLICE {
        let lends = match how {
            Served::Reads(args) | Served::Asks(args) => {
                let mut lends = false;
                for arg in *args {
                    lends |= match arg {
                        Arg::Bytes(..) | Arg::BoxBytes(..) | Arg::GivenMemory(..) => true,
                        Arg::Structures(_, _, structure, _) | Arg::GivenStructures(_, _, structure, _) => crate::gallium_glue::mesa_layout(structure, header)?,
                        _ => false,
                    };
                }
                lends
            }
            Served::Draw => crate::gallium_glue::mesa_layout(DRAW_STRUCTURES[2], header)?,
            _ => false,
        };
        if lends {
            lending.push(*pointer);
        }
    }
    Ok(lending)
}

/// The structures a served pointer takes from Mesa (each copied by serve.c through its `_from`), in the slice's order.
pub fn served_structures() -> Vec<&'static str> {
    SLICE
        .iter()
        .flat_map(|(_, _, how)| match how {
            Served::Make(_, structure) | Served::MakeList(_, structure, _) | Served::Set(structure) | Served::SetValue(structure) | Served::SetSlots(structure, _) | Served::ScreenMake(_, structure) | Served::ContextMake(_, structure, _) | Served::MakeProgram(_, structure, _, _) => {
                std::slice::from_ref(structure)
            }
            Served::Draw => &DRAW_STRUCTURES[..],
            Served::Map | Served::FlushRegion => &MAPPED_STRUCTURES[..],
            Served::ContextCreate
            | Served::ScreenDestroy
            | Served::ContextDestroy
            | Served::Bind(_)
            | Served::BindSlots(..)
            | Served::Delete(_)
            | Served::SetNumber(..)
            | Served::ScreenBytes
            | Served::FormatSupported
            | Served::ContextAnswer(..)
            | Served::Release(..)
            | Served::Unreference(_)
            | Served::BindCounted(..)
            | Served::ContextMakeRange(..)
            | Served::BindTargets(..)
            | Served::Reads(_)
            | Served::Asks(_)
            | Served::Query(_)
            | Served::Unmap
            | Served::Fence(_) => &[],
        })
        .copied()
        // (A call's structures, after the others.)
        .chain(SLICE.iter().flat_map(|(_, _, how)| match how {
            Served::Reads(args) | Served::Asks(args) => args.iter().filter_map(|arg| if let Arg::Structure(_, structure, _) | Arg::Structures(_, _, structure, _) | Arg::GivenStructures(_, _, structure, _) | Arg::Given(_, structure) | Arg::GivenMemory(_, structure, _, _) = arg { Some(*structure) } else { None }).collect(),
            _ => Vec::new(),
        }))
        .collect()
}

/// The kinds the slice holds, each a map of the registry: (kind, field).
const HELD: &[(&str, &str)] = &[
    ("Context", "contexts"),
    ("Blend", "blend"),
    ("DepthStencilAlpha", "depth_stencil_alpha"),
    ("Rasterizer", "rasterizer"),
    ("Sampler", "sampler"),
    ("VertexElements", "vertex_elements"),
    ("VertexShader", "vertex_shaders"),
    ("FragmentShader", "fragment_shaders"),
    ("GeometryShader", "geometry_shaders"),
    ("TessControlShader", "tess_control_shaders"),
    ("TessEvaluationShader", "tess_evaluation_shaders"),
    ("ComputeShader", "compute_shaders"),
];

/// A counted kind the slice holds, a map of the registry holding the glue's one handle.
///
/// Mesa counts its references to it; the glue holds one handle for all of them.
struct Counted {
    /// The trait's kind.
    kind: &'static str,
    /// Its map in `Served`.
    field: &'static str,
    /// Mesa's structure of it.
    structure: &'static str,
    /// Whether a context makes it (it ends before the contexts, as Mesa ends it while its context lives).
    ///
    /// Else the screen (it ends after the contexts, which may use it).
    by_context: bool,
    /// The counted objects Mesa's structure of it holds a reference of: (field, kind).
    holds: &'static [(&'static str, &'static str)],
    /// Whether Mesa counts its references atomically (p_state.h says which).
    atomic: bool,
}

const COUNTED_HELD: &[Counted] = &[
    Counted { kind: "Resource", field: "resources", structure: "pipe_resource", by_context: false, holds: &[], atomic: true },
    // ("this refcount is non-atomic", p_state.h:505.)
    Counted { kind: "SamplerView", field: "sampler_views", structure: "pipe_sampler_view", by_context: true, holds: &[("texture", "Resource")], atomic: false },
    // (Counted as pipe_so_target_reference counts, through pipe_reference_described: atomically, u_inlines.h:293.)
    Counted { kind: "StreamOutputTarget", field: "stream_output_targets", structure: "pipe_stream_output_target", by_context: true, holds: &[("buffer", "Resource")], atomic: true },
];

/// Whether the slice holds a counted kind: C then keeps the key of each of its objects, by which a flat copy names it.
pub fn is_counted(kind: &str) -> bool {
    counted(kind).is_ok()
}

/// The counted kinds the structures the slice takes name (each named in a flat copy by serve.c's `wc_key_of_*`).
fn named_kinds(header: &Header) -> Vec<&'static Counted> {
    let mut kinds = Vec::new();
    for structure in served_structures() {
        crate::gallium_interface::kinds_named(structure, header, &mut kinds, &[]);
    }
    COUNTED_HELD.iter().filter(|counted| kinds.contains(&counted.kind)).collect()
}

/// flat.h's declarations of serve.c's `wc_key_of_*`, one per counted kind the structures the slice takes name.
pub fn key_declarations(header: &Header) -> String {
    named_kinds(header).iter().map(|counted| format!("struct {};\nuintptr_t wc_key_of_{}(const struct {} *object);\n", counted.structure, crate::names::snake_case(counted.kind), counted.structure)).collect()
}

/// The counted kind `kind`, which the slice holds.
fn counted(kind: &str) -> Result<&'static Counted, String> {
    COUNTED_HELD.iter().find(|counted| counted.kind == kind).ok_or_else(|| format!("{kind}: not a counted kind the slice holds"))
}

fn field_of(kind: &str) -> &'static str {
    HELD.iter().map(|(held, field)| (*held, *field)).chain(COUNTED_HELD.iter().map(|counted| (counted.kind, counted.field))).find(|(held, _)| *held == kind).map_or("contexts", |(_, field)| field)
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

/// The C and Rust types of one table entry.
///
/// (C return, C parameters after the two keys, Rust parameters after the two keys, Rust return). An entry whose answer
/// C reads returns it: a key made, or whether the object destroyed was live; every other returns nothing. None for a
/// pointer C serves alone.
fn entry_types(how: Served) -> Option<(String, String, String, &'static str)> {
    Some(match how {
        Served::ContextCreate => ("uintptr_t".into(), "uintptr_t priv, uint32_t flags".into(), "private: usize, flags: u32".into(), "usize"),
        Served::ScreenDestroy | Served::ContextDestroy => ("uint8_t".into(), String::new(), String::new(), "u8"),
        Served::Make(_, structure) => ("uintptr_t".into(), format!("struct {} state", c_flat(structure)), format!("state: {}", rust_flat(structure)), "usize"),
        // (A list's structures or keys are serve.c's own array, for the call: its address and how many there are.)
        Served::MakeList(_, structure, _) => ("uintptr_t".into(), format!("const struct {} *elements, uintptr_t count", c_flat(structure)), format!("elements: *const {}, count: usize", rust_flat(structure)), "usize"),
        Served::Bind(_) | Served::Delete(_) => ("void".into(), "uintptr_t state".into(), "state: usize".into(), ""),
        Served::BindSlots(..) => ("void".into(), "int32_t shader, uint32_t start_slot, const uintptr_t *keys, uintptr_t count".into(), "shader: i32, start_slot: u32, keys: *const usize, count: usize".into(), ""),
        Served::Set(structure) | Served::SetValue(structure) => ("void".into(), format!("struct {} state", c_flat(structure)), format!("state: {}", rust_flat(structure)), ""),
        Served::SetSlots(structure, _) => ("void".into(), format!("uint32_t start_slot, const struct {} *elements, uintptr_t count", c_flat(structure)), format!("start_slot: u32, elements: *const {}, count: usize", rust_flat(structure)), ""),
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
        Served::ContextMake(_, structure, _) => ("uintptr_t".into(), format!("uintptr_t read, struct {} state", c_flat(structure)), format!("read: usize, state: {}", rust_flat(structure)), "usize"),
        Served::BindCounted(..) => (
            "void".into(),
            "int32_t shader, uint32_t start_slot, uint32_t unbind, const uintptr_t *keys, uintptr_t count, uint8_t given".into(),
            "shader: i32, start_slot: u32, unbind: u32, keys: *const usize, count: usize, given: u8".into(),
            "",
        ),
        Served::ContextMakeRange(..) => ("uintptr_t".into(), "uintptr_t read, uint32_t buffer_offset, uint32_t buffer_size".into(), "read: usize, buffer_offset: u32, buffer_size: u32".into(), "usize"),
        // (The keys and the offsets are serve.c's own copies, for the call: their addresses and how many there are.)
        Served::BindTargets(..) => ("void".into(), "const uintptr_t *keys, const uint32_t *offsets, uintptr_t count, uint32_t output_prim".into(), "keys: *const usize, offsets: *const u32, count: usize, output_prim: u32".into(), ""),
        Served::Unreference(_) => return None,
        // (A query crosses as its key; the result as serve.c's own union, its address and its length.)
        Served::Query(call) => match call {
            QueryCall::Create => ("uintptr_t".into(), "uint32_t query_type, uint32_t index".into(), "query_type: u32, index: u32".into(), "usize"),
            QueryCall::Destroy => ("void".into(), "uintptr_t query".into(), "query: usize".into(), ""),
            QueryCall::Begin | QueryCall::End => ("uint8_t".into(), "uintptr_t query".into(), "query: usize".into(), "u8"),
            QueryCall::Result => ("uint8_t".into(), "uintptr_t query, uint8_t wait, uint8_t *result, uintptr_t length".into(), "query: usize, wait: u8, result: *mut u8, length: usize".into(), "u8"),
            QueryCall::Condition => ("void".into(), "uintptr_t query, uint8_t condition, uint32_t mode".into(), "query: usize, condition: u8, mode: u32".into(), ""),
        },
        // (A fence crosses as its key; whether Mesa asks one, as a byte.)
        Served::Fence(call) => match call {
            FenceCall::Flush => ("uintptr_t".into(), "uint8_t wanted, uint32_t flags".into(), "wanted: u8, flags: u32".into(), "usize"),
            FenceCall::Reference => ("void".into(), "uintptr_t fence".into(), "fence: usize".into(), ""),
            FenceCall::Finish => ("uint8_t".into(), "uintptr_t fence, uint64_t timeout".into(), "fence: usize, timeout: u64".into(), "u8"),
        },
        Served::Reads(args) | Served::Asks(args) => {
            let c: Vec<String> = args.iter().map(|arg| match arg {
                Arg::Object(name, _) => format!("uintptr_t {name}"),
                Arg::Number(name) | Arg::Value(name, _) | Arg::Enumerated(name, _, _) => format!("uint32_t {name}"),
                Arg::SignedEnumerated(name, _, _) => format!("int32_t {name}"),
                Arg::Structure(name, structure, _) => format!("struct {} {name}", c_flat(structure)),
                Arg::Bytes(length, bytes) => format!("const uint8_t *{bytes}, uintptr_t {length}"),
                Arg::Context(name) => format!("uintptr_t {name}"),
                Arg::Handle(name) => format!("uint64_t {name}"),
                Arg::BoxBytes(_, _, bytes, stride, layer_stride) => format!("const uint8_t *{bytes}, uintptr_t {bytes}_length, uint32_t {stride}, uint64_t {layer_stride}"),
                Arg::Structures(count, name, structure, _) => format!("const struct {} *{name}, uintptr_t {count}", c_flat(structure)),
                Arg::Byte(name) | Arg::Flag(name) => format!("uint8_t {name}"),
                Arg::GivenStructures(_, name, structure, _) => format!("uint8_t {name}_given, const struct {} *{name}", c_flat(structure)),
                Arg::Double(name) => format!("double {name}"),
                Arg::Given(name, structure) => format!("uint8_t {name}_given, struct {} {name}", c_flat(structure)),
                Arg::GivenMemory(name, structure, field, _) => format!("uint8_t {name}_given, struct {} {name}, const uint8_t *{name}_{field}, uintptr_t {name}_{field}_length", c_flat(structure)),
                Arg::Color(name) => format!("uint32_t {name}0, uint32_t {name}1, uint32_t {name}2, uint32_t {name}3"),
            }).collect();
            let rust: Vec<String> = args.iter().map(|arg| match arg {
                Arg::Object(name, _) => format!("{name}: usize"),
                Arg::Number(name) | Arg::Value(name, _) | Arg::Enumerated(name, _, _) => format!("{name}: u32"),
                Arg::SignedEnumerated(name, _, _) => format!("{name}: i32"),
                Arg::Structure(name, structure, _) => format!("{name}: {}", rust_flat(structure)),
                Arg::Bytes(length, bytes) => format!("{bytes}: *const u8, {length}: usize"),
                Arg::Context(name) => format!("{name}: usize"),
                Arg::Handle(name) => format!("{name}: u64"),
                Arg::BoxBytes(_, _, bytes, stride, layer_stride) => format!("{bytes}: *const u8, {bytes}_length: usize, {stride}: u32, {layer_stride}: u64"),
                Arg::Structures(count, name, structure, _) => format!("{name}: *const {}, {count}: usize", rust_flat(structure)),
                Arg::Byte(name) | Arg::Flag(name) => format!("{name}: u8"),
                Arg::GivenStructures(_, name, structure, _) => format!("{name}_given: u8, {name}: *const {}", rust_flat(structure)),
                Arg::Double(name) => format!("{name}: f64"),
                Arg::Given(name, structure) => format!("{name}_given: u8, {name}: {}", rust_flat(structure)),
                Arg::GivenMemory(name, structure, field, _) => format!("{name}_given: u8, {name}: {}, {name}_{field}: *const u8, {name}_{field}_length: usize", rust_flat(structure)),
                Arg::Color(name) => format!("{name}0: u32, {name}1: u32, {name}2: u32, {name}3: u32"),
            }).collect();
            if matches!(how, Served::Asks(_)) { ("uint8_t".into(), c.join(", "), rust.join(", "), "u8") } else { ("void".into(), c.join(", "), rust.join(", "), "") }
        }
        Served::MakeProgram(_, structure, _, _) => ("uintptr_t".into(), format!("struct nir_shader *program, struct {} state", c_flat(structure)), format!("program: *mut core::ffi::c_void, state: {}", rust_flat(structure)), "usize"),
        // (The mapping crosses as its key; the bytes C lends and copies as its own allocation's address and length.)
        Served::Map => ("struct wc_lent".into(), format!("uintptr_t resource, uint32_t level, uint32_t usage, struct {} box", c_flat(MAPPED_STRUCTURES[0])), format!("resource: usize, level: u32, usage: u32, mapped_box: {}", rust_flat(MAPPED_STRUCTURES[0])), "Lent"),
        Served::Unmap => ("uint8_t".into(), "uintptr_t mapping, const uint8_t *written, uintptr_t length".into(), "mapping: usize, written: *const u8, length: usize".into(), "u8"),
        Served::FlushRegion => ("void".into(), format!("uintptr_t mapping, const uint8_t *written, uintptr_t length, struct {} box", c_flat(MAPPED_STRUCTURES[0])), format!("mapping: usize, written: *const u8, length: usize, region: {}", rust_flat(MAPPED_STRUCTURES[0])), ""),
        // (The draws and the indices are serve.c's own copies, for the call: their address and how many there are. No
        // indices is none and 0.)
        Served::Draw => {
            let [info, indirect, draw] = DRAW_STRUCTURES;
            (
                "void".into(),
                format!("struct {} info, uint32_t drawid_offset, uint8_t indirect_given, struct {} indirect, const struct {} *draws, uintptr_t num_draws, const uint8_t *indices, uintptr_t index_bytes", c_flat(info), c_flat(indirect), c_flat(draw)),
                format!("info: {}, drawid_offset: u32, indirect_given: u8, indirect: {}, draws: *const {}, num_draws: usize, indices: *const u8, index_bytes: usize", rust_flat(info), rust_flat(indirect), rust_flat(draw)),
                "",
            )
        }
    })
}

/// The statements lending `name`, serve.c's own array of `count` of `what`, as a slice for the call (one marked block).
fn lent(pointer: &str, name: &str, what: &str) -> String {
    format!(
        "    #[expect(unsafe_code, reason = \"serve.c's wc_{pointer} passes its own array of the count's {what}, written, live until this entry returns and written by nothing else meanwhile (a count of 0: the array is still its own)\")]\n    // SAFETY: the pointer and the count are those of serve.c's array of {what}, live for this call.\n    let {name} = unsafe {{ core::slice::from_raw_parts({name}, count) }};\n"
    )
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
        Served::Map => "Lent::NONE".to_string(),
        _ if ret.is_empty() => "()".to_string(),
        _ => "0".to_string(),
    }
}

/// The Rust function one entry points at, generic over the implementation.
///
/// `refusing` says whether a structure's owned value can be refused; `declared` gives the C names of a declared value
/// type's values. None for a pointer C serves alone.
fn rust_function(structure: &str, pointer: &str, how: Served, refusing: &dyn Fn(&str) -> bool, naming: &dyn Fn(&str) -> bool, declared: &dyn Fn(&str) -> Vec<String>) -> Option<String> {
    let name = entry_name(structure, pointer);
    let (_, _, params, ret) = entry_types(how)?;
    let params = if params.is_empty() { String::new() } else { format!(", {params}") };
    let (key_params, find_context) = match how {
        // (A screen's call that reads: its context, if any, is one of its arguments.)
        Served::Reads(_) | Served::Asks(_) if structure == "pipe_screen" => ("screen: usize, _context: usize", ""),
        Served::ContextCreate | Served::ScreenDestroy | Served::ScreenBytes | Served::FormatSupported | Served::ScreenMake(..) | Served::Release(..) | Served::Fence(FenceCall::Reference) => ("screen: usize, _context: usize", ""),
        // (A wait through a context names it, or none: found by the entry itself.)
        Served::Fence(FenceCall::Finish) => ("screen: usize, context: usize", ""),
        Served::ContextDestroy
        | Served::Make(..)
        | Served::MakeList(..)
        | Served::Bind(_)
        | Served::BindSlots(..)
        | Served::Delete(_)
        | Served::Set(_)
        | Served::SetValue(_)
        | Served::SetSlots(..)
        | Served::SetNumber(..)
        | Served::ContextAnswer(..)
        | Served::ContextMake(..)
        | Served::Unreference(_)
        | Served::BindCounted(..)
        | Served::ContextMakeRange(..)
        | Served::BindTargets(..)
        | Served::MakeProgram(..)
        | Served::Reads(_)
        | Served::Asks(_)
        | Served::Query(_)
        | Served::Fence(FenceCall::Flush)
        | Served::Map
        | Served::Unmap
        | Served::FlushRegion
        | Served::Draw => ("screen: usize, context: usize", "    let Some(context) = served.contexts.get(context) else { return 0 };\n"),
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
            "{find_screen}{find_context}    let held = Held::<G>::new();\n{lent}{}    context.{pointer}(&owned).map_or(0, |made| served.{}.insert(made))\n",
            owned_list(refusing(taken)),
            field_of(kind),
            lent = lent(pointer, "elements", "flat copies")
        ),
        Served::Bind(kind) => format!(
            "{find_screen}{find_context}    let object = if state == 0 {{ None }} else {{\n        let Some(object) = served.{}.get(state) else {{ return 0 }};\n        Some(object)\n    }};\n    context.{pointer}(object.as_deref().map(Shield::get));\n    1\n",
            field_of(kind)
        ),
        Served::BindSlots(kind, _) => format!(
            "{find_screen}{find_context}{lent}    let mut objects = Vec::with_capacity(keys.len());\n    for &key in keys {{\n        if key == 0 {{\n            objects.push(None);\n        }} else {{\n            let Some(object) = served.{}.get(key) else {{ return 0 }};\n            objects.push(Some(object));\n        }}\n    }}\n    let lent: Vec<_> = objects.iter().map(|object| object.as_deref().map(Shield::get)).collect();\n    context.{pointer}(values::MesaShaderStage(shader), start_slot, &lent);\n    1\n",
            field_of(kind),
            lent = lent(pointer, "keys", "keys")
        ),
        Served::Delete(kind) => format!("{find_screen}{find_context}    let Some(object) = served.{}.take(state) else {{ return 0 }};\n    context.{pointer}(object.into_inner());\n    1\n", field_of(kind)),
        Served::Set(taken) => format!("{find_screen}{find_context}    let held = Held::<G>::new();\n{}    context.{pointer}(&owned);\n    1\n", owned_one(refusing(taken))),
        Served::SetValue(taken) => format!("{find_screen}{find_context}    let held = Held::<G>::new();\n{}    context.{pointer}(owned);\n    1\n", owned_one(refusing(taken))),
        Served::SetNumber(_, rust, parameter) => format!("{find_screen}{find_context}    context.{pointer}({parameter}{});\n    1\n", if rust == "bool" { " != 0" } else { "" }),
        Served::SetSlots(taken, _) => format!(
            "{find_screen}{find_context}    let held = Held::<G>::new();\n{lent}{}    context.{pointer}(start_slot, &owned);\n    1\n",
            owned_list(refusing(taken)),
            lent = lent(pointer, "elements", "flat copies")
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
        // (The object read is lent for the call by the handle the glue holds; one the screen does not hold refuses.)
        Served::ContextMake(kind, taken, read) => format!(
            "{find_screen}{find_context}    let Some(read) = served.{}.get(read) else {{ return 0 }};\n    let held = Held::<G>::new();\n{}    context.{pointer}(read.get(), &owned).map_or(0, |made| served.{}.insert(Arc::new(made)))\n",
            field_of(read),
            owned_one(refusing(taken)),
            field_of(kind)
        ),
        // (The trait takes the count as Mesa's 32 bits: a count past them is refused before anything is lent.)
        Served::BindCounted(kind, _) => format!(
            "{find_screen}{find_context}    let Ok(listed) = u32::try_from(count) else {{ return 0 }};\n{lent}    let mut objects = Vec::with_capacity(keys.len());\n    for &key in keys {{\n        if key == 0 {{\n            objects.push(None);\n        }} else {{\n            let Some(object) = served.{}.get(key) else {{ return 0 }};\n            objects.push(Some(object));\n        }}\n    }}\n    let lent: Vec<_> = objects.iter().map(|object| object.as_deref().map(Shield::get)).collect();\n    let Some(given) = flag(given) else {{ return 0 }};\n    context.{pointer}(values::MesaShaderStage(shader), start_slot, listed, unbind, given.then_some(lent.as_slice()));\n    1\n",
            field_of(kind),
            lent = lent(pointer, "keys", "keys")
        ),
        // (The object read is lent for the call by the handle the glue holds; one the screen does not hold refuses. The
        // range is the implementation's to check against the object read.)
        Served::ContextMakeRange(kind, read) => format!(
            "{find_screen}{find_context}    let Some(read) = served.{}.get(read) else {{ return 0 }};\n    context.{pointer}(read.get(), buffer_offset, buffer_size).map_or(0, |made| served.{}.insert(Arc::new(made)))\n",
            field_of(read),
            field_of(kind)
        ),
        // (serve.c's copies of the keys and the offsets, `count` of each, lent for the call: an object not held refuses the
        // whole list.)
        Served::BindTargets(kind, _) => format!(
            "{find_screen}{find_context}    #[expect(unsafe_code, reason = \"serve.c's wc_{pointer} passes its own array of the count's keys, written, live until this entry returns and written by nothing else meanwhile (a count of 0: the array is still its own)\")]\n    // SAFETY: the pointer and the count are those of serve.c's array of keys, live for this call.\n    let keys = unsafe {{ core::slice::from_raw_parts(keys, count) }};\n    #[expect(unsafe_code, reason = \"serve.c's wc_{pointer} passes its own array of the count's offsets, written, live until this entry returns and written by nothing else meanwhile (a count of 0: the array is still its own)\")]\n    // SAFETY: the pointer and the count are those of serve.c's array of offsets, live for this call.\n    let offsets = unsafe {{ core::slice::from_raw_parts(offsets, count) }};\n    let mut objects = Vec::with_capacity(keys.len());\n    for &key in keys {{\n        if key == 0 {{\n            objects.push(None);\n        }} else {{\n            let Some(object) = served.{}.get(key) else {{ return 0 }};\n            objects.push(Some(object));\n        }}\n    }}\n    let lent: Vec<_> = objects.iter().map(|object| object.as_deref().map(Shield::get)).collect();\n    context.{pointer}(&lent, offsets, values::MesaPrim(output_prim));\n    1\n",
            field_of(kind)
        ),
        Served::Unreference(_) => return None,
        // (The program first: every refusal after it, and a panic, drop it, which gives it back.)
        Served::MakeProgram(kind, taken, stage, received) => format!(
            "    #[expect(unsafe_code, reason = \"serve.c passes the nir_shader of the structure Mesa gave, of the stage {stage} (checked there), which the driver owns from then on (p_state.h:300): ours to give back, used by nothing else\")]\n    // SAFETY: serve.c's trampoline gives up the program it passes; no other code frees or uses it after.\n    let Some(program) = (unsafe {{ wcontainers_mesa_compiler_direct::{received}::taking(program) }}) else {{ return 0 }};\n{find_screen}{find_context}    let held = Held::<G>::new();\n{}    context.{pointer}(program, &owned).map_or(0, |made| served.{}.insert(made))\n",
            owned_one(refusing(taken)),
            field_of(kind)
        ),
        Served::Draw => draw_body(&format!("{find_screen}{find_context}"), pointer, refusing),
        // (The resource lent by the glue's handle; the mapping held by a key until its unmap, with its bytes until C
        // has them, and whether the transfer helper's map made it.)
        Served::Map => format!(
            "{find_screen}{find_context}    let Some(resource) = served.resources.get(resource) else {{ return 0 }};\n    let mapped_box = mapped_box.owned(&Held::<G>::new());\n    let Some(mapped) = context.{method}(resource.get(), level, values::MapFlags(usage), &mapped_box) else {{ return 0 }};\n    let lent = Lent {{ key: 0, length: mapped.bytes.len(), stride: mapped.stride, layer_stride: mapped.layer_stride }};\n    let key = served.mappings.insert(HeldMapping {{ mapping: mapped.mapping, bytes: Some(mapped.bytes), length: lent.length, helper: {helper} }});\n    Lent {{ key, ..lent }}\n",
            method = if structure == "u_transfer_vtbl" { format!("helper_{pointer}") } else { pointer.to_string() },
            helper = structure == "u_transfer_vtbl"
        ),
        // (Whichever unmap Mesa calls, the mapping goes back by the unmap of the map that made it. Only the implementation's
        // call is guarded: once the key is taken the entry answers 1 whatever the call does, so C frees its transfer.)
        Served::Unmap => format!(
            "{find_screen}{find_context}    let Some(held) = served.mappings.take(mapping) else {{ return 0 }};\n    let held = held.into_inner();\n    if length != held.length {{\n        served.mappings.put(mapping, held);\n        return 0;\n    }}\n    #[expect(unsafe_code, reason = \"serve.c's wc_{pointer} passes its own copy of the lent bytes, `length` of them, written, live until this entry returns and written by nothing else meanwhile\")]\n    // SAFETY: the pointer and the length are those of serve.c's own copy, live for this call.\n    let written = unsafe {{ core::slice::from_raw_parts(written, length) }};\n    registry::guarded((), || {{\n        if held.helper {{\n            context.helper_transfer_unmap(held.mapping, written);\n        }} else {{\n            context.buffer_unmap(held.mapping, written);\n        }}\n    }});\n    1\n"
        ),
        Served::FlushRegion => format!(
            "{find_screen}{find_context}    let Some(held) = served.mappings.get(mapping).filter(|held| held.length == length) else {{ return 0 }};\n    #[expect(unsafe_code, reason = \"serve.c's wc_{pointer} passes its own copy of the lent bytes, `length` of them, written, live until this entry returns and written by nothing else meanwhile\")]\n    // SAFETY: the pointer and the length are those of serve.c's own copy, live for this call.\n    let written = unsafe {{ core::slice::from_raw_parts(written, length) }};\n    let region = region.owned(&Held::<G>::new());\n    context.helper_{pointer}(&held.mapping, written, &region);\n    1\n"
        ),
        Served::Reads(args) => reads_body(&format!("{find_screen}{find_context}"), if structure == "pipe_screen" { "served.screen" } else { "context" }, pointer, args, refusing, naming),
        // (The implementation's flag as 2 or 1: 0 is the refusal.)
        Served::Asks(args) => {
            let read = reads_body(&format!("{find_screen}{find_context}"), if structure == "pipe_screen" { "served.screen" } else { "context" }, pointer, args, refusing, naming);
            let (start, call) = read.strip_suffix(";\n    1\n").and_then(|rest| rest.rsplit_once("\n    ")).unwrap_or((&read, ""));
            format!("{start}\n    u8::from({call}) + 1\n")
        }
        Served::Query(call) => format!("{find_screen}{find_context}{}", query_body(call)),
        // (The fence made is held by the glue's one handle; one Mesa did not ask for is dropped.)
        Served::Fence(FenceCall::Flush) => format!(
            "{find_screen}{find_context}    let Some(wanted) = flag(wanted) else {{ return 0 }};\n    let made = context.{pointer}(values::FlushFlags(flags));\n    match made {{\n        Some(fence) if wanted => served.fences.insert(Arc::new(fence)),\n        _ => 0,\n    }}\n"
        ),
        // (As a counted object's release: the glue's handle let go whoever else holds one.)
        Served::Fence(FenceCall::Reference) => format!("{find_screen}    let _ = served.fences.remove(fence);\n    1\n"),
        Served::Fence(FenceCall::Finish) => format!(
            "{find_screen}    let context = if context == 0 {{\n        None\n    }} else {{\n        let Some(context) = served.contexts.get(context) else {{ return 0 }};\n        Some(context)\n    }};\n    let Some(fence) = served.fences.get(fence) else {{ return 0 }};\n    u8::from(served.screen.{pointer}(context.as_deref().map(Shield::get), fence.get(), timeout))\n"
        ),
    };
    // (A structure taken that names objects: each held for the call by the glue's handle; its owned value is refused
    // where one is not held.)
    let taken = match how {
        Served::Make(_, taken) | Served::Set(taken) | Served::SetValue(taken) | Served::ScreenMake(_, taken) | Served::ContextMake(_, taken, _) | Served::MakeProgram(_, taken, _, _) => Some(taken),
        _ => None,
    };
    let body = if taken.is_some_and(naming) { body.replace("    let held = Held::<G>::new();\n", "    let mut keys = Keys::default();\n    state.keys(&mut keys);\n    let held = served.held(&keys);\n") } else { body };
    // (An entry that returns nothing refuses by returning, and ends with the call; one that answers refuses with its
    // failure.)
    let failed = failed(how, ret);
    let body = if ret.is_empty() { body.replace("{ return 0 }", "{ return }").strip_suffix("    1\n").map(str::to_string).unwrap_or(body) } else { body.replace("{ return 0 }", &format!("{{ return {failed} }}")) };
    // (The whole entry under `guarded`: a panic of the implementation answers as a refusal and never reaches C. An entry
    // that takes a key out guards the implementation's call alone, since it answers that it took the key whatever the
    // call does; nothing else in it can panic: the values it ends are each dropped under a guard of their own.)
    let body = match how {
        Served::ScreenDestroy | Served::ContextDestroy | Served::Release(..) | Served::Fence(FenceCall::Reference) | Served::Unmap => body,
        _ => format!("    registry::guarded({failed}, || {{\n{}    }})\n", body.lines().map(|line| format!("    {line}\n")).collect::<String>()),
    };
    Some(format!("/// Mesa's `{structure}.{pointer}`, from its trampoline in serve.c.\nextern \"C\" fn {name}<G: Servable>({key_params}{params}){} {{\n{body}}}\n", returning(ret)))
}

/// The statement making the owned value `name` of a flat copy `from` of `structure`, refused only where it can be.
fn owned_named(name: &str, from: &str, structure: &str, refusing: &dyn Fn(&str) -> bool) -> String {
    if refusing(structure) { format!("    let Some({name}) = {from}.owned(&held) else {{ return 0 }};\n") } else { format!("    let {name} = {from}.owned(&held);\n") }
}

/// The body of a query's entry after the screen and the context are found.
fn query_body(call: QueryCall) -> &'static str {
    match call {
        QueryCall::Create => concat!(
            "    let query_type = values::QueryType(query_type);\n",
            "    let made = if [values::QueryType::PIPE_QUERY_TIMESTAMP, values::QueryType::PIPE_QUERY_GPU_FINISHED].contains(&query_type) {\n",
            "        context.create_query_end_only_query(query_type, index).map(HeldQuery::EndOnly)\n",
            "    } else {\n",
            "        context.create_query(query_type, index).map(HeldQuery::Query)\n",
            "    };\n",
            "    made.map_or(0, |made| served.queries.insert(made))\n",
        ),
        QueryCall::Destroy => concat!(
            "    let Some(held) = served.queries.take(query) else { return 0 };\n",
            "    match held.into_inner() {\n",
            "        HeldQuery::Query(taken) => context.destroy_query(taken),\n",
            "        HeldQuery::Active(taken) => context.destroy_query_active_query(taken),\n",
            "        HeldQuery::EndOnly(taken) => context.destroy_query_end_only_query(taken),\n",
            "    }\n",
            "    1\n",
        ),
        QueryCall::Begin => concat!(
            "    let Some(held) = served.queries.take(query) else { return 0 };\n",
            "    let (kept, begun) = match held.into_inner() {\n",
            "        HeldQuery::Query(taken) => match context.begin_query(taken) {\n",
            "            Ok(active) => (HeldQuery::Active(active), 1),\n",
            "            Err(handed_back) => (HeldQuery::Query(handed_back), 0),\n",
            "        },\n",
            "        other => (other, 0),\n",
            "    };\n",
            "    served.queries.put(query, kept);\n",
            "    begun\n",
        ),
        QueryCall::End => concat!(
            "    let Some(held) = served.queries.take(query) else { return 0 };\n",
            "    let (kept, ended) = match held.into_inner() {\n",
            "        HeldQuery::Active(taken) => match context.end_query(taken) {\n",
            "            Ok(ended) => (HeldQuery::Query(ended), 1),\n",
            "            Err(handed_back) => (HeldQuery::Active(handed_back), 0),\n",
            "        },\n",
            "        HeldQuery::EndOnly(only) => {\n",
            "            let ended = u8::from(context.end_query_end_only_query(&only));\n",
            "            (HeldQuery::EndOnly(only), ended)\n",
            "        }\n",
            "        other => (other, 0),\n",
            "    };\n",
            "    served.queries.put(query, kept);\n",
            "    ended\n",
        ),
        QueryCall::Result => concat!(
            "    let Some(held) = served.queries.get(query) else { return 0 };\n",
            "    let Some(wait) = flag(wait) else { return 0 };\n",
            "    let mut answer = vec![0_u8; length];\n",
            "    let ready = match held.get() {\n",
            "        HeldQuery::Query(read) => context.get_query_result(read, wait, &mut answer),\n",
            "        HeldQuery::EndOnly(read) => context.get_query_result_end_only_query(read, wait, &mut answer),\n",
            "        HeldQuery::Active(_) => false,\n",
            "    };\n",
            "    if !ready {\n",
            "        return 0;\n",
            "    }\n",
            "    #[expect(unsafe_code, reason = \"serve.c's wc_get_query_result passes its own union pipe_query_result and its size, live until this entry returns and written by nothing else meanwhile: the answer, of that length, is copied into it whole\")]\n",
            "    // SAFETY: the pointer and the length are those of serve.c's union, live for this call; the answer has that length.\n",
            "    unsafe { core::ptr::copy_nonoverlapping(answer.as_ptr(), result, length) };\n",
            "    1\n",
        ),
        QueryCall::Condition => concat!(
            "    let Some(condition) = flag(condition) else { return 0 };\n",
            "    let mode = values::RenderCondFlag(mode);\n",
            "    if query == 0 {\n",
            "        context.render_condition(None, condition, mode);\n",
            "        return;\n",
            "    }\n",
            "    let Some(held) = served.queries.get(query) else { return 0 };\n",
            "    match held.get() {\n",
            "        HeldQuery::Query(read) => context.render_condition(Some(read), condition, mode),\n",
            "        HeldQuery::EndOnly(read) => context.render_condition_end_only_query(read, condition, mode),\n",
            "        HeldQuery::Active(_) => {}\n",
            "    }\n",
            "    1\n",
        ),
    }
}

/// The body of a `Served::Reads` entry (`found`: finding the screen and the context; `callee`: what is called, the
/// context or the screen).
///
/// A context given lent by the glue's handle of it, none for 0; each object lent by the glue's handle of it; each
/// refused where not held; each structure's owned value (its objects held for the call), refused where it can be; then
/// the call, with every argument in Mesa's order.
fn reads_body(found: &str, callee: &str, pointer: &str, args: &[Arg], refusing: &dyn Fn(&str) -> bool, naming: &dyn Fn(&str) -> bool) -> String {
    let mut body = found.to_string();
    for arg in args {
        match arg {
            Arg::Context(name) => {
                let _ = writeln!(body, "    let {name} = if {name} == 0 {{\n        None\n    }} else {{\n        let Some({name}) = served.contexts.get({name}) else {{ return 0 }};\n        Some({name})\n    }};");
            }
            Arg::Object(name, kind) => {
                let _ = writeln!(body, "    let Some({name}) = served.{}.get({name}) else {{ return 0 }};", field_of(kind));
            }
            _ => {}
        }
    }
    for arg in args {
        if let Arg::Structures(count, name, _, _) = arg {
            let _ = writeln!(
                body,
                "    #[expect(unsafe_code, reason = \"serve.c's wc_{pointer} passes its own allocation of {count} flat copies of {name}, each written, freed only after this entry returns and written by nothing else meanwhile; none (and 0) where Mesa gave none\")]\n    // SAFETY: the pointer and the count are those of serve.c's allocation of flat copies, live for this call; none is not read.\n    let {name} = if {count} == 0 {{ &[][..] }} else {{ unsafe {{ core::slice::from_raw_parts({name}, {count}) }} }};"
            );
        }
        // (Lent only where given and of a count: none given, or none of them, is read as none.)
        if let Arg::GivenStructures(count, name, _, _) = arg {
            let _ = writeln!(
                body,
                "    let Some({name}_given) = flag({name}_given) else {{ return 0 }};\n    let Ok({name}_count) = usize::try_from({count}) else {{ return 0 }};\n    #[expect(unsafe_code, reason = \"serve.c's wc_{pointer} passes its own allocation of {count} flat copies of {name} where Mesa gave them, each written, freed only after this entry returns and written by nothing else meanwhile; none where Mesa gave none or the count is 0, which is not read\")]\n    // SAFETY: the pointer and the count are those of serve.c's allocation of flat copies, live for this call; none is not read.\n    let {name} = if !{name}_given || {name}_count == 0 {{ &[][..] }} else {{ unsafe {{ core::slice::from_raw_parts({name}, {name}_count) }} }};"
            );
        }
    }
    for arg in args {
        if let Arg::BoxBytes(_, _, bytes, _, _) = arg {
            let _ = writeln!(
                body,
                "    #[expect(unsafe_code, reason = \"serve.c's wc_{pointer} passes its own copy of the client's {bytes}, {bytes}_length of them (the reach of the box), written, freed only after this entry returns and written by nothing else meanwhile; none (and 0) where the box reads none\")]\n    // SAFETY: the pointer and the length are those of serve.c's copy, live for this call; none is not read.\n    let {bytes}: &[u8] = if {bytes}_length == 0 {{ &[] }} else {{ unsafe {{ core::slice::from_raw_parts({bytes}, {bytes}_length) }} }};"
            );
        }
        if let Arg::GivenMemory(name, _, field, _) = arg {
            let _ = writeln!(
                body,
                "    #[expect(unsafe_code, reason = \"serve.c's wc_{pointer} passes its own copy of the client memory {name}'s {field} names, {name}_{field}_length bytes from its start, written, freed only after this entry returns and written by nothing else meanwhile; none (and 0) where it names none or none of it\")]\n    // SAFETY: the pointer and the length are those of serve.c's copy, live for this call; none is not read.\n    let {name}_{field}_copy: &[u8] = if {name}_{field}_length == 0 {{ &[] }} else {{ unsafe {{ core::slice::from_raw_parts({name}_{field}, {name}_{field}_length) }} }};"
            );
        }
        if let Arg::Bytes(length, bytes) = arg {
            let _ = writeln!(
                body,
                "    #[expect(unsafe_code, reason = \"serve.c's wc_{pointer} passes its own copy of the client's {bytes}, {length} of them, written, freed only after this entry returns and written by nothing else meanwhile; none (and 0) where Mesa gave none\")]\n    // SAFETY: the pointer and the length are those of serve.c's copy, live for this call; none is not read.\n    let {bytes}: &[u8] = if {length} == 0 {{ &[] }} else {{ unsafe {{ core::slice::from_raw_parts({bytes}, {length}) }} }};"
            );
        }
    }
    let structures: Vec<(&str, &str)> = args.iter().filter_map(|arg| if let Arg::Structure(name, structure, _) = arg { Some((*name, *structure)) } else { None }).collect();
    let given: Vec<(&str, &str)> = args.iter().filter_map(|arg| if let Arg::Given(name, structure) | Arg::GivenMemory(name, structure, _, _) = arg { Some((*name, *structure)) } else { None }).collect();
    // (Memory C copied, held as the range its structure's keys list (the keys of that structure alone): only where C
    // copied that range's whole length.)
    let memory: Vec<String> = args
        .iter()
        .filter_map(|arg| if let Arg::GivenMemory(name, _, field, _) = arg { Some(format!("    for &range in &keys.memory {{\n        if range.2 == {name}_{field}_length {{\n            held.memory.push((range, {name}_{field}_copy.to_vec()));\n        }}\n    }}\n")) } else { None })
        .collect();
    let lists: Vec<(&str, &str)> = args.iter().filter_map(|arg| if let Arg::Structures(_, name, structure, _) | Arg::GivenStructures(_, name, structure, _) = arg { Some((*name, *structure)) } else { None }).collect();
    if structures.iter().chain(&lists).chain(&given).any(|(_, structure)| naming(structure)) {
        body.push_str("    let mut keys = Keys::default();\n");
        for (name, _) in structures.iter().chain(&given) {
            let _ = writeln!(body, "    {name}.keys(&mut keys);");
        }
        for (name, _) in &lists {
            let _ = writeln!(body, "    {name}.iter().for_each(|element| element.keys(&mut keys));");
        }
        if memory.is_empty() {
            body.push_str("    let held = served.held(&keys);\n");
        } else {
            body.push_str("    let mut held = served.held(&keys);\n");
            body.push_str(&memory.concat());
        }
    } else if !structures.is_empty() || !lists.is_empty() || !given.is_empty() {
        body.push_str("    let held = Held::<G>::new();\n");
    }
    for (name, structure) in &structures {
        body.push_str(&owned_named(name, name, structure, refusing));
    }
    // (A flag: refused where its byte is neither 0 nor 1.)
    for arg in args {
        if let Arg::Flag(name) = arg {
            let _ = writeln!(body, "    let Some({name}) = flag({name}) else {{ return 0 }};");
        }
    }
    // (A structure given or not: refused where the byte is neither 0 nor 1; its owned value made only where given.)
    for arg in args {
        if let Arg::Given(name, structure) | Arg::GivenMemory(name, structure, _, _) = arg {
            let owned = owned_named(name, name, structure, refusing).replace("    let ", "        let ");
            let _ = writeln!(body, "    let Some({name}_given) = flag({name}_given) else {{ return 0 }};\n    let {name} = if {name}_given {{\n{owned}        Some({name})\n    }} else {{\n        None\n    }};");
        }
    }
    for (name, structure) in &lists {
        if refusing(structure) {
            let _ = writeln!(body, "    let Some({name}) = {name}.iter().map(|element| element.owned(&held)).collect::<Option<Vec<_>>>() else {{ return 0 }};");
        } else {
            let _ = writeln!(body, "    let {name}: Vec<_> = {name}.iter().map(|element| element.owned(&held)).collect();");
        }
    }
    let passed: Vec<String> = args
        .iter()
        .map(|arg| match arg {
            Arg::Object(name, _) => format!("{name}.get()"),
            Arg::Number(name) => (*name).to_string(),
            Arg::Structure(name, _, _) => format!("&{name}"),
            Arg::Value(name, ty) | Arg::Enumerated(name, _, ty) | Arg::SignedEnumerated(name, _, ty) => format!("values::{ty}({name})"),
            Arg::Bytes(_, bytes) => (*bytes).to_string(),
            Arg::Context(name) => format!("{name}.as_deref().map(Shield::get)"),
            Arg::Handle(name) => (*name).to_string(),
            Arg::BoxBytes(_, _, bytes, stride, layer_stride) => format!("{bytes}, {stride}, {layer_stride}"),
            Arg::Structures(_, name, _, _) => format!("&{name}"),
            Arg::GivenStructures(_, name, _, _) => format!("{name}_given.then_some(&{name}[..])"),
            Arg::Byte(name) | Arg::Double(name) | Arg::Flag(name) => (*name).to_string(),
            Arg::Given(name, _) | Arg::GivenMemory(name, ..) => format!("{name}.as_ref()"),
            Arg::Color(name) => format!("&[{name}0, {name}1, {name}2, {name}3]"),
        })
        .collect();
    let _ = writeln!(body, "    {callee}.{pointer}({});\n    1", passed.join(", "));
    body
}

/// The body of draw_vbo's Rust entry (`found`: finding the screen and the context).
///
/// The draws and the indices are lent from serve.c's copies. The objects named are held by the glue's handles (a
/// direct draw's indirect copy is zero); a flag other than 0 or 1 is refused; the indices are held as the memory the
/// draw names. The indirect draw's owned value is made only where given.
fn draw_body(found: &str, pointer: &str, refusing: &dyn Fn(&str) -> bool) -> String {
    let [info, indirect, draw] = DRAW_STRUCTURES;
    let draws = if refusing(draw) {
        "    let Some(draws) = draws.iter().map(|draw| draw.owned(&held)).collect::<Option<Vec<_>>>() else { return 0 };\n".to_string()
    } else {
        "    let draws: Vec<_> = draws.iter().map(|draw| draw.owned(&held)).collect();\n".to_string()
    };
    let indirect_owned = owned_named("owned", "indirect", indirect, refusing).replace("    let ", "        let ");
    format!(
        "{found}    #[expect(unsafe_code, reason = \"serve.c's wc_draw_vbo passes its own allocation of num_draws flat draws (never none: a draw of no draws is refused there), each written, freed only after this entry returns and written by nothing else meanwhile\")]\n    // SAFETY: the pointer and the count are those of serve.c's allocation of flat draws, live for this call.\n    let draws = unsafe {{ core::slice::from_raw_parts(draws, num_draws) }};\n    #[expect(unsafe_code, reason = \"serve.c's wc_draw_vbo passes its own copy of the user indices, index_bytes of them, written, freed only after this entry returns and written by nothing else meanwhile; none (and 0) where the draw has no user indices\")]\n    // SAFETY: the pointer and the length are those of serve.c's copy of the indices, live for this call; none is not read.\n    let indices: &[u8] = if index_bytes == 0 {{ &[] }} else {{ unsafe {{ core::slice::from_raw_parts(indices, index_bytes) }} }};\n    let Some(given) = flag(indirect_given) else {{ return 0 }};\n    let mut keys = Keys {{ index_bytes, ..Keys::default() }};\n    info.keys(&mut keys);\n    indirect.keys(&mut keys);\n    let mut held = served.held(&keys);\n    held.index_bytes = index_bytes;\n    // (The one range of client memory a draw names is its indices, from index 0: lent from serve.c's copy.)\n    for &range in &keys.memory {{\n        held.memory.push((range, indices.to_vec()));\n    }}\n{}    let indirect = if given {{\n{indirect_owned}        Some(owned)\n    }} else {{\n        None\n    }};\n{draws}    context.{pointer}(&owned, drawid_offset, indirect.as_ref(), &draws);\n    1\n",
        owned_named("owned", "info", info, refusing)
    )
}

/// The C trampoline of one pointer.
fn c_trampoline(structure: &str, pointer: &str, how: Served) -> Result<String, String> {
    let name = entry_name(structure, pointer);
    Ok(match how {
        Served::ContextCreate => format!(
            "static struct pipe_context *wc_{name}(struct pipe_screen *screen, void *priv, unsigned flags)\n{{\n    struct wc_screen *s = (struct wc_screen *)screen;\n    /* C's context first: once the implementation has made one, nothing can fail before C holds it. */\n    struct wc_context *c = wc_calloc(1, sizeof *c);\n    if (!c)\n        return NULL;\n    const uintptr_t key = s->table->context_create(s->key, 0, (uintptr_t)priv, flags);\n    if (!key) {{\n        free(c);\n        return NULL;\n    }}\n    c->key = key;\n    c->screen = s;\n    c->base.screen = screen;\n    c->base.priv = priv;\n    wc_context_pointers(&c->base);\n    wc_hold(s, &c->link, c);\n    return &c->base;\n}}\n"
        ),
        Served::ScreenDestroy => format!("static void wc_{name}(struct pipe_screen *screen)\n{{\n    struct wc_screen *s = (struct wc_screen *)screen;\n    /* The table is Rust's and ends with the screen: nothing of it is read after the call. */\n    if (s->table->screen_destroy(s->key, 0)) {{\n        u_transfer_helper_destroy(screen->transfer_helper);\n        wc_let_go_all(s);\n        free(s);\n    }}\n}}\n"),
        Served::ContextDestroy => format!("static void wc_{name}(struct pipe_context *pipe)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (c->screen->table->context_destroy(c->screen->key, c->key))\n        wc_let_go(c->screen, &c->link);\n}}\n"),
        Served::Make(_, structure) => format!(
            "static void *wc_{name}(struct pipe_context *pipe, const struct {structure} *state)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (!state)\n        return NULL;\n    struct {flat} flat;\n    {flat}_from(state, &flat);\n    return (void *)c->screen->table->{name}(c->screen->key, c->key, flat);\n}}\n",
            flat = c_flat(structure)
        ),
        Served::MakeList(_, structure, bound) => format!(
            "static void *wc_{name}(struct pipe_context *pipe, unsigned count, const struct {structure} *elements)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (count > {bound} || (count && !elements))\n        return NULL;\n    struct {flat} copied[{bound}];\n    for (unsigned i = 0; i < count; i++)\n        {flat}_from(&elements[i], &copied[i]);\n    return (void *)c->screen->table->{name}(c->screen->key, c->key, copied, count);\n}}\n",
            flat = c_flat(structure)
        ),
        Served::Bind(_) | Served::Delete(_) => format!("static void wc_{name}(struct pipe_context *pipe, void *state)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    c->screen->table->{name}(c->screen->key, c->key, (uintptr_t)state);\n}}\n"),
        // (The slots past the bound are refused as the count past it: start_slot + count at most the bound.)
        Served::BindSlots(_, bound) => format!(
            "static void wc_{name}(struct pipe_context *pipe, mesa_shader_stage shader, unsigned start_slot, unsigned count, void **states)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (count > {bound} || start_slot > {bound} - count)\n        return;\n    uintptr_t keys[{bound}];\n    for (unsigned i = 0; i < count; i++)\n        keys[i] = states ? (uintptr_t)states[i] : 0;\n    c->screen->table->{name}(c->screen->key, c->key, (int32_t)shader, start_slot, keys, count);\n}}\n"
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
        // (Through a context, the screen is the context's. The references C's part held are let go of after it is freed:
        // the last may end the object it names, through that object's own release.)
        Served::Release(kind, structure) => {
            let this = counted(kind)?;
            let (owner, screen) = if this.by_context { ("struct pipe_context *pipe", "((struct wc_context *)pipe)->screen") } else { ("struct pipe_screen *screen", "(struct wc_screen *)screen") };
            let mut kept = String::new();
            let mut let_go = String::new();
            for (field, held_kind) in this.holds {
                let held_counted = counted(held_kind)?;
                let _ = writeln!(kept, "        struct {} *{field} = held->base.{field};", held_counted.structure);
                let _ = writeln!(let_go, "        wc_{}_unreference(&s->base, {field});", crate::names::snake_case(held_kind));
            }
            let freed = if kept.is_empty() { "\n        wc_let_go(s, &held->link);\n".to_string() } else { format!(" {{\n{kept}        wc_let_go(s, &held->link);\n{let_go}    }}\n") };
            format!(
                "static void wc_{name}({owner}, struct {structure} *object)\n{{\n    struct wc_screen *s = {screen};\n    if (!object)\n        return;\n    struct {counted} *held = (struct {counted} *)object;\n    if (s->table->{name}(s->key, 0, held->key)){freed}}}\n",
                counted = c_counted(kind)
            )
        }
        // (The object read is named by its key, which C keeps beside Mesa's object of it; Mesa's object made holds a
        // reference of it, as a driver's does (llvmpipe_create_sampler_view), taken only once the implementation made
        // the object.)
        Served::ContextMake(kind, structure, read) => {
            let read_counted = counted(read)?;
            let read_c = c_counted(read);
            let read_snake = crate::names::snake_case(read);
            format!(
                "static struct {structure} *wc_{name}(struct pipe_context *pipe, struct {read_structure} *read, const struct {structure} *templat)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (!read || !templat)\n        return NULL;\n    /* C's object first: once the implementation has made one, nothing can fail before C holds it. */\n    struct {counted} *made = wc_calloc(1, sizeof *made);\n    if (!made)\n        return NULL;\n    struct {flat} flat;\n    {flat}_from(templat, &flat);\n    const uintptr_t key = c->screen->table->{name}(c->screen->key, c->key, ((struct {read_c} *)read)->key, flat);\n    if (!key) {{\n        free(made);\n        return NULL;\n    }}\n    made->base = *templat;\n    made->base.reference.count = 1;\n    wc_{read_snake}_reference(read);\n    made->base.{read_field} = read;\n    made->base.context = pipe;\n    made->key = key;\n    wc_hold(c->screen, &made->link, made);\n    return &made->base;\n}}\n",
                read_structure = read_counted.structure,
                read_field = counted(kind)?.holds.iter().find(|(_, held)| *held == read).map(|(field, _)| *field).ok_or_else(|| format!("{kind}: holds no {read}"))?,
                counted = c_counted(kind),
                flat = c_flat(structure)
            )
        }
        // (Let go of as Mesa's last reference lets it go: an object a context makes through that context, one the screen
        // makes through its own screen, as pipe_resource_reference does, u_inlines.h:213.)
        Served::Unreference(kind) => {
            let counted = counted(kind)?;
            let owner = if counted.by_context { "pipe" } else { "object->screen" };
            format!(
                "static void wc_{name}(struct pipe_context *pipe, struct {} *object)\n{{\n    if (object)\n        wc_{}_unreference({owner}, object);\n}}\n",
                counted.structure,
                crate::names::snake_case(kind)
            )
        }
        // (The slots past the bound are refused as the count past it, and the slots unbound after them too: start_slot +
        // count + unbind at most the bound. No list given unbinds the slots; a slot of none given is key 0.)
        Served::BindCounted(kind, bound) => {
            format!(
                "static void wc_{name}(struct pipe_context *pipe, mesa_shader_stage shader, unsigned start_slot, unsigned count, unsigned unbind, struct {structure} **objects)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (count > {bound} || start_slot > {bound} - count || unbind > {bound} - count - start_slot)\n        return;\n    uintptr_t keys[{bound}];\n    for (unsigned i = 0; i < count; i++)\n        keys[i] = objects && objects[i] ? ((struct {counted} *)objects[i])->key : 0;\n    c->screen->table->{name}(c->screen->key, c->key, (int32_t)shader, start_slot, unbind, keys, count, objects != NULL);\n}}\n",
                structure = counted(kind)?.structure,
                counted = c_counted(kind)
            )
        }
        // (As ContextMake's, the range as Mesa passed it: a driver's object holds it, llvmpipe_create_so_target.)
        Served::ContextMakeRange(kind, read) => {
            let this = counted(kind)?;
            let read_counted = counted(read)?;
            format!(
                "static struct {structure} *wc_{name}(struct pipe_context *pipe, struct {read_structure} *read, unsigned buffer_offset, unsigned buffer_size)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (!read)\n        return NULL;\n    /* C's object first: once the implementation has made one, nothing can fail before C holds it. */\n    struct {counted} *made = wc_calloc(1, sizeof *made);\n    if (!made)\n        return NULL;\n    const uintptr_t key = c->screen->table->{name}(c->screen->key, c->key, ((struct {read_c} *)read)->key, buffer_offset, buffer_size);\n    if (!key) {{\n        free(made);\n        return NULL;\n    }}\n    made->base.reference.count = 1;\n    wc_{read_snake}_reference(read);\n    made->base.{read_field} = read;\n    made->base.context = pipe;\n    made->base.buffer_offset = buffer_offset;\n    made->base.buffer_size = buffer_size;\n    made->key = key;\n    wc_hold(c->screen, &made->link, made);\n    return &made->base;\n}}\n",
                structure = this.structure,
                read_structure = read_counted.structure,
                read_c = c_counted(read),
                read_snake = crate::names::snake_case(read),
                read_field = this.holds.iter().find(|(_, held)| *held == read).map(|(field, _)| *field).ok_or_else(|| format!("{kind}: holds no {read}"))?,
                counted = c_counted(kind)
            )
        }
        // (Each object and each offset read once, from the first slot; the count past the bound is refused, and a count
        // with no list or no offsets: Mesa's drivers read both for every slot, llvmpipe_set_so_targets. Only the first
        // `count` of C's arrays are written, and only they are lent.)
        Served::BindTargets(kind, bound) => format!(
            "static void wc_{name}(struct pipe_context *pipe, unsigned count, struct {structure} **objects, const unsigned *offsets, enum mesa_prim output_prim)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (count > {bound} || (count && (!objects || !offsets)))\n        return;\n    uintptr_t keys[{bound}];\n    uint32_t copied[{bound}];\n    for (unsigned i = 0; i < count; i++) {{\n        keys[i] = objects[i] ? ((struct {counted} *)objects[i])->key : 0;\n        copied[i] = offsets[i];\n    }}\n    c->screen->table->{name}(c->screen->key, c->key, keys, copied, count, (uint32_t)output_prim);\n}}\n",
            structure = counted(kind)?.structure,
            counted = c_counted(kind)
        ),
        // (A structure of another form carries no program the driver owns: refused, nothing freed. A program of another
        // stage is the driver's too, and given back: p_state.h:300.)
        Served::MakeProgram(_, structure, stage, _) => {
            let (form, program) = PROGRAMS.iter().find(|(carrying, _, _)| *carrying == structure).map(|(_, form, program)| (*form, *program)).ok_or_else(|| format!("{structure}: carries no program"))?;
            format!(
                "static void *wc_{name}(struct pipe_context *pipe, const struct {structure} *state)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (!state || state->{form} != PIPE_SHADER_IR_NIR)\n        return NULL;\n    struct nir_shader *program = {program};\n    if (!program)\n        return NULL;\n    if (program->info.stage != {stage}) {{\n        ralloc_free(program);\n        return NULL;\n    }}\n    struct {flat} flat;\n    {flat}_from(state, &flat);\n    return (void *)c->screen->table->{name}(c->screen->key, c->key, program, flat);\n}}\n",
                flat = c_flat(structure)
            )
        }
        // (The slots past the bound are refused as the count past it: start_slot + count at most the bound.)
        Served::SetSlots(structure, bound) => format!(
            "static void wc_{name}(struct pipe_context *pipe, unsigned start_slot, unsigned count, const struct {structure} *states)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (count > {bound} || start_slot > {bound} - count || (count && !states))\n        return;\n    struct {flat} copied[{bound}];\n    for (unsigned i = 0; i < count; i++)\n        {flat}_from(&states[i], &copied[i]);\n    c->screen->table->{name}(c->screen->key, c->key, start_slot, copied, count);\n}}\n",
            flat = c_flat(structure)
        ),
        // (C's fence first: once the implementation made one, nothing can fail before C holds it. Mesa's old fence is let
        // go of before the new one is given, p_context.h:832.)
        Served::Fence(FenceCall::Flush) => format!(
            "static void wc_{name}(struct pipe_context *pipe, struct pipe_fence_handle **fence, unsigned flags)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    struct wc_screen *s = c->screen;\n    struct wc_fence *made = fence ? wc_calloc(1, sizeof *made) : NULL;\n    const uintptr_t key = s->table->{name}(s->key, c->key, made != NULL, (uint32_t)flags);\n    if (!fence)\n        return;\n    wc_fence_reference(&s->base, fence, NULL);\n    if (!key) {{\n        free(made);\n        return;\n    }}\n    made->count = 1;\n    made->key = key;\n    wc_hold(s, &made->link, made);\n    *fence = (struct pipe_fence_handle *)made;\n}}\n"
        ),
        // (`*ptr` set to `fence`, as a driver's fence_reference sets it: the fence given one more first, so a fence set to
        // itself is never let go; the old one less, at zero its handle let go, then C's fence freed.)
        Served::Fence(FenceCall::Reference) => format!(
            "static void wc_{name}(struct pipe_screen *screen, struct pipe_fence_handle **ptr, struct pipe_fence_handle *fence)\n{{\n    struct wc_screen *s = (struct wc_screen *)screen;\n    if (!ptr)\n        return;\n    struct wc_fence *old = (struct wc_fence *)*ptr, *given = (struct wc_fence *)fence;\n    if (given)\n        __atomic_add_fetch(&given->count, 1, __ATOMIC_ACQ_REL);\n    if (old && __atomic_sub_fetch(&old->count, 1, __ATOMIC_ACQ_REL) == 0) {{\n        s->table->{name}(s->key, 0, old->key);\n        wc_let_go(s, &old->link);\n    }}\n    *ptr = fence;\n}}\n"
        ),
        Served::Fence(FenceCall::Finish) => format!(
            "static bool wc_{name}(struct pipe_screen *screen, struct pipe_context *ctx, struct pipe_fence_handle *fence, uint64_t timeout)\n{{\n    struct wc_screen *s = (struct wc_screen *)screen;\n    if (!fence)\n        return false;\n    return s->table->{name}(s->key, ctx ? ((struct wc_context *)ctx)->key : 0, ((struct wc_fence *)fence)->key, timeout) != 0;\n}}\n"
        ),
        // (A query's address is its key. A result is read only into serve.c's own union, copied to Mesa's where ready.)
        Served::Query(call) => match call {
            QueryCall::Create => format!("static struct pipe_query *wc_{name}(struct pipe_context *pipe, unsigned query_type, unsigned index)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    return (struct pipe_query *)c->screen->table->{name}(c->screen->key, c->key, query_type, index);\n}}\n"),
            QueryCall::Destroy => format!("static void wc_{name}(struct pipe_context *pipe, struct pipe_query *q)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    c->screen->table->{name}(c->screen->key, c->key, (uintptr_t)q);\n}}\n"),
            QueryCall::Begin | QueryCall::End => format!("static bool wc_{name}(struct pipe_context *pipe, struct pipe_query *q)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    return c->screen->table->{name}(c->screen->key, c->key, (uintptr_t)q) != 0;\n}}\n"),
            QueryCall::Result => format!("static bool wc_{name}(struct pipe_context *pipe, struct pipe_query *q, bool wait, union pipe_query_result *result)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (!result)\n        return false;\n    union pipe_query_result answer;\n    if (!c->screen->table->{name}(c->screen->key, c->key, (uintptr_t)q, wait, (uint8_t *)&answer, sizeof answer))\n        return false;\n    *result = answer;\n    return true;\n}}\n"),
            QueryCall::Condition => format!("static void wc_{name}(struct pipe_context *pipe, struct pipe_query *query, bool condition, enum pipe_render_cond_flag mode)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    c->screen->table->{name}(c->screen->key, c->key, (uintptr_t)query, condition, (uint32_t)mode);\n}}\n"),
        },
        // (Each object and structure must be given: Mesa passes each (p_context.h); an object is named by its key.)
        Served::Reads(args) | Served::Asks(args) => {
            let screen = structure == "pipe_screen";
            let mut params = String::new();
            let mut needed = Vec::new();
            let mut copies = String::new();
            let mut passed = Vec::new();
            let mut freed = String::new();
            for arg in args {
                match arg {
                    Arg::Object(name, kind) => {
                        let _ = write!(params, ", struct {} *{name}", counted(kind)?.structure);
                        needed.push(format!("!{name}"));
                        passed.push(format!("((struct {} *){name})->key", c_counted(kind)));
                    }
                    Arg::Number(name) => {
                        let _ = write!(params, ", unsigned {name}");
                        passed.push((*name).to_string());
                    }
                    Arg::Structure(name, structure, declared) => {
                        let _ = write!(params, ", {}struct {structure} *{name}", declared.qualifier());
                        needed.push(format!("!{name}"));
                        let flat = c_flat(structure);
                        let _ = writeln!(copies, "    struct {flat} flat_{name};\n    {flat}_from({name}, &flat_{name});");
                        passed.push(format!("flat_{name}"));
                    }
                    Arg::Value(name, _) => {
                        let _ = write!(params, ", unsigned {name}");
                        passed.push(format!("(uint32_t){name}"));
                    }
                    Arg::Enumerated(name, c_type, _) => {
                        let _ = write!(params, ", {c_type} {name}");
                        passed.push(format!("(uint32_t){name}"));
                    }
                    Arg::SignedEnumerated(name, c_type, _) => {
                        let _ = write!(params, ", {c_type} {name}");
                        passed.push(format!("(int32_t){name}"));
                    }
                    Arg::Byte(name) => {
                        let _ = write!(params, ", uint8_t {name}");
                        passed.push((*name).to_string());
                    }
                    // (C converts a `bool` to 0 or 1.)
                    Arg::Flag(name) => {
                        let _ = write!(params, ", bool {name}");
                        passed.push(format!("(uint8_t){name}"));
                    }
                    Arg::Double(name) => {
                        let _ = write!(params, ", double {name}");
                        passed.push((*name).to_string());
                    }
                    // (None given is a structure of zeros, never read, beside the byte saying so.)
                    Arg::Given(name, structure) => {
                        let _ = write!(params, ", const struct {structure} *{name}");
                        let flat = c_flat(structure);
                        let _ = writeln!(copies, "    static const struct {structure} no_{name};\n    struct {flat} flat_{name};\n    {flat}_from({name} ? {name} : &no_{name}, &flat_{name});");
                        passed.push(format!("{name} != NULL, flat_{name}"));
                    }
                    // (As `Given`, then the memory its copy names, from its start, copied once: its address and its length read
                    // from C's copy, none where either is 0.)
                    Arg::GivenMemory(name, structure, field, size) => {
                        let _ = write!(params, ", const struct {structure} *{name}");
                        let flat = c_flat(structure);
                        let _ = writeln!(copies, "    static const struct {structure} no_{name};\n    struct {flat} flat_{name};\n    {flat}_from({name} ? {name} : &no_{name}, &flat_{name});\n    const uintptr_t {name}_{field}_length = flat_{name}.{field} ? (uintptr_t)flat_{name}.{size} : 0;\n    uint8_t *copied_{name}_{field} = NULL;\n    if ({name}_{field}_length) {{\n        copied_{name}_{field} = wc_calloc({name}_{field}_length, 1);\n        if (!copied_{name}_{field})\n            return;\n        memcpy(copied_{name}_{field}, (const void *)flat_{name}.{field}, {name}_{field}_length);\n    }}");
                        passed.push(format!("{name} != NULL, flat_{name}, copied_{name}_{field}, {name}_{field}_length"));
                        let _ = writeln!(freed, "    free(copied_{name}_{field});");
                    }
                    Arg::Color(name) => {
                        let _ = write!(params, ", const union pipe_color_union *{name}");
                        needed.push(format!("!{name}"));
                        passed.push(format!("{name}->ui[0], {name}->ui[1], {name}->ui[2], {name}->ui[3]"));
                    }
                    Arg::Bytes(length, bytes) => {
                        let _ = write!(params, ", unsigned {length}, const void *{bytes}");
                        needed.push(format!("({length} && !{bytes})"));
                        let _ = writeln!(copies, "    uint8_t *copied_{bytes} = NULL;\n    if ({length}) {{\n        copied_{bytes} = wc_calloc({length}, 1);\n        if (!copied_{bytes})\n            return;\n        memcpy(copied_{bytes}, {bytes}, {length});\n    }}");
                        passed.push(format!("copied_{bytes}, (uintptr_t){length}"));
                        let _ = writeln!(freed, "    free(copied_{bytes});");
                    }
                    Arg::Context(name) => {
                        let _ = write!(params, ", struct pipe_context *{name}");
                        passed.push(format!("{name} ? ((struct wc_context *){name})->key : 0"));
                    }
                    Arg::Handle(name) => {
                        let _ = write!(params, ", void *{name}");
                        passed.push(format!("(uint64_t)(uintptr_t){name}"));
                    }
                    // (After the box's copy, which an earlier argument made: the length is reckoned from it.)
                    Arg::BoxBytes(resource, area, bytes, stride, layer_stride) => {
                        let _ = write!(params, ", const void *{bytes}, unsigned {stride}, uintptr_t {layer_stride}");
                        let _ = writeln!(
                            copies,
                            "    if ((unsigned){resource}->format >= PIPE_FORMAT_COUNT)\n        return;\n    const struct util_format_description *{bytes}_format = util_format_description({resource}->format);\n    if (flat_{area}.width < 0 || flat_{area}.height < 0 || flat_{area}.depth < 0 || {stride} > INT32_MAX)\n        return;\n    _Static_assert(SIZE_MAX >= UINT64_MAX, \"a length of 64 bits fits a size_t\");\n    uint64_t {bytes}_length = 0;\n    if (flat_{area}.width && flat_{area}.height && flat_{area}.depth) {{\n        const uint64_t across = ((uint64_t)flat_{area}.width + {bytes}_format->block.width - 1) / {bytes}_format->block.width * ({bytes}_format->block.bits / 8 ? {bytes}_format->block.bits / 8 : 1);\n        const uint64_t rows = ((uint64_t)flat_{area}.height + {bytes}_format->block.height - 1) / {bytes}_format->block.height;\n        if (__builtin_mul_overflow((uint64_t)flat_{area}.depth - 1, (uint64_t){layer_stride}, &{bytes}_length) || __builtin_add_overflow({bytes}_length, (rows - 1) * (uint64_t){stride}, &{bytes}_length) ||\n            __builtin_add_overflow({bytes}_length, across, &{bytes}_length))\n            return;\n    }}\n    if ({bytes}_length && !{bytes})\n        return;\n    uint8_t *copied_{bytes} = NULL;\n    if ({bytes}_length) {{\n        copied_{bytes} = wc_calloc((size_t){bytes}_length, 1);\n        if (!copied_{bytes})\n            return;\n        memcpy(copied_{bytes}, {bytes}, (size_t){bytes}_length);\n    }}"
                        );
                        passed.push(format!("copied_{bytes}, (uintptr_t){bytes}_length, (uint32_t){stride}, (uint64_t){layer_stride}"));
                        let _ = writeln!(freed, "    free(copied_{bytes});");
                    }
                    // (None given is none copied; a count with none given is Mesa's way of binding none.)
                    Arg::GivenStructures(count, name, structure, declared) => {
                        let _ = write!(params, ", {}struct {structure} *{name}", declared.qualifier());
                        let flat = c_flat(structure);
                        let _ = writeln!(copies, "    struct {flat} *copied_{name} = NULL;\n    if ({name} && {count}) {{\n        copied_{name} = wc_calloc({count}, sizeof *copied_{name});\n        if (!copied_{name})\n            return;\n        for (unsigned i = 0; i < {count}; i++)\n            {flat}_from(&{name}[i], &copied_{name}[i]);\n    }}");
                        passed.push(format!("{name} != NULL, copied_{name}"));
                        let _ = writeln!(freed, "    free(copied_{name});");
                    }
                    Arg::Structures(count, name, structure, declared) => {
                        let _ = write!(params, ", unsigned {count}, {}struct {structure} *{name}", declared.qualifier());
                        needed.push(format!("({count} && !{name})"));
                        let flat = c_flat(structure);
                        let _ = writeln!(copies, "    struct {flat} *copied_{name} = NULL;\n    if ({count}) {{\n        copied_{name} = wc_calloc({count}, sizeof *copied_{name});\n        if (!copied_{name})\n            return;\n        for (unsigned i = 0; i < {count}; i++)\n            {flat}_from(&{name}[i], &copied_{name}[i]);\n    }}");
                        passed.push(format!("copied_{name}, (uintptr_t){count}"));
                        let _ = writeln!(freed, "    free(copied_{name});");
                    }
                }
            }
            let refused = if needed.is_empty() { String::new() } else { format!("    if ({})\n        return;\n", needed.join(" || ")) };
            // (A call that answers: Mesa is given false where C refuses, and true where Rust answers 2.)
            if let Served::Asks(_) = how {
                let (refused, copies) = (refused.replace("return;", "return false;"), copies.replace("return;", "return false;"));
                let (receiver, table) = if screen { ("struct pipe_screen *screen", "    struct wc_screen *s = (struct wc_screen *)screen;\n") } else { ("struct pipe_context *pipe", "    struct wc_context *c = (struct wc_context *)pipe;\n") };
                let call = if screen { format!("s->table->{name}(s->key, 0, {})", passed.join(", ")) } else { format!("c->screen->table->{name}(c->screen->key, c->key, {})", passed.join(", ")) };
                return Ok(format!("static bool wc_{name}({receiver}{params})\n{{\n{table}{refused}{copies}    const uint8_t answer = {call};\n{freed}    return answer == 2;\n}}\n"));
            }
            if screen {
                format!(
                    "static void wc_{name}(struct pipe_screen *screen{params})\n{{\n    struct wc_screen *s = (struct wc_screen *)screen;\n{refused}{copies}    s->table->{name}(s->key, 0, {});\n{freed}}}\n",
                    passed.join(", ")
                )
            } else {
                format!(
                    "static void wc_{name}(struct pipe_context *pipe{params})\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n{refused}{copies}    c->screen->table->{name}(c->screen->key, c->key, {});\n{freed}}}\n",
                    passed.join(", ")
                )
            }
        }
        // (Each input copied once before C reads it, every decision made from the copies. Index sizes of p_state.h:870;
        // user indices need an address (p_state.h:896), held only where the draw is indexed. An end, start + count,
        // past 32 bits is refused: indices and vertices are numbered in 32 bits. No indices read, or no draws, refused.)
        Served::Draw => {
            let [info, indirect, draw] = DRAW_STRUCTURES;
            format!(
                "static void wc_{name}(struct pipe_context *pipe, const struct {info} *info, unsigned drawid_offset, const struct {indirect} *indirect, const struct {draw} *draws, unsigned num_draws)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (!info || !draws || !num_draws)\n        return;\n    struct {flat_info} flat_info;\n    {flat_info}_from(info, &flat_info);\n    const unsigned size = flat_info.index_size;\n    if (size != 0 && size != 1 && size != 2 && size != 4)\n        return;\n    if (flat_info.has_user_indices && !flat_info.index.user)\n        return;\n    struct {flat_draw} *flat_draws = wc_calloc(num_draws, sizeof *flat_draws);\n    if (!flat_draws)\n        return;\n    uint32_t furthest = 0;\n    for (unsigned i = 0; i < num_draws; i++) {{\n        {flat_draw}_from(&draws[i], &flat_draws[i]);\n        uint32_t end;\n        if (__builtin_add_overflow(flat_draws[i].start, flat_draws[i].count, &end)) {{\n            free(flat_draws);\n            return;\n        }}\n        if (end > furthest)\n            furthest = end;\n    }}\n    /* (At most 4 bytes times 2^32 - 1: no wrap in a size_t of 64 bits, which the static assertion above holds.) */\n    const size_t index_bytes = flat_info.has_user_indices ? (size_t)furthest * size : 0;\n    if (flat_info.has_user_indices && !index_bytes) {{\n        free(flat_draws);\n        return;\n    }}\n    uint8_t *indices = NULL;\n    if (index_bytes) {{\n        indices = wc_calloc(index_bytes, 1);\n        if (!indices) {{\n            free(flat_draws);\n            return;\n        }}\n        memcpy(indices, (const void *)flat_info.index.user, index_bytes);\n    }}\n    /* (A direct draw's indirect copy is that of a structure of zeros: it names nothing.) */\n    static const struct {indirect} no_indirect;\n    struct {flat_indirect} flat_indirect;\n    {flat_indirect}_from(indirect ? indirect : &no_indirect, &flat_indirect);\n    c->screen->table->{name}(c->screen->key, c->key, flat_info, drawid_offset, indirect != NULL, flat_indirect, flat_draws, num_draws, indices, index_bytes);\n    free(indices);\n    free(flat_draws);\n}}\n",
                flat_info = c_flat(info),
                flat_indirect = c_flat(indirect),
                flat_draw = c_flat(draw)
            )
        }
        // (Mesa always asks the transfer back, u_inlines.h:530; none asked, or no box, maps nothing; no resource is key 0, which
        // Rust holds none of. The transfer helper reads the resource and the box before it calls its table's map,
        // u_transfer_helper.c:370 to 372, so that map has no guard of them.)
        Served::Map => format!(
            "static void *wc_{name}(struct pipe_context *pipe, struct pipe_resource *resource, unsigned level, unsigned usage, const struct pipe_box *box, struct pipe_transfer **out_transfer)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (!out_transfer)\n        return NULL;\n    *out_transfer = NULL;\n    /* Mesa is lent a copy of the implementation's bytes, which reach it only at a flush or an unmap: a persistent or a\n     * coherent mapping, whose bytes both sides read and write while it is mapped, is refused. */\n    if (usage & (PIPE_MAP_PERSISTENT | PIPE_MAP_COHERENT))\n        return NULL;\n{}    struct {flat} flat_box;\n    {flat}_from(box, &flat_box);\n    const struct wc_lent lent = c->screen->table->{name}(c->screen->key, c->key, wc_key_of_resource(resource), level, usage, flat_box);\n    return wc_lend(c, lent, resource, level, usage, box, out_transfer);\n}}\n",
            if structure == "u_transfer_vtbl" { "" } else { "    if (!box)\n        return NULL;\n" },
            flat = c_flat(MAPPED_STRUCTURES[0])
        ),
        // (The transfer helper reads the transfer before it calls its table's unmap, u_transfer_helper.c:677, so that unmap
        // has no guard of it.)
        Served::Unmap => format!(
            "static void wc_{name}(struct pipe_context *pipe, struct pipe_transfer *transfer)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n{}    struct wc_transfer *t = (struct wc_transfer *)transfer;\n    /* The lent bytes copied into C's own once: Mesa may still write the lent ones. */\n    memcpy(t->bytes + t->length, t->bytes, t->length);\n    if (c->screen->table->{name}(c->screen->key, c->key, t->key, t->bytes + t->length, t->length)) {{\n        struct pipe_resource *resource = t->base.resource;\n        wc_let_go(c->screen, &t->link);\n        wc_resource_unreference(&c->screen->base, resource);\n    }}\n}}\n",
            if structure == "u_transfer_vtbl" { "" } else { "    if (!transfer)\n        return;\n" }
        ),
        // (Only the transfer helper calls it, which reads the transfer first, u_transfer_helper.c:647, and passes the box on
        // unread, :666.)
        Served::FlushRegion => format!(
            "static void wc_{name}(struct pipe_context *pipe, struct pipe_transfer *transfer, const struct pipe_box *box)\n{{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (!box)\n        return;\n    struct wc_transfer *t = (struct wc_transfer *)transfer;\n    /* The lent bytes copied into an allocation of C's own once: Mesa may still write the lent ones. */\n    uint8_t *written = wc_calloc(t->length, 1);\n    if (!written)\n        return;\n    memcpy(written, t->bytes, t->length);\n    struct {flat} flat_box;\n    {flat}_from(box, &flat_box);\n    c->screen->table->{name}(c->screen->key, c->key, t->key, written, t->length, flat_box);\n    free(written);\n}}\n",
            flat = c_flat(MAPPED_STRUCTURES[0])
        ),
    })
}

/// serve.c's transfer and how it lends a mapping: Mesa's `pipe_transfer`, the key of the glue's mapping and the bytes, in
/// one allocation: the `length` lent to Mesa, then `length` of C's own, into which the lent bytes are copied before Rust
/// reads them (an unmap's copy, so that an unmap never needs an allocation). `wc_lend` makes it from what a map's entry
/// answered: Rust copies the implementation's bytes into the lent ones, or, where C could not allocate, gives the mapping
/// back at once; C holds a reference of the resource until the unmap, and the transfer is in the screen's list, so one
/// Mesa leaves mapped is freed at the screen's end.
const MAPPING_C: &str = "/* A mapping lent to Mesa: Mesa's transfer, the key of the glue's mapping, how many bytes are lent, and the bytes: those\n * lent, then as many of C's own. */\nstruct wc_transfer {\n    struct pipe_transfer base;\n    uintptr_t key;\n    size_t length;\n    struct wc_link link;\n    uint8_t bytes[];\n};\n\n_Static_assert(sizeof(struct wc_transfer) % 2 == 0, \"a transfer is a whole number of pairs of bytes\");\n\n/* The bytes of a mapping Rust holds (`lent`, key 0 for none), lent to Mesa through a transfer of C's; NULL where none is\n * made or C could not allocate (Rust then gives the mapping back). */\nstatic void *wc_lend(struct wc_context *c, struct wc_lent lent, struct pipe_resource *resource, unsigned level, unsigned usage, const struct pipe_box *box, struct pipe_transfer **out_transfer)\n{\n    if (!lent.key)\n        return NULL;\n    /* The transfer and twice the bytes, asked as pairs of bytes so that calloc checks the product: the count cannot wrap,\n     * since Rust's bytes are at most isize::MAX, half a size_t (the transfer's size is even: the assertion above). */\n    struct wc_transfer *t = wc_calloc(lent.length + sizeof *t / 2, 2);\n    /* (Rust answers 1 only where it was given bytes.) */\n    const uint8_t copied = c->screen->table->mapped_bytes(c->screen->key, c->key, lent.key, t ? t->bytes : NULL, lent.length);\n    if (!copied) {\n        free(t);\n        return NULL;\n    }\n    t->key = lent.key;\n    t->length = lent.length;\n    wc_resource_reference(resource);\n    t->base.resource = resource;\n    t->base.level = level;\n    t->base.usage = usage;\n    t->base.box = *box;\n    t->base.stride = lent.stride;\n    t->base.layer_stride = lent.layer_stride;\n    wc_hold(c->screen, &t->link, t);\n    *out_transfer = &t->base;\n    return t->bytes;\n}\n";

/// The mapping's own table entry (`mapped_bytes`), in Rust's table after the capabilities'.
const MAPPED_TABLE_RUST: &str = "    /// A mapping's bytes copied into those C lends Mesa, once, or, for none, the mapping given back at once.\n    mapped_bytes: extern \"C\" fn(usize, usize, usize, *mut u8, usize) -> u8,\n";
const MAPPED_TABLE_C: &str = "    uint8_t (*mapped_bytes)(uintptr_t screen, uintptr_t context, uintptr_t mapping, uint8_t *bytes, uintptr_t length);\n";

/// serve.rs's `Lent`, `HeldMapping` and `mapped_bytes`.
const MAPPED_RUST: &str = "/// What a map's entry answers C: the key of the glue's mapping (0 for none), how many bytes it lends and the strides, as\n/// serve.c's `struct wc_lent`.\n#[repr(C)]\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Lent {\n    /// The mapping's key; 0 for none.\n    pub key: usize,\n    /// How many bytes are lent.\n    pub length: usize,\n    /// Bytes from one row to the next.\n    pub stride: u32,\n    /// Bytes from one layer to the next.\n    pub layer_stride: u64,\n}\n\nimpl Lent {\n    /// No mapping.\n    pub const NONE: Lent = Lent { key: 0, length: 0, stride: 0, layer_stride: 0 };\n}\n\n/// A mapping Mesa holds, by key: the implementation's mapping, its bytes until C has copied them, their length, and\n/// whether the transfer helper's map made it (it goes back by the unmap of the map that made it).\npub struct HeldMapping<G: Gallium> {\n    /// The implementation's mapping.\n    pub mapping: G::Mapping,\n    /// The implementation's bytes, until C has them.\n    pub bytes: Option<Vec<u8>>,\n    /// How many bytes are lent.\n    pub length: usize,\n    /// Whether the transfer helper's `transfer_map` made it (else `buffer_map`).\n    pub helper: bool,\n}\n\n/// A mapping's bytes copied into those C lends Mesa (`bytes`, `length` of them), once; or, where C gives none (it could\n/// not allocate), the mapping given back at once by the unmap of the map that made it, with its bytes unchanged. 1 where\n/// the bytes were copied; 0 where they were not, or the key is not held, or the bytes were copied before.\nextern \"C\" fn mapped_bytes<G: Servable>(screen: usize, context: usize, mapping: usize, bytes: *mut u8, length: usize) -> u8 {\n    registry::guarded(0, || {\n        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };\n        let Some(context) = served.contexts.get(context) else { return 0 };\n        let Some(held) = served.mappings.take(mapping) else { return 0 };\n        let mut held = held.into_inner();\n        let Some(given) = held.bytes.take() else {\n            served.mappings.put(mapping, held);\n            return 0;\n        };\n        if bytes.is_null() || length != given.len() {\n            if held.helper {\n                context.helper_transfer_unmap(held.mapping, &given);\n            } else {\n                context.buffer_unmap(held.mapping, &given);\n            }\n            return 0;\n        }\n        #[expect(unsafe_code, reason = \"serve.c's wc_lend passes its own allocation of `length` bytes, not yet lent to Mesa, written by nothing else until this entry returns\")]\n        // SAFETY: the pointer and the length are those of serve.c's allocation, live for this call; `given` has that length.\n        unsafe {\n            core::ptr::copy_nonoverlapping(given.as_ptr(), bytes, length);\n        }\n        served.mappings.put(mapping, held);\n        1\n    })\n}\n\n";

/// The static assertions of serve.c that draw_vbo's lengths cannot wrap a size_t.
///
/// The user indices are at most 4 bytes (the largest index size) times the largest end of a draw in 32 bits; the list
/// is at most a count of 32 bits of flat draws.
const DRAW_ASSERTION_C: &str = "/* The indices draw_vbo copies are at most 4 bytes (the largest index size) times the largest end of a draw (2^32 - 1). */\n_Static_assert(SIZE_MAX / 4 >= UINT32_MAX, \"draw_vbo's length of user indices fits a size_t\");\n/* Its list is at most 2^32 - 1 draws (a count of 32 bits) of its flat draw each. */\n_Static_assert(SIZE_MAX / sizeof(struct wc_flat_pipe_draw_start_count_bias) >= UINT32_MAX, \"draw_vbo's list of draws fits a size_t\");\n";

/// The allocations of serve.c, each through `wc_calloc`, which a test can ask to refuse as if out of memory.
///
/// `wc_gallium_refuse_allocation`: each refused leaves nothing and gives Mesa none. Its count and size are kept
/// (`wc_gallium_refused_count`, `_size`), so a test states a length past 32 bits asked in full.
const ALLOCATION_C: &str = "/* The allocation a test asked refused (wc_gallium_refuse_allocation), counted down to it on this thread; negative for none.\n * Every allocation of serve.c goes through wc_calloc. */\nstatic _Thread_local int64_t wc_refused_allocation = -1;\n\n/* The count and the size the refused allocation asked for on this thread, so a test can state the length asked in full;\n * the count 0 from the test's last ask until one is refused (so their product is 0). */\nstatic _Thread_local size_t wc_refused_count;\nstatic _Thread_local size_t wc_refused_size;\n\nvoid wc_gallium_refuse_allocation(int64_t count);\nsize_t wc_gallium_refused_count(void);\nsize_t wc_gallium_refused_size(void);\n\n/* Asks for serve.c's allocation `count` from now on this thread (0: the next) to be refused and the others made; a\n * negative count refuses none. Either way no allocation has been refused since. */\nvoid wc_gallium_refuse_allocation(int64_t count)\n{\n    wc_refused_allocation = count;\n    wc_refused_count = 0;\n}\n\n/* The count the allocation refused since the last ask asked for; 0 for none. */\nsize_t wc_gallium_refused_count(void)\n{\n    return wc_refused_count;\n}\n\n/* The size of each of that count. */\nsize_t wc_gallium_refused_size(void)\n{\n    return wc_refused_size;\n}\n\nstatic void *wc_calloc(size_t count, size_t size)\n{\n    if (wc_refused_allocation >= 0 && wc_refused_allocation-- == 0) {\n        wc_refused_count = count;\n        wc_refused_size = size;\n        return NULL;\n    }\n    return calloc(count, size);\n}\n";

/// serve.c's list of what a screen holds of C's: each context and resource made is put in it, taken out and freed when
/// let go of, and those Mesa left behind are freed at the screen's end (after Rust has ended their objects).
const HELD_C: &str = "static void wc_held_lock(struct wc_screen *s)\n{\n    while (atomic_flag_test_and_set_explicit(&s->held_lock, memory_order_acquire))\n        ;\n}\n\nstatic void wc_held_unlock(struct wc_screen *s)\n{\n    atomic_flag_clear_explicit(&s->held_lock, memory_order_release);\n}\n\n/* Puts `link`, of the allocation `whole`, in the screen's list. */\nstatic void wc_hold(struct wc_screen *s, struct wc_link *link, void *whole)\n{\n    link->whole = whole;\n    wc_held_lock(s);\n    link->prev = &s->held;\n    link->next = s->held.next;\n    s->held.next->prev = link;\n    s->held.next = link;\n    wc_held_unlock(s);\n}\n\n/* Takes `link` out of the screen's list and frees its allocation. */\nstatic void wc_let_go(struct wc_screen *s, struct wc_link *link)\n{\n    wc_held_lock(s);\n    link->prev->next = link->next;\n    link->next->prev = link->prev;\n    wc_held_unlock(s);\n    free(link->whole);\n}\n\n/* How many objects of C's the screen at `address` holds (for the tests: one let go of is held no longer). */\nsize_t wc_gallium_held(uintptr_t address);\n\nsize_t wc_gallium_held(uintptr_t address)\n{\n    struct wc_screen *s = (struct wc_screen *)address;\n    size_t count = 0;\n    wc_held_lock(s);\n    for (const struct wc_link *link = s->held.next; link != &s->held; link = link->next)\n        count++;\n    wc_held_unlock(s);\n    return count;\n}\n\n/* Frees everything the screen still holds (what Mesa left behind), at its end. */\nstatic void wc_let_go_all(struct wc_screen *s)\n{\n    while (s->held.next != &s->held)\n        wc_let_go(s, s->held.next);\n}\n";

/// The part of Mesa's counts serve.c keeps.
///
/// One more (`wc_*_reference`) for a kind another holds; one less (`wc_*_unreference`) for those and for a kind a
/// pointer lets go of, the last letting the object go through the kind's release. Atomic where Mesa counts atomically.
fn counts_c() -> Result<String, String> {
    let mut out = String::new();
    for counted in COUNTED_HELD {
        let held = COUNTED_HELD.iter().any(|other| other.holds.iter().any(|(_, kind)| *kind == counted.kind));
        let unreferenced = held || SLICE.iter().any(|(_, _, how)| matches!(how, Served::Unreference(kind) if *kind == counted.kind));
        let (kind, structure, snake) = (counted.kind, counted.structure, crate::names::snake_case(counted.kind));
        let (more, less) = if counted.atomic {
            ("__atomic_add_fetch(&object->reference.count, 1, __ATOMIC_ACQ_REL)", "__atomic_sub_fetch(&object->reference.count, 1, __ATOMIC_ACQ_REL) == 0")
        } else {
            ("object->reference.count++", "--object->reference.count == 0")
        };
        if held {
            let _ = writeln!(out, "/* Mesa's count of a {kind} one more: a reference an object of C's holds. */\nstatic void wc_{snake}_reference(struct {structure} *object)\n{{\n    {more};\n}}\n");
        }
        if unreferenced {
            let release = SLICE.iter().find(|(_, _, how)| matches!(how, Served::Release(released, _) if *released == kind)).map(|(structure, pointer, _)| entry_name(structure, pointer)).ok_or_else(|| format!("{kind}: let go of, but no release served"))?;
            let owner = if counted.by_context { "struct pipe_context *owner" } else { "struct pipe_screen *owner" };
            let _ = writeln!(out, "/* Mesa's count of a {kind} one less; at zero it is let go of as Mesa's last reference does. */\nstatic void wc_{snake}_unreference({owner}, struct {structure} *object)\n{{\n    if ({less})\n        wc_{release}(owner, object);\n}}\n");
        }
    }
    Ok(out)
}

/// The table's entries for the screen's capabilities (G5): Rust's, then C's.
const CAPS_TABLE_RUST: &str = "    /// `pipe_screen.shader_caps`, by stage.\n    shader_caps: extern \"C\" fn(usize, usize, i32) -> FlatShaderCaps,\n    /// `pipe_screen.caps`, with the two values Mesa computes from the stages' capabilities.\n    caps: extern \"C\" fn(usize, usize, u32, u8) -> FlatCaps,\n    /// `pipe_screen.compute_caps`.\n    compute_caps: extern \"C\" fn(usize, usize) -> FlatComputeCaps,\n";
const CAPS_TABLE_C: &str = "    struct wc_flat_pipe_shader_caps (*shader_caps)(uintptr_t screen, uintptr_t context, int32_t stage);\n    struct wc_flat_pipe_caps (*caps)(uintptr_t screen, uintptr_t context, uint32_t constant_buffer0_size, uint8_t hardware_select);\n    struct wc_flat_pipe_compute_caps (*compute_caps)(uintptr_t screen, uintptr_t context);\n";

/// The Rust entries of the screen's capabilities: each starts from Mesa's defaults (the trait's `Default`, which the
/// direct crate's test compares with what u_init_pipe_screen_caps writes) and hands them to the implementation.
const CAPS_RUST: &str = "/// Mesa's `pipe_screen.shader_caps[stage]`, asked once by serve.c while it makes the screen: zero (Mesa sets no default)\n/// as the implementation changes it; zero where the implementation panics.\nextern \"C\" fn shader_caps<G: Servable>(screen: usize, _context: usize, stage: i32) -> FlatShaderCaps {\n    registry::guarded(FlatShaderCaps::of(&wcontainers_gallium::ShaderCaps::default()), || {\n        let mut caps = wcontainers_gallium::ShaderCaps::default();\n        if let Some(served) = registry::screen::<Served<G>>(screen) {\n            served.screen.shader_caps(values::MesaShaderStage(stage), &mut caps);\n        }\n        FlatShaderCaps::of(&caps)\n    })\n}\n\n/// Mesa's `pipe_screen.caps`, asked once by serve.c after the stages': Mesa's defaults (u_init_pipe_screen_caps's), with\n/// the two it computes from the stages' capabilities (the fragment stage's first constant buffer's size; the\n/// geometry stage's indirect addressing and storage buffers, for selection by a hardware geometry program), as the\n/// implementation changes them; those defaults where it panics. Mesa's MESA_HW_ACCEL_SELECT is not read: selection is\n/// as Mesa's default.\nextern \"C\" fn caps<G: Servable>(screen: usize, _context: usize, constant_buffer0_size: u32, hardware_select: u8) -> FlatCaps {\n    let defaults = || wcontainers_gallium::Caps { max_constant_buffer_size: constant_buffer0_size, hardware_gl_select: hardware_select != 0, ..wcontainers_gallium::Caps::default() };\n    registry::guarded(FlatCaps::of(&defaults()), || {\n        let mut caps = defaults();\n        if let Some(served) = registry::screen::<Served<G>>(screen) {\n            served.screen.caps(&mut caps);\n        }\n        FlatCaps::of(&caps)\n    })\n}\n\n/// Mesa's `pipe_screen.compute_caps`, asked once by serve.c.\n///\n/// Zero (Mesa sets no default) as the implementation changes it; zero where the implementation panics.\nextern \"C\" fn compute_caps<G: Servable>(screen: usize, _context: usize) -> FlatComputeCaps {\n    registry::guarded(FlatComputeCaps::of(&wcontainers_gallium::ComputeCaps::default()), || {\n        let mut caps = wcontainers_gallium::ComputeCaps::default();\n        if let Some(served) = registry::screen::<Served<G>>(screen) {\n            served.screen.compute_caps(&mut caps);\n        }\n        FlatComputeCaps::of(&caps)\n    })\n}\n\n";

/// serve.c's part of making the screen: the capabilities written into Mesa's screen (its const fields, which a driver
/// fills once), each stage's first, as u_init_pipe_screen_caps reads them.
const CAPS_C: &str = "    for (int32_t stage = 0; stage < MESA_SHADER_MESH_STAGES; stage++) {\n        const struct wc_flat_pipe_shader_caps flat = table->shader_caps(key, 0, stage);\n        wc_flat_pipe_shader_caps_to(&flat, (struct pipe_shader_caps *)&screen->shader_caps[stage]);\n    }\n    const struct pipe_shader_caps *geometry = &screen->shader_caps[MESA_SHADER_GEOMETRY];\n    const struct wc_flat_pipe_caps caps = table->caps(key, 0, screen->shader_caps[MESA_SHADER_FRAGMENT].max_const_buffer0_size, geometry->indirect_temp_addr && geometry->max_shader_buffers);\n    wc_flat_pipe_caps_to(&caps, (struct pipe_caps *)&screen->caps);\n    const struct wc_flat_pipe_compute_caps compute = table->compute_caps(key, 0);\n    wc_flat_pipe_compute_caps_to(&compute, (struct pipe_compute_caps *)&screen->compute_caps);\n";

/// The unit tests of serve.rs, calling the entries directly.
///
/// A destroy of a key not held (serve.c passes one only after a destroy of the same object, or racing it) answers that
/// nothing was live; the capabilities of a panicking implementation are Mesa's defaults; a screen ends what Mesa left.
const UNIT_TESTS: &str = "\n#[cfg(test)]\nmod tests {\n    use std::sync::Arc;\n\n    use wcontainers_gallium_recording::{Drops, Recording, RecordingContext};\n\n    use super::{Served, caps, compute_caps, context_create, context_destroy, create_sampler_view, get_device_reset_status, get_device_vendor, get_name, get_timestamp, get_vendor, is_format_supported, resource_create, resource_destroy, sampler_view_destroy, screen_destroy, set_framebuffer_state, set_sampler_views, shader_caps};\n    use crate::flat::{FlatCaps, FlatComputeCaps, FlatFramebufferState, FlatReference, FlatSamplerViewTemplate, FlatSamplerViewU, FlatSamplerViewUBuf, FlatSamplerViewUTex, FlatShaderCaps, FlatSurface, FlatTex2dFromBuf};\n    use crate::held::{Keys, ObjectKind};\n    use crate::registry;\n\n    /// A key no call handed out.\n    const NEVER_HANDED_OUT: usize = usize::MAX;\n\n    /// The bytes C keeps of a name.\n    ///\n    /// All of a short one (a zero byte in it too), at most BYTES of a long one; zero after them.\n    #[test]\n    fn bytes_kept_within_their_room() {\n        let mut short = [0; super::BYTES];\n        short[..6].copy_from_slice(b\"na\\0me!\");\n        assert_eq!(super::Bytes::of(b\"na\\0me!\").bytes, short);\n        assert_eq!(super::Bytes::of(&[b'x'; super::BYTES + 1]).bytes, [b'x'; super::BYTES]);\n        assert_eq!(super::Bytes::of(&[]).bytes, [0; super::BYTES]);\n    }\n\n    /// A destroy of a key not held answers 0 (nothing live; C frees nothing) and reaches no implementation.\n    ///\n    /// A context's on a screen being served, a screen's; the screen's own destroy then answers 1 and reaches its\n    /// implementation once.\n    #[test]\n    fn a_destroy_of_a_key_not_held_answers_nothing_live() {\n        let recording = Recording::new();\n        let log = Arc::clone(&recording.log);\n        let key = registry::keep_screen(Arc::new(Served::new(recording)));\n        assert_eq!(context_destroy::<Recording>(key, NEVER_HANDED_OUT), 0, \"a context's destroy of a key not held\");\n        assert_eq!(screen_destroy::<Recording>(NEVER_HANDED_OUT, 0), 0, \"a screen's destroy of a key not held\");\n        assert_eq!(screen_destroy::<Recording>(key, 0), 1, \"the screen's own destroy\");\n        assert_eq!(log.calls(), [\"destroy\"], \"the implementation received the screen's destroy alone\");\n        assert_eq!(log.alive(), 0, \"the screen died with its destroy\");\n    }\n\n    /// An implementation whose every capability call panics leaves Mesa's defaults.\n    ///\n    /// Each stage's and the compute capabilities zero (Mesa sets none), the screen's the trait's defaults\n    /// (u_init_pipe_screen_caps's, which `caps_are_mesas_defaults` holds them to) with the two Mesa computes from\n    /// the stages' as serve.c passed them.\n    #[test]\n    fn capabilities_of_a_panicking_implementation_are_mesas_defaults() {\n        let recording = Recording::panicking(0, usize::MAX, Drops::Quiet);\n        let log = Arc::clone(&recording.log);\n        let key = registry::keep_screen(Arc::new(Served::new(recording)));\n        let zero_stage = FlatShaderCaps::of(&wcontainers_gallium::ShaderCaps::default());\n        assert_eq!(format!(\"{:?}\", shader_caps::<Recording>(key, 0, 1)), format!(\"{zero_stage:?}\"), \"a stage's capabilities\");\n        let defaults = FlatCaps::of(&wcontainers_gallium::Caps { max_constant_buffer_size: 4096, hardware_gl_select: true, ..wcontainers_gallium::Caps::default() });\n        assert_eq!(format!(\"{:?}\", caps::<Recording>(key, 0, 4096, 1)), format!(\"{defaults:?}\"), \"the screen's capabilities\");\n        let zero_compute = FlatComputeCaps::of(&wcontainers_gallium::ComputeCaps::default());\n        assert_eq!(format!(\"{:?}\", compute_caps::<Recording>(key, 0)), format!(\"{zero_compute:?}\"), \"the compute capabilities\");\n        assert_eq!(log.calls().len(), 3, \"each capability call reached the implementation\");\n        assert_eq!(log.panicked_calls(), 3, \"each capability call panicked\");\n        assert_eq!(screen_destroy::<Recording>(key, 0), 1, \"the screen's own destroy\");\n    }\n\n    /// A reader given a key not held answers its failure and reaches no implementation.\n    ///\n    /// The names of a screen not served are empty, a format of one unsupported; a context not held has timestamp 0 and a\n    /// reset of unknown cause.\n    #[test]\n    fn readers_of_keys_not_held_answer_their_failures() {\n        let recording = Recording::new();\n        let log = Arc::clone(&recording.log);\n        let key = registry::keep_screen(Arc::new(Served::new(recording)));\n        for (which, named) in [get_name::<Recording>, get_vendor::<Recording>, get_device_vendor::<Recording>].into_iter().enumerate() {\n            assert_eq!(named(NEVER_HANDED_OUT, 0).bytes, [0; super::BYTES], \"name {which} of a screen not served\");\n        }\n        assert_eq!(is_format_supported::<Recording>(NEVER_HANDED_OUT, 0, 1, 2, 3, 4, 5), 0, \"a format of a screen not served\");\n        assert_eq!(get_timestamp::<Recording>(key, NEVER_HANDED_OUT), 0, \"the timestamp of a context not held\");\n        assert_eq!(get_device_reset_status::<Recording>(key, NEVER_HANDED_OUT), wcontainers_gallium::values::ResetStatus::PIPE_UNKNOWN_CONTEXT_RESET.0, \"the reset status of a context not held\");\n        assert_eq!(get_timestamp::<Recording>(NEVER_HANDED_OUT, NEVER_HANDED_OUT), 0, \"the timestamp on a screen not served\");\n        assert_eq!(get_device_reset_status::<Recording>(NEVER_HANDED_OUT, NEVER_HANDED_OUT), wcontainers_gallium::values::ResetStatus::PIPE_UNKNOWN_CONTEXT_RESET.0, \"the reset status on a screen not served\");\n        assert!(log.calls().is_empty(), \"no implementation reached: {:?}\", log.calls());\n        assert_eq!(screen_destroy::<Recording>(key, 0), 1, \"the screen's own destroy\");\n    }\n\n    /// Each way a resource's entry refuses, and its one release, as C relies on them.\n    ///\n    /// A resource let go of by a key not held answers 0 (nothing live; C frees nothing), and one asked of a screen not\n    /// served, or from a template with a bit-field past its width (as C cannot pass it), is none (0). A resource made is\n    /// let go of once: its key answers 1, then 0, and the resource ends with the glue's handle.\n    #[test]\n    fn resources_let_go_once() {\n        let recording = Recording::new();\n        let log = Arc::clone(&recording.log);\n        let key = registry::keep_screen(Arc::new(Served::new(recording)));\n        assert_eq!(resource_destroy::<Recording>(key, 0, NEVER_HANDED_OUT), 0, \"a resource of a key not held\");\n        assert_eq!(resource_destroy::<Recording>(NEVER_HANDED_OUT, 0, NEVER_HANDED_OUT), 0, \"a resource on a screen not served\");\n        let template = crate::flat::FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 };\n        assert_eq!(resource_create::<Recording>(NEVER_HANDED_OUT, 0, template), 0, \"a resource asked of a screen not served\");\n        let past = [crate::flat::FlatResourceTemplate { format: 1 << 16, ..template }, crate::flat::FlatResourceTemplate { target: 1 << 8, ..template }, crate::flat::FlatResourceTemplate { compression_rate: 1 << 4, ..template }, crate::flat::FlatResourceTemplate { usage: 1 << 4, ..template }];\n        for (which, refused) in past.into_iter().enumerate() {\n            assert_eq!(resource_create::<Recording>(key, 0, refused), 0, \"template {which}: a bit-field past its width (format 16 bits, target 8, compression_rate 4, usage 4)\");\n        }\n        assert!(log.calls().is_empty(), \"no implementation reached: {:?}\", log.calls());\n        let made = resource_create::<Recording>(key, 0, template);\n        let expected = wcontainers_gallium::ResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: wcontainers_gallium::values::Format(0), target: wcontainers_gallium::values::TextureTarget(0), last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: wcontainers_gallium::values::ResourceUsage(0), bind: 0, flags: 0 };\n        assert_eq!(log.calls(), [format!(\"resource_create templat {expected:?}\")], \"the template as given\");\n        assert_eq!(log.alive(), 2, \"the screen and the resource live\");\n        assert_eq!(resource_destroy::<Recording>(key, 0, made), 1, \"the resource let go\");\n        assert_eq!(log.deaths(), [\"Resource\"], \"the resource ended with the glue's handle\");\n        assert_eq!(resource_destroy::<Recording>(key, 0, made), 0, \"the resource let go again\");\n        assert_eq!(screen_destroy::<Recording>(key, 0), 1, \"the screen's own destroy\");\n    }\n\n    /// Each way a sampler view's entries refuse, as C relies on them, and a counted object let go of while a call holds it.\n    ///\n    /// A view of a resource the screen does not hold, on a context not held, on a screen not served, or from a template\n    /// with a value past its width (as C cannot pass it) is none (0) and reaches no implementation; one let go of by a key\n    /// not held answers 0. Views bound at slots: a key not held, a context not held, or a flag of the list given other\n    /// than 0 or 1 refuses the call; no list given reaches the implementation as none, with its count. A resource let go\n    /// of while a call holds the glue's handle of it (as a view being made of it does) answers 1, Mesa's count having\n    /// reached zero, and ends with the call's handle; so does a view let go of while a call holds it (as a binding does).\n    #[test]\n    fn views_refused_and_counted_objects_let_go_while_held() {\n        use wcontainers_gallium::values::{Format, Swizzle, TextureTarget};\n        let recording = Recording::new();\n        let log = Arc::clone(&recording.log);\n        let served = Arc::new(Served::new(recording));\n        let key = registry::keep_screen(Arc::clone(&served));\n        let context = context_create::<Recording>(key, 0, 0, 0);\n        let resource = resource_create::<Recording>(key, 0, crate::flat::FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 });\n        assert!(context != 0 && resource != 0, \"a context and a resource made\");\n        let tex = FlatSamplerViewUTex { first_layer: 0, last_layer: 0, first_level: 0, last_level: 0, min_lod_clamp: 0.0 };\n        let template = FlatSamplerViewTemplate { format: 0, astc_decode_format: 0, is_tex2d_from_buf: 0, target: 0, swizzle_r: 0, swizzle_g: 0, swizzle_b: 0, swizzle_a: 0, u: FlatSamplerViewU { tex, buf: FlatSamplerViewUBuf { offset: 0, size: 0 }, tex2d_from_buf: FlatTex2dFromBuf { offset: 0, row_stride: 0, width: 0, height: 0 } } };\n        assert_eq!(create_sampler_view::<Recording>(key, context, NEVER_HANDED_OUT, template), 0, \"a view of a resource not held\");\n        assert_eq!(create_sampler_view::<Recording>(key, NEVER_HANDED_OUT, resource, template), 0, \"a view on a context not held\");\n        assert_eq!(create_sampler_view::<Recording>(NEVER_HANDED_OUT, context, resource, template), 0, \"a view on a screen not served\");\n        let with_tex = |tex| FlatSamplerViewTemplate { u: FlatSamplerViewU { tex, ..template.u }, ..template };\n        let past = [\n            FlatSamplerViewTemplate { format: 1 << 12, ..template },\n            FlatSamplerViewTemplate { astc_decode_format: 1 << 2, ..template },\n            FlatSamplerViewTemplate { is_tex2d_from_buf: 2, ..template },\n            FlatSamplerViewTemplate { target: 1 << 5, ..template },\n            FlatSamplerViewTemplate { swizzle_r: 1 << 3, ..template },\n            FlatSamplerViewTemplate { swizzle_g: 1 << 3, ..template },\n            FlatSamplerViewTemplate { swizzle_b: 1 << 3, ..template },\n            FlatSamplerViewTemplate { swizzle_a: 1 << 3, ..template },\n            with_tex(FlatSamplerViewUTex { first_layer: 1 << 16, ..tex }),\n            with_tex(FlatSamplerViewUTex { last_layer: 1 << 16, ..tex }),\n            with_tex(FlatSamplerViewUTex { first_level: 1 << 8, ..tex }),\n            with_tex(FlatSamplerViewUTex { last_level: 1 << 8, ..tex }),\n        ];\n        for (which, refused) in past.into_iter().enumerate() {\n            assert_eq!(create_sampler_view::<Recording>(key, context, resource, refused), 0, \"template {which}: a value past its width (format 12 bits, astc_decode_format 2, the flag 1, target 5, each swizzle 3, the layers 16, the levels 8)\");\n        }\n        assert_eq!(log.calls().len(), 2, \"no implementation reached after the context and the resource: {:?}\", log.calls());\n        let view = create_sampler_view::<Recording>(key, context, resource, template);\n        let zero = wcontainers_gallium::SamplerViewTemplate {\n            format: Format(0),\n            astc_decode_format: 0,\n            is_tex2d_from_buf: false,\n            target: TextureTarget(0),\n            swizzle_r: Swizzle(0),\n            swizzle_g: Swizzle(0),\n            swizzle_b: Swizzle(0),\n            swizzle_a: Swizzle(0),\n            u: wcontainers_gallium::SamplerViewU {\n                tex: wcontainers_gallium::SamplerViewUTex { first_layer: 0, last_layer: 0, first_level: 0, last_level: 0, min_lod_clamp: 0.0 },\n                buf: wcontainers_gallium::SamplerViewUBuf { offset: 0, size: 0 },\n                tex2d_from_buf: wcontainers_gallium::Tex2dFromBuf { offset: 0, row_stride: 0, width: 0, height: 0 },\n            },\n        };\n        let (made_resource, made_view) = (wcontainers_gallium_recording::Object::new(\"Resource\", 0), wcontainers_gallium_recording::Object::new(\"SamplerView\", 1));\n        assert_eq!(log.calls().last(), Some(&format!(\"create_sampler_view texture {made_resource:?} templat {zero:?}\")), \"the view made of the resource as templated\");\n        let before = log.calls().len();\n        let (not_held, one, past) = ([view, NEVER_HANDED_OUT], [view], [view, 0, 0]);\n        set_sampler_views::<Recording>(key, context, 1, 2, 3, not_held.as_ptr(), not_held.len(), 1);\n        set_sampler_views::<Recording>(key, context, 1, 2, 3, one.as_ptr(), one.len(), 2);\n        set_sampler_views::<Recording>(key, NEVER_HANDED_OUT, 1, 2, 3, one.as_ptr(), one.len(), 1);\n        // (A count past 32 bits is refused before anything is lent: the pointer is never read.)\n        set_sampler_views::<Recording>(key, context, 1, 2, 3, one.as_ptr(), 1 << 32, 1);\n        assert_eq!(log.calls().len(), before, \"refused bindings reach nothing: {:?}\", log.calls());\n        // (The array lent at the count alone: the slots past it are never read.)\n        set_sampler_views::<Recording>(key, context, 1, 2, 3, past.as_ptr(), 2, 1);\n        set_sampler_views::<Recording>(key, context, 4, 5, 6, past[1..].as_ptr(), 2, 0);\n        let bound = [format!(\"set_sampler_views shader MesaShaderStage(1) start_slot 2 num_views 2 unbind_num_trailing_slots 3 views Some([Some({made_view:?}), None])\"), \"set_sampler_views shader MesaShaderStage(4) start_slot 5 num_views 2 unbind_num_trailing_slots 6 views None\".to_string()];\n        assert_eq!(log.calls().get(before..), Some(&bound[..]), \"the bindings as given\");\n        assert_eq!(sampler_view_destroy::<Recording>(key, context, NEVER_HANDED_OUT), 0, \"a view of a key not held\");\n        assert_eq!(sampler_view_destroy::<Recording>(NEVER_HANDED_OUT, context, view), 0, \"a view on a screen not served\");\n        let in_call = served.resources.get(resource).expect(\"the resource is held\");\n        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, \"a resource let go of while a call holds it\");\n        assert!(log.deaths().is_empty(), \"the resource lives while the call holds it\");\n        drop(in_call);\n        assert_eq!(log.deaths(), [\"Resource\"], \"the resource ended with the call's handle\");\n        let view_in_call = served.sampler_views.get(view).expect(\"the view is held\");\n        assert_eq!(sampler_view_destroy::<Recording>(key, context, view), 1, \"a view let go of while a call holds it\");\n        assert_eq!(log.deaths(), [\"Resource\"], \"the view lives while the call holds it\");\n        assert_eq!(sampler_view_destroy::<Recording>(key, context, view), 0, \"the view let go again\");\n        drop(view_in_call);\n        assert_eq!(log.deaths(), [\"Resource\", \"SamplerView\"], \"the view ended with the call's handle\");\n        assert_eq!(context_destroy::<Recording>(key, context), 1, \"the context's destroy\");\n        assert_eq!(screen_destroy::<Recording>(key, 0), 1, \"the screen's own destroy\");\n    }\n\n    /// What the glue holds for a call's plain data: each object it names that the glue holds, by its handle; no key not\n    /// held here, no kind the glue holds no map of, no client memory.\n    #[test]\n    fn objects_named_are_held_only_where_the_glue_holds_them() {\n        let recording = Recording::new();\n        let served = Served::new(recording);\n        let resource = served.resources.insert(Arc::new(served.screen.log.made(\"Resource\")));\n        let view = served.sampler_views.insert(Arc::new(served.screen.log.made(\"SamplerView\")));\n        let mut keys = Keys::default();\n        keys.object(ObjectKind::Resource, resource);\n        keys.object(ObjectKind::SamplerView, view);\n        keys.object(ObjectKind::Resource, NEVER_HANDED_OUT);\n        keys.object(ObjectKind::SamplerView, resource);\n        keys.object(ObjectKind::StreamOutputTarget, resource);\n        keys.object(ObjectKind::Context, resource);\n        keys.memory(1, 0, 1);\n        let held = served.held(&keys);\n        assert_eq!(held.resources.iter().map(|(key, object)| (*key, object.number)).collect::<Vec<_>>(), [(resource, 0)], \"the resource held, alone\");\n        assert_eq!(held.sampler_views.iter().map(|(key, object)| (*key, object.number)).collect::<Vec<_>>(), [(view, 1)], \"the view held, alone\");\n        assert!(held.stream_output_targets.is_empty() && held.contexts.is_empty() && held.memory.is_empty(), \"nothing else held\");\n    }\n\n    /// A framebuffer naming what is not held, or with a value out of its range, is refused.\n    ///\n    /// Refused, reaching no implementation: a resource not held, a value past its width (as C cannot pass it), more color\n    /// buffers counted than its 8 (PIPE_MAX_COLOR_BUFS). One naming none reaches it with no texture; one counting 8 does.\n    #[test]\n    fn framebuffers_refused_where_they_name_what_is_not_held() {\n        let recording = Recording::new();\n        let log = Arc::clone(&recording.log);\n        let key = registry::keep_screen(Arc::new(Served::new(recording)));\n        let context = context_create::<Recording>(key, 0, 0, 0);\n        let surface = FlatSurface { reference: FlatReference { count: 0 }, format: 0, nr_samples: 0, first_layer: 0, last_layer: 0, level: 0, texture: 0 };\n        let none = FlatFramebufferState { width: 0, height: 0, layers: 0, samples: 0, nr_cbufs: 0, pls_enabled: 0, downscale_cbufs: 0, _pad: 0, viewmask: 0, cbufs: [surface; 8], zsbuf: surface, resolve: 0 };\n        let with_zsbuf = |zsbuf| FlatFramebufferState { zsbuf, ..none };\n        let refused = [\n            FlatFramebufferState { resolve: NEVER_HANDED_OUT, ..none },\n            with_zsbuf(FlatSurface { texture: NEVER_HANDED_OUT, ..surface }),\n            with_zsbuf(FlatSurface { format: 1 << 16, ..surface }),\n            with_zsbuf(FlatSurface { nr_samples: 1 << 16, ..surface }),\n            with_zsbuf(FlatSurface { first_layer: 1 << 16, ..surface }),\n            with_zsbuf(FlatSurface { last_layer: 1 << 16, ..surface }),\n            FlatFramebufferState { pls_enabled: 2, ..none },\n            FlatFramebufferState { downscale_cbufs: 2, ..none },\n            FlatFramebufferState { _pad: 1 << 6, ..none },\n            FlatFramebufferState { nr_cbufs: 9, ..none },\n            FlatFramebufferState { nr_cbufs: u8::MAX, ..none },\n        ];\n        for (which, state) in refused.into_iter().enumerate() {\n            set_framebuffer_state::<Recording>(key, context, state);\n            assert_eq!(log.calls().len(), 1, \"framebuffer {which}: refused (a key not held, a value past its width, more color buffers than its 8) but reached {:?}\", log.calls());\n        }\n        set_framebuffer_state::<Recording>(NEVER_HANDED_OUT, context, none);\n        set_framebuffer_state::<Recording>(key, NEVER_HANDED_OUT, none);\n        assert_eq!(log.calls().len(), 1, \"a screen or a context not held\");\n        set_framebuffer_state::<Recording>(key, context, none);\n        assert!(log.calls().last().is_some_and(|call| call.starts_with(\"set_framebuffer_state \") && call.contains(\"texture: None\") && !call.contains(\"Some(\")), \"{:?}\", log.calls());\n        set_framebuffer_state::<Recording>(key, context, FlatFramebufferState { nr_cbufs: 8, ..none });\n        assert!(log.calls().last().is_some_and(|call| call.contains(\" nr_cbufs: 8,\")), \"all 8 color buffers counted: {:?}\", log.calls());\n        assert_eq!(context_destroy::<Recording>(key, context), 1, \"the context's destroy\");\n        assert_eq!(screen_destroy::<Recording>(key, 0), 1, \"the screen's own destroy\");\n    }\n\n    /// What Mesa left behind ends with the screen served as Mesa ends it.\n    ///\n    /// Each state (in the order `Served` declares their maps), then the contexts' sampler views, then the contexts, then\n    /// the resources they may use, then the screen.\n    #[test]\n    fn a_served_screen_ends_its_states_then_its_contexts_then_itself() {\n        let recording = Recording::new();\n        let log = Arc::clone(&recording.log);\n        let served = Served::new(recording);\n        served.contexts.insert(RecordingContext::new(&log));\n        served.vertex_elements.insert(log.made(\"VertexElements\"));\n        served.sampler.insert(log.made(\"Sampler\"));\n        served.rasterizer.insert(log.made(\"Rasterizer\"));\n        served.depth_stencil_alpha.insert(log.made(\"DepthStencilAlpha\"));\n        served.blend.insert(log.made(\"Blend\"));\n        served.resources.insert(Arc::new(log.made(\"Resource\")));\n        served.sampler_views.insert(Arc::new(log.made(\"SamplerView\")));\n        drop(served);\n        assert_eq!(log.deaths(), [\"Blend\", \"DepthStencilAlpha\", \"Rasterizer\", \"Sampler\", \"VertexElements\", \"SamplerView\", \"context\", \"Resource\", \"screen\"]);\n        assert_eq!(log.alive(), 0, \"everything of the screen died\");\n    }\n\n    /// A program's plain data with a value past its width, or a flag other than 0 or 1, is refused, as C cannot pass it.\n    ///\n    /// Each of a streamed output's six bit-fields (p_state.h: register_index 6 bits, start_component 2, num_components 3,\n    /// output_buffer 3, dst_offset 16, stream 2) one past its most, and the flag 2; each at its most is taken as given.\n    #[test]\n    fn program_data_refused_past_each_width() {\n        use crate::flat::{FlatShaderState, FlatStreamOutput, FlatStreamOutputInfo};\n        const NONE: FlatStreamOutput = FlatStreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 0, stream: 0 };\n        let state = FlatShaderState { stream_output: FlatStreamOutputInfo { num_outputs: 1, stride: [0; 4], output: [NONE; 128] }, report_compile_error: 0 };\n        let with = |output: FlatStreamOutput| FlatShaderState { stream_output: FlatStreamOutputInfo { output: [output; 128], ..state.stream_output }, ..state };\n        let held = crate::held::Held::<Recording>::new();\n        let output = |which: usize, value: u32| match which {\n            0 => FlatStreamOutput { register_index: value, ..NONE },\n            1 => FlatStreamOutput { start_component: value, ..NONE },\n            2 => FlatStreamOutput { num_components: value, ..NONE },\n            3 => FlatStreamOutput { output_buffer: value, ..NONE },\n            4 => FlatStreamOutput { dst_offset: value, ..NONE },\n            _ => FlatStreamOutput { stream: value, ..NONE },\n        };\n        for (which, width) in [6_u32, 2, 3, 3, 16, 2].into_iter().enumerate() {\n            assert!(with(output(which, 1 << width)).owned(&held).is_none(), \"field {which}: one past its {width} bits\");\n            let most = output(which, (1 << width) - 1);\n            let taken = with(most).owned(&held).map(|owned| owned.stream_output.output[0]);\n            let expected = wcontainers_gallium::StreamOutput { register_index: most.register_index, start_component: most.start_component, num_components: most.num_components, output_buffer: most.output_buffer, dst_offset: most.dst_offset, stream: most.stream };\n            assert_eq!(taken, Some(expected), \"field {which}: at its most\");\n        }\n        assert!(FlatShaderState { report_compile_error: 2, ..state }.owned(&held).is_none(), \"a flag of 2\");\n        assert_eq!(FlatShaderState { report_compile_error: 1, ..state }.owned(&held).map(|owned| owned.report_compile_error), Some(true), \"a flag of 1\");\n    }\n\n    /// A program given on a screen not served or a context not held is refused and given back, by every maker.\n    ///\n    /// `taking` comes first, so the program's drop gives it back: nothing reaches the implementation and nothing is left\n    /// (LeakSanitizer's check, in a build with it).\n    #[cfg(all(mesa, feature = \"hostile\"))]\n    #[test]\n    fn programs_on_keys_not_held_are_given_back() {\n        use wcontainers_gallium::values::MesaShaderStage;\n        #[expect(unsafe_code, reason = \"caller.c defines wc_caller_program and wc_caller_leaks_now as declared here\")]\n        unsafe extern \"C\" {\n            fn wc_caller_program(stage: i32) -> *mut core::ffi::c_void;\n            fn wc_caller_leaks_now() -> i32;\n        }\n        /// A maker of a program of a stage with streamed outputs.\n        type Maker = extern \"C\" fn(usize, usize, *mut core::ffi::c_void, crate::flat::FlatShaderState) -> usize;\n        let program = |stage: MesaShaderStage| {\n            #[expect(unsafe_code, reason = \"caller.c: wc_caller_program makes a nir_shader of the stage given and returns it\")]\n            // SAFETY: a plain call of our own C function.\n            unsafe { wc_caller_program(stage.0) }\n        };\n        let recording = Recording::new();\n        let log = Arc::clone(&recording.log);\n        let key = registry::keep_screen(Arc::new(Served::new(recording)));\n        let context = context_create::<Recording>(key, 0, 0, 0);\n        let none = crate::flat::FlatStreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 0, stream: 0 };\n        let state = crate::flat::FlatShaderState { stream_output: crate::flat::FlatStreamOutputInfo { num_outputs: 0, stride: [0; 4], output: [none; 128] }, report_compile_error: 0 };\n        let makers: [(MesaShaderStage, Maker); 5] = [\n            (MesaShaderStage::MESA_SHADER_VERTEX, super::create_vs_state::<Recording>),\n            (MesaShaderStage::MESA_SHADER_FRAGMENT, super::create_fs_state::<Recording>),\n            (MesaShaderStage::MESA_SHADER_GEOMETRY, super::create_gs_state::<Recording>),\n            (MesaShaderStage::MESA_SHADER_TESS_CTRL, super::create_tcs_state::<Recording>),\n            (MesaShaderStage::MESA_SHADER_TESS_EVAL, super::create_tes_state::<Recording>),\n        ];\n        for (screen, given) in [(NEVER_HANDED_OUT, context), (key, NEVER_HANDED_OUT)] {\n            for (stage, maker) in makers {\n                assert_eq!(maker(screen, given, program(stage), state), 0, \"{stage:?}: a program on a screen or a context not held\");\n            }\n            let compute = crate::flat::FlatComputeState { static_shared_mem: 0 };\n            assert_eq!(super::create_compute_state::<Recording>(screen, given, program(MesaShaderStage::MESA_SHADER_COMPUTE), compute), 0, \"compute: a program on a screen or a context not held\");\n        }\n        assert_eq!(log.calls().len(), 1, \"nothing reached the implementation after the context: {:?}\", log.calls());\n        #[expect(unsafe_code, reason = \"caller.c: wc_caller_leaks_now reads nothing of ours and returns a number\")]\n        // SAFETY: a plain call of our own C function.\n        let leaks = unsafe { wc_caller_leaks_now() };\n        assert_eq!(leaks, 0, \"the programs refused were given back\");\n        assert_eq!(context_destroy::<Recording>(key, context), 1, \"the context's destroy\");\n        assert_eq!(screen_destroy::<Recording>(key, 0), 1, \"the screen's own destroy\");\n    }\n\n    /// Each entry that takes a key out, given a key not held, is refused (0: nothing live, so C frees nothing), and what\n    /// is held stays held, reaching no implementation and ending nothing.\n    ///\n    /// A screen's destroy of a key not served; a context's destroy on a screen not served, of a context not held and of\n    /// one another call holds at this moment; a resource's and a sampler view's release on a screen not served and of a\n    /// key not held (their context is not a key of theirs: serve.c passes none). Each then let go of by its own keys\n    /// answers 1 and ends.\n    #[test]\n    fn entries_letting_go_refuse_each_key_not_held() {\n        let recording = Recording::new();\n        let log = Arc::clone(&recording.log);\n        let served = Arc::new(Served::new(recording));\n        let key = registry::keep_screen(Arc::clone(&served));\n        let context = served.contexts.insert(RecordingContext::new(&log));\n        let resource = served.resources.insert(Arc::new(log.made(\"Resource\")));\n        let view = served.sampler_views.insert(Arc::new(log.made(\"SamplerView\")));\n        assert_eq!(screen_destroy::<Recording>(NEVER_HANDED_OUT, 0), 0, \"a screen not served\");\n        assert_eq!(context_destroy::<Recording>(NEVER_HANDED_OUT, context), 0, \"a context on a screen not served\");\n        assert_eq!(context_destroy::<Recording>(key, NEVER_HANDED_OUT), 0, \"a context not held\");\n        let in_call = served.contexts.get(context);\n        assert_eq!(context_destroy::<Recording>(key, context), 0, \"a context another call holds\");\n        drop(in_call);\n        assert_eq!(resource_destroy::<Recording>(NEVER_HANDED_OUT, 0, resource), 0, \"a resource on a screen not served\");\n        assert_eq!(resource_destroy::<Recording>(key, 0, NEVER_HANDED_OUT), 0, \"a resource not held\");\n        assert_eq!(sampler_view_destroy::<Recording>(NEVER_HANDED_OUT, 0, view), 0, \"a view on a screen not served\");\n        assert_eq!(sampler_view_destroy::<Recording>(key, 0, NEVER_HANDED_OUT), 0, \"a view not held\");\n        assert!(log.calls().is_empty(), \"no implementation reached: {:?}\", log.calls());\n        assert!(log.deaths().is_empty(), \"nothing ended: {:?}\", log.deaths());\n        assert!(registry::screen::<Served<Recording>>(key).is_some(), \"the screen still served\");\n        assert!(served.contexts.get(context).is_some() && served.resources.get(resource).is_some() && served.sampler_views.get(view).is_some(), \"the context, the resource and the view still held\");\n        assert_eq!(sampler_view_destroy::<Recording>(key, 0, view), 1, \"the view let go\");\n        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, \"the resource let go\");\n        assert_eq!(context_destroy::<Recording>(key, context), 1, \"the context's destroy\");\n        assert_eq!(log.calls(), [\"destroy\"], \"the context's destroy reached it alone\");\n        assert_eq!(log.deaths(), [\"SamplerView\", \"Resource\", \"context\"], \"each ended as let go of\");\n        assert_eq!(screen_destroy::<Recording>(key, 0), 1, \"the screen's own destroy\");\n        assert!(registry::screen::<Served<Recording>>(key).is_none(), \"the screen no longer served\");\n    }\n}\n";

/// The unit test of draw_vbo's entry, in serve.rs's tests.
///
/// Each key not held, each flag other than 0 or 1 and each value past its width is refused, reaching nothing; an
/// indirect draw not given is not looked at; with every key held the draw arrives as given.
const DRAW_TESTS: &str = r#"
    /// `draw_vbo` refuses each key not held, each flag other than 0 or 1 and each value past its width.
    ///
    /// Nothing reaches the implementation then. An indirect draw not given is not looked at. With every key held the
    /// implementation receives the draw as given, the draws and the user indices lent, and the indirect draw only where
    /// given.
    #[test]
    fn draws_refuse_each_key_not_held() {
        use crate::flat::{FlatDrawIndirectInfo, FlatDrawInfo, FlatDrawInfoIndex, FlatDrawStartCountBias};
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        let resource = resource_create::<Recording>(key, 0, crate::flat::FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 });
        assert!(context != 0 && resource != 0, "a context and a resource made");
        let made = log.calls().len();
        let info = FlatDrawInfo { mode: 4, index_size: 2, primitive_restart: 1, has_user_indices: 0, index_bounds_valid: 0, increment_draw_id: 1, index_bias_varies: 0, was_line_loop: 1, _pad: 3, start_instance: 70_001, instance_count: 70_002, restart_index: 0x8001_0000, index: FlatDrawInfoIndex { resource, user: 0 }, min_index: 70_003, max_index: 70_004 };
        let indirect = FlatDrawIndirectInfo { offset: 70_005, stride: 70_006, draw_count: 70_007, indirect_draw_count_offset: 70_008, buffer: resource, indirect_draw_count: 0, count_from_stream_output: 0 };
        let draws = [FlatDrawStartCountBias { start: 70_009, count: 70_010, index_bias: -70_011 }, FlatDrawStartCountBias { start: 0x8001_0002, count: 3, index_bias: 70_012 }];
        let draw = |screen: usize, context: usize, info: FlatDrawInfo, given: u8, indirect: FlatDrawIndirectInfo| super::draw_vbo::<Recording>(screen, context, info, 0x8001_0001, given, indirect, draws.as_ptr(), draws.len(), core::ptr::null(), 0);
        draw(NEVER_HANDED_OUT, context, info, 1, indirect);
        draw(key, NEVER_HANDED_OUT, info, 1, indirect);
        draw(key, context, FlatDrawInfo { index: FlatDrawInfoIndex { resource: NEVER_HANDED_OUT, user: 0 }, ..info }, 0, indirect);
        draw(key, context, info, 1, FlatDrawIndirectInfo { buffer: NEVER_HANDED_OUT, ..indirect });
        draw(key, context, info, 1, FlatDrawIndirectInfo { indirect_draw_count: NEVER_HANDED_OUT, ..indirect });
        draw(key, context, info, 1, FlatDrawIndirectInfo { count_from_stream_output: NEVER_HANDED_OUT, ..indirect });
        draw(key, context, info, 2, indirect);
        for flagged in [FlatDrawInfo { primitive_restart: 2, ..info }, FlatDrawInfo { has_user_indices: 2, ..info }, FlatDrawInfo { index_bounds_valid: 2, ..info }, FlatDrawInfo { increment_draw_id: 2, ..info }, FlatDrawInfo { index_bias_varies: 2, ..info }, FlatDrawInfo { was_line_loop: 2, ..info }] {
            draw(key, context, flagged, 0, indirect);
        }
        draw(key, context, FlatDrawInfo { _pad: 4, ..info }, 0, indirect);
        assert_eq!(log.calls().get(made..), Some(&[][..]), "every draw refused");
        draw(key, context, info, 0, FlatDrawIndirectInfo { buffer: NEVER_HANDED_OUT, count_from_stream_output: NEVER_HANDED_OUT, ..indirect });
        draw(key, context, info, 1, indirect);
        let indices = [1_u8, 2, 3, 4, 5, 6];
        let user = FlatDrawInfo { has_user_indices: 1, index_size: 1, index: FlatDrawInfoIndex { resource: 0, user: 0x5a5a }, ..info };
        super::draw_vbo::<Recording>(key, context, user, 7, 0, indirect, draws.as_ptr(), 1, indices.as_ptr(), indices.len());
        let object = Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0));
        let expected_info = |resource, user| wcontainers_gallium::DrawInfo { mode: wcontainers_gallium::values::MesaPrim(4), index_size: 2, primitive_restart: true, has_user_indices: false, index_bounds_valid: false, increment_draw_id: true, index_bias_varies: false, was_line_loop: true, _pad: 3, start_instance: 70_001, instance_count: 70_002, restart_index: 0x8001_0000, index: wcontainers_gallium::DrawInfoIndex { resource, user }, min_index: 70_003, max_index: 70_004 };
        let given = wcontainers_gallium::DrawIndirectInfo::<'_, wcontainers_gallium_recording::Object, wcontainers_gallium_recording::Object> { offset: 70_005, stride: 70_006, draw_count: 70_007, indirect_draw_count_offset: 70_008, buffer: Some(&object), indirect_draw_count: None, count_from_stream_output: None };
        let lent = [wcontainers_gallium::DrawStartCountBias { start: 70_009, count: 70_010, index_bias: -70_011 }, wcontainers_gallium::DrawStartCountBias { start: 0x8001_0002, count: 3, index_bias: 70_012 }];
        let user_info = wcontainers_gallium::DrawInfo { has_user_indices: true, index_size: 1, ..expected_info(None, Some(&indices[..])) };
        let expected = [
            format!("draw_vbo info {:?} drawid_offset 2147549185 indirect None draws {lent:?}", expected_info(Some(&object), None)),
            format!("draw_vbo info {:?} drawid_offset 2147549185 indirect {:?} draws {lent:?}", expected_info(Some(&object), None), Some(&given)),
            format!("draw_vbo info {user_info:?} drawid_offset 7 indirect None draws {:?}", &lent[..1]),
        ];
        assert_eq!(log.calls().get(made..), Some(&expected[..]), "the draws as given");
        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, "the resource let go");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }
"#;

/// The unit test of serve.rs for the stream output targets' entries, called directly.
const TARGET_TESTS: &str = r#"
    /// Targets of what is not held are none; of a resource held, the implementation receives it and the range.
    ///
    /// A resource, a context or a screen not held: none (0), reaching nothing. Bound: a key or a context not held refuses the list, as does a count past its room; each slot reaches the
    /// implementation (key 0 as none) with its offset and the primitive. A target let go of answers 1 once, then 0.
    #[test]
    fn targets_refused_bound_and_let_go() {
        use crate::flat::FlatResourceTemplate;
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        let resource = resource_create::<Recording>(key, 0, FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 });
        assert!(context != 0 && resource != 0, "a context and a resource made");
        let (offset, size) = (0x8001_0001, 0x8001_0002);
        assert_eq!(super::create_stream_output_target::<Recording>(key, context, NEVER_HANDED_OUT, offset, size), 0, "a target of a resource not held");
        assert_eq!(super::create_stream_output_target::<Recording>(key, NEVER_HANDED_OUT, resource, offset, size), 0, "a target on a context not held");
        assert_eq!(super::create_stream_output_target::<Recording>(NEVER_HANDED_OUT, context, resource, offset, size), 0, "a target on a screen not served");
        let target = super::create_stream_output_target::<Recording>(key, context, resource, offset, size);
        assert!(target != 0, "a target made");
        let offsets: [u32; 4] = [0x8001_0011, 0x8001_0012, 0x8001_0013, 0x8001_0014];
        let bind = |screen: usize, context: usize, keys: [usize; 4], count: usize, output_prim: u32| super::set_stream_output_targets::<Recording>(screen, context, keys.as_ptr(), offsets.as_ptr(), count, output_prim);
        bind(key, context, [target, NEVER_HANDED_OUT, 0, 0], 2, 1);
        bind(key, NEVER_HANDED_OUT, [target, 0, 0, 0], 1, 1);
        bind(NEVER_HANDED_OUT, context, [target, 0, 0, 0], 1, 1);
        bind(key, context, [target, 0, target, 0], 4, 0x8001_0005);
        bind(key, context, [target, NEVER_HANDED_OUT, 0, 0], 1, 0x8001_0006);
        bind(key, context, [NEVER_HANDED_OUT, 0, 0, 0], 0, 0);
        let resource_object = Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0));
        let target_object = Arc::new(wcontainers_gallium_recording::Object::new("StreamOutputTarget", 1));
        let bound = [Some(&target_object), None, Some(&target_object), None];
        let expected = [
            format!("create_stream_output_target arg1 {resource_object:?} buffer_offset {offset} buffer_size {size}"),
            format!("set_stream_output_targets targets {bound:?} offsets {offsets:?} output_prim {:?}", wcontainers_gallium::values::MesaPrim(0x8001_0005)),
            format!("set_stream_output_targets targets {:?} offsets {:?} output_prim {:?}", &bound[..1], &offsets[..1], wcontainers_gallium::values::MesaPrim(0x8001_0006)),
            format!("set_stream_output_targets targets [] offsets [] output_prim {:?}", wcontainers_gallium::values::MesaPrim(0)),
        ];
        assert_eq!(log.calls().get(2..), Some(&expected[..]), "after the context and the resource: the target made, then the three lists held");
        assert_eq!(super::stream_output_target_destroy::<Recording>(key, 0, NEVER_HANDED_OUT), 0, "a target not held let go of");
        assert_eq!(super::stream_output_target_destroy::<Recording>(key, 0, target), 1, "the target let go of");
        assert_eq!(super::stream_output_target_destroy::<Recording>(key, 0, target), 0, "the target let go of again");
        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, "the resource let go");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }
"#;

/// The unit test of serve.rs for the blit's entry, called directly.
const BLIT_TESTS: &str = r#"
    /// `blit` refuses each key not held, each flag other than 0 or 1 and a count of window rectangles past their room.
    ///
    /// Nothing reaches the implementation then. With every key held (a destination of none is none) the implementation
    /// receives the blit as given, every window rectangle counted.
    #[test]
    fn blits_refuse_each_key_not_held() {
        use crate::flat::{FlatBlitInfo, FlatBlitInfoDst, FlatBlitInfoSrc, FlatPipeBox, FlatResourceTemplate, FlatScissorState};
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        let resource = resource_create::<Recording>(key, 0, FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 });
        assert!(context != 0 && resource != 0, "a context and a resource made");
        let made = log.calls().len();
        let boxed = FlatPipeBox { x: -70_001, width: 70_002, y: -70_003, height: 70_004, z: -300, depth: 301 };
        let rectangle = |at: u32| FlatScissorState { minx: 0x8001_0000 + at, miny: 0x8001_0001 + at, maxx: 0x8001_0002 + at, maxy: 0x8001_0003 + at };
        let info = FlatBlitInfo {
            dst: FlatBlitInfoDst { resource, level: 0x8001_0010, box_: boxed, format: 302 },
            src: FlatBlitInfoSrc { resource, level: 0x8001_0011, box_: boxed, format: 303 },
            mask: 0x8001_0012,
            filter: 0x8001_0013,
            dst_sample: 7,
            sample0_only: 1,
            scissor_enable: 0,
            scissor: rectangle(20),
            swizzle_enable: 1,
            swizzle: [1, 2, 3, 4],
            window_rectangle_include: 0,
            num_window_rectangles: 8,
            window_rectangles: std::array::from_fn(|at| rectangle(40 + 4 * u32::try_from(at).unwrap_or(u32::MAX))),
            render_condition_enable: 1,
            alpha_blend: 0,
        };
        super::blit::<Recording>(NEVER_HANDED_OUT, context, info);
        super::blit::<Recording>(key, NEVER_HANDED_OUT, info);
        super::blit::<Recording>(key, context, FlatBlitInfo { dst: FlatBlitInfoDst { resource: NEVER_HANDED_OUT, ..info.dst }, ..info });
        super::blit::<Recording>(key, context, FlatBlitInfo { src: FlatBlitInfoSrc { resource: NEVER_HANDED_OUT, ..info.src }, ..info });
        for flagged in [
            FlatBlitInfo { sample0_only: 2, ..info },
            FlatBlitInfo { scissor_enable: 2, ..info },
            FlatBlitInfo { swizzle_enable: 2, ..info },
            FlatBlitInfo { window_rectangle_include: 2, ..info },
            FlatBlitInfo { render_condition_enable: 2, ..info },
            FlatBlitInfo { alpha_blend: 2, ..info },
            FlatBlitInfo { num_window_rectangles: 9, ..info },
        ] {
            super::blit::<Recording>(key, context, flagged);
        }
        assert_eq!(log.calls().get(made..), Some(&[][..]), "every blit refused");
        super::blit::<Recording>(key, context, FlatBlitInfo { dst: FlatBlitInfoDst { resource: 0, ..info.dst }, ..info });
        let object = Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0));
        let given_box = wcontainers_gallium::PipeBox { x: -70_001, width: 70_002, y: -70_003, height: 70_004, z: -300, depth: 301 };
        let given_rectangle = |at: u32| wcontainers_gallium::ScissorState { minx: 0x8001_0000 + at, miny: 0x8001_0001 + at, maxx: 0x8001_0002 + at, maxy: 0x8001_0003 + at };
        let given = wcontainers_gallium::BlitInfo {
            dst: wcontainers_gallium::BlitInfoDst { resource: None, level: 0x8001_0010, box_: given_box, format: wcontainers_gallium::values::Format(302) },
            src: wcontainers_gallium::BlitInfoSrc { resource: Some(&object), level: 0x8001_0011, box_: given_box, format: wcontainers_gallium::values::Format(303) },
            mask: 0x8001_0012,
            filter: wcontainers_gallium::values::TexFilter(0x8001_0013),
            dst_sample: 7,
            sample0_only: true,
            scissor_enable: false,
            scissor: given_rectangle(20),
            swizzle_enable: true,
            swizzle: [1, 2, 3, 4],
            window_rectangle_include: false,
            num_window_rectangles: 8,
            window_rectangles: std::array::from_fn(|at| given_rectangle(40 + 4 * u32::try_from(at).unwrap_or(u32::MAX))),
            render_condition_enable: true,
            alpha_blend: false,
        };
        assert_eq!(log.calls().get(made..), Some(&[format!("blit info {given:?}")][..]), "the blit as given");
        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, "the resource let go");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }
"#;

/// The unit test of serve.rs for the entries of `Served::Reads`, called directly.
const READS_TESTS: &str = r#"
    /// `resource_copy_region` and `flush_resource` refuse each key not held.
    ///
    /// A screen not served, a context not held and each resource not held; with every key held the implementation
    /// receives the call as given.
    #[test]
    fn reads_refuse_each_key_not_held() {
        use crate::flat::{FlatPipeBox, FlatResourceTemplate};
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        let template = FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 };
        let (a, b) = (resource_create::<Recording>(key, 0, template), resource_create::<Recording>(key, 0, template));
        assert!(context != 0 && a != 0 && b != 0, "a context and two resources made");
        let made = log.calls().len();
        let boxed = FlatPipeBox { x: -70_001, width: 70_002, y: -70_003, height: 70_004, z: -300, depth: 301 };
        let copy = |screen: usize, context: usize, dst: usize, src: usize| super::resource_copy_region::<Recording>(screen, context, dst, 0x8001_0001, 0x8001_0002, 0x8001_0003, 0x8001_0004, src, 0x8001_0005, boxed);
        copy(NEVER_HANDED_OUT, context, a, b);
        copy(key, NEVER_HANDED_OUT, a, b);
        copy(key, context, NEVER_HANDED_OUT, b);
        copy(key, context, a, NEVER_HANDED_OUT);
        super::flush_resource::<Recording>(NEVER_HANDED_OUT, context, a);
        super::flush_resource::<Recording>(key, NEVER_HANDED_OUT, a);
        super::flush_resource::<Recording>(key, context, NEVER_HANDED_OUT);
        assert_eq!(log.calls().get(made..), Some(&[][..]), "every call refused");
        copy(key, context, b, a);
        super::flush_resource::<Recording>(key, context, a);
        let (first, second) = (wcontainers_gallium_recording::Object::new("Resource", 0), wcontainers_gallium_recording::Object::new("Resource", 1));
        let given_box = wcontainers_gallium::PipeBox { x: -70_001, width: 70_002, y: -70_003, height: 70_004, z: -300, depth: 301 };
        let expected = [
            format!("resource_copy_region dst {second:?} dst_level 2147549185 dstx 2147549186 dsty 2147549187 dstz 2147549188 src {first:?} src_level 2147549189 src_box {given_box:?}"),
            format!("flush_resource resource {first:?}"),
        ];
        assert_eq!(log.calls().get(made..), Some(&expected[..]), "the calls as given");
        assert_eq!(resource_destroy::<Recording>(key, 0, a), 1, "the first resource let go");
        assert_eq!(resource_destroy::<Recording>(key, 0, b), 1, "the second resource let go");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }

    /// `flush_frontbuffer` refuses each key not held, and lends every box it is given.
    ///
    /// A screen not served, a context given but not held, a resource not held; with every key held the implementation
    /// receives the call through no context with no boxes, and through the context given (the second, numbered 1 by the
    /// recording) with each of two boxes, then with the second alone (drisw's copy-sub-buffer gives one), the drawable
    /// carried whole.
    #[test]
    fn frontbuffer_refuses_each_key_not_held() {
        use crate::flat::{FlatPipeBox, FlatResourceTemplate};
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let earlier = context_create::<Recording>(key, 0, 0, 0);
        let context = context_create::<Recording>(key, 0, 0, 0);
        let template = FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 };
        let resource = resource_create::<Recording>(key, 0, template);
        assert!(earlier != 0 && context != 0 && resource != 0, "two contexts and a resource made");
        let made = log.calls().len();
        let boxes = [FlatPipeBox { x: -70_001, width: 70_002, y: -70_003, height: 70_004, z: -300, depth: 301 }, FlatPipeBox { x: 1, width: -2, y: 3, height: -4, z: 5, depth: -6 }];
        let drawable = 0x8001_0002_8003_0004_u64;
        let flush = |screen: usize, through: usize, resource: usize, boxes: &[FlatPipeBox]| super::flush_frontbuffer::<Recording>(screen, 0, through, resource, 0x8001_0001, 0x8001_0002, drawable, boxes.as_ptr(), boxes.len());
        flush(NEVER_HANDED_OUT, context, resource, &boxes);
        flush(key, NEVER_HANDED_OUT, resource, &boxes);
        flush(key, context, NEVER_HANDED_OUT, &boxes);
        assert_eq!(log.calls().get(made..), Some(&[][..]), "every call refused");
        flush(key, 0, resource, &[]);
        flush(key, context, resource, &boxes);
        flush(key, context, resource, &boxes[1..]);
        let object = wcontainers_gallium_recording::Object::new("Resource", 0);
        let given = [
            wcontainers_gallium::PipeBox { x: -70_001, width: 70_002, y: -70_003, height: 70_004, z: -300, depth: 301 },
            wcontainers_gallium::PipeBox { x: 1, width: -2, y: 3, height: -4, z: 5, depth: -6 },
        ];
        let one_box = [wcontainers_gallium::PipeBox { x: 1, width: -2, y: 3, height: -4, z: 5, depth: -6 }];
        let expected = [
            format!("flush_frontbuffer ctx None resource {object:?} level 2147549185 layer 2147549186 winsys_drawable_handle {drawable} subbox []"),
            format!("flush_frontbuffer ctx Some(1) resource {object:?} level 2147549185 layer 2147549186 winsys_drawable_handle {drawable} subbox {given:?}"),
            format!("flush_frontbuffer ctx Some(1) resource {object:?} level 2147549185 layer 2147549186 winsys_drawable_handle {drawable} subbox {one_box:?}"),
        ];
        assert_eq!(log.calls().get(made..), Some(&expected[..]), "the calls as given");
        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, "the resource let go");
        assert_eq!(context_destroy::<Recording>(key, earlier), 1, "the earlier context destroyed");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }
"#;

/// The unit test of serve.rs for the queries' entries, called directly.
const QUERY_TESTS: &str = r#"
    /// The queries' entries refuse each key not held and each flag other than 0 or 1.
    ///
    /// A screen not served, a context not held and a query not held; with every key held each reaches the
    /// implementation, the result copied whole only where ready.
    #[test]
    fn queries_refuse_each_key_not_held() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        assert!(context != 0, "a context made");
        let counter = super::create_query::<Recording>(key, context, 0, 70_001);
        let made = log.calls().len();
        assert_eq!(super::create_query::<Recording>(NEVER_HANDED_OUT, context, 0, 1), 0, "a query of a screen not served");
        assert_eq!(super::create_query::<Recording>(key, NEVER_HANDED_OUT, 0, 1), 0, "a query of a context not held");
        let mut result = [0xa5_u8; 20];
        for (screen, context, query) in [(NEVER_HANDED_OUT, context, counter), (key, NEVER_HANDED_OUT, counter), (key, context, NEVER_HANDED_OUT)] {
            assert_eq!(super::begin_query::<Recording>(screen, context, query), 0, "a begin refused");
            assert_eq!(super::end_query::<Recording>(screen, context, query), 0, "an end refused");
            assert_eq!(super::get_query_result::<Recording>(screen, context, query, 1, result.as_mut_ptr(), result.len()), 0, "a result refused");
            super::render_condition::<Recording>(screen, context, query, 1, 0);
            super::destroy_query::<Recording>(screen, context, query);
        }
        assert_eq!(super::get_query_result::<Recording>(key, context, counter, 2, result.as_mut_ptr(), result.len()), 0, "a wait flag of 2 refused");
        super::render_condition::<Recording>(key, context, counter, 2, 0);
        super::render_condition::<Recording>(key, context, 0, 2, 0);
        assert_eq!(log.calls().get(made..), Some(&[][..]), "every call refused");
        assert_eq!(result, [0xa5; 20], "no result written");
        assert_eq!(super::get_query_result::<Recording>(key, context, counter, 0, result.as_mut_ptr(), result.len()), 1, "a result read");
        let mut answered = [0_u8; 20];
        answered[..16].copy_from_slice(b"get_query_result");
        assert_eq!(result, answered, "the implementation's bytes, the rest zero");
        super::render_condition::<Recording>(key, context, 0, 1, 0x8001_0001);
        super::destroy_query::<Recording>(key, context, counter);
        assert_eq!(super::begin_query::<Recording>(key, context, counter), 0, "a query destroyed is not held");
        let query = wcontainers_gallium_recording::Object::new("Query", 0);
        let expected = [
            format!("get_query_result q {query:?} wait false result {:?}", [0_u8; 20]),
            format!("render_condition query None condition true mode {:?}", wcontainers_gallium::values::RenderCondFlag(0x8001_0001)),
            format!("destroy_query q {query:?}"),
        ];
        assert_eq!(log.calls().get(made..), Some(&expected[..]), "the calls as given");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }

    /// A begin or an end the implementation refuses hands the query back: it is kept as the kind it was, at its key.
    ///
    /// A query whose begin is refused is read as made; one whose end is refused stays active (neither begun nor read
    /// again) and is destroyed as active.
    #[test]
    fn queries_handed_back_kept_as_they_were() {
        for refused in ["begin_query", "end_query"] {
            let recording = Recording::answering(wcontainers_gallium_recording::Answers { refused: vec![refused], ..wcontainers_gallium_recording::Answers::default() });
            let log = Arc::clone(&recording.log);
            let key = registry::keep_screen(Arc::new(Served::new(recording)));
            let context = context_create::<Recording>(key, 0, 0, 0);
            let counter = super::create_query::<Recording>(key, context, 0, 1);
            assert!(context != 0 && counter != 0, "a context and a query made");
            let made = log.calls().len();
            let mut result = [0_u8; 4];
            let query = wcontainers_gallium_recording::Object::new("Query", 0);
            let expected = if refused == "begin_query" {
                assert_eq!(super::begin_query::<Recording>(key, context, counter), 0, "a begin refused");
                assert_eq!(super::end_query::<Recording>(key, context, counter), 0, "a query never begun is not ended");
                assert_eq!(super::get_query_result::<Recording>(key, context, counter, 1, result.as_mut_ptr(), result.len()), 1, "a query handed back is read");
                super::destroy_query::<Recording>(key, context, counter);
                vec![format!("begin_query q {query:?}"), format!("get_query_result q {query:?} wait true result {:?}", [0_u8; 4]), format!("destroy_query q {query:?}")]
            } else {
                assert_eq!(super::begin_query::<Recording>(key, context, counter), 1, "a begin");
                assert_eq!(super::end_query::<Recording>(key, context, counter), 0, "an end refused");
                assert_eq!(super::begin_query::<Recording>(key, context, counter), 0, "an active query is not begun");
                assert_eq!(super::get_query_result::<Recording>(key, context, counter, 1, result.as_mut_ptr(), result.len()), 0, "an active query is not read");
                super::destroy_query::<Recording>(key, context, counter);
                vec![format!("begin_query q {query:?}"), format!("end_query q {query:?}"), format!("destroy_query_active_query q {query:?}")]
            };
            assert_eq!(log.calls().get(made..), Some(&expected[..]), "the calls of the query handed back by {refused}");
            assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
            assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
            assert_eq!(log.alive(), 0, "nothing of the implementation left");
        }
    }
"#;

/// The unit test of serve.rs for the fences' entries, called directly.
const FENCE_TESTS: &str = r#"
    /// The fences' entries refuse each key not held and each flag other than 0 or 1.
    ///
    /// A screen not served, a context not held, a fence not held; a fence no flush asked is not kept; one let go of
    /// dies then, and is no longer held.
    #[test]
    fn fences_refuse_each_key_not_held() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        // (Two contexts: the waits go through the second, numbered 1 by the recording.)
        let earlier = context_create::<Recording>(key, 0, 0, 0);
        let context = context_create::<Recording>(key, 0, 0, 0);
        assert!(earlier != 0 && context != 0, "two contexts made");
        let fence = super::flush::<Recording>(key, context, 1, 0x8001_0001);
        assert!(fence != 0, "a fence made");
        let made = log.calls().len();
        assert_eq!(super::flush::<Recording>(NEVER_HANDED_OUT, context, 1, 0), 0, "a flush of a screen not served");
        assert_eq!(super::flush::<Recording>(key, NEVER_HANDED_OUT, 1, 0), 0, "a flush of a context not held");
        assert_eq!(super::flush::<Recording>(key, context, 2, 0), 0, "a flag of 2");
        for (screen, context, held) in [(NEVER_HANDED_OUT, 0, fence), (key, NEVER_HANDED_OUT, fence), (key, 0, NEVER_HANDED_OUT)] {
            assert_eq!(super::fence_finish::<Recording>(screen, context, held, 1), 0, "a wait refused");
        }
        super::fence_reference::<Recording>(NEVER_HANDED_OUT, 0, fence);
        super::fence_reference::<Recording>(key, 0, NEVER_HANDED_OUT);
        assert_eq!(log.calls().get(made..), Some(&[][..]), "every call refused");
        assert_eq!(super::flush::<Recording>(key, context, 0, 3), 0, "a fence no flush asked is not kept");
        assert_eq!(super::fence_finish::<Recording>(key, 0, fence, 0x8001_0002), 1, "a wait through no context, the first, which the recording answers true");
        assert_eq!(super::fence_finish::<Recording>(key, context, fence, 4), 0, "a wait through the context, the second, which it answers false");
        assert_eq!(log.deaths(), ["Fence"], "the fence no flush asked died as it was made, the other lives");
        super::fence_reference::<Recording>(key, 0, fence);
        assert_eq!(log.deaths(), ["Fence", "Fence"], "the fence let go died");
        super::fence_reference::<Recording>(key, 0, fence);
        assert_eq!(super::fence_finish::<Recording>(key, 0, fence, 5), 0, "a wait on a fence let go");
        let first = wcontainers_gallium_recording::Object::new("Fence", 0);
        let expected = [
            format!("flush flags {:?}", wcontainers_gallium::values::FlushFlags(3)),
            format!("fence_finish ctx None fence {first:?} timeout 2147549186"),
            format!("fence_finish ctx Some(1) fence {first:?} timeout 4"),
        ];
        assert_eq!(log.calls().get(made..), Some(&expected[..]), "the calls as given");
        assert_eq!(context_destroy::<Recording>(key, earlier), 1, "the earlier context destroyed");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }
"#;

/// The unit test of serve.rs for buffer_subdata's entry, called directly.
const SUBDATA_TESTS: &str = r#"
    /// `buffer_subdata` refuses each key not held, and lends the bytes it is given.
    ///
    /// A screen not served, a context not held and a resource not held; with every key held the implementation receives
    /// the bytes lent, none where the length is 0 (the address then never read).
    #[test]
    fn subdata_refuses_each_key_not_held() {
        use crate::flat::FlatResourceTemplate;
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        let resource = resource_create::<Recording>(key, 0, FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 });
        assert!(context != 0 && resource != 0, "a context and a resource made");
        let made = log.calls().len();
        let bytes = [9_u8, 8, 7, 0x80, 0xff];
        super::buffer_subdata::<Recording>(NEVER_HANDED_OUT, context, resource, 1, 2, bytes.as_ptr(), bytes.len());
        super::buffer_subdata::<Recording>(key, NEVER_HANDED_OUT, resource, 1, 2, bytes.as_ptr(), bytes.len());
        super::buffer_subdata::<Recording>(key, context, NEVER_HANDED_OUT, 1, 2, bytes.as_ptr(), bytes.len());
        assert_eq!(log.calls().get(made..), Some(&[][..]), "every call refused");
        super::buffer_subdata::<Recording>(key, context, resource, 0x8001_0001, 0x8001_0002, bytes.as_ptr(), bytes.len());
        super::buffer_subdata::<Recording>(key, context, resource, 3, 4, core::ptr::null(), 0);
        let object = wcontainers_gallium_recording::Object::new("Resource", 0);
        let expected = [
            format!("buffer_subdata arg1 {object:?} usage {:?} offset 2147549186 data {bytes:?}", wcontainers_gallium::values::MapFlags(0x8001_0001)),
            format!("buffer_subdata arg1 {object:?} usage {:?} offset 4 data []", wcontainers_gallium::values::MapFlags(3)),
        ];
        assert_eq!(log.calls().get(made..), Some(&expected[..]), "the calls as given");
        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, "the resource let go");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }
"#;

/// The unit test of serve.rs for texture_subdata's entry, called directly.
const TEXTURE_SUBDATA_TESTS: &str = r#"
    /// `texture_subdata` refuses each key not held, and lends the bytes it is given with the box and both strides.
    ///
    /// A screen not served, a context not held and a resource not held; with every key held the implementation receives
    /// the box and the bytes lent (C reckons their length), none where the length is 0 (the address then never read).
    #[test]
    fn texture_subdata_refuses_each_key_not_held() {
        use crate::flat::{FlatPipeBox, FlatResourceTemplate};
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        let resource = resource_create::<Recording>(key, 0, FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 });
        assert!(context != 0 && resource != 0, "a context and a resource made");
        let made = log.calls().len();
        let bytes = [9_u8, 8, 7, 0x80, 0xff];
        let area = FlatPipeBox { x: -70_001, width: 70_002, y: -70_003, height: 70_004, z: -300, depth: 301 };
        let set = |screen: usize, through: usize, resource: usize, data: &[u8]| super::texture_subdata::<Recording>(screen, through, resource, 0x8001_0001, 0x8001_0002, area, data.as_ptr(), data.len(), 0x8001_0003, 0x8001_0002_8003_0004);
        set(NEVER_HANDED_OUT, context, resource, &bytes);
        set(key, NEVER_HANDED_OUT, resource, &bytes);
        set(key, context, NEVER_HANDED_OUT, &bytes);
        assert_eq!(log.calls().get(made..), Some(&[][..]), "every call refused");
        set(key, context, resource, &bytes);
        set(key, context, resource, &[]);
        let object = wcontainers_gallium_recording::Object::new("Resource", 0);
        let given = wcontainers_gallium::PipeBox { x: -70_001, width: 70_002, y: -70_003, height: 70_004, z: -300, depth: 301 };
        let usage = wcontainers_gallium::values::MapFlags(0x8001_0002);
        let expected = [
            format!("texture_subdata arg1 {object:?} level 2147549185 usage {usage:?} arg4 {given:?} data {bytes:?} stride 2147549187 layer_stride 9223653522569101316"),
            format!("texture_subdata arg1 {object:?} level 2147549185 usage {usage:?} arg4 {given:?} data [] stride 2147549187 layer_stride 9223653522569101316"),
        ];
        assert_eq!(log.calls().get(made..), Some(&expected[..]), "the calls as given");
        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, "the resource let go");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }
"#;

/// The unit test of serve.rs for generate_mipmap's entry, called directly.
const MIPMAP_TESTS: &str = r#"
    /// `generate_mipmap` refuses each key not held (answering 0), and answers the implementation's flag as 2 for true
    /// and 1 for false, every number and the format carried whole.
    ///
    /// A screen not served, a context not held and a resource not held; with every key held the implementation receives
    /// the call as given, answering true, then false (tests/served.rs gives a panic of it: Mesa is given false).
    #[test]
    fn generate_mipmap_refuses_each_key_not_held() {
        use crate::flat::FlatResourceTemplate;
        for truth in [true, false] {
            let recording = Recording::answering(wcontainers_gallium_recording::Answers { truth: Some(truth), ..wcontainers_gallium_recording::Answers::default() });
            let log = Arc::clone(&recording.log);
            let key = registry::keep_screen(Arc::new(Served::new(recording)));
            let context = context_create::<Recording>(key, 0, 0, 0);
            let resource = resource_create::<Recording>(key, 0, FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 });
            assert!(context != 0 && resource != 0, "a context and a resource made");
            let made = log.calls().len();
            let generate = |screen: usize, through: usize, resource: usize| super::generate_mipmap::<Recording>(screen, through, resource, 0x8001_0005, 0x8001_0001, 0x8001_0002, 0x8001_0003, 0x8001_0004);
            assert_eq!([generate(NEVER_HANDED_OUT, context, resource), generate(key, NEVER_HANDED_OUT, resource), generate(key, context, NEVER_HANDED_OUT)], [0, 0, 0], "every call refused");
            assert_eq!(log.calls().get(made..), Some(&[][..]), "nothing reached");
            assert_eq!(generate(key, context, resource), if truth { 2 } else { 1 }, "the implementation's answer");
            let object = wcontainers_gallium_recording::Object::new("Resource", 0);
            let format = wcontainers_gallium::values::Format(0x8001_0005);
            let expected = [format!("generate_mipmap resource {object:?} format {format:?} base_level 2147549185 last_level 2147549186 first_layer 2147549187 last_layer 2147549188")];
            assert_eq!(log.calls().get(made..), Some(&expected[..]), "the call as given");
            assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, "the resource let go");
            assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
            assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
            assert_eq!(log.alive(), 0, "nothing of the implementation left");
        }
    }
"#;

/// The unit test of serve.rs for clear's entry, called directly.
const CLEAR_TESTS: &str = r#"
    /// `clear` refuses each key not held and a scissor's byte other than 0 or 1, and carries the rest whole.
    ///
    /// A screen not served, a context not held, and the byte saying whether a scissor is given at 2; with every key held
    /// the implementation receives the scissor given, then none (its copy, of other numbers, never read), the four words
    /// of the color and the depth whole.
    #[test]
    fn clear_refuses_each_key_not_held() {
        use crate::flat::FlatScissorState;
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        assert!(context != 0, "a context made");
        let made = log.calls().len();
        let scissor = FlatScissorState { minx: 0x8001, miny: 0x8002, maxx: 0x8003, maxy: 0x8004 };
        let clear = |screen: usize, through: usize, given: u8| super::clear::<Recording>(screen, through, 0x8001_0001, 0x8001_0002, 0xa5, given, scissor, 0x8001_0003, 0x8001_0004, 0x8001_0005, 0x8001_0006, -0.1875, 0x8001_0007);
        clear(NEVER_HANDED_OUT, context, 1);
        clear(key, NEVER_HANDED_OUT, 1);
        clear(key, context, 2);
        assert_eq!(log.calls().get(made..), Some(&[][..]), "every call refused");
        clear(key, context, 1);
        clear(key, context, 0);
        let given = wcontainers_gallium::ScissorState { minx: 0x8001, miny: 0x8002, maxx: 0x8003, maxy: 0x8004 };
        let color = [0x8001_0003_u32, 0x8001_0004, 0x8001_0005, 0x8001_0006];
        let expected = [
            format!("clear buffers 2147549185 color_clear_mask 2147549186 stencil_clear_mask 165 scissor_state {:?} color {color:?} depth -0.1875 stencil 2147549191", Some(&given)),
            format!("clear buffers 2147549185 color_clear_mask 2147549186 stencil_clear_mask 165 scissor_state None color {color:?} depth -0.1875 stencil 2147549191"),
        ];
        assert_eq!(log.calls().get(made..), Some(&expected[..]), "the calls as given");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }
"#;

/// The unit test of serve.rs for the surfaces' clears and the grid's launch, called directly.
const CLEAR_SURFACE_TESTS: &str = r#"
    /// `clear_render_target`, `clear_depth_stencil` and `launch_grid` refuse each key not held and a flag's byte other than 0
    /// or 1, and carry the rest whole.
    ///
    /// A screen not served, a context not held, a surface's or a grid's resource not held, and the render condition's byte
    /// at 2 reach nothing; with every key held and the byte 0 or 1, the implementation receives the surface naming the
    /// resource, the flag as given, and the grid with no resource named.
    #[test]
    fn surface_clears_refuse_each_key_not_held() {
        use crate::flat::FlatGridInfo;
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        assert!(context != 0, "a context made");
        let resource = resource_create::<Recording>(key, 0, crate::flat::FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 });
        assert!(resource != 0, "a resource made");
        let made = log.calls().len();
        let surface = |texture: usize| FlatSurface { reference: FlatReference { count: -7 }, format: 9, nr_samples: 4, first_layer: 2, last_layer: 3, level: 0x8001_0001, texture };
        let target = |screen: usize, through: usize, texture: usize, condition: u8| super::clear_render_target::<Recording>(screen, through, surface(texture), 0x8001_0002, 0x8001_0003, 0x8001_0004, 0x8001_0005, 0x8001_0006, 0x8001_0007, 0x8001_0008, 0x8001_0009, condition);
        let depth = |screen: usize, through: usize, texture: usize, condition: u8| super::clear_depth_stencil::<Recording>(screen, through, surface(texture), 0x8001_000a, 0.75, 0x8001_000b, 0x8001_000c, 0x8001_000d, 0x8001_000e, 0x8001_000f, condition);
        let grid = |indirect: usize| FlatGridInfo { variable_shared_mem: 1, work_dim: 2, block: [3, 4, 5], last_block: [6, 7, 8], grid: [9, 10, 11], grid_base: [12, 13, 14], indirect, indirect_offset: 15, indirect_stride: 16, draw_count: 17, indirect_draw_count_offset: 18, indirect_draw_count: 0 };
        target(NEVER_HANDED_OUT, context, resource, 1);
        target(key, NEVER_HANDED_OUT, resource, 1);
        target(key, context, NEVER_HANDED_OUT, 1);
        target(key, context, resource, 2);
        depth(NEVER_HANDED_OUT, context, resource, 0);
        depth(key, NEVER_HANDED_OUT, resource, 0);
        depth(key, context, NEVER_HANDED_OUT, 0);
        depth(key, context, resource, 2);
        super::launch_grid::<Recording>(NEVER_HANDED_OUT, context, grid(0));
        super::launch_grid::<Recording>(key, NEVER_HANDED_OUT, grid(0));
        super::launch_grid::<Recording>(key, context, grid(NEVER_HANDED_OUT));
        assert_eq!(log.calls().get(made..), Some(&[][..]), "every call refused");
        target(key, context, resource, 1);
        target(key, context, resource, 0);
        depth(key, context, resource, 1);
        depth(key, context, resource, 0);
        super::launch_grid::<Recording>(key, context, grid(0));
        let object = Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0));
        let owned = wcontainers_gallium::Surface { reference: wcontainers_gallium::Reference { count: -7 }, format: wcontainers_gallium::values::Format(9), nr_samples: 4, first_layer: 2, last_layer: 3, level: 0x8001_0001, texture: Some(&object) };
        let color = [0x8001_0002_u32, 0x8001_0003, 0x8001_0004, 0x8001_0005];
        let launched = wcontainers_gallium::GridInfo::<wcontainers_gallium_recording::Object> { variable_shared_mem: 1, work_dim: 2, block: [3, 4, 5], last_block: [6, 7, 8], grid: [9, 10, 11], grid_base: [12, 13, 14], indirect: None, indirect_offset: 15, indirect_stride: 16, draw_count: 17, indirect_draw_count_offset: 18, indirect_draw_count: None };
        let expected = [
            format!("clear_render_target dst {owned:?} color {color:?} dstx 2147549190 dsty 2147549191 width 2147549192 height 2147549193 render_condition_enabled true"),
            format!("clear_render_target dst {owned:?} color {color:?} dstx 2147549190 dsty 2147549191 width 2147549192 height 2147549193 render_condition_enabled false"),
            format!("clear_depth_stencil dst {owned:?} clear_flags 2147549194 depth 0.75 stencil 2147549195 dstx 2147549196 dsty 2147549197 width 2147549198 height 2147549199 render_condition_enabled true"),
            format!("clear_depth_stencil dst {owned:?} clear_flags 2147549194 depth 0.75 stencil 2147549195 dstx 2147549196 dsty 2147549197 width 2147549198 height 2147549199 render_condition_enabled false"),
            format!("launch_grid info {launched:?}"),
        ];
        assert_eq!(log.calls().get(made..), Some(&expected[..]), "the calls as given");
        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, "the resource let go");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }
"#;

/// The unit test of serve.rs for the mappings' entries, called directly.
const MAPPING_TESTS: &str = r#"
    /// A map, `mapped_bytes`, a flush and an unmap each refuse a key not held, reaching nothing; `mapped_bytes` copies a
    /// mapping's bytes into C's once and refuses after; a flush or an unmap of another length than lent is refused; a
    /// mapping goes back by the unmap of the map that made it, once, whichever unmap is called; and a mapping C gives no
    /// bytes for, or another length, goes back at once with its bytes unchanged.
    #[test]
    fn mappings_refuse_each_key_not_held_and_lend_once() {
        use crate::flat::FlatPipeBox;
        use wcontainers_gallium_recording::{MAPPED_BYTES, Object, mapped_bytes, mapped_strides};
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        assert!(context != 0, "a context made");
        let resource = resource_create::<Recording>(key, 0, crate::flat::FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 });
        assert!(resource != 0, "a resource made");
        let made = log.calls().len();
        let mapped_box = FlatPipeBox { x: -0x1_0001, width: 0x1_0002, y: -0x1_0003, height: 0x1_0004, z: -0x105, depth: 0x106 };
        for (screen, through, read) in [(NEVER_HANDED_OUT, context, resource), (key, NEVER_HANDED_OUT, resource), (key, context, NEVER_HANDED_OUT)] {
            assert_eq!(super::buffer_map::<Recording>(screen, through, read, 1, 3, mapped_box), super::Lent::NONE);
            assert_eq!(super::transfer_map::<Recording>(screen, through, read, 1, 3, mapped_box), super::Lent::NONE);
        }
        assert_eq!(log.calls().get(made..), Some(&[][..]), "every map refused");
        let lent = super::buffer_map::<Recording>(key, context, resource, 1, 3, mapped_box);
        let (stride, layer_stride) = mapped_strides(1);
        assert_eq!((lent.length, lent.stride, lent.layer_stride), (MAPPED_BYTES, stride, layer_stride), "the mapping's length and strides");
        let mut bytes = vec![0_u8; MAPPED_BYTES];
        assert_eq!(super::mapped_bytes::<Recording>(NEVER_HANDED_OUT, context, lent.key, bytes.as_mut_ptr(), MAPPED_BYTES), 0);
        assert_eq!(super::mapped_bytes::<Recording>(key, NEVER_HANDED_OUT, lent.key, bytes.as_mut_ptr(), MAPPED_BYTES), 0);
        assert_eq!(super::mapped_bytes::<Recording>(key, context, NEVER_HANDED_OUT, bytes.as_mut_ptr(), MAPPED_BYTES), 0);
        assert_eq!(bytes, vec![0; MAPPED_BYTES], "nothing copied for a key not held");
        assert_eq!(super::mapped_bytes::<Recording>(key, context, lent.key, bytes.as_mut_ptr(), MAPPED_BYTES), 1);
        assert_eq!(bytes, mapped_bytes(1), "the implementation's bytes copied into C's");
        let mut again = vec![0_u8; MAPPED_BYTES];
        assert_eq!(super::mapped_bytes::<Recording>(key, context, lent.key, again.as_mut_ptr(), MAPPED_BYTES), 0, "copied once");
        assert_eq!(again, vec![0; MAPPED_BYTES], "nothing copied the second time");
        let written: Vec<u8> = (0..MAPPED_BYTES).map(|at| u8::try_from(at + 7).unwrap_or(0)).collect();
        let region = FlatPipeBox { x: -0x1_0011, width: 0x1_0012, y: -0x1_0013, height: 0x1_0014, z: -0x115, depth: 0x116 };
        super::transfer_flush_region::<Recording>(key, context, lent.key, written.as_ptr(), MAPPED_BYTES - 1, region);
        super::transfer_flush_region::<Recording>(key, context, NEVER_HANDED_OUT, written.as_ptr(), MAPPED_BYTES, region);
        super::transfer_flush_region::<Recording>(NEVER_HANDED_OUT, context, lent.key, written.as_ptr(), MAPPED_BYTES, region);
        super::transfer_flush_region::<Recording>(key, NEVER_HANDED_OUT, lent.key, written.as_ptr(), MAPPED_BYTES, region);
        assert_eq!(super::buffer_unmap::<Recording>(key, context, lent.key, written.as_ptr(), MAPPED_BYTES - 1), 0, "another length refused");
        assert_eq!(super::buffer_unmap::<Recording>(key, context, NEVER_HANDED_OUT, written.as_ptr(), MAPPED_BYTES), 0);
        assert_eq!(super::buffer_unmap::<Recording>(NEVER_HANDED_OUT, context, lent.key, written.as_ptr(), MAPPED_BYTES), 0);
        assert_eq!(super::buffer_unmap::<Recording>(key, NEVER_HANDED_OUT, lent.key, written.as_ptr(), MAPPED_BYTES), 0);
        assert_eq!(super::transfer_unmap::<Recording>(key, context, lent.key, written.as_ptr(), MAPPED_BYTES + 1), 0, "another length refused through the helper's too");
        assert_eq!(log.calls().get(made + 1..), Some(&[][..]), "every flush and unmap refused");
        super::transfer_flush_region::<Recording>(key, context, lent.key, written.as_ptr(), MAPPED_BYTES, region);
        assert_eq!(super::transfer_unmap::<Recording>(key, context, lent.key, written.as_ptr(), MAPPED_BYTES), 1, "given back");
        assert_eq!(super::buffer_unmap::<Recording>(key, context, lent.key, written.as_ptr(), MAPPED_BYTES), 0, "given back once");
        let helper = super::transfer_map::<Recording>(key, context, resource, 2, 2, mapped_box);
        assert_eq!(super::mapped_bytes::<Recording>(key, context, helper.key, core::ptr::null_mut(), 0), 0, "no bytes: given back");
        let short = super::transfer_map::<Recording>(key, context, resource, 3, 1, mapped_box);
        let mut shorter = vec![0_u8; MAPPED_BYTES - 1];
        assert_eq!(super::mapped_bytes::<Recording>(key, context, short.key, shorter.as_mut_ptr(), MAPPED_BYTES - 1), 0, "another length: given back");
        assert_eq!(shorter, vec![0; MAPPED_BYTES - 1], "nothing copied into another length");
        assert_eq!(super::transfer_unmap::<Recording>(key, context, helper.key, written.as_ptr(), MAPPED_BYTES), 0, "the key went with it");
        let object = Object::new("Resource", 0);
        let (owned_box, owned_region) = (mapped_box.owned(&crate::held::Held::<Recording>::new()), region.owned(&crate::held::Held::<Recording>::new()));
        let expected = [
            format!("buffer_map resource {object:?} level 1 usage MapFlags(3) arg4 {owned_box:?}"),
            format!("helper_transfer_flush_region ptrans {:?} written {written:?} box_ {owned_region:?}", Object::new("Mapping", 1)),
            format!("buffer_unmap transfer {:?} written {written:?}", Object::new("Mapping", 1)),
            format!("helper_transfer_map prsc {object:?} level 2 usage MapFlags(2) box_ {owned_box:?}"),
            format!("helper_transfer_unmap ptrans {:?} written {:?}", Object::new("Mapping", 2), mapped_bytes(2)),
            format!("helper_transfer_map prsc {object:?} level 3 usage MapFlags(1) box_ {owned_box:?}"),
            format!("helper_transfer_unmap ptrans {:?} written {:?}", Object::new("Mapping", 3), mapped_bytes(3)),
        ];
        assert_eq!(log.calls().get(made..), Some(&expected[..]), "the calls as given");
        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, "the resource let go");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }
"#;

/// The unit test of serve.rs for a mapping of one byte, called directly.
const ONE_BYTE_MAPPING_TESTS: &str = r#"
    /// A mapping of one byte is lent, flushed and given back whole, through each map and each unmap: the byte the
    /// implementation made is copied into C's, and the byte C wrote reaches the implementation.
    #[test]
    fn a_mapping_of_one_byte_crosses_whole() {
        use crate::flat::FlatPipeBox;
        use wcontainers_gallium_recording::{Answers, Object};
        let recording = Recording::answering(Answers { bytes: Some(vec![0x42]), ..Answers::default() });
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        let resource = resource_create::<Recording>(key, 0, crate::flat::FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 });
        let made = log.calls().len();
        let mapped_box = FlatPipeBox { x: 1, width: 1, y: 0, height: 1, z: 0, depth: 1 };
        let written = [0x77_u8];
        for helper in [false, true] {
            let lent = if helper { super::transfer_map::<Recording>(key, context, resource, 0, 2, mapped_box) } else { super::buffer_map::<Recording>(key, context, resource, 0, 2, mapped_box) };
            assert_eq!(lent.length, 1, "one byte lent");
            let mut bytes = [0_u8; 1];
            assert_eq!(super::mapped_bytes::<Recording>(key, context, lent.key, bytes.as_mut_ptr(), 1), 1);
            assert_eq!(bytes, [0x42], "the implementation's byte copied into C's");
            super::transfer_flush_region::<Recording>(key, context, lent.key, written.as_ptr(), 1, mapped_box);
            let given = if helper { super::transfer_unmap::<Recording>(key, context, lent.key, written.as_ptr(), 1) } else { super::buffer_unmap::<Recording>(key, context, lent.key, written.as_ptr(), 1) };
            assert_eq!(given, 1, "given back");
        }
        let object = Object::new("Resource", 0);
        let owned_box = mapped_box.owned(&crate::held::Held::<Recording>::new());
        let expected = [
            format!("buffer_map resource {object:?} level 0 usage MapFlags(2) arg4 {owned_box:?}"),
            format!("helper_transfer_flush_region ptrans {:?} written [119] box_ {owned_box:?}", Object::new("Mapping", 1)),
            format!("buffer_unmap transfer {:?} written [119]", Object::new("Mapping", 1)),
            format!("helper_transfer_map prsc {object:?} level 0 usage MapFlags(2) box_ {owned_box:?}"),
            format!("helper_transfer_flush_region ptrans {:?} written [119] box_ {owned_box:?}", Object::new("Mapping", 2)),
            format!("helper_transfer_unmap ptrans {:?} written [119]", Object::new("Mapping", 2)),
        ];
        assert_eq!(log.calls().get(made..), Some(&expected[..]), "the calls as given");
        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, "the resource let go");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }
"#;

/// The unit test of serve.rs for the shader images' entry, called directly.
const IMAGE_TESTS: &str = r#"
    /// `set_shader_images` refuses a key not held and the byte saying whether views are given at other than 0 or 1, and
    /// carries the rest whole: two views given (a count of 2), then none given with a count of 3, the stage negative too.
    /// Every member of the union reaches the implementation as C copied it, each number a value of its own and the two
    /// flags different from each other (C selects the member, serve.rs reads them all).
    #[test]
    fn images_refuse_each_key_not_held() {
        use crate::flat::{FlatImageView, FlatImageViewU, FlatImageViewUBuf, FlatImageViewUTex, FlatTex2dFromBuf};
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        assert!(context != 0, "a context made");
        let resource = resource_create::<Recording>(key, 0, crate::flat::FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 });
        assert!(resource != 0, "a resource made");
        let made = log.calls().len();
        let union = FlatImageViewU { tex: FlatImageViewUTex { first_layer: 0x8009, last_layer: 0x800a, level: 0x8b, single_layer_view: 1, is_2d_view_of_3d: 0 }, buf: FlatImageViewUBuf { offset: 0x8001_0003, size: 0x8001_0004 }, tex2d_from_buf: FlatTex2dFromBuf { offset: 0x8001_000c, row_stride: 0x800d, width: 0x800e, height: 0x800f } };
        let views = |held: usize| [FlatImageView { resource: held, format: 0x8001_0001, access: 0x8002, shader_access: 0x8003, u: union }, FlatImageView { resource: 0, format: 0x8001_0002, access: 0x8004, shader_access: 0x8005, u: union }];
        let images = |screen: usize, through: usize, count: u32, given: u8, list: [FlatImageView; 2]| super::set_shader_images::<Recording>(screen, through, -3, 0x8001_0007, count, 0x8001_0008, given, list.as_ptr());
        images(NEVER_HANDED_OUT, context, 2, 1, views(resource));
        images(key, NEVER_HANDED_OUT, 2, 1, views(resource));
        images(key, context, 2, 1, views(NEVER_HANDED_OUT));
        images(key, context, 2, 2, views(resource));
        assert_eq!(log.calls().get(made..), Some(&[][..]), "every call refused");
        images(key, context, 2, 1, views(resource));
        images(key, context, 3, 0, views(NEVER_HANDED_OUT));
        let object = Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0));
        let owned_union = wcontainers_gallium::ImageViewU { tex: wcontainers_gallium::ImageViewUTex { first_layer: 0x8009, last_layer: 0x800a, level: 0x8b, single_layer_view: true, is_2d_view_of_3d: false }, buf: wcontainers_gallium::ImageViewUBuf { offset: 0x8001_0003, size: 0x8001_0004 }, tex2d_from_buf: wcontainers_gallium::Tex2dFromBuf { offset: 0x8001_000c, row_stride: 0x800d, width: 0x800e, height: 0x800f } };
        let set = [
            wcontainers_gallium::ImageView { resource: Some(&object), format: wcontainers_gallium::values::Format(0x8001_0001), access: 0x8002, shader_access: 0x8003, u: owned_union },
            wcontainers_gallium::ImageView { resource: None, format: wcontainers_gallium::values::Format(0x8001_0002), access: 0x8004, shader_access: 0x8005, u: owned_union },
        ];
        let none: Option<&[wcontainers_gallium::ImageView<'_, wcontainers_gallium_recording::Object>]> = None;
        let expected = [
            format!("set_shader_images shader MesaShaderStage(-3) start_slot 2147549191 count 2 unbind_num_trailing_slots 2147549192 images {:?}", Some(&set[..])),
            format!("set_shader_images shader MesaShaderStage(-3) start_slot 2147549191 count 3 unbind_num_trailing_slots 2147549192 images {none:?}"),
        ];
        assert_eq!(log.calls().get(made..), Some(&expected[..]), "the calls as given");
        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, "the resource let go");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }
"#;

/// The unit test of serve.rs for the vertex buffers' and the shader buffers' entries, called directly.
const BUFFER_TESTS: &str = r#"
    /// `set_vertex_buffers` and `set_shader_buffers` refuse each key not held, a vertex buffer's user flag and the byte
    /// saying whether shader buffers are given at other than 0 or 1, and carry the rest whole.
    ///
    /// With every key held the implementation receives the vertex buffers, then the shader buffers given (a count of 2),
    /// then none given with a count of 3, the stage negative too.
    #[test]
    fn buffers_refuse_each_key_not_held() {
        use crate::flat::{FlatShaderBuffer, FlatVertexBuffer, FlatVertexBufferBuffer};
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        assert!(context != 0, "a context made");
        let resource = resource_create::<Recording>(key, 0, crate::flat::FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 });
        assert!(resource != 0, "a resource made");
        let made = log.calls().len();
        let vertex = |user: u8, held: usize| [FlatVertexBuffer { is_user_buffer: user, buffer_offset: 0x8001_0001, buffer: FlatVertexBufferBuffer { resource: held } }, FlatVertexBuffer { is_user_buffer: 0, buffer_offset: 0x8001_0002, buffer: FlatVertexBufferBuffer { resource: 0 } }];
        let shader = |held: usize| [FlatShaderBuffer { buffer: held, buffer_offset: 0x8001_0003, buffer_size: 0x8001_0004 }, FlatShaderBuffer { buffer: 0, buffer_offset: 0x8001_0005, buffer_size: 0x8001_0006 }];
        let vertices = |screen: usize, through: usize, list: [FlatVertexBuffer; 2]| super::set_vertex_buffers::<Recording>(screen, through, list.as_ptr(), list.len());
        let shaders = |screen: usize, through: usize, count: u32, given: u8, list: [FlatShaderBuffer; 2]| super::set_shader_buffers::<Recording>(screen, through, -3, 0x8001_0007, count, given, list.as_ptr(), 0x8001_0008);
        vertices(NEVER_HANDED_OUT, context, vertex(0, resource));
        vertices(key, NEVER_HANDED_OUT, vertex(0, resource));
        vertices(key, context, vertex(0, NEVER_HANDED_OUT));
        vertices(key, context, vertex(2, resource));
        shaders(NEVER_HANDED_OUT, context, 2, 1, shader(resource));
        shaders(key, NEVER_HANDED_OUT, 2, 1, shader(resource));
        shaders(key, context, 2, 1, shader(NEVER_HANDED_OUT));
        shaders(key, context, 2, 2, shader(resource));
        assert_eq!(log.calls().get(made..), Some(&[][..]), "every call refused");
        vertices(key, context, vertex(0, resource));
        shaders(key, context, 2, 1, shader(resource));
        shaders(key, context, 3, 0, shader(NEVER_HANDED_OUT));
        let object = Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0));
        let vertex_set = [
            wcontainers_gallium::VertexBuffer { is_user_buffer: false, buffer_offset: 0x8001_0001, buffer: wcontainers_gallium::VertexBufferBuffer { resource: Some(&object) } },
            wcontainers_gallium::VertexBuffer { is_user_buffer: false, buffer_offset: 0x8001_0002, buffer: wcontainers_gallium::VertexBufferBuffer { resource: None } },
        ];
        let shader_set = [wcontainers_gallium::ShaderBuffer { buffer: Some(&object), buffer_offset: 0x8001_0003, buffer_size: 0x8001_0004 }, wcontainers_gallium::ShaderBuffer { buffer: None, buffer_offset: 0x8001_0005, buffer_size: 0x8001_0006 }];
        let none: Option<&[wcontainers_gallium::ShaderBuffer<'_, wcontainers_gallium_recording::Object>]> = None;
        let expected = [
            format!("set_vertex_buffers arg2 {:?}", &vertex_set[..]),
            format!("set_shader_buffers shader MesaShaderStage(-3) start_slot 2147549191 count 2 buffers {:?} writable_bitmask 2147549192", Some(&shader_set[..])),
            format!("set_shader_buffers shader MesaShaderStage(-3) start_slot 2147549191 count 3 buffers {none:?} writable_bitmask 2147549192"),
        ];
        assert_eq!(log.calls().get(made..), Some(&expected[..]), "the calls as given");
        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, "the resource let go");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }

    /// `set_constant_buffer` refuses a screen, a context or a resource not held, a given byte past 1, and constants the
    /// buffer names but that are not held as C copied them (C's length other than the buffer's size): refused, never
    /// taken as none. With every key held the implementation receives a resource's range, one constant byte lent from
    /// C's copy (its offset the resource's, not applied), and none.
    #[test]
    fn constant_buffers_refuse_each_key_not_held() {
        use crate::flat::FlatConstantBuffer;
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        assert!(context != 0, "a context made");
        let resource = resource_create::<Recording>(key, 0, crate::flat::FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 });
        assert!(resource != 0, "a resource made");
        let made = log.calls().len();
        let constants = [0x81_u8, 0x92, 0xa3];
        let address = constants.as_ptr().expose_provenance();
        let buffer = |held: usize, user: usize, size: u32| FlatConstantBuffer { buffer: held, buffer_offset: 0x8001_0001, buffer_size: size, user_buffer: user };
        let set = |screen: usize, through: usize, given: u8, flat: FlatConstantBuffer, copy: &[u8]| super::set_constant_buffer::<Recording>(screen, through, -3, 0x8001_0002, given, flat, copy.as_ptr(), copy.len());
        set(NEVER_HANDED_OUT, context, 1, buffer(resource, 0, 4), &[]);
        set(key, NEVER_HANDED_OUT, 1, buffer(resource, 0, 4), &[]);
        set(key, context, 1, buffer(NEVER_HANDED_OUT, 0, 4), &[]);
        set(key, context, 2, buffer(resource, 0, 4), &[]);
        set(key, context, 1, buffer(0, address, 3), constants.get(..2).unwrap_or_default());
        assert_eq!(log.calls().get(made..), Some(&[][..]), "every call refused");
        set(key, context, 1, buffer(resource, 0, 4), &[]);
        set(key, context, 1, buffer(0, address, 1), constants.get(..1).unwrap_or_default());
        set(key, context, 0, buffer(0, 0, 0), &[]);
        let object = Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0));
        let ranged = wcontainers_gallium::ConstantBuffer { buffer: Some(&object), buffer_offset: 0x8001_0001, buffer_size: 4, user_buffer: None };
        let client: wcontainers_gallium::ConstantBuffer<'_, wcontainers_gallium_recording::Object> = wcontainers_gallium::ConstantBuffer { buffer: None, buffer_offset: 0x8001_0001, buffer_size: 1, user_buffer: constants.get(..1) };
        let expected = [
            format!("set_constant_buffer shader MesaShaderStage(-3) index 2147549186 buf {:?}", Some(&ranged)),
            format!("set_constant_buffer shader MesaShaderStage(-3) index 2147549186 buf {:?}", Some(&client)),
            "set_constant_buffer shader MesaShaderStage(-3) index 2147549186 buf None".to_string(),
        ];
        assert_eq!(log.calls().get(made..), Some(&expected[..]), "the calls as given");
        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, "the resource let go");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context destroyed");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.alive(), 0, "nothing of the implementation left");
    }
"#;

/// The unit tests of each state's deleter (one each, in serve.rs's tests): given a key not held (a screen not served, a
/// context not held, a state not held, none) or a state another call holds at this moment, it is refused, reaching no
/// implementation, ending nothing and leaving the state held; with every key held, the implementation receives the very
/// state of its key, and that state alone leaves the map.
fn deleting_tests() -> String {
    let mut tests = String::new();
    for (structure, pointer, how) in SLICE {
        let Served::Delete(kind) = how else { continue };
        let field = field_of(kind);
        let _ = write!(
            tests,
            "\n    /// `{structure}.{pointer}` given a key not held (a screen not served, a context not held, a state not held, none)\n    /// or a state another call holds is refused: nothing reaches the implementation, nothing ends, and both states stay\n    /// held. With every key held the implementation receives the very state of its key, which alone leaves the map.\n    #[test]\n    fn {pointer}_refuses_each_key_not_held() {{\n        let recording = Recording::new();\n        let log = Arc::clone(&recording.log);\n        let served = Arc::new(Served::new(recording));\n        let key = registry::keep_screen(Arc::clone(&served));\n        let context = served.contexts.insert(RecordingContext::new(&log));\n        let other = served.{field}.insert(log.made(\"{kind}\"));\n        let state = served.{field}.insert(log.made(\"{kind}\"));\n        for (screen, given, object) in [(NEVER_HANDED_OUT, context, state), (key, NEVER_HANDED_OUT, state), (key, context, NEVER_HANDED_OUT), (key, context, 0)] {{\n            super::{pointer}::<Recording>(screen, given, object);\n        }}\n        let in_call = served.{field}.get(state);\n        super::{pointer}::<Recording>(key, context, state);\n        drop(in_call);\n        assert!(log.calls().is_empty(), \"refused, reaching nothing: {{:?}}\", log.calls());\n        assert!(log.deaths().is_empty(), \"nothing ended: {{:?}}\", log.deaths());\n        assert_eq!(served.{field}.get(state).map(|held| held.number), Some(1), \"the state still held at its key\");\n        assert_eq!(served.{field}.get(other).map(|held| held.number), Some(0), \"the other state still held at its key\");\n        super::{pointer}::<Recording>(key, context, state);\n        assert_eq!(log.calls(), [format!(\"{pointer} arg1 {{:?}}\", wcontainers_gallium_recording::Object::new(\"{kind}\", 1))], \"the state of its key given back\");\n        assert!(served.{field}.get(state).is_none(), \"the state given back left the map\");\n        assert_eq!(served.{field}.get(other).map(|held| held.number), Some(0), \"the other state still held\");\n        assert_eq!(screen_destroy::<Recording>(key, 0), 1, \"the screen's own destroy\");\n    }}\n"
        );
    }
    tests
}

pub fn generate(header: &Header, values: &crate::gallium_values::Values) -> Result<(String, String, String, String), String> {
    let declared = |ty: &str| values.enumerations.iter().find(|enumeration| enumeration.rust == ty).map(|enumeration| enumeration.values.iter().map(|(name, _)| name.clone()).collect()).unwrap_or_default();
    // Rust.
    let mut rust = String::new();
    let mut table = String::new();
    let mut filled = String::new();
    for (structure, pointer, how) in SLICE {
        let name = entry_name(structure, pointer);
        if let Served::MakeList(_, taken, _) | Served::SetSlots(taken, _) = how
            && crate::gallium_glue::names_objects(taken, header)
        {
            return Err(format!("{pointer}: a list of {taken}, which names objects, is not held for the call"));
        }
        let (Some((_, _, params, ret)), Some(function)) = (entry_types(*how), rust_function(structure, pointer, *how, &|taken| crate::gallium_glue::refuses(taken, header), &|taken| crate::gallium_glue::names_objects(taken, header), &declared)) else { continue };
        let params = if params.is_empty() { String::new() } else { format!(", {}", params.split(", ").map(|param| param.split(": ").nth(1).unwrap_or_default()).collect::<Vec<_>>().join(", ")) };
        let _ = writeln!(table, "    /// `{structure}.{pointer}`.\n    {name}: extern \"C\" fn(usize, usize{params}){},", returning(ret));
        let _ = writeln!(filled, "            {name}: {name}::<G>,");
        rust.push_str(&function);
        rust.push('\n');
    }
    rust.push_str(HELD_QUERY_RUST);
    // The screen's capabilities (G5), asked once while serve.c makes the screen.
    table.push_str(CAPS_TABLE_RUST);
    filled.push_str("            shader_caps: shader_caps::<G>,\n            caps: caps::<G>,\n            compute_caps: compute_caps::<G>,\n");
    rust.push_str(CAPS_RUST);
    table.push_str(MAPPED_TABLE_RUST);
    filled.push_str("            mapped_bytes: mapped_bytes::<G>,\n");
    rust.push_str(MAPPED_RUST);
    let kinds_bound: Vec<String> = HELD.iter().map(|(kind, _)| *kind).chain(COUNTED_HELD.iter().map(|counted| counted.kind)).chain(QUERY_KINDS.iter().copied()).chain(["Fence", "Mapping"]).map(|kind| format!("{kind}: Send + Sync")).collect();
    // (A context's counted objects end before the contexts, the screen's after them.)
    let counted_maps = |by_context: bool| -> String { COUNTED_HELD.iter().filter(|counted| counted.by_context == by_context).map(|counted| format!("    /// The glue's handle of each {} Mesa holds (one for all of Mesa's references), by key.\n    pub {}: Map<Arc<G::{}>>,\n", counted.kind, counted.field, counted.kind)).collect() };
    let new_counted = |by_context: bool| -> String { COUNTED_HELD.iter().filter(|counted| counted.by_context == by_context).map(|counted| format!("            {}: Map::default(),\n", counted.field)).collect() };
    let (context_counted, screen_counted) = (counted_maps(true), counted_maps(false) + "    /// The glue's handle of each fence Mesa holds (one for all of Mesa's references), by key.\n    pub fences: Map<Arc<G::Fence>>,\n");
    // (Each kind the glue holds a map of, by its handle there; any other refuses.)
    let mut held_arms: String = COUNTED_HELD
        .iter()
        .map(|counted| format!("                ObjectKind::{} => {{\n                    if let Some(object) = self.{}.get(key) {{\n                        held.{}.push((key, Arc::clone(object.get())));\n                    }}\n                }}\n", counted.kind, counted.field, counted.field))
        .collect();
    let others: Vec<String> = OBJECT_KINDS.iter().filter(|kind| counted(kind).is_err()).map(|kind| format!("ObjectKind::{kind}")).collect();
    if !others.is_empty() {
        let _ = writeln!(held_arms, "                {} => {{}}", others.join(" | "));
    }
    let (new_context_counted, new_screen_counted) = (new_counted(true), new_counted(false) + "            fences: Map::default(),\n");
    let maps: String = HELD.iter().skip(1).map(|(kind, field)| format!("    /// Each {kind} Mesa holds, by key.\n    pub {field}: Map<G::{kind}>,\n")).collect::<String>() + "    /// Each query Mesa holds, by its key for its life, as the kind it is now.\n    pub queries: Map<HeldQuery<G>>,\n    /// Each mapping Mesa holds, by key, until its unmap.\n    pub mappings: Map<HeldMapping<G>>,\n";
    let new_maps: String = HELD.iter().skip(1).map(|(_, field)| format!("            {field}: Map::default(),\n")).collect::<String>() + "            queries: Map::default(),\n            mappings: Map::default(),\n";
    let header_rust = "// Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit.\n";
    let rust_file = format!(
        "{header_rust}//! The serving glue's first slice: the screen's and the context's life, the five states, the setters of plain values and of numbers, the\n//! screen's names, the readers of plain answers, the resources, sampler views and stream output targets made, bound and let go, the framebuffer, the programs of each stage, the draws and the blits. Each entry of\n//! `Table` is called by its trampoline in serve.c with keys and flat copies by value; it finds the screen and the objects by key,\n//! refuses a key not held, and calls the implementation with no lock held. Rust follows no pointer of Mesa's.\n//! Every entry runs under `registry::guarded` (a destroy, which answers that it took its key out, guards the\n//! implementation's call alone), and every value of the implementation is dropped under a guard: a panic of the\n//! implementation is answered as a refusal and never reaches C.\n\nuse std::sync::Arc;\n\nuse wcontainers_gallium::{{Gallium, GalliumContext, values}};\n\nuse crate::flat::*;\nuse crate::held::{{Held, Keys, ObjectKind, flag}};\nuse crate::registry::{{self, Map, Shield}};\n\n/// An implementation the glue can serve: its objects may be used from Mesa's threads.\n///\n/// Its programs are the Mesa compiler bridge's: Mesa gives a driver its own `nir_shader`, which only the bridge's received\n/// program holds.\npub trait Servable: Gallium<Compiler = wcontainers_mesa_compiler_direct::Bridge, {}> + Send + Sync + 'static {{}}\n\nimpl<G: Gallium<Compiler = wcontainers_mesa_compiler_direct::Bridge, {}> + Send + Sync + 'static> Servable for G {{}}\n\n/// The most bytes of a name the glue gives Mesa (serve.c's WC_BYTES).\n///\n/// Mesa's own drivers keep their names in buffers of fixed size too.\npub const BYTES: usize = 256;\n\n/// The bytes the implementation gives Mesa (a name), as serve.c's `struct wc_bytes`.\n///\n/// C keeps all BYTES and reads them as text, which ends at the first zero byte.\n#[repr(C)]\n#[derive(Clone, Copy, Debug)]\npub struct Bytes {{\n    /// The bytes, zero after those given.\n    pub bytes: [u8; BYTES],\n}}\n\nimpl Bytes {{\n    /// The first BYTES of `given`, zero after them.\n    pub fn of(given: &[u8]) -> Bytes {{\n        let mut bytes = [0; BYTES];\n        for (to, from) in bytes.iter_mut().zip(given) {{\n            *to = *from;\n        }}\n        Bytes {{ bytes }}\n    }}\n}}\n\n/// The Rust functions serve.c's trampolines call, as serve.c's `struct wc_table` (the same order).\n#[repr(C)]\npub struct Table {{\n{table}}}\n\n/// A screen being served.\n///\n/// The objects Mesa holds by key, the implementation, and the table its trampolines call. Its fields drop as declared:\n/// the states, the contexts' counted objects (Mesa ends each while its context lives), the contexts, the screen's\n/// counted objects they may use, the screen.\npub struct Served<G: Servable> {{\n{maps}{context_counted}    /// Each context Mesa holds, by key.\n    pub contexts: Map<G::Context>,\n{screen_counted}    /// The implementation (dropped under a guard).\n    pub screen: Shield<G>,\n    /// The table serve.c's trampolines call; it lives as long as the screen is served.\n    pub table: Table,\n}}\n\nimpl<G: Servable> Served<G> {{\n    /// A screen of the implementation, with nothing held yet.\n    pub fn new(screen: G) -> Served<G> {{\n        Served {{\n{new_maps}{new_context_counted}            contexts: Map::default(),\n{new_screen_counted}            screen: Shield::new(screen),\n            table: Table {{\n{filled}            }},\n        }}\n    }}\n\n    /// The objects a call's plain data names (`keys`) that the glue holds, each by its handle.\n    ///\n    /// An object not held here, or of a kind no map lends (a context), is not: the owned value naming one is refused.\n    /// Client memory is held apart, by the entry that copied it.\n    pub fn held(&self, keys: &Keys) -> Held<G> {{\n        let mut held = Held::new();\n        for &(kind, key) in &keys.objects {{\n            match kind {{\n{held_arms}            }}\n        }}\n        held\n    }}\n}}\n\n#[cfg(mesa)]\n#[expect(unsafe_code, reason = \"serve.c defines wc_screen_create as declared here\")]\nunsafe extern \"C\" {{\n    fn wc_screen_create(key: usize, table: *const Table) -> usize;\n}}\n\n/// Serves an implementation: the address of the `struct pipe_screen` Mesa calls (a number Rust never follows), or None\n/// where C could not allocate it.\n#[cfg(mesa)]\npub fn serve<G: Servable>(screen: G) -> Option<usize> {{\n    let served = Arc::new(Served::new(screen));\n    let key = registry::keep_screen(Arc::clone(&served));\n    #[expect(unsafe_code, reason = \"serve.c: wc_screen_create takes the screen's key and a pointer to its table, which lives as long as the screen is served (the Arc kept in the registry until the screen's destroy), reads only the table's address and allocates the C screen\")]\n    // SAFETY: our own C function, given a number and a pointer to our own table, kept alive by the registry.\n    let address = unsafe {{ wc_screen_create(key, &raw const served.table) }};\n    if address == 0 {{\n        let _ = registry::take_screen::<Served<G>>(key);\n        return None;\n    }}\n    Some(address)\n}}\n\n{rust}",
        kinds_bound.join(", "),
        kinds_bound.join(", "),
    ) + UNIT_TESTS.strip_suffix("}\n").unwrap_or(UNIT_TESTS) + &deleting_tests() + DRAW_TESTS + TARGET_TESTS + BLIT_TESTS + READS_TESTS + QUERY_TESTS + FENCE_TESTS + SUBDATA_TESTS + TEXTURE_SUBDATA_TESTS + MIPMAP_TESTS + CLEAR_TESTS + CLEAR_SURFACE_TESTS + BUFFER_TESTS + IMAGE_TESTS + MAPPING_TESTS + ONE_BYTE_MAPPING_TESTS + "}\n";
    // C.
    let mut c = String::new();
    let _ = writeln!(c, "/* Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit. */\n/* The serving glue's first slice: one trampoline per pointer, flattening what Mesa passes and calling Rust's table\n * by value; C frees what it allocated only when Rust answers that it was live. */\n#include <stdatomic.h>\n#include <stdint.h>\n#include <stdlib.h>\n#include <string.h>\n\n#include \"pipe/p_context.h\"\n#include \"pipe/p_defines.h\"\n#include \"pipe/p_screen.h\"\n#include \"pipe/p_state.h\"\n#include \"compiler/nir/nir.h\"\n#include \"util/ralloc.h\"\n#include \"util/format/u_format.h\"\n\n#include \"flat.h\"\n#include \"table.h\"\n");
    let _ = writeln!(c, "{ALLOCATION_C}");
    let _ = writeln!(c, "{DRAW_ASSERTION_C}");
    let _ = writeln!(c, "/* One object of C's that a screen holds (a context, a resource): in the screen's list until let go of, and freed at the\n * screen's end if Mesa left it behind. `whole` is the allocation it is in. */\nstruct wc_link {{\n    struct wc_link *prev;\n    struct wc_link *next;\n    void *whole;\n}};\n");
    let named = named_kinds(header);
    let counted: String = COUNTED_HELD
        .iter()
        .map(|counted| {
            let (structure, whole, snake) = (counted.structure, c_counted(counted.kind), crate::names::snake_case(counted.kind));
            let key = if named.iter().any(|named| named.kind == counted.kind) {
                format!("/* The key C keeps beside Mesa's `{structure}` (flat.c names the object by it); 0 for none. */\nuintptr_t wc_key_of_{snake}(const struct {structure} *object)\n{{\n    return object ? ((const struct {whole} *)object)->key : 0;\n}}\n\n")
            } else {
                String::new()
            };
            format!("/* Mesa's `{structure}` as serve.c makes it, and the key of the implementation's object. */\nstruct {whole} {{\n    struct {structure} base;\n    uintptr_t key;\n    struct wc_link link;\n}};\n\n{key}")
        })
        .collect();
    c.push_str(&counted);
    c.push_str(FENCE_C);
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
        let Some((ret, params, _, _)) = entry_types(*how) else { continue };
        let params = if params.is_empty() { String::new() } else { format!(", {params}") };
        let _ = writeln!(c_table, "    {ret} (*{name})(uintptr_t screen, uintptr_t context{params});");
    }
    c_table.push_str(CAPS_TABLE_C);
    c_table.push_str(MAPPED_TABLE_C);
    // (Rust's table in a header of its own: serve.c's, and the stub table of the direct crate's own C test.)
    let table_h = format!("/* Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit. */\n/* Rust's table as serve.c calls it (serve.rs `Table`, the same order), and the bytes of a name Rust gives. */\n#ifndef WC_GALLIUM_TABLE_H\n#define WC_GALLIUM_TABLE_H\n\n#include <stdint.h>\n\n#include \"flat.h\"\n\n/* The program a stage's state carries (Mesa's compiler/nir/nir.h). */\nstruct nir_shader;\n\n/* The most bytes of a name kept (serve.rs BYTES), and the bytes Rust gives (serve.rs `Bytes`). */\n#define WC_BYTES 256\n\nstruct wc_bytes {{\n    uint8_t bytes[WC_BYTES];\n}};\n\n/* What a map's entry answers (serve.rs `Lent`): the mapping's key (0 for none), how many bytes it lends, the strides. */\nstruct wc_lent {{\n    uintptr_t key;\n    uintptr_t length;\n    uint32_t stride;\n    uint64_t layer_stride;\n}};\n\nstruct wc_table {{\n{c_table}}};\n\n/* serve.c's: the address of a screen served through `table` under `key`; 0 where C could not allocate it. */\nuintptr_t wc_screen_create(uintptr_t key, const struct wc_table *table);\n\n#endif\n");
    let _ = writeln!(c, "struct wc_screen {{\n    struct pipe_screen base;\n    uintptr_t key;\n    const struct wc_table *table;\n    /* What the screen holds of C's (its list's first and last), and the lock of that list alone, held while a link is\n     * put in or taken out, never while code of either side runs. */\n    struct wc_link held;\n    atomic_flag held_lock;\n{kept_fields}}};\n\nstruct wc_context {{\n    struct pipe_context base;\n    uintptr_t key;\n    struct wc_screen *screen;\n    struct wc_link link;\n}};\n\nstatic void wc_context_pointers(struct pipe_context *pipe);\nuintptr_t wc_screen_create(uintptr_t key, const struct wc_table *table);\nsize_t wc_table_size(void);\n\n/* Bytes Rust gave, copied into `kept` (WC_BYTES + 1 bytes, zero, so the text ends there at the latest). */\nstatic void wc_bytes_kept(const struct wc_bytes given, char *kept)\n{{\n    memcpy(kept, given.bytes, WC_BYTES);\n}}\n");
    let _ = writeln!(c, "{HELD_C}");
    let trampolines: Vec<(&str, &str, String)> = SLICE.iter().map(|(structure, pointer, how)| Ok((*structure, *pointer, c_trampoline(structure, pointer, *how)?))).collect::<Result<_, String>>()?;
    // (Every trampoline declared first: a counted object's references are let go of through its kind's own release.)
    for (_, _, trampoline) in &trampolines {
        let _ = writeln!(c, "{};", trampoline.split_once("\n{").map_or(trampoline.as_str(), |(declared, _)| declared));
    }
    c.push('\n');
    c.push_str(&counts_c()?);
    c.push_str(MAPPING_C);
    c.push('\n');
    let mut context_pointers = String::new();
    let mut screen_pointers = String::new();
    let mut vtbl_pointers = String::new();
    for (structure, pointer, trampoline) in &trampolines {
        c.push_str(trampoline);
        c.push('\n');
        let line = format!("    pipe->{pointer} = wc_{};\n", entry_name(structure, pointer));
        match *structure {
            "pipe_screen" => screen_pointers.push_str(&line.replace("pipe->", "screen->")),
            "u_transfer_vtbl" => vtbl_pointers.push_str(&format!("    .{pointer} = wc_{},\n", entry_name(structure, pointer))),
            _ => context_pointers.push_str(&line),
        }
    }
    // (Mesa's own functions, after the trampolines; each header once.)
    let mut mesa_headers = String::new();
    for (structure, pointer, header) in MESA_FILLED {
        let line = format!("    pipe->{pointer} = {};\n", mesa_function(structure, pointer)?);
        if *structure == "pipe_screen" { screen_pointers.push_str(&line.replace("pipe->", "screen->")) } else { context_pointers.push_str(&line) }
        let include = format!("#include \"{header}\"\n");
        if !mesa_headers.contains(&include) {
            mesa_headers.push_str(&include);
        }
    }
    if !c.contains("#include \"util/ralloc.h\"\n") {
        return Err("serve.c: no include of util/ralloc.h to put Mesa's headers after".to_string());
    }
    c = c.replacen("#include \"util/ralloc.h\"\n", &format!("#include \"util/ralloc.h\"\n{mesa_headers}"), 1);
    let _ = writeln!(c, "/* The transfer helper's table (Mesa's u_transfer_helper.h), whose functions Mesa's own texture_map, texture_unmap and\n * transfer_flush_region call. */\nstatic const struct u_transfer_vtbl wc_transfer_vtbl = {{\n{vtbl_pointers}}};\n\nstatic void wc_context_pointers(struct pipe_context *pipe)\n{{\n{context_pointers}}}\n\nuintptr_t wc_screen_create(uintptr_t key, const struct wc_table *table)\n{{\n    struct wc_screen *s = wc_calloc(1, sizeof *s);\n    if (!s)\n        return 0;\n    s->key = key;\n    s->table = table;\n    /* (The list's own prev is written as links come and go, and never read: zero.) */\n    s->held.next = &s->held;\n    atomic_flag_clear(&s->held_lock);\n    struct pipe_screen *screen = &s->base;\n{screen_pointers}    /* (Mesa's u_transfer_helper_create writes the helper it allocates before it returns it: it answers no failure.) */\n    screen->transfer_helper = u_transfer_helper_create(&wc_transfer_vtbl, 0);\n{CAPS_C}{kept_asked}    return (uintptr_t)screen;\n}}\n\n/* The table's size, which the Rust side checks against its own. */\nsize_t wc_table_size(void)\n{{\n    return sizeof(struct wc_table);\n}}");
    let unreached: String = UNREACHED.iter().map(|(structure, pointer, why)| format!("  {structure}.{pointer}: {why}\n")).collect();
    Ok((rust_file, c, table_h, format!("GALLIUM SERVED: {} pointers of the slice (of {} planned): {} by a trampoline, {} with Mesa's own function; {} reached by nothing, left unset\n{unreached}", SLICE.len() + MESA_FILLED.len(), PLAN.len(), SLICE.len(), MESA_FILLED.len(), UNREACHED.len())))
}

#[cfg(test)]
mod tests {
    use super::{Arg, CLEAR_DEPTH_STENCIL, COPY_REGION, DRAW_STRUCTURES, Declared, FLUSH_FRONTBUFFER, QueryCall, SET_CONSTANT_BUFFER, SET_VERTEX_BUFFERS, SLICE, Served, across, c_carried, c_fixed, c_trampoline, counts_c, entry_types, failed, lending_copies, rust_function, served_structures};
    use crate::gallium::{PLAN, Role};

    /// An entry refuses a structure exactly where its owned value can be refused: answering 0 where the entry answers,
    /// returning where it answers nothing, one structure or a list of them; where none can be, it has no refusal.
    #[test]
    fn refused_only_where_a_structure_can_be() {
        let one = |how, refusing: bool| rust_function("pipe_context", "p", how, &|_| refusing, &|_| false, &|_| Vec::new()).unwrap_or_default();
        assert!(one(Served::Set("s"), true).contains("        let Some(owned) = state.owned(&held) else { return };\n        context.p(&owned);\n"));
        assert!(one(Served::Set("s"), false).contains("        let owned = state.owned(&held);\n        context.p(&owned);\n"));
        assert!(one(Served::SetValue("s"), false).contains("        let owned = state.owned(&held);\n        context.p(owned);\n"));
        assert!(one(Served::Make("Blend", "s"), true).contains("        let Some(owned) = state.owned(&held) else { return 0 };\n        context.p(&owned).map_or(0,"));
        assert!(one(Served::Make("Blend", "s"), false).contains("        let owned = state.owned(&held);\n        context.p(&owned).map_or(0,"));
        let listed = "elements.iter().map(|element| element.owned(&held))";
        assert!(one(Served::SetSlots("s", "B"), true).contains(&format!("        let Some(owned) = {listed}.collect::<Option<Vec<_>>>() else {{ return }};\n        context.p(start_slot, &owned);\n")));
        assert!(one(Served::SetSlots("s", "B"), false).contains(&format!("        let owned: Vec<_> = {listed}.collect();\n        context.p(start_slot, &owned);\n")));
        assert!(one(Served::MakeList("VertexElements", "s", "B"), true).contains(&format!("        let Some(owned) = {listed}.collect::<Option<Vec<_>>>() else {{ return 0 }};\n")));
        assert!(one(Served::MakeList("VertexElements", "s", "B"), false).contains(&format!("        let owned: Vec<_> = {listed}.collect();\n        context.p(&owned).map_or(0, |made| served.vertex_elements.insert(made))\n")));
        for refusing in [true, false] {
            assert_eq!(one(Served::Set("s"), refusing).matches("else { return }").count(), if refusing { 3 } else { 2 }, "the screen's and the context's refusals, and the structure's where it can be");
        }
    }

    #[test]
    fn what_crosses_is_of_a_fixed_type() {
        assert_eq!(["u8", "bool", "u16", "u32"].map(c_fixed), ["uint8_t", "uint8_t", "uint32_t", "uint32_t"]);
        assert_eq!(["u64", "u32"].map(c_carried), ["uint64_t", "uint32_t"]);
        assert_eq!(["bool", "u32"].map(across), ["u8", "u32"]);
        assert_eq!([Declared::Const, Declared::Mutable].map(Declared::qualifier), ["const ", ""]);
        assert_eq!([failed(Served::Map, "Lent"), failed(Served::ScreenBytes, "Bytes"), failed(Served::Set("s"), ""), failed(Served::Set("s"), "u32")], ["Lent::NONE", "Bytes::of(&[])", "()", "0"]);
    }

    /// Checks which methods lend a copy that only a change of Mesa's memory shows: client bytes, and lists whose copies have Mesa's own layout.
    #[test]
    fn copies_only_a_change_shows_are_listed() {
        let declared = |whole: &[&str]| crate::cheader::read(&[served_structures().iter().map(|name| format!("struct {name} {{ unsigned a{}; }};\n", if whole.contains(name) { "" } else { ":3" })).collect::<std::collections::BTreeSet<_>>().into_iter().collect()]);
        let lending = |whole: &[&str]| -> std::collections::BTreeSet<&str> { lending_copies(&declared(whole)).expect("each declared").into_iter().collect() };
        assert_eq!(lending(&[]), ["buffer_subdata", "set_constant_buffer", "texture_subdata"].into());
        assert_eq!(lending(&["pipe_box", DRAW_STRUCTURES[2]]), ["buffer_subdata", "draw_vbo", "flush_frontbuffer", "set_constant_buffer", "texture_subdata"].into());
    }

    #[test]
    fn a_reading_entry_finds_what_it_names_first() {
        let entry = |pointer, args| rust_function("pipe_context", pointer, Served::Reads(args), &|_| false, &|_| false, &|_| Vec::new()).unwrap_or_default();
        let copied = [
            "        let Some(served) = registry::screen::<Served<G>>(screen) else { return };",
            "        let Some(context) = served.contexts.get(context) else { return };",
            "        let Some(dst) = served.resources.get(dst) else { return };",
            "        let Some(src) = served.resources.get(src) else { return };",
            "        let held = Held::<G>::new();",
            "        let src_box = src_box.owned(&held);",
            "        context.resource_copy_region(dst.get(), dst_level, dstx, dsty, dstz, src.get(), src_level, &src_box);",
        ];
        assert_eq!(entry("resource_copy_region", COPY_REGION).lines().skip(3).take(copied.len()).collect::<Vec<_>>(), copied);
        let cleared = entry("clear_depth_stencil", CLEAR_DEPTH_STENCIL);
        assert!(cleared.contains("dst: FlatSurface, clear_flags: u32, depth: f64, stencil: u32, dstx: u32, dsty: u32, width: u32, height: u32, render_condition_enabled: u8) {"), "{cleared}");
        let made = ["        let held = Held::<G>::new();", "        let dst = dst.owned(&held);", "        let Some(render_condition_enabled) = flag(render_condition_enabled) else { return };", "        context.clear_depth_stencil(&dst, clear_flags, depth, stencil, dstx, dsty, width, height, render_condition_enabled);"];
        assert_eq!(cleared.lines().skip(5).take(made.len()).collect::<Vec<_>>(), made);
        // What is held is made where a structure, a list of them or one that may be missing is read, and nowhere else.
        let held = [&[Arg::Number("n")][..], COPY_REGION, SET_VERTEX_BUFFERS, SET_CONSTANT_BUFFER].map(|args| entry("p", args).matches("Held::<G>::new()").count());
        assert_eq!(held, [0, 1, 1, 1]);
        // A method of the screen is asked of the screen, whether it answers or not, and may name a context or none.
        let of = |structure, how| rust_function(structure, "p", how, &|_| false, &|_| false, &|_| Vec::new()).unwrap_or_default();
        let one = &[Arg::Number("n")][..];
        for (structure, receiver, context) in [("pipe_screen", "served.screen.p(n)", "_context: usize"), ("pipe_context", "context.p(n)", " context: usize")] {
            for how in [Served::Reads(one), Served::Asks(one)] {
                let written = of(structure, how);
                assert!(written.contains(receiver) && written.contains(context), "{structure}: {written}");
            }
        }
        let presented = of("pipe_screen", Served::Reads(FLUSH_FRONTBUFFER));
        assert!(presented.contains("        let ctx = if ctx == 0 {\n            None\n        } else {\n            let Some(ctx) = served.contexts.get(ctx) else { return };\n            Some(ctx)\n        };\n"), "{presented}");
        for (call, asked) in [(QueryCall::Create, "context.create_query(query_type, index)"), (QueryCall::Destroy, "context.destroy_query(taken)"), (QueryCall::Begin, "context.begin_query(taken)"), (QueryCall::End, "context.end_query(taken)")] {
            let written = of("pipe_context", Served::Query(call));
            assert!(written.contains(asked), "{asked}: {written}");
        }
    }

    /// The readers: a name is given as the bytes C keeps; a flag as a byte; a value of the context as it is, refused with
    /// its failure; a declared value Mesa declares as itself and any other (and a refusal or a panic) as the failure's
    /// constant, which is not listed.
    #[test]
    fn readers_answer_or_fail() {
        let none = |_: &str| Vec::new();
        let named = rust_function("pipe_screen", "get_name", Served::ScreenBytes, &|_| false, &|_| false, &none).unwrap_or_default();
        assert!(named.contains("extern \"C\" fn get_name<G: Servable>(screen: usize, _context: usize) -> Bytes {\n    registry::guarded(Bytes::of(&[]), || {\n        let Some(served) = registry::screen::<Served<G>>(screen) else { return Bytes::of(&[]) };\n        Bytes::of(&served.screen.get_name())\n"), "{named}");
        let supported = rust_function("pipe_screen", "is_format_supported", Served::FormatSupported, &|_| false, &|_| false, &none).unwrap_or_default();
        assert!(supported.contains("format: u32, target: u32, sample_count: u32, storage_sample_count: u32, bindings: u32) -> u8 {\n    registry::guarded(0, || {"), "{supported}");
        assert!(supported.contains("u8::from(served.screen.is_format_supported(values::Format(format), values::TextureTarget(target), sample_count, storage_sample_count, bindings))"), "{supported}");
        let timestamp = rust_function("pipe_context", "get_timestamp", Served::ContextAnswer("uint64_t", "u64", "0", None), &|_| false, &|_| false, &none).unwrap_or_default();
        assert!(timestamp.contains("-> u64 {\n    registry::guarded(0, || {") && timestamp.contains("else { return 0 };\n        context.get_timestamp()\n"), "{timestamp}");
        let declared = |ty: &str| if ty == "S" { vec!["A".to_string(), "B".to_string(), "F".to_string()] } else { Vec::new() };
        let status = rust_function("pipe_context", "s", Served::ContextAnswer("enum s", "u32", "values::S::F.0", Some(("S", "F"))), &|_| false, &|_| false, &declared).unwrap_or_default();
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
        let made = rust_function("pipe_screen", "resource_create", Served::ScreenMake("Resource", "pipe_resource"), &|_| true, &|_| false, &|_| Vec::new()).unwrap_or_default();
        let expected = format!("extern \"C\" fn resource_create<G: Servable>(screen: usize, _context: usize, state: {flat}) -> usize {{\n    registry::guarded(0, || {{\n        let Some(served) = registry::screen::<Served<G>>(screen) else {{ return 0 }};\n        let held = Held::<G>::new();\n        let Some(owned) = state.owned(&held) else {{ return 0 }};\n        served.screen.resource_create(&owned).map_or(0, |made| served.resources.insert(Arc::new(made)))\n    }})\n}}\n");
        assert!(made.ends_with(&expected), "{made}");
        let released = rust_function("pipe_screen", "resource_destroy", Served::Release("Resource", "pipe_resource"), &|_| true, &|_| false, &|_| Vec::new()).unwrap_or_default();
        assert!(released.ends_with("extern \"C\" fn resource_destroy<G: Servable>(screen: usize, _context: usize, object: usize) -> u8 {\n    let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };\n    u8::from(served.resources.remove(object).is_some())\n}\n"), "{released}");
        assert_eq!(super::c_counted("Resource"), "wc_resource");
        assert_eq!(super::field_of("Resource"), "resources");
        assert_eq!(super::field_of("Blend"), "blend");
    }

    /// A counted object a context makes.
    ///
    /// The object read lent by the glue's handle of it (none held refuses), the template refused only where it can be,
    /// the object made kept by the glue's one handle; C makes Mesa's object with one reference of its own and one of
    /// the object read, this context, and lets go of that reference once Rust answers that the object was live, after
    /// freeing its own part. Mesa's frontend letting go of its reference is C's alone (no entry); a screen's object let
    /// go of holds nothing more.
    #[test]
    fn counted_objects_of_a_context() {
        let made = rust_function("pipe_context", "create_sampler_view", Served::ContextMake("SamplerView", "pipe_sampler_view", "Resource"), &|_| true, &|_| false, &|_| Vec::new()).unwrap_or_default();
        assert!(made.contains("(screen: usize, context: usize, read: usize, state: FlatSamplerViewTemplate) -> usize {\n    registry::guarded(0, || {\n"), "{made}");
        assert!(made.contains("        let Some(read) = served.resources.get(read) else { return 0 };\n        let held = Held::<G>::new();\n        let Some(owned) = state.owned(&held) else { return 0 };\n        context.create_sampler_view(read.get(), &owned).map_or(0, |made| served.sampler_views.insert(Arc::new(made)))\n"), "{made}");
        let c = c_trampoline("pipe_context", "create_sampler_view", Served::ContextMake("SamplerView", "pipe_sampler_view", "Resource")).unwrap_or_default();
        assert!(c.starts_with("static struct pipe_sampler_view *wc_create_sampler_view(struct pipe_context *pipe, struct pipe_resource *read, const struct pipe_sampler_view *templat)\n{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (!read || !templat)\n        return NULL;\n"), "{c}");
        assert!(c.contains("    const uintptr_t key = c->screen->table->create_sampler_view(c->screen->key, c->key, ((struct wc_resource *)read)->key, flat);\n    if (!key) {\n        free(made);\n        return NULL;\n    }\n    made->base = *templat;\n    made->base.reference.count = 1;\n    wc_resource_reference(read);\n    made->base.texture = read;\n    made->base.context = pipe;\n    made->key = key;\n    wc_hold(c->screen, &made->link, made);\n    return &made->base;\n}\n"), "{c}");
        let released = c_trampoline("pipe_context", "sampler_view_destroy", Served::Release("SamplerView", "pipe_sampler_view")).unwrap_or_default();
        assert_eq!(released, "static void wc_sampler_view_destroy(struct pipe_context *pipe, struct pipe_sampler_view *object)\n{\n    struct wc_screen *s = ((struct wc_context *)pipe)->screen;\n    if (!object)\n        return;\n    struct wc_sampler_view *held = (struct wc_sampler_view *)object;\n    if (s->table->sampler_view_destroy(s->key, 0, held->key)) {\n        struct pipe_resource *texture = held->base.texture;\n        wc_let_go(s, &held->link);\n        wc_resource_unreference(&s->base, texture);\n    }\n}\n");
        let screens = c_trampoline("pipe_screen", "resource_destroy", Served::Release("Resource", "pipe_resource")).unwrap_or_default();
        assert!(screens.ends_with("    struct wc_screen *s = (struct wc_screen *)screen;\n    if (!object)\n        return;\n    struct wc_resource *held = (struct wc_resource *)object;\n    if (s->table->resource_destroy(s->key, 0, held->key))\n        wc_let_go(s, &held->link);\n}\n"), "{screens}");
        let let_go = Served::Unreference("SamplerView");
        assert_eq!(c_trampoline("pipe_context", "sampler_view_release", let_go), Ok("static void wc_sampler_view_release(struct pipe_context *pipe, struct pipe_sampler_view *object)\n{\n    if (object)\n        wc_sampler_view_unreference(pipe, object);\n}\n".to_string()));
        assert!(entry_types(let_go).is_none() && rust_function("pipe_context", "sampler_view_release", let_go, &|_| true, &|_| false, &|_| Vec::new()).is_none(), "C's alone");
        assert_eq!(c_trampoline("pipe_context", "resource_release", Served::Unreference("Resource")), Ok("static void wc_resource_release(struct pipe_context *pipe, struct pipe_resource *object)\n{\n    if (object)\n        wc_resource_unreference(object->screen, object);\n}\n".to_string()), "a screen's object through its own screen");
        assert!(c_trampoline("pipe_context", "p", Served::Unreference("Blend")).is_err(), "a kind not counted");
    }

    /// Mesa's counts as C keeps them.
    ///
    /// A resource (counted atomically, held by a view) one more and one less, let go of through the screen at zero; a
    /// sampler view (counted as Mesa's frontend counts it, not atomically, and held by nothing) one less, let go of
    /// through a context at zero.
    #[test]
    fn counts_kept_as_mesa_keeps_them() {
        let counts = counts_c().unwrap_or_default();
        assert_eq!(counts, "/* Mesa's count of a Resource one more: a reference an object of C's holds. */\nstatic void wc_resource_reference(struct pipe_resource *object)\n{\n    __atomic_add_fetch(&object->reference.count, 1, __ATOMIC_ACQ_REL);\n}\n\n/* Mesa's count of a Resource one less; at zero it is let go of as Mesa's last reference does. */\nstatic void wc_resource_unreference(struct pipe_screen *owner, struct pipe_resource *object)\n{\n    if (__atomic_sub_fetch(&object->reference.count, 1, __ATOMIC_ACQ_REL) == 0)\n        wc_resource_destroy(owner, object);\n}\n\n/* Mesa's count of a SamplerView one less; at zero it is let go of as Mesa's last reference does. */\nstatic void wc_sampler_view_unreference(struct pipe_context *owner, struct pipe_sampler_view *object)\n{\n    if (--object->reference.count == 0)\n        wc_sampler_view_destroy(owner, object);\n}\n\n");
    }

    /// A program is taken first and given back when refused.
    ///
    /// Rust takes the program before anything else, so every refusal after it, and a panic, give it back as it drops;
    /// then the screen, the context and the plain data beside it, refused where it can be; the program made kept in its
    /// kind's map. C refuses no structure, one of another form (no program the driver owns: nothing freed) and no program,
    /// gives back a program of another stage, and passes the program and the flat copy.
    #[test]
    fn programs_taken_first_and_given_back_when_refused() {
        let how = Served::MakeProgram("FragmentShader", "pipe_shader_state", "MESA_SHADER_FRAGMENT", "ReceivedFragment");
        let made = rust_function("pipe_context", "create_fs_state", how, &|_| true, &|_| false, &|_| Vec::new()).unwrap_or_default();
        assert!(made.contains("(screen: usize, context: usize, program: *mut core::ffi::c_void, state: FlatShaderState) -> usize {\n    registry::guarded(0, || {\n"), "{made}");
        let taken = made.find("let Some(program) = (unsafe { wcontainers_mesa_compiler_direct::ReceivedFragment::taking(program) }) else { return 0 };");
        let screen = made.find("let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };");
        assert!(taken.is_some() && screen.is_some() && taken < screen, "{made}");
        assert!(made.contains("        let Some(owned) = state.owned(&held) else { return 0 };\n        context.create_fs_state(program, &owned).map_or(0, |made| served.fragment_shaders.insert(made))\n"), "{made}");
        let c = c_trampoline("pipe_context", "create_fs_state", how).unwrap_or_default();
        assert_eq!(c, "static void *wc_create_fs_state(struct pipe_context *pipe, const struct pipe_shader_state *state)\n{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (!state || state->type != PIPE_SHADER_IR_NIR)\n        return NULL;\n    struct nir_shader *program = state->ir.nir;\n    if (!program)\n        return NULL;\n    if (program->info.stage != MESA_SHADER_FRAGMENT) {\n        ralloc_free(program);\n        return NULL;\n    }\n    struct wc_flat_pipe_shader_state flat;\n    wc_flat_pipe_shader_state_from(state, &flat);\n    return (void *)c->screen->table->create_fs_state(c->screen->key, c->key, program, flat);\n}\n");
        let compute = c_trampoline("pipe_context", "create_compute_state", Served::MakeProgram("ComputeShader", "pipe_compute_state", "MESA_SHADER_COMPUTE", "ReceivedCompute")).unwrap_or_default();
        assert!(compute.contains("    if (!state || state->ir_type != PIPE_SHADER_IR_NIR)\n        return NULL;\n    struct nir_shader *program = (struct nir_shader *)state->prog;\n"), "{compute}");
        assert!(c_trampoline("pipe_context", "p", Served::MakeProgram("FragmentShader", "pipe_blend_state", "S", "R")).is_err(), "a structure carrying no program");
    }

    /// Counted objects bound at slots.
    ///
    /// A list past the bound refused in C, counting the slots unbound after it; each key found in the kind's map (0
    /// none, one not held refusing the whole call); no list given passed as none, with its count; a flag of the list
    /// given other than 0 or 1 refused.
    #[test]
    fn counted_objects_bound_at_slots() {
        let how = Served::BindCounted("SamplerView", "B");
        let bound = rust_function("pipe_context", "set_sampler_views", how, &|_| true, &|_| false, &|_| Vec::new()).unwrap_or_default();
        assert!(bound.contains("(screen: usize, context: usize, shader: i32, start_slot: u32, unbind: u32, keys: *const usize, count: usize, given: u8) {\n    registry::guarded((), || {\n"), "{bound}");
        assert!(bound.contains("        let Ok(listed) = u32::try_from(count) else { return };\n        #[expect(unsafe_code, reason = \"serve.c's wc_set_sampler_views passes its own array of the count's keys,"), "{bound}");
        assert!(bound.contains("        let keys = unsafe { core::slice::from_raw_parts(keys, count) };\n"), "{bound}");
        assert!(bound.contains("            let Some(object) = served.sampler_views.get(key) else { return };\n"), "{bound}");
        assert!(bound.contains("        let Some(given) = flag(given) else { return };\n        context.set_sampler_views(values::MesaShaderStage(shader), start_slot, listed, unbind, given.then_some(lent.as_slice()));\n    })\n}\n"), "{bound}");
        let c = c_trampoline("pipe_context", "set_sampler_views", how).unwrap_or_default();
        assert!(c.starts_with("static void wc_set_sampler_views(struct pipe_context *pipe, mesa_shader_stage shader, unsigned start_slot, unsigned count, unsigned unbind, struct pipe_sampler_view **objects)\n{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (count > B || start_slot > B - count || unbind > B - count - start_slot)\n        return;\n    uintptr_t keys[B];\n    for (unsigned i = 0; i < count; i++)\n        keys[i] = objects && objects[i] ? ((struct wc_sampler_view *)objects[i])->key : 0;\n    c->screen->table->set_sampler_views(c->screen->key, c->key, (int32_t)shader, start_slot, unbind, keys, count, objects != NULL);\n}\n"), "{c}");
    }

    /// A structure that names objects is held for the call: its keys listed, each object the glue holds lent by its handle
    /// (`Served::held`); one that names none holds nothing.
    #[test]
    fn objects_named_held_for_the_call() {
        let set = |naming: bool| rust_function("pipe_context", "p", Served::Set("s"), &|_| true, &|_| naming, &|_| Vec::new()).unwrap_or_default();
        assert!(set(true).contains("        let mut keys = Keys::default();\n        state.keys(&mut keys);\n        let held = served.held(&keys);\n        let Some(owned) = state.owned(&held) else { return };\n"), "{}", set(true));
        assert!(set(false).contains("        let held = Held::<G>::new();\n        let Some(owned) = state.owned(&held) else { return };\n") && !set(false).contains("keys"), "{}", set(false));
        let made = |naming: bool| rust_function("pipe_context", "p", Served::ContextMake("SamplerView", "s", "Resource"), &|_| true, &|_| naming, &|_| Vec::new()).unwrap_or_default();
        assert!(made(true).contains("        let held = served.held(&keys);\n        let Some(owned) = state.owned(&held) else { return 0 };\n"), "{}", made(true));
    }

    /// Each deleter of the slice has its own unit test of keys not held, naming its own map and kind; nothing else does.
    #[test]
    fn every_deleter_tested_on_keys_not_held() {
        let tests = super::deleting_tests();
        let deleters: Vec<&str> = SLICE.iter().filter(|(_, _, how)| matches!(how, Served::Delete(_))).map(|(_, pointer, _)| *pointer).collect();
        assert_eq!(deleters.len(), 11, "five states and six stages");
        assert_eq!(tests.matches("#[test]").count(), deleters.len(), "{tests}");
        for pointer in deleters {
            assert_eq!(tests.matches(&format!("    fn {pointer}_refuses_each_key_not_held() {{\n")).count(), 1, "{pointer}");
        }
        assert!(tests.contains("        let other = served.vertex_shaders.insert(log.made(\"VertexShader\"));\n        let state = served.vertex_shaders.insert(log.made(\"VertexShader\"));\n"), "{tests}");
        assert!(tests.contains("            super::delete_vs_state::<Recording>(screen, given, object);\n"), "{tests}");
        assert!(tests.contains("        assert_eq!(log.calls(), [format!(\"delete_vs_state arg1 {:?}\", wcontainers_gallium_recording::Object::new(\"VertexShader\", 1))], \"the state of its key given back\");\n"), "{tests}");
        assert!(tests.contains("        let in_call = served.blend.get(state);\n        super::delete_blend_state::<Recording>(key, context, state);\n        drop(in_call);\n"), "{tests}");
    }

    /// A draw's inputs copied once and bounded in C, lent in Rust.
    ///
    /// C refuses no draw structure, no list and an empty one; copies the draw structure first and decides from the
    /// copy (an index size of 0, 1, 2 or 4; user indices at an address); copies each draw before it sums its end without
    /// wrapping in 32 bits, keeping the furthest; copies the indices from index 0 to the furthest end times the index
    /// size, refusing none; and frees each copy on every way out. Rust lends both copies, refuses a flag of the indirect
    /// draw other than 0 or 1, holds the indices as the client memory the draw names (listed with their length), and
    /// makes the indirect draw's owned value only where given.
    #[test]
    fn draws_copied_once_bounded_and_lent() {
        let c = c_trampoline("pipe_context", "draw_vbo", Served::Draw).unwrap_or_default();
        assert!(c.starts_with("static void wc_draw_vbo(struct pipe_context *pipe, const struct pipe_draw_info *info, unsigned drawid_offset, const struct pipe_draw_indirect_info *indirect, const struct pipe_draw_start_count_bias *draws, unsigned num_draws)\n{\n    struct wc_context *c = (struct wc_context *)pipe;\n    if (!info || !draws || !num_draws)\n        return;\n    struct wc_flat_pipe_draw_info flat_info;\n    wc_flat_pipe_draw_info_from(info, &flat_info);\n"), "{c}");
        assert!(c.contains("    if (size != 0 && size != 1 && size != 2 && size != 4)\n        return;\n    if (flat_info.has_user_indices && !flat_info.index.user)\n        return;\n"), "{c}");
        assert!(c.contains("        wc_flat_pipe_draw_start_count_bias_from(&draws[i], &flat_draws[i]);\n        uint32_t end;\n        if (__builtin_add_overflow(flat_draws[i].start, flat_draws[i].count, &end)) {\n            free(flat_draws);\n            return;\n        }\n        if (end > furthest)\n            furthest = end;\n"), "{c}");
        assert!(c.contains("    const size_t index_bytes = flat_info.has_user_indices ? (size_t)furthest * size : 0;\n    if (flat_info.has_user_indices && !index_bytes) {\n        free(flat_draws);\n        return;\n    }\n"), "{c}");
        assert!(c.contains("        memcpy(indices, (const void *)flat_info.index.user, index_bytes);\n"), "{c}");
        assert!(c.ends_with("    c->screen->table->draw_vbo(c->screen->key, c->key, flat_info, drawid_offset, indirect != NULL, flat_indirect, flat_draws, num_draws, indices, index_bytes);\n    free(indices);\n    free(flat_draws);\n}\n"), "{c}");
        assert!(super::DRAW_ASSERTION_C.contains("_Static_assert(SIZE_MAX / 4 >= UINT32_MAX,"));
        assert!(super::DRAW_ASSERTION_C.contains("_Static_assert(SIZE_MAX / sizeof(struct wc_flat_pipe_draw_start_count_bias) >= UINT32_MAX,"));
        let rust = rust_function("pipe_context", "draw_vbo", Served::Draw, &|structure| structure != "pipe_draw_start_count_bias", &|_| true, &|_| Vec::new()).unwrap_or_default();
        assert!(rust.contains("(screen: usize, context: usize, info: FlatDrawInfo, drawid_offset: u32, indirect_given: u8, indirect: FlatDrawIndirectInfo, draws: *const FlatDrawStartCountBias, num_draws: usize, indices: *const u8, index_bytes: usize) {\n    registry::guarded((), || {\n"), "{rust}");
        assert!(rust.contains("        let draws = unsafe { core::slice::from_raw_parts(draws, num_draws) };\n"), "{rust}");
        assert!(rust.contains("        let indices: &[u8] = if index_bytes == 0 { &[] } else { unsafe { core::slice::from_raw_parts(indices, index_bytes) } };\n"), "{rust}");
        assert!(rust.contains("        let Some(given) = flag(indirect_given) else { return };\n        let mut keys = Keys { index_bytes, ..Keys::default() };\n        info.keys(&mut keys);\n        indirect.keys(&mut keys);\n        let mut held = served.held(&keys);\n        held.index_bytes = index_bytes;\n        // (The one range of client memory a draw names is its indices, from index 0: lent from serve.c's copy.)\n        for &range in &keys.memory {\n            held.memory.push((range, indices.to_vec()));\n        }\n        let Some(owned) = info.owned(&held) else { return };\n        let indirect = if given {\n            let Some(owned) = indirect.owned(&held) else { return };\n            Some(owned)\n        } else {\n            None\n        };\n        let draws: Vec<_> = draws.iter().map(|draw| draw.owned(&held)).collect();\n        context.draw_vbo(&owned, drawid_offset, indirect.as_ref(), &draws);\n    })\n}\n"), "{rust}");
        let refusing = rust_function("pipe_context", "draw_vbo", Served::Draw, &|_| true, &|_| true, &|_| Vec::new()).unwrap_or_default();
        assert!(refusing.contains("        let Some(draws) = draws.iter().map(|draw| draw.owned(&held)).collect::<Option<Vec<_>>>() else { return };\n"), "{refusing}");
        let plain = rust_function("pipe_context", "draw_vbo", Served::Draw, &|_| false, &|_| true, &|_| Vec::new()).unwrap_or_default();
        assert!(plain.contains("        let owned = info.owned(&held);\n        let indirect = if given {\n            let owned = indirect.owned(&held);\n"), "{plain}");
        let (c_return, c_params, _, rust_return) = entry_types(Served::Draw).unwrap_or_default();
        assert_eq!((c_return.as_str(), rust_return), ("void", ""));
        assert_eq!(c_params, "struct wc_flat_pipe_draw_info info, uint32_t drawid_offset, uint8_t indirect_given, struct wc_flat_pipe_draw_indirect_info indirect, const struct wc_flat_pipe_draw_start_count_bias *draws, uintptr_t num_draws, const uint8_t *indices, uintptr_t index_bytes");
        assert_eq!(super::served_structures().iter().filter(|structure| super::DRAW_STRUCTURES.contains(structure)).count(), 3, "the draw's three structures are taken");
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

    /// Every planned pointer is served once: by a trampoline, by Mesa's own function, or listed as reached by nothing.
    #[test]
    fn every_planned_pointer_is_served_or_listed_once() {
        for entry in PLAN {
            let ways = SLICE.iter().filter(|(s, p, _)| *s == entry.structure && *p == entry.pointer).count() + super::MESA_FILLED.iter().filter(|(s, p, _)| *s == entry.structure && *p == entry.pointer).count() + super::UNREACHED.iter().filter(|(s, p, _)| *s == entry.structure && *p == entry.pointer).count();
            assert_eq!(ways, 1, "{}.{}", entry.structure, entry.pointer);
        }
    }

    /// Every pointer filled with Mesa's own function is planned so, with the plan's function, and is not also a
    /// trampoline; a pointer the plan does not fill is refused.
    #[test]
    fn mesa_filled_pointers_are_the_plans() {
        for (structure, pointer, _) in super::MESA_FILLED {
            assert!(!SLICE.iter().any(|(s, p, _)| s == structure && p == pointer), "{structure}.{pointer}: also a trampoline");
        }
        assert_eq!(super::mesa_function("pipe_context", "get_sample_position"), Ok("u_default_get_sample_position"));
        assert_eq!(super::mesa_function("pipe_context", "texture_map"), Ok("u_transfer_helper_transfer_map"));
        assert_eq!(super::mesa_function("pipe_context", "draw_vbo"), Err("pipe_context.draw_vbo: not filled by Mesa in the plan".to_string()));
        assert_eq!(super::mesa_function("pipe_context", "no_such"), Err("pipe_context.no_such: not planned".to_string()));
    }
}
