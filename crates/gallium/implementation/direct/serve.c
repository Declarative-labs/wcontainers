/* Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit. */
/* The serving glue's first slice: one trampoline per pointer, flattening what Mesa passes and calling Rust's table
 * by value; C frees what it allocated only when Rust answers that it was live. */
#include <stdatomic.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "pipe/p_context.h"
#include "pipe/p_defines.h"
#include "pipe/p_screen.h"
#include "pipe/p_state.h"
#include "compiler/nir/nir.h"
#include "util/ralloc.h"
#include "util/u_sample_positions.h"
#include "util/format/u_format.h"

#include "flat.h"

/* The most bytes of a name kept (serve.rs BYTES), and the bytes Rust gives (serve.rs `Bytes`). */
#define WC_BYTES 256

struct wc_bytes {
    uint8_t bytes[WC_BYTES];
};

/* The allocation a test asked refused (wc_gallium_refuse_allocation), counted down to it on this thread; negative for none.
 * Every allocation of serve.c goes through wc_calloc. */
static _Thread_local int64_t wc_refused_allocation = -1;

/* The count and the size the refused allocation asked for on this thread, so a test can state the length asked in full;
 * the count 0 from the test's last ask until one is refused (so their product is 0). */
static _Thread_local size_t wc_refused_count;
static _Thread_local size_t wc_refused_size;

void wc_gallium_refuse_allocation(int64_t count);
size_t wc_gallium_refused_count(void);
size_t wc_gallium_refused_size(void);

/* Asks for serve.c's allocation `count` from now on this thread (0: the next) to be refused and the others made; a
 * negative count refuses none. Either way no allocation has been refused since. */
void wc_gallium_refuse_allocation(int64_t count)
{
    wc_refused_allocation = count;
    wc_refused_count = 0;
}

/* The count the allocation refused since the last ask asked for; 0 for none. */
size_t wc_gallium_refused_count(void)
{
    return wc_refused_count;
}

/* The size of each of that count. */
size_t wc_gallium_refused_size(void)
{
    return wc_refused_size;
}

static void *wc_calloc(size_t count, size_t size)
{
    if (wc_refused_allocation >= 0 && wc_refused_allocation-- == 0) {
        wc_refused_count = count;
        wc_refused_size = size;
        return NULL;
    }
    return calloc(count, size);
}

/* The indices draw_vbo copies are at most 4 bytes (the largest index size) times the largest end of a draw (2^32 - 1). */
_Static_assert(SIZE_MAX / 4 >= UINT32_MAX, "draw_vbo's length of user indices fits a size_t");
/* Its list is at most 2^32 - 1 draws (a count of 32 bits) of its flat draw each. */
_Static_assert(SIZE_MAX / sizeof(struct wc_flat_pipe_draw_start_count_bias) >= UINT32_MAX, "draw_vbo's list of draws fits a size_t");

/* One object of C's that a screen holds (a context, a resource): in the screen's list until let go of, and freed at the
 * screen's end if Mesa left it behind. `whole` is the allocation it is in. */
struct wc_link {
    struct wc_link *prev;
    struct wc_link *next;
    void *whole;
};

/* Mesa's `pipe_resource` as serve.c makes it, and the key of the implementation's object. */
struct wc_resource {
    struct pipe_resource base;
    uintptr_t key;
    struct wc_link link;
};

/* The key C keeps beside Mesa's `pipe_resource` (flat.c names the object by it); 0 for none. */
uintptr_t wc_key_of_resource(const struct pipe_resource *object)
{
    return object ? ((const struct wc_resource *)object)->key : 0;
}

/* Mesa's `pipe_sampler_view` as serve.c makes it, and the key of the implementation's object. */
struct wc_sampler_view {
    struct pipe_sampler_view base;
    uintptr_t key;
    struct wc_link link;
};

/* Mesa's `pipe_stream_output_target` as serve.c makes it, and the key of the implementation's object. */
struct wc_stream_output_target {
    struct pipe_stream_output_target base;
    uintptr_t key;
    struct wc_link link;
};

/* The key C keeps beside Mesa's `pipe_stream_output_target` (flat.c names the object by it); 0 for none. */
uintptr_t wc_key_of_stream_output_target(const struct pipe_stream_output_target *object)
{
    return object ? ((const struct wc_stream_output_target *)object)->key : 0;
}

/* A fence as made here: Mesa's pipe_fence_handle is the driver's own type, so this is it. Mesa's count of it (kept
 * as fence_reference keeps it, atomically) and the key of the glue's handle of the implementation's fence. */
struct wc_fence {
    int32_t count;
    uintptr_t key;
    struct wc_link link;
};

/* Rust's table (serve.rs `Table`, the same order). */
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
    void (*set_constant_buffer)(uintptr_t screen, uintptr_t context, int32_t shader, uint32_t index, uint8_t buf_given, struct wc_flat_pipe_constant_buffer buf, const uint8_t *buf_user_buffer, uintptr_t buf_user_buffer_length);
    struct wc_flat_pipe_shader_caps (*shader_caps)(uintptr_t screen, uintptr_t context, int32_t stage);
    struct wc_flat_pipe_caps (*caps)(uintptr_t screen, uintptr_t context, uint32_t constant_buffer0_size, uint8_t hardware_select);
    struct wc_flat_pipe_compute_caps (*compute_caps)(uintptr_t screen, uintptr_t context);
};

struct wc_screen {
    struct pipe_screen base;
    uintptr_t key;
    const struct wc_table *table;
    /* What the screen holds of C's (its list's first and last), and the lock of that list alone, held while a link is
     * put in or taken out, never while code of either side runs. */
    struct wc_link held;
    atomic_flag held_lock;
    /* The names, in the table's order (get_name, get_vendor, get_device_vendor). */
    char names[3][WC_BYTES + 1];
};

struct wc_context {
    struct pipe_context base;
    uintptr_t key;
    struct wc_screen *screen;
    struct wc_link link;
};

static void wc_context_pointers(struct pipe_context *pipe);
uintptr_t wc_screen_create(uintptr_t key, const struct wc_table *table);
size_t wc_table_size(void);

/* Bytes Rust gave, copied into `kept` (WC_BYTES + 1 bytes, zero, so the text ends there at the latest). */
static void wc_bytes_kept(const struct wc_bytes given, char *kept)
{
    memcpy(kept, given.bytes, WC_BYTES);
}

static void wc_held_lock(struct wc_screen *s)
{
    while (atomic_flag_test_and_set_explicit(&s->held_lock, memory_order_acquire))
        ;
}

static void wc_held_unlock(struct wc_screen *s)
{
    atomic_flag_clear_explicit(&s->held_lock, memory_order_release);
}

/* Puts `link`, of the allocation `whole`, in the screen's list. */
static void wc_hold(struct wc_screen *s, struct wc_link *link, void *whole)
{
    link->whole = whole;
    wc_held_lock(s);
    link->prev = &s->held;
    link->next = s->held.next;
    s->held.next->prev = link;
    s->held.next = link;
    wc_held_unlock(s);
}

/* Takes `link` out of the screen's list and frees its allocation. */
static void wc_let_go(struct wc_screen *s, struct wc_link *link)
{
    wc_held_lock(s);
    link->prev->next = link->next;
    link->next->prev = link->prev;
    wc_held_unlock(s);
    free(link->whole);
}

/* How many objects of C's the screen at `address` holds (for the tests: one let go of is held no longer). */
size_t wc_gallium_held(uintptr_t address);

size_t wc_gallium_held(uintptr_t address)
{
    struct wc_screen *s = (struct wc_screen *)address;
    size_t count = 0;
    wc_held_lock(s);
    for (const struct wc_link *link = s->held.next; link != &s->held; link = link->next)
        count++;
    wc_held_unlock(s);
    return count;
}

/* Frees everything the screen still holds (what Mesa left behind), at its end. */
static void wc_let_go_all(struct wc_screen *s)
{
    while (s->held.next != &s->held)
        wc_let_go(s, s->held.next);
}

static struct pipe_context *wc_context_create(struct pipe_screen *screen, void *priv, unsigned flags);
static void wc_screen_destroy(struct pipe_screen *screen);
static void wc_context_destroy(struct pipe_context *pipe);
static const char *wc_get_name(struct pipe_screen *screen);
static const char *wc_get_vendor(struct pipe_screen *screen);
static const char *wc_get_device_vendor(struct pipe_screen *screen);
static bool wc_is_format_supported(struct pipe_screen *screen, enum pipe_format format, enum pipe_texture_target target, unsigned sample_count, unsigned storage_sample_count, unsigned bindings);
static struct pipe_resource *wc_resource_create(struct pipe_screen *screen, const struct pipe_resource *templat);
static void wc_resource_destroy(struct pipe_screen *screen, struct pipe_resource *object);
static void *wc_create_blend_state(struct pipe_context *pipe, const struct pipe_blend_state *state);
static void wc_bind_blend_state(struct pipe_context *pipe, void *state);
static void wc_delete_blend_state(struct pipe_context *pipe, void *state);
static void *wc_create_depth_stencil_alpha_state(struct pipe_context *pipe, const struct pipe_depth_stencil_alpha_state *state);
static void wc_bind_depth_stencil_alpha_state(struct pipe_context *pipe, void *state);
static void wc_delete_depth_stencil_alpha_state(struct pipe_context *pipe, void *state);
static void *wc_create_rasterizer_state(struct pipe_context *pipe, const struct pipe_rasterizer_state *state);
static void wc_bind_rasterizer_state(struct pipe_context *pipe, void *state);
static void wc_delete_rasterizer_state(struct pipe_context *pipe, void *state);
static void *wc_create_sampler_state(struct pipe_context *pipe, const struct pipe_sampler_state *state);
static void wc_bind_sampler_states(struct pipe_context *pipe, mesa_shader_stage shader, unsigned start_slot, unsigned count, void **states);
static void wc_delete_sampler_state(struct pipe_context *pipe, void *state);
static void *wc_create_vertex_elements_state(struct pipe_context *pipe, unsigned count, const struct pipe_vertex_element *elements);
static void wc_bind_vertex_elements_state(struct pipe_context *pipe, void *state);
static void wc_delete_vertex_elements_state(struct pipe_context *pipe, void *state);
static void wc_set_blend_color(struct pipe_context *pipe, const struct pipe_blend_color *state);
static void wc_set_stencil_ref(struct pipe_context *pipe, const struct pipe_stencil_ref state);
static void wc_set_clip_state(struct pipe_context *pipe, const struct pipe_clip_state *state);
static void wc_set_polygon_stipple(struct pipe_context *pipe, const struct pipe_poly_stipple *state);
static void wc_set_scissor_states(struct pipe_context *pipe, unsigned start_slot, unsigned count, const struct pipe_scissor_state *states);
static void wc_set_viewport_states(struct pipe_context *pipe, unsigned start_slot, unsigned count, const struct pipe_viewport_state *states);
static void wc_set_sample_mask(struct pipe_context *pipe, unsigned sample_mask);
static void wc_set_patch_vertices(struct pipe_context *pipe, uint8_t patch_vertices);
static void wc_set_active_query_state(struct pipe_context *pipe, bool enable);
static void wc_texture_barrier(struct pipe_context *pipe, unsigned flags);
static void wc_memory_barrier(struct pipe_context *pipe, unsigned flags);
static uint64_t wc_get_timestamp(struct pipe_context *pipe);
static enum pipe_reset_status wc_get_device_reset_status(struct pipe_context *pipe);
static struct pipe_sampler_view *wc_create_sampler_view(struct pipe_context *pipe, struct pipe_resource *read, const struct pipe_sampler_view *templat);
static void wc_sampler_view_destroy(struct pipe_context *pipe, struct pipe_sampler_view *object);
static void wc_sampler_view_release(struct pipe_context *pipe, struct pipe_sampler_view *object);
static void wc_resource_release(struct pipe_context *pipe, struct pipe_resource *object);
static void wc_set_sampler_views(struct pipe_context *pipe, mesa_shader_stage shader, unsigned start_slot, unsigned count, unsigned unbind, struct pipe_sampler_view **objects);
static void wc_set_framebuffer_state(struct pipe_context *pipe, const struct pipe_framebuffer_state *state);
static void *wc_create_vs_state(struct pipe_context *pipe, const struct pipe_shader_state *state);
static void wc_bind_vs_state(struct pipe_context *pipe, void *state);
static void wc_delete_vs_state(struct pipe_context *pipe, void *state);
static void *wc_create_fs_state(struct pipe_context *pipe, const struct pipe_shader_state *state);
static void wc_bind_fs_state(struct pipe_context *pipe, void *state);
static void wc_delete_fs_state(struct pipe_context *pipe, void *state);
static void *wc_create_gs_state(struct pipe_context *pipe, const struct pipe_shader_state *state);
static void wc_bind_gs_state(struct pipe_context *pipe, void *state);
static void wc_delete_gs_state(struct pipe_context *pipe, void *state);
static void *wc_create_tcs_state(struct pipe_context *pipe, const struct pipe_shader_state *state);
static void wc_bind_tcs_state(struct pipe_context *pipe, void *state);
static void wc_delete_tcs_state(struct pipe_context *pipe, void *state);
static void *wc_create_tes_state(struct pipe_context *pipe, const struct pipe_shader_state *state);
static void wc_bind_tes_state(struct pipe_context *pipe, void *state);
static void wc_delete_tes_state(struct pipe_context *pipe, void *state);
static void *wc_create_compute_state(struct pipe_context *pipe, const struct pipe_compute_state *state);
static void wc_bind_compute_state(struct pipe_context *pipe, void *state);
static void wc_delete_compute_state(struct pipe_context *pipe, void *state);
static struct pipe_stream_output_target *wc_create_stream_output_target(struct pipe_context *pipe, struct pipe_resource *read, unsigned buffer_offset, unsigned buffer_size);
static void wc_stream_output_target_destroy(struct pipe_context *pipe, struct pipe_stream_output_target *object);
static void wc_set_stream_output_targets(struct pipe_context *pipe, unsigned count, struct pipe_stream_output_target **objects, const unsigned *offsets, enum mesa_prim output_prim);
static void wc_draw_vbo(struct pipe_context *pipe, const struct pipe_draw_info *info, unsigned drawid_offset, const struct pipe_draw_indirect_info *indirect, const struct pipe_draw_start_count_bias *draws, unsigned num_draws);
static void wc_blit(struct pipe_context *pipe, const struct pipe_blit_info *state);
static void wc_resource_copy_region(struct pipe_context *pipe, struct pipe_resource *dst, unsigned dst_level, unsigned dstx, unsigned dsty, unsigned dstz, struct pipe_resource *src, unsigned src_level, const struct pipe_box *src_box);
static void wc_flush_resource(struct pipe_context *pipe, struct pipe_resource *resource);
static void wc_buffer_subdata(struct pipe_context *pipe, struct pipe_resource *resource, unsigned usage, unsigned offset, unsigned size, const void *data);
static struct pipe_query *wc_create_query(struct pipe_context *pipe, unsigned query_type, unsigned index);
static void wc_destroy_query(struct pipe_context *pipe, struct pipe_query *q);
static bool wc_begin_query(struct pipe_context *pipe, struct pipe_query *q);
static bool wc_end_query(struct pipe_context *pipe, struct pipe_query *q);
static bool wc_get_query_result(struct pipe_context *pipe, struct pipe_query *q, bool wait, union pipe_query_result *result);
static void wc_render_condition(struct pipe_context *pipe, struct pipe_query *query, bool condition, enum pipe_render_cond_flag mode);
static void wc_flush(struct pipe_context *pipe, struct pipe_fence_handle **fence, unsigned flags);
static void wc_fence_reference(struct pipe_screen *screen, struct pipe_fence_handle **ptr, struct pipe_fence_handle *fence);
static bool wc_fence_finish(struct pipe_screen *screen, struct pipe_context *ctx, struct pipe_fence_handle *fence, uint64_t timeout);
static void wc_flush_frontbuffer(struct pipe_screen *screen, struct pipe_context *ctx, struct pipe_resource *resource, unsigned level, unsigned layer, void *winsys_drawable_handle, unsigned nboxes, struct pipe_box *subbox);
static void wc_texture_subdata(struct pipe_context *pipe, struct pipe_resource *resource, unsigned level, unsigned usage, const struct pipe_box *area, const void *data, unsigned stride, uintptr_t layer_stride);
static bool wc_generate_mipmap(struct pipe_context *pipe, struct pipe_resource *resource, enum pipe_format format, unsigned base_level, unsigned last_level, unsigned first_layer, unsigned last_layer);
static void wc_clear(struct pipe_context *pipe, unsigned buffers, unsigned color_clear_mask, uint8_t stencil_clear_mask, const struct pipe_scissor_state *scissor_state, const union pipe_color_union *color, double depth, unsigned stencil);
static void wc_clear_render_target(struct pipe_context *pipe, struct pipe_surface *dst, const union pipe_color_union *color, unsigned dstx, unsigned dsty, unsigned width, unsigned height, bool render_condition_enabled);
static void wc_clear_depth_stencil(struct pipe_context *pipe, struct pipe_surface *dst, unsigned clear_flags, double depth, unsigned stencil, unsigned dstx, unsigned dsty, unsigned width, unsigned height, bool render_condition_enabled);
static void wc_launch_grid(struct pipe_context *pipe, const struct pipe_grid_info *info);
static void wc_set_vertex_buffers(struct pipe_context *pipe, unsigned count, const struct pipe_vertex_buffer *buffers);
static void wc_set_shader_buffers(struct pipe_context *pipe, mesa_shader_stage shader, unsigned start_slot, unsigned count, const struct pipe_shader_buffer *buffers, unsigned writable_bitmask);
static void wc_set_constant_buffer(struct pipe_context *pipe, mesa_shader_stage shader, unsigned index, const struct pipe_constant_buffer *buf);

/* Mesa's count of a Resource one more: a reference an object of C's holds. */
static void wc_resource_reference(struct pipe_resource *object)
{
    __atomic_add_fetch(&object->reference.count, 1, __ATOMIC_ACQ_REL);
}

/* Mesa's count of a Resource one less; at zero it is let go of as Mesa's last reference does. */
static void wc_resource_unreference(struct pipe_screen *owner, struct pipe_resource *object)
{
    if (__atomic_sub_fetch(&object->reference.count, 1, __ATOMIC_ACQ_REL) == 0)
        wc_resource_destroy(owner, object);
}

/* Mesa's count of a SamplerView one less; at zero it is let go of as Mesa's last reference does. */
static void wc_sampler_view_unreference(struct pipe_context *owner, struct pipe_sampler_view *object)
{
    if (--object->reference.count == 0)
        wc_sampler_view_destroy(owner, object);
}

static struct pipe_context *wc_context_create(struct pipe_screen *screen, void *priv, unsigned flags)
{
    struct wc_screen *s = (struct wc_screen *)screen;
    /* C's context first: once the implementation has made one, nothing can fail before C holds it. */
    struct wc_context *c = wc_calloc(1, sizeof *c);
    if (!c)
        return NULL;
    const uintptr_t key = s->table->context_create(s->key, 0, (uintptr_t)priv, flags);
    if (!key) {
        free(c);
        return NULL;
    }
    c->key = key;
    c->screen = s;
    c->base.screen = screen;
    c->base.priv = priv;
    wc_context_pointers(&c->base);
    wc_hold(s, &c->link, c);
    return &c->base;
}

static void wc_screen_destroy(struct pipe_screen *screen)
{
    struct wc_screen *s = (struct wc_screen *)screen;
    /* The table is Rust's and ends with the screen: nothing of it is read after the call. */
    if (s->table->screen_destroy(s->key, 0)) {
        wc_let_go_all(s);
        free(s);
    }
}

static void wc_context_destroy(struct pipe_context *pipe)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (c->screen->table->context_destroy(c->screen->key, c->key))
        wc_let_go(c->screen, &c->link);
}

static const char *wc_get_name(struct pipe_screen *screen)
{
    return ((struct wc_screen *)screen)->names[0];
}

static const char *wc_get_vendor(struct pipe_screen *screen)
{
    return ((struct wc_screen *)screen)->names[1];
}

static const char *wc_get_device_vendor(struct pipe_screen *screen)
{
    return ((struct wc_screen *)screen)->names[2];
}

static bool wc_is_format_supported(struct pipe_screen *screen, enum pipe_format format, enum pipe_texture_target target, unsigned sample_count, unsigned storage_sample_count, unsigned bindings)
{
    struct wc_screen *s = (struct wc_screen *)screen;
    return s->table->is_format_supported(s->key, 0, (uint32_t)format, (uint32_t)target, sample_count, storage_sample_count, bindings) != 0;
}

static struct pipe_resource *wc_resource_create(struct pipe_screen *screen, const struct pipe_resource *templat)
{
    struct wc_screen *s = (struct wc_screen *)screen;
    if (!templat)
        return NULL;
    /* C's object first: once the implementation has made one, nothing can fail before C holds it. */
    struct wc_resource *made = wc_calloc(1, sizeof *made);
    if (!made)
        return NULL;
    struct wc_flat_pipe_resource flat;
    wc_flat_pipe_resource_from(templat, &flat);
    const uintptr_t key = s->table->resource_create(s->key, 0, flat);
    if (!key) {
        free(made);
        return NULL;
    }
    made->base = *templat;
    made->base.reference.count = 1;
    made->base.screen = screen;
    made->base.next = NULL;
    made->base.clientptr_heap = NULL;
    made->key = key;
    wc_hold(s, &made->link, made);
    return &made->base;
}

static void wc_resource_destroy(struct pipe_screen *screen, struct pipe_resource *object)
{
    struct wc_screen *s = (struct wc_screen *)screen;
    if (!object)
        return;
    struct wc_resource *held = (struct wc_resource *)object;
    if (s->table->resource_destroy(s->key, 0, held->key))
        wc_let_go(s, &held->link);
}

static void *wc_create_blend_state(struct pipe_context *pipe, const struct pipe_blend_state *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!state)
        return NULL;
    struct wc_flat_pipe_blend_state flat;
    wc_flat_pipe_blend_state_from(state, &flat);
    return (void *)c->screen->table->create_blend_state(c->screen->key, c->key, flat);
}

static void wc_bind_blend_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->bind_blend_state(c->screen->key, c->key, (uintptr_t)state);
}

static void wc_delete_blend_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->delete_blend_state(c->screen->key, c->key, (uintptr_t)state);
}

static void *wc_create_depth_stencil_alpha_state(struct pipe_context *pipe, const struct pipe_depth_stencil_alpha_state *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!state)
        return NULL;
    struct wc_flat_pipe_depth_stencil_alpha_state flat;
    wc_flat_pipe_depth_stencil_alpha_state_from(state, &flat);
    return (void *)c->screen->table->create_depth_stencil_alpha_state(c->screen->key, c->key, flat);
}

static void wc_bind_depth_stencil_alpha_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->bind_depth_stencil_alpha_state(c->screen->key, c->key, (uintptr_t)state);
}

static void wc_delete_depth_stencil_alpha_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->delete_depth_stencil_alpha_state(c->screen->key, c->key, (uintptr_t)state);
}

static void *wc_create_rasterizer_state(struct pipe_context *pipe, const struct pipe_rasterizer_state *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!state)
        return NULL;
    struct wc_flat_pipe_rasterizer_state flat;
    wc_flat_pipe_rasterizer_state_from(state, &flat);
    return (void *)c->screen->table->create_rasterizer_state(c->screen->key, c->key, flat);
}

static void wc_bind_rasterizer_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->bind_rasterizer_state(c->screen->key, c->key, (uintptr_t)state);
}

static void wc_delete_rasterizer_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->delete_rasterizer_state(c->screen->key, c->key, (uintptr_t)state);
}

static void *wc_create_sampler_state(struct pipe_context *pipe, const struct pipe_sampler_state *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!state)
        return NULL;
    struct wc_flat_pipe_sampler_state flat;
    wc_flat_pipe_sampler_state_from(state, &flat);
    return (void *)c->screen->table->create_sampler_state(c->screen->key, c->key, flat);
}

static void wc_bind_sampler_states(struct pipe_context *pipe, mesa_shader_stage shader, unsigned start_slot, unsigned count, void **states)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (count > PIPE_MAX_SAMPLERS || start_slot > PIPE_MAX_SAMPLERS - count)
        return;
    uintptr_t keys[PIPE_MAX_SAMPLERS];
    for (unsigned i = 0; i < count; i++)
        keys[i] = states ? (uintptr_t)states[i] : 0;
    c->screen->table->bind_sampler_states(c->screen->key, c->key, (int32_t)shader, start_slot, keys, count);
}

static void wc_delete_sampler_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->delete_sampler_state(c->screen->key, c->key, (uintptr_t)state);
}

static void *wc_create_vertex_elements_state(struct pipe_context *pipe, unsigned count, const struct pipe_vertex_element *elements)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (count > PIPE_MAX_ATTRIBS || (count && !elements))
        return NULL;
    struct wc_flat_pipe_vertex_element copied[PIPE_MAX_ATTRIBS];
    for (unsigned i = 0; i < count; i++)
        wc_flat_pipe_vertex_element_from(&elements[i], &copied[i]);
    return (void *)c->screen->table->create_vertex_elements_state(c->screen->key, c->key, copied, count);
}

static void wc_bind_vertex_elements_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->bind_vertex_elements_state(c->screen->key, c->key, (uintptr_t)state);
}

static void wc_delete_vertex_elements_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->delete_vertex_elements_state(c->screen->key, c->key, (uintptr_t)state);
}

static void wc_set_blend_color(struct pipe_context *pipe, const struct pipe_blend_color *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!state)
        return;
    struct wc_flat_pipe_blend_color flat;
    wc_flat_pipe_blend_color_from(state, &flat);
    c->screen->table->set_blend_color(c->screen->key, c->key, flat);
}

static void wc_set_stencil_ref(struct pipe_context *pipe, const struct pipe_stencil_ref state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    struct wc_flat_pipe_stencil_ref flat;
    wc_flat_pipe_stencil_ref_from(&state, &flat);
    c->screen->table->set_stencil_ref(c->screen->key, c->key, flat);
}

static void wc_set_clip_state(struct pipe_context *pipe, const struct pipe_clip_state *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!state)
        return;
    struct wc_flat_pipe_clip_state flat;
    wc_flat_pipe_clip_state_from(state, &flat);
    c->screen->table->set_clip_state(c->screen->key, c->key, flat);
}

static void wc_set_polygon_stipple(struct pipe_context *pipe, const struct pipe_poly_stipple *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!state)
        return;
    struct wc_flat_pipe_poly_stipple flat;
    wc_flat_pipe_poly_stipple_from(state, &flat);
    c->screen->table->set_polygon_stipple(c->screen->key, c->key, flat);
}

static void wc_set_scissor_states(struct pipe_context *pipe, unsigned start_slot, unsigned count, const struct pipe_scissor_state *states)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (count > PIPE_MAX_VIEWPORTS || start_slot > PIPE_MAX_VIEWPORTS - count || (count && !states))
        return;
    struct wc_flat_pipe_scissor_state copied[PIPE_MAX_VIEWPORTS];
    for (unsigned i = 0; i < count; i++)
        wc_flat_pipe_scissor_state_from(&states[i], &copied[i]);
    c->screen->table->set_scissor_states(c->screen->key, c->key, start_slot, copied, count);
}

static void wc_set_viewport_states(struct pipe_context *pipe, unsigned start_slot, unsigned count, const struct pipe_viewport_state *states)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (count > PIPE_MAX_VIEWPORTS || start_slot > PIPE_MAX_VIEWPORTS - count || (count && !states))
        return;
    struct wc_flat_pipe_viewport_state copied[PIPE_MAX_VIEWPORTS];
    for (unsigned i = 0; i < count; i++)
        wc_flat_pipe_viewport_state_from(&states[i], &copied[i]);
    c->screen->table->set_viewport_states(c->screen->key, c->key, start_slot, copied, count);
}

static void wc_set_sample_mask(struct pipe_context *pipe, unsigned sample_mask)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->set_sample_mask(c->screen->key, c->key, (uint32_t)sample_mask);
}

static void wc_set_patch_vertices(struct pipe_context *pipe, uint8_t patch_vertices)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->set_patch_vertices(c->screen->key, c->key, (uint8_t)patch_vertices);
}

static void wc_set_active_query_state(struct pipe_context *pipe, bool enable)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->set_active_query_state(c->screen->key, c->key, (uint8_t)enable);
}

static void wc_texture_barrier(struct pipe_context *pipe, unsigned flags)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->texture_barrier(c->screen->key, c->key, (uint32_t)flags);
}

static void wc_memory_barrier(struct pipe_context *pipe, unsigned flags)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->memory_barrier(c->screen->key, c->key, (uint32_t)flags);
}

static uint64_t wc_get_timestamp(struct pipe_context *pipe)
{
    struct wc_context *c = (struct wc_context *)pipe;
    return (uint64_t)c->screen->table->get_timestamp(c->screen->key, c->key);
}

static enum pipe_reset_status wc_get_device_reset_status(struct pipe_context *pipe)
{
    struct wc_context *c = (struct wc_context *)pipe;
    return (enum pipe_reset_status)c->screen->table->get_device_reset_status(c->screen->key, c->key);
}

static struct pipe_sampler_view *wc_create_sampler_view(struct pipe_context *pipe, struct pipe_resource *read, const struct pipe_sampler_view *templat)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!read || !templat)
        return NULL;
    /* C's object first: once the implementation has made one, nothing can fail before C holds it. */
    struct wc_sampler_view *made = wc_calloc(1, sizeof *made);
    if (!made)
        return NULL;
    struct wc_flat_pipe_sampler_view flat;
    wc_flat_pipe_sampler_view_from(templat, &flat);
    const uintptr_t key = c->screen->table->create_sampler_view(c->screen->key, c->key, ((struct wc_resource *)read)->key, flat);
    if (!key) {
        free(made);
        return NULL;
    }
    made->base = *templat;
    made->base.reference.count = 1;
    wc_resource_reference(read);
    made->base.texture = read;
    made->base.context = pipe;
    made->key = key;
    wc_hold(c->screen, &made->link, made);
    return &made->base;
}

static void wc_sampler_view_destroy(struct pipe_context *pipe, struct pipe_sampler_view *object)
{
    struct wc_screen *s = ((struct wc_context *)pipe)->screen;
    if (!object)
        return;
    struct wc_sampler_view *held = (struct wc_sampler_view *)object;
    if (s->table->sampler_view_destroy(s->key, 0, held->key)) {
        struct pipe_resource *texture = held->base.texture;
        wc_let_go(s, &held->link);
        wc_resource_unreference(&s->base, texture);
    }
}

static void wc_sampler_view_release(struct pipe_context *pipe, struct pipe_sampler_view *object)
{
    if (object)
        wc_sampler_view_unreference(pipe, object);
}

static void wc_resource_release(struct pipe_context *pipe, struct pipe_resource *object)
{
    if (object)
        wc_resource_unreference(object->screen, object);
}

static void wc_set_sampler_views(struct pipe_context *pipe, mesa_shader_stage shader, unsigned start_slot, unsigned count, unsigned unbind, struct pipe_sampler_view **objects)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (count > PIPE_MAX_SHADER_SAMPLER_VIEWS || start_slot > PIPE_MAX_SHADER_SAMPLER_VIEWS - count || unbind > PIPE_MAX_SHADER_SAMPLER_VIEWS - count - start_slot)
        return;
    uintptr_t keys[PIPE_MAX_SHADER_SAMPLER_VIEWS];
    for (unsigned i = 0; i < count; i++)
        keys[i] = objects && objects[i] ? ((struct wc_sampler_view *)objects[i])->key : 0;
    c->screen->table->set_sampler_views(c->screen->key, c->key, (int32_t)shader, start_slot, unbind, keys, count, objects != NULL);
}

static void wc_set_framebuffer_state(struct pipe_context *pipe, const struct pipe_framebuffer_state *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!state)
        return;
    struct wc_flat_pipe_framebuffer_state flat;
    wc_flat_pipe_framebuffer_state_from(state, &flat);
    c->screen->table->set_framebuffer_state(c->screen->key, c->key, flat);
}

static void *wc_create_vs_state(struct pipe_context *pipe, const struct pipe_shader_state *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!state || state->type != PIPE_SHADER_IR_NIR)
        return NULL;
    struct nir_shader *program = state->ir.nir;
    if (!program)
        return NULL;
    if (program->info.stage != MESA_SHADER_VERTEX) {
        ralloc_free(program);
        return NULL;
    }
    struct wc_flat_pipe_shader_state flat;
    wc_flat_pipe_shader_state_from(state, &flat);
    return (void *)c->screen->table->create_vs_state(c->screen->key, c->key, program, flat);
}

static void wc_bind_vs_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->bind_vs_state(c->screen->key, c->key, (uintptr_t)state);
}

static void wc_delete_vs_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->delete_vs_state(c->screen->key, c->key, (uintptr_t)state);
}

static void *wc_create_fs_state(struct pipe_context *pipe, const struct pipe_shader_state *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!state || state->type != PIPE_SHADER_IR_NIR)
        return NULL;
    struct nir_shader *program = state->ir.nir;
    if (!program)
        return NULL;
    if (program->info.stage != MESA_SHADER_FRAGMENT) {
        ralloc_free(program);
        return NULL;
    }
    struct wc_flat_pipe_shader_state flat;
    wc_flat_pipe_shader_state_from(state, &flat);
    return (void *)c->screen->table->create_fs_state(c->screen->key, c->key, program, flat);
}

static void wc_bind_fs_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->bind_fs_state(c->screen->key, c->key, (uintptr_t)state);
}

static void wc_delete_fs_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->delete_fs_state(c->screen->key, c->key, (uintptr_t)state);
}

static void *wc_create_gs_state(struct pipe_context *pipe, const struct pipe_shader_state *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!state || state->type != PIPE_SHADER_IR_NIR)
        return NULL;
    struct nir_shader *program = state->ir.nir;
    if (!program)
        return NULL;
    if (program->info.stage != MESA_SHADER_GEOMETRY) {
        ralloc_free(program);
        return NULL;
    }
    struct wc_flat_pipe_shader_state flat;
    wc_flat_pipe_shader_state_from(state, &flat);
    return (void *)c->screen->table->create_gs_state(c->screen->key, c->key, program, flat);
}

static void wc_bind_gs_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->bind_gs_state(c->screen->key, c->key, (uintptr_t)state);
}

static void wc_delete_gs_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->delete_gs_state(c->screen->key, c->key, (uintptr_t)state);
}

static void *wc_create_tcs_state(struct pipe_context *pipe, const struct pipe_shader_state *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!state || state->type != PIPE_SHADER_IR_NIR)
        return NULL;
    struct nir_shader *program = state->ir.nir;
    if (!program)
        return NULL;
    if (program->info.stage != MESA_SHADER_TESS_CTRL) {
        ralloc_free(program);
        return NULL;
    }
    struct wc_flat_pipe_shader_state flat;
    wc_flat_pipe_shader_state_from(state, &flat);
    return (void *)c->screen->table->create_tcs_state(c->screen->key, c->key, program, flat);
}

static void wc_bind_tcs_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->bind_tcs_state(c->screen->key, c->key, (uintptr_t)state);
}

static void wc_delete_tcs_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->delete_tcs_state(c->screen->key, c->key, (uintptr_t)state);
}

static void *wc_create_tes_state(struct pipe_context *pipe, const struct pipe_shader_state *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!state || state->type != PIPE_SHADER_IR_NIR)
        return NULL;
    struct nir_shader *program = state->ir.nir;
    if (!program)
        return NULL;
    if (program->info.stage != MESA_SHADER_TESS_EVAL) {
        ralloc_free(program);
        return NULL;
    }
    struct wc_flat_pipe_shader_state flat;
    wc_flat_pipe_shader_state_from(state, &flat);
    return (void *)c->screen->table->create_tes_state(c->screen->key, c->key, program, flat);
}

static void wc_bind_tes_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->bind_tes_state(c->screen->key, c->key, (uintptr_t)state);
}

static void wc_delete_tes_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->delete_tes_state(c->screen->key, c->key, (uintptr_t)state);
}

static void *wc_create_compute_state(struct pipe_context *pipe, const struct pipe_compute_state *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!state || state->ir_type != PIPE_SHADER_IR_NIR)
        return NULL;
    struct nir_shader *program = (struct nir_shader *)state->prog;
    if (!program)
        return NULL;
    if (program->info.stage != MESA_SHADER_COMPUTE) {
        ralloc_free(program);
        return NULL;
    }
    struct wc_flat_pipe_compute_state flat;
    wc_flat_pipe_compute_state_from(state, &flat);
    return (void *)c->screen->table->create_compute_state(c->screen->key, c->key, program, flat);
}

static void wc_bind_compute_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->bind_compute_state(c->screen->key, c->key, (uintptr_t)state);
}

static void wc_delete_compute_state(struct pipe_context *pipe, void *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->delete_compute_state(c->screen->key, c->key, (uintptr_t)state);
}

static struct pipe_stream_output_target *wc_create_stream_output_target(struct pipe_context *pipe, struct pipe_resource *read, unsigned buffer_offset, unsigned buffer_size)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!read)
        return NULL;
    /* C's object first: once the implementation has made one, nothing can fail before C holds it. */
    struct wc_stream_output_target *made = wc_calloc(1, sizeof *made);
    if (!made)
        return NULL;
    const uintptr_t key = c->screen->table->create_stream_output_target(c->screen->key, c->key, ((struct wc_resource *)read)->key, buffer_offset, buffer_size);
    if (!key) {
        free(made);
        return NULL;
    }
    made->base.reference.count = 1;
    wc_resource_reference(read);
    made->base.buffer = read;
    made->base.context = pipe;
    made->base.buffer_offset = buffer_offset;
    made->base.buffer_size = buffer_size;
    made->key = key;
    wc_hold(c->screen, &made->link, made);
    return &made->base;
}

static void wc_stream_output_target_destroy(struct pipe_context *pipe, struct pipe_stream_output_target *object)
{
    struct wc_screen *s = ((struct wc_context *)pipe)->screen;
    if (!object)
        return;
    struct wc_stream_output_target *held = (struct wc_stream_output_target *)object;
    if (s->table->stream_output_target_destroy(s->key, 0, held->key)) {
        struct pipe_resource *buffer = held->base.buffer;
        wc_let_go(s, &held->link);
        wc_resource_unreference(&s->base, buffer);
    }
}

static void wc_set_stream_output_targets(struct pipe_context *pipe, unsigned count, struct pipe_stream_output_target **objects, const unsigned *offsets, enum mesa_prim output_prim)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (count > PIPE_MAX_SO_BUFFERS || (count && (!objects || !offsets)))
        return;
    uintptr_t keys[PIPE_MAX_SO_BUFFERS];
    uint32_t copied[PIPE_MAX_SO_BUFFERS];
    for (unsigned i = 0; i < count; i++) {
        keys[i] = objects[i] ? ((struct wc_stream_output_target *)objects[i])->key : 0;
        copied[i] = offsets[i];
    }
    c->screen->table->set_stream_output_targets(c->screen->key, c->key, keys, copied, count, (uint32_t)output_prim);
}

static void wc_draw_vbo(struct pipe_context *pipe, const struct pipe_draw_info *info, unsigned drawid_offset, const struct pipe_draw_indirect_info *indirect, const struct pipe_draw_start_count_bias *draws, unsigned num_draws)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!info || !draws || !num_draws)
        return;
    struct wc_flat_pipe_draw_info flat_info;
    wc_flat_pipe_draw_info_from(info, &flat_info);
    const unsigned size = flat_info.index_size;
    if (size != 0 && size != 1 && size != 2 && size != 4)
        return;
    if (flat_info.has_user_indices && !flat_info.index.user)
        return;
    struct wc_flat_pipe_draw_start_count_bias *flat_draws = wc_calloc(num_draws, sizeof *flat_draws);
    if (!flat_draws)
        return;
    uint32_t furthest = 0;
    for (unsigned i = 0; i < num_draws; i++) {
        wc_flat_pipe_draw_start_count_bias_from(&draws[i], &flat_draws[i]);
        uint32_t end;
        if (__builtin_add_overflow(flat_draws[i].start, flat_draws[i].count, &end)) {
            free(flat_draws);
            return;
        }
        if (end > furthest)
            furthest = end;
    }
    /* (At most 4 bytes times 2^32 - 1: no wrap in a size_t of 64 bits, which the static assertion above holds.) */
    const size_t index_bytes = flat_info.has_user_indices ? (size_t)furthest * size : 0;
    if (flat_info.has_user_indices && !index_bytes) {
        free(flat_draws);
        return;
    }
    uint8_t *indices = NULL;
    if (index_bytes) {
        indices = wc_calloc(index_bytes, 1);
        if (!indices) {
            free(flat_draws);
            return;
        }
        memcpy(indices, (const void *)flat_info.index.user, index_bytes);
    }
    /* (A direct draw's indirect copy is that of a structure of zeros: it names nothing.) */
    static const struct pipe_draw_indirect_info no_indirect;
    struct wc_flat_pipe_draw_indirect_info flat_indirect;
    wc_flat_pipe_draw_indirect_info_from(indirect ? indirect : &no_indirect, &flat_indirect);
    c->screen->table->draw_vbo(c->screen->key, c->key, flat_info, drawid_offset, indirect != NULL, flat_indirect, flat_draws, num_draws, indices, index_bytes);
    free(indices);
    free(flat_draws);
}

static void wc_blit(struct pipe_context *pipe, const struct pipe_blit_info *state)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!state)
        return;
    struct wc_flat_pipe_blit_info flat;
    wc_flat_pipe_blit_info_from(state, &flat);
    c->screen->table->blit(c->screen->key, c->key, flat);
}

static void wc_resource_copy_region(struct pipe_context *pipe, struct pipe_resource *dst, unsigned dst_level, unsigned dstx, unsigned dsty, unsigned dstz, struct pipe_resource *src, unsigned src_level, const struct pipe_box *src_box)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!dst || !src || !src_box)
        return;
    struct wc_flat_pipe_box flat_src_box;
    wc_flat_pipe_box_from(src_box, &flat_src_box);
    c->screen->table->resource_copy_region(c->screen->key, c->key, ((struct wc_resource *)dst)->key, dst_level, dstx, dsty, dstz, ((struct wc_resource *)src)->key, src_level, flat_src_box);
}

static void wc_flush_resource(struct pipe_context *pipe, struct pipe_resource *resource)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!resource)
        return;
    c->screen->table->flush_resource(c->screen->key, c->key, ((struct wc_resource *)resource)->key);
}

static void wc_buffer_subdata(struct pipe_context *pipe, struct pipe_resource *resource, unsigned usage, unsigned offset, unsigned size, const void *data)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!resource || (size && !data))
        return;
    uint8_t *copied_data = NULL;
    if (size) {
        copied_data = wc_calloc(size, 1);
        if (!copied_data)
            return;
        memcpy(copied_data, data, size);
    }
    c->screen->table->buffer_subdata(c->screen->key, c->key, ((struct wc_resource *)resource)->key, (uint32_t)usage, offset, copied_data, (uintptr_t)size);
    free(copied_data);
}

static struct pipe_query *wc_create_query(struct pipe_context *pipe, unsigned query_type, unsigned index)
{
    struct wc_context *c = (struct wc_context *)pipe;
    return (struct pipe_query *)c->screen->table->create_query(c->screen->key, c->key, query_type, index);
}

static void wc_destroy_query(struct pipe_context *pipe, struct pipe_query *q)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->destroy_query(c->screen->key, c->key, (uintptr_t)q);
}

static bool wc_begin_query(struct pipe_context *pipe, struct pipe_query *q)
{
    struct wc_context *c = (struct wc_context *)pipe;
    return c->screen->table->begin_query(c->screen->key, c->key, (uintptr_t)q) != 0;
}

static bool wc_end_query(struct pipe_context *pipe, struct pipe_query *q)
{
    struct wc_context *c = (struct wc_context *)pipe;
    return c->screen->table->end_query(c->screen->key, c->key, (uintptr_t)q) != 0;
}

static bool wc_get_query_result(struct pipe_context *pipe, struct pipe_query *q, bool wait, union pipe_query_result *result)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!result)
        return false;
    union pipe_query_result answer;
    if (!c->screen->table->get_query_result(c->screen->key, c->key, (uintptr_t)q, wait, (uint8_t *)&answer, sizeof answer))
        return false;
    *result = answer;
    return true;
}

static void wc_render_condition(struct pipe_context *pipe, struct pipe_query *query, bool condition, enum pipe_render_cond_flag mode)
{
    struct wc_context *c = (struct wc_context *)pipe;
    c->screen->table->render_condition(c->screen->key, c->key, (uintptr_t)query, condition, (uint32_t)mode);
}

static void wc_flush(struct pipe_context *pipe, struct pipe_fence_handle **fence, unsigned flags)
{
    struct wc_context *c = (struct wc_context *)pipe;
    struct wc_screen *s = c->screen;
    struct wc_fence *made = fence ? wc_calloc(1, sizeof *made) : NULL;
    const uintptr_t key = s->table->flush(s->key, c->key, made != NULL, (uint32_t)flags);
    if (!fence)
        return;
    wc_fence_reference(&s->base, fence, NULL);
    if (!key) {
        free(made);
        return;
    }
    made->count = 1;
    made->key = key;
    wc_hold(s, &made->link, made);
    *fence = (struct pipe_fence_handle *)made;
}

static void wc_fence_reference(struct pipe_screen *screen, struct pipe_fence_handle **ptr, struct pipe_fence_handle *fence)
{
    struct wc_screen *s = (struct wc_screen *)screen;
    if (!ptr)
        return;
    struct wc_fence *old = (struct wc_fence *)*ptr, *given = (struct wc_fence *)fence;
    if (given)
        __atomic_add_fetch(&given->count, 1, __ATOMIC_ACQ_REL);
    if (old && __atomic_sub_fetch(&old->count, 1, __ATOMIC_ACQ_REL) == 0) {
        s->table->fence_reference(s->key, 0, old->key);
        wc_let_go(s, &old->link);
    }
    *ptr = fence;
}

static bool wc_fence_finish(struct pipe_screen *screen, struct pipe_context *ctx, struct pipe_fence_handle *fence, uint64_t timeout)
{
    struct wc_screen *s = (struct wc_screen *)screen;
    if (!fence)
        return false;
    return s->table->fence_finish(s->key, ctx ? ((struct wc_context *)ctx)->key : 0, ((struct wc_fence *)fence)->key, timeout) != 0;
}

static void wc_flush_frontbuffer(struct pipe_screen *screen, struct pipe_context *ctx, struct pipe_resource *resource, unsigned level, unsigned layer, void *winsys_drawable_handle, unsigned nboxes, struct pipe_box *subbox)
{
    struct wc_screen *s = (struct wc_screen *)screen;
    if (!resource || (nboxes && !subbox))
        return;
    struct wc_flat_pipe_box *copied_subbox = NULL;
    if (nboxes) {
        copied_subbox = wc_calloc(nboxes, sizeof *copied_subbox);
        if (!copied_subbox)
            return;
        for (unsigned i = 0; i < nboxes; i++)
            wc_flat_pipe_box_from(&subbox[i], &copied_subbox[i]);
    }
    s->table->flush_frontbuffer(s->key, 0, ctx ? ((struct wc_context *)ctx)->key : 0, ((struct wc_resource *)resource)->key, level, layer, (uint64_t)(uintptr_t)winsys_drawable_handle, copied_subbox, (uintptr_t)nboxes);
    free(copied_subbox);
}

static void wc_texture_subdata(struct pipe_context *pipe, struct pipe_resource *resource, unsigned level, unsigned usage, const struct pipe_box *area, const void *data, unsigned stride, uintptr_t layer_stride)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!resource || !area)
        return;
    struct wc_flat_pipe_box flat_area;
    wc_flat_pipe_box_from(area, &flat_area);
    if ((unsigned)resource->format >= PIPE_FORMAT_COUNT)
        return;
    const struct util_format_description *data_format = util_format_description(resource->format);
    if (flat_area.width < 0 || flat_area.height < 0 || flat_area.depth < 0 || stride > INT32_MAX)
        return;
    _Static_assert(SIZE_MAX >= UINT64_MAX, "a length of 64 bits fits a size_t");
    uint64_t data_length = 0;
    if (flat_area.width && flat_area.height && flat_area.depth) {
        const uint64_t across = ((uint64_t)flat_area.width + data_format->block.width - 1) / data_format->block.width * (data_format->block.bits / 8 ? data_format->block.bits / 8 : 1);
        const uint64_t rows = ((uint64_t)flat_area.height + data_format->block.height - 1) / data_format->block.height;
        if (__builtin_mul_overflow((uint64_t)flat_area.depth - 1, (uint64_t)layer_stride, &data_length) || __builtin_add_overflow(data_length, (rows - 1) * (uint64_t)stride, &data_length) ||
            __builtin_add_overflow(data_length, across, &data_length))
            return;
    }
    if (data_length && !data)
        return;
    uint8_t *copied_data = NULL;
    if (data_length) {
        copied_data = wc_calloc((size_t)data_length, 1);
        if (!copied_data)
            return;
        memcpy(copied_data, data, (size_t)data_length);
    }
    c->screen->table->texture_subdata(c->screen->key, c->key, ((struct wc_resource *)resource)->key, level, (uint32_t)usage, flat_area, copied_data, (uintptr_t)data_length, (uint32_t)stride, (uint64_t)layer_stride);
    free(copied_data);
}

static bool wc_generate_mipmap(struct pipe_context *pipe, struct pipe_resource *resource, enum pipe_format format, unsigned base_level, unsigned last_level, unsigned first_layer, unsigned last_layer)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!resource)
        return false;
    const uint8_t answer = c->screen->table->generate_mipmap(c->screen->key, c->key, ((struct wc_resource *)resource)->key, (uint32_t)format, base_level, last_level, first_layer, last_layer);
    return answer == 2;
}

static void wc_clear(struct pipe_context *pipe, unsigned buffers, unsigned color_clear_mask, uint8_t stencil_clear_mask, const struct pipe_scissor_state *scissor_state, const union pipe_color_union *color, double depth, unsigned stencil)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!color)
        return;
    static const struct pipe_scissor_state no_scissor_state;
    struct wc_flat_pipe_scissor_state flat_scissor_state;
    wc_flat_pipe_scissor_state_from(scissor_state ? scissor_state : &no_scissor_state, &flat_scissor_state);
    c->screen->table->clear(c->screen->key, c->key, buffers, color_clear_mask, stencil_clear_mask, scissor_state != NULL, flat_scissor_state, color->ui[0], color->ui[1], color->ui[2], color->ui[3], depth, stencil);
}

static void wc_clear_render_target(struct pipe_context *pipe, struct pipe_surface *dst, const union pipe_color_union *color, unsigned dstx, unsigned dsty, unsigned width, unsigned height, bool render_condition_enabled)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!dst || !color)
        return;
    struct wc_flat_pipe_surface flat_dst;
    wc_flat_pipe_surface_from(dst, &flat_dst);
    c->screen->table->clear_render_target(c->screen->key, c->key, flat_dst, color->ui[0], color->ui[1], color->ui[2], color->ui[3], dstx, dsty, width, height, (uint8_t)render_condition_enabled);
}

static void wc_clear_depth_stencil(struct pipe_context *pipe, struct pipe_surface *dst, unsigned clear_flags, double depth, unsigned stencil, unsigned dstx, unsigned dsty, unsigned width, unsigned height, bool render_condition_enabled)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!dst)
        return;
    struct wc_flat_pipe_surface flat_dst;
    wc_flat_pipe_surface_from(dst, &flat_dst);
    c->screen->table->clear_depth_stencil(c->screen->key, c->key, flat_dst, clear_flags, depth, stencil, dstx, dsty, width, height, (uint8_t)render_condition_enabled);
}

static void wc_launch_grid(struct pipe_context *pipe, const struct pipe_grid_info *info)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if (!info)
        return;
    struct wc_flat_pipe_grid_info flat_info;
    wc_flat_pipe_grid_info_from(info, &flat_info);
    c->screen->table->launch_grid(c->screen->key, c->key, flat_info);
}

static void wc_set_vertex_buffers(struct pipe_context *pipe, unsigned count, const struct pipe_vertex_buffer *buffers)
{
    struct wc_context *c = (struct wc_context *)pipe;
    if ((count && !buffers))
        return;
    struct wc_flat_pipe_vertex_buffer *copied_buffers = NULL;
    if (count) {
        copied_buffers = wc_calloc(count, sizeof *copied_buffers);
        if (!copied_buffers)
            return;
        for (unsigned i = 0; i < count; i++)
            wc_flat_pipe_vertex_buffer_from(&buffers[i], &copied_buffers[i]);
    }
    c->screen->table->set_vertex_buffers(c->screen->key, c->key, copied_buffers, (uintptr_t)count);
    free(copied_buffers);
}

static void wc_set_shader_buffers(struct pipe_context *pipe, mesa_shader_stage shader, unsigned start_slot, unsigned count, const struct pipe_shader_buffer *buffers, unsigned writable_bitmask)
{
    struct wc_context *c = (struct wc_context *)pipe;
    struct wc_flat_pipe_shader_buffer *copied_buffers = NULL;
    if (buffers && count) {
        copied_buffers = wc_calloc(count, sizeof *copied_buffers);
        if (!copied_buffers)
            return;
        for (unsigned i = 0; i < count; i++)
            wc_flat_pipe_shader_buffer_from(&buffers[i], &copied_buffers[i]);
    }
    c->screen->table->set_shader_buffers(c->screen->key, c->key, (int32_t)shader, start_slot, count, buffers != NULL, copied_buffers, writable_bitmask);
    free(copied_buffers);
}

static void wc_set_constant_buffer(struct pipe_context *pipe, mesa_shader_stage shader, unsigned index, const struct pipe_constant_buffer *buf)
{
    struct wc_context *c = (struct wc_context *)pipe;
    static const struct pipe_constant_buffer no_buf;
    struct wc_flat_pipe_constant_buffer flat_buf;
    wc_flat_pipe_constant_buffer_from(buf ? buf : &no_buf, &flat_buf);
    const uintptr_t buf_user_buffer_length = flat_buf.user_buffer ? (uintptr_t)flat_buf.buffer_size : 0;
    uint8_t *copied_buf_user_buffer = NULL;
    if (buf_user_buffer_length) {
        copied_buf_user_buffer = wc_calloc(buf_user_buffer_length, 1);
        if (!copied_buf_user_buffer)
            return;
        memcpy(copied_buf_user_buffer, (const void *)flat_buf.user_buffer, buf_user_buffer_length);
    }
    c->screen->table->set_constant_buffer(c->screen->key, c->key, (int32_t)shader, index, buf != NULL, flat_buf, copied_buf_user_buffer, buf_user_buffer_length);
    free(copied_buf_user_buffer);
}

static void wc_context_pointers(struct pipe_context *pipe)
{
    pipe->destroy = wc_context_destroy;
    pipe->create_blend_state = wc_create_blend_state;
    pipe->bind_blend_state = wc_bind_blend_state;
    pipe->delete_blend_state = wc_delete_blend_state;
    pipe->create_depth_stencil_alpha_state = wc_create_depth_stencil_alpha_state;
    pipe->bind_depth_stencil_alpha_state = wc_bind_depth_stencil_alpha_state;
    pipe->delete_depth_stencil_alpha_state = wc_delete_depth_stencil_alpha_state;
    pipe->create_rasterizer_state = wc_create_rasterizer_state;
    pipe->bind_rasterizer_state = wc_bind_rasterizer_state;
    pipe->delete_rasterizer_state = wc_delete_rasterizer_state;
    pipe->create_sampler_state = wc_create_sampler_state;
    pipe->bind_sampler_states = wc_bind_sampler_states;
    pipe->delete_sampler_state = wc_delete_sampler_state;
    pipe->create_vertex_elements_state = wc_create_vertex_elements_state;
    pipe->bind_vertex_elements_state = wc_bind_vertex_elements_state;
    pipe->delete_vertex_elements_state = wc_delete_vertex_elements_state;
    pipe->set_blend_color = wc_set_blend_color;
    pipe->set_stencil_ref = wc_set_stencil_ref;
    pipe->set_clip_state = wc_set_clip_state;
    pipe->set_polygon_stipple = wc_set_polygon_stipple;
    pipe->set_scissor_states = wc_set_scissor_states;
    pipe->set_viewport_states = wc_set_viewport_states;
    pipe->set_sample_mask = wc_set_sample_mask;
    pipe->set_patch_vertices = wc_set_patch_vertices;
    pipe->set_active_query_state = wc_set_active_query_state;
    pipe->texture_barrier = wc_texture_barrier;
    pipe->memory_barrier = wc_memory_barrier;
    pipe->get_timestamp = wc_get_timestamp;
    pipe->get_device_reset_status = wc_get_device_reset_status;
    pipe->create_sampler_view = wc_create_sampler_view;
    pipe->sampler_view_destroy = wc_sampler_view_destroy;
    pipe->sampler_view_release = wc_sampler_view_release;
    pipe->resource_release = wc_resource_release;
    pipe->set_sampler_views = wc_set_sampler_views;
    pipe->set_framebuffer_state = wc_set_framebuffer_state;
    pipe->create_vs_state = wc_create_vs_state;
    pipe->bind_vs_state = wc_bind_vs_state;
    pipe->delete_vs_state = wc_delete_vs_state;
    pipe->create_fs_state = wc_create_fs_state;
    pipe->bind_fs_state = wc_bind_fs_state;
    pipe->delete_fs_state = wc_delete_fs_state;
    pipe->create_gs_state = wc_create_gs_state;
    pipe->bind_gs_state = wc_bind_gs_state;
    pipe->delete_gs_state = wc_delete_gs_state;
    pipe->create_tcs_state = wc_create_tcs_state;
    pipe->bind_tcs_state = wc_bind_tcs_state;
    pipe->delete_tcs_state = wc_delete_tcs_state;
    pipe->create_tes_state = wc_create_tes_state;
    pipe->bind_tes_state = wc_bind_tes_state;
    pipe->delete_tes_state = wc_delete_tes_state;
    pipe->create_compute_state = wc_create_compute_state;
    pipe->bind_compute_state = wc_bind_compute_state;
    pipe->delete_compute_state = wc_delete_compute_state;
    pipe->create_stream_output_target = wc_create_stream_output_target;
    pipe->stream_output_target_destroy = wc_stream_output_target_destroy;
    pipe->set_stream_output_targets = wc_set_stream_output_targets;
    pipe->draw_vbo = wc_draw_vbo;
    pipe->blit = wc_blit;
    pipe->resource_copy_region = wc_resource_copy_region;
    pipe->flush_resource = wc_flush_resource;
    pipe->buffer_subdata = wc_buffer_subdata;
    pipe->create_query = wc_create_query;
    pipe->destroy_query = wc_destroy_query;
    pipe->begin_query = wc_begin_query;
    pipe->end_query = wc_end_query;
    pipe->get_query_result = wc_get_query_result;
    pipe->render_condition = wc_render_condition;
    pipe->flush = wc_flush;
    pipe->texture_subdata = wc_texture_subdata;
    pipe->generate_mipmap = wc_generate_mipmap;
    pipe->clear = wc_clear;
    pipe->clear_render_target = wc_clear_render_target;
    pipe->clear_depth_stencil = wc_clear_depth_stencil;
    pipe->launch_grid = wc_launch_grid;
    pipe->set_vertex_buffers = wc_set_vertex_buffers;
    pipe->set_shader_buffers = wc_set_shader_buffers;
    pipe->set_constant_buffer = wc_set_constant_buffer;
    pipe->get_sample_position = u_default_get_sample_position;
}

uintptr_t wc_screen_create(uintptr_t key, const struct wc_table *table)
{
    struct wc_screen *s = wc_calloc(1, sizeof *s);
    if (!s)
        return 0;
    s->key = key;
    s->table = table;
    /* (The list's own prev is written as links come and go, and never read: zero.) */
    s->held.next = &s->held;
    atomic_flag_clear(&s->held_lock);
    struct pipe_screen *screen = &s->base;
    screen->context_create = wc_context_create;
    screen->destroy = wc_screen_destroy;
    screen->get_name = wc_get_name;
    screen->get_vendor = wc_get_vendor;
    screen->get_device_vendor = wc_get_device_vendor;
    screen->is_format_supported = wc_is_format_supported;
    screen->resource_create = wc_resource_create;
    screen->resource_destroy = wc_resource_destroy;
    screen->fence_reference = wc_fence_reference;
    screen->fence_finish = wc_fence_finish;
    screen->flush_frontbuffer = wc_flush_frontbuffer;
    for (int32_t stage = 0; stage < MESA_SHADER_MESH_STAGES; stage++) {
        const struct wc_flat_pipe_shader_caps flat = table->shader_caps(key, 0, stage);
        wc_flat_pipe_shader_caps_to(&flat, (struct pipe_shader_caps *)&screen->shader_caps[stage]);
    }
    const struct pipe_shader_caps *geometry = &screen->shader_caps[MESA_SHADER_GEOMETRY];
    const struct wc_flat_pipe_caps caps = table->caps(key, 0, screen->shader_caps[MESA_SHADER_FRAGMENT].max_const_buffer0_size, geometry->indirect_temp_addr && geometry->max_shader_buffers);
    wc_flat_pipe_caps_to(&caps, (struct pipe_caps *)&screen->caps);
    const struct wc_flat_pipe_compute_caps compute = table->compute_caps(key, 0);
    wc_flat_pipe_compute_caps_to(&compute, (struct pipe_compute_caps *)&screen->compute_caps);
    wc_bytes_kept(table->get_name(key, 0), s->names[0]);
    wc_bytes_kept(table->get_vendor(key, 0), s->names[1]);
    wc_bytes_kept(table->get_device_vendor(key, 0), s->names[2]);
    return (uintptr_t)screen;
}

/* The table's size, which the Rust side checks against its own. */
size_t wc_table_size(void)
{
    return sizeof(struct wc_table);
}
