//! Gallium's trait layer, planned (AC8): the driver interface Mesa calls in our OpenGL driver.
//!
//! It covers p_screen.h, p_context.h and u_transfer_helper.h's vtable, limited to the function pointers our driver sets
//! (graphics-implementations 92cfc5a76, crates/opengl/src). Each pointer gets its roles over the kinds of object the
//! trait types: a kind is made only by the pointers that make it and given back only by those that take it by value, so
//! a Rust caller can write no other order; the serving glue maps Mesa's handles onto them and refuses a handle of
//! another kind or none. Each pointer names the place in Mesa 26.3.1 (fec8830e9) that calls it, the order the trait
//! follows.
//!
//!   api-crate-generator gallium-plan <in-scope list> <p_defines.h> <p_state.h> <p_screen.h> <p_context.h> [u_transfer_helper.h]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::c_types;
use crate::cheader::{self, CONST_PREFIX, ENUM_PREFIX, NESTED_NAME_SEPARATOR, POINTER, RETURN, ROW_NOTHING, STRUCT_PREFIX, UNION_PREFIX, WORD_SEPARATOR};
use crate::undo::FAILURE_SEPARATOR;

/// What the names of Mesa's structures start with, and its two of function pointers (p_screen.h, p_context.h).
pub(crate) const GALLIUM_STRUCTURE_PREFIX: &str = "pipe_";
pub(crate) const PIPE_SCREEN: &str = "pipe_screen";
pub(crate) const PIPE_CONTEXT: &str = "pipe_context";
/// The pointer that ends a screen or a context.
pub(crate) const DESTROY: &str = "destroy";
/// The kinds the trait layer names apart from the others: what a context is, a counted object, a query or a mapping.
pub(crate) const CONTEXT: &str = "Context";
pub(crate) const RESOURCE: &str = "Resource";
pub(crate) const FENCE: &str = "Fence";
pub(crate) const SAMPLER_VIEW: &str = "SamplerView";
pub(crate) const STREAM_OUTPUT_TARGET: &str = "StreamOutputTarget";
pub(crate) const QUERY: &str = "Query";
pub(crate) const MAPPING: &str = "Mapping";

/// The kinds of object the trait types, each an associated type.
///
/// They are the library (the screen), what it makes, and the places a query and a mapping pass through.
pub const KINDS: &[(&str, &str)] = &[
    (SCREEN, "the library: made by the loader, given back by destroy"),
    (CONTEXT, "a rendering context"),
    (RESOURCE, "a buffer or texture, counted (Mesa's pipe_reference): the implementation keeps one by cloning its handle, and the last handle dropped ends it"),
    (FENCE, "a point in a context's commands, counted (fence_reference): kept by cloning its handle"),
    ("Blend", "a blend state"),
    ("DepthStencilAlpha", "a depth, stencil and alpha state"),
    ("Rasterizer", "a rasterizer state"),
    ("Sampler", "a sampler state"),
    ("VertexElements", "a vertex elements state"),
    ("VertexShader", "a vertex program, made from mesa-compiler's Received of that stage"),
    ("FragmentShader", "a fragment program, from a Received of that stage"),
    ("GeometryShader", "a geometry program, from a Received of that stage"),
    ("TessControlShader", "a tessellation control program, from a Received of that stage"),
    ("TessEvaluationShader", "a tessellation evaluation program, from a Received of that stage"),
    ("ComputeShader", "a compute program, from a Received of that stage"),
    (SAMPLER_VIEW, "a view of a resource for sampling, counted (pipe_sampler_view_reference): kept by cloning its handle"),
    (STREAM_OUTPUT_TARGET, "a range of a buffer that streamed outputs are written to, counted (pipe_so_target_reference): kept by cloning its handle"),
    (QUERY, "a query that is begun and ended (begin_query, end_query)"),
    ("ActiveQuery", "a query between its begin and its end"),
    ("EndOnlyQuery", "a query only ended (PIPE_QUERY_TIMESTAMP, PIPE_QUERY_GPU_FINISHED: queryobj.c:269 to 277)"),
    (MAPPING, "a resource's bytes mapped for the CPU, between a map and its unmap"),
];

/// The kinds Mesa counts, by a `pipe_reference` in the object or by fence_reference.
///
/// The trait passes each as a counted handle (`Arc` of the kind), so an implementation keeps one past the call by cloning
/// it, and the object ends where its last handle is dropped, which may be inside the implementation. The glue holds one
/// handle for all of Mesa's references.
pub const COUNTED: &[&str] = &[RESOURCE, FENCE, SAMPLER_VIEW, STREAM_OUTPUT_TARGET];

/// What one function pointer does with the kinds.
#[derive(Debug)]
pub enum Role {
    /// Returns an object of one of the kinds, by value.
    Makes(&'static [&'static str]),
    /// Takes an object of one of the kinds by value: its end.
    GivesBack(&'static [&'static str]),
    /// Binds objects of the kind, or none, at slots.
    Binds(&'static str),
    /// Reads objects of the kinds by reference (the rest of its arguments plain data).
    Reads(&'static [&'static str]),
    /// Counts references to an object of the kind (the glue's clone and drop); the last release ends it.
    Counts(&'static str),
    /// Takes an object of the first kind by value and returns it as the second.
    ///
    /// A failure hands the first back, because Mesa keeps its handle and uses it again (the third: where, READ in Mesa
    /// 26.3.1).
    TurnsOrGivesBack(&'static str, &'static str, &'static str),
    /// Filled by the direct crate with Mesa's own function of this name, not a method of the implementation.
    ///
    /// Our driver sets these pointers to Mesa's helpers: crates/opengl context.rs:225 to 227 and its sample position.
    MesaFills(&'static str),
    /// The same function as another planned pointer (structure.pointer), served by that pointer's glue.
    ///
    /// It is no method of its own: our driver sets u_transfer_vtbl's resource_create and resource_destroy to the
    /// screen's, screen.rs:547 to 548.
    SameAs(&'static str),
}

pub struct Entry {
    pub structure: &'static str,
    pub pointer: &'static str,
    pub roles: &'static [Role],
    /// The first place in Mesa that calls it (file:line under src/).
    pub caller: &'static str,
}

impl Entry {
    /// Returns the pointer's place: its structure and its name.
    pub(crate) fn place(&self) -> String {
        format!("{}.{}", self.structure, self.pointer)
    }
}

/// Every function pointer in scope, with its roles and its caller.
pub const PLAN: &[Entry] = &[
    Entry { structure: PIPE_SCREEN, pointer: "context_create", roles: &[Role::Makes(&[CONTEXT])], caller: "mesa/state_tracker/st_manager.c:1023" },
    Entry { structure: PIPE_SCREEN, pointer: DESTROY, roles: &[Role::GivesBack(&[SCREEN])], caller: "gallium/frontends/dri/dri_screen.c:580" },
    Entry { structure: PIPE_SCREEN, pointer: "fence_finish", roles: &[Role::Reads(&[FENCE])], caller: "mesa/state_tracker/st_manager.c:819" },
    Entry { structure: PIPE_SCREEN, pointer: "fence_reference", roles: &[Role::Counts(FENCE)], caller: "mesa/state_tracker/st_interop.c:440" },
    Entry { structure: PIPE_SCREEN, pointer: "flush_frontbuffer", roles: &[Role::Reads(&[RESOURCE])], caller: "gallium/frontends/dri/drisw.c:173" },
    Entry { structure: PIPE_SCREEN, pointer: "get_device_vendor", roles: &[Role::Reads(&[])], caller: "gallium/frontends/dri/dri_util.c:1140" },
    Entry { structure: PIPE_SCREEN, pointer: "get_name", roles: &[Role::Reads(&[])], caller: "mesa/main/getstring.c:149" },
    Entry { structure: PIPE_SCREEN, pointer: "get_vendor", roles: &[Role::Reads(&[])], caller: "mesa/main/getstring.c:143" },
    Entry { structure: PIPE_SCREEN, pointer: "is_format_supported", roles: &[Role::Reads(&[])], caller: "mesa/state_tracker/st_cb_eglimage.c:48" },
    Entry { structure: PIPE_SCREEN, pointer: "resource_create", roles: &[Role::Makes(&[RESOURCE])], caller: "mesa/state_tracker/st_texture.c:106" },
    Entry { structure: PIPE_SCREEN, pointer: "resource_destroy", roles: &[Role::Counts(RESOURCE)], caller: "gallium/auxiliary/util/u_inlines.h:183" },
    Entry { structure: PIPE_CONTEXT, pointer: "begin_query", roles: &[Role::TurnsOrGivesBack(QUERY, "ActiveQuery", "a failed begin leaves q->pq set and free_queries destroys it, never begun (mesa/main/queryobj.c:239 to 247)")], caller: "mesa/main/performance_monitor.c:198" },
    Entry { structure: PIPE_CONTEXT, pointer: "bind_blend_state", roles: &[Role::Binds("Blend")], caller: "gallium/auxiliary/cso_cache/cso_context.c:449" },
    Entry { structure: PIPE_CONTEXT, pointer: "bind_compute_state", roles: &[Role::Binds("ComputeShader")], caller: "gallium/auxiliary/cso_cache/cso_context.c:525" },
    Entry { structure: PIPE_CONTEXT, pointer: "bind_depth_stencil_alpha_state", roles: &[Role::Binds("DepthStencilAlpha")], caller: "gallium/auxiliary/cso_cache/cso_context.c:510" },
    Entry { structure: PIPE_CONTEXT, pointer: "bind_fs_state", roles: &[Role::Binds("FragmentShader")], caller: "gallium/auxiliary/cso_cache/cso_context.c:513" },
    Entry { structure: PIPE_CONTEXT, pointer: "bind_gs_state", roles: &[Role::Binds("GeometryShader")], caller: "mesa/state_tracker/st_context.c:957" },
    Entry { structure: PIPE_CONTEXT, pointer: "bind_rasterizer_state", roles: &[Role::Binds("Rasterizer")], caller: "gallium/auxiliary/cso_cache/cso_context.c:450" },
    Entry { structure: PIPE_CONTEXT, pointer: "bind_sampler_states", roles: &[Role::Binds("Sampler")], caller: "gallium/auxiliary/cso_cache/cso_context.c:493" },
    Entry { structure: PIPE_CONTEXT, pointer: "bind_tcs_state", roles: &[Role::Binds("TessControlShader")], caller: "gallium/auxiliary/cso_cache/cso_context.c:521" },
    Entry { structure: PIPE_CONTEXT, pointer: "bind_tes_state", roles: &[Role::Binds("TessEvaluationShader")], caller: "gallium/auxiliary/cso_cache/cso_context.c:522" },
    Entry { structure: PIPE_CONTEXT, pointer: "bind_vertex_elements_state", roles: &[Role::Binds("VertexElements")], caller: "gallium/auxiliary/cso_cache/cso_context.c:531" },
    Entry { structure: PIPE_CONTEXT, pointer: "bind_vs_state", roles: &[Role::Binds("VertexShader")], caller: "gallium/auxiliary/cso_cache/cso_context.c:515" },
    Entry { structure: PIPE_CONTEXT, pointer: "blit", roles: &[Role::Reads(&[RESOURCE])], caller: "mesa/state_tracker/st_cb_readpixels.c:350" },
    Entry { structure: PIPE_CONTEXT, pointer: "buffer_map", roles: &[Role::Makes(&[MAPPING]), Role::Reads(&[RESOURCE])], caller: "gallium/auxiliary/util/u_inlines.h:530" },
    Entry { structure: PIPE_CONTEXT, pointer: "buffer_subdata", roles: &[Role::Reads(&[RESOURCE])], caller: "mesa/main/bufferobj.c:116" },
    Entry { structure: PIPE_CONTEXT, pointer: "buffer_unmap", roles: &[Role::GivesBack(&[MAPPING])], caller: "gallium/auxiliary/util/u_inlines.h:565" },
    Entry { structure: PIPE_CONTEXT, pointer: "clear", roles: &[Role::Reads(&[])], caller: "mesa/state_tracker/st_cb_clear.c:521" },
    Entry { structure: PIPE_CONTEXT, pointer: "clear_depth_stencil", roles: &[Role::Reads(&[RESOURCE])], caller: "gallium/auxiliary/util/u_threaded_context.c:5469" },
    Entry { structure: PIPE_CONTEXT, pointer: "clear_render_target", roles: &[Role::Reads(&[RESOURCE])], caller: "gallium/auxiliary/util/u_threaded_context.c:5422" },
    Entry { structure: PIPE_CONTEXT, pointer: "create_blend_state", roles: &[Role::Makes(&["Blend"])], caller: "gallium/auxiliary/cso_cache/cso_context.c:649" },
    Entry { structure: PIPE_CONTEXT, pointer: "create_compute_state", roles: &[Role::Makes(&["ComputeShader"])], caller: "gallium/auxiliary/util/u_tests.c:844" },
    Entry { structure: PIPE_CONTEXT, pointer: "create_depth_stencil_alpha_state", roles: &[Role::Makes(&["DepthStencilAlpha"])], caller: "gallium/auxiliary/cso_cache/cso_context.c:709" },
    Entry { structure: PIPE_CONTEXT, pointer: "create_fs_state", roles: &[Role::Makes(&["FragmentShader"])], caller: "mesa/state_tracker/st_program.c:573" },
    Entry { structure: PIPE_CONTEXT, pointer: "create_gs_state", roles: &[Role::Makes(&["GeometryShader"])], caller: "mesa/state_tracker/st_program.c:570" },
    Entry { structure: PIPE_CONTEXT, pointer: "create_query", roles: &[Role::Makes(&[QUERY, "EndOnlyQuery"])], caller: "mesa/main/performance_monitor.c:125" },
    Entry { structure: PIPE_CONTEXT, pointer: "create_rasterizer_state", roles: &[Role::Makes(&["Rasterizer"])], caller: "gallium/auxiliary/cso_cache/cso_context.c:777" },
    Entry { structure: PIPE_CONTEXT, pointer: "create_sampler_state", roles: &[Role::Makes(&["Sampler"])], caller: "gallium/auxiliary/cso_cache/cso_context.c:1591" },
    Entry { structure: PIPE_CONTEXT, pointer: "create_sampler_view", roles: &[Role::Makes(&[SAMPLER_VIEW]), Role::Reads(&[RESOURCE])], caller: "mesa/state_tracker/st_sampler_view.c:524" },
    Entry { structure: PIPE_CONTEXT, pointer: "create_stream_output_target", roles: &[Role::Makes(&[STREAM_OUTPUT_TARGET]), Role::Reads(&[RESOURCE])], caller: "mesa/main/transformfeedback.c:445" },
    Entry { structure: PIPE_CONTEXT, pointer: "create_tcs_state", roles: &[Role::Makes(&["TessControlShader"])], caller: "mesa/state_tracker/st_program.c:564" },
    Entry { structure: PIPE_CONTEXT, pointer: "create_tes_state", roles: &[Role::Makes(&["TessEvaluationShader"])], caller: "mesa/state_tracker/st_program.c:567" },
    Entry { structure: PIPE_CONTEXT, pointer: "create_vertex_elements_state", roles: &[Role::Makes(&["VertexElements"])], caller: "gallium/auxiliary/cso_cache/cso_context.c:1409" },
    Entry { structure: PIPE_CONTEXT, pointer: "create_vs_state", roles: &[Role::Makes(&["VertexShader"])], caller: "mesa/state_tracker/st_program.c:561" },
    Entry { structure: PIPE_CONTEXT, pointer: "delete_blend_state", roles: &[Role::GivesBack(&["Blend"])], caller: "gallium/auxiliary/cso_cache/cso_cache.c:46" },
    Entry { structure: PIPE_CONTEXT, pointer: "delete_compute_state", roles: &[Role::GivesBack(&["ComputeShader"])], caller: "mesa/state_tracker/st_context.c:312" },
    Entry { structure: PIPE_CONTEXT, pointer: "delete_depth_stencil_alpha_state", roles: &[Role::GivesBack(&["DepthStencilAlpha"])], caller: "gallium/auxiliary/cso_cache/cso_cache.c:52" },
    Entry { structure: PIPE_CONTEXT, pointer: "delete_fs_state", roles: &[Role::GivesBack(&["FragmentShader"])], caller: "mesa/state_tracker/st_context.c:296" },
    Entry { structure: PIPE_CONTEXT, pointer: "delete_gs_state", roles: &[Role::GivesBack(&["GeometryShader"])], caller: "mesa/state_tracker/st_context.c:300" },
    Entry { structure: PIPE_CONTEXT, pointer: "delete_rasterizer_state", roles: &[Role::GivesBack(&["Rasterizer"])], caller: "gallium/auxiliary/cso_cache/cso_cache.c:56" },
    Entry { structure: PIPE_CONTEXT, pointer: "delete_sampler_state", roles: &[Role::GivesBack(&["Sampler"])], caller: "gallium/auxiliary/cso_cache/cso_cache.c:49" },
    Entry { structure: PIPE_CONTEXT, pointer: "delete_tcs_state", roles: &[Role::GivesBack(&["TessControlShader"])], caller: "mesa/state_tracker/st_context.c:304" },
    Entry { structure: PIPE_CONTEXT, pointer: "delete_tes_state", roles: &[Role::GivesBack(&["TessEvaluationShader"])], caller: "mesa/state_tracker/st_context.c:308" },
    Entry { structure: PIPE_CONTEXT, pointer: "delete_vertex_elements_state", roles: &[Role::GivesBack(&["VertexElements"])], caller: "gallium/auxiliary/cso_cache/cso_cache.c:59" },
    Entry { structure: PIPE_CONTEXT, pointer: "delete_vs_state", roles: &[Role::GivesBack(&["VertexShader"])], caller: "mesa/state_tracker/st_context.c:292" },
    Entry { structure: PIPE_CONTEXT, pointer: DESTROY, roles: &[Role::GivesBack(&[CONTEXT])], caller: "mesa/state_tracker/st_context.c:370" },
    Entry { structure: PIPE_CONTEXT, pointer: "destroy_query", roles: &[Role::GivesBack(&[QUERY, "EndOnlyQuery", "ActiveQuery"])], caller: "mesa/main/performance_monitor.c:159" },
    Entry { structure: PIPE_CONTEXT, pointer: "draw_vbo", roles: &[Role::Reads(&[RESOURCE])], caller: "gallium/auxiliary/cso_cache/cso_context.h:314" },
    Entry { structure: PIPE_CONTEXT, pointer: "end_query", roles: &[Role::TurnsOrGivesBack("ActiveQuery", QUERY, "a failed end leaves q->pq set, and st/mesa ends, reads or destroys that same query later (mesa/main/queryobj.c:277 to 282)"), Role::Reads(&["EndOnlyQuery"])], caller: "mesa/main/performance_monitor.c:223" },
    Entry { structure: PIPE_CONTEXT, pointer: "flush", roles: &[Role::Makes(&[FENCE])], caller: "mesa/state_tracker/st_interop.c:438" },
    Entry { structure: PIPE_CONTEXT, pointer: "flush_resource", roles: &[Role::Reads(&[RESOURCE])], caller: "mesa/state_tracker/st_interop.c:373" },
    Entry { structure: PIPE_CONTEXT, pointer: "generate_mipmap", roles: &[Role::Reads(&[RESOURCE])], caller: "mesa/state_tracker/st_gen_mipmap.c:145" },
    Entry { structure: PIPE_CONTEXT, pointer: "get_device_reset_status", roles: &[Role::Reads(&[])], caller: "mesa/state_tracker/st_cb_flush.c:162" },
    Entry { structure: PIPE_CONTEXT, pointer: "get_query_result", roles: &[Role::Reads(&[QUERY, "EndOnlyQuery"])], caller: "mesa/main/performance_monitor.c:259" },
    Entry { structure: PIPE_CONTEXT, pointer: "get_sample_position", roles: &[Role::MesaFills("u_default_get_sample_position")], caller: "mesa/main/multisample.c:96" },
    Entry { structure: PIPE_CONTEXT, pointer: "get_timestamp", roles: &[Role::Reads(&[])], caller: "mesa/main/queryobj.c:417" },
    Entry { structure: PIPE_CONTEXT, pointer: "launch_grid", roles: &[Role::Reads(&[RESOURCE])], caller: "mesa/state_tracker/st_pbo_compute.c:1170" },
    Entry { structure: PIPE_CONTEXT, pointer: "memory_barrier", roles: &[Role::Reads(&[])], caller: "mesa/state_tracker/st_cb_readpixels.c:245" },
    Entry { structure: PIPE_CONTEXT, pointer: "render_condition", roles: &[Role::Reads(&[QUERY, "EndOnlyQuery"])], caller: "gallium/auxiliary/cso_cache/cso_context.c:1084" },
    Entry { structure: PIPE_CONTEXT, pointer: "resource_copy_region", roles: &[Role::Reads(&[RESOURCE])], caller: "mesa/state_tracker/st_texture.c:423" },
    Entry { structure: PIPE_CONTEXT, pointer: "resource_release", roles: &[Role::Counts(RESOURCE)], caller: "gallium/auxiliary/util/u_inlines.h:209" },
    Entry { structure: PIPE_CONTEXT, pointer: "sampler_view_destroy", roles: &[Role::Counts(SAMPLER_VIEW)], caller: "gallium/auxiliary/util/u_inlines.h:248" },
    Entry { structure: PIPE_CONTEXT, pointer: "sampler_view_release", roles: &[Role::Counts(SAMPLER_VIEW)], caller: "mesa/state_tracker/st_sampler_view.c:92" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_active_query_state", roles: &[Role::Reads(&[])], caller: "gallium/auxiliary/cso_cache/cso_context.c:1919" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_blend_color", roles: &[Role::Reads(&[])], caller: "mesa/state_tracker/st_atom_blend.c:367" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_clip_state", roles: &[Role::Reads(&[])], caller: "mesa/state_tracker/st_atom_clip.c:67" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_constant_buffer", roles: &[Role::Reads(&[RESOURCE])], caller: "mesa/state_tracker/st_atom_constbuf.c:60" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_framebuffer_state", roles: &[Role::Reads(&[RESOURCE])], caller: "gallium/auxiliary/cso_cache/cso_context.c:538" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_patch_vertices", roles: &[Role::Reads(&[])], caller: "mesa/state_tracker/st_atom_tess.c:53" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_polygon_stipple", roles: &[Role::Reads(&[])], caller: "mesa/state_tracker/st_atom_stipple.c:86" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_sample_mask", roles: &[Role::Reads(&[])], caller: "gallium/auxiliary/cso_cache/cso_context.c:573" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_sampler_views", roles: &[Role::Binds(SAMPLER_VIEW)], caller: "mesa/state_tracker/st_cb_readpixels.c:184" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_scissor_states", roles: &[Role::Reads(&[])], caller: "mesa/state_tracker/st_atom_scissor.c:106" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_shader_buffers", roles: &[Role::Reads(&[RESOURCE])], caller: "mesa/state_tracker/st_draw_hw_select.c:703" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_shader_images", roles: &[Role::Reads(&[RESOURCE])], caller: "mesa/state_tracker/st_atom_image.c:161" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_stencil_ref", roles: &[Role::Reads(&[])], caller: "gallium/auxiliary/cso_cache/cso_context.c:512" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_stream_output_targets", roles: &[Role::Binds(STREAM_OUTPUT_TARGET)], caller: "gallium/auxiliary/cso_cache/cso_context.c:535" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_vertex_buffers", roles: &[Role::Reads(&[RESOURCE])], caller: "gallium/auxiliary/cso_cache/cso_context.c:532" },
    Entry { structure: PIPE_CONTEXT, pointer: "set_viewport_states", roles: &[Role::Reads(&[])], caller: "mesa/state_tracker/st_atom_viewport.c:81" },
    Entry { structure: PIPE_CONTEXT, pointer: "stream_output_target_destroy", roles: &[Role::Counts(STREAM_OUTPUT_TARGET)], caller: "gallium/auxiliary/util/u_inlines.h:293" },
    Entry { structure: PIPE_CONTEXT, pointer: "texture_barrier", roles: &[Role::Reads(&[])], caller: "mesa/main/barrier.c:118" },
    Entry { structure: PIPE_CONTEXT, pointer: "texture_map", roles: &[Role::MesaFills("u_transfer_helper_transfer_map")], caller: "mesa/state_tracker/st_texture.c:364" },
    Entry { structure: PIPE_CONTEXT, pointer: "texture_subdata", roles: &[Role::Reads(&[RESOURCE])], caller: "mesa/state_tracker/st_texcompress_compute.c:534" },
    Entry { structure: PIPE_CONTEXT, pointer: "texture_unmap", roles: &[Role::MesaFills("u_transfer_helper_transfer_unmap")], caller: "mesa/state_tracker/st_texture.c:368" },
    Entry { structure: PIPE_CONTEXT, pointer: "transfer_flush_region", roles: &[Role::MesaFills("u_transfer_helper_transfer_flush_region")], caller: "gallium/auxiliary/util/u_inlines.h:589" },
    Entry { structure: TRANSFER_TABLE, pointer: "resource_create", roles: &[Role::SameAs("pipe_screen.resource_create")], caller: "gallium/auxiliary/util/u_transfer_helper.c:217" },
    Entry { structure: TRANSFER_TABLE, pointer: "resource_destroy", roles: &[Role::SameAs("pipe_screen.resource_destroy")], caller: "gallium/auxiliary/util/u_transfer_helper.c:227" },
    Entry { structure: TRANSFER_TABLE, pointer: "transfer_map", roles: &[Role::Makes(&[MAPPING]), Role::Reads(&[RESOURCE])], caller: "gallium/auxiliary/util/u_transfer_helper.c:376" },
    Entry { structure: TRANSFER_TABLE, pointer: "transfer_unmap", roles: &[Role::GivesBack(&[MAPPING])], caller: "gallium/auxiliary/util/u_transfer_helper.c:519" },
    Entry { structure: TRANSFER_TABLE, pointer: "transfer_flush_region", roles: &[Role::Reads(&[MAPPING])], caller: "gallium/auxiliary/util/u_inlines.h:589" },
];

/// A field of `struct pipe_screen` (not a pointer) the driver fills once, when the screen is made.
///
/// Mesa reads it from then on. Each is a method of the screen's trait that changes Mesa's defaults in place.
pub struct Filled {
    /// The field of pipe_screen.
    pub field: &'static str,
    /// Its structure.
    pub structure: &'static str,
    /// Whether it is an array by shader stage (`shader_caps[MESA_SHADER_MESH_STAGES]`): the method takes the stage.
    pub by_stage: bool,
    /// What it holds before the implementation changes it.
    pub defaults: &'static str,
    /// The first place in Mesa that reads it (file:line under src/).
    pub reader: &'static str,
}

/// The fields the driver fills (G5 of the implementations track).
///
/// They are those of screen.rs `fill_caps`, `fill_shader_caps` and `fill_compute_caps`. `nir_options` is the Mesa
/// compiler's, filled by the glue; `transfer_helper` the glue's own.
pub const FILLED: &[Filled] = &[
    Filled { field: "caps", structure: "pipe_caps", by_stage: false, defaults: "Mesa's defaults, as u_init_pipe_screen_caps sets them (gallium/auxiliary/util/u_screen.c:41)", reader: "mesa/state_tracker/st_extensions.c:136" },
    Filled { field: "shader_caps", structure: "pipe_shader_caps", by_stage: true, defaults: "zero (Mesa sets no default)", reader: "mesa/state_tracker/st_atom_atomicbuf.c:74" },
    Filled { field: "compute_caps", structure: "pipe_compute_caps", by_stage: false, defaults: "zero (Mesa sets no default)", reader: "mesa/state_tracker/st_extensions.c:1741" },
];

/// The problem of a pointer planned twice, and what the report writes after a union's name.
pub(crate) const PLANNED_TWICE: &str = "a pointer is planned twice";
const UNION_MARK: &str = " (a union)";
/// The mark between a field's path and the handle it holds, in the report.
const HANDLE_MARK: char = ':';

/// Checks the plan against the list of pointers in scope and the headers' census, and prints it by kind.
///
/// Every pointer in scope is placed once, each found in its structure, every kind made and given back by some pointer.
pub fn check(plan: &[Entry], in_scope: &str, header: &cheader::Header) -> Result<String, String> {
    let mut report = String::new();
    let mut problems = Vec::new();
    let planned: BTreeSet<(&str, &str)> = plan.iter().map(|entry| (entry.structure, entry.pointer)).collect();
    if planned.len() != plan.len() {
        problems.push(PLANNED_TWICE.to_string());
    }
    let mut listed = BTreeSet::new();
    for line in in_scope.lines() {
        let mut words = line.split_whitespace();
        let (Some(place), Some(pointer)) = (words.next(), words.next()) else { continue };
        let named = |structure: &&str| structure.strip_prefix(GALLIUM_STRUCTURE_PREFIX) == Some(place);
        let structure = [PIPE_SCREEN, PIPE_CONTEXT].into_iter().find(named).unwrap_or(TRANSFER_TABLE);
        listed.insert((structure, pointer));
        if !planned.contains(&(structure, pointer)) {
            problems.push(format!("in scope, not planned: {structure}.{pointer}"));
        }
    }
    for entry in plan {
        if !listed.contains(&(entry.structure, entry.pointer)) {
            problems.push(format!("planned, not in scope: {}", entry.place()));
        }
        match header.callbacks.get(entry.structure) {
            Some(callbacks) if callbacks.iter().any(|function| function.name == entry.pointer) => {}
            Some(_) => problems.push(format!("not in the header: {}", entry.place())),
            None => problems.push(format!("no structure {} read", entry.structure)),
        }
    }
    for entry in plan {
        for role in entry.roles {
            if let Role::SameAs(other) = role
                && !plan.iter().any(|planned| planned.place() == *other)
            {
                problems.push(format!("{} is the same as {other}, which is not planned", entry.place()));
            }
        }
    }
    let kinds: BTreeSet<&str> = KINDS.iter().map(|(kind, _)| *kind).collect();
    let mut made: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut ended: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut used: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for entry in plan {
        for role in entry.roles {
            let (makes, ends, uses): (Vec<&str>, Vec<&str>, Vec<&str>) = match role {
                Role::Makes(of) => (of.to_vec(), vec![], vec![]),
                Role::GivesBack(of) => (vec![], of.to_vec(), vec![]),
                Role::TurnsOrGivesBack(from, to, _) => (vec![to], vec![from], vec![]),
                Role::MesaFills(_) | Role::SameAs(_) => (vec![], vec![], vec![]),
                Role::Binds(of) => (vec![], vec![], vec![of]),
                // A count's last release is the object's end (fence_reference with no new fence).
                Role::Counts(of) => (vec![], vec![of], vec![of]),
                Role::Reads(of) => (vec![], vec![], of.to_vec()),
            };
            for kind in makes.iter().chain(&ends).chain(&uses) {
                if !kinds.contains(kind) {
                    problems.push(format!("{} names no kind {kind}", entry.place()));
                }
            }
            for kind in makes {
                made.entry(kind).or_default().push(entry.pointer);
            }
            for kind in ends {
                ended.entry(kind).or_default().push(entry.pointer);
            }
            for kind in uses {
                used.entry(kind).or_default().push(entry.pointer);
            }
        }
    }
    for (kind, what) in KINDS {
        let named = |by: &BTreeMap<&str, Vec<&str>>| by.get(kind).map(|pointers| pointers.join(WORD_SEPARATOR)).unwrap_or_default();
        let (makers, enders) = (named(&made), named(&ended));
        let users = used.get(kind).map(Vec::len).unwrap_or_default();
        // The screen is made by the loader (the driver's own entry point), not by a pointer of the interface.
        if makers.is_empty() && *kind != SCREEN {
            problems.push(format!("kind {kind} is made by no pointer"));
        }
        if enders.is_empty() {
            problems.push(format!("kind {kind} is given back by no pointer"));
        }
        let _ = writeln!(report, "KIND {kind} ({what}): made by [{makers}] given back by [{enders}] used by {users}");
    }
    let total: usize = [PIPE_SCREEN, PIPE_CONTEXT].iter().filter_map(|structure| header.callbacks.get(*structure)).map(Vec::len).sum();
    let in_headers = plan.iter().filter(|entry| entry.structure != TRANSFER_TABLE).count();
    let _ = writeln!(report, "GALLIUM PLAN: {} pointers planned ({in_headers} of the {total} of pipe_screen and pipe_context, {} of u_transfer_vtbl), {} kinds", plan.len(), plan.len() - in_headers, KINDS.len());
    for entry in plan {
        let _ = writeln!(report, "  {} {:?} called at {}", entry.place(), entry.roles, entry.caller);
    }
    for entry in plan {
        for role in entry.roles {
            if let Role::MesaFills(function) = role {
                let _ = writeln!(report, "  FILLED BY THE DIRECT CRATE {} with Mesa's {function}", entry.place());
            }
        }
    }
    let _ = writeln!(report, "GALLIUM PLAIN DATA: each structure a planned pointer reads, its fields as read, the objects it names");
    for (name, (fields, bits, handles)) in plain_structures(plan, header) {
        let union = if header.unions.contains(&name) { UNION_MARK } else { "" };
        let _ = writeln!(report, "  {name}{union}: {fields} fields ({bits} bit-fields), names objects at [{}]", handles.join(WORD_SEPARATOR));
    }
    let (rows, unmapped) = mapping(plan, header);
    let _ = writeln!(report, "GALLIUM MAPPING: parameters and returns by row");
    for (row, count) in &rows {
        let _ = writeln!(report, "  {count} {row}");
    }
    let _ = writeln!(report, "UNMAPPED {}", unmapped.len());
    for item in &unmapped {
        let _ = writeln!(report, "  {item}");
        problems.push(format!("unmapped: {item}"));
    }
    if problems.is_empty() { Ok(report) } else { Err(format!("{report}PROBLEMS {}{FAILURE_SEPARATOR}{}", problems.len(), problems.join(FAILURE_SEPARATOR))) }
}

/// Returns the kinds that a pointer makes, gives back, binds or reads by its roles.
fn kinds_of(entry: &Entry) -> Vec<&'static str> {
    entry
        .roles
        .iter()
        .flat_map(|role| match role {
            Role::Makes(of) | Role::GivesBack(of) | Role::Reads(of) => of.to_vec(),
            Role::Binds(of) | Role::Counts(of) => vec![*of],
            Role::TurnsOrGivesBack(from, to, _) => vec![*from, *to],
            Role::MesaFills(_) | Role::SameAs(_) => vec![],
        })
        .collect()
}

/// Mesa's structures passed by pointer, as C writes them.
pub(crate) const RESOURCE_HANDLE: &str = "struct pipe_resource";
pub(crate) const QUERY_HANDLE: &str = "struct pipe_query";
pub(crate) const SAMPLER_VIEW_HANDLE: &str = "struct pipe_sampler_view";
pub(crate) const STREAM_OUTPUT_HANDLE: &str = "struct pipe_stream_output_target";
pub(crate) const FENCE_HANDLE: &str = "struct pipe_fence_handle";
pub(crate) const TRANSFER_HANDLE: &str = "struct pipe_transfer";
pub(crate) const CONTEXT_HANDLE: &str = "struct pipe_context";
pub(crate) const SCREEN_HANDLE: &str = "struct pipe_screen";
pub(crate) const SHADER_STATE: &str = "struct pipe_shader_state";
pub(crate) const COMPUTE_STATE: &str = "struct pipe_compute_state";
pub(crate) const QUERY_RESULT: &str = "union pipe_query_result";
/// The table of a mapping's own pointers, and the enumeration of a shader's stage, by their C names.
pub(crate) const TRANSFER_TABLE: &str = "u_transfer_vtbl";
pub(crate) const SHADER_STAGE: &str = "mesa_shader_stage";
/// The kind the screen is.
pub(crate) const SCREEN: &str = "Screen";
/// What the names of the pointers that map a resource end with.
pub(crate) const MAP_SUFFIX: &str = "_map";

/// The handles Mesa passes for an object of a kind: a structure pointer of its own, or `void *` (the states).
const HANDLES: &[&str] = &[
    RESOURCE_HANDLE,
    QUERY_HANDLE,
    SAMPLER_VIEW_HANDLE,
    STREAM_OUTPUT_HANDLE,
    FENCE_HANDLE,
    TRANSFER_HANDLE,
    CONTEXT_HANDLE,
];

/// Parameters whose C form says less than what Mesa passes (READ at the caller each names), each with its row.
const EXCEPTIONS: &[(&str, &str, &str)] = &[
    ("flush_frontbuffer", "subbox", "plain data read during the call, copied into owned values (not const in C; drisw.c:173 passes a box it does not read back)"),
    ("clear_render_target", "dst", "a surface: plain data naming a resource, read during the call (u_threaded_context.c:5422)"),
    ("clear_depth_stencil", "dst", "a surface: plain data naming a resource, read during the call (u_threaded_context.c:5469)"),
    ("context_create", "priv", "the frontend's own value: carried as a number, never read (st_manager.c:1023 passes its own pointer)"),
    ("flush_frontbuffer", "winsys_drawable_handle", "the frontend's own value, carried as a number: the DRI frontend passes its drawable (drisw.c:173); our WGL target reads it as the device context it finds the window by (crates/opengl present.rs:272, 286)"),
];

/// The rows of the Gallium mapping rule: each the Rust form of a C parameter or return.
const ROW_CONTEXT: &str = "the context: &self";
const ROW_LIBRARY: &str = "the library: &self";
const ROW_OBJECT_MADE: &str = "an object made: returned by value, None where refused";
const ROW_MAPPED_BYTES: &str = "the mapped bytes: a shadow the glue owns, lent to Mesa until the unmap";
const ROW_BYTES_READ: &str = "bytes read during the call, the count beside them";
const ROW_OBJECT_BOUND: &str = "an object of the pointer's kind: by value where it gives it back, Option<&> where it binds";
const ROW_OBJECTS_AT_SLOTS: &str = "objects of a kind at slots, with their count";
const ROW_FENCE_PLACE: &str = "a fence's place: the fence made by a flush, or the count's old and new fence";
const ROW_MAPPING_OUT: &str = "a mapping out: returned with the mapped bytes";
const ROW_TEMPLATE: &str = "a template naming objects, read during the call: each handle a reference of its kind, or none";
const ROW_OBJECT: &str = "an object of the pointer's kinds: by reference, or by value where it gives it back";
const ROW_NUMBER: &str = "number by value";
const ROW_NUMBERS_READ: &str = "numbers read during the call, the count beside them";
const ROW_DECLARED_VALUE: &str = "a declared value, checked";
const ROW_PROGRAM: &str = "a program: mesa-compiler's Received taken from it, the rest plain data";
const ROW_DATA_NAMING_OBJECTS: &str = "plain data naming objects, read during the call: each handle a reference of its kind, refused when it is none";
const ROW_DATA_READ: &str = "plain data read during the call, copied into owned values";
const ROW_DATA_BY_VALUE: &str = "plain data by value";
const ROW_TEXT_OUT: &str = "text out: the driver's own text, copied";
const ROW_DATA_OUT: &str = "plain data out: written from the owned value returned";

/// Returns whether `base` is one of Mesa's structures or unions.
pub(crate) fn is_mesa_data(base: &str) -> bool {
    base.strip_prefix(STRUCT_PREFIX).or_else(|| base.strip_prefix(UNION_PREFIX)).is_some_and(|name| name.starts_with(GALLIUM_STRUCTURE_PREFIX))
}

/// Returns the row of the Gallium mapping rule for a parameter (or the return) of a planned pointer.
fn row(plan: &[Entry], entry: &Entry, param: &cheader::CParam, first: bool, header: &cheader::Header) -> Option<&'static str> {
    // The same function as another pointer: that pointer's rows.
    if let Some(other) = entry.roles.iter().find_map(|role| if let Role::SameAs(other) = role { Some(*other) } else { None })
        && let Some(same) = plan.iter().find(|planned| planned.place() == other)
    {
        return row(plan, same, param, first, header);
    }
    if let Some((_, _, row)) = EXCEPTIONS.iter().find(|(pointer, name, _)| *pointer == entry.pointer && *name == param.name) {
        return Some(row);
    }
    let is_const = param.base.starts_with(CONST_PREFIX);
    let base = param.base.trim_start_matches(CONST_PREFIX);
    let returned = param.name == RETURN;
    let makes = entry.roles.iter().any(|role| matches!(role, Role::Makes(_)));
    let kinds = kinds_of(entry);
    Some(match (base, param.pointers) {
        (c_types::VOID, 0) if returned => ROW_NOTHING,
        (CONTEXT_HANDLE, 1) if first => ROW_CONTEXT,
        (SCREEN_HANDLE, 1) if first => ROW_LIBRARY,
        (c_types::VOID | RESOURCE_HANDLE | QUERY_HANDLE | SAMPLER_VIEW_HANDLE | STREAM_OUTPUT_HANDLE | CONTEXT_HANDLE, 1)
            if returned && makes && !entry.pointer.ends_with(MAP_SUFFIX) =>
        {
            ROW_OBJECT_MADE
        }
        (c_types::VOID, 1) if returned => ROW_MAPPED_BYTES,
        (c_types::VOID, 1) if is_const => ROW_BYTES_READ,
        (c_types::VOID, 1) if !kinds.is_empty() => ROW_OBJECT_BOUND,
        (c_types::VOID, 2) | (SAMPLER_VIEW_HANDLE | STREAM_OUTPUT_HANDLE, 2) => ROW_OBJECTS_AT_SLOTS,
        (FENCE_HANDLE, 2) => ROW_FENCE_PLACE,
        (TRANSFER_HANDLE, 2) => ROW_MAPPING_OUT,
        // A handle's own structure passed as const is a template (resource_create's, create_sampler_view's).
        (RESOURCE_HANDLE | SAMPLER_VIEW_HANDLE, 1) if is_const => ROW_TEMPLATE,
        (handle, 1) if HANDLES.contains(&handle) && !returned => ROW_OBJECT,
        (c_types::UNSIGNED | crate::rust_types::BOOL | c_types::U64 | c_types::U32 | c_types::U8 | c_types::F64 | c_types::UINT | c_types::USIZE, 0) => ROW_NUMBER,
        (c_types::UNSIGNED, 1) if is_const => ROW_NUMBERS_READ,
        (declared, 0) if declared.starts_with(ENUM_PREFIX) || declared == SHADER_STAGE => ROW_DECLARED_VALUE,
        (SHADER_STATE | COMPUTE_STATE, 1) if is_const => ROW_PROGRAM,
        (plain, 1) if is_const && is_mesa_data(plain) && names_objects(header, plain) => {
            ROW_DATA_NAMING_OBJECTS
        }
        (plain, 1) if is_const && is_mesa_data(plain) => ROW_DATA_READ,
        (plain, 0) if plain.strip_prefix(STRUCT_PREFIX).is_some_and(|name| name.starts_with(GALLIUM_STRUCTURE_PREFIX)) => ROW_DATA_BY_VALUE,
        (c_types::CHAR, 1) if is_const && returned => ROW_TEXT_OUT,
        (c_types::F32, 1) | (QUERY_RESULT, 1) if !is_const => ROW_DATA_OUT,
        _ => return None,
    })
}

/// Counts every parameter and return of every planned pointer of the two headers by row, and lists the unmapped ones.
fn mapping(plan: &[Entry], header: &cheader::Header) -> (BTreeMap<&'static str, usize>, Vec<String>) {
    let mut rows = BTreeMap::new();
    let mut unmapped = Vec::new();
    for entry in plan {
        let Some(function) = header.callbacks.get(entry.structure).and_then(|callbacks| callbacks.iter().find(|function| function.name == entry.pointer)) else { continue };
        for (at, param) in std::iter::once(&function.ret).chain(&function.params).enumerate() {
            match row(plan, entry, param, at == 1, header) {
                Some(row) => *rows.entry(row).or_default() += 1,
                None => unmapped.push(format!("{} {}: {}{}", entry.place(), param.name, param.base, POINTER.to_string().repeat(param.pointers))),
            }
        }
    }
    (rows, unmapped)
}

/// Returns the structures a planned pointer reads as plain data.
///
/// Each comes with its field count as read and the fields (reached through structures held by value) that hold a handle
/// of one of the kinds.
fn plain_structures(plan: &[Entry], header: &cheader::Header) -> BTreeMap<String, (usize, usize, Vec<String>)> {
    let mut out = BTreeMap::new();
    for entry in plan {
        let Some(function) = header.callbacks.get(entry.structure).and_then(|callbacks| callbacks.iter().find(|function| function.name == entry.pointer)) else { continue };
        for param in &function.params {
            let base = param.base.trim_start_matches(CONST_PREFIX);
            let Some(name) = base.strip_prefix(STRUCT_PREFIX).or_else(|| base.strip_prefix(UNION_PREFIX)) else { continue };
            // A handle's own structure passed as const is a template (resource_create's, create_sampler_view's).
            if (HANDLES.contains(&base) && !param.base.starts_with(CONST_PREFIX)) || name == PIPE_SCREEN {
                continue;
            }
            let mut handles = Vec::new();
            collect_handles(header, name, "", &[], &mut handles);
            let declared = header.structures.get(name).map(Vec::as_slice).unwrap_or_default();
            let (fields, bits) = (declared.len(), declared.iter().filter(|field| field.bits.is_some()).count());
            out.insert(name.to_string(), (fields, bits, handles));
        }
    }
    out
}

/// Returns whether a structure (or a structure it holds by value) holds a handle of one of the kinds.
fn names_objects(header: &cheader::Header, base: &str) -> bool {
    let name = base.trim_start_matches(STRUCT_PREFIX).trim_start_matches(UNION_PREFIX);
    let mut handles = Vec::new();
    collect_handles(header, name, "", &[], &mut handles);
    !handles.is_empty()
}

/// Lists the fields of a structure, and of those it holds by value, that hold a handle of one of the kinds.
///
/// `within`: the structures the walk is inside, never entered again (a structure holding itself, which C forbids).
fn collect_handles(header: &cheader::Header, name: &str, path: &str, within: &[&str], out: &mut Vec<String>) {
    let Some(fields) = header.structures.get(name) else { return };
    let within: Vec<&str> = within.iter().copied().chain([name]).collect();
    for field in fields {
        let base = field.base.trim_start_matches(CONST_PREFIX);
        let at = if path.is_empty() { field.name.clone() } else { format!("{path}{NESTED_NAME_SEPARATOR}{}", field.name) };
        if field.pointers >= 1 && HANDLES.contains(&base) {
            out.push(format!("{at}{HANDLE_MARK}{base}"));
        } else if field.pointers == 0
            && let Some(inner) = base.strip_prefix(STRUCT_PREFIX).or_else(|| base.strip_prefix(UNION_PREFIX))
            && !within.contains(&inner)
        {
            collect_handles(header, inner, &at, &within, out);
        }
    }
}

#[cfg(test)]
mod made_up_plans {
    use super::{CONTEXT, DESTROY, Entry, PIPE_CONTEXT, PIPE_SCREEN, Role, check, row};
    use crate::cheader::{self, CParam};

    /// The mapping of Gallium's C forms, a row a line: what a parameter or a return carries, and as what the trait does.
    const MAPPING: &str = "\
        the context: &self\n\
        the library: &self\n\
        an object made: returned by value, None where refused\n\
        the mapped bytes: a shadow the glue owns, lent to Mesa until the unmap\n\
        bytes read during the call, the count beside them\n\
        an object of the pointer's kind: by value where it gives it back, Option<&> where it binds\n\
        objects of a kind at slots, with their count\n\
        a fence's place: the fence made by a flush, or the count's old and new fence\n\
        a mapping out: returned with the mapped bytes\n\
        a template naming objects, read during the call: each handle a reference of its kind, or none\n\
        an object of the pointer's kinds: by reference, or by value where it gives it back\n\
        number by value\n\
        numbers read during the call, the count beside them\n\
        a declared value, checked\n\
        a program: mesa-compiler's Received taken from it, the rest plain data\n\
        plain data naming objects, read during the call: each handle a reference of its kind, refused when it is none\n\
        plain data read during the call, copied into owned values\n\
        plain data by value\n\
        text out: the driver's own text, copied\n\
        plain data out: written from the owned value returned";

    /// Checks that each row says what the mapping does, so that a test naming a row by its constant holds the row's own text.
    #[test]
    fn each_row_is_the_mappings() {
        let rows = [super::ROW_CONTEXT, super::ROW_LIBRARY, super::ROW_OBJECT_MADE, super::ROW_MAPPED_BYTES, super::ROW_BYTES_READ, super::ROW_OBJECT_BOUND, super::ROW_OBJECTS_AT_SLOTS, super::ROW_FENCE_PLACE, super::ROW_MAPPING_OUT, super::ROW_TEMPLATE, super::ROW_OBJECT, super::ROW_NUMBER, super::ROW_NUMBERS_READ, super::ROW_DECLARED_VALUE, super::ROW_PROGRAM, super::ROW_DATA_NAMING_OBJECTS, super::ROW_DATA_READ, super::ROW_DATA_BY_VALUE, super::ROW_TEXT_OUT, super::ROW_DATA_OUT];
        assert_eq!(rows.map(|row| format!("{row}\n")).concat().trim_end(), MAPPING);
    }

    /// Returns a planned pointer of a made-up plan.
    const fn entry(structure: &'static str, pointer: &'static str, roles: &'static [Role]) -> Entry {
        Entry { structure, pointer, roles, caller: "made up" }
    }

    /// Returns a parameter of a made-up function.
    fn param(name: &str, base: &str, pointers: usize) -> CParam {
        CParam { name: name.to_string(), base: base.to_string(), pointers, array: None, bits: None }
    }

    /// Returns the problems a check of the made-up plan reports, one a line.
    fn problems(plan: &[Entry], in_scope: &str, header: &str) -> Vec<String> {
        match check(plan, in_scope, &cheader::read(&[header.to_string()])) {
            Ok(_) => Vec::new(),
            Err(report) => report.split("PROBLEMS ").nth(1).unwrap_or_default().lines().skip(1).map(|line| line.trim().to_string()).collect(),
        }
    }

    /// Checks that a plan's pointers are found where it says.
    ///
    /// A planned pointer its structure lacks, a structure not read, a pointer the same as one not planned and a kind
    /// that is none are each reported; a pointer found and one the same as a planned pointer are not.
    #[test]
    fn a_plans_pointers_are_found_in_their_structures() {
        const PLAN: &[Entry] = &[
            entry(PIPE_SCREEN, "context_create", &[Role::Makes(&[CONTEXT])]),
            entry(PIPE_CONTEXT, DESTROY, &[Role::GivesBack(&[CONTEXT])]),
            entry(PIPE_CONTEXT, "texture_barrier", &[Role::Reads(&["Nothing"])]),
            entry(super::TRANSFER_TABLE, "resource_create", &[Role::SameAs("pipe_screen.resource_create")]),
            entry(super::TRANSFER_TABLE, "context_made", &[Role::SameAs("pipe_screen.context_create")]),
        ];
        let in_scope = "screen context_create\ncontext destroy\ncontext texture_barrier\nhelper resource_create\nhelper context_made\n";
        let header = "struct pipe_screen { struct pipe_context *(*context_create)(struct pipe_screen *screen, void *priv, unsigned flags); };\n\
            struct pipe_context { void (*destroy)(struct pipe_context *ctx); void (*flush)(struct pipe_context *ctx); };\n";
        let found = problems(PLAN, in_scope, header);
        for wanted in [
            "not in the header: pipe_context.texture_barrier",
            "no structure u_transfer_vtbl read",
            "u_transfer_vtbl.resource_create is the same as pipe_screen.resource_create, which is not planned",
            "pipe_context.texture_barrier names no kind Nothing",
        ] {
            assert!(found.iter().any(|problem| problem == wanted), "{wanted} not in {found:?}");
        }
        for unwanted in ["not in the header: pipe_context.destroy", "not in the header: pipe_screen.context_create"] {
            assert!(!found.iter().any(|problem| problem == unwanted), "{unwanted} in {found:?}");
        }
        assert!(!found.iter().any(|problem| problem.starts_with("u_transfer_vtbl.context_made is the same")), "{found:?}");
    }

    /// Checks that a pointer planned twice is reported, and a plan with each pointer once is not.
    #[test]
    fn a_pointer_planned_twice_is_reported() {
        const ONCE: &[Entry] = &[
            entry(PIPE_CONTEXT, "end_context", &[Role::GivesBack(&[CONTEXT])]),
            entry(PIPE_CONTEXT, "copy_box", &[Role::Reads(&[])]),
        ];
        const TWICE: &[Entry] = &[
            entry(PIPE_CONTEXT, "end_context", &[Role::GivesBack(&[CONTEXT])]),
            entry(PIPE_CONTEXT, "copy_box", &[Role::Reads(&[])]),
            entry(PIPE_CONTEXT, "copy_box", &[Role::Reads(&[])]),
        ];
        let in_scope = "context end_context\ncontext copy_box\n";
        let header = "struct pipe_context { void (*end_context)(struct pipe_context *ctx); void (*copy_box)(struct pipe_context *ctx); };\n";
        let twice = crate::gallium::PLANNED_TWICE;
        assert!(!problems(ONCE, in_scope, header).iter().any(|problem| problem == twice));
        assert!(problems(TWICE, in_scope, header).iter().any(|problem| problem == twice));
    }

    /// Checks that one problem alone, a pointer in scope and not planned, fails the check of the generator's plan.
    ///
    /// The plan over Mesa's pinned headers has no problem.
    ///
    /// It needs `GAC_MESA` (the folder fetch-mesa.sh prints), and fails when asked for without it.
    #[test]
    #[ignore = "needs GAC_MESA"]
    fn one_problem_alone_fails_the_check() {
        let Some(mesa) = std::env::var_os("GAC_MESA") else {
            panic!("GAC_MESA (the pinned Mesa inputs) must be set");
        };
        let in_scope = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs").join(crate::gallium_interface::GALLIUM_FOLDER).join("in-scope.txt")).expect("the scope");
        let texts: Vec<String> = crate::gallium_interface::pinned_headers::HEADERS.iter().map(|header| std::fs::read_to_string(std::path::Path::new(&mesa).join(header)).expect("a pinned header")).collect();
        let header = cheader::read(&texts);
        assert!(check(super::PLAN, &in_scope, &header).is_ok(), "the generator's plan holds");
        let answer = check(super::PLAN, &format!("{in_scope}context made_up_pointer\n"), &header);
        assert!(answer.as_ref().is_err_and(|report| report.ends_with("PROBLEMS 1\n  in scope, not planned: pipe_context.made_up_pointer")), "{answer:?}");
    }

    /// The made-up plan of `a_made_up_plans_report_is_its_own`, none of whose pointers is in the generator's plan.
    ///
    /// So a report built from the generator's plan in its place differs in every part.
    const MADE_UP: &[Entry] = &[
        entry(PIPE_SCREEN, "make_context", &[Role::Makes(&[CONTEXT])]),
        entry(PIPE_CONTEXT, "end_context", &[Role::GivesBack(&[CONTEXT])]),
        entry(PIPE_CONTEXT, "make_buffer", &[Role::Makes(&[super::RESOURCE])]),
        entry(PIPE_CONTEXT, "copy_box", &[Role::Reads(&[super::RESOURCE])]),
        entry(PIPE_CONTEXT, "set_sample", &[Role::MesaFills("u_default_set_sample")]),
        entry(super::TRANSFER_TABLE, "buffer_made", &[Role::SameAs("pipe_context.make_buffer")]),
        entry(super::TRANSFER_TABLE, "buffer_again", &[Role::SameAs("u_transfer_vtbl.buffer_made")]),
    ];

    /// Checks that the report of a made-up plan is that plan's.
    ///
    /// So are its count, list, filled pointers, plain data, rows and problems.
    ///
    /// Of the plan's seven pointers five are in pipe_screen and pipe_context, which hold five, and two are
    /// u_transfer_vtbl's. A pointer the same as one that is itself the same as a third has the third's rows. The
    /// pointer in scope but not planned, the one planned but not in scope, the parameter no row maps and the kind
    /// made but never given back are the problems; Context, made by make_context and given back by end_context, is
    /// none.
    #[test]
    fn a_made_up_plans_report_is_its_own() {
        let in_scope = "screen make_context\ncontext end_context\ncontext make_buffer\ncontext copy_box\ncontext not_planned\nhelper buffer_made\nhelper buffer_again\n";
        let header = "struct pipe_box { unsigned x; struct pipe_resource *held; };\n\
            struct pipe_screen { struct pipe_context *(*make_context)(struct pipe_screen *screen, unsigned flags); };\n\
            struct pipe_context { void (*end_context)(struct pipe_context *ctx); struct pipe_resource *(*make_buffer)(struct pipe_context *ctx, unsigned size); \
            void (*copy_box)(struct pipe_context *ctx, struct pipe_resource *dst, const struct pipe_box *box, struct wc_odd *odd); void (*set_sample)(struct pipe_context *ctx, unsigned count); };\n\
            struct u_transfer_vtbl { struct pipe_resource *(*buffer_made)(struct pipe_context *ctx, unsigned size); struct pipe_resource *(*buffer_again)(struct pipe_context *ctx, unsigned size); };\n";
        let answer = match check(MADE_UP, in_scope, &cheader::read(&[header.to_string()])) {
            Ok(report) | Err(report) => report,
        };
        let (report, problems) = answer.split_once("PROBLEMS ").expect("the made-up plan has problems");
        let mut lines: Vec<&str> = report.lines().filter(|line| !line.starts_with("KIND ")).collect();
        let kinds = super::KINDS.len();
        let counted = format!("GALLIUM PLAN: 7 pointers planned (5 of the 5 of pipe_screen and pipe_context, 2 of u_transfer_vtbl), {kinds} kinds");
        assert_eq!(lines.remove(0), counted);
        assert_eq!(
            lines,
            [
                "  pipe_screen.make_context [Makes([\"Context\"])] called at made up",
                "  pipe_context.end_context [GivesBack([\"Context\"])] called at made up",
                "  pipe_context.make_buffer [Makes([\"Resource\"])] called at made up",
                "  pipe_context.copy_box [Reads([\"Resource\"])] called at made up",
                "  pipe_context.set_sample [MesaFills(\"u_default_set_sample\")] called at made up",
                "  u_transfer_vtbl.buffer_made [SameAs(\"pipe_context.make_buffer\")] called at made up",
                "  u_transfer_vtbl.buffer_again [SameAs(\"u_transfer_vtbl.buffer_made\")] called at made up",
                "  FILLED BY THE DIRECT CRATE pipe_context.set_sample with Mesa's u_default_set_sample",
                "GALLIUM PLAIN DATA: each structure a planned pointer reads, its fields as read, the objects it names",
                "  pipe_box: 2 fields (0 bit-fields), names objects at [held:struct pipe_resource]",
                "  wc_odd: 0 fields (0 bit-fields), names objects at []",
                "GALLIUM MAPPING: parameters and returns by row",
                "  4 an object made: returned by value, None where refused",
                "  1 an object of the pointer's kinds: by reference, or by value where it gives it back",
                "  3 nothing",
                "  5 number by value",
                "  1 plain data naming objects, read during the call: each handle a reference of its kind, refused when it is none",
                "  6 the context: &self",
                "  1 the library: &self",
                "UNMAPPED 1",
                "  pipe_context.copy_box odd: struct wc_odd*",
            ]
        );
        let kind_line = |kind: &str| report.lines().find(|line| line.starts_with(&format!("KIND {kind} ("))).and_then(|line| line.rsplit_once("): ")).map(|(_, rest)| rest);
        assert_eq!(kind_line(CONTEXT), Some("made by [make_context] given back by [end_context] used by 0"));
        assert_eq!(kind_line(super::RESOURCE), Some("made by [make_buffer] given back by [] used by 1"));
        let mut problems: Vec<&str> = problems.lines().skip(1).map(str::trim).collect();
        // Of the kind problems, those of the two kinds the plan names (every other kind is made and given back by none).
        // A kind the plan names nowhere is made and given back by none, but the screen, made by the loader, only the second.
        for (wanted, kind) in [(true, "kind Fence is made by no pointer"), (true, "kind Fence is given back by no pointer"), (false, "kind Screen is made by no pointer"), (true, "kind Screen is given back by no pointer")] {
            assert_eq!(problems.contains(&kind), wanted, "{kind}");
        }
        problems.retain(|problem| !problem.starts_with("kind ") || problem.starts_with("kind Context ") || problem.starts_with("kind Resource "));
        assert_eq!(
            problems,
            [
                "in scope, not planned: pipe_context.not_planned",
                "planned, not in scope: pipe_context.set_sample",
                "kind Resource is given back by no pointer",
                "unmapped: pipe_context.copy_box odd: struct wc_odd*",
            ]
        );
    }

    /// Checks that a handle is found at any depth of structures held by value, with the path to it.
    ///
    /// A structure holding one it is inside (which C forbids) is not entered again, whether the walk starts in the loop
    /// or above it. Run in a process of its own, so that a walk that never ends fails this test.
    #[test]
    fn handles_are_found_at_any_depth_and_a_loop_ends() {
        crate::own_process::run(module_path!(), "handles_are_found_at_any_depth_and_a_loop_ends", || {
            let header = cheader::read(&[
                "struct pipe_l1 { struct pipe_l2 a; };\nstruct pipe_l2 { struct pipe_l3 b; };\nstruct pipe_l3 { struct pipe_l4 c; };\nstruct pipe_l4 { struct pipe_l5 d; };\n\
                struct pipe_l5 { struct pipe_l6 e; };\nstruct pipe_l6 { struct pipe_resource *deep; };\n\
                struct pipe_loop { struct pipe_back back; struct pipe_query *query; };\nstruct pipe_back { struct pipe_loop again; struct pipe_fence_handle *fence; };\n\
                struct pipe_start { struct pipe_loop l; };\n"
                    .to_string(),
            ]);
            let handles = |name: &str| {
                let mut out = Vec::new();
                super::collect_handles(&header, name, "", &[], &mut out);
                out
            };
            assert_eq!(handles("pipe_l1"), ["a.b.c.d.e.deep:struct pipe_resource"]);
            assert_eq!(handles("pipe_loop"), ["back.fence:struct pipe_fence_handle", "query:struct pipe_query"]);
            assert_eq!(handles("pipe_start"), ["l.back.fence:struct pipe_fence_handle", "l.query:struct pipe_query"]);
        });
    }

    /// Checks that a structure names objects by a handle field, a const one or one in a union too.
    #[test]
    fn a_structure_names_objects_by_its_handle_fields() {
        let header = cheader::read(&["struct pipe_holder { const struct pipe_resource *read; };\nunion pipe_either { struct pipe_sampler_view *view; unsigned count; };\nstruct pipe_plain { unsigned count; };\n".to_string()]);
        let named = ["struct pipe_holder", "union pipe_either", "struct pipe_plain"].map(|base| super::names_objects(&header, base));
        assert_eq!(named, [true, true, false]);
    }

    /// Checks that each row of the mapping rule holds only under its condition.
    #[test]
    fn each_row_holds_only_under_its_condition() {
        const PLAN: &[Entry] = &[
            entry(PIPE_SCREEN, "plain", &[Role::Reads(&[])]),
            entry(PIPE_SCREEN, "resource_create", &[Role::Makes(&[super::RESOURCE])]),
            entry(super::TRANSFER_TABLE, "resource_create", &[Role::SameAs("pipe_screen.resource_create")]),
            entry(PIPE_CONTEXT, "bind_state", &[Role::Binds("Blend")]),
        ];
        let header = cheader::read(&[String::new()]);
        let [plain, made, same, binds] = [&PLAN[0], &PLAN[1], &PLAN[2], &PLAN[3]];
        let at = |entry: &Entry, name: &str, base: &str, pointers: usize, first: bool| row(PLAN, entry, &param(name, base, pointers), first, &header);
        let made_row = Some(super::ROW_OBJECT_MADE);
        // The same function as another pointer: that pointer's rows.
        assert_eq!(at(same, crate::cheader::RETURN, super::RESOURCE_HANDLE, 1, false), made_row);
        assert_eq!(at(made, crate::cheader::RETURN, super::RESOURCE_HANDLE, 1, false), made_row);
        assert_eq!(at(plain, crate::cheader::RETURN, super::RESOURCE_HANDLE, 1, false), None);
        assert_eq!(at(plain, crate::cheader::RETURN, crate::c_types::VOID, 0, false), Some(crate::cheader::ROW_NOTHING));
        assert_eq!(at(plain, "value", crate::c_types::VOID, 0, false), None);
        assert_eq!(at(plain, "screen", super::SCREEN_HANDLE, 1, true), Some(super::ROW_LIBRARY));
        assert_eq!(at(plain, "screen", super::SCREEN_HANDLE, 1, false), None);
        // A void pointer is an object only for a pointer of some kind.
        assert_eq!(at(binds, "state", crate::c_types::VOID, 1, false), Some(super::ROW_OBJECT_BOUND));
        assert_eq!(at(plain, "state", crate::c_types::VOID, 1, false), None);
        // What a call only reads is const: bytes, and a handle's own structure, a template (else the object itself).
        assert_eq!(at(plain, "data", "const void", 1, false), Some(super::ROW_BYTES_READ));
        assert_eq!(at(plain, "templat", "const struct pipe_resource", 1, false), Some(super::ROW_TEMPLATE));
        assert_eq!(at(plain, "resource", super::RESOURCE_HANDLE, 1, false), Some(super::ROW_OBJECT));
        assert_eq!(at(plain, "values", "const unsigned", 1, false), Some(super::ROW_NUMBERS_READ));
        assert_eq!(at(plain, "values", crate::c_types::UNSIGNED, 1, false), None);
        assert_eq!(at(plain, "state", "const struct pipe_shader_state", 1, false), Some(super::ROW_PROGRAM));
        assert_eq!(at(plain, "state", super::SHADER_STATE, 1, false), None);
        assert_eq!(at(plain, "state", crate::gallium_interface::BOX_HANDLE, 0, false), Some(super::ROW_DATA_BY_VALUE));
        assert_eq!(at(plain, "state", "struct wc_box", 0, false), None);
        assert_eq!(at(plain, crate::cheader::RETURN, "const char", 1, false), Some(super::ROW_TEXT_OUT));
        assert_eq!(at(plain, "name", "const char", 1, false), None);
        assert_eq!(at(plain, crate::cheader::RETURN, crate::c_types::CHAR, 1, false), None);
        assert_eq!(at(plain, "values", crate::c_types::F32, 1, false), Some(super::ROW_DATA_OUT));
        assert_eq!(at(plain, "values", "const float", 1, false), None);
    }

    /// Checks that a structure's objects are listed with the path of each, through structures held by value and not by pointer.
    #[test]
    fn a_structures_objects_are_listed_by_path() {
        let text = "struct pipe_inner { struct pipe_resource *held; };\nstruct pipe_outer { struct pipe_resource *own; struct pipe_inner by_value; struct pipe_inner *by_pointer; struct pipe_resource whole; };\n";
        let mut found = Vec::new();
        super::collect_handles(&cheader::read(&[text.to_string()]), "pipe_outer", "", &[], &mut found);
        assert_eq!(found, ["own:struct pipe_resource", "by_value.held:struct pipe_resource"]);
    }

    /// Checks that a structure a call reads is told apart by whether it names an object, and is read only where it is const.
    #[test]
    fn a_structure_read_is_told_apart_by_the_objects_it_names() {
        const PLAN: &[Entry] = &[entry(PIPE_CONTEXT, "plain", &[Role::Reads(&[])])];
        let header = cheader::read(&["struct pipe_size { unsigned x; };\nstruct pipe_holder { struct pipe_resource *held; };\n".to_string()]);
        let at = |base: &str| row(PLAN, &PLAN[0], &param("state", base, 1), false, &header);
        assert_eq!(at("const struct pipe_holder"), Some(super::ROW_DATA_NAMING_OBJECTS));
        assert_eq!(at("const struct pipe_size"), Some(super::ROW_DATA_READ));
        assert_eq!([at("struct pipe_holder"), at("struct pipe_size"), at("const struct wc_size")], [None, None, None]);
    }

    /// Checks that a pointer the same as another takes that pointer's rows from the plan it is given.
    ///
    /// In this made-up plan pipe_screen.resource_create only reads, so the pointer the same as it maps a returned
    /// resource by no row, though the generator's plan has resource_create make one.
    #[test]
    fn the_same_pointer_is_looked_up_in_the_plan_given() {
        const READS: &[Entry] = &[
            entry(PIPE_SCREEN, "resource_create", &[Role::Reads(&[super::RESOURCE])]),
            entry(super::TRANSFER_TABLE, "resource_create", &[Role::SameAs("pipe_screen.resource_create")]),
        ];
        let header = cheader::read(&[String::new()]);
        let returned = param(crate::cheader::RETURN, super::RESOURCE_HANDLE, 1);
        assert_eq!(row(READS, &READS[1], &returned, false, &header), None);
        assert_eq!(row(super::PLAN, &READS[1], &returned, false, &header), Some(super::ROW_OBJECT_MADE));
    }
}
