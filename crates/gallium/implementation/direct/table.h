/* Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit. */
/* Rust's table as serve.c calls it (serve.rs `Table`, the same order), and the bytes of a name Rust gives. */
#ifndef WC_GALLIUM_TABLE_H
#define WC_GALLIUM_TABLE_H

#include <stdint.h>

#include "flat.h"

/* The program a stage's state carries (Mesa's compiler/nir/nir.h). */
struct nir_shader;

/* The most bytes of a name kept (serve.rs BYTES), and the bytes Rust gives (serve.rs `Bytes`). */
#define WC_BYTES 256

struct wc_bytes {
    uint8_t bytes[WC_BYTES];
};

/* What a map's entry answers (serve.rs `Lent`): the mapping's key (0 for none), how many bytes it lends, the strides. */
struct wc_lent {
    uintptr_t key;
    uintptr_t length;
    uint32_t stride;
    uint64_t layer_stride;
};

struct wc_table {
    uintptr_t (*context_create)(uintptr_t screen, uintptr_t context, uintptr_t priv, uint32_t flags);
    uint8_t (*screen_destroy)(uintptr_t screen, uintptr_t context);
    uint8_t (*context_destroy)(uintptr_t screen, uintptr_t context);
    struct wc_bytes (*get_name)(uintptr_t screen, uintptr_t context);
    struct wc_bytes (*get_vendor)(uintptr_t screen, uintptr_t context);
    struct wc_bytes (*get_device_vendor)(uintptr_t screen, uintptr_t context);
    uint8_t (*is_format_supported)(uintptr_t screen, uintptr_t context, uint32_t format, uint32_t target, uint32_t sample_count, uint32_t storage_sample_count, uint32_t bindings);
    uintptr_t (*resource_create)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_resource state);
    uint8_t (*resource_destroy)(uintptr_t screen, uintptr_t context, uintptr_t object);
    uintptr_t (*create_blend_state)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_blend_state state);
    void (*bind_blend_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    void (*delete_blend_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    uintptr_t (*create_depth_stencil_alpha_state)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_depth_stencil_alpha_state state);
    void (*bind_depth_stencil_alpha_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    void (*delete_depth_stencil_alpha_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    uintptr_t (*create_rasterizer_state)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_rasterizer_state state);
    void (*bind_rasterizer_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    void (*delete_rasterizer_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    uintptr_t (*create_sampler_state)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_sampler_state state);
    void (*bind_sampler_states)(uintptr_t screen, uintptr_t context, int32_t shader, uint32_t start_slot, const uintptr_t *keys, uintptr_t count);
    void (*delete_sampler_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    uintptr_t (*create_vertex_elements_state)(uintptr_t screen, uintptr_t context, const struct wc_flat_pipe_vertex_element *elements, uintptr_t count);
    void (*bind_vertex_elements_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    void (*delete_vertex_elements_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    void (*set_blend_color)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_blend_color state);
    void (*set_stencil_ref)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_stencil_ref state);
    void (*set_clip_state)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_clip_state state);
    void (*set_polygon_stipple)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_poly_stipple state);
    void (*set_scissor_states)(uintptr_t screen, uintptr_t context, uint32_t start_slot, const struct wc_flat_pipe_scissor_state *elements, uintptr_t count);
    void (*set_viewport_states)(uintptr_t screen, uintptr_t context, uint32_t start_slot, const struct wc_flat_pipe_viewport_state *elements, uintptr_t count);
    void (*set_sample_mask)(uintptr_t screen, uintptr_t context, uint32_t sample_mask);
    void (*set_patch_vertices)(uintptr_t screen, uintptr_t context, uint8_t patch_vertices);
    void (*set_active_query_state)(uintptr_t screen, uintptr_t context, uint8_t enable);
    void (*texture_barrier)(uintptr_t screen, uintptr_t context, uint32_t flags);
    void (*memory_barrier)(uintptr_t screen, uintptr_t context, uint32_t flags);
    uint64_t (*get_timestamp)(uintptr_t screen, uintptr_t context);
    uint32_t (*get_device_reset_status)(uintptr_t screen, uintptr_t context);
    uintptr_t (*create_sampler_view)(uintptr_t screen, uintptr_t context, uintptr_t read, struct wc_flat_pipe_sampler_view state);
    uint8_t (*sampler_view_destroy)(uintptr_t screen, uintptr_t context, uintptr_t object);
    void (*set_sampler_views)(uintptr_t screen, uintptr_t context, int32_t shader, uint32_t start_slot, uint32_t unbind, const uintptr_t *keys, uintptr_t count, uint8_t given);
    void (*set_framebuffer_state)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_framebuffer_state state);
    uintptr_t (*create_vs_state)(uintptr_t screen, uintptr_t context, struct nir_shader *program, struct wc_flat_pipe_shader_state state);
    void (*bind_vs_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    void (*delete_vs_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    uintptr_t (*create_fs_state)(uintptr_t screen, uintptr_t context, struct nir_shader *program, struct wc_flat_pipe_shader_state state);
    void (*bind_fs_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    void (*delete_fs_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    uintptr_t (*create_gs_state)(uintptr_t screen, uintptr_t context, struct nir_shader *program, struct wc_flat_pipe_shader_state state);
    void (*bind_gs_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    void (*delete_gs_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    uintptr_t (*create_tcs_state)(uintptr_t screen, uintptr_t context, struct nir_shader *program, struct wc_flat_pipe_shader_state state);
    void (*bind_tcs_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    void (*delete_tcs_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    uintptr_t (*create_tes_state)(uintptr_t screen, uintptr_t context, struct nir_shader *program, struct wc_flat_pipe_shader_state state);
    void (*bind_tes_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    void (*delete_tes_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    uintptr_t (*create_compute_state)(uintptr_t screen, uintptr_t context, struct nir_shader *program, struct wc_flat_pipe_compute_state state);
    void (*bind_compute_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    void (*delete_compute_state)(uintptr_t screen, uintptr_t context, uintptr_t state);
    uintptr_t (*create_stream_output_target)(uintptr_t screen, uintptr_t context, uintptr_t read, uint32_t buffer_offset, uint32_t buffer_size);
    uint8_t (*stream_output_target_destroy)(uintptr_t screen, uintptr_t context, uintptr_t object);
    void (*set_stream_output_targets)(uintptr_t screen, uintptr_t context, const uintptr_t *keys, const uint32_t *offsets, uintptr_t count, uint32_t output_prim);
    void (*draw_vbo)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_draw_info info, uint32_t drawid_offset, uint8_t indirect_given, struct wc_flat_pipe_draw_indirect_info indirect, const struct wc_flat_pipe_draw_start_count_bias *draws, uintptr_t num_draws, const uint8_t *indices, uintptr_t index_bytes);
    void (*blit)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_blit_info state);
    void (*resource_copy_region)(uintptr_t screen, uintptr_t context, uintptr_t dst, uint32_t dst_level, uint32_t dstx, uint32_t dsty, uint32_t dstz, uintptr_t src, uint32_t src_level, struct wc_flat_pipe_box src_box);
    void (*flush_resource)(uintptr_t screen, uintptr_t context, uintptr_t resource);
    void (*buffer_subdata)(uintptr_t screen, uintptr_t context, uintptr_t resource, uint32_t usage, uint32_t offset, const uint8_t *data, uintptr_t size);
    uintptr_t (*create_query)(uintptr_t screen, uintptr_t context, uint32_t query_type, uint32_t index);
    void (*destroy_query)(uintptr_t screen, uintptr_t context, uintptr_t query);
    uint8_t (*begin_query)(uintptr_t screen, uintptr_t context, uintptr_t query);
    uint8_t (*end_query)(uintptr_t screen, uintptr_t context, uintptr_t query);
    uint8_t (*get_query_result)(uintptr_t screen, uintptr_t context, uintptr_t query, uint8_t wait, uint8_t *result, uintptr_t length);
    void (*render_condition)(uintptr_t screen, uintptr_t context, uintptr_t query, uint8_t condition, uint32_t mode);
    uintptr_t (*flush)(uintptr_t screen, uintptr_t context, uint8_t wanted, uint32_t flags);
    void (*fence_reference)(uintptr_t screen, uintptr_t context, uintptr_t fence);
    uint8_t (*fence_finish)(uintptr_t screen, uintptr_t context, uintptr_t fence, uint64_t timeout);
    void (*flush_frontbuffer)(uintptr_t screen, uintptr_t context, uintptr_t ctx, uintptr_t resource, uint32_t level, uint32_t layer, uint64_t winsys_drawable_handle, const struct wc_flat_pipe_box *subbox, uintptr_t nboxes);
    void (*texture_subdata)(uintptr_t screen, uintptr_t context, uintptr_t resource, uint32_t level, uint32_t usage, struct wc_flat_pipe_box area, const uint8_t *data, uintptr_t data_length, uint32_t stride, uint64_t layer_stride);
    uint8_t (*generate_mipmap)(uintptr_t screen, uintptr_t context, uintptr_t resource, uint32_t format, uint32_t base_level, uint32_t last_level, uint32_t first_layer, uint32_t last_layer);
    void (*clear)(uintptr_t screen, uintptr_t context, uint32_t buffers, uint32_t color_clear_mask, uint8_t stencil_clear_mask, uint8_t scissor_state_given, struct wc_flat_pipe_scissor_state scissor_state, uint32_t color0, uint32_t color1, uint32_t color2, uint32_t color3, double depth, uint32_t stencil);
    void (*clear_render_target)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_surface dst, uint32_t color0, uint32_t color1, uint32_t color2, uint32_t color3, uint32_t dstx, uint32_t dsty, uint32_t width, uint32_t height, uint8_t render_condition_enabled);
    void (*clear_depth_stencil)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_surface dst, uint32_t clear_flags, double depth, uint32_t stencil, uint32_t dstx, uint32_t dsty, uint32_t width, uint32_t height, uint8_t render_condition_enabled);
    void (*launch_grid)(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_grid_info info);
    void (*set_vertex_buffers)(uintptr_t screen, uintptr_t context, const struct wc_flat_pipe_vertex_buffer *buffers, uintptr_t count);
    void (*set_shader_buffers)(uintptr_t screen, uintptr_t context, int32_t shader, uint32_t start_slot, uint32_t count, uint8_t buffers_given, const struct wc_flat_pipe_shader_buffer *buffers, uint32_t writable_bitmask);
    void (*set_shader_images)(uintptr_t screen, uintptr_t context, int32_t shader, uint32_t start_slot, uint32_t count, uint32_t unbind_num_trailing_slots, uint8_t images_given, const struct wc_flat_pipe_image_view *images);
    void (*set_constant_buffer)(uintptr_t screen, uintptr_t context, int32_t shader, uint32_t index, uint8_t buf_given, struct wc_flat_pipe_constant_buffer buf, const uint8_t *buf_user_buffer, uintptr_t buf_user_buffer_length);
    struct wc_lent (*buffer_map)(uintptr_t screen, uintptr_t context, uintptr_t resource, uint32_t level, uint32_t usage, struct wc_flat_pipe_box box);
    uint8_t (*buffer_unmap)(uintptr_t screen, uintptr_t context, uintptr_t mapping, const uint8_t *written, uintptr_t length);
    struct wc_lent (*transfer_map)(uintptr_t screen, uintptr_t context, uintptr_t resource, uint32_t level, uint32_t usage, struct wc_flat_pipe_box box);
    uint8_t (*transfer_unmap)(uintptr_t screen, uintptr_t context, uintptr_t mapping, const uint8_t *written, uintptr_t length);
    void (*transfer_flush_region)(uintptr_t screen, uintptr_t context, uintptr_t mapping, const uint8_t *written, uintptr_t length, struct wc_flat_pipe_box box);
    struct wc_flat_pipe_shader_caps (*shader_caps)(uintptr_t screen, uintptr_t context, int32_t stage);
    struct wc_flat_pipe_caps (*caps)(uintptr_t screen, uintptr_t context, uint32_t constant_buffer0_size, uint8_t hardware_select);
    struct wc_flat_pipe_compute_caps (*compute_caps)(uintptr_t screen, uintptr_t context);
    uint8_t (*mapped_bytes)(uintptr_t screen, uintptr_t context, uintptr_t mapping, uint8_t *bytes, uintptr_t length);
};

/* serve.c's: the address of a screen served through `table` under `key`; 0 where C could not allocate it. */
uintptr_t wc_screen_create(uintptr_t key, const struct wc_table *table);

#endif
