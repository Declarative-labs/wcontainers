// Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit.
//! The serving glue's first slice: the screen's and the context's life, the five states, the setters of plain values and of numbers, the
//! screen's names, the readers of plain answers, the resources, sampler views and stream output targets made, bound and let go, the framebuffer, the programs of each stage, the draws and the blits. Each entry of
//! `Table` is called by its trampoline in serve.c with keys and flat copies by value; it finds the screen and the objects by key,
//! refuses a key not held, and calls the implementation with no lock held. Rust follows no pointer of Mesa's.
//! Every entry runs under `registry::guarded` (a destroy, which answers that it took its key out, guards the
//! implementation's call alone), and every value of the implementation is dropped under a guard: a panic of the
//! implementation is answered as a refusal and never reaches C.

use std::sync::Arc;

use wcontainers_gallium::{Gallium, GalliumContext, values};

use crate::flat::*;
use crate::held::{Held, Keys, ObjectKind, flag};
use crate::registry::{self, Map, Shield};

/// An implementation the glue can serve: its objects may be used from Mesa's threads.
///
/// Its programs are the Mesa compiler bridge's: Mesa gives a driver its own `nir_shader`, which only the bridge's received
/// program holds.
pub trait Servable: Gallium<Compiler = wcontainers_mesa_compiler_direct::Bridge, Context: Send + Sync, Blend: Send + Sync, DepthStencilAlpha: Send + Sync, Rasterizer: Send + Sync, Sampler: Send + Sync, VertexElements: Send + Sync, VertexShader: Send + Sync, FragmentShader: Send + Sync, GeometryShader: Send + Sync, TessControlShader: Send + Sync, TessEvaluationShader: Send + Sync, ComputeShader: Send + Sync, Resource: Send + Sync, SamplerView: Send + Sync, StreamOutputTarget: Send + Sync, Query: Send + Sync, ActiveQuery: Send + Sync, EndOnlyQuery: Send + Sync, Fence: Send + Sync, Mapping: Send + Sync> + Send + Sync + 'static {}

impl<G: Gallium<Compiler = wcontainers_mesa_compiler_direct::Bridge, Context: Send + Sync, Blend: Send + Sync, DepthStencilAlpha: Send + Sync, Rasterizer: Send + Sync, Sampler: Send + Sync, VertexElements: Send + Sync, VertexShader: Send + Sync, FragmentShader: Send + Sync, GeometryShader: Send + Sync, TessControlShader: Send + Sync, TessEvaluationShader: Send + Sync, ComputeShader: Send + Sync, Resource: Send + Sync, SamplerView: Send + Sync, StreamOutputTarget: Send + Sync, Query: Send + Sync, ActiveQuery: Send + Sync, EndOnlyQuery: Send + Sync, Fence: Send + Sync, Mapping: Send + Sync> + Send + Sync + 'static> Servable for G {}

/// The most bytes of a name the glue gives Mesa (serve.c's WC_BYTES).
///
/// Mesa's own drivers keep their names in buffers of fixed size too.
pub const BYTES: usize = 256;

/// The bytes the implementation gives Mesa (a name), as serve.c's `struct wc_bytes`.
///
/// C keeps all BYTES and reads them as text, which ends at the first zero byte.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Bytes {
    /// The bytes, zero after those given.
    pub bytes: [u8; BYTES],
}

impl Bytes {
    /// The first BYTES of `given`, zero after them.
    pub fn of(given: &[u8]) -> Bytes {
        let mut bytes = [0; BYTES];
        for (to, from) in bytes.iter_mut().zip(given) {
            *to = *from;
        }
        Bytes { bytes }
    }
}

/// The Rust functions serve.c's trampolines call, as serve.c's `struct wc_table` (the same order).
#[repr(C)]
pub struct Table {
    /// `pipe_screen.context_create`.
    context_create: extern "C" fn(usize, usize, usize, u32) -> usize,
    /// `pipe_screen.destroy`.
    screen_destroy: extern "C" fn(usize, usize) -> u8,
    /// `pipe_context.destroy`.
    context_destroy: extern "C" fn(usize, usize) -> u8,
    /// `pipe_screen.get_name`.
    get_name: extern "C" fn(usize, usize) -> Bytes,
    /// `pipe_screen.get_vendor`.
    get_vendor: extern "C" fn(usize, usize) -> Bytes,
    /// `pipe_screen.get_device_vendor`.
    get_device_vendor: extern "C" fn(usize, usize) -> Bytes,
    /// `pipe_screen.is_format_supported`.
    is_format_supported: extern "C" fn(usize, usize, u32, u32, u32, u32, u32) -> u8,
    /// `pipe_screen.resource_create`.
    resource_create: extern "C" fn(usize, usize, FlatResourceTemplate) -> usize,
    /// `pipe_screen.resource_destroy`.
    resource_destroy: extern "C" fn(usize, usize, usize) -> u8,
    /// `pipe_context.create_blend_state`.
    create_blend_state: extern "C" fn(usize, usize, FlatBlendState) -> usize,
    /// `pipe_context.bind_blend_state`.
    bind_blend_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.delete_blend_state`.
    delete_blend_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.create_depth_stencil_alpha_state`.
    create_depth_stencil_alpha_state: extern "C" fn(usize, usize, FlatDepthStencilAlphaState) -> usize,
    /// `pipe_context.bind_depth_stencil_alpha_state`.
    bind_depth_stencil_alpha_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.delete_depth_stencil_alpha_state`.
    delete_depth_stencil_alpha_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.create_rasterizer_state`.
    create_rasterizer_state: extern "C" fn(usize, usize, FlatRasterizerState) -> usize,
    /// `pipe_context.bind_rasterizer_state`.
    bind_rasterizer_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.delete_rasterizer_state`.
    delete_rasterizer_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.create_sampler_state`.
    create_sampler_state: extern "C" fn(usize, usize, FlatSamplerState) -> usize,
    /// `pipe_context.bind_sampler_states`.
    bind_sampler_states: extern "C" fn(usize, usize, i32, u32, *const usize, usize),
    /// `pipe_context.delete_sampler_state`.
    delete_sampler_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.create_vertex_elements_state`.
    create_vertex_elements_state: extern "C" fn(usize, usize, *const FlatVertexElement, usize) -> usize,
    /// `pipe_context.bind_vertex_elements_state`.
    bind_vertex_elements_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.delete_vertex_elements_state`.
    delete_vertex_elements_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.set_blend_color`.
    set_blend_color: extern "C" fn(usize, usize, FlatBlendColor),
    /// `pipe_context.set_stencil_ref`.
    set_stencil_ref: extern "C" fn(usize, usize, FlatStencilRef),
    /// `pipe_context.set_clip_state`.
    set_clip_state: extern "C" fn(usize, usize, FlatClipState),
    /// `pipe_context.set_polygon_stipple`.
    set_polygon_stipple: extern "C" fn(usize, usize, FlatPolyStipple),
    /// `pipe_context.set_scissor_states`.
    set_scissor_states: extern "C" fn(usize, usize, u32, *const FlatScissorState, usize),
    /// `pipe_context.set_viewport_states`.
    set_viewport_states: extern "C" fn(usize, usize, u32, *const FlatViewportState, usize),
    /// `pipe_context.set_sample_mask`.
    set_sample_mask: extern "C" fn(usize, usize, u32),
    /// `pipe_context.set_patch_vertices`.
    set_patch_vertices: extern "C" fn(usize, usize, u8),
    /// `pipe_context.set_active_query_state`.
    set_active_query_state: extern "C" fn(usize, usize, u8),
    /// `pipe_context.texture_barrier`.
    texture_barrier: extern "C" fn(usize, usize, u32),
    /// `pipe_context.memory_barrier`.
    memory_barrier: extern "C" fn(usize, usize, u32),
    /// `pipe_context.get_timestamp`.
    get_timestamp: extern "C" fn(usize, usize) -> u64,
    /// `pipe_context.get_device_reset_status`.
    get_device_reset_status: extern "C" fn(usize, usize) -> u32,
    /// `pipe_context.create_sampler_view`.
    create_sampler_view: extern "C" fn(usize, usize, usize, FlatSamplerViewTemplate) -> usize,
    /// `pipe_context.sampler_view_destroy`.
    sampler_view_destroy: extern "C" fn(usize, usize, usize) -> u8,
    /// `pipe_context.set_sampler_views`.
    set_sampler_views: extern "C" fn(usize, usize, i32, u32, u32, *const usize, usize, u8),
    /// `pipe_context.set_framebuffer_state`.
    set_framebuffer_state: extern "C" fn(usize, usize, FlatFramebufferState),
    /// `pipe_context.create_vs_state`.
    create_vs_state: extern "C" fn(usize, usize, *mut core::ffi::c_void, FlatShaderState) -> usize,
    /// `pipe_context.bind_vs_state`.
    bind_vs_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.delete_vs_state`.
    delete_vs_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.create_fs_state`.
    create_fs_state: extern "C" fn(usize, usize, *mut core::ffi::c_void, FlatShaderState) -> usize,
    /// `pipe_context.bind_fs_state`.
    bind_fs_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.delete_fs_state`.
    delete_fs_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.create_gs_state`.
    create_gs_state: extern "C" fn(usize, usize, *mut core::ffi::c_void, FlatShaderState) -> usize,
    /// `pipe_context.bind_gs_state`.
    bind_gs_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.delete_gs_state`.
    delete_gs_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.create_tcs_state`.
    create_tcs_state: extern "C" fn(usize, usize, *mut core::ffi::c_void, FlatShaderState) -> usize,
    /// `pipe_context.bind_tcs_state`.
    bind_tcs_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.delete_tcs_state`.
    delete_tcs_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.create_tes_state`.
    create_tes_state: extern "C" fn(usize, usize, *mut core::ffi::c_void, FlatShaderState) -> usize,
    /// `pipe_context.bind_tes_state`.
    bind_tes_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.delete_tes_state`.
    delete_tes_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.create_compute_state`.
    create_compute_state: extern "C" fn(usize, usize, *mut core::ffi::c_void, FlatComputeState) -> usize,
    /// `pipe_context.bind_compute_state`.
    bind_compute_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.delete_compute_state`.
    delete_compute_state: extern "C" fn(usize, usize, usize),
    /// `pipe_context.create_stream_output_target`.
    create_stream_output_target: extern "C" fn(usize, usize, usize, u32, u32) -> usize,
    /// `pipe_context.stream_output_target_destroy`.
    stream_output_target_destroy: extern "C" fn(usize, usize, usize) -> u8,
    /// `pipe_context.set_stream_output_targets`.
    set_stream_output_targets: extern "C" fn(usize, usize, *const usize, *const u32, usize, u32),
    /// `pipe_context.draw_vbo`.
    draw_vbo: extern "C" fn(usize, usize, FlatDrawInfo, u32, u8, FlatDrawIndirectInfo, *const FlatDrawStartCountBias, usize, *const u8, usize),
    /// `pipe_context.blit`.
    blit: extern "C" fn(usize, usize, FlatBlitInfo),
    /// `pipe_context.resource_copy_region`.
    resource_copy_region: extern "C" fn(usize, usize, usize, u32, u32, u32, u32, usize, u32, FlatPipeBox),
    /// `pipe_context.flush_resource`.
    flush_resource: extern "C" fn(usize, usize, usize),
    /// `pipe_context.buffer_subdata`.
    buffer_subdata: extern "C" fn(usize, usize, usize, u32, u32, *const u8, usize),
    /// `pipe_context.create_query`.
    create_query: extern "C" fn(usize, usize, u32, u32) -> usize,
    /// `pipe_context.destroy_query`.
    destroy_query: extern "C" fn(usize, usize, usize),
    /// `pipe_context.begin_query`.
    begin_query: extern "C" fn(usize, usize, usize) -> u8,
    /// `pipe_context.end_query`.
    end_query: extern "C" fn(usize, usize, usize) -> u8,
    /// `pipe_context.get_query_result`.
    get_query_result: extern "C" fn(usize, usize, usize, u8, *mut u8, usize) -> u8,
    /// `pipe_context.render_condition`.
    render_condition: extern "C" fn(usize, usize, usize, u8, u32),
    /// `pipe_context.flush`.
    flush: extern "C" fn(usize, usize, u8, u32) -> usize,
    /// `pipe_screen.fence_reference`.
    fence_reference: extern "C" fn(usize, usize, usize),
    /// `pipe_screen.fence_finish`.
    fence_finish: extern "C" fn(usize, usize, usize, u64) -> u8,
    /// `pipe_screen.flush_frontbuffer`.
    flush_frontbuffer: extern "C" fn(usize, usize, usize, usize, u32, u32, u64, *const FlatPipeBox, usize),
    /// `pipe_context.texture_subdata`.
    texture_subdata: extern "C" fn(usize, usize, usize, u32, u32, FlatPipeBox, *const u8, usize, u32, u64),
    /// `pipe_context.generate_mipmap`.
    generate_mipmap: extern "C" fn(usize, usize, usize, u32, u32, u32, u32, u32) -> u8,
    /// `pipe_context.clear`.
    clear: extern "C" fn(usize, usize, u32, u32, u8, u8, FlatScissorState, u32, u32, u32, u32, f64, u32),
    /// `pipe_context.clear_render_target`.
    clear_render_target: extern "C" fn(usize, usize, FlatSurface, u32, u32, u32, u32, u32, u32, u32, u32, u8),
    /// `pipe_context.clear_depth_stencil`.
    clear_depth_stencil: extern "C" fn(usize, usize, FlatSurface, u32, f64, u32, u32, u32, u32, u32, u8),
    /// `pipe_context.launch_grid`.
    launch_grid: extern "C" fn(usize, usize, FlatGridInfo),
    /// `pipe_context.set_vertex_buffers`.
    set_vertex_buffers: extern "C" fn(usize, usize, *const FlatVertexBuffer, usize),
    /// `pipe_context.set_shader_buffers`.
    set_shader_buffers: extern "C" fn(usize, usize, i32, u32, u32, u8, *const FlatShaderBuffer, u32),
    /// `pipe_context.set_shader_images`.
    set_shader_images: extern "C" fn(usize, usize, i32, u32, u32, u32, u8, *const FlatImageView),
    /// `pipe_context.set_constant_buffer`.
    set_constant_buffer: extern "C" fn(usize, usize, i32, u32, u8, FlatConstantBuffer, *const u8, usize),
    /// `pipe_context.buffer_map`.
    buffer_map: extern "C" fn(usize, usize, usize, u32, u32, FlatPipeBox) -> Lent,
    /// `pipe_context.buffer_unmap`.
    buffer_unmap: extern "C" fn(usize, usize, usize, *const u8, usize) -> u8,
    /// `u_transfer_vtbl.transfer_map`.
    transfer_map: extern "C" fn(usize, usize, usize, u32, u32, FlatPipeBox) -> Lent,
    /// `u_transfer_vtbl.transfer_unmap`.
    transfer_unmap: extern "C" fn(usize, usize, usize, *const u8, usize) -> u8,
    /// `u_transfer_vtbl.transfer_flush_region`.
    transfer_flush_region: extern "C" fn(usize, usize, usize, *const u8, usize, FlatPipeBox),
    /// `pipe_screen.shader_caps`, by stage.
    shader_caps: extern "C" fn(usize, usize, i32) -> FlatShaderCaps,
    /// `pipe_screen.caps`, with the two values Mesa computes from the stages' capabilities.
    caps: extern "C" fn(usize, usize, u32, u8) -> FlatCaps,
    /// `pipe_screen.compute_caps`.
    compute_caps: extern "C" fn(usize, usize) -> FlatComputeCaps,
    /// A mapping's bytes copied into those C lends Mesa, once, or, for none, the mapping given back at once.
    mapped_bytes: extern "C" fn(usize, usize, usize, *mut u8, usize) -> u8,
}

/// A screen being served.
///
/// The objects Mesa holds by key, the implementation, and the table its trampolines call. Its fields drop as declared:
/// the states, the contexts' counted objects (Mesa ends each while its context lives), the contexts, the screen's
/// counted objects they may use, the screen.
pub struct Served<G: Servable> {
    /// Each Blend Mesa holds, by key.
    pub blend: Map<G::Blend>,
    /// Each DepthStencilAlpha Mesa holds, by key.
    pub depth_stencil_alpha: Map<G::DepthStencilAlpha>,
    /// Each Rasterizer Mesa holds, by key.
    pub rasterizer: Map<G::Rasterizer>,
    /// Each Sampler Mesa holds, by key.
    pub sampler: Map<G::Sampler>,
    /// Each VertexElements Mesa holds, by key.
    pub vertex_elements: Map<G::VertexElements>,
    /// Each VertexShader Mesa holds, by key.
    pub vertex_shaders: Map<G::VertexShader>,
    /// Each FragmentShader Mesa holds, by key.
    pub fragment_shaders: Map<G::FragmentShader>,
    /// Each GeometryShader Mesa holds, by key.
    pub geometry_shaders: Map<G::GeometryShader>,
    /// Each TessControlShader Mesa holds, by key.
    pub tess_control_shaders: Map<G::TessControlShader>,
    /// Each TessEvaluationShader Mesa holds, by key.
    pub tess_evaluation_shaders: Map<G::TessEvaluationShader>,
    /// Each ComputeShader Mesa holds, by key.
    pub compute_shaders: Map<G::ComputeShader>,
    /// Each query Mesa holds, by its key for its life, as the kind it is now.
    pub queries: Map<HeldQuery<G>>,
    /// Each mapping Mesa holds, by key, until its unmap.
    pub mappings: Map<HeldMapping<G>>,
    /// The glue's handle of each SamplerView Mesa holds (one for all of Mesa's references), by key.
    pub sampler_views: Map<Arc<G::SamplerView>>,
    /// The glue's handle of each StreamOutputTarget Mesa holds (one for all of Mesa's references), by key.
    pub stream_output_targets: Map<Arc<G::StreamOutputTarget>>,
    /// Each context Mesa holds, by key.
    pub contexts: Map<G::Context>,
    /// The glue's handle of each Resource Mesa holds (one for all of Mesa's references), by key.
    pub resources: Map<Arc<G::Resource>>,
    /// The glue's handle of each fence Mesa holds (one for all of Mesa's references), by key.
    pub fences: Map<Arc<G::Fence>>,
    /// The implementation (dropped under a guard).
    pub screen: Shield<G>,
    /// The table serve.c's trampolines call; it lives as long as the screen is served.
    pub table: Table,
}

impl<G: Servable> Served<G> {
    /// A screen of the implementation, with nothing held yet.
    pub fn new(screen: G) -> Served<G> {
        Served {
            blend: Map::default(),
            depth_stencil_alpha: Map::default(),
            rasterizer: Map::default(),
            sampler: Map::default(),
            vertex_elements: Map::default(),
            vertex_shaders: Map::default(),
            fragment_shaders: Map::default(),
            geometry_shaders: Map::default(),
            tess_control_shaders: Map::default(),
            tess_evaluation_shaders: Map::default(),
            compute_shaders: Map::default(),
            queries: Map::default(),
            mappings: Map::default(),
            sampler_views: Map::default(),
            stream_output_targets: Map::default(),
            contexts: Map::default(),
            resources: Map::default(),
            fences: Map::default(),
            screen: Shield::new(screen),
            table: Table {
            context_create: context_create::<G>,
            screen_destroy: screen_destroy::<G>,
            context_destroy: context_destroy::<G>,
            get_name: get_name::<G>,
            get_vendor: get_vendor::<G>,
            get_device_vendor: get_device_vendor::<G>,
            is_format_supported: is_format_supported::<G>,
            resource_create: resource_create::<G>,
            resource_destroy: resource_destroy::<G>,
            create_blend_state: create_blend_state::<G>,
            bind_blend_state: bind_blend_state::<G>,
            delete_blend_state: delete_blend_state::<G>,
            create_depth_stencil_alpha_state: create_depth_stencil_alpha_state::<G>,
            bind_depth_stencil_alpha_state: bind_depth_stencil_alpha_state::<G>,
            delete_depth_stencil_alpha_state: delete_depth_stencil_alpha_state::<G>,
            create_rasterizer_state: create_rasterizer_state::<G>,
            bind_rasterizer_state: bind_rasterizer_state::<G>,
            delete_rasterizer_state: delete_rasterizer_state::<G>,
            create_sampler_state: create_sampler_state::<G>,
            bind_sampler_states: bind_sampler_states::<G>,
            delete_sampler_state: delete_sampler_state::<G>,
            create_vertex_elements_state: create_vertex_elements_state::<G>,
            bind_vertex_elements_state: bind_vertex_elements_state::<G>,
            delete_vertex_elements_state: delete_vertex_elements_state::<G>,
            set_blend_color: set_blend_color::<G>,
            set_stencil_ref: set_stencil_ref::<G>,
            set_clip_state: set_clip_state::<G>,
            set_polygon_stipple: set_polygon_stipple::<G>,
            set_scissor_states: set_scissor_states::<G>,
            set_viewport_states: set_viewport_states::<G>,
            set_sample_mask: set_sample_mask::<G>,
            set_patch_vertices: set_patch_vertices::<G>,
            set_active_query_state: set_active_query_state::<G>,
            texture_barrier: texture_barrier::<G>,
            memory_barrier: memory_barrier::<G>,
            get_timestamp: get_timestamp::<G>,
            get_device_reset_status: get_device_reset_status::<G>,
            create_sampler_view: create_sampler_view::<G>,
            sampler_view_destroy: sampler_view_destroy::<G>,
            set_sampler_views: set_sampler_views::<G>,
            set_framebuffer_state: set_framebuffer_state::<G>,
            create_vs_state: create_vs_state::<G>,
            bind_vs_state: bind_vs_state::<G>,
            delete_vs_state: delete_vs_state::<G>,
            create_fs_state: create_fs_state::<G>,
            bind_fs_state: bind_fs_state::<G>,
            delete_fs_state: delete_fs_state::<G>,
            create_gs_state: create_gs_state::<G>,
            bind_gs_state: bind_gs_state::<G>,
            delete_gs_state: delete_gs_state::<G>,
            create_tcs_state: create_tcs_state::<G>,
            bind_tcs_state: bind_tcs_state::<G>,
            delete_tcs_state: delete_tcs_state::<G>,
            create_tes_state: create_tes_state::<G>,
            bind_tes_state: bind_tes_state::<G>,
            delete_tes_state: delete_tes_state::<G>,
            create_compute_state: create_compute_state::<G>,
            bind_compute_state: bind_compute_state::<G>,
            delete_compute_state: delete_compute_state::<G>,
            create_stream_output_target: create_stream_output_target::<G>,
            stream_output_target_destroy: stream_output_target_destroy::<G>,
            set_stream_output_targets: set_stream_output_targets::<G>,
            draw_vbo: draw_vbo::<G>,
            blit: blit::<G>,
            resource_copy_region: resource_copy_region::<G>,
            flush_resource: flush_resource::<G>,
            buffer_subdata: buffer_subdata::<G>,
            create_query: create_query::<G>,
            destroy_query: destroy_query::<G>,
            begin_query: begin_query::<G>,
            end_query: end_query::<G>,
            get_query_result: get_query_result::<G>,
            render_condition: render_condition::<G>,
            flush: flush::<G>,
            fence_reference: fence_reference::<G>,
            fence_finish: fence_finish::<G>,
            flush_frontbuffer: flush_frontbuffer::<G>,
            texture_subdata: texture_subdata::<G>,
            generate_mipmap: generate_mipmap::<G>,
            clear: clear::<G>,
            clear_render_target: clear_render_target::<G>,
            clear_depth_stencil: clear_depth_stencil::<G>,
            launch_grid: launch_grid::<G>,
            set_vertex_buffers: set_vertex_buffers::<G>,
            set_shader_buffers: set_shader_buffers::<G>,
            set_shader_images: set_shader_images::<G>,
            set_constant_buffer: set_constant_buffer::<G>,
            buffer_map: buffer_map::<G>,
            buffer_unmap: buffer_unmap::<G>,
            transfer_map: transfer_map::<G>,
            transfer_unmap: transfer_unmap::<G>,
            transfer_flush_region: transfer_flush_region::<G>,
            shader_caps: shader_caps::<G>,
            caps: caps::<G>,
            compute_caps: compute_caps::<G>,
            mapped_bytes: mapped_bytes::<G>,
            },
        }
    }

    /// The objects a call's plain data names (`keys`) that the glue holds, each by its handle.
    ///
    /// An object not held here, or of a kind no map lends (a context), is not: the owned value naming one is refused.
    /// Client memory is held apart, by the entry that copied it.
    pub fn held(&self, keys: &Keys) -> Held<G> {
        let mut held = Held::new();
        for &(kind, key) in &keys.objects {
            match kind {
                ObjectKind::Resource => {
                    if let Some(object) = self.resources.get(key) {
                        held.resources.push((key, Arc::clone(object.get())));
                    }
                }
                ObjectKind::SamplerView => {
                    if let Some(object) = self.sampler_views.get(key) {
                        held.sampler_views.push((key, Arc::clone(object.get())));
                    }
                }
                ObjectKind::StreamOutputTarget => {
                    if let Some(object) = self.stream_output_targets.get(key) {
                        held.stream_output_targets.push((key, Arc::clone(object.get())));
                    }
                }
                ObjectKind::Context => {}
            }
        }
        held
    }
}

#[cfg(mesa)]
#[expect(unsafe_code, reason = "serve.c defines wc_screen_create as declared here")]
unsafe extern "C" {
    fn wc_screen_create(key: usize, table: *const Table) -> usize;
}

/// Serves an implementation: the address of the `struct pipe_screen` Mesa calls (a number Rust never follows), or None
/// where C could not allocate it.
#[cfg(mesa)]
pub fn serve<G: Servable>(screen: G) -> Option<usize> {
    let served = Arc::new(Served::new(screen));
    let key = registry::keep_screen(Arc::clone(&served));
    #[expect(unsafe_code, reason = "serve.c: wc_screen_create takes the screen's key and a pointer to its table, which lives as long as the screen is served (the Arc kept in the registry until the screen's destroy), reads only the table's address and allocates the C screen")]
    // SAFETY: our own C function, given a number and a pointer to our own table, kept alive by the registry.
    let address = unsafe { wc_screen_create(key, &raw const served.table) };
    if address == 0 {
        let _ = registry::take_screen::<Served<G>>(key);
        return None;
    }
    Some(address)
}

/// Mesa's `pipe_screen.context_create`, from its trampoline in serve.c.
extern "C" fn context_create<G: Servable>(screen: usize, _context: usize, private: usize, flags: u32) -> usize {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Ok(private) = u64::try_from(private) else { return 0 };
        served.screen.context_create(private, flags).map_or(0, |made| served.contexts.insert(made))
    })
}

/// Mesa's `pipe_screen.destroy`, from its trampoline in serve.c.
extern "C" fn screen_destroy<G: Servable>(screen: usize, _context: usize) -> u8 {
    let Some(served) = registry::take_screen::<Served<G>>(screen) else { return 0 };
    registry::guarded((), || served.screen.destroy());
    1
}

/// Mesa's `pipe_context.destroy`, from its trampoline in serve.c.
extern "C" fn context_destroy<G: Servable>(screen: usize, context: usize) -> u8 {
    let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
    let Some(context) = served.contexts.take(context) else { return 0 };
    registry::guarded((), || context.destroy());
    1
}

/// Mesa's `pipe_screen.get_name`, from its trampoline in serve.c.
extern "C" fn get_name<G: Servable>(screen: usize, _context: usize) -> Bytes {
    registry::guarded(Bytes::of(&[]), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return Bytes::of(&[]) };
        Bytes::of(&served.screen.get_name())
    })
}

/// Mesa's `pipe_screen.get_vendor`, from its trampoline in serve.c.
extern "C" fn get_vendor<G: Servable>(screen: usize, _context: usize) -> Bytes {
    registry::guarded(Bytes::of(&[]), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return Bytes::of(&[]) };
        Bytes::of(&served.screen.get_vendor())
    })
}

/// Mesa's `pipe_screen.get_device_vendor`, from its trampoline in serve.c.
extern "C" fn get_device_vendor<G: Servable>(screen: usize, _context: usize) -> Bytes {
    registry::guarded(Bytes::of(&[]), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return Bytes::of(&[]) };
        Bytes::of(&served.screen.get_device_vendor())
    })
}

/// Mesa's `pipe_screen.is_format_supported`, from its trampoline in serve.c.
extern "C" fn is_format_supported<G: Servable>(screen: usize, _context: usize, format: u32, target: u32, sample_count: u32, storage_sample_count: u32, bindings: u32) -> u8 {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        u8::from(served.screen.is_format_supported(values::Format(format), values::TextureTarget(target), sample_count, storage_sample_count, bindings))
    })
}

/// Mesa's `pipe_screen.resource_create`, from its trampoline in serve.c.
extern "C" fn resource_create<G: Servable>(screen: usize, _context: usize, state: FlatResourceTemplate) -> usize {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let held = Held::<G>::new();
        let Some(owned) = state.owned(&held) else { return 0 };
        served.screen.resource_create(&owned).map_or(0, |made| served.resources.insert(Arc::new(made)))
    })
}

/// Mesa's `pipe_screen.resource_destroy`, from its trampoline in serve.c.
extern "C" fn resource_destroy<G: Servable>(screen: usize, _context: usize, object: usize) -> u8 {
    let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
    u8::from(served.resources.remove(object).is_some())
}

/// Mesa's `pipe_context.create_blend_state`, from its trampoline in serve.c.
extern "C" fn create_blend_state<G: Servable>(screen: usize, context: usize, state: FlatBlendState) -> usize {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let held = Held::<G>::new();
        let Some(owned) = state.owned(&held) else { return 0 };
        context.create_blend_state(&owned).map_or(0, |made| served.blend.insert(made))
    })
}

/// Mesa's `pipe_context.bind_blend_state`, from its trampoline in serve.c.
extern "C" fn bind_blend_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let object = if state == 0 { None } else {
            let Some(object) = served.blend.get(state) else { return };
            Some(object)
        };
        context.bind_blend_state(object.as_deref().map(Shield::get));
    })
}

/// Mesa's `pipe_context.delete_blend_state`, from its trampoline in serve.c.
extern "C" fn delete_blend_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(object) = served.blend.take(state) else { return };
        context.delete_blend_state(object.into_inner());
    })
}

/// Mesa's `pipe_context.create_depth_stencil_alpha_state`, from its trampoline in serve.c.
extern "C" fn create_depth_stencil_alpha_state<G: Servable>(screen: usize, context: usize, state: FlatDepthStencilAlphaState) -> usize {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let held = Held::<G>::new();
        let Some(owned) = state.owned(&held) else { return 0 };
        context.create_depth_stencil_alpha_state(&owned).map_or(0, |made| served.depth_stencil_alpha.insert(made))
    })
}

/// Mesa's `pipe_context.bind_depth_stencil_alpha_state`, from its trampoline in serve.c.
extern "C" fn bind_depth_stencil_alpha_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let object = if state == 0 { None } else {
            let Some(object) = served.depth_stencil_alpha.get(state) else { return };
            Some(object)
        };
        context.bind_depth_stencil_alpha_state(object.as_deref().map(Shield::get));
    })
}

/// Mesa's `pipe_context.delete_depth_stencil_alpha_state`, from its trampoline in serve.c.
extern "C" fn delete_depth_stencil_alpha_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(object) = served.depth_stencil_alpha.take(state) else { return };
        context.delete_depth_stencil_alpha_state(object.into_inner());
    })
}

/// Mesa's `pipe_context.create_rasterizer_state`, from its trampoline in serve.c.
extern "C" fn create_rasterizer_state<G: Servable>(screen: usize, context: usize, state: FlatRasterizerState) -> usize {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let held = Held::<G>::new();
        let Some(owned) = state.owned(&held) else { return 0 };
        context.create_rasterizer_state(&owned).map_or(0, |made| served.rasterizer.insert(made))
    })
}

/// Mesa's `pipe_context.bind_rasterizer_state`, from its trampoline in serve.c.
extern "C" fn bind_rasterizer_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let object = if state == 0 { None } else {
            let Some(object) = served.rasterizer.get(state) else { return };
            Some(object)
        };
        context.bind_rasterizer_state(object.as_deref().map(Shield::get));
    })
}

/// Mesa's `pipe_context.delete_rasterizer_state`, from its trampoline in serve.c.
extern "C" fn delete_rasterizer_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(object) = served.rasterizer.take(state) else { return };
        context.delete_rasterizer_state(object.into_inner());
    })
}

/// Mesa's `pipe_context.create_sampler_state`, from its trampoline in serve.c.
extern "C" fn create_sampler_state<G: Servable>(screen: usize, context: usize, state: FlatSamplerState) -> usize {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let held = Held::<G>::new();
        let Some(owned) = state.owned(&held) else { return 0 };
        context.create_sampler_state(&owned).map_or(0, |made| served.sampler.insert(made))
    })
}

/// Mesa's `pipe_context.bind_sampler_states`, from its trampoline in serve.c.
extern "C" fn bind_sampler_states<G: Servable>(screen: usize, context: usize, shader: i32, start_slot: u32, keys: *const usize, count: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        #[expect(unsafe_code, reason = "serve.c's wc_bind_sampler_states passes its own array of the count's keys, written, live until this entry returns and written by nothing else meanwhile (a count of 0: the array is still its own)")]
        // SAFETY: the pointer and the count are those of serve.c's array of keys, live for this call.
        let keys = unsafe { core::slice::from_raw_parts(keys, count) };
        let mut objects = Vec::with_capacity(keys.len());
        for &key in keys {
            if key == 0 {
                objects.push(None);
            } else {
                let Some(object) = served.sampler.get(key) else { return };
                objects.push(Some(object));
            }
        }
        let lent: Vec<_> = objects.iter().map(|object| object.as_deref().map(Shield::get)).collect();
        context.bind_sampler_states(values::MesaShaderStage(shader), start_slot, &lent);
    })
}

/// Mesa's `pipe_context.delete_sampler_state`, from its trampoline in serve.c.
extern "C" fn delete_sampler_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(object) = served.sampler.take(state) else { return };
        context.delete_sampler_state(object.into_inner());
    })
}

/// Mesa's `pipe_context.create_vertex_elements_state`, from its trampoline in serve.c.
extern "C" fn create_vertex_elements_state<G: Servable>(screen: usize, context: usize, elements: *const FlatVertexElement, count: usize) -> usize {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let held = Held::<G>::new();
        #[expect(unsafe_code, reason = "serve.c's wc_create_vertex_elements_state passes its own array of the count's flat copies, written, live until this entry returns and written by nothing else meanwhile (a count of 0: the array is still its own)")]
        // SAFETY: the pointer and the count are those of serve.c's array of flat copies, live for this call.
        let elements = unsafe { core::slice::from_raw_parts(elements, count) };
        let Some(owned) = elements.iter().map(|element| element.owned(&held)).collect::<Option<Vec<_>>>() else { return 0 };
        context.create_vertex_elements_state(&owned).map_or(0, |made| served.vertex_elements.insert(made))
    })
}

/// Mesa's `pipe_context.bind_vertex_elements_state`, from its trampoline in serve.c.
extern "C" fn bind_vertex_elements_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let object = if state == 0 { None } else {
            let Some(object) = served.vertex_elements.get(state) else { return };
            Some(object)
        };
        context.bind_vertex_elements_state(object.as_deref().map(Shield::get));
    })
}

/// Mesa's `pipe_context.delete_vertex_elements_state`, from its trampoline in serve.c.
extern "C" fn delete_vertex_elements_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(object) = served.vertex_elements.take(state) else { return };
        context.delete_vertex_elements_state(object.into_inner());
    })
}

/// Mesa's `pipe_context.set_blend_color`, from its trampoline in serve.c.
extern "C" fn set_blend_color<G: Servable>(screen: usize, context: usize, state: FlatBlendColor) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let held = Held::<G>::new();
        let owned = state.owned(&held);
        context.set_blend_color(&owned);
    })
}

/// Mesa's `pipe_context.set_stencil_ref`, from its trampoline in serve.c.
extern "C" fn set_stencil_ref<G: Servable>(screen: usize, context: usize, state: FlatStencilRef) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let held = Held::<G>::new();
        let owned = state.owned(&held);
        context.set_stencil_ref(owned);
    })
}

/// Mesa's `pipe_context.set_clip_state`, from its trampoline in serve.c.
extern "C" fn set_clip_state<G: Servable>(screen: usize, context: usize, state: FlatClipState) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let held = Held::<G>::new();
        let owned = state.owned(&held);
        context.set_clip_state(&owned);
    })
}

/// Mesa's `pipe_context.set_polygon_stipple`, from its trampoline in serve.c.
extern "C" fn set_polygon_stipple<G: Servable>(screen: usize, context: usize, state: FlatPolyStipple) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let held = Held::<G>::new();
        let owned = state.owned(&held);
        context.set_polygon_stipple(&owned);
    })
}

/// Mesa's `pipe_context.set_scissor_states`, from its trampoline in serve.c.
extern "C" fn set_scissor_states<G: Servable>(screen: usize, context: usize, start_slot: u32, elements: *const FlatScissorState, count: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let held = Held::<G>::new();
        #[expect(unsafe_code, reason = "serve.c's wc_set_scissor_states passes its own array of the count's flat copies, written, live until this entry returns and written by nothing else meanwhile (a count of 0: the array is still its own)")]
        // SAFETY: the pointer and the count are those of serve.c's array of flat copies, live for this call.
        let elements = unsafe { core::slice::from_raw_parts(elements, count) };
        let owned: Vec<_> = elements.iter().map(|element| element.owned(&held)).collect();
        context.set_scissor_states(start_slot, &owned);
    })
}

/// Mesa's `pipe_context.set_viewport_states`, from its trampoline in serve.c.
extern "C" fn set_viewport_states<G: Servable>(screen: usize, context: usize, start_slot: u32, elements: *const FlatViewportState, count: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let held = Held::<G>::new();
        #[expect(unsafe_code, reason = "serve.c's wc_set_viewport_states passes its own array of the count's flat copies, written, live until this entry returns and written by nothing else meanwhile (a count of 0: the array is still its own)")]
        // SAFETY: the pointer and the count are those of serve.c's array of flat copies, live for this call.
        let elements = unsafe { core::slice::from_raw_parts(elements, count) };
        let Some(owned) = elements.iter().map(|element| element.owned(&held)).collect::<Option<Vec<_>>>() else { return };
        context.set_viewport_states(start_slot, &owned);
    })
}

/// Mesa's `pipe_context.set_sample_mask`, from its trampoline in serve.c.
extern "C" fn set_sample_mask<G: Servable>(screen: usize, context: usize, sample_mask: u32) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        context.set_sample_mask(sample_mask);
    })
}

/// Mesa's `pipe_context.set_patch_vertices`, from its trampoline in serve.c.
extern "C" fn set_patch_vertices<G: Servable>(screen: usize, context: usize, patch_vertices: u8) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        context.set_patch_vertices(patch_vertices);
    })
}

/// Mesa's `pipe_context.set_active_query_state`, from its trampoline in serve.c.
extern "C" fn set_active_query_state<G: Servable>(screen: usize, context: usize, enable: u8) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        context.set_active_query_state(enable != 0);
    })
}

/// Mesa's `pipe_context.texture_barrier`, from its trampoline in serve.c.
extern "C" fn texture_barrier<G: Servable>(screen: usize, context: usize, flags: u32) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        context.texture_barrier(flags);
    })
}

/// Mesa's `pipe_context.memory_barrier`, from its trampoline in serve.c.
extern "C" fn memory_barrier<G: Servable>(screen: usize, context: usize, flags: u32) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        context.memory_barrier(flags);
    })
}

/// Mesa's `pipe_context.get_timestamp`, from its trampoline in serve.c.
extern "C" fn get_timestamp<G: Servable>(screen: usize, context: usize) -> u64 {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        context.get_timestamp()
    })
}

/// Mesa's `pipe_context.get_device_reset_status`, from its trampoline in serve.c.
extern "C" fn get_device_reset_status<G: Servable>(screen: usize, context: usize) -> u32 {
    registry::guarded(values::ResetStatus::PIPE_UNKNOWN_CONTEXT_RESET.0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return values::ResetStatus::PIPE_UNKNOWN_CONTEXT_RESET.0 };
        let Some(context) = served.contexts.get(context) else { return values::ResetStatus::PIPE_UNKNOWN_CONTEXT_RESET.0 };
        let answer = context.get_device_reset_status();
        if [values::ResetStatus::PIPE_NO_RESET, values::ResetStatus::PIPE_GUILTY_CONTEXT_RESET, values::ResetStatus::PIPE_INNOCENT_CONTEXT_RESET].contains(&answer) { answer.0 } else { values::ResetStatus::PIPE_UNKNOWN_CONTEXT_RESET.0 }
    })
}

/// Mesa's `pipe_context.create_sampler_view`, from its trampoline in serve.c.
extern "C" fn create_sampler_view<G: Servable>(screen: usize, context: usize, read: usize, state: FlatSamplerViewTemplate) -> usize {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let Some(read) = served.resources.get(read) else { return 0 };
        let held = Held::<G>::new();
        let Some(owned) = state.owned(&held) else { return 0 };
        context.create_sampler_view(read.get(), &owned).map_or(0, |made| served.sampler_views.insert(Arc::new(made)))
    })
}

/// Mesa's `pipe_context.sampler_view_destroy`, from its trampoline in serve.c.
extern "C" fn sampler_view_destroy<G: Servable>(screen: usize, _context: usize, object: usize) -> u8 {
    let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
    u8::from(served.sampler_views.remove(object).is_some())
}

/// Mesa's `pipe_context.set_sampler_views`, from its trampoline in serve.c.
extern "C" fn set_sampler_views<G: Servable>(screen: usize, context: usize, shader: i32, start_slot: u32, unbind: u32, keys: *const usize, count: usize, given: u8) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Ok(listed) = u32::try_from(count) else { return };
        #[expect(unsafe_code, reason = "serve.c's wc_set_sampler_views passes its own array of the count's keys, written, live until this entry returns and written by nothing else meanwhile (a count of 0: the array is still its own)")]
        // SAFETY: the pointer and the count are those of serve.c's array of keys, live for this call.
        let keys = unsafe { core::slice::from_raw_parts(keys, count) };
        let mut objects = Vec::with_capacity(keys.len());
        for &key in keys {
            if key == 0 {
                objects.push(None);
            } else {
                let Some(object) = served.sampler_views.get(key) else { return };
                objects.push(Some(object));
            }
        }
        let lent: Vec<_> = objects.iter().map(|object| object.as_deref().map(Shield::get)).collect();
        let Some(given) = flag(given) else { return };
        context.set_sampler_views(values::MesaShaderStage(shader), start_slot, listed, unbind, given.then_some(lent.as_slice()));
    })
}

/// Mesa's `pipe_context.set_framebuffer_state`, from its trampoline in serve.c.
extern "C" fn set_framebuffer_state<G: Servable>(screen: usize, context: usize, state: FlatFramebufferState) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let mut keys = Keys::default();
        state.keys(&mut keys);
        let held = served.held(&keys);
        let Some(owned) = state.owned(&held) else { return };
        context.set_framebuffer_state(&owned);
    })
}

/// Mesa's `pipe_context.create_vs_state`, from its trampoline in serve.c.
extern "C" fn create_vs_state<G: Servable>(screen: usize, context: usize, program: *mut core::ffi::c_void, state: FlatShaderState) -> usize {
    registry::guarded(0, || {
        #[expect(unsafe_code, reason = "serve.c passes the nir_shader of the structure Mesa gave, of the stage MESA_SHADER_VERTEX (checked there), which the driver owns from then on (p_state.h:300): ours to give back, used by nothing else")]
        // SAFETY: serve.c's trampoline gives up the program it passes; no other code frees or uses it after.
        let Some(program) = (unsafe { wcontainers_mesa_compiler_direct::ReceivedVertex::taking(program) }) else { return 0 };
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let held = Held::<G>::new();
        let Some(owned) = state.owned(&held) else { return 0 };
        context.create_vs_state(program, &owned).map_or(0, |made| served.vertex_shaders.insert(made))
    })
}

/// Mesa's `pipe_context.bind_vs_state`, from its trampoline in serve.c.
extern "C" fn bind_vs_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let object = if state == 0 { None } else {
            let Some(object) = served.vertex_shaders.get(state) else { return };
            Some(object)
        };
        context.bind_vs_state(object.as_deref().map(Shield::get));
    })
}

/// Mesa's `pipe_context.delete_vs_state`, from its trampoline in serve.c.
extern "C" fn delete_vs_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(object) = served.vertex_shaders.take(state) else { return };
        context.delete_vs_state(object.into_inner());
    })
}

/// Mesa's `pipe_context.create_fs_state`, from its trampoline in serve.c.
extern "C" fn create_fs_state<G: Servable>(screen: usize, context: usize, program: *mut core::ffi::c_void, state: FlatShaderState) -> usize {
    registry::guarded(0, || {
        #[expect(unsafe_code, reason = "serve.c passes the nir_shader of the structure Mesa gave, of the stage MESA_SHADER_FRAGMENT (checked there), which the driver owns from then on (p_state.h:300): ours to give back, used by nothing else")]
        // SAFETY: serve.c's trampoline gives up the program it passes; no other code frees or uses it after.
        let Some(program) = (unsafe { wcontainers_mesa_compiler_direct::ReceivedFragment::taking(program) }) else { return 0 };
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let held = Held::<G>::new();
        let Some(owned) = state.owned(&held) else { return 0 };
        context.create_fs_state(program, &owned).map_or(0, |made| served.fragment_shaders.insert(made))
    })
}

/// Mesa's `pipe_context.bind_fs_state`, from its trampoline in serve.c.
extern "C" fn bind_fs_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let object = if state == 0 { None } else {
            let Some(object) = served.fragment_shaders.get(state) else { return };
            Some(object)
        };
        context.bind_fs_state(object.as_deref().map(Shield::get));
    })
}

/// Mesa's `pipe_context.delete_fs_state`, from its trampoline in serve.c.
extern "C" fn delete_fs_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(object) = served.fragment_shaders.take(state) else { return };
        context.delete_fs_state(object.into_inner());
    })
}

/// Mesa's `pipe_context.create_gs_state`, from its trampoline in serve.c.
extern "C" fn create_gs_state<G: Servable>(screen: usize, context: usize, program: *mut core::ffi::c_void, state: FlatShaderState) -> usize {
    registry::guarded(0, || {
        #[expect(unsafe_code, reason = "serve.c passes the nir_shader of the structure Mesa gave, of the stage MESA_SHADER_GEOMETRY (checked there), which the driver owns from then on (p_state.h:300): ours to give back, used by nothing else")]
        // SAFETY: serve.c's trampoline gives up the program it passes; no other code frees or uses it after.
        let Some(program) = (unsafe { wcontainers_mesa_compiler_direct::ReceivedGeometry::taking(program) }) else { return 0 };
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let held = Held::<G>::new();
        let Some(owned) = state.owned(&held) else { return 0 };
        context.create_gs_state(program, &owned).map_or(0, |made| served.geometry_shaders.insert(made))
    })
}

/// Mesa's `pipe_context.bind_gs_state`, from its trampoline in serve.c.
extern "C" fn bind_gs_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let object = if state == 0 { None } else {
            let Some(object) = served.geometry_shaders.get(state) else { return };
            Some(object)
        };
        context.bind_gs_state(object.as_deref().map(Shield::get));
    })
}

/// Mesa's `pipe_context.delete_gs_state`, from its trampoline in serve.c.
extern "C" fn delete_gs_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(object) = served.geometry_shaders.take(state) else { return };
        context.delete_gs_state(object.into_inner());
    })
}

/// Mesa's `pipe_context.create_tcs_state`, from its trampoline in serve.c.
extern "C" fn create_tcs_state<G: Servable>(screen: usize, context: usize, program: *mut core::ffi::c_void, state: FlatShaderState) -> usize {
    registry::guarded(0, || {
        #[expect(unsafe_code, reason = "serve.c passes the nir_shader of the structure Mesa gave, of the stage MESA_SHADER_TESS_CTRL (checked there), which the driver owns from then on (p_state.h:300): ours to give back, used by nothing else")]
        // SAFETY: serve.c's trampoline gives up the program it passes; no other code frees or uses it after.
        let Some(program) = (unsafe { wcontainers_mesa_compiler_direct::ReceivedTessControl::taking(program) }) else { return 0 };
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let held = Held::<G>::new();
        let Some(owned) = state.owned(&held) else { return 0 };
        context.create_tcs_state(program, &owned).map_or(0, |made| served.tess_control_shaders.insert(made))
    })
}

/// Mesa's `pipe_context.bind_tcs_state`, from its trampoline in serve.c.
extern "C" fn bind_tcs_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let object = if state == 0 { None } else {
            let Some(object) = served.tess_control_shaders.get(state) else { return };
            Some(object)
        };
        context.bind_tcs_state(object.as_deref().map(Shield::get));
    })
}

/// Mesa's `pipe_context.delete_tcs_state`, from its trampoline in serve.c.
extern "C" fn delete_tcs_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(object) = served.tess_control_shaders.take(state) else { return };
        context.delete_tcs_state(object.into_inner());
    })
}

/// Mesa's `pipe_context.create_tes_state`, from its trampoline in serve.c.
extern "C" fn create_tes_state<G: Servable>(screen: usize, context: usize, program: *mut core::ffi::c_void, state: FlatShaderState) -> usize {
    registry::guarded(0, || {
        #[expect(unsafe_code, reason = "serve.c passes the nir_shader of the structure Mesa gave, of the stage MESA_SHADER_TESS_EVAL (checked there), which the driver owns from then on (p_state.h:300): ours to give back, used by nothing else")]
        // SAFETY: serve.c's trampoline gives up the program it passes; no other code frees or uses it after.
        let Some(program) = (unsafe { wcontainers_mesa_compiler_direct::ReceivedTessEvaluation::taking(program) }) else { return 0 };
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let held = Held::<G>::new();
        let Some(owned) = state.owned(&held) else { return 0 };
        context.create_tes_state(program, &owned).map_or(0, |made| served.tess_evaluation_shaders.insert(made))
    })
}

/// Mesa's `pipe_context.bind_tes_state`, from its trampoline in serve.c.
extern "C" fn bind_tes_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let object = if state == 0 { None } else {
            let Some(object) = served.tess_evaluation_shaders.get(state) else { return };
            Some(object)
        };
        context.bind_tes_state(object.as_deref().map(Shield::get));
    })
}

/// Mesa's `pipe_context.delete_tes_state`, from its trampoline in serve.c.
extern "C" fn delete_tes_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(object) = served.tess_evaluation_shaders.take(state) else { return };
        context.delete_tes_state(object.into_inner());
    })
}

/// Mesa's `pipe_context.create_compute_state`, from its trampoline in serve.c.
extern "C" fn create_compute_state<G: Servable>(screen: usize, context: usize, program: *mut core::ffi::c_void, state: FlatComputeState) -> usize {
    registry::guarded(0, || {
        #[expect(unsafe_code, reason = "serve.c passes the nir_shader of the structure Mesa gave, of the stage MESA_SHADER_COMPUTE (checked there), which the driver owns from then on (p_state.h:300): ours to give back, used by nothing else")]
        // SAFETY: serve.c's trampoline gives up the program it passes; no other code frees or uses it after.
        let Some(program) = (unsafe { wcontainers_mesa_compiler_direct::ReceivedCompute::taking(program) }) else { return 0 };
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let held = Held::<G>::new();
        let owned = state.owned(&held);
        context.create_compute_state(program, &owned).map_or(0, |made| served.compute_shaders.insert(made))
    })
}

/// Mesa's `pipe_context.bind_compute_state`, from its trampoline in serve.c.
extern "C" fn bind_compute_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let object = if state == 0 { None } else {
            let Some(object) = served.compute_shaders.get(state) else { return };
            Some(object)
        };
        context.bind_compute_state(object.as_deref().map(Shield::get));
    })
}

/// Mesa's `pipe_context.delete_compute_state`, from its trampoline in serve.c.
extern "C" fn delete_compute_state<G: Servable>(screen: usize, context: usize, state: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(object) = served.compute_shaders.take(state) else { return };
        context.delete_compute_state(object.into_inner());
    })
}

/// Mesa's `pipe_context.create_stream_output_target`, from its trampoline in serve.c.
extern "C" fn create_stream_output_target<G: Servable>(screen: usize, context: usize, read: usize, buffer_offset: u32, buffer_size: u32) -> usize {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let Some(read) = served.resources.get(read) else { return 0 };
        context.create_stream_output_target(read.get(), buffer_offset, buffer_size).map_or(0, |made| served.stream_output_targets.insert(Arc::new(made)))
    })
}

/// Mesa's `pipe_context.stream_output_target_destroy`, from its trampoline in serve.c.
extern "C" fn stream_output_target_destroy<G: Servable>(screen: usize, _context: usize, object: usize) -> u8 {
    let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
    u8::from(served.stream_output_targets.remove(object).is_some())
}

/// Mesa's `pipe_context.set_stream_output_targets`, from its trampoline in serve.c.
extern "C" fn set_stream_output_targets<G: Servable>(screen: usize, context: usize, keys: *const usize, offsets: *const u32, count: usize, output_prim: u32) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        #[expect(unsafe_code, reason = "serve.c's wc_set_stream_output_targets passes its own array of the count's keys, written, live until this entry returns and written by nothing else meanwhile (a count of 0: the array is still its own)")]
        // SAFETY: the pointer and the count are those of serve.c's array of keys, live for this call.
        let keys = unsafe { core::slice::from_raw_parts(keys, count) };
        #[expect(unsafe_code, reason = "serve.c's wc_set_stream_output_targets passes its own array of the count's offsets, written, live until this entry returns and written by nothing else meanwhile (a count of 0: the array is still its own)")]
        // SAFETY: the pointer and the count are those of serve.c's array of offsets, live for this call.
        let offsets = unsafe { core::slice::from_raw_parts(offsets, count) };
        let mut objects = Vec::with_capacity(keys.len());
        for &key in keys {
            if key == 0 {
                objects.push(None);
            } else {
                let Some(object) = served.stream_output_targets.get(key) else { return };
                objects.push(Some(object));
            }
        }
        let lent: Vec<_> = objects.iter().map(|object| object.as_deref().map(Shield::get)).collect();
        context.set_stream_output_targets(&lent, offsets, values::MesaPrim(output_prim));
    })
}

/// Mesa's `pipe_context.draw_vbo`, from its trampoline in serve.c.
extern "C" fn draw_vbo<G: Servable>(screen: usize, context: usize, info: FlatDrawInfo, drawid_offset: u32, indirect_given: u8, indirect: FlatDrawIndirectInfo, draws: *const FlatDrawStartCountBias, num_draws: usize, indices: *const u8, index_bytes: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        #[expect(unsafe_code, reason = "serve.c's wc_draw_vbo passes its own allocation of num_draws flat draws (never none: a draw of no draws is refused there), each written, freed only after this entry returns and written by nothing else meanwhile")]
        // SAFETY: the pointer and the count are those of serve.c's allocation of flat draws, live for this call.
        let draws = unsafe { core::slice::from_raw_parts(draws, num_draws) };
        #[expect(unsafe_code, reason = "serve.c's wc_draw_vbo passes its own copy of the user indices, index_bytes of them, written, freed only after this entry returns and written by nothing else meanwhile; none (and 0) where the draw has no user indices")]
        // SAFETY: the pointer and the length are those of serve.c's copy of the indices, live for this call; none is not read.
        let indices: &[u8] = if index_bytes == 0 { &[] } else { unsafe { core::slice::from_raw_parts(indices, index_bytes) } };
        let Some(given) = flag(indirect_given) else { return };
        let mut keys = Keys { index_bytes, ..Keys::default() };
        info.keys(&mut keys);
        indirect.keys(&mut keys);
        let mut held = served.held(&keys);
        held.index_bytes = index_bytes;
        // (The one range of client memory a draw names is its indices, from index 0: lent from serve.c's copy.)
        for &range in &keys.memory {
            held.memory.push((range, indices.to_vec()));
        }
        let Some(owned) = info.owned(&held) else { return };
        let indirect = if given {
            let Some(owned) = indirect.owned(&held) else { return };
            Some(owned)
        } else {
            None
        };
        let draws: Vec<_> = draws.iter().map(|draw| draw.owned(&held)).collect();
        context.draw_vbo(&owned, drawid_offset, indirect.as_ref(), &draws);
    })
}

/// Mesa's `pipe_context.blit`, from its trampoline in serve.c.
extern "C" fn blit<G: Servable>(screen: usize, context: usize, state: FlatBlitInfo) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let mut keys = Keys::default();
        state.keys(&mut keys);
        let held = served.held(&keys);
        let Some(owned) = state.owned(&held) else { return };
        context.blit(&owned);
    })
}

/// Mesa's `pipe_context.resource_copy_region`, from its trampoline in serve.c.
extern "C" fn resource_copy_region<G: Servable>(screen: usize, context: usize, dst: usize, dst_level: u32, dstx: u32, dsty: u32, dstz: u32, src: usize, src_level: u32, src_box: FlatPipeBox) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(dst) = served.resources.get(dst) else { return };
        let Some(src) = served.resources.get(src) else { return };
        let held = Held::<G>::new();
        let src_box = src_box.owned(&held);
        context.resource_copy_region(dst.get(), dst_level, dstx, dsty, dstz, src.get(), src_level, &src_box);
    })
}

/// Mesa's `pipe_context.flush_resource`, from its trampoline in serve.c.
extern "C" fn flush_resource<G: Servable>(screen: usize, context: usize, resource: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(resource) = served.resources.get(resource) else { return };
        context.flush_resource(resource.get());
    })
}

/// Mesa's `pipe_context.buffer_subdata`, from its trampoline in serve.c.
extern "C" fn buffer_subdata<G: Servable>(screen: usize, context: usize, resource: usize, usage: u32, offset: u32, data: *const u8, size: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(resource) = served.resources.get(resource) else { return };
        #[expect(unsafe_code, reason = "serve.c's wc_buffer_subdata passes its own copy of the client's data, size of them, written, freed only after this entry returns and written by nothing else meanwhile; none (and 0) where Mesa gave none")]
        // SAFETY: the pointer and the length are those of serve.c's copy, live for this call; none is not read.
        let data: &[u8] = if size == 0 { &[] } else { unsafe { core::slice::from_raw_parts(data, size) } };
        context.buffer_subdata(resource.get(), values::MapFlags(usage), offset, data);
    })
}

/// Mesa's `pipe_context.create_query`, from its trampoline in serve.c.
extern "C" fn create_query<G: Servable>(screen: usize, context: usize, query_type: u32, index: u32) -> usize {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let query_type = values::QueryType(query_type);
        let made = if [values::QueryType::PIPE_QUERY_TIMESTAMP, values::QueryType::PIPE_QUERY_GPU_FINISHED].contains(&query_type) {
            context.create_query_end_only_query(query_type, index).map(HeldQuery::EndOnly)
        } else {
            context.create_query(query_type, index).map(HeldQuery::Query)
        };
        made.map_or(0, |made| served.queries.insert(made))
    })
}

/// Mesa's `pipe_context.destroy_query`, from its trampoline in serve.c.
extern "C" fn destroy_query<G: Servable>(screen: usize, context: usize, query: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(held) = served.queries.take(query) else { return };
        match held.into_inner() {
            HeldQuery::Query(taken) => context.destroy_query(taken),
            HeldQuery::Active(taken) => context.destroy_query_active_query(taken),
            HeldQuery::EndOnly(taken) => context.destroy_query_end_only_query(taken),
        }
    })
}

/// Mesa's `pipe_context.begin_query`, from its trampoline in serve.c.
extern "C" fn begin_query<G: Servable>(screen: usize, context: usize, query: usize) -> u8 {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let Some(held) = served.queries.take(query) else { return 0 };
        let (kept, begun) = match held.into_inner() {
            HeldQuery::Query(taken) => match context.begin_query(taken) {
                Ok(active) => (HeldQuery::Active(active), 1),
                Err(handed_back) => (HeldQuery::Query(handed_back), 0),
            },
            other => (other, 0),
        };
        served.queries.put(query, kept);
        begun
    })
}

/// Mesa's `pipe_context.end_query`, from its trampoline in serve.c.
extern "C" fn end_query<G: Servable>(screen: usize, context: usize, query: usize) -> u8 {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let Some(held) = served.queries.take(query) else { return 0 };
        let (kept, ended) = match held.into_inner() {
            HeldQuery::Active(taken) => match context.end_query(taken) {
                Ok(ended) => (HeldQuery::Query(ended), 1),
                Err(handed_back) => (HeldQuery::Active(handed_back), 0),
            },
            HeldQuery::EndOnly(only) => {
                let ended = u8::from(context.end_query_end_only_query(&only));
                (HeldQuery::EndOnly(only), ended)
            }
            other => (other, 0),
        };
        served.queries.put(query, kept);
        ended
    })
}

/// Mesa's `pipe_context.get_query_result`, from its trampoline in serve.c.
extern "C" fn get_query_result<G: Servable>(screen: usize, context: usize, query: usize, wait: u8, result: *mut u8, length: usize) -> u8 {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let Some(held) = served.queries.get(query) else { return 0 };
        let Some(wait) = flag(wait) else { return 0 };
        let mut answer = vec![0_u8; length];
        let ready = match held.get() {
            HeldQuery::Query(read) => context.get_query_result(read, wait, &mut answer),
            HeldQuery::EndOnly(read) => context.get_query_result_end_only_query(read, wait, &mut answer),
            HeldQuery::Active(_) => false,
        };
        if !ready {
            return 0;
        }
        #[expect(unsafe_code, reason = "serve.c's wc_get_query_result passes its own union pipe_query_result and its size, live until this entry returns and written by nothing else meanwhile: the answer, of that length, is copied into it whole")]
        // SAFETY: the pointer and the length are those of serve.c's union, live for this call; the answer has that length.
        unsafe { core::ptr::copy_nonoverlapping(answer.as_ptr(), result, length) };
        1
    })
}

/// Mesa's `pipe_context.render_condition`, from its trampoline in serve.c.
extern "C" fn render_condition<G: Servable>(screen: usize, context: usize, query: usize, condition: u8, mode: u32) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(condition) = flag(condition) else { return };
        let mode = values::RenderCondFlag(mode);
        if query == 0 {
            context.render_condition(None, condition, mode);
            return;
        }
        let Some(held) = served.queries.get(query) else { return };
        match held.get() {
            HeldQuery::Query(read) => context.render_condition(Some(read), condition, mode),
            HeldQuery::EndOnly(read) => context.render_condition_end_only_query(read, condition, mode),
            HeldQuery::Active(_) => {}
        }
    })
}

/// Mesa's `pipe_context.flush`, from its trampoline in serve.c.
extern "C" fn flush<G: Servable>(screen: usize, context: usize, wanted: u8, flags: u32) -> usize {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let Some(wanted) = flag(wanted) else { return 0 };
        let made = context.flush(values::FlushFlags(flags));
        match made {
            Some(fence) if wanted => served.fences.insert(Arc::new(fence)),
            _ => 0,
        }
    })
}

/// Mesa's `pipe_screen.fence_reference`, from its trampoline in serve.c.
extern "C" fn fence_reference<G: Servable>(screen: usize, _context: usize, fence: usize) {
    let Some(served) = registry::screen::<Served<G>>(screen) else { return };
    let _ = served.fences.remove(fence);
}

/// Mesa's `pipe_screen.fence_finish`, from its trampoline in serve.c.
extern "C" fn fence_finish<G: Servable>(screen: usize, context: usize, fence: usize, timeout: u64) -> u8 {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let context = if context == 0 {
            None
        } else {
            let Some(context) = served.contexts.get(context) else { return 0 };
            Some(context)
        };
        let Some(fence) = served.fences.get(fence) else { return 0 };
        u8::from(served.screen.fence_finish(context.as_deref().map(Shield::get), fence.get(), timeout))
    })
}

/// Mesa's `pipe_screen.flush_frontbuffer`, from its trampoline in serve.c.
extern "C" fn flush_frontbuffer<G: Servable>(screen: usize, _context: usize, ctx: usize, resource: usize, level: u32, layer: u32, winsys_drawable_handle: u64, subbox: *const FlatPipeBox, nboxes: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let ctx = if ctx == 0 {
            None
        } else {
            let Some(ctx) = served.contexts.get(ctx) else { return };
            Some(ctx)
        };
        let Some(resource) = served.resources.get(resource) else { return };
        #[expect(unsafe_code, reason = "serve.c's wc_flush_frontbuffer passes its own allocation of nboxes flat copies of subbox, each written, freed only after this entry returns and written by nothing else meanwhile; none (and 0) where Mesa gave none")]
        // SAFETY: the pointer and the count are those of serve.c's allocation of flat copies, live for this call; none is not read.
        let subbox = if nboxes == 0 { &[][..] } else { unsafe { core::slice::from_raw_parts(subbox, nboxes) } };
        let held = Held::<G>::new();
        let subbox: Vec<_> = subbox.iter().map(|element| element.owned(&held)).collect();
        served.screen.flush_frontbuffer(ctx.as_deref().map(Shield::get), resource.get(), level, layer, winsys_drawable_handle, &subbox);
    })
}

/// Mesa's `pipe_context.texture_subdata`, from its trampoline in serve.c.
extern "C" fn texture_subdata<G: Servable>(screen: usize, context: usize, resource: usize, level: u32, usage: u32, area: FlatPipeBox, data: *const u8, data_length: usize, stride: u32, layer_stride: u64) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(resource) = served.resources.get(resource) else { return };
        #[expect(unsafe_code, reason = "serve.c's wc_texture_subdata passes its own copy of the client's data, data_length of them (the reach of the box), written, freed only after this entry returns and written by nothing else meanwhile; none (and 0) where the box reads none")]
        // SAFETY: the pointer and the length are those of serve.c's copy, live for this call; none is not read.
        let data: &[u8] = if data_length == 0 { &[] } else { unsafe { core::slice::from_raw_parts(data, data_length) } };
        let held = Held::<G>::new();
        let area = area.owned(&held);
        context.texture_subdata(resource.get(), level, values::MapFlags(usage), &area, data, stride, layer_stride);
    })
}

/// Mesa's `pipe_context.generate_mipmap`, from its trampoline in serve.c.
extern "C" fn generate_mipmap<G: Servable>(screen: usize, context: usize, resource: usize, format: u32, base_level: u32, last_level: u32, first_layer: u32, last_layer: u32) -> u8 {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let Some(resource) = served.resources.get(resource) else { return 0 };
        u8::from(context.generate_mipmap(resource.get(), values::Format(format), base_level, last_level, first_layer, last_layer)) + 1
    })
}

/// Mesa's `pipe_context.clear`, from its trampoline in serve.c.
extern "C" fn clear<G: Servable>(screen: usize, context: usize, buffers: u32, color_clear_mask: u32, stencil_clear_mask: u8, scissor_state_given: u8, scissor_state: FlatScissorState, color0: u32, color1: u32, color2: u32, color3: u32, depth: f64, stencil: u32) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let held = Held::<G>::new();
        let Some(scissor_state_given) = flag(scissor_state_given) else { return };
        let scissor_state = if scissor_state_given {
            let scissor_state = scissor_state.owned(&held);
            Some(scissor_state)
        } else {
            None
        };
        context.clear(buffers, color_clear_mask, stencil_clear_mask, scissor_state.as_ref(), &[color0, color1, color2, color3], depth, stencil);
    })
}

/// Mesa's `pipe_context.clear_render_target`, from its trampoline in serve.c.
extern "C" fn clear_render_target<G: Servable>(screen: usize, context: usize, dst: FlatSurface, color0: u32, color1: u32, color2: u32, color3: u32, dstx: u32, dsty: u32, width: u32, height: u32, render_condition_enabled: u8) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let mut keys = Keys::default();
        dst.keys(&mut keys);
        let held = served.held(&keys);
        let Some(dst) = dst.owned(&held) else { return };
        let Some(render_condition_enabled) = flag(render_condition_enabled) else { return };
        context.clear_render_target(&dst, &[color0, color1, color2, color3], dstx, dsty, width, height, render_condition_enabled);
    })
}

/// Mesa's `pipe_context.clear_depth_stencil`, from its trampoline in serve.c.
extern "C" fn clear_depth_stencil<G: Servable>(screen: usize, context: usize, dst: FlatSurface, clear_flags: u32, depth: f64, stencil: u32, dstx: u32, dsty: u32, width: u32, height: u32, render_condition_enabled: u8) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let mut keys = Keys::default();
        dst.keys(&mut keys);
        let held = served.held(&keys);
        let Some(dst) = dst.owned(&held) else { return };
        let Some(render_condition_enabled) = flag(render_condition_enabled) else { return };
        context.clear_depth_stencil(&dst, clear_flags, depth, stencil, dstx, dsty, width, height, render_condition_enabled);
    })
}

/// Mesa's `pipe_context.launch_grid`, from its trampoline in serve.c.
extern "C" fn launch_grid<G: Servable>(screen: usize, context: usize, info: FlatGridInfo) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let mut keys = Keys::default();
        info.keys(&mut keys);
        let held = served.held(&keys);
        let Some(info) = info.owned(&held) else { return };
        context.launch_grid(&info);
    })
}

/// Mesa's `pipe_context.set_vertex_buffers`, from its trampoline in serve.c.
extern "C" fn set_vertex_buffers<G: Servable>(screen: usize, context: usize, buffers: *const FlatVertexBuffer, count: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        #[expect(unsafe_code, reason = "serve.c's wc_set_vertex_buffers passes its own allocation of count flat copies of buffers, each written, freed only after this entry returns and written by nothing else meanwhile; none (and 0) where Mesa gave none")]
        // SAFETY: the pointer and the count are those of serve.c's allocation of flat copies, live for this call; none is not read.
        let buffers = if count == 0 { &[][..] } else { unsafe { core::slice::from_raw_parts(buffers, count) } };
        let mut keys = Keys::default();
        buffers.iter().for_each(|element| element.keys(&mut keys));
        let held = served.held(&keys);
        let Some(buffers) = buffers.iter().map(|element| element.owned(&held)).collect::<Option<Vec<_>>>() else { return };
        context.set_vertex_buffers(&buffers);
    })
}

/// Mesa's `pipe_context.set_shader_buffers`, from its trampoline in serve.c.
extern "C" fn set_shader_buffers<G: Servable>(screen: usize, context: usize, shader: i32, start_slot: u32, count: u32, buffers_given: u8, buffers: *const FlatShaderBuffer, writable_bitmask: u32) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(buffers_given) = flag(buffers_given) else { return };
        let Ok(buffers_count) = usize::try_from(count) else { return };
        #[expect(unsafe_code, reason = "serve.c's wc_set_shader_buffers passes its own allocation of count flat copies of buffers where Mesa gave them, each written, freed only after this entry returns and written by nothing else meanwhile; none where Mesa gave none or the count is 0, which is not read")]
        // SAFETY: the pointer and the count are those of serve.c's allocation of flat copies, live for this call; none is not read.
        let buffers = if !buffers_given || buffers_count == 0 { &[][..] } else { unsafe { core::slice::from_raw_parts(buffers, buffers_count) } };
        let mut keys = Keys::default();
        buffers.iter().for_each(|element| element.keys(&mut keys));
        let held = served.held(&keys);
        let Some(buffers) = buffers.iter().map(|element| element.owned(&held)).collect::<Option<Vec<_>>>() else { return };
        context.set_shader_buffers(values::MesaShaderStage(shader), start_slot, count, buffers_given.then_some(&buffers[..]), writable_bitmask);
    })
}

/// Mesa's `pipe_context.set_shader_images`, from its trampoline in serve.c.
extern "C" fn set_shader_images<G: Servable>(screen: usize, context: usize, shader: i32, start_slot: u32, count: u32, unbind_num_trailing_slots: u32, images_given: u8, images: *const FlatImageView) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(images_given) = flag(images_given) else { return };
        let Ok(images_count) = usize::try_from(count) else { return };
        #[expect(unsafe_code, reason = "serve.c's wc_set_shader_images passes its own allocation of count flat copies of images where Mesa gave them, each written, freed only after this entry returns and written by nothing else meanwhile; none where Mesa gave none or the count is 0, which is not read")]
        // SAFETY: the pointer and the count are those of serve.c's allocation of flat copies, live for this call; none is not read.
        let images = if !images_given || images_count == 0 { &[][..] } else { unsafe { core::slice::from_raw_parts(images, images_count) } };
        let mut keys = Keys::default();
        images.iter().for_each(|element| element.keys(&mut keys));
        let held = served.held(&keys);
        let Some(images) = images.iter().map(|element| element.owned(&held)).collect::<Option<Vec<_>>>() else { return };
        context.set_shader_images(values::MesaShaderStage(shader), start_slot, count, unbind_num_trailing_slots, images_given.then_some(&images[..]));
    })
}

/// Mesa's `pipe_context.set_constant_buffer`, from its trampoline in serve.c.
extern "C" fn set_constant_buffer<G: Servable>(screen: usize, context: usize, shader: i32, index: u32, buf_given: u8, buf: FlatConstantBuffer, buf_user_buffer: *const u8, buf_user_buffer_length: usize) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        #[expect(unsafe_code, reason = "serve.c's wc_set_constant_buffer passes its own copy of the client memory buf's user_buffer names, buf_user_buffer_length bytes from its start, written, freed only after this entry returns and written by nothing else meanwhile; none (and 0) where it names none or none of it")]
        // SAFETY: the pointer and the length are those of serve.c's copy, live for this call; none is not read.
        let buf_user_buffer_copy: &[u8] = if buf_user_buffer_length == 0 { &[] } else { unsafe { core::slice::from_raw_parts(buf_user_buffer, buf_user_buffer_length) } };
        let mut keys = Keys::default();
        buf.keys(&mut keys);
        let mut held = served.held(&keys);
        for &range in &keys.memory {
            if range.2 == buf_user_buffer_length {
                held.memory.push((range, buf_user_buffer_copy.to_vec()));
            }
        }
        let Some(buf_given) = flag(buf_given) else { return };
        let buf = if buf_given {
            let Some(buf) = buf.owned(&held) else { return };
            Some(buf)
        } else {
            None
        };
        context.set_constant_buffer(values::MesaShaderStage(shader), index, buf.as_ref());
    })
}

/// Mesa's `pipe_context.buffer_map`, from its trampoline in serve.c.
extern "C" fn buffer_map<G: Servable>(screen: usize, context: usize, resource: usize, level: u32, usage: u32, mapped_box: FlatPipeBox) -> Lent {
    registry::guarded(Lent::NONE, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return Lent::NONE };
        let Some(context) = served.contexts.get(context) else { return Lent::NONE };
        let Some(resource) = served.resources.get(resource) else { return Lent::NONE };
        let mapped_box = mapped_box.owned(&Held::<G>::new());
        let Some(mapped) = context.buffer_map(resource.get(), level, values::MapFlags(usage), &mapped_box) else { return Lent::NONE };
        let lent = Lent { key: 0, length: mapped.bytes.len(), stride: mapped.stride, layer_stride: mapped.layer_stride };
        let key = served.mappings.insert(HeldMapping { mapping: mapped.mapping, bytes: Some(mapped.bytes), length: lent.length, helper: false });
        Lent { key, ..lent }
    })
}

/// Mesa's `pipe_context.buffer_unmap`, from its trampoline in serve.c.
extern "C" fn buffer_unmap<G: Servable>(screen: usize, context: usize, mapping: usize, written: *const u8, length: usize) -> u8 {
    let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
    let Some(context) = served.contexts.get(context) else { return 0 };
    let Some(held) = served.mappings.take(mapping) else { return 0 };
    let held = held.into_inner();
    if length != held.length {
        served.mappings.put(mapping, held);
        return 0;
    }
    #[expect(unsafe_code, reason = "serve.c's wc_buffer_unmap passes its own copy of the lent bytes, `length` of them, written, live until this entry returns and written by nothing else meanwhile")]
    // SAFETY: the pointer and the length are those of serve.c's own copy, live for this call.
    let written = unsafe { core::slice::from_raw_parts(written, length) };
    registry::guarded((), || {
        if held.helper {
            context.helper_transfer_unmap(held.mapping, written);
        } else {
            context.buffer_unmap(held.mapping, written);
        }
    });
    1
}

/// Mesa's `u_transfer_vtbl.transfer_map`, from its trampoline in serve.c.
extern "C" fn transfer_map<G: Servable>(screen: usize, context: usize, resource: usize, level: u32, usage: u32, mapped_box: FlatPipeBox) -> Lent {
    registry::guarded(Lent::NONE, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return Lent::NONE };
        let Some(context) = served.contexts.get(context) else { return Lent::NONE };
        let Some(resource) = served.resources.get(resource) else { return Lent::NONE };
        let mapped_box = mapped_box.owned(&Held::<G>::new());
        let Some(mapped) = context.helper_transfer_map(resource.get(), level, values::MapFlags(usage), &mapped_box) else { return Lent::NONE };
        let lent = Lent { key: 0, length: mapped.bytes.len(), stride: mapped.stride, layer_stride: mapped.layer_stride };
        let key = served.mappings.insert(HeldMapping { mapping: mapped.mapping, bytes: Some(mapped.bytes), length: lent.length, helper: true });
        Lent { key, ..lent }
    })
}

/// Mesa's `u_transfer_vtbl.transfer_unmap`, from its trampoline in serve.c.
extern "C" fn transfer_unmap<G: Servable>(screen: usize, context: usize, mapping: usize, written: *const u8, length: usize) -> u8 {
    let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
    let Some(context) = served.contexts.get(context) else { return 0 };
    let Some(held) = served.mappings.take(mapping) else { return 0 };
    let held = held.into_inner();
    if length != held.length {
        served.mappings.put(mapping, held);
        return 0;
    }
    #[expect(unsafe_code, reason = "serve.c's wc_transfer_unmap passes its own copy of the lent bytes, `length` of them, written, live until this entry returns and written by nothing else meanwhile")]
    // SAFETY: the pointer and the length are those of serve.c's own copy, live for this call.
    let written = unsafe { core::slice::from_raw_parts(written, length) };
    registry::guarded((), || {
        if held.helper {
            context.helper_transfer_unmap(held.mapping, written);
        } else {
            context.buffer_unmap(held.mapping, written);
        }
    });
    1
}

/// Mesa's `u_transfer_vtbl.transfer_flush_region`, from its trampoline in serve.c.
extern "C" fn transfer_flush_region<G: Servable>(screen: usize, context: usize, mapping: usize, written: *const u8, length: usize, region: FlatPipeBox) {
    registry::guarded((), || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return };
        let Some(context) = served.contexts.get(context) else { return };
        let Some(held) = served.mappings.get(mapping).filter(|held| held.length == length) else { return };
        #[expect(unsafe_code, reason = "serve.c's wc_transfer_flush_region passes its own copy of the lent bytes, `length` of them, written, live until this entry returns and written by nothing else meanwhile")]
        // SAFETY: the pointer and the length are those of serve.c's own copy, live for this call.
        let written = unsafe { core::slice::from_raw_parts(written, length) };
        let region = region.owned(&Held::<G>::new());
        context.helper_transfer_flush_region(&held.mapping, written, &region);
    })
}

/// A query Mesa holds, by one key for its life, as the implementation's kind of it now.
///
/// Made, or ended (`Query`); between its begin and its end (`Active`); a timestamp or a finished query, only ended
/// (`EndOnly`, queryobj.c:269 to 277).
pub enum HeldQuery<G: Gallium> {
    /// Made or ended: begun, read, a render condition, destroyed.
    Query(G::Query),
    /// Begun: ended or destroyed.
    Active(G::ActiveQuery),
    /// Only ended: ended, read, a render condition, destroyed.
    EndOnly(G::EndOnlyQuery),
}

/// Mesa's `pipe_screen.shader_caps[stage]`, asked once by serve.c while it makes the screen: zero (Mesa sets no default)
/// as the implementation changes it; zero where the implementation panics.
extern "C" fn shader_caps<G: Servable>(screen: usize, _context: usize, stage: i32) -> FlatShaderCaps {
    registry::guarded(FlatShaderCaps::of(&wcontainers_gallium::ShaderCaps::default()), || {
        let mut caps = wcontainers_gallium::ShaderCaps::default();
        if let Some(served) = registry::screen::<Served<G>>(screen) {
            served.screen.shader_caps(values::MesaShaderStage(stage), &mut caps);
        }
        FlatShaderCaps::of(&caps)
    })
}

/// Mesa's `pipe_screen.caps`, asked once by serve.c after the stages': Mesa's defaults (u_init_pipe_screen_caps's), with
/// the two it computes from the stages' capabilities (the fragment stage's first constant buffer's size; the
/// geometry stage's indirect addressing and storage buffers, for selection by a hardware geometry program), as the
/// implementation changes them; those defaults where it panics. Mesa's MESA_HW_ACCEL_SELECT is not read: selection is
/// as Mesa's default.
extern "C" fn caps<G: Servable>(screen: usize, _context: usize, constant_buffer0_size: u32, hardware_select: u8) -> FlatCaps {
    let defaults = || wcontainers_gallium::Caps { max_constant_buffer_size: constant_buffer0_size, hardware_gl_select: hardware_select != 0, ..wcontainers_gallium::Caps::default() };
    registry::guarded(FlatCaps::of(&defaults()), || {
        let mut caps = defaults();
        if let Some(served) = registry::screen::<Served<G>>(screen) {
            served.screen.caps(&mut caps);
        }
        FlatCaps::of(&caps)
    })
}

/// Mesa's `pipe_screen.compute_caps`, asked once by serve.c.
///
/// Zero (Mesa sets no default) as the implementation changes it; zero where the implementation panics.
extern "C" fn compute_caps<G: Servable>(screen: usize, _context: usize) -> FlatComputeCaps {
    registry::guarded(FlatComputeCaps::of(&wcontainers_gallium::ComputeCaps::default()), || {
        let mut caps = wcontainers_gallium::ComputeCaps::default();
        if let Some(served) = registry::screen::<Served<G>>(screen) {
            served.screen.compute_caps(&mut caps);
        }
        FlatComputeCaps::of(&caps)
    })
}

/// What a map's entry answers C: the key of the glue's mapping (0 for none), how many bytes it lends and the strides, as
/// serve.c's `struct wc_lent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lent {
    /// The mapping's key; 0 for none.
    pub key: usize,
    /// How many bytes are lent.
    pub length: usize,
    /// Bytes from one row to the next.
    pub stride: u32,
    /// Bytes from one layer to the next.
    pub layer_stride: u64,
}

impl Lent {
    /// No mapping.
    pub const NONE: Lent = Lent { key: 0, length: 0, stride: 0, layer_stride: 0 };
}

/// A mapping Mesa holds, by key: the implementation's mapping, its bytes until C has copied them, their length, and
/// whether the transfer helper's map made it (it goes back by the unmap of the map that made it).
pub struct HeldMapping<G: Gallium> {
    /// The implementation's mapping.
    pub mapping: G::Mapping,
    /// The implementation's bytes, until C has them.
    pub bytes: Option<Vec<u8>>,
    /// How many bytes are lent.
    pub length: usize,
    /// Whether the transfer helper's `transfer_map` made it (else `buffer_map`).
    pub helper: bool,
}

/// A mapping's bytes copied into those C lends Mesa (`bytes`, `length` of them), once; or, where C gives none (it could
/// not allocate), the mapping given back at once by the unmap of the map that made it, with its bytes unchanged. 1 where
/// the bytes were copied; 0 where they were not, or the key is not held, or the bytes were copied before.
extern "C" fn mapped_bytes<G: Servable>(screen: usize, context: usize, mapping: usize, bytes: *mut u8, length: usize) -> u8 {
    registry::guarded(0, || {
        let Some(served) = registry::screen::<Served<G>>(screen) else { return 0 };
        let Some(context) = served.contexts.get(context) else { return 0 };
        let Some(held) = served.mappings.take(mapping) else { return 0 };
        let mut held = held.into_inner();
        let Some(given) = held.bytes.take() else {
            served.mappings.put(mapping, held);
            return 0;
        };
        if bytes.is_null() || length != given.len() {
            if held.helper {
                context.helper_transfer_unmap(held.mapping, &given);
            } else {
                context.buffer_unmap(held.mapping, &given);
            }
            return 0;
        }
        #[expect(unsafe_code, reason = "serve.c's wc_lend passes its own allocation of `length` bytes, not yet lent to Mesa, written by nothing else until this entry returns")]
        // SAFETY: the pointer and the length are those of serve.c's allocation, live for this call; `given` has that length.
        unsafe {
            core::ptr::copy_nonoverlapping(given.as_ptr(), bytes, length);
        }
        served.mappings.put(mapping, held);
        1
    })
}


#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use wcontainers_gallium_recording::{Drops, Recording, RecordingContext};

    use super::{Served, caps, compute_caps, context_create, context_destroy, create_sampler_view, get_device_reset_status, get_device_vendor, get_name, get_timestamp, get_vendor, is_format_supported, resource_create, resource_destroy, sampler_view_destroy, screen_destroy, set_framebuffer_state, set_sampler_views, shader_caps};
    use crate::flat::{FlatCaps, FlatComputeCaps, FlatFramebufferState, FlatReference, FlatSamplerViewTemplate, FlatSamplerViewU, FlatSamplerViewUBuf, FlatSamplerViewUTex, FlatShaderCaps, FlatSurface, FlatTex2dFromBuf};
    use crate::held::{Keys, ObjectKind};
    use crate::registry;

    /// A key no call handed out.
    const NEVER_HANDED_OUT: usize = usize::MAX;

    /// The bytes C keeps of a name.
    ///
    /// All of a short one (a zero byte in it too), at most BYTES of a long one; zero after them.
    #[test]
    fn bytes_kept_within_their_room() {
        let mut short = [0; super::BYTES];
        short[..6].copy_from_slice(b"na\0me!");
        assert_eq!(super::Bytes::of(b"na\0me!").bytes, short);
        assert_eq!(super::Bytes::of(&[b'x'; super::BYTES + 1]).bytes, [b'x'; super::BYTES]);
        assert_eq!(super::Bytes::of(&[]).bytes, [0; super::BYTES]);
    }

    /// A destroy of a key not held answers 0 (nothing live; C frees nothing) and reaches no implementation.
    ///
    /// A context's on a screen being served, a screen's; the screen's own destroy then answers 1 and reaches its
    /// implementation once.
    #[test]
    fn a_destroy_of_a_key_not_held_answers_nothing_live() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        assert_eq!(context_destroy::<Recording>(key, NEVER_HANDED_OUT), 0, "a context's destroy of a key not held");
        assert_eq!(screen_destroy::<Recording>(NEVER_HANDED_OUT, 0), 0, "a screen's destroy of a key not held");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert_eq!(log.calls(), ["destroy"], "the implementation received the screen's destroy alone");
        assert_eq!(log.alive(), 0, "the screen died with its destroy");
    }

    /// An implementation whose every capability call panics leaves Mesa's defaults.
    ///
    /// Each stage's and the compute capabilities zero (Mesa sets none), the screen's the trait's defaults
    /// (u_init_pipe_screen_caps's, which `caps_are_mesas_defaults` holds them to) with the two Mesa computes from
    /// the stages' as serve.c passed them.
    #[test]
    fn capabilities_of_a_panicking_implementation_are_mesas_defaults() {
        let recording = Recording::panicking(0, usize::MAX, Drops::Quiet);
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let zero_stage = FlatShaderCaps::of(&wcontainers_gallium::ShaderCaps::default());
        assert_eq!(format!("{:?}", shader_caps::<Recording>(key, 0, 1)), format!("{zero_stage:?}"), "a stage's capabilities");
        let defaults = FlatCaps::of(&wcontainers_gallium::Caps { max_constant_buffer_size: 4096, hardware_gl_select: true, ..wcontainers_gallium::Caps::default() });
        assert_eq!(format!("{:?}", caps::<Recording>(key, 0, 4096, 1)), format!("{defaults:?}"), "the screen's capabilities");
        let zero_compute = FlatComputeCaps::of(&wcontainers_gallium::ComputeCaps::default());
        assert_eq!(format!("{:?}", compute_caps::<Recording>(key, 0)), format!("{zero_compute:?}"), "the compute capabilities");
        assert_eq!(log.calls().len(), 3, "each capability call reached the implementation");
        assert_eq!(log.panicked_calls(), 3, "each capability call panicked");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// A reader given a key not held answers its failure and reaches no implementation.
    ///
    /// The names of a screen not served are empty, a format of one unsupported; a context not held has timestamp 0 and a
    /// reset of unknown cause.
    #[test]
    fn readers_of_keys_not_held_answer_their_failures() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        for (which, named) in [get_name::<Recording>, get_vendor::<Recording>, get_device_vendor::<Recording>].into_iter().enumerate() {
            assert_eq!(named(NEVER_HANDED_OUT, 0).bytes, [0; super::BYTES], "name {which} of a screen not served");
        }
        assert_eq!(is_format_supported::<Recording>(NEVER_HANDED_OUT, 0, 1, 2, 3, 4, 5), 0, "a format of a screen not served");
        assert_eq!(get_timestamp::<Recording>(key, NEVER_HANDED_OUT), 0, "the timestamp of a context not held");
        assert_eq!(get_device_reset_status::<Recording>(key, NEVER_HANDED_OUT), wcontainers_gallium::values::ResetStatus::PIPE_UNKNOWN_CONTEXT_RESET.0, "the reset status of a context not held");
        assert_eq!(get_timestamp::<Recording>(NEVER_HANDED_OUT, NEVER_HANDED_OUT), 0, "the timestamp on a screen not served");
        assert_eq!(get_device_reset_status::<Recording>(NEVER_HANDED_OUT, NEVER_HANDED_OUT), wcontainers_gallium::values::ResetStatus::PIPE_UNKNOWN_CONTEXT_RESET.0, "the reset status on a screen not served");
        assert!(log.calls().is_empty(), "no implementation reached: {:?}", log.calls());
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// Each way a resource's entry refuses, and its one release, as C relies on them.
    ///
    /// A resource let go of by a key not held answers 0 (nothing live; C frees nothing), and one asked of a screen not
    /// served, or from a template with a bit-field past its width (as C cannot pass it), is none (0). A resource made is
    /// let go of once: its key answers 1, then 0, and the resource ends with the glue's handle.
    #[test]
    fn resources_let_go_once() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        assert_eq!(resource_destroy::<Recording>(key, 0, NEVER_HANDED_OUT), 0, "a resource of a key not held");
        assert_eq!(resource_destroy::<Recording>(NEVER_HANDED_OUT, 0, NEVER_HANDED_OUT), 0, "a resource on a screen not served");
        let template = crate::flat::FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 };
        assert_eq!(resource_create::<Recording>(NEVER_HANDED_OUT, 0, template), 0, "a resource asked of a screen not served");
        let past = [crate::flat::FlatResourceTemplate { format: 1 << 16, ..template }, crate::flat::FlatResourceTemplate { target: 1 << 8, ..template }, crate::flat::FlatResourceTemplate { compression_rate: 1 << 4, ..template }, crate::flat::FlatResourceTemplate { usage: 1 << 4, ..template }];
        for (which, refused) in past.into_iter().enumerate() {
            assert_eq!(resource_create::<Recording>(key, 0, refused), 0, "template {which}: a bit-field past its width (format 16 bits, target 8, compression_rate 4, usage 4)");
        }
        assert!(log.calls().is_empty(), "no implementation reached: {:?}", log.calls());
        let made = resource_create::<Recording>(key, 0, template);
        let expected = wcontainers_gallium::ResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: wcontainers_gallium::values::Format(0), target: wcontainers_gallium::values::TextureTarget(0), last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: wcontainers_gallium::values::ResourceUsage(0), bind: 0, flags: 0 };
        assert_eq!(log.calls(), [format!("resource_create templat {expected:?}")], "the template as given");
        assert_eq!(log.alive(), 2, "the screen and the resource live");
        assert_eq!(resource_destroy::<Recording>(key, 0, made), 1, "the resource let go");
        assert_eq!(log.deaths(), ["Resource"], "the resource ended with the glue's handle");
        assert_eq!(resource_destroy::<Recording>(key, 0, made), 0, "the resource let go again");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// Each way a sampler view's entries refuse, as C relies on them, and a counted object let go of while a call holds it.
    ///
    /// A view of a resource the screen does not hold, on a context not held, on a screen not served, or from a template
    /// with a value past its width (as C cannot pass it) is none (0) and reaches no implementation; one let go of by a key
    /// not held answers 0. Views bound at slots: a key not held, a context not held, or a flag of the list given other
    /// than 0 or 1 refuses the call; no list given reaches the implementation as none, with its count. A resource let go
    /// of while a call holds the glue's handle of it (as a view being made of it does) answers 1, Mesa's count having
    /// reached zero, and ends with the call's handle; so does a view let go of while a call holds it (as a binding does).
    #[test]
    fn views_refused_and_counted_objects_let_go_while_held() {
        use wcontainers_gallium::values::{Format, Swizzle, TextureTarget};
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let served = Arc::new(Served::new(recording));
        let key = registry::keep_screen(Arc::clone(&served));
        let context = context_create::<Recording>(key, 0, 0, 0);
        let resource = resource_create::<Recording>(key, 0, crate::flat::FlatResourceTemplate { width0: 1, height0: 1, depth0: 1, array_size: 1, format: 0, target: 0, last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: 0, bind: 0, flags: 0 });
        assert!(context != 0 && resource != 0, "a context and a resource made");
        let tex = FlatSamplerViewUTex { first_layer: 0, last_layer: 0, first_level: 0, last_level: 0, min_lod_clamp: 0.0 };
        let template = FlatSamplerViewTemplate { format: 0, astc_decode_format: 0, is_tex2d_from_buf: 0, target: 0, swizzle_r: 0, swizzle_g: 0, swizzle_b: 0, swizzle_a: 0, u: FlatSamplerViewU { tex, buf: FlatSamplerViewUBuf { offset: 0, size: 0 }, tex2d_from_buf: FlatTex2dFromBuf { offset: 0, row_stride: 0, width: 0, height: 0 } } };
        assert_eq!(create_sampler_view::<Recording>(key, context, NEVER_HANDED_OUT, template), 0, "a view of a resource not held");
        assert_eq!(create_sampler_view::<Recording>(key, NEVER_HANDED_OUT, resource, template), 0, "a view on a context not held");
        assert_eq!(create_sampler_view::<Recording>(NEVER_HANDED_OUT, context, resource, template), 0, "a view on a screen not served");
        let with_tex = |tex| FlatSamplerViewTemplate { u: FlatSamplerViewU { tex, ..template.u }, ..template };
        let past = [
            FlatSamplerViewTemplate { format: 1 << 12, ..template },
            FlatSamplerViewTemplate { astc_decode_format: 1 << 2, ..template },
            FlatSamplerViewTemplate { is_tex2d_from_buf: 2, ..template },
            FlatSamplerViewTemplate { target: 1 << 5, ..template },
            FlatSamplerViewTemplate { swizzle_r: 1 << 3, ..template },
            FlatSamplerViewTemplate { swizzle_g: 1 << 3, ..template },
            FlatSamplerViewTemplate { swizzle_b: 1 << 3, ..template },
            FlatSamplerViewTemplate { swizzle_a: 1 << 3, ..template },
            with_tex(FlatSamplerViewUTex { first_layer: 1 << 16, ..tex }),
            with_tex(FlatSamplerViewUTex { last_layer: 1 << 16, ..tex }),
            with_tex(FlatSamplerViewUTex { first_level: 1 << 8, ..tex }),
            with_tex(FlatSamplerViewUTex { last_level: 1 << 8, ..tex }),
        ];
        for (which, refused) in past.into_iter().enumerate() {
            assert_eq!(create_sampler_view::<Recording>(key, context, resource, refused), 0, "template {which}: a value past its width (format 12 bits, astc_decode_format 2, the flag 1, target 5, each swizzle 3, the layers 16, the levels 8)");
        }
        assert_eq!(log.calls().len(), 2, "no implementation reached after the context and the resource: {:?}", log.calls());
        let view = create_sampler_view::<Recording>(key, context, resource, template);
        let zero = wcontainers_gallium::SamplerViewTemplate {
            format: Format(0),
            astc_decode_format: 0,
            is_tex2d_from_buf: false,
            target: TextureTarget(0),
            swizzle_r: Swizzle(0),
            swizzle_g: Swizzle(0),
            swizzle_b: Swizzle(0),
            swizzle_a: Swizzle(0),
            u: wcontainers_gallium::SamplerViewU {
                tex: wcontainers_gallium::SamplerViewUTex { first_layer: 0, last_layer: 0, first_level: 0, last_level: 0, min_lod_clamp: 0.0 },
                buf: wcontainers_gallium::SamplerViewUBuf { offset: 0, size: 0 },
                tex2d_from_buf: wcontainers_gallium::Tex2dFromBuf { offset: 0, row_stride: 0, width: 0, height: 0 },
            },
        };
        let (made_resource, made_view) = (wcontainers_gallium_recording::Object::new("Resource", 0), wcontainers_gallium_recording::Object::new("SamplerView", 1));
        assert_eq!(log.calls().last(), Some(&format!("create_sampler_view texture {made_resource:?} templat {zero:?}")), "the view made of the resource as templated");
        let before = log.calls().len();
        let (not_held, one, past) = ([view, NEVER_HANDED_OUT], [view], [view, 0, 0]);
        set_sampler_views::<Recording>(key, context, 1, 2, 3, not_held.as_ptr(), not_held.len(), 1);
        set_sampler_views::<Recording>(key, context, 1, 2, 3, one.as_ptr(), one.len(), 2);
        set_sampler_views::<Recording>(key, NEVER_HANDED_OUT, 1, 2, 3, one.as_ptr(), one.len(), 1);
        // (A count past 32 bits is refused before anything is lent: the pointer is never read.)
        set_sampler_views::<Recording>(key, context, 1, 2, 3, one.as_ptr(), 1 << 32, 1);
        assert_eq!(log.calls().len(), before, "refused bindings reach nothing: {:?}", log.calls());
        // (The array lent at the count alone: the slots past it are never read.)
        set_sampler_views::<Recording>(key, context, 1, 2, 3, past.as_ptr(), 2, 1);
        set_sampler_views::<Recording>(key, context, 4, 5, 6, past[1..].as_ptr(), 2, 0);
        let bound = [format!("set_sampler_views shader MesaShaderStage(1) start_slot 2 num_views 2 unbind_num_trailing_slots 3 views Some([Some({made_view:?}), None])"), "set_sampler_views shader MesaShaderStage(4) start_slot 5 num_views 2 unbind_num_trailing_slots 6 views None".to_string()];
        assert_eq!(log.calls().get(before..), Some(&bound[..]), "the bindings as given");
        assert_eq!(sampler_view_destroy::<Recording>(key, context, NEVER_HANDED_OUT), 0, "a view of a key not held");
        assert_eq!(sampler_view_destroy::<Recording>(NEVER_HANDED_OUT, context, view), 0, "a view on a screen not served");
        let in_call = served.resources.get(resource).expect("the resource is held");
        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, "a resource let go of while a call holds it");
        assert!(log.deaths().is_empty(), "the resource lives while the call holds it");
        drop(in_call);
        assert_eq!(log.deaths(), ["Resource"], "the resource ended with the call's handle");
        let view_in_call = served.sampler_views.get(view).expect("the view is held");
        assert_eq!(sampler_view_destroy::<Recording>(key, context, view), 1, "a view let go of while a call holds it");
        assert_eq!(log.deaths(), ["Resource"], "the view lives while the call holds it");
        assert_eq!(sampler_view_destroy::<Recording>(key, context, view), 0, "the view let go again");
        drop(view_in_call);
        assert_eq!(log.deaths(), ["Resource", "SamplerView"], "the view ended with the call's handle");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context's destroy");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// What the glue holds for a call's plain data: each object it names that the glue holds, by its handle; no key not
    /// held here, no kind the glue holds no map of, no client memory.
    #[test]
    fn objects_named_are_held_only_where_the_glue_holds_them() {
        let recording = Recording::new();
        let served = Served::new(recording);
        let resource = served.resources.insert(Arc::new(served.screen.log.made("Resource")));
        let view = served.sampler_views.insert(Arc::new(served.screen.log.made("SamplerView")));
        let mut keys = Keys::default();
        keys.object(ObjectKind::Resource, resource);
        keys.object(ObjectKind::SamplerView, view);
        keys.object(ObjectKind::Resource, NEVER_HANDED_OUT);
        keys.object(ObjectKind::SamplerView, resource);
        keys.object(ObjectKind::StreamOutputTarget, resource);
        keys.object(ObjectKind::Context, resource);
        keys.memory(1, 0, 1);
        let held = served.held(&keys);
        assert_eq!(held.resources.iter().map(|(key, object)| (*key, object.number)).collect::<Vec<_>>(), [(resource, 0)], "the resource held, alone");
        assert_eq!(held.sampler_views.iter().map(|(key, object)| (*key, object.number)).collect::<Vec<_>>(), [(view, 1)], "the view held, alone");
        assert!(held.stream_output_targets.is_empty() && held.contexts.is_empty() && held.memory.is_empty(), "nothing else held");
    }

    /// A framebuffer naming what is not held, or with a value out of its range, is refused.
    ///
    /// Refused, reaching no implementation: a resource not held, a value past its width (as C cannot pass it), more color
    /// buffers counted than its 8 (PIPE_MAX_COLOR_BUFS). One naming none reaches it with no texture; one counting 8 does.
    #[test]
    fn framebuffers_refused_where_they_name_what_is_not_held() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        let surface = FlatSurface { reference: FlatReference { count: 0 }, format: 0, nr_samples: 0, first_layer: 0, last_layer: 0, level: 0, texture: 0 };
        let none = FlatFramebufferState { width: 0, height: 0, layers: 0, samples: 0, nr_cbufs: 0, pls_enabled: 0, downscale_cbufs: 0, _pad: 0, viewmask: 0, cbufs: [surface; 8], zsbuf: surface, resolve: 0 };
        let with_zsbuf = |zsbuf| FlatFramebufferState { zsbuf, ..none };
        let refused = [
            FlatFramebufferState { resolve: NEVER_HANDED_OUT, ..none },
            with_zsbuf(FlatSurface { texture: NEVER_HANDED_OUT, ..surface }),
            with_zsbuf(FlatSurface { format: 1 << 16, ..surface }),
            with_zsbuf(FlatSurface { nr_samples: 1 << 16, ..surface }),
            with_zsbuf(FlatSurface { first_layer: 1 << 16, ..surface }),
            with_zsbuf(FlatSurface { last_layer: 1 << 16, ..surface }),
            FlatFramebufferState { pls_enabled: 2, ..none },
            FlatFramebufferState { downscale_cbufs: 2, ..none },
            FlatFramebufferState { _pad: 1 << 6, ..none },
            FlatFramebufferState { nr_cbufs: 9, ..none },
            FlatFramebufferState { nr_cbufs: u8::MAX, ..none },
        ];
        for (which, state) in refused.into_iter().enumerate() {
            set_framebuffer_state::<Recording>(key, context, state);
            assert_eq!(log.calls().len(), 1, "framebuffer {which}: refused (a key not held, a value past its width, more color buffers than its 8) but reached {:?}", log.calls());
        }
        set_framebuffer_state::<Recording>(NEVER_HANDED_OUT, context, none);
        set_framebuffer_state::<Recording>(key, NEVER_HANDED_OUT, none);
        assert_eq!(log.calls().len(), 1, "a screen or a context not held");
        set_framebuffer_state::<Recording>(key, context, none);
        assert!(log.calls().last().is_some_and(|call| call.starts_with("set_framebuffer_state ") && call.contains("texture: None") && !call.contains("Some(")), "{:?}", log.calls());
        set_framebuffer_state::<Recording>(key, context, FlatFramebufferState { nr_cbufs: 8, ..none });
        assert!(log.calls().last().is_some_and(|call| call.contains(" nr_cbufs: 8,")), "all 8 color buffers counted: {:?}", log.calls());
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context's destroy");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// What Mesa left behind ends with the screen served as Mesa ends it.
    ///
    /// Each state (in the order `Served` declares their maps), then the contexts' sampler views, then the contexts, then
    /// the resources they may use, then the screen.
    #[test]
    fn a_served_screen_ends_its_states_then_its_contexts_then_itself() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let served = Served::new(recording);
        served.contexts.insert(RecordingContext::new(&log));
        served.vertex_elements.insert(log.made("VertexElements"));
        served.sampler.insert(log.made("Sampler"));
        served.rasterizer.insert(log.made("Rasterizer"));
        served.depth_stencil_alpha.insert(log.made("DepthStencilAlpha"));
        served.blend.insert(log.made("Blend"));
        served.resources.insert(Arc::new(log.made("Resource")));
        served.sampler_views.insert(Arc::new(log.made("SamplerView")));
        drop(served);
        assert_eq!(log.deaths(), ["Blend", "DepthStencilAlpha", "Rasterizer", "Sampler", "VertexElements", "SamplerView", "context", "Resource", "screen"]);
        assert_eq!(log.alive(), 0, "everything of the screen died");
    }

    /// A program's plain data with a value past its width, or a flag other than 0 or 1, is refused, as C cannot pass it.
    ///
    /// Each of a streamed output's six bit-fields (p_state.h: register_index 6 bits, start_component 2, num_components 3,
    /// output_buffer 3, dst_offset 16, stream 2) one past its most, and the flag 2; each at its most is taken as given.
    #[test]
    fn program_data_refused_past_each_width() {
        use crate::flat::{FlatShaderState, FlatStreamOutput, FlatStreamOutputInfo};
        const NONE: FlatStreamOutput = FlatStreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 0, stream: 0 };
        let state = FlatShaderState { stream_output: FlatStreamOutputInfo { num_outputs: 1, stride: [0; 4], output: [NONE; 128] }, report_compile_error: 0 };
        let with = |output: FlatStreamOutput| FlatShaderState { stream_output: FlatStreamOutputInfo { output: [output; 128], ..state.stream_output }, ..state };
        let held = crate::held::Held::<Recording>::new();
        let output = |which: usize, value: u32| match which {
            0 => FlatStreamOutput { register_index: value, ..NONE },
            1 => FlatStreamOutput { start_component: value, ..NONE },
            2 => FlatStreamOutput { num_components: value, ..NONE },
            3 => FlatStreamOutput { output_buffer: value, ..NONE },
            4 => FlatStreamOutput { dst_offset: value, ..NONE },
            _ => FlatStreamOutput { stream: value, ..NONE },
        };
        for (which, width) in [6_u32, 2, 3, 3, 16, 2].into_iter().enumerate() {
            assert!(with(output(which, 1 << width)).owned(&held).is_none(), "field {which}: one past its {width} bits");
            let most = output(which, (1 << width) - 1);
            let taken = with(most).owned(&held).map(|owned| owned.stream_output.output[0]);
            let expected = wcontainers_gallium::StreamOutput { register_index: most.register_index, start_component: most.start_component, num_components: most.num_components, output_buffer: most.output_buffer, dst_offset: most.dst_offset, stream: most.stream };
            assert_eq!(taken, Some(expected), "field {which}: at its most");
        }
        assert!(FlatShaderState { report_compile_error: 2, ..state }.owned(&held).is_none(), "a flag of 2");
        assert_eq!(FlatShaderState { report_compile_error: 1, ..state }.owned(&held).map(|owned| owned.report_compile_error), Some(true), "a flag of 1");
    }

    /// A program given on a screen not served or a context not held is refused and given back, by every maker.
    ///
    /// `taking` comes first, so the program's drop gives it back: nothing reaches the implementation and nothing is left
    /// (LeakSanitizer's check, in a build with it).
    #[cfg(all(mesa, feature = "hostile"))]
    #[test]
    fn programs_on_keys_not_held_are_given_back() {
        use wcontainers_gallium::values::MesaShaderStage;
        #[expect(unsafe_code, reason = "caller.c defines wc_caller_program and wc_caller_leaks_now as declared here")]
        unsafe extern "C" {
            fn wc_caller_program(stage: i32) -> *mut core::ffi::c_void;
            fn wc_caller_leaks_now() -> i32;
        }
        /// A maker of a program of a stage with streamed outputs.
        type Maker = extern "C" fn(usize, usize, *mut core::ffi::c_void, crate::flat::FlatShaderState) -> usize;
        let program = |stage: MesaShaderStage| {
            #[expect(unsafe_code, reason = "caller.c: wc_caller_program makes a nir_shader of the stage given and returns it")]
            // SAFETY: a plain call of our own C function.
            unsafe { wc_caller_program(stage.0) }
        };
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let key = registry::keep_screen(Arc::new(Served::new(recording)));
        let context = context_create::<Recording>(key, 0, 0, 0);
        let none = crate::flat::FlatStreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 0, stream: 0 };
        let state = crate::flat::FlatShaderState { stream_output: crate::flat::FlatStreamOutputInfo { num_outputs: 0, stride: [0; 4], output: [none; 128] }, report_compile_error: 0 };
        let makers: [(MesaShaderStage, Maker); 5] = [
            (MesaShaderStage::MESA_SHADER_VERTEX, super::create_vs_state::<Recording>),
            (MesaShaderStage::MESA_SHADER_FRAGMENT, super::create_fs_state::<Recording>),
            (MesaShaderStage::MESA_SHADER_GEOMETRY, super::create_gs_state::<Recording>),
            (MesaShaderStage::MESA_SHADER_TESS_CTRL, super::create_tcs_state::<Recording>),
            (MesaShaderStage::MESA_SHADER_TESS_EVAL, super::create_tes_state::<Recording>),
        ];
        for (screen, given) in [(NEVER_HANDED_OUT, context), (key, NEVER_HANDED_OUT)] {
            for (stage, maker) in makers {
                assert_eq!(maker(screen, given, program(stage), state), 0, "{stage:?}: a program on a screen or a context not held");
            }
            let compute = crate::flat::FlatComputeState { static_shared_mem: 0 };
            assert_eq!(super::create_compute_state::<Recording>(screen, given, program(MesaShaderStage::MESA_SHADER_COMPUTE), compute), 0, "compute: a program on a screen or a context not held");
        }
        assert_eq!(log.calls().len(), 1, "nothing reached the implementation after the context: {:?}", log.calls());
        #[expect(unsafe_code, reason = "caller.c: wc_caller_leaks_now reads nothing of ours and returns a number")]
        // SAFETY: a plain call of our own C function.
        let leaks = unsafe { wc_caller_leaks_now() };
        assert_eq!(leaks, 0, "the programs refused were given back");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context's destroy");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// Each entry that takes a key out, given a key not held, is refused (0: nothing live, so C frees nothing), and what
    /// is held stays held, reaching no implementation and ending nothing.
    ///
    /// A screen's destroy of a key not served; a context's destroy on a screen not served, of a context not held and of
    /// one another call holds at this moment; a resource's and a sampler view's release on a screen not served and of a
    /// key not held (their context is not a key of theirs: serve.c passes none). Each then let go of by its own keys
    /// answers 1 and ends.
    #[test]
    fn entries_letting_go_refuse_each_key_not_held() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let served = Arc::new(Served::new(recording));
        let key = registry::keep_screen(Arc::clone(&served));
        let context = served.contexts.insert(RecordingContext::new(&log));
        let resource = served.resources.insert(Arc::new(log.made("Resource")));
        let view = served.sampler_views.insert(Arc::new(log.made("SamplerView")));
        assert_eq!(screen_destroy::<Recording>(NEVER_HANDED_OUT, 0), 0, "a screen not served");
        assert_eq!(context_destroy::<Recording>(NEVER_HANDED_OUT, context), 0, "a context on a screen not served");
        assert_eq!(context_destroy::<Recording>(key, NEVER_HANDED_OUT), 0, "a context not held");
        let in_call = served.contexts.get(context);
        assert_eq!(context_destroy::<Recording>(key, context), 0, "a context another call holds");
        drop(in_call);
        assert_eq!(resource_destroy::<Recording>(NEVER_HANDED_OUT, 0, resource), 0, "a resource on a screen not served");
        assert_eq!(resource_destroy::<Recording>(key, 0, NEVER_HANDED_OUT), 0, "a resource not held");
        assert_eq!(sampler_view_destroy::<Recording>(NEVER_HANDED_OUT, 0, view), 0, "a view on a screen not served");
        assert_eq!(sampler_view_destroy::<Recording>(key, 0, NEVER_HANDED_OUT), 0, "a view not held");
        assert!(log.calls().is_empty(), "no implementation reached: {:?}", log.calls());
        assert!(log.deaths().is_empty(), "nothing ended: {:?}", log.deaths());
        assert!(registry::screen::<Served<Recording>>(key).is_some(), "the screen still served");
        assert!(served.contexts.get(context).is_some() && served.resources.get(resource).is_some() && served.sampler_views.get(view).is_some(), "the context, the resource and the view still held");
        assert_eq!(sampler_view_destroy::<Recording>(key, 0, view), 1, "the view let go");
        assert_eq!(resource_destroy::<Recording>(key, 0, resource), 1, "the resource let go");
        assert_eq!(context_destroy::<Recording>(key, context), 1, "the context's destroy");
        assert_eq!(log.calls(), ["destroy"], "the context's destroy reached it alone");
        assert_eq!(log.deaths(), ["SamplerView", "Resource", "context"], "each ended as let go of");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
        assert!(registry::screen::<Served<Recording>>(key).is_none(), "the screen no longer served");
    }

    /// `pipe_context.delete_blend_state` given a key not held (a screen not served, a context not held, a state not held, none)
    /// or a state another call holds is refused: nothing reaches the implementation, nothing ends, and both states stay
    /// held. With every key held the implementation receives the very state of its key, which alone leaves the map.
    #[test]
    fn delete_blend_state_refuses_each_key_not_held() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let served = Arc::new(Served::new(recording));
        let key = registry::keep_screen(Arc::clone(&served));
        let context = served.contexts.insert(RecordingContext::new(&log));
        let other = served.blend.insert(log.made("Blend"));
        let state = served.blend.insert(log.made("Blend"));
        for (screen, given, object) in [(NEVER_HANDED_OUT, context, state), (key, NEVER_HANDED_OUT, state), (key, context, NEVER_HANDED_OUT), (key, context, 0)] {
            super::delete_blend_state::<Recording>(screen, given, object);
        }
        let in_call = served.blend.get(state);
        super::delete_blend_state::<Recording>(key, context, state);
        drop(in_call);
        assert!(log.calls().is_empty(), "refused, reaching nothing: {:?}", log.calls());
        assert!(log.deaths().is_empty(), "nothing ended: {:?}", log.deaths());
        assert_eq!(served.blend.get(state).map(|held| held.number), Some(1), "the state still held at its key");
        assert_eq!(served.blend.get(other).map(|held| held.number), Some(0), "the other state still held at its key");
        super::delete_blend_state::<Recording>(key, context, state);
        assert_eq!(log.calls(), [format!("delete_blend_state arg1 {:?}", wcontainers_gallium_recording::Object::new("Blend", 1))], "the state of its key given back");
        assert!(served.blend.get(state).is_none(), "the state given back left the map");
        assert_eq!(served.blend.get(other).map(|held| held.number), Some(0), "the other state still held");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// `pipe_context.delete_depth_stencil_alpha_state` given a key not held (a screen not served, a context not held, a state not held, none)
    /// or a state another call holds is refused: nothing reaches the implementation, nothing ends, and both states stay
    /// held. With every key held the implementation receives the very state of its key, which alone leaves the map.
    #[test]
    fn delete_depth_stencil_alpha_state_refuses_each_key_not_held() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let served = Arc::new(Served::new(recording));
        let key = registry::keep_screen(Arc::clone(&served));
        let context = served.contexts.insert(RecordingContext::new(&log));
        let other = served.depth_stencil_alpha.insert(log.made("DepthStencilAlpha"));
        let state = served.depth_stencil_alpha.insert(log.made("DepthStencilAlpha"));
        for (screen, given, object) in [(NEVER_HANDED_OUT, context, state), (key, NEVER_HANDED_OUT, state), (key, context, NEVER_HANDED_OUT), (key, context, 0)] {
            super::delete_depth_stencil_alpha_state::<Recording>(screen, given, object);
        }
        let in_call = served.depth_stencil_alpha.get(state);
        super::delete_depth_stencil_alpha_state::<Recording>(key, context, state);
        drop(in_call);
        assert!(log.calls().is_empty(), "refused, reaching nothing: {:?}", log.calls());
        assert!(log.deaths().is_empty(), "nothing ended: {:?}", log.deaths());
        assert_eq!(served.depth_stencil_alpha.get(state).map(|held| held.number), Some(1), "the state still held at its key");
        assert_eq!(served.depth_stencil_alpha.get(other).map(|held| held.number), Some(0), "the other state still held at its key");
        super::delete_depth_stencil_alpha_state::<Recording>(key, context, state);
        assert_eq!(log.calls(), [format!("delete_depth_stencil_alpha_state arg1 {:?}", wcontainers_gallium_recording::Object::new("DepthStencilAlpha", 1))], "the state of its key given back");
        assert!(served.depth_stencil_alpha.get(state).is_none(), "the state given back left the map");
        assert_eq!(served.depth_stencil_alpha.get(other).map(|held| held.number), Some(0), "the other state still held");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// `pipe_context.delete_rasterizer_state` given a key not held (a screen not served, a context not held, a state not held, none)
    /// or a state another call holds is refused: nothing reaches the implementation, nothing ends, and both states stay
    /// held. With every key held the implementation receives the very state of its key, which alone leaves the map.
    #[test]
    fn delete_rasterizer_state_refuses_each_key_not_held() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let served = Arc::new(Served::new(recording));
        let key = registry::keep_screen(Arc::clone(&served));
        let context = served.contexts.insert(RecordingContext::new(&log));
        let other = served.rasterizer.insert(log.made("Rasterizer"));
        let state = served.rasterizer.insert(log.made("Rasterizer"));
        for (screen, given, object) in [(NEVER_HANDED_OUT, context, state), (key, NEVER_HANDED_OUT, state), (key, context, NEVER_HANDED_OUT), (key, context, 0)] {
            super::delete_rasterizer_state::<Recording>(screen, given, object);
        }
        let in_call = served.rasterizer.get(state);
        super::delete_rasterizer_state::<Recording>(key, context, state);
        drop(in_call);
        assert!(log.calls().is_empty(), "refused, reaching nothing: {:?}", log.calls());
        assert!(log.deaths().is_empty(), "nothing ended: {:?}", log.deaths());
        assert_eq!(served.rasterizer.get(state).map(|held| held.number), Some(1), "the state still held at its key");
        assert_eq!(served.rasterizer.get(other).map(|held| held.number), Some(0), "the other state still held at its key");
        super::delete_rasterizer_state::<Recording>(key, context, state);
        assert_eq!(log.calls(), [format!("delete_rasterizer_state arg1 {:?}", wcontainers_gallium_recording::Object::new("Rasterizer", 1))], "the state of its key given back");
        assert!(served.rasterizer.get(state).is_none(), "the state given back left the map");
        assert_eq!(served.rasterizer.get(other).map(|held| held.number), Some(0), "the other state still held");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// `pipe_context.delete_sampler_state` given a key not held (a screen not served, a context not held, a state not held, none)
    /// or a state another call holds is refused: nothing reaches the implementation, nothing ends, and both states stay
    /// held. With every key held the implementation receives the very state of its key, which alone leaves the map.
    #[test]
    fn delete_sampler_state_refuses_each_key_not_held() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let served = Arc::new(Served::new(recording));
        let key = registry::keep_screen(Arc::clone(&served));
        let context = served.contexts.insert(RecordingContext::new(&log));
        let other = served.sampler.insert(log.made("Sampler"));
        let state = served.sampler.insert(log.made("Sampler"));
        for (screen, given, object) in [(NEVER_HANDED_OUT, context, state), (key, NEVER_HANDED_OUT, state), (key, context, NEVER_HANDED_OUT), (key, context, 0)] {
            super::delete_sampler_state::<Recording>(screen, given, object);
        }
        let in_call = served.sampler.get(state);
        super::delete_sampler_state::<Recording>(key, context, state);
        drop(in_call);
        assert!(log.calls().is_empty(), "refused, reaching nothing: {:?}", log.calls());
        assert!(log.deaths().is_empty(), "nothing ended: {:?}", log.deaths());
        assert_eq!(served.sampler.get(state).map(|held| held.number), Some(1), "the state still held at its key");
        assert_eq!(served.sampler.get(other).map(|held| held.number), Some(0), "the other state still held at its key");
        super::delete_sampler_state::<Recording>(key, context, state);
        assert_eq!(log.calls(), [format!("delete_sampler_state arg1 {:?}", wcontainers_gallium_recording::Object::new("Sampler", 1))], "the state of its key given back");
        assert!(served.sampler.get(state).is_none(), "the state given back left the map");
        assert_eq!(served.sampler.get(other).map(|held| held.number), Some(0), "the other state still held");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// `pipe_context.delete_vertex_elements_state` given a key not held (a screen not served, a context not held, a state not held, none)
    /// or a state another call holds is refused: nothing reaches the implementation, nothing ends, and both states stay
    /// held. With every key held the implementation receives the very state of its key, which alone leaves the map.
    #[test]
    fn delete_vertex_elements_state_refuses_each_key_not_held() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let served = Arc::new(Served::new(recording));
        let key = registry::keep_screen(Arc::clone(&served));
        let context = served.contexts.insert(RecordingContext::new(&log));
        let other = served.vertex_elements.insert(log.made("VertexElements"));
        let state = served.vertex_elements.insert(log.made("VertexElements"));
        for (screen, given, object) in [(NEVER_HANDED_OUT, context, state), (key, NEVER_HANDED_OUT, state), (key, context, NEVER_HANDED_OUT), (key, context, 0)] {
            super::delete_vertex_elements_state::<Recording>(screen, given, object);
        }
        let in_call = served.vertex_elements.get(state);
        super::delete_vertex_elements_state::<Recording>(key, context, state);
        drop(in_call);
        assert!(log.calls().is_empty(), "refused, reaching nothing: {:?}", log.calls());
        assert!(log.deaths().is_empty(), "nothing ended: {:?}", log.deaths());
        assert_eq!(served.vertex_elements.get(state).map(|held| held.number), Some(1), "the state still held at its key");
        assert_eq!(served.vertex_elements.get(other).map(|held| held.number), Some(0), "the other state still held at its key");
        super::delete_vertex_elements_state::<Recording>(key, context, state);
        assert_eq!(log.calls(), [format!("delete_vertex_elements_state arg1 {:?}", wcontainers_gallium_recording::Object::new("VertexElements", 1))], "the state of its key given back");
        assert!(served.vertex_elements.get(state).is_none(), "the state given back left the map");
        assert_eq!(served.vertex_elements.get(other).map(|held| held.number), Some(0), "the other state still held");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// `pipe_context.delete_vs_state` given a key not held (a screen not served, a context not held, a state not held, none)
    /// or a state another call holds is refused: nothing reaches the implementation, nothing ends, and both states stay
    /// held. With every key held the implementation receives the very state of its key, which alone leaves the map.
    #[test]
    fn delete_vs_state_refuses_each_key_not_held() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let served = Arc::new(Served::new(recording));
        let key = registry::keep_screen(Arc::clone(&served));
        let context = served.contexts.insert(RecordingContext::new(&log));
        let other = served.vertex_shaders.insert(log.made("VertexShader"));
        let state = served.vertex_shaders.insert(log.made("VertexShader"));
        for (screen, given, object) in [(NEVER_HANDED_OUT, context, state), (key, NEVER_HANDED_OUT, state), (key, context, NEVER_HANDED_OUT), (key, context, 0)] {
            super::delete_vs_state::<Recording>(screen, given, object);
        }
        let in_call = served.vertex_shaders.get(state);
        super::delete_vs_state::<Recording>(key, context, state);
        drop(in_call);
        assert!(log.calls().is_empty(), "refused, reaching nothing: {:?}", log.calls());
        assert!(log.deaths().is_empty(), "nothing ended: {:?}", log.deaths());
        assert_eq!(served.vertex_shaders.get(state).map(|held| held.number), Some(1), "the state still held at its key");
        assert_eq!(served.vertex_shaders.get(other).map(|held| held.number), Some(0), "the other state still held at its key");
        super::delete_vs_state::<Recording>(key, context, state);
        assert_eq!(log.calls(), [format!("delete_vs_state arg1 {:?}", wcontainers_gallium_recording::Object::new("VertexShader", 1))], "the state of its key given back");
        assert!(served.vertex_shaders.get(state).is_none(), "the state given back left the map");
        assert_eq!(served.vertex_shaders.get(other).map(|held| held.number), Some(0), "the other state still held");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// `pipe_context.delete_fs_state` given a key not held (a screen not served, a context not held, a state not held, none)
    /// or a state another call holds is refused: nothing reaches the implementation, nothing ends, and both states stay
    /// held. With every key held the implementation receives the very state of its key, which alone leaves the map.
    #[test]
    fn delete_fs_state_refuses_each_key_not_held() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let served = Arc::new(Served::new(recording));
        let key = registry::keep_screen(Arc::clone(&served));
        let context = served.contexts.insert(RecordingContext::new(&log));
        let other = served.fragment_shaders.insert(log.made("FragmentShader"));
        let state = served.fragment_shaders.insert(log.made("FragmentShader"));
        for (screen, given, object) in [(NEVER_HANDED_OUT, context, state), (key, NEVER_HANDED_OUT, state), (key, context, NEVER_HANDED_OUT), (key, context, 0)] {
            super::delete_fs_state::<Recording>(screen, given, object);
        }
        let in_call = served.fragment_shaders.get(state);
        super::delete_fs_state::<Recording>(key, context, state);
        drop(in_call);
        assert!(log.calls().is_empty(), "refused, reaching nothing: {:?}", log.calls());
        assert!(log.deaths().is_empty(), "nothing ended: {:?}", log.deaths());
        assert_eq!(served.fragment_shaders.get(state).map(|held| held.number), Some(1), "the state still held at its key");
        assert_eq!(served.fragment_shaders.get(other).map(|held| held.number), Some(0), "the other state still held at its key");
        super::delete_fs_state::<Recording>(key, context, state);
        assert_eq!(log.calls(), [format!("delete_fs_state arg1 {:?}", wcontainers_gallium_recording::Object::new("FragmentShader", 1))], "the state of its key given back");
        assert!(served.fragment_shaders.get(state).is_none(), "the state given back left the map");
        assert_eq!(served.fragment_shaders.get(other).map(|held| held.number), Some(0), "the other state still held");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// `pipe_context.delete_gs_state` given a key not held (a screen not served, a context not held, a state not held, none)
    /// or a state another call holds is refused: nothing reaches the implementation, nothing ends, and both states stay
    /// held. With every key held the implementation receives the very state of its key, which alone leaves the map.
    #[test]
    fn delete_gs_state_refuses_each_key_not_held() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let served = Arc::new(Served::new(recording));
        let key = registry::keep_screen(Arc::clone(&served));
        let context = served.contexts.insert(RecordingContext::new(&log));
        let other = served.geometry_shaders.insert(log.made("GeometryShader"));
        let state = served.geometry_shaders.insert(log.made("GeometryShader"));
        for (screen, given, object) in [(NEVER_HANDED_OUT, context, state), (key, NEVER_HANDED_OUT, state), (key, context, NEVER_HANDED_OUT), (key, context, 0)] {
            super::delete_gs_state::<Recording>(screen, given, object);
        }
        let in_call = served.geometry_shaders.get(state);
        super::delete_gs_state::<Recording>(key, context, state);
        drop(in_call);
        assert!(log.calls().is_empty(), "refused, reaching nothing: {:?}", log.calls());
        assert!(log.deaths().is_empty(), "nothing ended: {:?}", log.deaths());
        assert_eq!(served.geometry_shaders.get(state).map(|held| held.number), Some(1), "the state still held at its key");
        assert_eq!(served.geometry_shaders.get(other).map(|held| held.number), Some(0), "the other state still held at its key");
        super::delete_gs_state::<Recording>(key, context, state);
        assert_eq!(log.calls(), [format!("delete_gs_state arg1 {:?}", wcontainers_gallium_recording::Object::new("GeometryShader", 1))], "the state of its key given back");
        assert!(served.geometry_shaders.get(state).is_none(), "the state given back left the map");
        assert_eq!(served.geometry_shaders.get(other).map(|held| held.number), Some(0), "the other state still held");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// `pipe_context.delete_tcs_state` given a key not held (a screen not served, a context not held, a state not held, none)
    /// or a state another call holds is refused: nothing reaches the implementation, nothing ends, and both states stay
    /// held. With every key held the implementation receives the very state of its key, which alone leaves the map.
    #[test]
    fn delete_tcs_state_refuses_each_key_not_held() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let served = Arc::new(Served::new(recording));
        let key = registry::keep_screen(Arc::clone(&served));
        let context = served.contexts.insert(RecordingContext::new(&log));
        let other = served.tess_control_shaders.insert(log.made("TessControlShader"));
        let state = served.tess_control_shaders.insert(log.made("TessControlShader"));
        for (screen, given, object) in [(NEVER_HANDED_OUT, context, state), (key, NEVER_HANDED_OUT, state), (key, context, NEVER_HANDED_OUT), (key, context, 0)] {
            super::delete_tcs_state::<Recording>(screen, given, object);
        }
        let in_call = served.tess_control_shaders.get(state);
        super::delete_tcs_state::<Recording>(key, context, state);
        drop(in_call);
        assert!(log.calls().is_empty(), "refused, reaching nothing: {:?}", log.calls());
        assert!(log.deaths().is_empty(), "nothing ended: {:?}", log.deaths());
        assert_eq!(served.tess_control_shaders.get(state).map(|held| held.number), Some(1), "the state still held at its key");
        assert_eq!(served.tess_control_shaders.get(other).map(|held| held.number), Some(0), "the other state still held at its key");
        super::delete_tcs_state::<Recording>(key, context, state);
        assert_eq!(log.calls(), [format!("delete_tcs_state arg1 {:?}", wcontainers_gallium_recording::Object::new("TessControlShader", 1))], "the state of its key given back");
        assert!(served.tess_control_shaders.get(state).is_none(), "the state given back left the map");
        assert_eq!(served.tess_control_shaders.get(other).map(|held| held.number), Some(0), "the other state still held");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// `pipe_context.delete_tes_state` given a key not held (a screen not served, a context not held, a state not held, none)
    /// or a state another call holds is refused: nothing reaches the implementation, nothing ends, and both states stay
    /// held. With every key held the implementation receives the very state of its key, which alone leaves the map.
    #[test]
    fn delete_tes_state_refuses_each_key_not_held() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let served = Arc::new(Served::new(recording));
        let key = registry::keep_screen(Arc::clone(&served));
        let context = served.contexts.insert(RecordingContext::new(&log));
        let other = served.tess_evaluation_shaders.insert(log.made("TessEvaluationShader"));
        let state = served.tess_evaluation_shaders.insert(log.made("TessEvaluationShader"));
        for (screen, given, object) in [(NEVER_HANDED_OUT, context, state), (key, NEVER_HANDED_OUT, state), (key, context, NEVER_HANDED_OUT), (key, context, 0)] {
            super::delete_tes_state::<Recording>(screen, given, object);
        }
        let in_call = served.tess_evaluation_shaders.get(state);
        super::delete_tes_state::<Recording>(key, context, state);
        drop(in_call);
        assert!(log.calls().is_empty(), "refused, reaching nothing: {:?}", log.calls());
        assert!(log.deaths().is_empty(), "nothing ended: {:?}", log.deaths());
        assert_eq!(served.tess_evaluation_shaders.get(state).map(|held| held.number), Some(1), "the state still held at its key");
        assert_eq!(served.tess_evaluation_shaders.get(other).map(|held| held.number), Some(0), "the other state still held at its key");
        super::delete_tes_state::<Recording>(key, context, state);
        assert_eq!(log.calls(), [format!("delete_tes_state arg1 {:?}", wcontainers_gallium_recording::Object::new("TessEvaluationShader", 1))], "the state of its key given back");
        assert!(served.tess_evaluation_shaders.get(state).is_none(), "the state given back left the map");
        assert_eq!(served.tess_evaluation_shaders.get(other).map(|held| held.number), Some(0), "the other state still held");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

    /// `pipe_context.delete_compute_state` given a key not held (a screen not served, a context not held, a state not held, none)
    /// or a state another call holds is refused: nothing reaches the implementation, nothing ends, and both states stay
    /// held. With every key held the implementation receives the very state of its key, which alone leaves the map.
    #[test]
    fn delete_compute_state_refuses_each_key_not_held() {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let served = Arc::new(Served::new(recording));
        let key = registry::keep_screen(Arc::clone(&served));
        let context = served.contexts.insert(RecordingContext::new(&log));
        let other = served.compute_shaders.insert(log.made("ComputeShader"));
        let state = served.compute_shaders.insert(log.made("ComputeShader"));
        for (screen, given, object) in [(NEVER_HANDED_OUT, context, state), (key, NEVER_HANDED_OUT, state), (key, context, NEVER_HANDED_OUT), (key, context, 0)] {
            super::delete_compute_state::<Recording>(screen, given, object);
        }
        let in_call = served.compute_shaders.get(state);
        super::delete_compute_state::<Recording>(key, context, state);
        drop(in_call);
        assert!(log.calls().is_empty(), "refused, reaching nothing: {:?}", log.calls());
        assert!(log.deaths().is_empty(), "nothing ended: {:?}", log.deaths());
        assert_eq!(served.compute_shaders.get(state).map(|held| held.number), Some(1), "the state still held at its key");
        assert_eq!(served.compute_shaders.get(other).map(|held| held.number), Some(0), "the other state still held at its key");
        super::delete_compute_state::<Recording>(key, context, state);
        assert_eq!(log.calls(), [format!("delete_compute_state arg1 {:?}", wcontainers_gallium_recording::Object::new("ComputeShader", 1))], "the state of its key given back");
        assert!(served.compute_shaders.get(state).is_none(), "the state given back left the map");
        assert_eq!(served.compute_shaders.get(other).map(|held| held.number), Some(0), "the other state still held");
        assert_eq!(screen_destroy::<Recording>(key, 0), 1, "the screen's own destroy");
    }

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
}
