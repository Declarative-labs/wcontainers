/* Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit. */
/* The hostile C caller of the serving glue's first slice: it calls a served screen's pointers as Mesa would, and as
 * Mesa never would (a key never handed out, a key of another kind, a state given back twice, no template, lists past
 * their bound). Each case returns 0 when what C sees holds; the Rust test (tests/served.rs) checks what reached the
 * implementation. Built with the direct crate's `hostile` feature only. */
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "pipe/p_context.h"
#include "pipe/p_defines.h"
#include "pipe/p_screen.h"
#include "pipe/p_state.h"
#include "compiler/nir/nir.h"
#include "util/blend.h"
#include "util/ralloc.h"
#include "util/u_screen.h"

int wc_caller_cases(void);
int wc_caller_case(uintptr_t address, int which);
int wc_caller_caps(uintptr_t address);
int wc_caller_two_screens(uintptr_t first, uintptr_t second);
int wc_caller_refused_context(uintptr_t address);
int wc_caller_left_behind(uintptr_t address);
int wc_caller_answers(uintptr_t address, const char *name, const char *vendor, const char *device_vendor, int supported, uint64_t timestamp, int status);
int wc_caller_leaks_now(void);
int wc_caller_resources(uintptr_t address);
int wc_caller_resource_elsewhere(uintptr_t first, uintptr_t second);
int wc_caller_refused_resource(uintptr_t address);
int wc_caller_refused_allocations(uintptr_t address);
int wc_caller_resource_churn(uintptr_t address, int rounds);
void wc_caller_screen_destroy(uintptr_t address);
int wc_caller_views(uintptr_t address);
int wc_caller_view_elsewhere(uintptr_t first, uintptr_t second);
int wc_caller_refused_view(uintptr_t address);
int wc_caller_refused_view_allocation(uintptr_t address);
uintptr_t wc_caller_resource(uintptr_t address);
int wc_caller_resource_count(uintptr_t resource);
void wc_caller_resource_let_go(uintptr_t address, uintptr_t resource);
int wc_caller_view_churn(uintptr_t address, uintptr_t resource, int rounds);
int wc_caller_views_kept(uintptr_t address);
int wc_caller_resource_release(uintptr_t first, uintptr_t second);
int wc_caller_framebuffer(uintptr_t first, uintptr_t second);
int wc_caller_blit(uintptr_t first, uintptr_t second);
int wc_caller_copy(uintptr_t first, uintptr_t second);
int wc_caller_mipmap(uintptr_t first, uintptr_t second, uint8_t *answers);
int wc_caller_clear(uintptr_t address);
int wc_caller_clear_surfaces(uintptr_t first, uintptr_t second);
int wc_caller_buffers(uintptr_t first, uintptr_t second);
int wc_caller_images(uintptr_t first, uintptr_t second);
int wc_caller_constant_buffers(uintptr_t first, uintptr_t second);
int wc_caller_frontbuffer(uintptr_t first, uintptr_t second);
int wc_caller_queries(uintptr_t first, uintptr_t second, int ready);
uintptr_t wc_caller_query_result_size(void);
void wc_caller_query_life(uintptr_t address);
int wc_caller_fences(uintptr_t first, uintptr_t second);
void wc_caller_fence_life(uintptr_t address);
int wc_caller_subdata(uintptr_t first, uintptr_t second);
int wc_caller_texture_subdata(uintptr_t first, uintptr_t second);
void wc_caller_scribble(void);
void wc_caller_subdata_client(uint8_t *into);
void wc_gallium_refuse_allocation(int64_t count);
int wc_caller_mixed_view(uintptr_t address);
uintptr_t wc_caller_context(uintptr_t address);
void wc_caller_context_destroy(uintptr_t context);
int wc_caller_slots(uintptr_t context, int call, uint32_t start, uint32_t count, uint32_t unbind);
uintptr_t wc_caller_program(int32_t stage);
void wc_caller_program_free(uintptr_t program);
uintptr_t wc_caller_program_create(uintptr_t context, int which, int given, uint32_t form, uintptr_t program, int filled, uint32_t num_outputs);
void wc_caller_program_bind(uintptr_t context, int which, uintptr_t state);
void wc_caller_program_delete(uintptr_t context, int which, uintptr_t state);

/* One draw as a test gives it to wc_caller_draw (tests/served.rs `CallerDraw`, the same layout): whether Mesa's draw
 * structure is given, each of its values, the index buffer (a resource's address, or the user indices' where
 * `has_user_indices`), the list of draws (an address of `num_draws` pipe_draw_start_count_bias, or 0), and the indirect
 * draw, given where `indirect_given`, with its resources' and stream output target's addresses. */
struct wc_caller_draw {
    uint32_t info_given;
    uint32_t mode;
    uint32_t index_size;
    uint32_t primitive_restart;
    uint32_t has_user_indices;
    uint32_t index_bounds_valid;
    uint32_t increment_draw_id;
    uint32_t index_bias_varies;
    uint32_t was_line_loop;
    uint32_t pad;
    uint32_t start_instance;
    uint32_t instance_count;
    uint32_t restart_index;
    uint32_t min_index;
    uint32_t max_index;
    uint32_t drawid_offset;
    uint32_t num_draws;
    uint32_t indirect_given;
    uint32_t offset;
    uint32_t stride;
    uint32_t draw_count;
    uint32_t indirect_draw_count_offset;
    uintptr_t index;
    uintptr_t draws;
    uintptr_t buffer;
    uintptr_t indirect_draw_count;
    uintptr_t count_from_stream_output;
};
void wc_caller_draw(uintptr_t context, const struct wc_caller_draw *draw);
int wc_caller_draw_listed(uintptr_t context, const struct wc_caller_draw *draw);
int wc_caller_sample_positions(uintptr_t address, float *positions);
uintptr_t wc_caller_target(uintptr_t context, uintptr_t resource, uint32_t offset, uint32_t size);
int wc_caller_target_as_made(uintptr_t target, uintptr_t resource, uintptr_t context, uint32_t offset, uint32_t size);
int wc_caller_target_count(uintptr_t target);
void wc_caller_target_let_go(uintptr_t context, uintptr_t target);
void wc_caller_target_destroy(uintptr_t context, uintptr_t target);
void wc_caller_targets(uintptr_t context, uint32_t count, const uintptr_t *targets, int targets_given, const uint32_t *offsets, int offsets_given, uint32_t output_prim);
/* serve.c's: how many objects of C's (contexts, resources, sampler views) the screen at `address` holds. */
size_t wc_gallium_held(uintptr_t address);
/* serve.c's: asks for its allocation `count` from now on this thread to be refused (negative: none). */
void wc_gallium_refuse_allocation(int64_t count);
int drmGetCap(int fd, uint64_t capability, uint64_t *value);

/* Every field the trait carries of each served state set to a value of its own (written by the generator, which
 * states in tests/served.rs the owned structure each must reach the implementation as). */
static void filled_blend(struct pipe_blend_state *blend)
{
    memset(blend, 0, sizeof *blend);
    blend->independent_blend_enable = 1;
    blend->logicop_enable = 1;
    blend->logicop_func = 4;
    blend->dither = 1;
    blend->alpha_to_coverage = 1;
    blend->alpha_to_coverage_dither = 1;
    blend->alpha_to_one = 1;
    blend->max_rt = 2;
    blend->advanced_blend_func = 10;
    blend->blend_coherent = 1;
    blend->is_yuv = 1;
    blend->rt[0].blend_enable = 1;
    blend->rt[0].rgb_func = 7;
    blend->rt[0].rgb_src_factor = 15;
    blend->rt[0].rgb_dst_factor = 16;
    blend->rt[0].alpha_func = 3;
    blend->rt[0].alpha_src_factor = 18;
    blend->rt[0].alpha_dst_factor = 19;
    blend->rt[0].colormask = 5;
    blend->rt[1].blend_enable = 1;
    blend->rt[1].rgb_func = 1;
    blend->rt[1].rgb_src_factor = 23;
    blend->rt[1].rgb_dst_factor = 24;
    blend->rt[1].alpha_func = 4;
    blend->rt[1].alpha_src_factor = 26;
    blend->rt[1].alpha_dst_factor = 27;
    blend->rt[1].colormask = 13;
    blend->rt[2].blend_enable = 1;
    blend->rt[2].rgb_func = 2;
    blend->rt[2].rgb_src_factor = 31;
    blend->rt[2].rgb_dst_factor = 1;
    blend->rt[2].alpha_func = 5;
    blend->rt[2].alpha_src_factor = 3;
    blend->rt[2].alpha_dst_factor = 4;
    blend->rt[2].colormask = 6;
    blend->rt[3].blend_enable = 1;
    blend->rt[3].rgb_func = 3;
    blend->rt[3].rgb_src_factor = 8;
    blend->rt[3].rgb_dst_factor = 9;
    blend->rt[3].alpha_func = 6;
    blend->rt[3].alpha_src_factor = 11;
    blend->rt[3].alpha_dst_factor = 12;
    blend->rt[3].colormask = 14;
    blend->rt[4].blend_enable = 1;
    blend->rt[4].rgb_func = 4;
    blend->rt[4].rgb_src_factor = 16;
    blend->rt[4].rgb_dst_factor = 17;
    blend->rt[4].alpha_func = 7;
    blend->rt[4].alpha_src_factor = 19;
    blend->rt[4].alpha_dst_factor = 20;
    blend->rt[4].colormask = 7;
    blend->rt[5].blend_enable = 1;
    blend->rt[5].rgb_func = 5;
    blend->rt[5].rgb_src_factor = 24;
    blend->rt[5].rgb_dst_factor = 25;
    blend->rt[5].alpha_func = 1;
    blend->rt[5].alpha_src_factor = 27;
    blend->rt[5].alpha_dst_factor = 28;
    blend->rt[5].colormask = 15;
    blend->rt[6].blend_enable = 1;
    blend->rt[6].rgb_func = 6;
    blend->rt[6].rgb_src_factor = 1;
    blend->rt[6].rgb_dst_factor = 2;
    blend->rt[6].alpha_func = 2;
    blend->rt[6].alpha_src_factor = 4;
    blend->rt[6].alpha_dst_factor = 5;
    blend->rt[6].colormask = 8;
    blend->rt[7].blend_enable = 1;
    blend->rt[7].rgb_func = 7;
    blend->rt[7].rgb_src_factor = 9;
    blend->rt[7].rgb_dst_factor = 10;
    blend->rt[7].alpha_func = 3;
    blend->rt[7].alpha_src_factor = 12;
    blend->rt[7].alpha_dst_factor = 13;
    blend->rt[7].colormask = 1;
}

static void filled_depth_stencil_alpha(struct pipe_depth_stencil_alpha_state *dsa)
{
    memset(dsa, 0, sizeof *dsa);
    dsa->stencil[0].enabled = 1;
    dsa->stencil[0].func = 1;
    dsa->stencil[0].fail_op = 2;
    dsa->stencil[0].zpass_op = 3;
    dsa->stencil[0].zfail_op = 4;
    dsa->stencil[0].valuemask = 82;
    dsa->stencil[0].writemask = 83;
    dsa->stencil[1].enabled = 1;
    dsa->stencil[1].func = 1;
    dsa->stencil[1].fail_op = 2;
    dsa->stencil[1].zpass_op = 3;
    dsa->stencil[1].zfail_op = 4;
    dsa->stencil[1].valuemask = 89;
    dsa->stencil[1].writemask = 90;
    dsa->alpha_enabled = 1;
    dsa->alpha_func = 1;
    dsa->depth_enabled = 1;
    dsa->depth_writemask = 1;
    dsa->depth_func = 4;
    dsa->depth_bounds_test = 1;
    dsa->alpha_ref_value = 1096.25f;
    dsa->depth_bounds_min = 1097.25f;
    dsa->depth_bounds_max = 1098.25f;
}

static void filled_rasterizer(struct pipe_rasterizer_state *rasterizer)
{
    memset(rasterizer, 0, sizeof *rasterizer);
    rasterizer->flatshade = 1;
    rasterizer->light_twoside = 1;
    rasterizer->clamp_vertex_color = 1;
    rasterizer->clamp_fragment_color = 1;
    rasterizer->front_ccw = 1;
    rasterizer->cull_face = 3;
    rasterizer->fill_front = 1;
    rasterizer->fill_back = 2;
    rasterizer->offset_point = 1;
    rasterizer->offset_line = 1;
    rasterizer->offset_tri = 1;
    rasterizer->scissor = 1;
    rasterizer->poly_smooth = 1;
    rasterizer->poly_stipple_enable = 1;
    rasterizer->point_smooth = 1;
    rasterizer->sprite_coord_mode = 1;
    rasterizer->point_quad_rasterization = 1;
    rasterizer->point_line_tri_clip = 1;
    rasterizer->point_size_per_vertex = 1;
    rasterizer->multisample = 1;
    rasterizer->no_ms_sample_mask_out = 1;
    rasterizer->force_persample_interp = 1;
    rasterizer->line_smooth = 1;
    rasterizer->line_stipple_enable = 1;
    rasterizer->line_last_pixel = 1;
    rasterizer->line_rectangular = 1;
    rasterizer->conservative_raster_mode = 3;
    rasterizer->flatshade_first = 1;
    rasterizer->half_pixel_center = 1;
    rasterizer->bottom_edge_rule = 1;
    rasterizer->subpixel_precision_x = 10;
    rasterizer->subpixel_precision_y = 11;
    rasterizer->rasterizer_discard = 1;
    rasterizer->rasterization_stream = 1;
    rasterizer->tile_raster_order_fixed = 1;
    rasterizer->tile_raster_order_increasing_x = 1;
    rasterizer->tile_raster_order_increasing_y = 1;
    rasterizer->depth_clip_near = 1;
    rasterizer->depth_clip_far = 1;
    rasterizer->depth_clamp = 1;
    rasterizer->clip_halfz = 1;
    rasterizer->offset_units_unscaled = 1;
    rasterizer->unclamped_fragment_depth_values = 1;
    rasterizer->clip_plane_enable = 143;
    rasterizer->representative_fragment_test = 1;
    rasterizer->line_stipple_factor = 145;
    rasterizer->line_stipple_pattern = 401;
    rasterizer->sprite_coord_enable = 33170u;
    rasterizer->line_width = 1147.25f;
    rasterizer->point_size = 1148.25f;
    rasterizer->offset_units = 1149.25f;
    rasterizer->offset_scale = 1150.25f;
    rasterizer->offset_clamp = 1151.25f;
    rasterizer->conservative_raster_dilate = 1152.25f;
}

static void filled_sampler_first(struct pipe_sampler_state *sampler)
{
    memset(sampler, 0, sizeof *sampler);
    sampler->wrap_s = 7;
    sampler->wrap_t = 1;
    sampler->wrap_r = 2;
    sampler->min_img_filter = 1;
    sampler->min_mip_filter = 2;
    sampler->mag_img_filter = 1;
    sampler->compare_mode = 1;
    sampler->compare_func = 7;
    sampler->unnormalized_coords = 1;
    sampler->max_anisotropy = 8;
    sampler->seamless_cube_map = 1;
    sampler->border_color_is_integer = 1;
    sampler->reduction_mode = 1;
    sampler->pad = 12;
    sampler->lod_bias = 1167.25f;
    sampler->min_lod = 1168.25f;
    sampler->max_lod = 1169.25f;
    sampler->border_color.ui[0] = 65706u;
    sampler->border_color.ui[1] = 65707u;
    sampler->border_color.ui[2] = 65708u;
    sampler->border_color.ui[3] = 65709u;
    sampler->border_color_format = 2147549358u;
}

static void filled_sampler_second(struct pipe_sampler_state *sampler)
{
    memset(sampler, 0, sizeof *sampler);
    sampler->wrap_s = 1;
    sampler->wrap_t = 2;
    sampler->wrap_r = 3;
    sampler->min_img_filter = 1;
    sampler->min_mip_filter = 3;
    sampler->mag_img_filter = 1;
    sampler->compare_mode = 1;
    sampler->compare_func = 1;
    sampler->unnormalized_coords = 1;
    sampler->max_anisotropy = 30;
    sampler->seamless_cube_map = 1;
    sampler->border_color_is_integer = 1;
    sampler->reduction_mode = 2;
    sampler->pad = 3;
    sampler->lod_bias = 1189.25f;
    sampler->min_lod = 1190.25f;
    sampler->max_lod = 1191.25f;
    sampler->border_color.ui[0] = 65728u;
    sampler->border_color.ui[1] = 65729u;
    sampler->border_color.ui[2] = 65730u;
    sampler->border_color.ui[3] = 65731u;
    sampler->border_color_format = 2147549380u;
}

static void filled_vertex_elements(struct pipe_vertex_element elements[2])
{
    memset(elements, 0, 2 * sizeof elements[0]);
    elements[0].src_offset = 33221u;
    elements[0].vertex_buffer_index = 72;
    elements[0].dual_slot = 1;
    elements[0].src_format = 1;
    elements[0].src_stride = 2147549385u;
    elements[0].instance_divisor = 2147549386u;
    elements[1].src_offset = 33227u;
    elements[1].vertex_buffer_index = 78;
    elements[1].dual_slot = 0;
    elements[1].src_format = 7;
    elements[1].src_stride = 2147549391u;
    elements[1].instance_divisor = 2147549392u;
}

static void filled_blend_color(struct pipe_blend_color *color)
{
    memset(color, 0, sizeof *color);
    color->color[0] = 1209.25f;
    color->color[1] = 1210.25f;
    color->color[2] = 1211.25f;
    color->color[3] = 1212.25f;
}

static void filled_stencil_ref(struct pipe_stencil_ref *stencil)
{
    memset(stencil, 0, sizeof *stencil);
    stencil->ref_value[0] = 14;
    stencil->ref_value[1] = 15;
}

static void filled_clip_state(struct pipe_clip_state *clip)
{
    memset(clip, 0, sizeof *clip);
    clip->ucp[0][0] = 1215.25f;
    clip->ucp[0][1] = 1216.25f;
    clip->ucp[0][2] = 1217.25f;
    clip->ucp[0][3] = 1218.25f;
    clip->ucp[1][0] = 1219.25f;
    clip->ucp[1][1] = 1220.25f;
    clip->ucp[1][2] = 1221.25f;
    clip->ucp[1][3] = 1222.25f;
    clip->ucp[2][0] = 1223.25f;
    clip->ucp[2][1] = 1224.25f;
    clip->ucp[2][2] = 1225.25f;
    clip->ucp[2][3] = 1226.25f;
    clip->ucp[3][0] = 1227.25f;
    clip->ucp[3][1] = 1228.25f;
    clip->ucp[3][2] = 1229.25f;
    clip->ucp[3][3] = 1230.25f;
    clip->ucp[4][0] = 1231.25f;
    clip->ucp[4][1] = 1232.25f;
    clip->ucp[4][2] = 1233.25f;
    clip->ucp[4][3] = 1234.25f;
    clip->ucp[5][0] = 1235.25f;
    clip->ucp[5][1] = 1236.25f;
    clip->ucp[5][2] = 1237.25f;
    clip->ucp[5][3] = 1238.25f;
    clip->ucp[6][0] = 1239.25f;
    clip->ucp[6][1] = 1240.25f;
    clip->ucp[6][2] = 1241.25f;
    clip->ucp[6][3] = 1242.25f;
    clip->ucp[7][0] = 1243.25f;
    clip->ucp[7][1] = 1244.25f;
    clip->ucp[7][2] = 1245.25f;
    clip->ucp[7][3] = 1246.25f;
}

static void filled_poly_stipple(struct pipe_poly_stipple *stipple)
{
    memset(stipple, 0, sizeof *stipple);
    stipple->stipple[0] = 2147549431u;
    stipple->stipple[1] = 2147549432u;
    stipple->stipple[2] = 2147549433u;
    stipple->stipple[3] = 2147549434u;
    stipple->stipple[4] = 2147549435u;
    stipple->stipple[5] = 2147549436u;
    stipple->stipple[6] = 2147549437u;
    stipple->stipple[7] = 2147549438u;
    stipple->stipple[8] = 2147549439u;
    stipple->stipple[9] = 2147549440u;
    stipple->stipple[10] = 2147549441u;
    stipple->stipple[11] = 2147549442u;
    stipple->stipple[12] = 2147549443u;
    stipple->stipple[13] = 2147549444u;
    stipple->stipple[14] = 2147549445u;
    stipple->stipple[15] = 2147549446u;
    stipple->stipple[16] = 2147549447u;
    stipple->stipple[17] = 2147549448u;
    stipple->stipple[18] = 2147549449u;
    stipple->stipple[19] = 2147549450u;
    stipple->stipple[20] = 2147549451u;
    stipple->stipple[21] = 2147549452u;
    stipple->stipple[22] = 2147549453u;
    stipple->stipple[23] = 2147549454u;
    stipple->stipple[24] = 2147549455u;
    stipple->stipple[25] = 2147549456u;
    stipple->stipple[26] = 2147549457u;
    stipple->stipple[27] = 2147549458u;
    stipple->stipple[28] = 2147549459u;
    stipple->stipple[29] = 2147549460u;
    stipple->stipple[30] = 2147549461u;
    stipple->stipple[31] = 2147549462u;
}

static void filled_scissors(struct pipe_scissor_state scissors[2])
{
    memset(scissors, 0, 2 * sizeof scissors[0]);
    scissors[0].minx = 2147549463u;
    scissors[0].miny = 2147549464u;
    scissors[0].maxx = 2147549465u;
    scissors[0].maxy = 2147549466u;
    scissors[1].minx = 2147549467u;
    scissors[1].miny = 2147549468u;
    scissors[1].maxx = 2147549469u;
    scissors[1].maxy = 2147549470u;
}

static void filled_viewports(struct pipe_viewport_state viewports[2])
{
    memset(viewports, 0, 2 * sizeof viewports[0]);
    viewports[0].scale[0] = 1287.25f;
    viewports[0].scale[1] = 1288.25f;
    viewports[0].scale[2] = 1289.25f;
    viewports[0].translate[0] = 1290.25f;
    viewports[0].translate[1] = 1291.25f;
    viewports[0].translate[2] = 1292.25f;
    viewports[0].swizzle_x = 39;
    viewports[0].swizzle_y = 40;
    viewports[0].swizzle_z = 41;
    viewports[0].swizzle_w = 42;
    viewports[1].scale[0] = 1297.25f;
    viewports[1].scale[1] = 1298.25f;
    viewports[1].scale[2] = 1299.25f;
    viewports[1].translate[0] = 1300.25f;
    viewports[1].translate[1] = 1301.25f;
    viewports[1].translate[2] = 1302.25f;
    viewports[1].swizzle_x = 49;
    viewports[1].swizzle_y = 50;
    viewports[1].swizzle_z = 51;
    viewports[1].swizzle_w = 52;
}

/* A resource template with every field the trait carries set to a value of its own (written by the generator, which
 * states in tests/served.rs the template the implementation must receive). */
static void filled_resource(struct pipe_resource *templat)
{
    memset(templat, 0, sizeof *templat);
    templat->width0 = 2147554185u;
    templat->height0 = 2147554186u;
    templat->depth0 = 38027u;
    templat->array_size = 38028u;
    templat->format = 5261;
    templat->target = 162;
    templat->last_level = 8;
    templat->nr_samples = 9;
    templat->nr_storage_samples = 10;
    templat->nr_sparse_levels = 11;
    templat->compression_rate = 2;
    templat->usage = 3;
    templat->bind = 2147554197u;
    templat->flags = 2147554198u;
}

/* 0 when a resource made from filled_resource's template holds every value it set, else the number of the first it
 * does not (tests/served.rs's RESOURCE_CHECKS names each). */
static int resource_as_templated(const struct pipe_resource *made)
{
    int status = 0;
    if (status == 0 && made->width0 != 2147554185u)
        status = 1;
    if (status == 0 && made->height0 != 2147554186u)
        status = 2;
    if (status == 0 && made->depth0 != 38027u)
        status = 3;
    if (status == 0 && made->array_size != 38028u)
        status = 4;
    if (status == 0 && made->format != 5261)
        status = 5;
    if (status == 0 && made->target != 162)
        status = 6;
    if (status == 0 && made->last_level != 8)
        status = 7;
    if (status == 0 && made->nr_samples != 9)
        status = 8;
    if (status == 0 && made->nr_storage_samples != 10)
        status = 9;
    if (status == 0 && made->nr_sparse_levels != 11)
        status = 10;
    if (status == 0 && made->compression_rate != 2)
        status = 11;
    if (status == 0 && made->usage != 3)
        status = 12;
    if (status == 0 && made->bind != 2147554197u)
        status = 13;
    if (status == 0 && made->flags != 2147554198u)
        status = 14;
    return status;
}

/* A key no call ever handed out. */
#define WC_NEVER_HANDED_OUT ((void *)(uintptr_t)0x7f00ff)

/* The least values a field of 16 or 32 bits holds that no narrower type does: each value the tests give such a field is
 * past them, so that a copy through a narrower type loses it (tests/served.rs's PAST_8_BITS and PAST_16_BITS). */
#define WC_PAST_8_BITS 256u
#define WC_PAST_16_BITS 65536u
/* The top bit of a number of 16 and of 32 bits: each value the tests give a whole number of 16 bits or more holds it, so
 * that a copy or a check wrong only at the sign bit changes it (tests/served.rs's TOP_BIT_16 and TOP_BIT_32). */
#define WC_TOP_BIT_16 0x8000u
#define WC_TOP_BIT_32 0x80000000u

static void *made_blend(struct pipe_context *ctx)
{
    struct pipe_blend_state blend;
    memset(&blend, 0, sizeof blend);
    blend.independent_blend_enable = 1;
    blend.rt[0].blend_enable = 1;
    blend.rt[0].rgb_func = PIPE_BLEND_ADD;
    blend.rt[0].rgb_src_factor = PIPE_BLENDFACTOR_ONE;
    blend.rt[0].colormask = 0xf;
    return ctx->create_blend_state(ctx, &blend);
}

static void *made_rasterizer(struct pipe_context *ctx)
{
    struct pipe_rasterizer_state rasterizer;
    memset(&rasterizer, 0, sizeof rasterizer);
    rasterizer.cull_face = PIPE_FACE_BACK;
    rasterizer.line_width = 1.0f;
    return ctx->create_rasterizer_state(ctx, &rasterizer);
}

static void *made_sampler(struct pipe_context *ctx, float min_lod, float max_lod)
{
    struct pipe_sampler_state sampler;
    memset(&sampler, 0, sizeof sampler);
    sampler.wrap_s = PIPE_TEX_WRAP_CLAMP_TO_EDGE;
    sampler.min_lod = min_lod;
    sampler.max_lod = max_lod;
    return ctx->create_sampler_state(ctx, &sampler);
}

/* Every state made with every field set, bound (and unbound) and given back, as st/mesa does. */
static int states(struct pipe_context *ctx)
{
    struct pipe_blend_state blend;
    filled_blend(&blend);
    void *made = ctx->create_blend_state(ctx, &blend);
    if (!made)
        return 10;
    ctx->bind_blend_state(ctx, made);
    ctx->bind_blend_state(ctx, NULL);
    ctx->delete_blend_state(ctx, made);

    struct pipe_depth_stencil_alpha_state dsa;
    filled_depth_stencil_alpha(&dsa);
    void *depth = ctx->create_depth_stencil_alpha_state(ctx, &dsa);
    if (!depth)
        return 11;
    ctx->bind_depth_stencil_alpha_state(ctx, depth);
    ctx->delete_depth_stencil_alpha_state(ctx, depth);

    struct pipe_rasterizer_state rasterizer;
    filled_rasterizer(&rasterizer);
    void *raster = ctx->create_rasterizer_state(ctx, &rasterizer);
    if (!raster)
        return 12;
    ctx->bind_rasterizer_state(ctx, raster);
    ctx->delete_rasterizer_state(ctx, raster);

    struct pipe_sampler_state first, second;
    filled_sampler_first(&first);
    filled_sampler_second(&second);
    void *samplers[2] = {ctx->create_sampler_state(ctx, &first), ctx->create_sampler_state(ctx, &second)};
    if (!samplers[0] || !samplers[1])
        return 13;
    /* At slots 3 to 5 of the geometry stage, so the stage and the first slot are values of their own; slot 4 none. */
    void *bound[3] = {samplers[0], NULL, samplers[1]};
    ctx->bind_sampler_states(ctx, MESA_SHADER_GEOMETRY, 3, 3, bound);
    ctx->delete_sampler_state(ctx, samplers[0]);
    ctx->delete_sampler_state(ctx, samplers[1]);

    struct pipe_vertex_element elements[2];
    filled_vertex_elements(elements);
    void *vertex = ctx->create_vertex_elements_state(ctx, 2, elements);
    if (!vertex)
        return 14;
    ctx->bind_vertex_elements_state(ctx, vertex);
    ctx->delete_vertex_elements_state(ctx, vertex);

    /* Every value set with every field set; the scissors from slot 5 and the viewports from slot 6. */
    struct pipe_blend_color color;
    filled_blend_color(&color);
    ctx->set_blend_color(ctx, &color);
    struct pipe_stencil_ref stencil;
    filled_stencil_ref(&stencil);
    ctx->set_stencil_ref(ctx, stencil);
    struct pipe_clip_state clip;
    filled_clip_state(&clip);
    ctx->set_clip_state(ctx, &clip);
    struct pipe_poly_stipple stipple;
    filled_poly_stipple(&stipple);
    ctx->set_polygon_stipple(ctx, &stipple);
    struct pipe_scissor_state scissors[2];
    filled_scissors(scissors);
    ctx->set_scissor_states(ctx, 5, 2, scissors);
    struct pipe_viewport_state viewports[2];
    filled_viewports(viewports);
    ctx->set_viewport_states(ctx, 6, 2, viewports);
    /* Each number set, no two alike; the query state on, then off. */
    ctx->set_sample_mask(ctx, 0x5a5a1234u);
    ctx->set_patch_vertices(ctx, 7);
    ctx->set_active_query_state(ctx, true);
    ctx->set_active_query_state(ctx, false);
    ctx->texture_barrier(ctx, 0x31u);
    ctx->memory_barrier(ctx, 0x47u);
    return 0;
}

/* A key never handed out, bound and given back as each kind, and among samplers held (last, then first): each
 * refused before the implementation, and a list holding it refused whole (no sampler bound). */
static int unknown_key(struct pipe_context *ctx)
{
    ctx->bind_blend_state(ctx, WC_NEVER_HANDED_OUT);
    ctx->delete_blend_state(ctx, WC_NEVER_HANDED_OUT);
    ctx->bind_depth_stencil_alpha_state(ctx, WC_NEVER_HANDED_OUT);
    ctx->delete_depth_stencil_alpha_state(ctx, WC_NEVER_HANDED_OUT);
    ctx->bind_rasterizer_state(ctx, WC_NEVER_HANDED_OUT);
    ctx->delete_rasterizer_state(ctx, WC_NEVER_HANDED_OUT);
    ctx->bind_vertex_elements_state(ctx, WC_NEVER_HANDED_OUT);
    ctx->delete_vertex_elements_state(ctx, WC_NEVER_HANDED_OUT);
    ctx->delete_sampler_state(ctx, WC_NEVER_HANDED_OUT);
    void *sampler = made_sampler(ctx, 0.0f, 1.0f);
    if (!sampler)
        return 60;
    void *last[2] = {sampler, WC_NEVER_HANDED_OUT};
    ctx->bind_sampler_states(ctx, MESA_SHADER_FRAGMENT, 0, 2, last);
    void *first[2] = {WC_NEVER_HANDED_OUT, sampler};
    ctx->bind_sampler_states(ctx, MESA_SHADER_FRAGMENT, 0, 2, first);
    ctx->delete_sampler_state(ctx, sampler);
    return 0;
}

/* A state given back twice: the second refused. */
static int given_back_twice(struct pipe_context *ctx)
{
    void *blend = made_blend(ctx);
    if (!blend)
        return 20;
    ctx->delete_blend_state(ctx, blend);
    ctx->delete_blend_state(ctx, blend);
    ctx->bind_blend_state(ctx, blend);
    return 0;
}

/* A rasterizer's key bound and given back as every other kind, and a blend state's as a rasterizer: refused (each
 * kind's keys are its own); then each given back as its own kind. */
static int other_kind(struct pipe_context *ctx)
{
    void *rasterizer = made_rasterizer(ctx);
    if (!rasterizer)
        return 30;
    void *blend = made_blend(ctx);
    if (!blend)
        return 31;
    ctx->bind_blend_state(ctx, rasterizer);
    ctx->delete_blend_state(ctx, rasterizer);
    ctx->bind_depth_stencil_alpha_state(ctx, rasterizer);
    ctx->delete_depth_stencil_alpha_state(ctx, rasterizer);
    ctx->bind_vertex_elements_state(ctx, rasterizer);
    ctx->delete_vertex_elements_state(ctx, rasterizer);
    ctx->bind_sampler_states(ctx, MESA_SHADER_FRAGMENT, 0, 1, &rasterizer);
    ctx->delete_sampler_state(ctx, rasterizer);
    ctx->bind_rasterizer_state(ctx, blend);
    ctx->delete_rasterizer_state(ctx, blend);
    ctx->delete_rasterizer_state(ctx, rasterizer);
    ctx->delete_blend_state(ctx, blend);
    return 0;
}

/* No template: refused in C, nothing made. */
static int no_template(struct pipe_context *ctx)
{
    if (ctx->create_blend_state(ctx, NULL) || ctx->create_rasterizer_state(ctx, NULL) || ctx->create_sampler_state(ctx, NULL) ||
        ctx->create_depth_stencil_alpha_state(ctx, NULL) || ctx->create_vertex_elements_state(ctx, 1, NULL))
        return 40;
    ctx->set_blend_color(ctx, NULL);
    ctx->set_clip_state(ctx, NULL);
    ctx->set_polygon_stipple(ctx, NULL);
    ctx->set_scissor_states(ctx, 0, 1, NULL);
    ctx->set_viewport_states(ctx, 0, 1, NULL);
    return 0;
}

/* Lists past their bound: refused in C (the last slot alone taken). */
static int past_the_bound(struct pipe_context *ctx)
{
    void *samplers[PIPE_MAX_SAMPLERS + 1];
    memset(samplers, 0, sizeof samplers);
    ctx->bind_sampler_states(ctx, MESA_SHADER_FRAGMENT, 0, PIPE_MAX_SAMPLERS + 1, samplers);
    struct pipe_vertex_element elements[PIPE_MAX_ATTRIBS + 1];
    memset(elements, 0, sizeof elements);
    if (ctx->create_vertex_elements_state(ctx, PIPE_MAX_ATTRIBS + 1, elements))
        return 50;
    /* Slots past the bound: as many as it plus one, and one from the bound; one from the last slot is taken. */
    struct pipe_scissor_state scissors[PIPE_MAX_VIEWPORTS + 1];
    memset(scissors, 0, sizeof scissors);
    ctx->set_scissor_states(ctx, 0, PIPE_MAX_VIEWPORTS + 1, scissors);
    ctx->set_scissor_states(ctx, PIPE_MAX_VIEWPORTS, 1, scissors);
    ctx->set_scissor_states(ctx, PIPE_MAX_VIEWPORTS - 1, 1, scissors);
    struct pipe_viewport_state viewports[PIPE_MAX_VIEWPORTS + 1];
    memset(viewports, 0, sizeof viewports);
    ctx->set_viewport_states(ctx, 0, PIPE_MAX_VIEWPORTS + 1, viewports);
    ctx->set_viewport_states(ctx, PIPE_MAX_VIEWPORTS, 1, viewports);
    ctx->set_viewport_states(ctx, PIPE_MAX_VIEWPORTS - 1, 1, viewports);
    return 0;
}

static int (*const cases[])(struct pipe_context *) = {states, unknown_key, given_back_twice, other_kind, no_template, past_the_bound};

int wc_caller_cases(void)
{
    return (int)(sizeof cases / sizeof cases[0]);
}

/* One case on a served screen: a context made, the case, the context and the screen destroyed. */
int wc_caller_case(uintptr_t address, int which)
{
    if (which < 0 || which >= wc_caller_cases())
        return 1;
    struct pipe_screen *screen = (struct pipe_screen *)address;
    /* A private pointer and flags of their own, which the implementation must receive as they are. */
    struct pipe_context *ctx = screen->context_create(screen, (void *)(uintptr_t)0x5a5a, PIPE_CONTEXT_ROBUST_BUFFER_ACCESS);
    if (!ctx) {
        screen->destroy(screen);
        return 2;
    }
    /* p_context.h: the context made holds its screen and the private pointer it was made with. */
    if (ctx->screen != screen || ctx->priv != (void *)(uintptr_t)0x5a5a) {
        ctx->destroy(ctx);
        screen->destroy(screen);
        return 3;
    }
    /* serve.c holds the context while it lives, and nothing once it is destroyed. */
    if (wc_gallium_held(address) != 1) {
        ctx->destroy(ctx);
        screen->destroy(screen);
        return 4;
    }
    int status = cases[which](ctx);
    ctx->destroy(ctx);
    if (status == 0 && wc_gallium_held(address) != 0)
        status = 5;
    screen->destroy(screen);
    return status;
}

/* A context the implementation refuses: C is given none, and frees the half of it C made first (a leak detector run
 * over the process holds that). 0 when no context was given; the screen is destroyed. */
int wc_caller_refused_context(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_context *ctx = screen->context_create(screen, (void *)(uintptr_t)0x5a5a, PIPE_CONTEXT_ROBUST_BUFFER_ACCESS);
    screen->destroy(screen);
    return ctx ? 2 : 0;
}

/* A resource made from filled_resource's template, as st/mesa makes one (st_texture.c:106): Mesa's object holds every
 * value of the template, Mesa's count at one reference (the caller's), this screen, and no next plane or client heap,
 * whatever the template held of those; a second is an object of its own. No template is refused, and none let go of
 * reaches nothing. Each is let go of as Mesa's last reference does (pipe_resource_reference, u_inlines.h:183). 0 when
 * all holds, else the first that does not (2 to 10, or 100 plus a check of resource_as_templated); serve.c holds the two
 * while they live and neither once let go of. The screen is destroyed. */
int wc_caller_resources(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_resource templat;
    filled_resource(&templat);
    templat.reference.count = 7;
    templat.screen = (struct pipe_screen *)WC_NEVER_HANDED_OUT;
    templat.next = (struct pipe_resource *)WC_NEVER_HANDED_OUT;
    templat.clientptr_heap = (struct pipe_clientptr_heap *)WC_NEVER_HANDED_OUT;
    int status = 0;
    struct pipe_resource *made = screen->resource_create(screen, &templat);
    struct pipe_resource *second = screen->resource_create(screen, &templat);
    if (!made || !second)
        status = 2;
    else if ((status = resource_as_templated(made)) != 0)
        status += 100;
    else if (made->reference.count != 1)
        status = 3;
    else if (made->screen != screen)
        status = 4;
    else if (made->next)
        status = 5;
    else if (made->clientptr_heap)
        status = 6;
    else if (second == made)
        status = 7;
    else if (screen->resource_create(screen, NULL))
        status = 8;
    else if (wc_gallium_held(address) != 2)
        status = 9;
    screen->resource_destroy(screen, NULL);
    if (second)
        screen->resource_destroy(screen, second);
    if (made)
        screen->resource_destroy(screen, made);
    if (status == 0 && wc_gallium_held(address) != 0)
        status = 10;
    screen->destroy(screen);
    return status;
}

/* `rounds` times, two resources made and let go of, the first first, as Mesa's threads do at once on one screen. 0 when
 * every one was made; the screen is not destroyed. */
int wc_caller_resource_churn(uintptr_t address, int rounds)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_resource templat;
    filled_resource(&templat);
    for (int round = 0; round < rounds; round++) {
        struct pipe_resource *first = screen->resource_create(screen, &templat);
        struct pipe_resource *second = screen->resource_create(screen, &templat);
        if (first)
            screen->resource_destroy(screen, first);
        if (second)
            screen->resource_destroy(screen, second);
        if (!first || !second)
            return 2;
    }
    return 0;
}

/* The screen destroyed. */
void wc_caller_screen_destroy(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    screen->destroy(screen);
}

/* A resource of the first screen let go of through the second (which never made it): refused, so it lives on and C
 * frees nothing (the first still holds it, the second nothing); the second destroyed; then let go of through its own
 * screen, which then holds nothing. 0 when all holds (2: no resource, 3 and 4: what each holds); both screens are
 * destroyed. */
int wc_caller_resource_elsewhere(uintptr_t first, uintptr_t second)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *made = one->resource_create(one, &templat);
    int status = made ? 0 : 2;
    if (made)
        two->resource_destroy(two, made);
    if (status == 0 && (wc_gallium_held(first) != 1 || wc_gallium_held(second) != 0))
        status = 3;
    two->destroy(two);
    if (made)
        one->resource_destroy(one, made);
    if (status == 0 && wc_gallium_held(first) != 0)
        status = 4;
    one->destroy(one);
    return status;
}

/* A resource the implementation refuses (or whose call panics): Mesa is given none, and C frees the half of it C made
 * first. 0 when none was given; the screen is destroyed. */
int wc_caller_refused_resource(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *made = screen->resource_create(screen, &templat);
    if (made)
        screen->resource_destroy(screen, made);
    screen->destroy(screen);
    return made ? 2 : 0;
}

/* A context and a resource each asked while serve.c's allocation is refused: none given, the implementation never
 * asked (C allocates its half first). 0 when neither was given (2: a context, 3: a resource); the screen is destroyed. */
int wc_caller_refused_allocations(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    wc_gallium_refuse_allocation(0);
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    wc_gallium_refuse_allocation(0);
    struct pipe_resource *made = screen->resource_create(screen, &templat);
    wc_gallium_refuse_allocation(-1);
    const int status = ctx ? 2 : made ? 3 : 0;
    if (ctx)
        ctx->destroy(ctx);
    if (made)
        screen->resource_destroy(screen, made);
    screen->destroy(screen);
    return status;
}

/* A sampler view's template with every field the trait carries a value of its own, the union's member as `member` selects
 * it (0 `tex`, 1 `buf`: a view of a buffer, 2 `tex2d_from_buf` of a texture, 3 `tex2d_from_buf` with the target a buffer,
 * which a hostile Mesa may give; the others zero), and the fields the glue sets whatever
 * the template holds (Mesa's count, the texture, the context) set to values the glue must not keep. tests/served.rs's
 * `view_filled` states the template the implementation must receive. */
static void filled_view(struct pipe_sampler_view *templat, int member)
{
    memset(templat, 0, sizeof *templat);
    templat->reference.count = 7;
    templat->format = PIPE_FORMAT_ASTC_6x5x5_SRGB;
    templat->astc_decode_format = 2;
    templat->is_tex2d_from_buf = member >= 2;
    templat->target = member == 1 || member == 3 ? PIPE_BUFFER : PIPE_TEXTURE_2D_ARRAY;
    templat->swizzle_r = PIPE_SWIZZLE_0;
    templat->swizzle_g = PIPE_SWIZZLE_W;
    templat->swizzle_b = PIPE_SWIZZLE_1;
    templat->swizzle_a = PIPE_SWIZZLE_NONE;
    templat->texture = (struct pipe_resource *)WC_NEVER_HANDED_OUT;
    templat->context = (struct pipe_context *)WC_NEVER_HANDED_OUT;
    if (member == 0) {
        templat->u.tex.first_layer = 1002;
        templat->u.tex.last_layer = 1003;
        templat->u.tex.first_level = 14;
        templat->u.tex.last_level = 15;
        templat->u.tex.min_lod_clamp = 1.25f;
    } else if (member == 1) {
        templat->u.buf.offset = WC_TOP_BIT_32 + WC_PAST_16_BITS + 1004;
        templat->u.buf.size = WC_TOP_BIT_32 + WC_PAST_16_BITS + 1005;
    } else {
        templat->u.tex2d_from_buf.offset = WC_TOP_BIT_32 + WC_PAST_16_BITS + 1006;
        templat->u.tex2d_from_buf.row_stride = WC_TOP_BIT_16 + 1007;
        templat->u.tex2d_from_buf.width = WC_TOP_BIT_16 + 1008;
        templat->u.tex2d_from_buf.height = WC_TOP_BIT_16 + 1009;
    }
}

/* 0 when Mesa's view `made` holds what Mesa reads back of a driver's view (llvmpipe_create_sampler_view): every value of
 * its template, Mesa's count at one reference, the resource viewed and the context that made it; else the number of the
 * first that does not (1 to 12). */
static int view_as_templated(const struct pipe_sampler_view *made, const struct pipe_sampler_view *templat, const struct pipe_resource *texture, const struct pipe_context *ctx)
{
    if (made->format != templat->format)
        return 1;
    if (made->astc_decode_format != templat->astc_decode_format)
        return 2;
    if (made->is_tex2d_from_buf != templat->is_tex2d_from_buf)
        return 3;
    if (made->target != templat->target)
        return 4;
    if (made->swizzle_r != templat->swizzle_r || made->swizzle_g != templat->swizzle_g)
        return 5;
    if (made->swizzle_b != templat->swizzle_b || made->swizzle_a != templat->swizzle_a)
        return 6;
    if (memcmp(&made->u, &templat->u, sizeof made->u))
        return 7;
    if (made->reference.count != 1)
        return 8;
    if (made->texture != texture)
        return 9;
    if (made->context != ctx)
        return 10;
    return 0;
}

/* Mesa's reference of a resource let go of as pipe_resource_reference does (u_inlines.h:183): its count one less, and at
 * zero the resource destroyed through its screen. */
static void resource_let_go(struct pipe_screen *screen, struct pipe_resource *resource)
{
    if (__atomic_sub_fetch(&resource->reference.count, 1, __ATOMIC_ACQ_REL) == 0)
        screen->resource_destroy(screen, resource);
}

/* Mesa's reference of a view let go of as pipe_sampler_view_reference does (u_inlines.h:248): its count one less (not
 * atomic), and at zero the view destroyed through the context given. */
static void view_let_go(struct pipe_context *ctx, struct pipe_sampler_view *view)
{
    if (--view->reference.count == 0)
        ctx->sampler_view_destroy(ctx, view);
}

/* Three views of one resource, one of each member of the union (`filled_view`), made, bound and let go of as Mesa does,
 * and as it never would. 0 when all holds, else the first that does not:
 *  2 a context, a resource or a view not made; 10 * (view + 1) plus a check of view_as_templated;
 *  3 the resource's count not one more per view (4); 4 serve.c not holding the context, the resource and three views;
 *  5 a view of no resource, or of no template, given; 6 the resource's count changed by them;
 *  7 a view let go of by one of two references of Mesa's: not live (its count 1), or the resource's count changed;
 *  8 a view let go of by its last: the resource's count not one less, or serve.c still holding it;
 *  9 a view destroyed: the resource's count not one less, or serve.c still holding it;
 *  11 the resource let go of by Mesa while a view holds it: destroyed (serve.c no longer holding it);
 *  12 that view let go of: the resource not destroyed with it (serve.c still holding either).
 * Bindings: views at the fragment stage from slot 2 (the second slot none) with one unbound after them; none given at
 * the vertex stage; lists at the bound's edge, by the first slot, the slots unbound or the count (accepted), and past it by the count, the first slot or the slots unbound
 * (refused: they reach nothing). None let go of, through either pointer, is nothing. The context and the screen are
 * destroyed. */
int wc_caller_views(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *resource = ctx ? screen->resource_create(screen, &templat) : NULL;
    if (!resource) {
        if (ctx)
            ctx->destroy(ctx);
        screen->destroy(screen);
        return 2;
    }
    struct pipe_sampler_view templates[3];
    struct pipe_sampler_view *views[3];
    int status = 0;
    for (int member = 0; member < 3; member++) {
        filled_view(&templates[member], member);
        views[member] = ctx->create_sampler_view(ctx, resource, &templates[member]);
    }
    for (int member = 0; member < 3 && status == 0; member++) {
        if (!views[member])
            status = 2;
        else if ((status = view_as_templated(views[member], &templates[member], resource, ctx)) != 0)
            status += 10 * (member + 1);
    }
    if (status == 0 && resource->reference.count != 4)
        status = 3;
    else if (status == 0 && wc_gallium_held(address) != 5)
        status = 4;
    if (status == 0 && (ctx->create_sampler_view(ctx, NULL, &templates[0]) || ctx->create_sampler_view(ctx, resource, NULL)))
        status = 5;
    else if (status == 0 && resource->reference.count != 4)
        status = 6;
    if (status == 0) {
        struct pipe_sampler_view *list[3] = {views[0], NULL, views[2]};
        ctx->set_sampler_views(ctx, MESA_SHADER_FRAGMENT, 2, 3, 1, list);
        ctx->set_sampler_views(ctx, MESA_SHADER_VERTEX, 0, 2, 0, NULL);
        ctx->set_sampler_views(ctx, MESA_SHADER_FRAGMENT, PIPE_MAX_SHADER_SAMPLER_VIEWS - 3, 3, 0, list);
        ctx->set_sampler_views(ctx, MESA_SHADER_FRAGMENT, 0, 3, PIPE_MAX_SHADER_SAMPLER_VIEWS - 3, list);
        ctx->set_sampler_views(ctx, MESA_SHADER_FRAGMENT, 0, PIPE_MAX_SHADER_SAMPLER_VIEWS, 0, NULL);
        ctx->set_sampler_views(ctx, MESA_SHADER_FRAGMENT, 0, PIPE_MAX_SHADER_SAMPLER_VIEWS + 1, 0, list);
        ctx->set_sampler_views(ctx, MESA_SHADER_FRAGMENT, PIPE_MAX_SHADER_SAMPLER_VIEWS - 2, 3, 0, list);
        ctx->set_sampler_views(ctx, MESA_SHADER_FRAGMENT, UINT32_MAX, 3, 0, list);
        ctx->set_sampler_views(ctx, MESA_SHADER_FRAGMENT, 0, 3, PIPE_MAX_SHADER_SAMPLER_VIEWS - 2, list);
        ctx->set_sampler_views(ctx, MESA_SHADER_FRAGMENT, 1, 3, UINT32_MAX, list);
        ctx->sampler_view_release(ctx, NULL);
        ctx->sampler_view_destroy(ctx, NULL);
        /* The first view: a second reference of Mesa's taken (pipe_sampler_view_reference), the frontend's let go. */
        views[0]->reference.count++;
        ctx->sampler_view_release(ctx, views[0]);
        if (views[0]->reference.count != 1 || resource->reference.count != 4 || wc_gallium_held(address) != 5)
            status = 7;
        ctx->sampler_view_release(ctx, views[0]);
        if (status == 0 && (resource->reference.count != 3 || wc_gallium_held(address) != 4))
            status = 8;
        view_let_go(ctx, views[1]);
        if (status == 0 && (resource->reference.count != 2 || wc_gallium_held(address) != 3))
            status = 9;
        resource_let_go(screen, resource);
        if (status == 0 && wc_gallium_held(address) != 3)
            status = 11;
        ctx->sampler_view_release(ctx, views[2]);
        if (status == 0 && wc_gallium_held(address) != 1)
            status = 12;
    }
    ctx->destroy(ctx);
    screen->destroy(screen);
    return status;
}

/* A resource the frontend lets go of through a context of the first screen (resource_release, u_default_resource_release's
 * count one less): none given changes nothing; with a second reference of Mesa's taken, the first release leaves it held,
 * the second lets it go; then the second screen's resource, released there too, is let go of through its own screen (as
 * pipe_resource_reference lets go of it). 0 when all holds, else the first that does not (2 the context or a resource
 * not made, 3 what C holds or the count after a release of none, 4 after the first release, 5 after the second, 6 what
 * the second screen holds after its resource's release); the context and both screens are destroyed. */
int wc_caller_resource_release(uintptr_t first, uintptr_t second)
{
    struct pipe_screen *screen = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    const uintptr_t address = first;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *resource = ctx ? screen->resource_create(screen, &templat) : NULL;
    struct pipe_resource *other = two->resource_create(two, &templat);
    int status = 0;
    if (!resource || !other) {
        status = 2;
        if (other)
            resource_let_go(two, other);
        if (resource)
            resource_let_go(screen, resource);
    } else {
        ctx->resource_release(ctx, NULL);
        if (resource->reference.count != 1 || wc_gallium_held(address) != 2)
            status = 3;
        resource->reference.count++;
        ctx->resource_release(ctx, resource);
        if (status == 0 && (resource->reference.count != 1 || wc_gallium_held(address) != 2))
            status = 4;
        ctx->resource_release(ctx, resource);
        if (status == 0 && wc_gallium_held(address) != 1)
            status = 5;
        ctx->resource_release(ctx, other);
        if (status == 0 && (wc_gallium_held(second) != 0 || wc_gallium_held(address) != 1))
            status = 6;
    }
    if (ctx)
        ctx->destroy(ctx);
    two->destroy(two);
    screen->destroy(screen);
    return status;
}

/* A view asked through the second screen of a resource of the first, which the second never made: none given, the
 * resource's count unchanged. A view of the first let go of, or bound, through a context of the second: refused there, so
 * it lives on, C frees nothing and the resource keeps its count. 0 when all holds, else the first that does not (2 a
 * context, a resource or the first's view not made, 3 a view given, 4 the resource's count changed, 5 what the first
 * holds after the view let go of elsewhere, 6 the resource's count then, 7 what the first holds once the view and the
 * resource are let go of through it); all is destroyed. */
int wc_caller_view_elsewhere(uintptr_t first, uintptr_t second)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_context *mine = one->context_create(one, NULL, 0), *other = two->context_create(two, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *resource = one->resource_create(one, &templat);
    struct pipe_sampler_view view_templat;
    filled_view(&view_templat, 0);
    int status = 0;
    struct pipe_sampler_view *view = NULL;
    if (!mine || !other || !resource)
        status = 2;
    else if (other->create_sampler_view(other, resource, &view_templat))
        status = 3;
    else if (resource->reference.count != 1)
        status = 4;
    else if (!(view = mine->create_sampler_view(mine, resource, &view_templat)))
        status = 2;
    if (view) {
        other->sampler_view_destroy(other, view);
        other->set_sampler_views(other, MESA_SHADER_FRAGMENT, 0, 1, 0, &view);
        if (status == 0 && wc_gallium_held(first) != 3)
            status = 5;
        else if (status == 0 && resource->reference.count != 2)
            status = 6;
        mine->sampler_view_destroy(mine, view);
    }
    if (resource)
        resource_let_go(one, resource);
    if (status == 0 && wc_gallium_held(first) != 1)
        status = 7;
    if (other)
        other->destroy(other);
    two->destroy(two);
    if (mine)
        mine->destroy(mine);
    one->destroy(one);
    return status;
}

/* A view the implementation refuses (or whose call panics): none given, the resource's count unchanged, nothing of the
 * view held by serve.c. 0 when all holds (2 nothing to view, 3 a view given, 4 the count, 5 what serve.c holds); all is
 * destroyed. */
int wc_caller_refused_view(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *resource = screen->resource_create(screen, &templat);
    struct pipe_sampler_view view_templat;
    filled_view(&view_templat, 0);
    int status = 0;
    if (!ctx || !resource)
        status = 2;
    else if (ctx->create_sampler_view(ctx, resource, &view_templat))
        status = 3;
    else if (resource->reference.count != 1)
        status = 4;
    else if (wc_gallium_held(address) != 2)
        status = 5;
    if (resource)
        resource_let_go(screen, resource);
    if (ctx)
        ctx->destroy(ctx);
    screen->destroy(screen);
    return status;
}

/* A view asked while serve.c's allocation is refused: none given, the implementation never asked (C allocates its half
 * first), the resource's count unchanged. 0 when all holds (2 nothing to view, 3 a view given, 4 the count); all is
 * destroyed. */
int wc_caller_refused_view_allocation(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *resource = screen->resource_create(screen, &templat);
    struct pipe_sampler_view view_templat;
    filled_view(&view_templat, 0);
    int status = 0;
    if (!ctx || !resource) {
        status = 2;
    } else {
        wc_gallium_refuse_allocation(0);
        struct pipe_sampler_view *view = ctx->create_sampler_view(ctx, resource, &view_templat);
        wc_gallium_refuse_allocation(-1);
        if (view)
            status = 3;
        else if (resource->reference.count != 1)
            status = 4;
    }
    if (resource)
        resource_let_go(screen, resource);
    if (ctx)
        ctx->destroy(ctx);
    screen->destroy(screen);
    return status;
}

/* A resource made from filled_resource's template, as an address (0 for none). */
uintptr_t wc_caller_resource(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_resource templat;
    filled_resource(&templat);
    return (uintptr_t)screen->resource_create(screen, &templat);
}

/* Mesa's count of the resource at `resource`. */
int wc_caller_resource_count(uintptr_t resource)
{
    return ((struct pipe_resource *)resource)->reference.count;
}

/* Mesa's reference of the resource at `resource` let go of (resource_let_go). */
void wc_caller_resource_let_go(uintptr_t address, uintptr_t resource)
{
    resource_let_go((struct pipe_screen *)address, (struct pipe_resource *)resource);
}

/* A context of its own and `rounds` views of the one resource at `resource` made and let go of by the frontend, as Mesa's
 * threads do at once on one screen; the context destroyed. 0 when every view was made (1 no context, 2 a view not). */
int wc_caller_view_churn(uintptr_t address, uintptr_t resource, int rounds)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    if (!ctx)
        return 1;
    struct pipe_sampler_view templat;
    filled_view(&templat, 0);
    int status = 0;
    for (int round = 0; round < rounds && status == 0; round++) {
        struct pipe_sampler_view *view = ctx->create_sampler_view(ctx, (struct pipe_resource *)resource, &templat);
        if (view)
            ctx->sampler_view_release(ctx, view);
        else
            status = 2;
    }
    ctx->destroy(ctx);
    return status;
}

/* A view whose template says its union is tex2d_from_buf while its target is a buffer (filled_view's member 3), made of
 * a resource and let go of. 0 when Mesa's view holds the template whole (2 nothing made, 10 plus a check of
 * view_as_templated); all is destroyed. */
int wc_caller_mixed_view(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *resource = ctx ? screen->resource_create(screen, &templat) : NULL;
    struct pipe_sampler_view view_templat;
    filled_view(&view_templat, 3);
    struct pipe_sampler_view *view = resource ? ctx->create_sampler_view(ctx, resource, &view_templat) : NULL;
    int status = 0;
    if (!view)
        status = 2;
    else if ((status = view_as_templated(view, &view_templat, resource, ctx)) != 0)
        status += 10;
    if (view)
        view_let_go(ctx, view);
    if (resource)
        resource_let_go(screen, resource);
    if (ctx)
        ctx->destroy(ctx);
    screen->destroy(screen);
    return status;
}

/* A context as Mesa's frontends make one (no private pointer, no flags), as an address (0 for none). */
uintptr_t wc_caller_context(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    return (uintptr_t)screen->context_create(screen, NULL, 0);
}

/* The context at `context` destroyed. */
void wc_caller_context_destroy(uintptr_t context)
{
    struct pipe_context *ctx = (struct pipe_context *)context;
    ctx->destroy(ctx);
}

/* Room for one entry past the largest bound of a list at slots (PIPE_MAX_SHADER_SAMPLER_VIEWS). */
#define WC_SLOTS_ROOM (PIPE_MAX_SHADER_SAMPLER_VIEWS + 1)

/* One list at slots given through the context at `context` as a hostile Mesa may give it, at the fragment stage where the
 * call has one: `call` 0 binds samplers (bind_sampler_states), 1 sets scissors (set_scissor_states), 2 viewports
 * (set_viewport_states), 3 binds sampler views (set_sampler_views, with `unbind` slots unbound after them; the others
 * have none), 4 makes vertex elements (create_vertex_elements_state, no slots: `start` unread) and gives back what was
 * made, 5 binds samplers from no list at all (bind_sampler_states given none: each slot none). `count` entries from slot `start`, each none (each scissor, viewport and vertex element zero), from a list with
 * WC_SLOTS_ROOM entries. 0, or 1 for no such call. */
int wc_caller_slots(uintptr_t context, int call, uint32_t start, uint32_t count, uint32_t unbind)
{
    struct pipe_context *ctx = (struct pipe_context *)context;
    static void *states[WC_SLOTS_ROOM];
    static struct pipe_sampler_view *views[WC_SLOTS_ROOM];
    static const struct pipe_scissor_state scissors[WC_SLOTS_ROOM];
    static const struct pipe_viewport_state viewports[WC_SLOTS_ROOM];
    static const struct pipe_vertex_element elements[WC_SLOTS_ROOM];
    void *made;
    switch (call) {
    case 0:
        ctx->bind_sampler_states(ctx, MESA_SHADER_FRAGMENT, start, count, states);
        return 0;
    case 1:
        ctx->set_scissor_states(ctx, start, count, scissors);
        return 0;
    case 2:
        ctx->set_viewport_states(ctx, start, count, viewports);
        return 0;
    case 3:
        ctx->set_sampler_views(ctx, MESA_SHADER_FRAGMENT, start, count, unbind, views);
        return 0;
    case 4:
        made = ctx->create_vertex_elements_state(ctx, count, elements);
        if (made)
            ctx->delete_vertex_elements_state(ctx, made);
        return 0;
    case 5:
        ctx->bind_sampler_states(ctx, MESA_SHADER_FRAGMENT, start, count, NULL);
        return 0;
    default:
        return 1;
    }
}

/* A view of a resource made and bound, then both let go of by Mesa (the view by the frontend, the resource by its last
 * reference) while the implementation keeps its own handles of them: C frees its part of each (serve.c then holds the
 * context alone). 0 when all holds (2 nothing made, 3 what serve.c holds); the context is destroyed, the screen not. */
int wc_caller_views_kept(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *resource = screen->resource_create(screen, &templat);
    struct pipe_sampler_view view_templat;
    filled_view(&view_templat, 0);
    struct pipe_sampler_view *view = ctx && resource ? ctx->create_sampler_view(ctx, resource, &view_templat) : NULL;
    int status = view ? 0 : 2;
    if (view) {
        ctx->set_sampler_views(ctx, MESA_SHADER_FRAGMENT, 0, 1, 0, &view);
        ctx->sampler_view_release(ctx, view);
    }
    if (resource)
        resource_let_go(screen, resource);
    if (status == 0 && wc_gallium_held(address) != 1)
        status = 3;
    if (ctx)
        ctx->destroy(ctx);
    return status;
}

/* A framebuffer naming the resources `a` (the first color buffer, the resolve) and `b` (the second color buffer, the
 * depth and stencil buffer), every other field a value of its own, the flags as given (tests/served.rs's
 * `framebuffer_set` states what the implementation must receive). */
static void filled_framebuffer(struct pipe_framebuffer_state *framebuffer, struct pipe_resource *a, struct pipe_resource *b, bool pls, bool downscale)
{
    memset(framebuffer, 0, sizeof *framebuffer);
    framebuffer->width = WC_TOP_BIT_32 + WC_PAST_16_BITS + 1001;
    framebuffer->height = WC_TOP_BIT_32 + WC_PAST_16_BITS + 1002;
    framebuffer->layers = WC_TOP_BIT_16 + 1003;
    framebuffer->samples = 4;
    framebuffer->nr_cbufs = 2;
    framebuffer->pls_enabled = pls;
    framebuffer->downscale_cbufs = downscale;
    framebuffer->_pad = 5;
    framebuffer->viewmask = 7;
    for (unsigned i = 0; i < PIPE_MAX_COLOR_BUFS; i++) {
        struct pipe_surface *surface = &framebuffer->cbufs[i];
        surface->reference.count = -(int32_t)(WC_PAST_16_BITS + 10 + i);
        surface->format = WC_PAST_8_BITS + 20 + i;
        surface->nr_samples = WC_PAST_8_BITS + 30 + i;
        surface->first_layer = WC_PAST_8_BITS + 40 + i;
        surface->last_layer = WC_PAST_8_BITS + 50 + i;
        surface->level = WC_TOP_BIT_32 + WC_PAST_16_BITS + 60 + i;
        surface->texture = i == 0 ? a : i == 1 ? b : NULL;
    }
    framebuffer->zsbuf.reference.count = -(int32_t)(WC_PAST_16_BITS + 70);
    framebuffer->zsbuf.format = WC_PAST_8_BITS + 71;
    framebuffer->zsbuf.nr_samples = WC_PAST_8_BITS + 72;
    framebuffer->zsbuf.first_layer = WC_PAST_8_BITS + 73;
    framebuffer->zsbuf.last_layer = WC_PAST_8_BITS + 74;
    framebuffer->zsbuf.level = WC_TOP_BIT_32 + WC_PAST_16_BITS + 75;
    framebuffer->zsbuf.texture = b;
    framebuffer->resolve = a;
}

/* A framebuffer of two resources of the first screen set twice (each flag both ways); then as Mesa never would: none,
 * and one naming a resource of the second screen, which the first never made (refused: neither reaches anything). 0
 * when every object was made, else 2; the resources are let go of and both screens destroyed. */
int wc_caller_framebuffer(uintptr_t first, uintptr_t second)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_context *ctx = one->context_create(one, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *a = one->resource_create(one, &templat), *b = one->resource_create(one, &templat);
    struct pipe_resource *other = two->resource_create(two, &templat);
    int status = 0;
    if (!ctx || !a || !b || !other) {
        status = 2;
    } else {
        struct pipe_framebuffer_state framebuffer;
        filled_framebuffer(&framebuffer, a, b, true, false);
        ctx->set_framebuffer_state(ctx, &framebuffer);
        filled_framebuffer(&framebuffer, a, b, false, true);
        ctx->set_framebuffer_state(ctx, &framebuffer);
        ctx->set_framebuffer_state(ctx, NULL);
        framebuffer.cbufs[3].texture = other;
        ctx->set_framebuffer_state(ctx, &framebuffer);
    }
    if (other)
        resource_let_go(two, other);
    if (b)
        resource_let_go(one, b);
    if (a)
        resource_let_go(one, a);
    if (ctx)
        ctx->destroy(ctx);
    two->destroy(two);
    one->destroy(one);
    return status;
}

/* A blit to `dst` from `src`, every other field a value of its own, each flag as `flags` (alpha_blend the other way)
 * and `rectangles` window rectangles counted, all of them filled (tests/served.rs's `blit_done` states what the
 * implementation must receive). */
static void filled_blit(struct pipe_blit_info *info, struct pipe_resource *dst, struct pipe_resource *src, bool flags, unsigned rectangles)
{
    memset(info, 0, sizeof *info);
    info->dst.resource = dst;
    info->dst.level = WC_TOP_BIT_32 + WC_PAST_16_BITS + 1;
    info->dst.box.x = -(int32_t)(WC_PAST_16_BITS + 2);
    info->dst.box.width = -(int32_t)(WC_PAST_16_BITS + 3);
    info->dst.box.y = -(int32_t)(WC_PAST_16_BITS + 4);
    info->dst.box.height = -(int32_t)(WC_PAST_16_BITS + 5);
    info->dst.box.z = (int16_t)-(int32_t)(WC_PAST_8_BITS + 6);
    info->dst.box.depth = (int16_t)-(int32_t)(WC_PAST_8_BITS + 7);
    info->dst.format = (enum pipe_format)(WC_TOP_BIT_32 + WC_PAST_16_BITS + 8);
    info->src.resource = src;
    info->src.level = WC_TOP_BIT_32 + WC_PAST_16_BITS + 11;
    info->src.box.x = -(int32_t)(WC_PAST_16_BITS + 12);
    info->src.box.width = -(int32_t)(WC_PAST_16_BITS + 13);
    info->src.box.y = -(int32_t)(WC_PAST_16_BITS + 14);
    info->src.box.height = -(int32_t)(WC_PAST_16_BITS + 15);
    info->src.box.z = (int16_t)-(int32_t)(WC_PAST_8_BITS + 16);
    info->src.box.depth = (int16_t)-(int32_t)(WC_PAST_8_BITS + 17);
    info->src.format = (enum pipe_format)(WC_TOP_BIT_32 + WC_PAST_16_BITS + 18);
    info->mask = WC_TOP_BIT_32 + WC_PAST_16_BITS + 21;
    info->filter = WC_TOP_BIT_32 + WC_PAST_16_BITS + 22;
    info->dst_sample = 23;
    info->sample0_only = flags;
    info->scissor_enable = flags;
    info->scissor.minx = WC_TOP_BIT_32 + WC_PAST_16_BITS + 24;
    info->scissor.miny = WC_TOP_BIT_32 + WC_PAST_16_BITS + 25;
    info->scissor.maxx = WC_TOP_BIT_32 + WC_PAST_16_BITS + 26;
    info->scissor.maxy = WC_TOP_BIT_32 + WC_PAST_16_BITS + 27;
    info->swizzle_enable = flags;
    for (unsigned i = 0; i < 4; i++)
        info->swizzle[i] = (uint8_t)(31 + i);
    info->window_rectangle_include = flags;
    info->num_window_rectangles = rectangles;
    for (unsigned i = 0; i < PIPE_MAX_WINDOW_RECTANGLES; i++) {
        info->window_rectangles[i].minx = WC_TOP_BIT_32 + WC_PAST_16_BITS + 40 + 4 * i;
        info->window_rectangles[i].miny = WC_TOP_BIT_32 + WC_PAST_16_BITS + 41 + 4 * i;
        info->window_rectangles[i].maxx = WC_TOP_BIT_32 + WC_PAST_16_BITS + 42 + 4 * i;
        info->window_rectangles[i].maxy = WC_TOP_BIT_32 + WC_PAST_16_BITS + 43 + 4 * i;
    }
    info->render_condition_enable = flags;
    info->alpha_blend = !flags;
}

/* Blits between two resources of the first screen (each flag both ways, every window rectangle counted and none, and
 * one of no destination); then as Mesa never would: none, one window rectangle past their bound, UINT32_MAX of them
 * and their bound plus 2^16 and plus 2^31,
 * and one naming a resource of the second screen, which the first never made, as its destination, then as its source
 * (refused: none reaches anything). 0 when every object was made, else 2; the resources are let go of and both screens
 * destroyed. */
int wc_caller_blit(uintptr_t first, uintptr_t second)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_context *ctx = one->context_create(one, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *a = one->resource_create(one, &templat), *b = one->resource_create(one, &templat);
    struct pipe_resource *other = two->resource_create(two, &templat);
    int status = 0;
    if (!ctx || !a || !b || !other) {
        status = 2;
    } else {
        struct pipe_blit_info info;
        filled_blit(&info, b, a, true, PIPE_MAX_WINDOW_RECTANGLES);
        ctx->blit(ctx, &info);
        filled_blit(&info, a, b, false, 0);
        ctx->blit(ctx, &info);
        filled_blit(&info, NULL, a, true, 1);
        ctx->blit(ctx, &info);
        ctx->blit(ctx, NULL);
        filled_blit(&info, b, a, true, PIPE_MAX_WINDOW_RECTANGLES + 1);
        ctx->blit(ctx, &info);
        filled_blit(&info, b, a, true, UINT32_MAX);
        ctx->blit(ctx, &info);
        /* (Counts a copy through 16 bits, or without the top bit, would read as all of them.) */
        filled_blit(&info, b, a, true, WC_PAST_16_BITS + PIPE_MAX_WINDOW_RECTANGLES);
        ctx->blit(ctx, &info);
        filled_blit(&info, b, a, true, WC_TOP_BIT_32 + PIPE_MAX_WINDOW_RECTANGLES);
        ctx->blit(ctx, &info);
        filled_blit(&info, other, a, true, 0);
        ctx->blit(ctx, &info);
        filled_blit(&info, b, other, true, 0);
        ctx->blit(ctx, &info);
    }
    if (other)
        resource_let_go(two, other);
    if (b)
        resource_let_go(one, b);
    if (a)
        resource_let_go(one, a);
    if (ctx)
        ctx->destroy(ctx);
    two->destroy(two);
    one->destroy(one);
    return status;
}

/* A box of values of its own from `at` (tests/served.rs's `copied`): each whole number past its narrower type and
 * negative, so its sign bit is set. */
static void filled_box(struct pipe_box *box, unsigned at)
{
    memset(box, 0, sizeof *box);
    box->x = -(int32_t)(WC_PAST_16_BITS + at);
    box->width = -(int32_t)(WC_PAST_16_BITS + at + 1);
    box->y = -(int32_t)(WC_PAST_16_BITS + at + 2);
    box->height = -(int32_t)(WC_PAST_16_BITS + at + 3);
    box->z = (int16_t)-(int32_t)(WC_PAST_8_BITS + at + 4);
    box->depth = (int16_t)-(int32_t)(WC_PAST_8_BITS + at + 5);
}

/* A region of the first screen's second resource copied to its first, each number a value of its own, and the second
 * resource flushed; then as Mesa never would: no destination, no source, no box, and a resource of the second screen as
 * the destination, then as the source; no resource flushed, and the second screen's (refused: none reaches anything).
 * 0 when every object was made, else 2; the resources are let go of and both screens destroyed. */
int wc_caller_copy(uintptr_t first, uintptr_t second)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_context *ctx = one->context_create(one, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *a = one->resource_create(one, &templat), *b = one->resource_create(one, &templat);
    struct pipe_resource *other = two->resource_create(two, &templat);
    int status = 0;
    if (!ctx || !a || !b || !other) {
        status = 2;
    } else {
        const unsigned top = WC_TOP_BIT_32 + WC_PAST_16_BITS;
        struct pipe_box box;
        filled_box(&box, 50);
        ctx->resource_copy_region(ctx, a, top + 1, top + 2, top + 3, top + 4, b, top + 5, &box);
        ctx->flush_resource(ctx, b);
        ctx->resource_copy_region(ctx, NULL, top + 1, top + 2, top + 3, top + 4, b, top + 5, &box);
        ctx->resource_copy_region(ctx, a, top + 1, top + 2, top + 3, top + 4, NULL, top + 5, &box);
        ctx->resource_copy_region(ctx, a, top + 1, top + 2, top + 3, top + 4, b, top + 5, NULL);
        ctx->resource_copy_region(ctx, other, top + 1, top + 2, top + 3, top + 4, b, top + 5, &box);
        ctx->resource_copy_region(ctx, a, top + 1, top + 2, top + 3, top + 4, other, top + 5, &box);
        ctx->flush_resource(ctx, NULL);
        ctx->flush_resource(ctx, other);
    }
    if (other)
        resource_let_go(two, other);
    if (b)
        resource_let_go(one, b);
    if (a)
        resource_let_go(one, a);
    if (ctx)
        ctx->destroy(ctx);
    two->destroy(two);
    one->destroy(one);
    return status;
}

/* Mipmaps of the first screen's resource generated, each number a value of its own (a format past Mesa's table too:
 * the glue carries it whole), then as Mesa never would: no resource, and the second screen's resource (refused: none
 * reaches anything). Each call's answer is written to `answers` (WC_MIPMAP_CALLS of them, 1 for true). 0 when every
 * object was made, else 2; the resources are let go of and both screens destroyed. */
#define WC_MIPMAP_CALLS 3
int wc_caller_mipmap(uintptr_t first, uintptr_t second, uint8_t *answers)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_context *ctx = one->context_create(one, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *a = one->resource_create(one, &templat);
    struct pipe_resource *other = two->resource_create(two, &templat);
    int status = 0;
    memset(answers, 0xee, WC_MIPMAP_CALLS);
    if (!ctx || !a || !other) {
        status = 2;
    } else {
        const unsigned top = WC_TOP_BIT_32 + WC_PAST_16_BITS;
        const enum pipe_format format = (enum pipe_format)(WC_PAST_16_BITS + 5);
        answers[0] = ctx->generate_mipmap(ctx, a, format, top + 1, top + 2, top + 3, top + 4);
        answers[1] = ctx->generate_mipmap(ctx, NULL, format, top + 1, top + 2, top + 3, top + 4);
        answers[2] = ctx->generate_mipmap(ctx, other, format, top + 1, top + 2, top + 3, top + 4);
    }
    if (other)
        resource_let_go(two, other);
    if (a)
        resource_let_go(one, a);
    if (ctx)
        ctx->destroy(ctx);
    two->destroy(two);
    one->destroy(one);
    return status;
}

/* Buffers cleared through a context of the screen, each number a value of its own: with a scissor, then with none; then
 * as Mesa never would, with no color (refused: it reaches nothing). 0 when the context was made, else 2; the context
 * and the screen are destroyed. */
int wc_caller_clear(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    int status = 0;
    if (!ctx) {
        status = 2;
    } else {
        const unsigned top = WC_TOP_BIT_32 + WC_PAST_16_BITS;
        struct pipe_scissor_state scissor;
        memset(&scissor, 0, sizeof scissor);
        scissor.minx = 0x8001;
        scissor.miny = 0x8002;
        scissor.maxx = 0x8003;
        scissor.maxy = 0x8004;
        union pipe_color_union color;
        color.ui[0] = top + 3;
        color.ui[1] = top + 4;
        color.ui[2] = top + 5;
        color.ui[3] = top + 6;
        ctx->clear(ctx, top + 1, top + 2, 0xa5, &scissor, &color, -0.1875, top + 7);
        ctx->clear(ctx, top + 8, top + 9, 0x5a, NULL, &color, 1e300, top + 10);
        ctx->clear(ctx, top + 1, top + 2, 0xa5, &scissor, NULL, -0.1875, top + 7);
        ctx->destroy(ctx);
    }
    screen->destroy(screen);
    return status;
}

/* A surface naming `texture`, each field a value of its own past the width a narrower copy would keep (as
 * `filled_framebuffer`'s first color buffer; tests/served.rs's `surface_of` states it). */
static void filled_surface(struct pipe_surface *surface, struct pipe_resource *texture)
{
    memset(surface, 0, sizeof *surface);
    surface->reference.count = -(int32_t)(WC_PAST_16_BITS + 10);
    surface->format = WC_PAST_8_BITS + 20;
    surface->nr_samples = WC_PAST_8_BITS + 30;
    surface->first_layer = WC_PAST_8_BITS + 40;
    surface->last_layer = WC_PAST_8_BITS + 50;
    surface->level = WC_TOP_BIT_32 + WC_PAST_16_BITS + 60;
    surface->texture = texture;
}

/* A grid naming `indirect` and `count` (each a resource or none), each number a value of its own with its top bit set
 * (tests/served.rs's `grid_launched` states it). Its global buffers, which the trait does not carry, none. */
static void filled_grid(struct pipe_grid_info *grid, struct pipe_resource *indirect, struct pipe_resource *count)
{
    const unsigned top = WC_TOP_BIT_32 + WC_PAST_16_BITS;
    memset(grid, 0, sizeof *grid);
    grid->variable_shared_mem = top + 101;
    grid->work_dim = top + 102;
    for (unsigned i = 0; i < 3; i++) {
        grid->block[i] = top + 110 + i;
        grid->last_block[i] = top + 120 + i;
        grid->grid[i] = top + 130 + i;
        grid->grid_base[i] = top + 140 + i;
    }
    grid->indirect = indirect;
    grid->indirect_offset = top + 151;
    grid->indirect_stride = top + 152;
    grid->draw_count = top + 153;
    grid->indirect_draw_count_offset = top + 154;
    grid->indirect_draw_count = count;
}

/* Surfaces cleared and grids launched through a context of the first screen, each number a value of its own: a color
 * target with the render condition and without it, a depth and stencil surface without it and with it, and a grid naming the first screen's
 * resource as its indirect buffer, then as its count; then as Mesa never would, each refused (reaching nothing): a
 * surface naming the second screen's resource, no surface, no color, a grid naming the second screen's resource as its
 * indirect buffer, then as its count, no grid. 0 when the context and both resources were made, else 2; everything is let go of and both screens destroyed. */
int wc_caller_clear_surfaces(uintptr_t first, uintptr_t second)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_context *ctx = one->context_create(one, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *a = one->resource_create(one, &templat);
    struct pipe_resource *other = two->resource_create(two, &templat);
    int status = 0;
    if (!ctx || !a || !other) {
        status = 2;
    } else {
        const unsigned top = WC_TOP_BIT_32 + WC_PAST_16_BITS;
        struct pipe_surface surface, foreign;
        filled_surface(&surface, a);
        filled_surface(&foreign, other);
        union pipe_color_union color;
        color.ui[0] = top + 3;
        color.ui[1] = top + 4;
        color.ui[2] = top + 5;
        color.ui[3] = top + 6;
        struct pipe_grid_info grid;
        ctx->clear_render_target(ctx, &surface, &color, top + 11, top + 12, top + 13, top + 14, true);
        ctx->clear_depth_stencil(ctx, &surface, top + 21, -0.1875, top + 22, top + 23, top + 24, top + 25, top + 26, false);
        ctx->clear_render_target(ctx, &surface, &color, top + 11, top + 12, top + 13, top + 14, false);
        ctx->clear_depth_stencil(ctx, &surface, top + 21, -0.1875, top + 22, top + 23, top + 24, top + 25, top + 26, true);
        filled_grid(&grid, a, NULL);
        ctx->launch_grid(ctx, &grid);
        filled_grid(&grid, NULL, a);
        ctx->launch_grid(ctx, &grid);
        ctx->clear_render_target(ctx, &foreign, &color, top + 11, top + 12, top + 13, top + 14, true);
        ctx->clear_render_target(ctx, NULL, &color, top + 11, top + 12, top + 13, top + 14, true);
        ctx->clear_render_target(ctx, &surface, NULL, top + 11, top + 12, top + 13, top + 14, true);
        ctx->clear_depth_stencil(ctx, &foreign, top + 21, -0.1875, top + 22, top + 23, top + 24, top + 25, top + 26, false);
        ctx->clear_depth_stencil(ctx, NULL, top + 21, -0.1875, top + 22, top + 23, top + 24, top + 25, top + 26, false);
        filled_grid(&grid, other, NULL);
        ctx->launch_grid(ctx, &grid);
        filled_grid(&grid, NULL, other);
        ctx->launch_grid(ctx, &grid);
        ctx->launch_grid(ctx, NULL);
    }
    if (other)
        resource_let_go(two, other);
    if (a)
        resource_let_go(one, a);
    if (ctx)
        ctx->destroy(ctx);
    two->destroy(two);
    one->destroy(one);
    return status;
}

/* Vertex buffers and shader buffers set through a context of the first screen, each number a value of its own: three
 * vertex buffers (the first screen's resource, none, and a user buffer whose memory, an address never handed out, the
 * glue must not read), then none; two shader buffers of a stage past Mesa's table (the resource and none), then a count
 * with none given (the slots unbound), then the first alone, and a count of 0 with buffers given while the next allocation is refused (none is
 * made). Then each refused (reaching nothing): either list when its copy's allocation is refused, and as Mesa never would,
 * a vertex buffer or a shader buffer naming the second screen's resource and a count of vertex buffers with none given. 0 when the context
 * and both resources were made, else 2; everything is let go of and both screens destroyed. */
int wc_caller_buffers(uintptr_t first, uintptr_t second)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_context *ctx = one->context_create(one, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *a = one->resource_create(one, &templat);
    struct pipe_resource *other = two->resource_create(two, &templat);
    int status = 0;
    if (!ctx || !a || !other) {
        status = 2;
    } else {
        const unsigned top = WC_TOP_BIT_32 + WC_PAST_16_BITS;
        struct pipe_vertex_buffer vertex[3];
        memset(vertex, 0, sizeof vertex);
        vertex[0].buffer_offset = top + 31;
        vertex[0].buffer.resource = a;
        vertex[1].buffer_offset = top + 32;
        vertex[2].is_user_buffer = true;
        vertex[2].buffer_offset = top + 33;
        vertex[2].buffer.user = WC_NEVER_HANDED_OUT;
        ctx->set_vertex_buffers(ctx, 3, vertex);
        ctx->set_vertex_buffers(ctx, 0, NULL);
        struct pipe_shader_buffer shader[2];
        memset(shader, 0, sizeof shader);
        shader[0].buffer = a;
        shader[0].buffer_offset = top + 43;
        shader[0].buffer_size = top + 44;
        shader[1].buffer_offset = top + 45;
        shader[1].buffer_size = top + 46;
        const mesa_shader_stage stage = (mesa_shader_stage)(WC_PAST_16_BITS + 4);
        ctx->set_shader_buffers(ctx, stage, top + 41, 2, shader, top + 42);
        ctx->set_shader_buffers(ctx, stage, top + 47, 3, NULL, top + 48);
        ctx->set_shader_buffers(ctx, stage, top + 51, 1, shader, top + 52);
        /* Buffers given with a count of 0 copy none: with the next allocation refused the call still reaches. */
        wc_gallium_refuse_allocation(0);
        ctx->set_shader_buffers(ctx, stage, top + 49, 0, shader, top + 50);
        /* Out of memory for a copy: refused. */
        wc_gallium_refuse_allocation(0);
        ctx->set_shader_buffers(ctx, stage, top + 41, 2, shader, top + 42);
        wc_gallium_refuse_allocation(0);
        ctx->set_vertex_buffers(ctx, 3, vertex);
        wc_gallium_refuse_allocation(-1);
        vertex[0].buffer.resource = other;
        ctx->set_vertex_buffers(ctx, 1, vertex);
        ctx->set_vertex_buffers(ctx, 2, NULL);
        shader[0].buffer = other;
        ctx->set_shader_buffers(ctx, stage, top + 41, 2, shader, top + 42);
    }
    if (other)
        resource_let_go(two, other);
    if (a)
        resource_let_go(one, a);
    if (ctx)
        ctx->destroy(ctx);
    two->destroy(two);
    one->destroy(one);
    return status;
}

/* Shader images set through a context of the first screen (tests/served.rs's `images_run`): five views of a stage past
 * Mesa's table, each number a value of its own: a view of the first screen's texture (`tex` read), of its buffer
 * (`buf`), of the buffer with PIPE_IMAGE_ACCESS_TEX2D_FROM_BUFFER and the read and write bits (`tex2d_from_buf`: llvmpipe
 * tests the one bit), of no resource whose union holds numbers (none read), and of the texture with
 * PIPE_IMAGE_ACCESS_TEX2D_FROM_BUFFER (`tex` still: a texture's view reads `tex` whatever its access says). The two views
 * of the texture give its two flags each value, and different values from each other; then a count with none given (the slots unbound), the first view alone, and views given with a count of 0 while
 * the next allocation is refused (none is made). Then each refused (reaching nothing): the
 * allocation of C's copy refused, and as Mesa never would, a view of the second screen's resource. 0 when the context
 * and the three resources were made, else 2; everything is let go of and both screens destroyed. */
int wc_caller_images(uintptr_t first, uintptr_t second)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_context *ctx = one->context_create(one, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *texture = one->resource_create(one, &templat);
    templat.target = PIPE_BUFFER;
    struct pipe_resource *buffer = one->resource_create(one, &templat);
    struct pipe_resource *other = two->resource_create(two, &templat);
    int status = 0;
    if (!ctx || !texture || !buffer || !other) {
        status = 2;
    } else {
        const unsigned top = WC_TOP_BIT_32 + WC_PAST_16_BITS;
        struct pipe_image_view images[5];
        memset(images, 0, sizeof images);
        for (unsigned i = 0; i < 5; i++) {
            images[i].format = (enum pipe_format)(5262 + i);
            images[i].access = (uint16_t)(WC_TOP_BIT_16 + 1 + i);
            images[i].shader_access = (uint16_t)(WC_TOP_BIT_16 + 11 + i);
        }
        images[0].resource = texture;
        images[0].u.tex.first_layer = WC_TOP_BIT_16 + 21;
        images[0].u.tex.last_layer = WC_TOP_BIT_16 + 22;
        images[0].u.tex.level = 0x80 + 23;
        images[0].u.tex.single_layer_view = true;
        images[0].u.tex.is_2d_view_of_3d = false;
        images[1].resource = buffer;
        images[1].u.buf.offset = top + 31;
        images[1].u.buf.size = top + 32;
        images[2].resource = buffer;
        images[2].access = (uint16_t)(WC_TOP_BIT_16 + PIPE_IMAGE_ACCESS_TEX2D_FROM_BUFFER + PIPE_IMAGE_ACCESS_READ_WRITE);
        images[2].u.tex2d_from_buf.offset = top + 41;
        images[2].u.tex2d_from_buf.row_stride = WC_TOP_BIT_16 + 42;
        images[2].u.tex2d_from_buf.width = WC_TOP_BIT_16 + 43;
        images[2].u.tex2d_from_buf.height = WC_TOP_BIT_16 + 44;
        images[3].u.buf.offset = top + 51;
        images[3].u.buf.size = top + 52;
        images[4].resource = texture;
        images[4].access = (uint16_t)(WC_TOP_BIT_16 + PIPE_IMAGE_ACCESS_TEX2D_FROM_BUFFER);
        images[4].u.tex.first_layer = WC_TOP_BIT_16 + 71;
        images[4].u.tex.last_layer = WC_TOP_BIT_16 + 72;
        images[4].u.tex.level = 0x80 + 73;
        images[4].u.tex.single_layer_view = false;
        images[4].u.tex.is_2d_view_of_3d = true;
        const mesa_shader_stage stage = (mesa_shader_stage)(WC_PAST_16_BITS + 5);
        ctx->set_shader_images(ctx, stage, top + 61, 5, top + 62, images);
        ctx->set_shader_images(ctx, stage, top + 63, 2, top + 64, NULL);
        ctx->set_shader_images(ctx, stage, top + 67, 1, top + 68, images);
        /* Views given with a count of 0 copy none: with the next allocation refused the call still reaches. */
        wc_gallium_refuse_allocation(0);
        ctx->set_shader_images(ctx, stage, top + 65, 0, top + 66, images);
        /* Out of memory for a copy: refused. */
        wc_gallium_refuse_allocation(0);
        ctx->set_shader_images(ctx, stage, top + 61, 4, top + 62, images);
        wc_gallium_refuse_allocation(-1);
        images[1].resource = other;
        ctx->set_shader_images(ctx, stage, top + 61, 2, top + 62, images);
    }
    if (other)
        resource_let_go(two, other);
    if (buffer)
        resource_let_go(one, buffer);
    if (texture)
        resource_let_go(one, texture);
    if (ctx)
        ctx->destroy(ctx);
    two->destroy(two);
    one->destroy(one);
    return status;
}

/* The frontend's drawable flush_frontbuffer carries (tests/served.rs's DRAWABLE): each half of its 64 bits a value of its
 * own, the top bit of each set. */
#define WC_DRAWABLE 0x8001000280030004ull

/* The first screen's resource flushed to the frontend's drawable through no context with no boxes, then through its
 * second context with two boxes (`filled_box` from 60 and from 70), then with one box (the one from 70, as drisw's
 * copy-sub-buffer gives one), each number a value of its own; then as Mesa never
 * would: no resource, a count with no boxes, the second screen's resource, the second screen's context, and the
 * allocation of C's copy of the boxes refused (each reaching nothing). 0 when every object was made, else 2; the objects
 * are let go of and both screens destroyed. */
/* The boxes wc_caller_frontbuffer gives, which wc_caller_scribble changes (each byte 0xee): its own, refilled before each
 * call that reaches the implementation, so each call is given `filled_box` from 60 and from 70. */
static struct pipe_box wc_frontbuffer_boxes[2];

static struct pipe_box *frontbuffer_boxes_filled(void)
{
    filled_box(&wc_frontbuffer_boxes[0], 60);
    filled_box(&wc_frontbuffer_boxes[1], 70);
    return wc_frontbuffer_boxes;
}

int wc_caller_frontbuffer(uintptr_t first, uintptr_t second)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_context *earlier = one->context_create(one, NULL, 0);
    struct pipe_context *ctx = one->context_create(one, NULL, 0);
    struct pipe_context *elsewhere = two->context_create(two, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *a = one->resource_create(one, &templat);
    struct pipe_resource *other = two->resource_create(two, &templat);
    int status = 0;
    if (!earlier || !ctx || !elsewhere || !a || !other) {
        status = 2;
    } else {
        const unsigned top = WC_TOP_BIT_32 + WC_PAST_16_BITS;
        void *drawable = (void *)(uintptr_t)WC_DRAWABLE;
        one->flush_frontbuffer(one, NULL, a, top + 1, top + 2, drawable, 0, NULL);
        one->flush_frontbuffer(one, ctx, a, top + 3, top + 4, drawable, 2, frontbuffer_boxes_filled());
        one->flush_frontbuffer(one, ctx, a, top + 7, top + 8, drawable, 1, &frontbuffer_boxes_filled()[1]);
        struct pipe_box *boxes = frontbuffer_boxes_filled();
        one->flush_frontbuffer(one, ctx, NULL, top + 5, top + 6, drawable, 2, boxes);
        one->flush_frontbuffer(one, ctx, a, top + 5, top + 6, drawable, 1, NULL);
        one->flush_frontbuffer(one, ctx, other, top + 5, top + 6, drawable, 2, boxes);
        one->flush_frontbuffer(one, elsewhere, a, top + 5, top + 6, drawable, 2, boxes);
        wc_gallium_refuse_allocation(0);
        one->flush_frontbuffer(one, ctx, a, top + 5, top + 6, drawable, 2, boxes);
        wc_gallium_refuse_allocation(-1);
    }
    if (other)
        resource_let_go(two, other);
    if (a)
        resource_let_go(one, a);
    if (ctx)
        ctx->destroy(ctx);
    if (earlier)
        earlier->destroy(earlier);
    if (elsewhere)
        elsewhere->destroy(elsewhere);
    two->destroy(two);
    one->destroy(one);
    return status;
}

/* The byte Mesa's union of a result holds before a query is read: a byte no answer gives. */
#define WC_UNTOUCHED 0xa5

/* The size of Mesa's union of a query's result (tests/served.rs states the bytes the implementation was lent by it). */
uintptr_t wc_caller_query_result_size(void)
{
    return sizeof(union pipe_query_result);
}

/* Whether Mesa's union reads as the implementation's answer: the bytes of `name` from the first, the rest zero, where
 * `ready`; else as Mesa left it (each byte WC_UNTOUCHED). */
static int result_as(const union pipe_query_result *result, const char *name, int ready)
{
    const uint8_t *bytes = (const uint8_t *)result;
    const size_t named = strlen(name);
    for (size_t i = 0; i < sizeof *result; i++) {
        const uint8_t expected = !ready ? WC_UNTOUCHED : i < named ? (uint8_t)name[i] : 0;
        if (bytes[i] != expected)
            return 0;
    }
    return 1;
}

/* A query read into `result` (set to WC_UNTOUCHED first): 1 when the answer is `ready` and the union reads as `name`'s
 * answer (`result_as`). */
static int read_as(struct pipe_context *ctx, struct pipe_query *query, bool wait, const char *name, int ready)
{
    union pipe_query_result result;
    memset(&result, WC_UNTOUCHED, sizeof result);
    return ctx->get_query_result(ctx, query, wait, &result) == (ready != 0) && result_as(&result, name, ready);
}

/* Queries of the first screen through their lives: an occlusion counter made, begun, ended, read and made the render
 * condition; a timestamp made, ended, read and made the render condition; the render condition taken off; the counter
 * begun again and destroyed while active, the timestamp and a finished query (never ended) destroyed. As Mesa never
 * would: the counter begun twice, read and made the render condition while active, ended twice; the timestamp begun;
 * a result read into no union; a query of the second screen's context, and a key never handed out, begun, ended, read,
 * made the render condition and destroyed through the first's (each refused, reaching nothing). The implementation
 * answers `ready` (results and ends of only-ended queries). 0 when C sees each answer as stated, 2 when an object was
 * not made, 3 when an answer is not; the contexts and both screens are destroyed. */
int wc_caller_queries(uintptr_t first, uintptr_t second, int ready)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_context *ctx = one->context_create(one, NULL, 0), *other = two->context_create(two, NULL, 0);
    struct pipe_query *counter = NULL, *stamp = NULL, *finished = NULL, *elsewhere = NULL;
    struct pipe_query *never = (struct pipe_query *)WC_NEVER_HANDED_OUT;
    int status = 0;
    if (ctx && other) {
        counter = ctx->create_query(ctx, PIPE_QUERY_OCCLUSION_COUNTER, WC_TOP_BIT_32 + WC_PAST_16_BITS + 1);
        stamp = ctx->create_query(ctx, PIPE_QUERY_TIMESTAMP, WC_TOP_BIT_32 + WC_PAST_16_BITS + 2);
        finished = ctx->create_query(ctx, PIPE_QUERY_GPU_FINISHED, 3);
        elsewhere = other->create_query(other, PIPE_QUERY_OCCLUSION_COUNTER, 4);
    }
    if (!counter || !stamp || !finished || !elsewhere) {
        status = 2;
    } else {
        int wrong = 0;
        wrong |= !ctx->begin_query(ctx, counter);
        wrong |= ctx->begin_query(ctx, counter);
        wrong |= !read_as(ctx, counter, true, "", 0);
        ctx->render_condition(ctx, counter, true, PIPE_RENDER_COND_WAIT);
        wrong |= !ctx->end_query(ctx, counter);
        wrong |= ctx->end_query(ctx, counter);
        wrong |= !read_as(ctx, counter, true, "get_query_result", ready);
        ctx->render_condition(ctx, counter, false, PIPE_RENDER_COND_BY_REGION_NO_WAIT);
        wrong |= ctx->end_query(ctx, stamp) != (ready != 0);
        wrong |= ctx->begin_query(ctx, stamp);
        wrong |= !read_as(ctx, stamp, false, "get_query_result_end_only_query", ready);
        ctx->render_condition(ctx, stamp, true, PIPE_RENDER_COND_NO_WAIT);
        ctx->render_condition(ctx, NULL, false, PIPE_RENDER_COND_BY_REGION_WAIT);
        wrong |= ctx->get_query_result(ctx, counter, true, NULL);
        struct pipe_query *refused[2] = {elsewhere, never};
        for (int i = 0; i < 2; i++) {
            wrong |= ctx->begin_query(ctx, refused[i]);
            wrong |= ctx->end_query(ctx, refused[i]);
            wrong |= !read_as(ctx, refused[i], true, "", 0);
            ctx->render_condition(ctx, refused[i], true, PIPE_RENDER_COND_WAIT);
            ctx->destroy_query(ctx, refused[i]);
        }
        wrong |= !ctx->begin_query(ctx, counter);
        ctx->destroy_query(ctx, counter);
        ctx->destroy_query(ctx, stamp);
        ctx->destroy_query(ctx, finished);
        if (wrong)
            status = 3;
    }
    if (elsewhere)
        other->destroy_query(other, elsewhere);
    if (other)
        other->destroy(other);
    if (ctx)
        ctx->destroy(ctx);
    two->destroy(two);
    one->destroy(one);
    return status;
}

/* A query's life as Mesa lives it, its answers unread: made, begun, ended, read, made the render condition, begun again
 * and destroyed while active; a timestamp made, ended, read, made the render condition and destroyed. For an
 * implementation that panics at one of these calls. The context and the screen are destroyed. */
void wc_caller_query_life(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    if (ctx) {
        union pipe_query_result result;
        struct pipe_query *counter = ctx->create_query(ctx, PIPE_QUERY_OCCLUSION_COUNTER, 1);
        struct pipe_query *stamp = ctx->create_query(ctx, PIPE_QUERY_TIMESTAMP, 2);
        ctx->begin_query(ctx, counter);
        ctx->end_query(ctx, counter);
        ctx->get_query_result(ctx, counter, true, &result);
        ctx->render_condition(ctx, counter, true, PIPE_RENDER_COND_WAIT);
        ctx->begin_query(ctx, counter);
        ctx->destroy_query(ctx, counter);
        ctx->end_query(ctx, stamp);
        ctx->get_query_result(ctx, stamp, true, &result);
        ctx->render_condition(ctx, stamp, true, PIPE_RENDER_COND_WAIT);
        ctx->destroy_query(ctx, stamp);
        ctx->destroy(ctx);
    }
    screen->destroy(screen);
}

/* Fences of the first screen as Mesa keeps them: a flush asking a fence; the fence referenced twice more, waited on
 * through the context and through none, one reference let go and the fence waited on again (still held); a flush
 * whose fence replaces the one Mesa held (that one let go of once, kept by the other reference); the other reference
 * let go (the first fence's handle let go then, at its last); a flush asking no fence; a flush whose fence C cannot
 * allocate (the last fence let go, none given). As Mesa never would: a wait on no fence, a wait through the second screen's context, a reference of no pointer, a fence set
 * to itself. C's own fences are counted as it holds them (`wc_gallium_held`). 0 when each answer and count is as
 * stated, 2 when an object was not made, 3 when an answer or a count is not; the contexts and both screens are
 * destroyed. */
int wc_caller_fences(uintptr_t first, uintptr_t second)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_context *ctx = one->context_create(one, NULL, 0), *other = two->context_create(two, NULL, 0);
    struct pipe_fence_handle *fence = NULL, *copy = NULL, *second_copy = NULL;
    const uint64_t timeout = ((uint64_t)WC_TOP_BIT_32 << 32) + WC_PAST_16_BITS + 1;
    int status = 0;
    if (ctx && other)
        ctx->flush(ctx, &fence, PIPE_FLUSH_END_OF_FRAME);
    if (!ctx || !other || !fence) {
        status = 2;
    } else {
        int wrong = wc_gallium_held(first) != 2;
        one->fence_reference(one, &copy, fence);
        one->fence_reference(one, &second_copy, copy);
        wrong |= copy != fence || second_copy != fence;
        wrong |= !one->fence_finish(one, ctx, fence, timeout);
        wrong |= one->fence_finish(one, NULL, NULL, 7);
        wrong |= one->fence_finish(one, other, fence, 7);
        one->fence_reference(one, &second_copy, NULL);
        one->fence_reference(one, &copy, copy);
        one->fence_reference(one, NULL, fence);
        wrong |= second_copy != NULL || copy != fence;
        wrong |= !one->fence_finish(one, NULL, copy, 8);
        wrong |= wc_gallium_held(first) != 2;
        ctx->flush(ctx, &fence, 0);
        wrong |= !fence || fence == copy || wc_gallium_held(first) != 3;
        /* (Set to itself at its one reference: never let go.) */
        one->fence_reference(one, &fence, fence);
        wrong |= wc_gallium_held(first) != 3;
        one->fence_reference(one, &copy, NULL);
        wrong |= copy != NULL || wc_gallium_held(first) != 2;
        ctx->flush(ctx, NULL, PIPE_FLUSH_ASYNC);
        wrong |= wc_gallium_held(first) != 2;
        wrong |= !one->fence_finish(one, ctx, fence, 9);
        /* C's fence not allocated: Mesa's old fence let go and none given. */
        wc_gallium_refuse_allocation(0);
        ctx->flush(ctx, &fence, PIPE_FLUSH_END_OF_FRAME);
        wc_gallium_refuse_allocation(-1);
        wrong |= fence != NULL || wc_gallium_held(first) != 1;
        one->fence_reference(one, &fence, NULL);
        wrong |= fence != NULL || wc_gallium_held(first) != 1;
        if (wrong)
            status = 3;
    }
    if (other)
        other->destroy(other);
    if (ctx)
        ctx->destroy(ctx);
    two->destroy(two);
    one->destroy(one);
    return status;
}

/* A fence's life as Mesa lives it, its answers unread: a flush asking a fence, the fence referenced once more, waited
 * on, a flush replacing it, a flush asking none, every reference let go. For an implementation that panics at one of
 * these calls. The context and the screen are destroyed. */
void wc_caller_fence_life(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    if (ctx) {
        struct pipe_fence_handle *fence = NULL, *copy = NULL;
        ctx->flush(ctx, &fence, 0);
        screen->fence_reference(screen, &copy, fence);
        screen->fence_finish(screen, ctx, fence, 1);
        ctx->flush(ctx, &fence, 0);
        ctx->flush(ctx, NULL, 0);
        screen->fence_finish(screen, NULL, fence, 2);
        screen->fence_reference(screen, &copy, NULL);
        screen->fence_reference(screen, &fence, NULL);
        ctx->destroy(ctx);
    }
    screen->destroy(screen);
}

/* The bytes wc_caller_subdata gives: each a value of its own (tests/served.rs's `SUBDATA` states them). */
#define WC_SUBDATA_BYTES 300

/* The client's bytes wc_caller_subdata gives, which wc_caller_scribble changes. */
static uint8_t wc_subdata_client[WC_SUBDATA_BYTES];

/* The constants wc_caller_constant_buffers gives in client memory (tests/served.rs's CONSTANTS), which wc_caller_scribble
 * changes. */
#define WC_CONSTANT_BYTES 24
static uint8_t wc_constant_client[WC_CONSTANT_BYTES];

/* The most draws wc_caller_draw_listed gives, and its list, which wc_caller_scribble changes. */
#define WC_DRAW_LIST 4
static struct pipe_draw_start_count_bias wc_draw_list[WC_DRAW_LIST];

/* The client's memory changed (each byte 0xee), as another thread of the client may change it while a call is served:
 * the bytes wc_caller_subdata gives, the boxes wc_caller_frontbuffer gives, the list wc_caller_draw_listed gives and the
 * constants wc_caller_constant_buffers gives. */
void wc_caller_scribble(void)
{
    memset(wc_subdata_client, 0xee, sizeof wc_subdata_client);
    memset(wc_frontbuffer_boxes, 0xee, sizeof wc_frontbuffer_boxes);
    memset(wc_draw_list, 0xee, sizeof wc_draw_list);
    memset(wc_constant_client, 0xee, sizeof wc_constant_client);
}

/* The client's bytes wc_caller_subdata gives, as they are now: all WC_SUBDATA_BYTES of them, copied into `into`. */
void wc_caller_subdata_client(uint8_t *into)
{
    memcpy(into, wc_subdata_client, WC_SUBDATA_BYTES);
}

/* Data of the first screen's resource set from client bytes (WC_SUBDATA_BYTES of them, byte i being i * 7 + 3) and
 * from none (a length of 0, with no address and with one), then from the one byte at 1 and the two bytes at 2; then
 * as Mesa never would: a length with no bytes, no resource, the second screen's resource, and the allocation of C's
 * copy refused (each reaching nothing). 0 when every object was made, else 2; the resources are let go of and both
 * screens destroyed. */
int wc_caller_subdata(uintptr_t first, uintptr_t second)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_context *ctx = one->context_create(one, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *a = one->resource_create(one, &templat);
    struct pipe_resource *other = two->resource_create(two, &templat);
    int status = 0;
    if (!ctx || !a || !other) {
        status = 2;
    } else {
        uint8_t *bytes = wc_subdata_client;
        for (unsigned i = 0; i < WC_SUBDATA_BYTES; i++)
            bytes[i] = (uint8_t)(i * 7 + 3);
        const unsigned top = WC_TOP_BIT_32 + WC_PAST_16_BITS;
        ctx->buffer_subdata(ctx, a, top + 1, top + 2, WC_SUBDATA_BYTES, bytes);
        ctx->buffer_subdata(ctx, a, top + 3, top + 4, 0, NULL);
        ctx->buffer_subdata(ctx, a, top + 5, top + 6, 0, bytes);
        ctx->buffer_subdata(ctx, a, top + 9, top + 10, 1, bytes + 1);
        ctx->buffer_subdata(ctx, a, top + 11, top + 12, 2, bytes + 2);
        ctx->buffer_subdata(ctx, a, top + 7, top + 8, 1, NULL);
        ctx->buffer_subdata(ctx, NULL, top + 7, top + 8, 1, bytes);
        ctx->buffer_subdata(ctx, other, top + 7, top + 8, 1, bytes);
        wc_gallium_refuse_allocation(0);
        ctx->buffer_subdata(ctx, a, top + 7, top + 8, 1, bytes);
        wc_gallium_refuse_allocation(-1);
    }
    if (other)
        resource_let_go(two, other);
    if (a)
        resource_let_go(one, a);
    if (ctx)
        ctx->destroy(ctx);
    two->destroy(two);
    one->destroy(one);
    return status;
}

/* A box from x 1, y 2 and z 3, of the size given. */
static void texture_box(struct pipe_box *area, int width, int height, int depth)
{
    memset(area, 0, sizeof *area);
    area->x = 1;
    area->y = 2;
    area->z = 3;
    area->width = width;
    area->height = height;
    area->depth = (int16_t)depth;
}

/* Texture data of the first screen's resources set from the client bytes wc_caller_subdata gives (byte i being i * 7
 * + 3, set here again), each call's length the reach of its box (tests/served.rs's `TEXTURE_SET` states each): an
 * RGBA8 texture (4 bytes a texel), a DXT1 one (8 bytes a block of 4 by 4), an R8 one (a byte a texel), an
 * R8G8_B8G8_422 one (4 bytes a block of 2 by 1), an ASTC 5x4 one (16 bytes a block of 5 by 4) and a planar
 * Y8_U8V8_420 one (a block of 0 bits, which Mesa counts as a byte), at levels and with map flags of their own, and a
 * stride of INT32_MAX (util_copy_rect's `int` holds it). Then as Mesa never would: no resource, no box, a length with no bytes, a negative
 * width, height or depth, a stride past INT32_MAX, lengths that wrap, a resource of a format Mesa does not describe
 * (PIPE_FORMAT_COUNT), the second screen's resource, and the allocation of C's copy refused (each reaching nothing).
 * 0 when every object was made, else 2; the resources are let go of and both screens destroyed. */
int wc_caller_texture_subdata(uintptr_t first, uintptr_t second)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_context *ctx = one->context_create(one, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    templat.format = PIPE_FORMAT_R8G8B8A8_UNORM;
    struct pipe_resource *rgba = one->resource_create(one, &templat);
    templat.format = PIPE_FORMAT_DXT1_RGB;
    struct pipe_resource *blocks = one->resource_create(one, &templat);
    templat.format = PIPE_FORMAT_R8_UNORM;
    struct pipe_resource *narrow = one->resource_create(one, &templat);
    templat.format = PIPE_FORMAT_COUNT;
    struct pipe_resource *undescribed = one->resource_create(one, &templat);
    templat.format = PIPE_FORMAT_R8G8_B8G8_422_UNORM;
    struct pipe_resource *subsampled = one->resource_create(one, &templat);
    templat.format = PIPE_FORMAT_ASTC_5x4;
    struct pipe_resource *astc = one->resource_create(one, &templat);
    templat.format = PIPE_FORMAT_Y8_U8V8_420_UNORM;
    struct pipe_resource *planar = one->resource_create(one, &templat);
    templat.format = PIPE_FORMAT_R8G8B8A8_UNORM;
    struct pipe_resource *other = two->resource_create(two, &templat);
    int status = 0;
    if (!ctx || !rgba || !blocks || !narrow || !undescribed || !subsampled || !astc || !planar || !other) {
        status = 2;
    } else {
        uint8_t *bytes = wc_subdata_client;
        for (unsigned i = 0; i < WC_SUBDATA_BYTES; i++)
            bytes[i] = (uint8_t)(i * 7 + 3);
        const unsigned top = WC_TOP_BIT_32 + WC_PAST_16_BITS;
        struct pipe_box area;
        /* Two layers of two rows of two texels: 40 + 12 + 8 bytes. */
        texture_box(&area, 2, 2, 2);
        ctx->texture_subdata(ctx, rgba, top + 1, top + 2, &area, bytes, 12, 40);
        /* One texel: 4 bytes, whatever the strides. */
        texture_box(&area, 1, 1, 1);
        ctx->texture_subdata(ctx, rgba, top + 3, top + 4, &area, bytes + 4, 100, 1000);
        /* A row of three: 12 bytes. Two rows of one, 8 apart: 12 bytes. Two rows of four, 4 apart (overlapping): 20. */
        texture_box(&area, 3, 1, 1);
        ctx->texture_subdata(ctx, rgba, top + 5, top + 6, &area, bytes + 8, 0, 0);
        texture_box(&area, 1, 2, 1);
        ctx->texture_subdata(ctx, rgba, top + 7, top + 8, &area, bytes + 16, 8, 0);
        texture_box(&area, 4, 2, 1);
        ctx->texture_subdata(ctx, rgba, top + 9, top + 10, &area, bytes + 20, 4, 0);
        /* Two layers of one texel, 4 apart: 8 bytes. */
        texture_box(&area, 1, 1, 2);
        ctx->texture_subdata(ctx, rgba, top + 11, top + 12, &area, bytes + 40, 0, 4);
        /* DXT1: 5 by 5 texels are two rows of two blocks, 32 apart: 32 + 16 bytes. 4 by 4 is one block: 8 bytes. */
        texture_box(&area, 5, 5, 1);
        ctx->texture_subdata(ctx, blocks, top + 13, top + 14, &area, bytes, 32, 0);
        texture_box(&area, 4, 4, 1);
        ctx->texture_subdata(ctx, blocks, top + 15, top + 16, &area, bytes + 48, 0, 0);
        /* R8: one texel is one byte, two are two. */
        texture_box(&area, 1, 1, 1);
        ctx->texture_subdata(ctx, narrow, top + 25, top + 26, &area, bytes + 60, 0, 0);
        texture_box(&area, 2, 1, 1);
        ctx->texture_subdata(ctx, narrow, top + 27, top + 28, &area, bytes + 61, 0, 0);
        /* A layer stride past 32 bits (a uintptr_t), carried whole: one texel, 4 bytes. */
        texture_box(&area, 1, 1, 1);
        ctx->texture_subdata(ctx, rgba, top + 29, top + 30, &area, bytes + 63, 0, ((uintptr_t)1 << 32) + 5);
        /* Blocks that are not square, by rows of blocks (the height) and blocks of a row (the width): R8G8_B8G8_422, 3
         * by 2 texels, are two rows of two blocks, 8 apart: 8 + 8 bytes. ASTC 5x4, 9 by 5 texels, are two rows of two
         * blocks, 40 apart: 40 + 32 bytes. */
        texture_box(&area, 3, 2, 1);
        ctx->texture_subdata(ctx, subsampled, top + 31, top + 32, &area, bytes + 70, 8, 0);
        texture_box(&area, 9, 5, 1);
        ctx->texture_subdata(ctx, astc, top + 33, top + 34, &area, bytes + 90, 40, 0);
        /* Y8_U8V8_420, 3 by 2 texels: a block of 0 bits is a byte to Mesa, two rows of three, 4 apart: 4 + 3 bytes. */
        texture_box(&area, 3, 2, 1);
        ctx->texture_subdata(ctx, planar, top + 35, top + 36, &area, bytes + 170, 4, 0);
        /* A stride of INT32_MAX, the largest util_copy_rect takes: one texel, 4 bytes. */
        texture_box(&area, 1, 1, 1);
        ctx->texture_subdata(ctx, rgba, top + 37, top + 38, &area, bytes + 180, INT32_MAX, 0);
        /* No width (of two rows), no height, no depth: no bytes, with no address and with one. */
        texture_box(&area, 0, 2, 1);
        ctx->texture_subdata(ctx, rgba, top + 17, top + 18, &area, NULL, 4, 4);
        texture_box(&area, 2, 0, 1);
        ctx->texture_subdata(ctx, rgba, top + 19, top + 20, &area, bytes, 4, 4);
        texture_box(&area, 2, 1, 0);
        ctx->texture_subdata(ctx, rgba, top + 21, top + 22, &area, bytes, 4, 4);
        /* As Mesa never would. */
        texture_box(&area, 1, 1, 1);
        ctx->texture_subdata(ctx, NULL, top + 23, top + 24, &area, bytes, 4, 4);
        ctx->texture_subdata(ctx, rgba, top + 23, top + 24, NULL, bytes, 4, 4);
        ctx->texture_subdata(ctx, rgba, top + 23, top + 24, &area, NULL, 4, 4);
        /* Negative sizes and a stride past INT32_MAX, each where its length reckoned without the refusal would be a few
         * bytes (a DXT1 width or height of -1 rounds to no block; a depth of -1 times a layer stride of 0). */
        texture_box(&area, -1, 4, 1);
        ctx->texture_subdata(ctx, blocks, top + 23, top + 24, &area, bytes, 4, 4);
        texture_box(&area, 4, -1, 1);
        ctx->texture_subdata(ctx, blocks, top + 23, top + 24, &area, bytes, 0, 4);
        texture_box(&area, 1, 1, -1);
        ctx->texture_subdata(ctx, rgba, top + 23, top + 24, &area, bytes, 4, 0);
        texture_box(&area, 1, 1, 1);
        ctx->texture_subdata(ctx, rgba, top + 23, top + 24, &area, bytes, (unsigned)INT32_MAX + 1, 4);
        /* Lengths that wrap 64 bits: at the layers (2 times 2^63), then adding the rows (2^64 - 1 and 4), then adding
         * the row (2^64 - 1 and 4): each wrapped sum would be a few bytes. */
        texture_box(&area, 1, 1, 3);
        ctx->texture_subdata(ctx, rgba, top + 23, top + 24, &area, bytes, 4, (uintptr_t)1 << 63);
        texture_box(&area, 1, 2, 2);
        ctx->texture_subdata(ctx, rgba, top + 23, top + 24, &area, bytes, 4, UINTPTR_MAX);
        texture_box(&area, 1, 1, 2);
        ctx->texture_subdata(ctx, rgba, top + 23, top + 24, &area, bytes, 4, UINTPTR_MAX);
        texture_box(&area, 1, 1, 1);
        ctx->texture_subdata(ctx, undescribed, top + 23, top + 24, &area, bytes, 4, 4);
        ctx->texture_subdata(ctx, other, top + 23, top + 24, &area, bytes, 4, 4);
        wc_gallium_refuse_allocation(0);
        ctx->texture_subdata(ctx, rgba, top + 23, top + 24, &area, bytes, 4, 4);
        wc_gallium_refuse_allocation(-1);
    }
    if (other)
        resource_let_go(two, other);
    if (planar)
        resource_let_go(one, planar);
    if (astc)
        resource_let_go(one, astc);
    if (subsampled)
        resource_let_go(one, subsampled);
    if (undescribed)
        resource_let_go(one, undescribed);
    if (narrow)
        resource_let_go(one, narrow);
    if (blocks)
        resource_let_go(one, blocks);
    if (rgba)
        resource_let_go(one, rgba);
    if (ctx)
        ctx->destroy(ctx);
    two->destroy(two);
    one->destroy(one);
    return status;
}

/* States of every kind, a resource and a view of it made and never given back, then the context destroyed, a second
 * context never destroyed, and the screen destroyed: the implementation's values, and what serve.c holds for them, end
 * with the screen. 0 when each was made; the screen is destroyed. */
/* One program of each stage made through `ctx` and never given back: 1 when each is made. */
static int left_programs(struct pipe_context *ctx)
{
    static const mesa_shader_stage stages[] = {MESA_SHADER_VERTEX, MESA_SHADER_FRAGMENT, MESA_SHADER_GEOMETRY, MESA_SHADER_TESS_CTRL, MESA_SHADER_TESS_EVAL, MESA_SHADER_COMPUTE};
    for (int which = 0; which < 6; which++) {
        if (!wc_caller_program_create((uintptr_t)ctx, which, 1, PIPE_SHADER_IR_NIR, wc_caller_program(stages[which]), 1, 0))
            return 0;
    }
    return 1;
}

int wc_caller_left_behind(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    if (!ctx) {
        screen->destroy(screen);
        return 1;
    }
    struct pipe_depth_stencil_alpha_state depth;
    memset(&depth, 0, sizeof depth);
    struct pipe_vertex_element element;
    memset(&element, 0, sizeof element);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_sampler_view view_templat;
    filled_view(&view_templat, 0);
    int status = 0;
    struct pipe_resource *resource = NULL;
    if (!made_blend(ctx) || !made_rasterizer(ctx) || !made_sampler(ctx, 0.0f, 1.0f) || !made_sampler(ctx, 1.0f, 2.0f) ||
        !ctx->create_depth_stencil_alpha_state(ctx, &depth) || !ctx->create_vertex_elements_state(ctx, 1, &element) ||
        !(resource = screen->resource_create(screen, &templat)) || !ctx->create_sampler_view(ctx, resource, &view_templat) ||
        !left_programs(ctx))
        status = 2;
    ctx->destroy(ctx);
    if (!screen->context_create(screen, NULL, 0))
        status = 3;
    screen->destroy(screen);
    return status;
}

/* The screen's names and the readers' answers against what the implementation was made to give: a context made, a
 * format, a target and three numbers of their own asked of is_format_supported, the context's timestamp and reset status
 * read, the context and the screen destroyed. 0 when every answer is the one expected, else the number of the first
 * that differs (2 to 7); 1 when no context was given. */
int wc_caller_answers(uintptr_t address, const char *name, const char *vendor, const char *device_vendor, int supported, uint64_t timestamp, int status)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    const char *names[3] = {screen->get_name(screen), screen->get_vendor(screen), screen->get_device_vendor(screen)};
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    if (!ctx) {
        screen->destroy(screen);
        return 1;
    }
    const bool format = screen->is_format_supported(screen, PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_TEXTURE_2D_ARRAY, 4, 2, PIPE_BIND_RENDER_TARGET | PIPE_BIND_SAMPLER_VIEW);
    const uint64_t time = ctx->get_timestamp(ctx);
    const enum pipe_reset_status reset = ctx->get_device_reset_status(ctx);
    /* (The names live in the screen: compared before it is destroyed.) */
    int result = 0;
    if (strcmp(names[0], name))
        result = 2;
    else if (strcmp(names[1], vendor))
        result = 3;
    else if (strcmp(names[2], device_vendor))
        result = 4;
    else if (format != (supported != 0))
        result = 5;
    else if (time != timestamp)
        result = 6;
    else if ((int)reset != status)
        result = 7;
    ctx->destroy(ctx);
    screen->destroy(screen);
    return result;
}

/* LeakSanitizer's check of the memory nothing reaches, linked only into a program built with it. */
extern int __lsan_do_recoverable_leak_check(void) __attribute__((weak));

/* 1 when memory nothing reaches is left now (LeakSanitizer's report printed), 0 when none is or the program is built
 * without LeakSanitizer. */
int wc_caller_leaks_now(void)
{
    return __lsan_do_recoverable_leak_check && __lsan_do_recoverable_leak_check() ? 1 : 0;
}

/* u_init_pipe_screen_caps's one call into libdrm, made only through a screen's get_screen_fd, which neither the served
 * screen nor the reference sets: a stand-in in the test's own caller, so that the test links Mesa's function without
 * libdrm. */
int drmGetCap(int fd, uint64_t capability, uint64_t *value)
{
    (void)fd;
    (void)capability;
    (void)value;
    return -1;
}

/* The served screen's capabilities against Mesa's own: a reference screen given the served stages' capabilities and
 * filled by u_init_pipe_screen_caps as a driver accelerated by hardware fills it (accel 1). 0 when every byte of the
 * two `caps` is equal, else 2 plus the offset of the first that differs; the served screen is destroyed. */
int wc_caller_caps(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_screen *reference = calloc(1, sizeof *reference);
    if (!reference)
        return 1;
    memcpy((void *)reference->shader_caps, screen->shader_caps, sizeof screen->shader_caps);
    u_init_pipe_screen_caps(reference, 1);
    int status = 0;
    const unsigned char *ours = (const unsigned char *)&screen->caps, *mesas = (const unsigned char *)&reference->caps;
    for (size_t at = 0; at < sizeof screen->caps; at++) {
        if (ours[at] != mesas[at]) {
            status = 2 + (int)at;
            break;
        }
    }
    free(reference);
    screen->destroy(screen);
    return status;
}

/* Mesa's screen held, field by field, to the capabilities the recording implementation sets for `seed`
 * (Recording::filling_caps): 0 when every field holds its value, else the number of the first that does not
 * (tests/served.rs's CAPS_CHECKS names each). The screen is destroyed. */
int wc_caller_caps_filled(uintptr_t address, int seed);
int wc_caller_caps_filled(uintptr_t address, int seed)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    int status = 0;
    if (seed == 0) {
        if (status == 0 && screen->shader_caps[0].max_instructions != 2147549185u)
            status = 1;
        if (status == 0 && screen->shader_caps[0].max_alu_instructions != 2147549186u)
            status = 2;
        if (status == 0 && screen->shader_caps[0].max_tex_instructions != 2147549187u)
            status = 3;
        if (status == 0 && screen->shader_caps[0].max_tex_indirections != 2147549188u)
            status = 4;
        if (status == 0 && screen->shader_caps[0].max_control_flow_depth != 2147549189u)
            status = 5;
        if (status == 0 && screen->shader_caps[0].max_inputs != 2147549190u)
            status = 6;
        if (status == 0 && screen->shader_caps[0].max_outputs != 2147549191u)
            status = 7;
        if (status == 0 && screen->shader_caps[0].max_const_buffer0_size != 2147549192u)
            status = 8;
        if (status == 0 && screen->shader_caps[0].max_const_buffers != 2147549193u)
            status = 9;
        if (status == 0 && screen->shader_caps[0].max_temps != 2147549194u)
            status = 10;
        if (status == 0 && screen->shader_caps[0].max_texture_samplers != 2147549195u)
            status = 11;
        if (status == 0 && screen->shader_caps[0].max_sampler_views != 2147549196u)
            status = 12;
        if (status == 0 && screen->shader_caps[0].max_shader_buffers != 2147549197u)
            status = 13;
        if (status == 0 && screen->shader_caps[0].max_shader_images != 2147549198u)
            status = 14;
        if (status == 0 && screen->shader_caps[0].max_hw_atomic_counters != 2147549199u)
            status = 15;
        if (status == 0 && screen->shader_caps[0].max_hw_atomic_counter_buffers != 2147549200u)
            status = 16;
        if (status == 0 && screen->shader_caps[0].supported_irs != 2147549201u)
            status = 17;
        if (status == 0 && screen->shader_caps[0].cont_supported != 1)
            status = 18;
        if (status == 0 && screen->shader_caps[0].indirect_temp_addr != 1)
            status = 19;
        if (status == 0 && screen->shader_caps[0].indirect_const_addr != 0)
            status = 20;
        if (status == 0 && screen->shader_caps[0].subroutines != 0)
            status = 21;
        if (status == 0 && screen->shader_caps[0].integers != 1)
            status = 22;
        if (status == 0 && screen->shader_caps[0].int64_atomics != 1)
            status = 23;
        if (status == 0 && screen->shader_caps[0].fp16 != 0)
            status = 24;
        if (status == 0 && screen->shader_caps[0].fp16_derivatives != 0)
            status = 25;
        if (status == 0 && screen->shader_caps[0].fp16_const_buffers != 1)
            status = 26;
        if (status == 0 && screen->shader_caps[0].fp16_no_denorms != 1)
            status = 27;
        if (status == 0 && screen->shader_caps[0].int16 != 0)
            status = 28;
        if (status == 0 && screen->shader_caps[0].glsl_16bit_consts != 0)
            status = 29;
        if (status == 0 && screen->shader_caps[0].glsl_16bit_load_dst != 1)
            status = 30;
        if (status == 0 && screen->shader_caps[0].tgsi_sqrt_supported != 1)
            status = 31;
        if (status == 0 && screen->shader_caps[0].tgsi_any_inout_decl_range != 0)
            status = 32;
        if (status == 0 && screen->shader_caps[1].max_instructions != 2147549217u)
            status = 33;
        if (status == 0 && screen->shader_caps[1].max_alu_instructions != 2147549218u)
            status = 34;
        if (status == 0 && screen->shader_caps[1].max_tex_instructions != 2147549219u)
            status = 35;
        if (status == 0 && screen->shader_caps[1].max_tex_indirections != 2147549220u)
            status = 36;
        if (status == 0 && screen->shader_caps[1].max_control_flow_depth != 2147549221u)
            status = 37;
        if (status == 0 && screen->shader_caps[1].max_inputs != 2147549222u)
            status = 38;
        if (status == 0 && screen->shader_caps[1].max_outputs != 2147549223u)
            status = 39;
        if (status == 0 && screen->shader_caps[1].max_const_buffer0_size != 2147549224u)
            status = 40;
        if (status == 0 && screen->shader_caps[1].max_const_buffers != 2147549225u)
            status = 41;
        if (status == 0 && screen->shader_caps[1].max_temps != 2147549226u)
            status = 42;
        if (status == 0 && screen->shader_caps[1].max_texture_samplers != 2147549227u)
            status = 43;
        if (status == 0 && screen->shader_caps[1].max_sampler_views != 2147549228u)
            status = 44;
        if (status == 0 && screen->shader_caps[1].max_shader_buffers != 2147549229u)
            status = 45;
        if (status == 0 && screen->shader_caps[1].max_shader_images != 2147549230u)
            status = 46;
        if (status == 0 && screen->shader_caps[1].max_hw_atomic_counters != 2147549231u)
            status = 47;
        if (status == 0 && screen->shader_caps[1].max_hw_atomic_counter_buffers != 2147549232u)
            status = 48;
        if (status == 0 && screen->shader_caps[1].supported_irs != 2147549233u)
            status = 49;
        if (status == 0 && screen->shader_caps[1].cont_supported != 1)
            status = 50;
        if (status == 0 && screen->shader_caps[1].indirect_temp_addr != 1)
            status = 51;
        if (status == 0 && screen->shader_caps[1].indirect_const_addr != 0)
            status = 52;
        if (status == 0 && screen->shader_caps[1].subroutines != 0)
            status = 53;
        if (status == 0 && screen->shader_caps[1].integers != 1)
            status = 54;
        if (status == 0 && screen->shader_caps[1].int64_atomics != 1)
            status = 55;
        if (status == 0 && screen->shader_caps[1].fp16 != 0)
            status = 56;
        if (status == 0 && screen->shader_caps[1].fp16_derivatives != 0)
            status = 57;
        if (status == 0 && screen->shader_caps[1].fp16_const_buffers != 1)
            status = 58;
        if (status == 0 && screen->shader_caps[1].fp16_no_denorms != 1)
            status = 59;
        if (status == 0 && screen->shader_caps[1].int16 != 0)
            status = 60;
        if (status == 0 && screen->shader_caps[1].glsl_16bit_consts != 0)
            status = 61;
        if (status == 0 && screen->shader_caps[1].glsl_16bit_load_dst != 1)
            status = 62;
        if (status == 0 && screen->shader_caps[1].tgsi_sqrt_supported != 1)
            status = 63;
        if (status == 0 && screen->shader_caps[1].tgsi_any_inout_decl_range != 0)
            status = 64;
        if (status == 0 && screen->shader_caps[2].max_instructions != 2147549249u)
            status = 65;
        if (status == 0 && screen->shader_caps[2].max_alu_instructions != 2147549250u)
            status = 66;
        if (status == 0 && screen->shader_caps[2].max_tex_instructions != 2147549251u)
            status = 67;
        if (status == 0 && screen->shader_caps[2].max_tex_indirections != 2147549252u)
            status = 68;
        if (status == 0 && screen->shader_caps[2].max_control_flow_depth != 2147549253u)
            status = 69;
        if (status == 0 && screen->shader_caps[2].max_inputs != 2147549254u)
            status = 70;
        if (status == 0 && screen->shader_caps[2].max_outputs != 2147549255u)
            status = 71;
        if (status == 0 && screen->shader_caps[2].max_const_buffer0_size != 2147549256u)
            status = 72;
        if (status == 0 && screen->shader_caps[2].max_const_buffers != 2147549257u)
            status = 73;
        if (status == 0 && screen->shader_caps[2].max_temps != 2147549258u)
            status = 74;
        if (status == 0 && screen->shader_caps[2].max_texture_samplers != 2147549259u)
            status = 75;
        if (status == 0 && screen->shader_caps[2].max_sampler_views != 2147549260u)
            status = 76;
        if (status == 0 && screen->shader_caps[2].max_shader_buffers != 2147549261u)
            status = 77;
        if (status == 0 && screen->shader_caps[2].max_shader_images != 2147549262u)
            status = 78;
        if (status == 0 && screen->shader_caps[2].max_hw_atomic_counters != 2147549263u)
            status = 79;
        if (status == 0 && screen->shader_caps[2].max_hw_atomic_counter_buffers != 2147549264u)
            status = 80;
        if (status == 0 && screen->shader_caps[2].supported_irs != 2147549265u)
            status = 81;
        if (status == 0 && screen->shader_caps[2].cont_supported != 1)
            status = 82;
        if (status == 0 && screen->shader_caps[2].indirect_temp_addr != 1)
            status = 83;
        if (status == 0 && screen->shader_caps[2].indirect_const_addr != 0)
            status = 84;
        if (status == 0 && screen->shader_caps[2].subroutines != 0)
            status = 85;
        if (status == 0 && screen->shader_caps[2].integers != 1)
            status = 86;
        if (status == 0 && screen->shader_caps[2].int64_atomics != 1)
            status = 87;
        if (status == 0 && screen->shader_caps[2].fp16 != 0)
            status = 88;
        if (status == 0 && screen->shader_caps[2].fp16_derivatives != 0)
            status = 89;
        if (status == 0 && screen->shader_caps[2].fp16_const_buffers != 1)
            status = 90;
        if (status == 0 && screen->shader_caps[2].fp16_no_denorms != 1)
            status = 91;
        if (status == 0 && screen->shader_caps[2].int16 != 0)
            status = 92;
        if (status == 0 && screen->shader_caps[2].glsl_16bit_consts != 0)
            status = 93;
        if (status == 0 && screen->shader_caps[2].glsl_16bit_load_dst != 1)
            status = 94;
        if (status == 0 && screen->shader_caps[2].tgsi_sqrt_supported != 1)
            status = 95;
        if (status == 0 && screen->shader_caps[2].tgsi_any_inout_decl_range != 0)
            status = 96;
        if (status == 0 && screen->shader_caps[3].max_instructions != 2147549281u)
            status = 97;
        if (status == 0 && screen->shader_caps[3].max_alu_instructions != 2147549282u)
            status = 98;
        if (status == 0 && screen->shader_caps[3].max_tex_instructions != 2147549283u)
            status = 99;
        if (status == 0 && screen->shader_caps[3].max_tex_indirections != 2147549284u)
            status = 100;
        if (status == 0 && screen->shader_caps[3].max_control_flow_depth != 2147549285u)
            status = 101;
        if (status == 0 && screen->shader_caps[3].max_inputs != 2147549286u)
            status = 102;
        if (status == 0 && screen->shader_caps[3].max_outputs != 2147549287u)
            status = 103;
        if (status == 0 && screen->shader_caps[3].max_const_buffer0_size != 2147549288u)
            status = 104;
        if (status == 0 && screen->shader_caps[3].max_const_buffers != 2147549289u)
            status = 105;
        if (status == 0 && screen->shader_caps[3].max_temps != 2147549290u)
            status = 106;
        if (status == 0 && screen->shader_caps[3].max_texture_samplers != 2147549291u)
            status = 107;
        if (status == 0 && screen->shader_caps[3].max_sampler_views != 2147549292u)
            status = 108;
        if (status == 0 && screen->shader_caps[3].max_shader_buffers != 2147549293u)
            status = 109;
        if (status == 0 && screen->shader_caps[3].max_shader_images != 2147549294u)
            status = 110;
        if (status == 0 && screen->shader_caps[3].max_hw_atomic_counters != 2147549295u)
            status = 111;
        if (status == 0 && screen->shader_caps[3].max_hw_atomic_counter_buffers != 2147549296u)
            status = 112;
        if (status == 0 && screen->shader_caps[3].supported_irs != 2147549297u)
            status = 113;
        if (status == 0 && screen->shader_caps[3].cont_supported != 1)
            status = 114;
        if (status == 0 && screen->shader_caps[3].indirect_temp_addr != 1)
            status = 115;
        if (status == 0 && screen->shader_caps[3].indirect_const_addr != 0)
            status = 116;
        if (status == 0 && screen->shader_caps[3].subroutines != 0)
            status = 117;
        if (status == 0 && screen->shader_caps[3].integers != 1)
            status = 118;
        if (status == 0 && screen->shader_caps[3].int64_atomics != 1)
            status = 119;
        if (status == 0 && screen->shader_caps[3].fp16 != 0)
            status = 120;
        if (status == 0 && screen->shader_caps[3].fp16_derivatives != 0)
            status = 121;
        if (status == 0 && screen->shader_caps[3].fp16_const_buffers != 1)
            status = 122;
        if (status == 0 && screen->shader_caps[3].fp16_no_denorms != 1)
            status = 123;
        if (status == 0 && screen->shader_caps[3].int16 != 0)
            status = 124;
        if (status == 0 && screen->shader_caps[3].glsl_16bit_consts != 0)
            status = 125;
        if (status == 0 && screen->shader_caps[3].glsl_16bit_load_dst != 1)
            status = 126;
        if (status == 0 && screen->shader_caps[3].tgsi_sqrt_supported != 1)
            status = 127;
        if (status == 0 && screen->shader_caps[3].tgsi_any_inout_decl_range != 0)
            status = 128;
        if (status == 0 && screen->shader_caps[4].max_instructions != 2147549313u)
            status = 129;
        if (status == 0 && screen->shader_caps[4].max_alu_instructions != 2147549314u)
            status = 130;
        if (status == 0 && screen->shader_caps[4].max_tex_instructions != 2147549315u)
            status = 131;
        if (status == 0 && screen->shader_caps[4].max_tex_indirections != 2147549316u)
            status = 132;
        if (status == 0 && screen->shader_caps[4].max_control_flow_depth != 2147549317u)
            status = 133;
        if (status == 0 && screen->shader_caps[4].max_inputs != 2147549318u)
            status = 134;
        if (status == 0 && screen->shader_caps[4].max_outputs != 2147549319u)
            status = 135;
        if (status == 0 && screen->shader_caps[4].max_const_buffer0_size != 2147549320u)
            status = 136;
        if (status == 0 && screen->shader_caps[4].max_const_buffers != 2147549321u)
            status = 137;
        if (status == 0 && screen->shader_caps[4].max_temps != 2147549322u)
            status = 138;
        if (status == 0 && screen->shader_caps[4].max_texture_samplers != 2147549323u)
            status = 139;
        if (status == 0 && screen->shader_caps[4].max_sampler_views != 2147549324u)
            status = 140;
        if (status == 0 && screen->shader_caps[4].max_shader_buffers != 2147549325u)
            status = 141;
        if (status == 0 && screen->shader_caps[4].max_shader_images != 2147549326u)
            status = 142;
        if (status == 0 && screen->shader_caps[4].max_hw_atomic_counters != 2147549327u)
            status = 143;
        if (status == 0 && screen->shader_caps[4].max_hw_atomic_counter_buffers != 2147549328u)
            status = 144;
        if (status == 0 && screen->shader_caps[4].supported_irs != 2147549329u)
            status = 145;
        if (status == 0 && screen->shader_caps[4].cont_supported != 1)
            status = 146;
        if (status == 0 && screen->shader_caps[4].indirect_temp_addr != 1)
            status = 147;
        if (status == 0 && screen->shader_caps[4].indirect_const_addr != 0)
            status = 148;
        if (status == 0 && screen->shader_caps[4].subroutines != 0)
            status = 149;
        if (status == 0 && screen->shader_caps[4].integers != 1)
            status = 150;
        if (status == 0 && screen->shader_caps[4].int64_atomics != 1)
            status = 151;
        if (status == 0 && screen->shader_caps[4].fp16 != 0)
            status = 152;
        if (status == 0 && screen->shader_caps[4].fp16_derivatives != 0)
            status = 153;
        if (status == 0 && screen->shader_caps[4].fp16_const_buffers != 1)
            status = 154;
        if (status == 0 && screen->shader_caps[4].fp16_no_denorms != 1)
            status = 155;
        if (status == 0 && screen->shader_caps[4].int16 != 0)
            status = 156;
        if (status == 0 && screen->shader_caps[4].glsl_16bit_consts != 0)
            status = 157;
        if (status == 0 && screen->shader_caps[4].glsl_16bit_load_dst != 1)
            status = 158;
        if (status == 0 && screen->shader_caps[4].tgsi_sqrt_supported != 1)
            status = 159;
        if (status == 0 && screen->shader_caps[4].tgsi_any_inout_decl_range != 0)
            status = 160;
        if (status == 0 && screen->shader_caps[5].max_instructions != 2147549345u)
            status = 161;
        if (status == 0 && screen->shader_caps[5].max_alu_instructions != 2147549346u)
            status = 162;
        if (status == 0 && screen->shader_caps[5].max_tex_instructions != 2147549347u)
            status = 163;
        if (status == 0 && screen->shader_caps[5].max_tex_indirections != 2147549348u)
            status = 164;
        if (status == 0 && screen->shader_caps[5].max_control_flow_depth != 2147549349u)
            status = 165;
        if (status == 0 && screen->shader_caps[5].max_inputs != 2147549350u)
            status = 166;
        if (status == 0 && screen->shader_caps[5].max_outputs != 2147549351u)
            status = 167;
        if (status == 0 && screen->shader_caps[5].max_const_buffer0_size != 2147549352u)
            status = 168;
        if (status == 0 && screen->shader_caps[5].max_const_buffers != 2147549353u)
            status = 169;
        if (status == 0 && screen->shader_caps[5].max_temps != 2147549354u)
            status = 170;
        if (status == 0 && screen->shader_caps[5].max_texture_samplers != 2147549355u)
            status = 171;
        if (status == 0 && screen->shader_caps[5].max_sampler_views != 2147549356u)
            status = 172;
        if (status == 0 && screen->shader_caps[5].max_shader_buffers != 2147549357u)
            status = 173;
        if (status == 0 && screen->shader_caps[5].max_shader_images != 2147549358u)
            status = 174;
        if (status == 0 && screen->shader_caps[5].max_hw_atomic_counters != 2147549359u)
            status = 175;
        if (status == 0 && screen->shader_caps[5].max_hw_atomic_counter_buffers != 2147549360u)
            status = 176;
        if (status == 0 && screen->shader_caps[5].supported_irs != 2147549361u)
            status = 177;
        if (status == 0 && screen->shader_caps[5].cont_supported != 1)
            status = 178;
        if (status == 0 && screen->shader_caps[5].indirect_temp_addr != 1)
            status = 179;
        if (status == 0 && screen->shader_caps[5].indirect_const_addr != 0)
            status = 180;
        if (status == 0 && screen->shader_caps[5].subroutines != 0)
            status = 181;
        if (status == 0 && screen->shader_caps[5].integers != 1)
            status = 182;
        if (status == 0 && screen->shader_caps[5].int64_atomics != 1)
            status = 183;
        if (status == 0 && screen->shader_caps[5].fp16 != 0)
            status = 184;
        if (status == 0 && screen->shader_caps[5].fp16_derivatives != 0)
            status = 185;
        if (status == 0 && screen->shader_caps[5].fp16_const_buffers != 1)
            status = 186;
        if (status == 0 && screen->shader_caps[5].fp16_no_denorms != 1)
            status = 187;
        if (status == 0 && screen->shader_caps[5].int16 != 0)
            status = 188;
        if (status == 0 && screen->shader_caps[5].glsl_16bit_consts != 0)
            status = 189;
        if (status == 0 && screen->shader_caps[5].glsl_16bit_load_dst != 1)
            status = 190;
        if (status == 0 && screen->shader_caps[5].tgsi_sqrt_supported != 1)
            status = 191;
        if (status == 0 && screen->shader_caps[5].tgsi_any_inout_decl_range != 0)
            status = 192;
        if (status == 0 && screen->shader_caps[6].max_instructions != 2147549377u)
            status = 193;
        if (status == 0 && screen->shader_caps[6].max_alu_instructions != 2147549378u)
            status = 194;
        if (status == 0 && screen->shader_caps[6].max_tex_instructions != 2147549379u)
            status = 195;
        if (status == 0 && screen->shader_caps[6].max_tex_indirections != 2147549380u)
            status = 196;
        if (status == 0 && screen->shader_caps[6].max_control_flow_depth != 2147549381u)
            status = 197;
        if (status == 0 && screen->shader_caps[6].max_inputs != 2147549382u)
            status = 198;
        if (status == 0 && screen->shader_caps[6].max_outputs != 2147549383u)
            status = 199;
        if (status == 0 && screen->shader_caps[6].max_const_buffer0_size != 2147549384u)
            status = 200;
        if (status == 0 && screen->shader_caps[6].max_const_buffers != 2147549385u)
            status = 201;
        if (status == 0 && screen->shader_caps[6].max_temps != 2147549386u)
            status = 202;
        if (status == 0 && screen->shader_caps[6].max_texture_samplers != 2147549387u)
            status = 203;
        if (status == 0 && screen->shader_caps[6].max_sampler_views != 2147549388u)
            status = 204;
        if (status == 0 && screen->shader_caps[6].max_shader_buffers != 2147549389u)
            status = 205;
        if (status == 0 && screen->shader_caps[6].max_shader_images != 2147549390u)
            status = 206;
        if (status == 0 && screen->shader_caps[6].max_hw_atomic_counters != 2147549391u)
            status = 207;
        if (status == 0 && screen->shader_caps[6].max_hw_atomic_counter_buffers != 2147549392u)
            status = 208;
        if (status == 0 && screen->shader_caps[6].supported_irs != 2147549393u)
            status = 209;
        if (status == 0 && screen->shader_caps[6].cont_supported != 1)
            status = 210;
        if (status == 0 && screen->shader_caps[6].indirect_temp_addr != 1)
            status = 211;
        if (status == 0 && screen->shader_caps[6].indirect_const_addr != 0)
            status = 212;
        if (status == 0 && screen->shader_caps[6].subroutines != 0)
            status = 213;
        if (status == 0 && screen->shader_caps[6].integers != 1)
            status = 214;
        if (status == 0 && screen->shader_caps[6].int64_atomics != 1)
            status = 215;
        if (status == 0 && screen->shader_caps[6].fp16 != 0)
            status = 216;
        if (status == 0 && screen->shader_caps[6].fp16_derivatives != 0)
            status = 217;
        if (status == 0 && screen->shader_caps[6].fp16_const_buffers != 1)
            status = 218;
        if (status == 0 && screen->shader_caps[6].fp16_no_denorms != 1)
            status = 219;
        if (status == 0 && screen->shader_caps[6].int16 != 0)
            status = 220;
        if (status == 0 && screen->shader_caps[6].glsl_16bit_consts != 0)
            status = 221;
        if (status == 0 && screen->shader_caps[6].glsl_16bit_load_dst != 1)
            status = 222;
        if (status == 0 && screen->shader_caps[6].tgsi_sqrt_supported != 1)
            status = 223;
        if (status == 0 && screen->shader_caps[6].tgsi_any_inout_decl_range != 0)
            status = 224;
        if (status == 0 && screen->shader_caps[7].max_instructions != 2147549409u)
            status = 225;
        if (status == 0 && screen->shader_caps[7].max_alu_instructions != 2147549410u)
            status = 226;
        if (status == 0 && screen->shader_caps[7].max_tex_instructions != 2147549411u)
            status = 227;
        if (status == 0 && screen->shader_caps[7].max_tex_indirections != 2147549412u)
            status = 228;
        if (status == 0 && screen->shader_caps[7].max_control_flow_depth != 2147549413u)
            status = 229;
        if (status == 0 && screen->shader_caps[7].max_inputs != 2147549414u)
            status = 230;
        if (status == 0 && screen->shader_caps[7].max_outputs != 2147549415u)
            status = 231;
        if (status == 0 && screen->shader_caps[7].max_const_buffer0_size != 2147549416u)
            status = 232;
        if (status == 0 && screen->shader_caps[7].max_const_buffers != 2147549417u)
            status = 233;
        if (status == 0 && screen->shader_caps[7].max_temps != 2147549418u)
            status = 234;
        if (status == 0 && screen->shader_caps[7].max_texture_samplers != 2147549419u)
            status = 235;
        if (status == 0 && screen->shader_caps[7].max_sampler_views != 2147549420u)
            status = 236;
        if (status == 0 && screen->shader_caps[7].max_shader_buffers != 2147549421u)
            status = 237;
        if (status == 0 && screen->shader_caps[7].max_shader_images != 2147549422u)
            status = 238;
        if (status == 0 && screen->shader_caps[7].max_hw_atomic_counters != 2147549423u)
            status = 239;
        if (status == 0 && screen->shader_caps[7].max_hw_atomic_counter_buffers != 2147549424u)
            status = 240;
        if (status == 0 && screen->shader_caps[7].supported_irs != 2147549425u)
            status = 241;
        if (status == 0 && screen->shader_caps[7].cont_supported != 1)
            status = 242;
        if (status == 0 && screen->shader_caps[7].indirect_temp_addr != 1)
            status = 243;
        if (status == 0 && screen->shader_caps[7].indirect_const_addr != 0)
            status = 244;
        if (status == 0 && screen->shader_caps[7].subroutines != 0)
            status = 245;
        if (status == 0 && screen->shader_caps[7].integers != 1)
            status = 246;
        if (status == 0 && screen->shader_caps[7].int64_atomics != 1)
            status = 247;
        if (status == 0 && screen->shader_caps[7].fp16 != 0)
            status = 248;
        if (status == 0 && screen->shader_caps[7].fp16_derivatives != 0)
            status = 249;
        if (status == 0 && screen->shader_caps[7].fp16_const_buffers != 1)
            status = 250;
        if (status == 0 && screen->shader_caps[7].fp16_no_denorms != 1)
            status = 251;
        if (status == 0 && screen->shader_caps[7].int16 != 0)
            status = 252;
        if (status == 0 && screen->shader_caps[7].glsl_16bit_consts != 0)
            status = 253;
        if (status == 0 && screen->shader_caps[7].glsl_16bit_load_dst != 1)
            status = 254;
        if (status == 0 && screen->shader_caps[7].tgsi_sqrt_supported != 1)
            status = 255;
        if (status == 0 && screen->shader_caps[7].tgsi_any_inout_decl_range != 0)
            status = 256;
        if (status == 0 && screen->caps.graphics != 0)
            status = 257;
        if (status == 0 && screen->caps.npot_textures != 1)
            status = 258;
        if (status == 0 && screen->caps.anisotropic_filter != 1)
            status = 259;
        if (status == 0 && screen->caps.occlusion_query != 0)
            status = 260;
        if (status == 0 && screen->caps.query_time_elapsed != 0)
            status = 261;
        if (status == 0 && screen->caps.texture_shadow_map != 1)
            status = 262;
        if (status == 0 && screen->caps.texture_swizzle != 1)
            status = 263;
        if (status == 0 && screen->caps.texture_mirror_clamp != 0)
            status = 264;
        if (status == 0 && screen->caps.blend_equation_separate != 0)
            status = 265;
        if (status == 0 && screen->caps.primitive_restart != 1)
            status = 266;
        if (status == 0 && screen->caps.primitive_restart_fixed_index != 1)
            status = 267;
        if (status == 0 && screen->caps.indep_blend_enable != 0)
            status = 268;
        if (status == 0 && screen->caps.indep_blend_func != 0)
            status = 269;
        if (status == 0 && screen->caps.fs_coord_origin_upper_left != 1)
            status = 270;
        if (status == 0 && screen->caps.fs_coord_origin_lower_left != 1)
            status = 271;
        if (status == 0 && screen->caps.fs_coord_pixel_center_half_integer != 0)
            status = 272;
        if (status == 0 && screen->caps.fs_coord_pixel_center_integer != 0)
            status = 273;
        if (status == 0 && screen->caps.depth_clip_disable != 1)
            status = 274;
        if (status == 0 && screen->caps.depth_clip_disable_separate != 1)
            status = 275;
        if (status == 0 && screen->caps.depth_clamp_enable != 0)
            status = 276;
        if (status == 0 && screen->caps.shader_stencil_export != 0)
            status = 277;
        if (status == 0 && screen->caps.vs_instanceid != 1)
            status = 278;
        if (status == 0 && screen->caps.vertex_element_instance_divisor != 1)
            status = 279;
        if (status == 0 && screen->caps.fragment_color_clamped != 0)
            status = 280;
        if (status == 0 && screen->caps.mixed_colorbuffer_formats != 0)
            status = 281;
        if (status == 0 && screen->caps.seamless_cube_map != 1)
            status = 282;
        if (status == 0 && screen->caps.seamless_cube_map_per_texture != 1)
            status = 283;
        if (status == 0 && screen->caps.conditional_render != 0)
            status = 284;
        if (status == 0 && screen->caps.texture_barrier != 0)
            status = 285;
        if (status == 0 && screen->caps.stream_output_pause_resume != 1)
            status = 286;
        if (status == 0 && screen->caps.tgsi_can_compact_constants != 1)
            status = 287;
        if (status == 0 && screen->caps.vertex_color_unclamped != 0)
            status = 288;
        if (status == 0 && screen->caps.vertex_color_clamped != 0)
            status = 289;
        if (status == 0 && screen->caps.quads_follow_provoking_vertex_convention != 1)
            status = 290;
        if (status == 0 && screen->caps.user_vertex_buffers != 1)
            status = 291;
        if (status == 0 && screen->caps.compute != 0)
            status = 292;
        if (status == 0 && screen->caps.start_instance != 0)
            status = 293;
        if (status == 0 && screen->caps.query_timestamp != 1)
            status = 294;
        if (status == 0 && screen->caps.texture_multisample != 1)
            status = 295;
        if (status == 0 && screen->caps.cube_map_array != 0)
            status = 296;
        if (status == 0 && screen->caps.texture_buffer_objects != 0)
            status = 297;
        if (status == 0 && screen->caps.buffer_sampler_view_rgba_only != 1)
            status = 298;
        if (status == 0 && screen->caps.tgsi_texcoord != 1)
            status = 299;
        if (status == 0 && screen->caps.query_pipeline_statistics != 0)
            status = 300;
        if (status == 0 && screen->caps.mixed_framebuffer_sizes != 0)
            status = 301;
        if (status == 0 && screen->caps.vs_layer_viewport != 1)
            status = 302;
        if (status == 0 && screen->caps.texture_gather_sm5 != 1)
            status = 303;
        if (status == 0 && screen->caps.buffer_map_persistent_coherent != 0)
            status = 304;
        if (status == 0 && screen->caps.fake_sw_msaa != 0)
            status = 305;
        if (status == 0 && screen->caps.texture_query_lod != 1)
            status = 306;
        if (status == 0 && screen->caps.sample_shading != 1)
            status = 307;
        if (status == 0 && screen->caps.texture_gather_offsets != 0)
            status = 308;
        if (status == 0 && screen->caps.vs_window_space_position != 0)
            status = 309;
        if (status == 0 && screen->caps.draw_indirect != 1)
            status = 310;
        if (status == 0 && screen->caps.fs_fine_derivative != 1)
            status = 311;
        if (status == 0 && screen->caps.uma != 0)
            status = 312;
        if (status == 0 && screen->caps.conditional_render_inverted != 0)
            status = 313;
        if (status == 0 && screen->caps.sampler_view_target != 1)
            status = 314;
        if (status == 0 && screen->caps.clip_halfz != 1)
            status = 315;
        if (status == 0 && screen->caps.polygon_offset_clamp != 0)
            status = 316;
        if (status == 0 && screen->caps.multisample_z_resolve != 0)
            status = 317;
        if (status == 0 && screen->caps.resource_from_user_memory != 1)
            status = 318;
        if (status == 0 && screen->caps.resource_from_user_memory_compute_only != 1)
            status = 319;
        if (status == 0 && screen->caps.device_reset_status_query != 0)
            status = 320;
        if (status == 0 && screen->caps.texture_float_linear != 0)
            status = 321;
        if (status == 0 && screen->caps.texture_half_float_linear != 1)
            status = 322;
        if (status == 0 && screen->caps.depth_bounds_test != 1)
            status = 323;
        if (status == 0 && screen->caps.native_fp32_depth != 0)
            status = 324;
        if (status == 0 && screen->caps.texture_query_samples != 0)
            status = 325;
        if (status == 0 && screen->caps.force_persample_interp != 1)
            status = 326;
        if (status == 0 && screen->caps.shareable_shaders != 1)
            status = 327;
        if (status == 0 && screen->caps.copy_between_compressed_and_plain_formats != 0)
            status = 328;
        if (status == 0 && screen->caps.clear_scissored != 0)
            status = 329;
        if (status == 0 && screen->caps.clear_masked != 1)
            status = 330;
        if (status == 0 && screen->caps.draw_parameters != 1)
            status = 331;
        if (status == 0 && screen->caps.shader_pack_half_float != 0)
            status = 332;
        if (status == 0 && screen->caps.multi_draw_indirect != 0)
            status = 333;
        if (status == 0 && screen->caps.multi_draw_indirect_params != 1)
            status = 334;
        if (status == 0 && screen->caps.multi_draw_indirect_partial_stride != 1)
            status = 335;
        if (status == 0 && screen->caps.fs_position_is_sysval != 0)
            status = 336;
        if (status == 0 && screen->caps.fs_point_is_sysval != 0)
            status = 337;
        if (status == 0 && screen->caps.fs_face_is_integer_sysval != 1)
            status = 338;
        if (status == 0 && screen->caps.invalidate_buffer != 1)
            status = 339;
        if (status == 0 && screen->caps.generate_mipmap != 0)
            status = 340;
        if (status == 0 && screen->caps.string_marker != 0)
            status = 341;
        if (status == 0 && screen->caps.surface_no_compress != 1)
            status = 342;
        if (status == 0 && screen->caps.surface_reinterpret_blocks != 1)
            status = 343;
        if (status == 0 && screen->caps.compressed_surface_reinterpret_blocks_layered != 0)
            status = 344;
        if (status == 0 && screen->caps.query_buffer_object != 0)
            status = 345;
        if (status == 0 && screen->caps.query_memory_info != 1)
            status = 346;
        if (status == 0 && screen->caps.framebuffer_no_attachment != 1)
            status = 347;
        if (status == 0 && screen->caps.robust_buffer_access_behavior != 0)
            status = 348;
        if (status == 0 && screen->caps.cull_distance != 0)
            status = 349;
        if (status == 0 && screen->caps.shader_group_vote != 1)
            status = 350;
        if (status == 0 && screen->caps.shader_array_components != 1)
            status = 351;
        if (status == 0 && screen->caps.stream_output_interleave_buffers != 0)
            status = 352;
        if (status == 0 && screen->caps.native_fence_fd != 0)
            status = 353;
        if (status == 0 && screen->caps.glsl_tess_levels_as_inputs != 1)
            status = 354;
        if (status == 0 && screen->caps.legacy_math_rules != 1)
            status = 355;
        if (status == 0 && screen->caps.fp16 != 0)
            status = 356;
        if (status == 0 && screen->caps.doubles != 0)
            status = 357;
        if (status == 0 && screen->caps.int64 != 1)
            status = 358;
        if (status == 0 && screen->caps.shader_clock != 1)
            status = 359;
        if (status == 0 && screen->caps.shader_realtime_clock != 0)
            status = 360;
        if (status == 0 && screen->caps.polygon_mode_fill_rectangle != 0)
            status = 361;
        if (status == 0 && screen->caps.shader_ballot != 1)
            status = 362;
        if (status == 0 && screen->caps.tes_layer_viewport != 1)
            status = 363;
        if (status == 0 && screen->caps.can_bind_const_buffer_as_vertex != 0)
            status = 364;
        if (status == 0 && screen->caps.allow_mapped_buffers_during_execution != 0)
            status = 365;
        if (status == 0 && screen->caps.post_depth_coverage != 1)
            status = 366;
        if (status == 0 && screen->caps.bindless_texture != 1)
            status = 367;
        if (status == 0 && screen->caps.nir_samplers_as_deref != 0)
            status = 368;
        if (status == 0 && screen->caps.query_so_overflow != 0)
            status = 369;
        if (status == 0 && screen->caps.memobj != 1)
            status = 370;
        if (status == 0 && screen->caps.load_constbuf != 1)
            status = 371;
        if (status == 0 && screen->caps.tile_raster_order != 0)
            status = 372;
        if (status == 0 && screen->caps.signed_vertex_buffer_offset != 0)
            status = 373;
        if (status == 0 && screen->caps.fence_signal != 1)
            status = 374;
        if (status == 0 && screen->caps.packed_uniforms != 1)
            status = 375;
        if (status == 0 && screen->caps.conservative_raster_post_snap_triangles != 0)
            status = 376;
        if (status == 0 && screen->caps.conservative_raster_post_snap_points_lines != 0)
            status = 377;
        if (status == 0 && screen->caps.conservative_raster_pre_snap_triangles != 1)
            status = 378;
        if (status == 0 && screen->caps.conservative_raster_pre_snap_points_lines != 1)
            status = 379;
        if (status == 0 && screen->caps.conservative_raster_post_depth_coverage != 0)
            status = 380;
        if (status == 0 && screen->caps.conservative_raster_inner_coverage != 0)
            status = 381;
        if (status == 0 && screen->caps.programmable_sample_locations != 1)
            status = 382;
        if (status == 0 && screen->caps.texture_mirror_clamp_to_edge != 1)
            status = 383;
        if (status == 0 && screen->caps.surface_sample_count != 0)
            status = 384;
        if (status == 0 && screen->caps.image_atomic_float_add != 0)
            status = 385;
        if (status == 0 && screen->caps.query_pipeline_statistics_single != 1)
            status = 386;
        if (status == 0 && screen->caps.dest_surface_srgb_control != 1)
            status = 387;
        if (status == 0 && screen->caps.compute_grid_info_last_block != 0)
            status = 388;
        if (status == 0 && screen->caps.compute_shader_derivatives != 0)
            status = 389;
        if (status == 0 && screen->caps.image_load_formatted != 1)
            status = 390;
        if (status == 0 && screen->caps.image_store_formatted != 1)
            status = 391;
        if (status == 0 && screen->caps.throttle != 0)
            status = 392;
        if (status == 0 && screen->caps.cl_gl_sharing != 0)
            status = 393;
        if (status == 0 && screen->caps.prefer_compute_for_multimedia != 1)
            status = 394;
        if (status == 0 && screen->caps.fragment_shader_interlock != 1)
            status = 395;
        if (status == 0 && screen->caps.fbfetch_coherent != 0)
            status = 396;
        if (status == 0 && screen->caps.atomic_float_minmax != 0)
            status = 397;
        if (status == 0 && screen->caps.fragment_shader_texture_lod != 1)
            status = 398;
        if (status == 0 && screen->caps.fragment_shader_derivatives != 1)
            status = 399;
        if (status == 0 && screen->caps.fragment_shader_depth != 0)
            status = 400;
        if (status == 0 && screen->caps.texture_shadow_lod != 0)
            status = 401;
        if (status == 0 && screen->caps.shader_samples_identical != 1)
            status = 402;
        if (status == 0 && screen->caps.image_atomic_inc_wrap != 1)
            status = 403;
        if (status == 0 && screen->caps.prefer_imm_arrays_as_constbuf != 0)
            status = 404;
        if (status == 0 && screen->caps.gl_spirv != 0)
            status = 405;
        if (status == 0 && screen->caps.gl_spirv_variable_pointers != 1)
            status = 406;
        if (status == 0 && screen->caps.demote_to_helper_invocation != 1)
            status = 407;
        if (status == 0 && screen->caps.tgsi_tg4_component_in_swizzle != 0)
            status = 408;
        if (status == 0 && screen->caps.flatshade != 0)
            status = 409;
        if (status == 0 && screen->caps.alpha_test != 1)
            status = 410;
        if (status == 0 && screen->caps.two_sided_color != 1)
            status = 411;
        if (status == 0 && screen->caps.opencl_integer_functions != 0)
            status = 412;
        if (status == 0 && screen->caps.integer_multiply_32x16 != 0)
            status = 413;
        if (status == 0 && screen->caps.frontend_noop != 1)
            status = 414;
        if (status == 0 && screen->caps.nir_images_as_deref != 1)
            status = 415;
        if (status == 0 && screen->caps.packed_stream_output != 0)
            status = 416;
        if (status == 0 && screen->caps.viewport_transform_lowered != 0)
            status = 417;
        if (status == 0 && screen->caps.psiz_clamped != 1)
            status = 418;
        if (status == 0 && screen->caps.viewport_swizzle != 1)
            status = 419;
        if (status == 0 && screen->caps.system_svm != 0)
            status = 420;
        if (status == 0 && screen->caps.viewport_mask != 0)
            status = 421;
        if (status == 0 && screen->caps.alpha_to_coverage_dither_control != 1)
            status = 422;
        if (status == 0 && screen->caps.map_unsynchronized_thread_safe != 1)
            status = 423;
        if (status == 0 && screen->caps.nir_atomics_as_deref != 0)
            status = 424;
        if (status == 0 && screen->caps.no_clip_on_copy_tex != 0)
            status = 425;
        if (status == 0 && screen->caps.shader_atomic_int64 != 1)
            status = 426;
        if (status == 0 && screen->caps.device_protected_surface != 1)
            status = 427;
        if (status == 0 && screen->caps.prefer_real_buffer_in_constbuf0 != 0)
            status = 428;
        if (status == 0 && screen->caps.gl_clamp != 0)
            status = 429;
        if (status == 0 && screen->caps.texrect != 1)
            status = 430;
        if (status == 0 && screen->caps.sampler_reduction_minmax != 1)
            status = 431;
        if (status == 0 && screen->caps.sampler_reduction_minmax_arb != 0)
            status = 432;
        if (status == 0 && screen->caps.allow_dynamic_vao_fastpath != 0)
            status = 433;
        if (status == 0 && screen->caps.emulate_nonfixed_primitive_restart != 1)
            status = 434;
        if (status == 0 && screen->caps.prefer_back_buffer_reuse != 1)
            status = 435;
        if (status == 0 && screen->caps.draw_vertex_state != 0)
            status = 436;
        if (status == 0 && screen->caps.prefer_pot_aligned_varyings != 0)
            status = 437;
        if (status == 0 && screen->caps.sparse_texture_full_array_cube_mipmaps != 1)
            status = 438;
        if (status == 0 && screen->caps.query_sparse_texture_residency != 1)
            status = 439;
        if (status == 0 && screen->caps.clamp_sparse_texture_lod != 0)
            status = 440;
        if (status == 0 && screen->caps.allow_draw_out_of_order != 0)
            status = 441;
        if (status == 0 && screen->caps.hardware_gl_select != 1)
            status = 442;
        if (status == 0 && screen->caps.dithering != 1)
            status = 443;
        if (status == 0 && screen->caps.fbfetch_zs != 0)
            status = 444;
        if (status == 0 && screen->caps.timeline_semaphore_import != 0)
            status = 445;
        if (status == 0 && screen->caps.device_protected_context != 1)
            status = 446;
        if (status == 0 && screen->caps.allow_glthread_buffer_subdata_opt != 1)
            status = 447;
        if (status == 0 && screen->caps.null_textures != 0)
            status = 448;
        if (status == 0 && screen->caps.astc_void_extents_need_denorm_flush != 0)
            status = 449;
        if (status == 0 && screen->caps.validate_all_dirty_states != 1)
            status = 450;
        if (status == 0 && screen->caps.has_const_bw != 1)
            status = 451;
        if (status == 0 && screen->caps.performance_monitor != 0)
            status = 452;
        if (status == 0 && screen->caps.texture_sampler_independent != 0)
            status = 453;
        if (status == 0 && screen->caps.astc_decode_mode != 1)
            status = 454;
        if (status == 0 && screen->caps.shader_subgroup_quad_all_stages != 1)
            status = 455;
        if (status == 0 && screen->caps.call_finalize_nir_in_linker != 0)
            status = 456;
        if (status == 0 && screen->caps.mesh_shader != 0)
            status = 457;
        if (status == 0 && screen->caps.representative_fragment_test != 1)
            status = 458;
        if (status == 0 && screen->caps.prefer_persp != 1)
            status = 459;
        if (status == 0 && screen->caps.blit_3d != 0)
            status = 460;
        if (status == 0 && screen->caps.glsl_bindless_handles_are_32bit != 0)
            status = 461;
        if (status == 0 && screen->caps.polygon_stipple != 1)
            status = 462;
        if (status == 0 && screen->caps.disable_custom_border_color_caching != 1)
            status = 463;
        if (status == 0 && screen->caps.needs_split_planar_samplers != 0)
            status = 464;
        if (status == 0 && screen->caps.accelerated != -66001)
            status = 465;
        if (status == 0 && screen->caps.min_texel_offset != -66002)
            status = 466;
        if (status == 0 && screen->caps.max_texel_offset != -66003)
            status = 467;
        if (status == 0 && screen->caps.min_texture_gather_offset != -66004)
            status = 468;
        if (status == 0 && screen->caps.max_texture_gather_offset != -66005)
            status = 469;
        if (status == 0 && screen->caps.max_dual_source_render_targets != 2147549654u)
            status = 470;
        if (status == 0 && screen->caps.max_render_targets != 2147549655u)
            status = 471;
        if (status == 0 && screen->caps.max_texture_2d_size != 2147549656u)
            status = 472;
        if (status == 0 && screen->caps.max_texture_3d_levels != 2147549657u)
            status = 473;
        if (status == 0 && screen->caps.max_texture_cube_levels != 2147549658u)
            status = 474;
        if (status == 0 && screen->caps.max_stream_output_buffers != 2147549659u)
            status = 475;
        if (status == 0 && screen->caps.max_texture_array_layers != 2147549660u)
            status = 476;
        if (status == 0 && screen->caps.max_stream_output_separate_components != 2147549661u)
            status = 477;
        if (status == 0 && screen->caps.max_stream_output_interleaved_components != 2147549662u)
            status = 478;
        if (status == 0 && screen->caps.glsl_feature_level != 2147549663u)
            status = 479;
        if (status == 0 && screen->caps.glsl_feature_level_compatibility != 2147549664u)
            status = 480;
        if (status == 0 && screen->caps.essl_feature_level != 2147549665u)
            status = 481;
        if (status == 0 && screen->caps.constant_buffer_offset_alignment != 2147549666u)
            status = 482;
        if (status == 0 && screen->caps.timer_resolution != 2147549667u)
            status = 483;
        if (status == 0 && screen->caps.min_map_buffer_alignment != 2147549668u)
            status = 484;
        if (status == 0 && screen->caps.texture_buffer_offset_alignment != 2147549669u)
            status = 485;
        if (status == 0 && screen->caps.linear_image_pitch_alignment != 2147549670u)
            status = 486;
        if (status == 0 && screen->caps.linear_image_base_address_alignment != 2147549671u)
            status = 487;
        if (status == 0 && screen->caps.texture_transfer_modes != 2147549672u)
            status = 488;
        if (status == 0 && screen->caps.texture_border_color_quirk != 2147549673u)
            status = 489;
        if (status == 0 && screen->caps.max_texel_buffer_elements != 2147549674u)
            status = 490;
        if (status == 0 && screen->caps.max_viewports != 2147549675u)
            status = 491;
        if (status == 0 && screen->caps.max_geometry_output_vertices != 2147549676u)
            status = 492;
        if (status == 0 && screen->caps.max_geometry_total_output_components != 2147549677u)
            status = 493;
        if (status == 0 && screen->caps.max_texture_gather_components != 2147549678u)
            status = 494;
        if (status == 0 && screen->caps.max_vertex_streams != 2147549679u)
            status = 495;
        if (status == 0 && screen->caps.vendor_id != 2147549680u)
            status = 496;
        if (status == 0 && screen->caps.device_id != 2147549681u)
            status = 497;
        if (status == 0 && screen->caps.video_memory != 2147549682u)
            status = 498;
        if (status == 0 && screen->caps.max_vertex_attrib_stride != 2147549683u)
            status = 499;
        if (status == 0 && screen->caps.max_shader_patch_varyings != 2147549684u)
            status = 500;
        if (status == 0 && screen->caps.shader_buffer_offset_alignment != 2147549685u)
            status = 501;
        if (status == 0 && screen->caps.pci_group != 2147549686u)
            status = 502;
        if (status == 0 && screen->caps.pci_bus != 2147549687u)
            status = 503;
        if (status == 0 && screen->caps.pci_device != 2147549688u)
            status = 504;
        if (status == 0 && screen->caps.pci_function != 2147549689u)
            status = 505;
        if (status == 0 && screen->caps.max_window_rectangles != 2147549690u)
            status = 506;
        if (status == 0 && screen->caps.viewport_subpixel_bits != 2147549691u)
            status = 507;
        if (status == 0 && screen->caps.rasterizer_subpixel_bits != 2147549692u)
            status = 508;
        if (status == 0 && screen->caps.mixed_color_depth_bits != 2147549693u)
            status = 509;
        if (status == 0 && screen->caps.fbfetch != 2147549694u)
            status = 510;
        if (status == 0 && screen->caps.blend_equation_advanced != 2147549695u)
            status = 511;
        if (status == 0 && screen->caps.sparse_buffer_page_size != 2147549696u)
            status = 512;
        if (status == 0 && screen->caps.max_combined_shader_output_resources != 2147549697u)
            status = 513;
        if (status == 0 && screen->caps.framebuffer_msaa_constraints != 2147549698u)
            status = 514;
        if (status == 0 && screen->caps.context_priority_mask != 2147549699u)
            status = 515;
        if (status == 0 && screen->caps.constbuf0_flags != 2147549700u)
            status = 516;
        if (status == 0 && screen->caps.max_conservative_raster_subpixel_precision_bias != 2147549701u)
            status = 517;
        if (status == 0 && screen->caps.max_gs_invocations != 2147549702u)
            status = 518;
        if (status == 0 && screen->caps.max_shader_buffer_size != 2147549703u)
            status = 519;
        if (status == 0 && screen->caps.max_combined_shader_buffers != 2147549704u)
            status = 520;
        if (status == 0 && screen->caps.max_combined_image_uniforms != 2147549705u)
            status = 521;
        if (status == 0 && screen->caps.max_combined_hw_atomic_counters != 2147549706u)
            status = 522;
        if (status == 0 && screen->caps.max_combined_hw_atomic_counter_buffers != 2147549707u)
            status = 523;
        if (status == 0 && screen->caps.max_texture_upload_memory_budget != 2147549708u)
            status = 524;
        if (status == 0 && screen->caps.max_vertex_element_src_offset != 2147549709u)
            status = 525;
        if (status == 0 && screen->caps.max_varyings != 2147549710u)
            status = 526;
        if (status == 0 && screen->caps.ignored_output_varyings[0] != 9223372041149743631ull)
            status = 527;
        if (status == 0 && screen->caps.ignored_output_varyings[1] != 9223372041149743632ull)
            status = 528;
        if (status == 0 && screen->caps.ignored_output_varyings[2] != 9223372041149743633ull)
            status = 529;
        if (status == 0 && screen->caps.ignored_output_varyings[3] != 9223372041149743634ull)
            status = 530;
        if (status == 0 && screen->caps.ignored_output_varyings[4] != 9223372041149743635ull)
            status = 531;
        if (status == 0 && screen->caps.ignored_output_varyings[5] != 9223372041149743636ull)
            status = 532;
        if (status == 0 && screen->caps.ignored_output_varyings[6] != 9223372041149743637ull)
            status = 533;
        if (status == 0 && screen->caps.ignored_output_varyings[7] != 9223372041149743638ull)
            status = 534;
        if (status == 0 && screen->caps.dmabuf != 2147549719u)
            status = 535;
        if (status == 0 && screen->caps.clip_planes != 2147549720u)
            status = 536;
        if (status == 0 && screen->caps.max_vertex_buffers != 2147549721u)
            status = 537;
        if (status == 0 && screen->caps.gl_begin_end_buffer_size != 2147549722u)
            status = 538;
        if (status == 0 && screen->caps.glsl_zero_init != 2147549723u)
            status = 539;
        if (status == 0 && screen->caps.max_texture_mb != 2147549724u)
            status = 540;
        if (status == 0 && screen->caps.supported_prim_modes != 2147549725u)
            status = 541;
        if (status == 0 && screen->caps.supported_prim_modes_with_restart != 2147549726u)
            status = 542;
        if (status == 0 && screen->caps.max_sparse_texture_size != 2147549727u)
            status = 543;
        if (status == 0 && screen->caps.max_sparse_3d_texture_size != 2147549728u)
            status = 544;
        if (status == 0 && screen->caps.max_sparse_array_texture_layers != 2147549729u)
            status = 545;
        if (status == 0 && screen->caps.max_constant_buffer_size != 2147549730u)
            status = 546;
        if (status == 0 && screen->caps.query_timestamp_bits != 2147549731u)
            status = 547;
        if (status == 0 && screen->caps.shader_subgroup_size != 2147549732u)
            status = 548;
        if (status == 0 && screen->caps.shader_subgroup_supported_stages != 2147549733u)
            status = 549;
        if (status == 0 && screen->caps.shader_subgroup_supported_features != 2147549734u)
            status = 550;
        if (status == 0 && screen->caps.shader_pixel_local_storage_size != 2147549735u)
            status = 551;
        if (status == 0 && screen->caps.shader_pixel_local_storage_fast_size != 2147549736u)
            status = 552;
        if (status == 0 && screen->caps.multiview != 2147549737u)
            status = 553;
        if (status == 0 && screen->caps.max_label_length != 2147549738u)
            status = 554;
        if (status == 0 && screen->caps.max_timeline_semaphore_difference != 9223372041149743659ull)
            status = 555;
        if (status == 0 && screen->caps.map_client_pointer != 2147549740u)
            status = 556;
        if (status == 0 && screen->caps.min_vma != 9223372041149743661ull)
            status = 557;
        if (status == 0 && screen->caps.max_vma != 9223372041149743662ull)
            status = 558;
        if (status == 0 && screen->caps.hw_clear_buffer_sizes != 33583u)
            status = 559;
        if (status == 0 && screen->caps.device_type != 2147549744u)
            status = 560;
        if (status == 0 && screen->caps.vertex_input_alignment != 2147549745u)
            status = 561;
        if (status == 0 && screen->caps.endianness != 2147549746u)
            status = 562;
        if (status == 0 && screen->caps.point_size_fixed != 2147549747u)
            status = 563;
        if (status == 0 && screen->caps.min_line_width != 1564.25f)
            status = 564;
        if (status == 0 && screen->caps.min_line_width_aa != 1565.25f)
            status = 565;
        if (status == 0 && screen->caps.max_line_width != 1566.25f)
            status = 566;
        if (status == 0 && screen->caps.max_line_width_aa != 1567.25f)
            status = 567;
        if (status == 0 && screen->caps.line_width_granularity != 1568.25f)
            status = 568;
        if (status == 0 && screen->caps.min_point_size != 1569.25f)
            status = 569;
        if (status == 0 && screen->caps.min_point_size_aa != 1570.25f)
            status = 570;
        if (status == 0 && screen->caps.max_point_size != 1571.25f)
            status = 571;
        if (status == 0 && screen->caps.max_point_size_aa != 1572.25f)
            status = 572;
        if (status == 0 && screen->caps.point_size_granularity != 1573.25f)
            status = 573;
        if (status == 0 && screen->caps.max_texture_anisotropy != 1574.25f)
            status = 574;
        if (status == 0 && screen->caps.max_texture_lod_bias != 1575.25f)
            status = 575;
        if (status == 0 && screen->caps.min_conservative_raster_dilate != 1576.25f)
            status = 576;
        if (status == 0 && screen->caps.max_conservative_raster_dilate != 1577.25f)
            status = 577;
        if (status == 0 && screen->caps.conservative_raster_dilate_granularity != 1578.25f)
            status = 578;
        if (status == 0 && screen->caps.mesh.max_task_work_group_total_count != 2147549763u)
            status = 579;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_total_count != 2147549764u)
            status = 580;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_invocations != 2147549765u)
            status = 581;
        if (status == 0 && screen->caps.mesh.max_task_work_group_invocations != 2147549766u)
            status = 582;
        if (status == 0 && screen->caps.mesh.max_task_payload_size != 2147549767u)
            status = 583;
        if (status == 0 && screen->caps.mesh.max_task_shared_memory_size != 2147549768u)
            status = 584;
        if (status == 0 && screen->caps.mesh.max_mesh_shared_memory_size != 2147549769u)
            status = 585;
        if (status == 0 && screen->caps.mesh.max_task_payload_and_shared_memory_size != 2147549770u)
            status = 586;
        if (status == 0 && screen->caps.mesh.max_mesh_payload_and_shared_memory_size != 2147549771u)
            status = 587;
        if (status == 0 && screen->caps.mesh.max_mesh_output_memory_size != 2147549772u)
            status = 588;
        if (status == 0 && screen->caps.mesh.max_mesh_payload_and_output_memory_size != 2147549773u)
            status = 589;
        if (status == 0 && screen->caps.mesh.max_mesh_output_vertices != 2147549774u)
            status = 590;
        if (status == 0 && screen->caps.mesh.max_mesh_output_primitives != 2147549775u)
            status = 591;
        if (status == 0 && screen->caps.mesh.max_mesh_output_components != 2147549776u)
            status = 592;
        if (status == 0 && screen->caps.mesh.max_mesh_output_layers != 2147549777u)
            status = 593;
        if (status == 0 && screen->caps.mesh.max_mesh_multiview_view_count != 2147549778u)
            status = 594;
        if (status == 0 && screen->caps.mesh.mesh_output_per_vertex_granularity != 2147549779u)
            status = 595;
        if (status == 0 && screen->caps.mesh.mesh_output_per_primitive_granularity != 2147549780u)
            status = 596;
        if (status == 0 && screen->caps.mesh.max_preferred_task_work_group_invocations != 2147549781u)
            status = 597;
        if (status == 0 && screen->caps.mesh.max_preferred_mesh_work_group_invocations != 2147549782u)
            status = 598;
        if (status == 0 && screen->caps.mesh.mesh_prefers_local_invocation_vertex_output != 1)
            status = 599;
        if (status == 0 && screen->caps.mesh.mesh_prefers_local_invocation_primitive_output != 0)
            status = 600;
        if (status == 0 && screen->caps.mesh.mesh_prefers_compact_vertex_output != 0)
            status = 601;
        if (status == 0 && screen->caps.mesh.mesh_prefers_compact_primitive_output != 1)
            status = 602;
        if (status == 0 && screen->caps.mesh.max_task_work_group_count[0] != 2147549787u)
            status = 603;
        if (status == 0 && screen->caps.mesh.max_task_work_group_count[1] != 2147549788u)
            status = 604;
        if (status == 0 && screen->caps.mesh.max_task_work_group_count[2] != 2147549789u)
            status = 605;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_count[0] != 2147549790u)
            status = 606;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_count[1] != 2147549791u)
            status = 607;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_count[2] != 2147549792u)
            status = 608;
        if (status == 0 && screen->caps.mesh.max_task_work_group_size[0] != 2147549793u)
            status = 609;
        if (status == 0 && screen->caps.mesh.max_task_work_group_size[1] != 2147549794u)
            status = 610;
        if (status == 0 && screen->caps.mesh.max_task_work_group_size[2] != 2147549795u)
            status = 611;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_size[0] != 2147549796u)
            status = 612;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_size[1] != 2147549797u)
            status = 613;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_size[2] != 2147549798u)
            status = 614;
        if (status == 0 && screen->caps.mesh.pipeline_statistic_queries != 1)
            status = 615;
        if (status == 0 && screen->compute_caps.address_bits != 2147549800u)
            status = 616;
        if (status == 0 && screen->compute_caps.grid_dimension != 2147549801u)
            status = 617;
        if (status == 0 && screen->compute_caps.max_grid_size[0] != 2147549802u)
            status = 618;
        if (status == 0 && screen->compute_caps.max_grid_size[1] != 2147549803u)
            status = 619;
        if (status == 0 && screen->compute_caps.max_grid_size[2] != 2147549804u)
            status = 620;
        if (status == 0 && screen->compute_caps.max_block_size[0] != 2147549805u)
            status = 621;
        if (status == 0 && screen->compute_caps.max_block_size[1] != 2147549806u)
            status = 622;
        if (status == 0 && screen->compute_caps.max_block_size[2] != 2147549807u)
            status = 623;
        if (status == 0 && screen->compute_caps.max_threads_per_block != 2147549808u)
            status = 624;
        if (status == 0 && screen->compute_caps.max_local_size != 2147549809u)
            status = 625;
        if (status == 0 && screen->compute_caps.max_clock_frequency != 2147549810u)
            status = 626;
        if (status == 0 && screen->compute_caps.max_compute_units != 2147549811u)
            status = 627;
        if (status == 0 && screen->compute_caps.max_subgroups != 2147549812u)
            status = 628;
        if (status == 0 && screen->compute_caps.subgroup_sizes != 2147549813u)
            status = 629;
        if (status == 0 && screen->compute_caps.max_variable_threads_per_block != 2147549814u)
            status = 630;
        if (status == 0 && screen->compute_caps.max_mem_alloc_size != 9223372041149743735ull)
            status = 631;
        if (status == 0 && screen->compute_caps.max_global_size != 9223372041149743736ull)
            status = 632;
    }
    if (seed == 1) {
        if (status == 0 && screen->shader_caps[0].max_instructions != 2147549187u)
            status = 633;
        if (status == 0 && screen->shader_caps[0].max_alu_instructions != 2147549188u)
            status = 634;
        if (status == 0 && screen->shader_caps[0].max_tex_instructions != 2147549189u)
            status = 635;
        if (status == 0 && screen->shader_caps[0].max_tex_indirections != 2147549190u)
            status = 636;
        if (status == 0 && screen->shader_caps[0].max_control_flow_depth != 2147549191u)
            status = 637;
        if (status == 0 && screen->shader_caps[0].max_inputs != 2147549192u)
            status = 638;
        if (status == 0 && screen->shader_caps[0].max_outputs != 2147549193u)
            status = 639;
        if (status == 0 && screen->shader_caps[0].max_const_buffer0_size != 2147549194u)
            status = 640;
        if (status == 0 && screen->shader_caps[0].max_const_buffers != 2147549195u)
            status = 641;
        if (status == 0 && screen->shader_caps[0].max_temps != 2147549196u)
            status = 642;
        if (status == 0 && screen->shader_caps[0].max_texture_samplers != 2147549197u)
            status = 643;
        if (status == 0 && screen->shader_caps[0].max_sampler_views != 2147549198u)
            status = 644;
        if (status == 0 && screen->shader_caps[0].max_shader_buffers != 2147549199u)
            status = 645;
        if (status == 0 && screen->shader_caps[0].max_shader_images != 2147549200u)
            status = 646;
        if (status == 0 && screen->shader_caps[0].max_hw_atomic_counters != 2147549201u)
            status = 647;
        if (status == 0 && screen->shader_caps[0].max_hw_atomic_counter_buffers != 2147549202u)
            status = 648;
        if (status == 0 && screen->shader_caps[0].supported_irs != 2147549203u)
            status = 649;
        if (status == 0 && screen->shader_caps[0].cont_supported != 0)
            status = 650;
        if (status == 0 && screen->shader_caps[0].indirect_temp_addr != 0)
            status = 651;
        if (status == 0 && screen->shader_caps[0].indirect_const_addr != 1)
            status = 652;
        if (status == 0 && screen->shader_caps[0].subroutines != 1)
            status = 653;
        if (status == 0 && screen->shader_caps[0].integers != 0)
            status = 654;
        if (status == 0 && screen->shader_caps[0].int64_atomics != 0)
            status = 655;
        if (status == 0 && screen->shader_caps[0].fp16 != 1)
            status = 656;
        if (status == 0 && screen->shader_caps[0].fp16_derivatives != 1)
            status = 657;
        if (status == 0 && screen->shader_caps[0].fp16_const_buffers != 0)
            status = 658;
        if (status == 0 && screen->shader_caps[0].fp16_no_denorms != 0)
            status = 659;
        if (status == 0 && screen->shader_caps[0].int16 != 1)
            status = 660;
        if (status == 0 && screen->shader_caps[0].glsl_16bit_consts != 1)
            status = 661;
        if (status == 0 && screen->shader_caps[0].glsl_16bit_load_dst != 0)
            status = 662;
        if (status == 0 && screen->shader_caps[0].tgsi_sqrt_supported != 0)
            status = 663;
        if (status == 0 && screen->shader_caps[0].tgsi_any_inout_decl_range != 1)
            status = 664;
        if (status == 0 && screen->shader_caps[1].max_instructions != 2147549219u)
            status = 665;
        if (status == 0 && screen->shader_caps[1].max_alu_instructions != 2147549220u)
            status = 666;
        if (status == 0 && screen->shader_caps[1].max_tex_instructions != 2147549221u)
            status = 667;
        if (status == 0 && screen->shader_caps[1].max_tex_indirections != 2147549222u)
            status = 668;
        if (status == 0 && screen->shader_caps[1].max_control_flow_depth != 2147549223u)
            status = 669;
        if (status == 0 && screen->shader_caps[1].max_inputs != 2147549224u)
            status = 670;
        if (status == 0 && screen->shader_caps[1].max_outputs != 2147549225u)
            status = 671;
        if (status == 0 && screen->shader_caps[1].max_const_buffer0_size != 2147549226u)
            status = 672;
        if (status == 0 && screen->shader_caps[1].max_const_buffers != 2147549227u)
            status = 673;
        if (status == 0 && screen->shader_caps[1].max_temps != 2147549228u)
            status = 674;
        if (status == 0 && screen->shader_caps[1].max_texture_samplers != 2147549229u)
            status = 675;
        if (status == 0 && screen->shader_caps[1].max_sampler_views != 2147549230u)
            status = 676;
        if (status == 0 && screen->shader_caps[1].max_shader_buffers != 2147549231u)
            status = 677;
        if (status == 0 && screen->shader_caps[1].max_shader_images != 2147549232u)
            status = 678;
        if (status == 0 && screen->shader_caps[1].max_hw_atomic_counters != 2147549233u)
            status = 679;
        if (status == 0 && screen->shader_caps[1].max_hw_atomic_counter_buffers != 2147549234u)
            status = 680;
        if (status == 0 && screen->shader_caps[1].supported_irs != 2147549235u)
            status = 681;
        if (status == 0 && screen->shader_caps[1].cont_supported != 0)
            status = 682;
        if (status == 0 && screen->shader_caps[1].indirect_temp_addr != 0)
            status = 683;
        if (status == 0 && screen->shader_caps[1].indirect_const_addr != 1)
            status = 684;
        if (status == 0 && screen->shader_caps[1].subroutines != 1)
            status = 685;
        if (status == 0 && screen->shader_caps[1].integers != 0)
            status = 686;
        if (status == 0 && screen->shader_caps[1].int64_atomics != 0)
            status = 687;
        if (status == 0 && screen->shader_caps[1].fp16 != 1)
            status = 688;
        if (status == 0 && screen->shader_caps[1].fp16_derivatives != 1)
            status = 689;
        if (status == 0 && screen->shader_caps[1].fp16_const_buffers != 0)
            status = 690;
        if (status == 0 && screen->shader_caps[1].fp16_no_denorms != 0)
            status = 691;
        if (status == 0 && screen->shader_caps[1].int16 != 1)
            status = 692;
        if (status == 0 && screen->shader_caps[1].glsl_16bit_consts != 1)
            status = 693;
        if (status == 0 && screen->shader_caps[1].glsl_16bit_load_dst != 0)
            status = 694;
        if (status == 0 && screen->shader_caps[1].tgsi_sqrt_supported != 0)
            status = 695;
        if (status == 0 && screen->shader_caps[1].tgsi_any_inout_decl_range != 1)
            status = 696;
        if (status == 0 && screen->shader_caps[2].max_instructions != 2147549251u)
            status = 697;
        if (status == 0 && screen->shader_caps[2].max_alu_instructions != 2147549252u)
            status = 698;
        if (status == 0 && screen->shader_caps[2].max_tex_instructions != 2147549253u)
            status = 699;
        if (status == 0 && screen->shader_caps[2].max_tex_indirections != 2147549254u)
            status = 700;
        if (status == 0 && screen->shader_caps[2].max_control_flow_depth != 2147549255u)
            status = 701;
        if (status == 0 && screen->shader_caps[2].max_inputs != 2147549256u)
            status = 702;
        if (status == 0 && screen->shader_caps[2].max_outputs != 2147549257u)
            status = 703;
        if (status == 0 && screen->shader_caps[2].max_const_buffer0_size != 2147549258u)
            status = 704;
        if (status == 0 && screen->shader_caps[2].max_const_buffers != 2147549259u)
            status = 705;
        if (status == 0 && screen->shader_caps[2].max_temps != 2147549260u)
            status = 706;
        if (status == 0 && screen->shader_caps[2].max_texture_samplers != 2147549261u)
            status = 707;
        if (status == 0 && screen->shader_caps[2].max_sampler_views != 2147549262u)
            status = 708;
        if (status == 0 && screen->shader_caps[2].max_shader_buffers != 2147549263u)
            status = 709;
        if (status == 0 && screen->shader_caps[2].max_shader_images != 2147549264u)
            status = 710;
        if (status == 0 && screen->shader_caps[2].max_hw_atomic_counters != 2147549265u)
            status = 711;
        if (status == 0 && screen->shader_caps[2].max_hw_atomic_counter_buffers != 2147549266u)
            status = 712;
        if (status == 0 && screen->shader_caps[2].supported_irs != 2147549267u)
            status = 713;
        if (status == 0 && screen->shader_caps[2].cont_supported != 0)
            status = 714;
        if (status == 0 && screen->shader_caps[2].indirect_temp_addr != 0)
            status = 715;
        if (status == 0 && screen->shader_caps[2].indirect_const_addr != 1)
            status = 716;
        if (status == 0 && screen->shader_caps[2].subroutines != 1)
            status = 717;
        if (status == 0 && screen->shader_caps[2].integers != 0)
            status = 718;
        if (status == 0 && screen->shader_caps[2].int64_atomics != 0)
            status = 719;
        if (status == 0 && screen->shader_caps[2].fp16 != 1)
            status = 720;
        if (status == 0 && screen->shader_caps[2].fp16_derivatives != 1)
            status = 721;
        if (status == 0 && screen->shader_caps[2].fp16_const_buffers != 0)
            status = 722;
        if (status == 0 && screen->shader_caps[2].fp16_no_denorms != 0)
            status = 723;
        if (status == 0 && screen->shader_caps[2].int16 != 1)
            status = 724;
        if (status == 0 && screen->shader_caps[2].glsl_16bit_consts != 1)
            status = 725;
        if (status == 0 && screen->shader_caps[2].glsl_16bit_load_dst != 0)
            status = 726;
        if (status == 0 && screen->shader_caps[2].tgsi_sqrt_supported != 0)
            status = 727;
        if (status == 0 && screen->shader_caps[2].tgsi_any_inout_decl_range != 1)
            status = 728;
        if (status == 0 && screen->shader_caps[3].max_instructions != 2147549283u)
            status = 729;
        if (status == 0 && screen->shader_caps[3].max_alu_instructions != 2147549284u)
            status = 730;
        if (status == 0 && screen->shader_caps[3].max_tex_instructions != 2147549285u)
            status = 731;
        if (status == 0 && screen->shader_caps[3].max_tex_indirections != 2147549286u)
            status = 732;
        if (status == 0 && screen->shader_caps[3].max_control_flow_depth != 2147549287u)
            status = 733;
        if (status == 0 && screen->shader_caps[3].max_inputs != 2147549288u)
            status = 734;
        if (status == 0 && screen->shader_caps[3].max_outputs != 2147549289u)
            status = 735;
        if (status == 0 && screen->shader_caps[3].max_const_buffer0_size != 2147549290u)
            status = 736;
        if (status == 0 && screen->shader_caps[3].max_const_buffers != 2147549291u)
            status = 737;
        if (status == 0 && screen->shader_caps[3].max_temps != 2147549292u)
            status = 738;
        if (status == 0 && screen->shader_caps[3].max_texture_samplers != 2147549293u)
            status = 739;
        if (status == 0 && screen->shader_caps[3].max_sampler_views != 2147549294u)
            status = 740;
        if (status == 0 && screen->shader_caps[3].max_shader_buffers != 2147549295u)
            status = 741;
        if (status == 0 && screen->shader_caps[3].max_shader_images != 2147549296u)
            status = 742;
        if (status == 0 && screen->shader_caps[3].max_hw_atomic_counters != 2147549297u)
            status = 743;
        if (status == 0 && screen->shader_caps[3].max_hw_atomic_counter_buffers != 2147549298u)
            status = 744;
        if (status == 0 && screen->shader_caps[3].supported_irs != 2147549299u)
            status = 745;
        if (status == 0 && screen->shader_caps[3].cont_supported != 0)
            status = 746;
        if (status == 0 && screen->shader_caps[3].indirect_temp_addr != 0)
            status = 747;
        if (status == 0 && screen->shader_caps[3].indirect_const_addr != 1)
            status = 748;
        if (status == 0 && screen->shader_caps[3].subroutines != 1)
            status = 749;
        if (status == 0 && screen->shader_caps[3].integers != 0)
            status = 750;
        if (status == 0 && screen->shader_caps[3].int64_atomics != 0)
            status = 751;
        if (status == 0 && screen->shader_caps[3].fp16 != 1)
            status = 752;
        if (status == 0 && screen->shader_caps[3].fp16_derivatives != 1)
            status = 753;
        if (status == 0 && screen->shader_caps[3].fp16_const_buffers != 0)
            status = 754;
        if (status == 0 && screen->shader_caps[3].fp16_no_denorms != 0)
            status = 755;
        if (status == 0 && screen->shader_caps[3].int16 != 1)
            status = 756;
        if (status == 0 && screen->shader_caps[3].glsl_16bit_consts != 1)
            status = 757;
        if (status == 0 && screen->shader_caps[3].glsl_16bit_load_dst != 0)
            status = 758;
        if (status == 0 && screen->shader_caps[3].tgsi_sqrt_supported != 0)
            status = 759;
        if (status == 0 && screen->shader_caps[3].tgsi_any_inout_decl_range != 1)
            status = 760;
        if (status == 0 && screen->shader_caps[4].max_instructions != 2147549315u)
            status = 761;
        if (status == 0 && screen->shader_caps[4].max_alu_instructions != 2147549316u)
            status = 762;
        if (status == 0 && screen->shader_caps[4].max_tex_instructions != 2147549317u)
            status = 763;
        if (status == 0 && screen->shader_caps[4].max_tex_indirections != 2147549318u)
            status = 764;
        if (status == 0 && screen->shader_caps[4].max_control_flow_depth != 2147549319u)
            status = 765;
        if (status == 0 && screen->shader_caps[4].max_inputs != 2147549320u)
            status = 766;
        if (status == 0 && screen->shader_caps[4].max_outputs != 2147549321u)
            status = 767;
        if (status == 0 && screen->shader_caps[4].max_const_buffer0_size != 2147549322u)
            status = 768;
        if (status == 0 && screen->shader_caps[4].max_const_buffers != 2147549323u)
            status = 769;
        if (status == 0 && screen->shader_caps[4].max_temps != 2147549324u)
            status = 770;
        if (status == 0 && screen->shader_caps[4].max_texture_samplers != 2147549325u)
            status = 771;
        if (status == 0 && screen->shader_caps[4].max_sampler_views != 2147549326u)
            status = 772;
        if (status == 0 && screen->shader_caps[4].max_shader_buffers != 2147549327u)
            status = 773;
        if (status == 0 && screen->shader_caps[4].max_shader_images != 2147549328u)
            status = 774;
        if (status == 0 && screen->shader_caps[4].max_hw_atomic_counters != 2147549329u)
            status = 775;
        if (status == 0 && screen->shader_caps[4].max_hw_atomic_counter_buffers != 2147549330u)
            status = 776;
        if (status == 0 && screen->shader_caps[4].supported_irs != 2147549331u)
            status = 777;
        if (status == 0 && screen->shader_caps[4].cont_supported != 0)
            status = 778;
        if (status == 0 && screen->shader_caps[4].indirect_temp_addr != 0)
            status = 779;
        if (status == 0 && screen->shader_caps[4].indirect_const_addr != 1)
            status = 780;
        if (status == 0 && screen->shader_caps[4].subroutines != 1)
            status = 781;
        if (status == 0 && screen->shader_caps[4].integers != 0)
            status = 782;
        if (status == 0 && screen->shader_caps[4].int64_atomics != 0)
            status = 783;
        if (status == 0 && screen->shader_caps[4].fp16 != 1)
            status = 784;
        if (status == 0 && screen->shader_caps[4].fp16_derivatives != 1)
            status = 785;
        if (status == 0 && screen->shader_caps[4].fp16_const_buffers != 0)
            status = 786;
        if (status == 0 && screen->shader_caps[4].fp16_no_denorms != 0)
            status = 787;
        if (status == 0 && screen->shader_caps[4].int16 != 1)
            status = 788;
        if (status == 0 && screen->shader_caps[4].glsl_16bit_consts != 1)
            status = 789;
        if (status == 0 && screen->shader_caps[4].glsl_16bit_load_dst != 0)
            status = 790;
        if (status == 0 && screen->shader_caps[4].tgsi_sqrt_supported != 0)
            status = 791;
        if (status == 0 && screen->shader_caps[4].tgsi_any_inout_decl_range != 1)
            status = 792;
        if (status == 0 && screen->shader_caps[5].max_instructions != 2147549347u)
            status = 793;
        if (status == 0 && screen->shader_caps[5].max_alu_instructions != 2147549348u)
            status = 794;
        if (status == 0 && screen->shader_caps[5].max_tex_instructions != 2147549349u)
            status = 795;
        if (status == 0 && screen->shader_caps[5].max_tex_indirections != 2147549350u)
            status = 796;
        if (status == 0 && screen->shader_caps[5].max_control_flow_depth != 2147549351u)
            status = 797;
        if (status == 0 && screen->shader_caps[5].max_inputs != 2147549352u)
            status = 798;
        if (status == 0 && screen->shader_caps[5].max_outputs != 2147549353u)
            status = 799;
        if (status == 0 && screen->shader_caps[5].max_const_buffer0_size != 2147549354u)
            status = 800;
        if (status == 0 && screen->shader_caps[5].max_const_buffers != 2147549355u)
            status = 801;
        if (status == 0 && screen->shader_caps[5].max_temps != 2147549356u)
            status = 802;
        if (status == 0 && screen->shader_caps[5].max_texture_samplers != 2147549357u)
            status = 803;
        if (status == 0 && screen->shader_caps[5].max_sampler_views != 2147549358u)
            status = 804;
        if (status == 0 && screen->shader_caps[5].max_shader_buffers != 2147549359u)
            status = 805;
        if (status == 0 && screen->shader_caps[5].max_shader_images != 2147549360u)
            status = 806;
        if (status == 0 && screen->shader_caps[5].max_hw_atomic_counters != 2147549361u)
            status = 807;
        if (status == 0 && screen->shader_caps[5].max_hw_atomic_counter_buffers != 2147549362u)
            status = 808;
        if (status == 0 && screen->shader_caps[5].supported_irs != 2147549363u)
            status = 809;
        if (status == 0 && screen->shader_caps[5].cont_supported != 0)
            status = 810;
        if (status == 0 && screen->shader_caps[5].indirect_temp_addr != 0)
            status = 811;
        if (status == 0 && screen->shader_caps[5].indirect_const_addr != 1)
            status = 812;
        if (status == 0 && screen->shader_caps[5].subroutines != 1)
            status = 813;
        if (status == 0 && screen->shader_caps[5].integers != 0)
            status = 814;
        if (status == 0 && screen->shader_caps[5].int64_atomics != 0)
            status = 815;
        if (status == 0 && screen->shader_caps[5].fp16 != 1)
            status = 816;
        if (status == 0 && screen->shader_caps[5].fp16_derivatives != 1)
            status = 817;
        if (status == 0 && screen->shader_caps[5].fp16_const_buffers != 0)
            status = 818;
        if (status == 0 && screen->shader_caps[5].fp16_no_denorms != 0)
            status = 819;
        if (status == 0 && screen->shader_caps[5].int16 != 1)
            status = 820;
        if (status == 0 && screen->shader_caps[5].glsl_16bit_consts != 1)
            status = 821;
        if (status == 0 && screen->shader_caps[5].glsl_16bit_load_dst != 0)
            status = 822;
        if (status == 0 && screen->shader_caps[5].tgsi_sqrt_supported != 0)
            status = 823;
        if (status == 0 && screen->shader_caps[5].tgsi_any_inout_decl_range != 1)
            status = 824;
        if (status == 0 && screen->shader_caps[6].max_instructions != 2147549379u)
            status = 825;
        if (status == 0 && screen->shader_caps[6].max_alu_instructions != 2147549380u)
            status = 826;
        if (status == 0 && screen->shader_caps[6].max_tex_instructions != 2147549381u)
            status = 827;
        if (status == 0 && screen->shader_caps[6].max_tex_indirections != 2147549382u)
            status = 828;
        if (status == 0 && screen->shader_caps[6].max_control_flow_depth != 2147549383u)
            status = 829;
        if (status == 0 && screen->shader_caps[6].max_inputs != 2147549384u)
            status = 830;
        if (status == 0 && screen->shader_caps[6].max_outputs != 2147549385u)
            status = 831;
        if (status == 0 && screen->shader_caps[6].max_const_buffer0_size != 2147549386u)
            status = 832;
        if (status == 0 && screen->shader_caps[6].max_const_buffers != 2147549387u)
            status = 833;
        if (status == 0 && screen->shader_caps[6].max_temps != 2147549388u)
            status = 834;
        if (status == 0 && screen->shader_caps[6].max_texture_samplers != 2147549389u)
            status = 835;
        if (status == 0 && screen->shader_caps[6].max_sampler_views != 2147549390u)
            status = 836;
        if (status == 0 && screen->shader_caps[6].max_shader_buffers != 2147549391u)
            status = 837;
        if (status == 0 && screen->shader_caps[6].max_shader_images != 2147549392u)
            status = 838;
        if (status == 0 && screen->shader_caps[6].max_hw_atomic_counters != 2147549393u)
            status = 839;
        if (status == 0 && screen->shader_caps[6].max_hw_atomic_counter_buffers != 2147549394u)
            status = 840;
        if (status == 0 && screen->shader_caps[6].supported_irs != 2147549395u)
            status = 841;
        if (status == 0 && screen->shader_caps[6].cont_supported != 0)
            status = 842;
        if (status == 0 && screen->shader_caps[6].indirect_temp_addr != 0)
            status = 843;
        if (status == 0 && screen->shader_caps[6].indirect_const_addr != 1)
            status = 844;
        if (status == 0 && screen->shader_caps[6].subroutines != 1)
            status = 845;
        if (status == 0 && screen->shader_caps[6].integers != 0)
            status = 846;
        if (status == 0 && screen->shader_caps[6].int64_atomics != 0)
            status = 847;
        if (status == 0 && screen->shader_caps[6].fp16 != 1)
            status = 848;
        if (status == 0 && screen->shader_caps[6].fp16_derivatives != 1)
            status = 849;
        if (status == 0 && screen->shader_caps[6].fp16_const_buffers != 0)
            status = 850;
        if (status == 0 && screen->shader_caps[6].fp16_no_denorms != 0)
            status = 851;
        if (status == 0 && screen->shader_caps[6].int16 != 1)
            status = 852;
        if (status == 0 && screen->shader_caps[6].glsl_16bit_consts != 1)
            status = 853;
        if (status == 0 && screen->shader_caps[6].glsl_16bit_load_dst != 0)
            status = 854;
        if (status == 0 && screen->shader_caps[6].tgsi_sqrt_supported != 0)
            status = 855;
        if (status == 0 && screen->shader_caps[6].tgsi_any_inout_decl_range != 1)
            status = 856;
        if (status == 0 && screen->shader_caps[7].max_instructions != 2147549411u)
            status = 857;
        if (status == 0 && screen->shader_caps[7].max_alu_instructions != 2147549412u)
            status = 858;
        if (status == 0 && screen->shader_caps[7].max_tex_instructions != 2147549413u)
            status = 859;
        if (status == 0 && screen->shader_caps[7].max_tex_indirections != 2147549414u)
            status = 860;
        if (status == 0 && screen->shader_caps[7].max_control_flow_depth != 2147549415u)
            status = 861;
        if (status == 0 && screen->shader_caps[7].max_inputs != 2147549416u)
            status = 862;
        if (status == 0 && screen->shader_caps[7].max_outputs != 2147549417u)
            status = 863;
        if (status == 0 && screen->shader_caps[7].max_const_buffer0_size != 2147549418u)
            status = 864;
        if (status == 0 && screen->shader_caps[7].max_const_buffers != 2147549419u)
            status = 865;
        if (status == 0 && screen->shader_caps[7].max_temps != 2147549420u)
            status = 866;
        if (status == 0 && screen->shader_caps[7].max_texture_samplers != 2147549421u)
            status = 867;
        if (status == 0 && screen->shader_caps[7].max_sampler_views != 2147549422u)
            status = 868;
        if (status == 0 && screen->shader_caps[7].max_shader_buffers != 2147549423u)
            status = 869;
        if (status == 0 && screen->shader_caps[7].max_shader_images != 2147549424u)
            status = 870;
        if (status == 0 && screen->shader_caps[7].max_hw_atomic_counters != 2147549425u)
            status = 871;
        if (status == 0 && screen->shader_caps[7].max_hw_atomic_counter_buffers != 2147549426u)
            status = 872;
        if (status == 0 && screen->shader_caps[7].supported_irs != 2147549427u)
            status = 873;
        if (status == 0 && screen->shader_caps[7].cont_supported != 0)
            status = 874;
        if (status == 0 && screen->shader_caps[7].indirect_temp_addr != 0)
            status = 875;
        if (status == 0 && screen->shader_caps[7].indirect_const_addr != 1)
            status = 876;
        if (status == 0 && screen->shader_caps[7].subroutines != 1)
            status = 877;
        if (status == 0 && screen->shader_caps[7].integers != 0)
            status = 878;
        if (status == 0 && screen->shader_caps[7].int64_atomics != 0)
            status = 879;
        if (status == 0 && screen->shader_caps[7].fp16 != 1)
            status = 880;
        if (status == 0 && screen->shader_caps[7].fp16_derivatives != 1)
            status = 881;
        if (status == 0 && screen->shader_caps[7].fp16_const_buffers != 0)
            status = 882;
        if (status == 0 && screen->shader_caps[7].fp16_no_denorms != 0)
            status = 883;
        if (status == 0 && screen->shader_caps[7].int16 != 1)
            status = 884;
        if (status == 0 && screen->shader_caps[7].glsl_16bit_consts != 1)
            status = 885;
        if (status == 0 && screen->shader_caps[7].glsl_16bit_load_dst != 0)
            status = 886;
        if (status == 0 && screen->shader_caps[7].tgsi_sqrt_supported != 0)
            status = 887;
        if (status == 0 && screen->shader_caps[7].tgsi_any_inout_decl_range != 1)
            status = 888;
        if (status == 0 && screen->caps.graphics != 1)
            status = 889;
        if (status == 0 && screen->caps.npot_textures != 0)
            status = 890;
        if (status == 0 && screen->caps.anisotropic_filter != 0)
            status = 891;
        if (status == 0 && screen->caps.occlusion_query != 1)
            status = 892;
        if (status == 0 && screen->caps.query_time_elapsed != 1)
            status = 893;
        if (status == 0 && screen->caps.texture_shadow_map != 0)
            status = 894;
        if (status == 0 && screen->caps.texture_swizzle != 0)
            status = 895;
        if (status == 0 && screen->caps.texture_mirror_clamp != 1)
            status = 896;
        if (status == 0 && screen->caps.blend_equation_separate != 1)
            status = 897;
        if (status == 0 && screen->caps.primitive_restart != 0)
            status = 898;
        if (status == 0 && screen->caps.primitive_restart_fixed_index != 0)
            status = 899;
        if (status == 0 && screen->caps.indep_blend_enable != 1)
            status = 900;
        if (status == 0 && screen->caps.indep_blend_func != 1)
            status = 901;
        if (status == 0 && screen->caps.fs_coord_origin_upper_left != 0)
            status = 902;
        if (status == 0 && screen->caps.fs_coord_origin_lower_left != 0)
            status = 903;
        if (status == 0 && screen->caps.fs_coord_pixel_center_half_integer != 1)
            status = 904;
        if (status == 0 && screen->caps.fs_coord_pixel_center_integer != 1)
            status = 905;
        if (status == 0 && screen->caps.depth_clip_disable != 0)
            status = 906;
        if (status == 0 && screen->caps.depth_clip_disable_separate != 0)
            status = 907;
        if (status == 0 && screen->caps.depth_clamp_enable != 1)
            status = 908;
        if (status == 0 && screen->caps.shader_stencil_export != 1)
            status = 909;
        if (status == 0 && screen->caps.vs_instanceid != 0)
            status = 910;
        if (status == 0 && screen->caps.vertex_element_instance_divisor != 0)
            status = 911;
        if (status == 0 && screen->caps.fragment_color_clamped != 1)
            status = 912;
        if (status == 0 && screen->caps.mixed_colorbuffer_formats != 1)
            status = 913;
        if (status == 0 && screen->caps.seamless_cube_map != 0)
            status = 914;
        if (status == 0 && screen->caps.seamless_cube_map_per_texture != 0)
            status = 915;
        if (status == 0 && screen->caps.conditional_render != 1)
            status = 916;
        if (status == 0 && screen->caps.texture_barrier != 1)
            status = 917;
        if (status == 0 && screen->caps.stream_output_pause_resume != 0)
            status = 918;
        if (status == 0 && screen->caps.tgsi_can_compact_constants != 0)
            status = 919;
        if (status == 0 && screen->caps.vertex_color_unclamped != 1)
            status = 920;
        if (status == 0 && screen->caps.vertex_color_clamped != 1)
            status = 921;
        if (status == 0 && screen->caps.quads_follow_provoking_vertex_convention != 0)
            status = 922;
        if (status == 0 && screen->caps.user_vertex_buffers != 0)
            status = 923;
        if (status == 0 && screen->caps.compute != 1)
            status = 924;
        if (status == 0 && screen->caps.start_instance != 1)
            status = 925;
        if (status == 0 && screen->caps.query_timestamp != 0)
            status = 926;
        if (status == 0 && screen->caps.texture_multisample != 0)
            status = 927;
        if (status == 0 && screen->caps.cube_map_array != 1)
            status = 928;
        if (status == 0 && screen->caps.texture_buffer_objects != 1)
            status = 929;
        if (status == 0 && screen->caps.buffer_sampler_view_rgba_only != 0)
            status = 930;
        if (status == 0 && screen->caps.tgsi_texcoord != 0)
            status = 931;
        if (status == 0 && screen->caps.query_pipeline_statistics != 1)
            status = 932;
        if (status == 0 && screen->caps.mixed_framebuffer_sizes != 1)
            status = 933;
        if (status == 0 && screen->caps.vs_layer_viewport != 0)
            status = 934;
        if (status == 0 && screen->caps.texture_gather_sm5 != 0)
            status = 935;
        if (status == 0 && screen->caps.buffer_map_persistent_coherent != 1)
            status = 936;
        if (status == 0 && screen->caps.fake_sw_msaa != 1)
            status = 937;
        if (status == 0 && screen->caps.texture_query_lod != 0)
            status = 938;
        if (status == 0 && screen->caps.sample_shading != 0)
            status = 939;
        if (status == 0 && screen->caps.texture_gather_offsets != 1)
            status = 940;
        if (status == 0 && screen->caps.vs_window_space_position != 1)
            status = 941;
        if (status == 0 && screen->caps.draw_indirect != 0)
            status = 942;
        if (status == 0 && screen->caps.fs_fine_derivative != 0)
            status = 943;
        if (status == 0 && screen->caps.uma != 1)
            status = 944;
        if (status == 0 && screen->caps.conditional_render_inverted != 1)
            status = 945;
        if (status == 0 && screen->caps.sampler_view_target != 0)
            status = 946;
        if (status == 0 && screen->caps.clip_halfz != 0)
            status = 947;
        if (status == 0 && screen->caps.polygon_offset_clamp != 1)
            status = 948;
        if (status == 0 && screen->caps.multisample_z_resolve != 1)
            status = 949;
        if (status == 0 && screen->caps.resource_from_user_memory != 0)
            status = 950;
        if (status == 0 && screen->caps.resource_from_user_memory_compute_only != 0)
            status = 951;
        if (status == 0 && screen->caps.device_reset_status_query != 1)
            status = 952;
        if (status == 0 && screen->caps.texture_float_linear != 1)
            status = 953;
        if (status == 0 && screen->caps.texture_half_float_linear != 0)
            status = 954;
        if (status == 0 && screen->caps.depth_bounds_test != 0)
            status = 955;
        if (status == 0 && screen->caps.native_fp32_depth != 1)
            status = 956;
        if (status == 0 && screen->caps.texture_query_samples != 1)
            status = 957;
        if (status == 0 && screen->caps.force_persample_interp != 0)
            status = 958;
        if (status == 0 && screen->caps.shareable_shaders != 0)
            status = 959;
        if (status == 0 && screen->caps.copy_between_compressed_and_plain_formats != 1)
            status = 960;
        if (status == 0 && screen->caps.clear_scissored != 1)
            status = 961;
        if (status == 0 && screen->caps.clear_masked != 0)
            status = 962;
        if (status == 0 && screen->caps.draw_parameters != 0)
            status = 963;
        if (status == 0 && screen->caps.shader_pack_half_float != 1)
            status = 964;
        if (status == 0 && screen->caps.multi_draw_indirect != 1)
            status = 965;
        if (status == 0 && screen->caps.multi_draw_indirect_params != 0)
            status = 966;
        if (status == 0 && screen->caps.multi_draw_indirect_partial_stride != 0)
            status = 967;
        if (status == 0 && screen->caps.fs_position_is_sysval != 1)
            status = 968;
        if (status == 0 && screen->caps.fs_point_is_sysval != 1)
            status = 969;
        if (status == 0 && screen->caps.fs_face_is_integer_sysval != 0)
            status = 970;
        if (status == 0 && screen->caps.invalidate_buffer != 0)
            status = 971;
        if (status == 0 && screen->caps.generate_mipmap != 1)
            status = 972;
        if (status == 0 && screen->caps.string_marker != 1)
            status = 973;
        if (status == 0 && screen->caps.surface_no_compress != 0)
            status = 974;
        if (status == 0 && screen->caps.surface_reinterpret_blocks != 0)
            status = 975;
        if (status == 0 && screen->caps.compressed_surface_reinterpret_blocks_layered != 1)
            status = 976;
        if (status == 0 && screen->caps.query_buffer_object != 1)
            status = 977;
        if (status == 0 && screen->caps.query_memory_info != 0)
            status = 978;
        if (status == 0 && screen->caps.framebuffer_no_attachment != 0)
            status = 979;
        if (status == 0 && screen->caps.robust_buffer_access_behavior != 1)
            status = 980;
        if (status == 0 && screen->caps.cull_distance != 1)
            status = 981;
        if (status == 0 && screen->caps.shader_group_vote != 0)
            status = 982;
        if (status == 0 && screen->caps.shader_array_components != 0)
            status = 983;
        if (status == 0 && screen->caps.stream_output_interleave_buffers != 1)
            status = 984;
        if (status == 0 && screen->caps.native_fence_fd != 1)
            status = 985;
        if (status == 0 && screen->caps.glsl_tess_levels_as_inputs != 0)
            status = 986;
        if (status == 0 && screen->caps.legacy_math_rules != 0)
            status = 987;
        if (status == 0 && screen->caps.fp16 != 1)
            status = 988;
        if (status == 0 && screen->caps.doubles != 1)
            status = 989;
        if (status == 0 && screen->caps.int64 != 0)
            status = 990;
        if (status == 0 && screen->caps.shader_clock != 0)
            status = 991;
        if (status == 0 && screen->caps.shader_realtime_clock != 1)
            status = 992;
        if (status == 0 && screen->caps.polygon_mode_fill_rectangle != 1)
            status = 993;
        if (status == 0 && screen->caps.shader_ballot != 0)
            status = 994;
        if (status == 0 && screen->caps.tes_layer_viewport != 0)
            status = 995;
        if (status == 0 && screen->caps.can_bind_const_buffer_as_vertex != 1)
            status = 996;
        if (status == 0 && screen->caps.allow_mapped_buffers_during_execution != 1)
            status = 997;
        if (status == 0 && screen->caps.post_depth_coverage != 0)
            status = 998;
        if (status == 0 && screen->caps.bindless_texture != 0)
            status = 999;
        if (status == 0 && screen->caps.nir_samplers_as_deref != 1)
            status = 1000;
        if (status == 0 && screen->caps.query_so_overflow != 1)
            status = 1001;
        if (status == 0 && screen->caps.memobj != 0)
            status = 1002;
        if (status == 0 && screen->caps.load_constbuf != 0)
            status = 1003;
        if (status == 0 && screen->caps.tile_raster_order != 1)
            status = 1004;
        if (status == 0 && screen->caps.signed_vertex_buffer_offset != 1)
            status = 1005;
        if (status == 0 && screen->caps.fence_signal != 0)
            status = 1006;
        if (status == 0 && screen->caps.packed_uniforms != 0)
            status = 1007;
        if (status == 0 && screen->caps.conservative_raster_post_snap_triangles != 1)
            status = 1008;
        if (status == 0 && screen->caps.conservative_raster_post_snap_points_lines != 1)
            status = 1009;
        if (status == 0 && screen->caps.conservative_raster_pre_snap_triangles != 0)
            status = 1010;
        if (status == 0 && screen->caps.conservative_raster_pre_snap_points_lines != 0)
            status = 1011;
        if (status == 0 && screen->caps.conservative_raster_post_depth_coverage != 1)
            status = 1012;
        if (status == 0 && screen->caps.conservative_raster_inner_coverage != 1)
            status = 1013;
        if (status == 0 && screen->caps.programmable_sample_locations != 0)
            status = 1014;
        if (status == 0 && screen->caps.texture_mirror_clamp_to_edge != 0)
            status = 1015;
        if (status == 0 && screen->caps.surface_sample_count != 1)
            status = 1016;
        if (status == 0 && screen->caps.image_atomic_float_add != 1)
            status = 1017;
        if (status == 0 && screen->caps.query_pipeline_statistics_single != 0)
            status = 1018;
        if (status == 0 && screen->caps.dest_surface_srgb_control != 0)
            status = 1019;
        if (status == 0 && screen->caps.compute_grid_info_last_block != 1)
            status = 1020;
        if (status == 0 && screen->caps.compute_shader_derivatives != 1)
            status = 1021;
        if (status == 0 && screen->caps.image_load_formatted != 0)
            status = 1022;
        if (status == 0 && screen->caps.image_store_formatted != 0)
            status = 1023;
        if (status == 0 && screen->caps.throttle != 1)
            status = 1024;
        if (status == 0 && screen->caps.cl_gl_sharing != 1)
            status = 1025;
        if (status == 0 && screen->caps.prefer_compute_for_multimedia != 0)
            status = 1026;
        if (status == 0 && screen->caps.fragment_shader_interlock != 0)
            status = 1027;
        if (status == 0 && screen->caps.fbfetch_coherent != 1)
            status = 1028;
        if (status == 0 && screen->caps.atomic_float_minmax != 1)
            status = 1029;
        if (status == 0 && screen->caps.fragment_shader_texture_lod != 0)
            status = 1030;
        if (status == 0 && screen->caps.fragment_shader_derivatives != 0)
            status = 1031;
        if (status == 0 && screen->caps.fragment_shader_depth != 1)
            status = 1032;
        if (status == 0 && screen->caps.texture_shadow_lod != 1)
            status = 1033;
        if (status == 0 && screen->caps.shader_samples_identical != 0)
            status = 1034;
        if (status == 0 && screen->caps.image_atomic_inc_wrap != 0)
            status = 1035;
        if (status == 0 && screen->caps.prefer_imm_arrays_as_constbuf != 1)
            status = 1036;
        if (status == 0 && screen->caps.gl_spirv != 1)
            status = 1037;
        if (status == 0 && screen->caps.gl_spirv_variable_pointers != 0)
            status = 1038;
        if (status == 0 && screen->caps.demote_to_helper_invocation != 0)
            status = 1039;
        if (status == 0 && screen->caps.tgsi_tg4_component_in_swizzle != 1)
            status = 1040;
        if (status == 0 && screen->caps.flatshade != 1)
            status = 1041;
        if (status == 0 && screen->caps.alpha_test != 0)
            status = 1042;
        if (status == 0 && screen->caps.two_sided_color != 0)
            status = 1043;
        if (status == 0 && screen->caps.opencl_integer_functions != 1)
            status = 1044;
        if (status == 0 && screen->caps.integer_multiply_32x16 != 1)
            status = 1045;
        if (status == 0 && screen->caps.frontend_noop != 0)
            status = 1046;
        if (status == 0 && screen->caps.nir_images_as_deref != 0)
            status = 1047;
        if (status == 0 && screen->caps.packed_stream_output != 1)
            status = 1048;
        if (status == 0 && screen->caps.viewport_transform_lowered != 1)
            status = 1049;
        if (status == 0 && screen->caps.psiz_clamped != 0)
            status = 1050;
        if (status == 0 && screen->caps.viewport_swizzle != 0)
            status = 1051;
        if (status == 0 && screen->caps.system_svm != 1)
            status = 1052;
        if (status == 0 && screen->caps.viewport_mask != 1)
            status = 1053;
        if (status == 0 && screen->caps.alpha_to_coverage_dither_control != 0)
            status = 1054;
        if (status == 0 && screen->caps.map_unsynchronized_thread_safe != 0)
            status = 1055;
        if (status == 0 && screen->caps.nir_atomics_as_deref != 1)
            status = 1056;
        if (status == 0 && screen->caps.no_clip_on_copy_tex != 1)
            status = 1057;
        if (status == 0 && screen->caps.shader_atomic_int64 != 0)
            status = 1058;
        if (status == 0 && screen->caps.device_protected_surface != 0)
            status = 1059;
        if (status == 0 && screen->caps.prefer_real_buffer_in_constbuf0 != 1)
            status = 1060;
        if (status == 0 && screen->caps.gl_clamp != 1)
            status = 1061;
        if (status == 0 && screen->caps.texrect != 0)
            status = 1062;
        if (status == 0 && screen->caps.sampler_reduction_minmax != 0)
            status = 1063;
        if (status == 0 && screen->caps.sampler_reduction_minmax_arb != 1)
            status = 1064;
        if (status == 0 && screen->caps.allow_dynamic_vao_fastpath != 1)
            status = 1065;
        if (status == 0 && screen->caps.emulate_nonfixed_primitive_restart != 0)
            status = 1066;
        if (status == 0 && screen->caps.prefer_back_buffer_reuse != 0)
            status = 1067;
        if (status == 0 && screen->caps.draw_vertex_state != 1)
            status = 1068;
        if (status == 0 && screen->caps.prefer_pot_aligned_varyings != 1)
            status = 1069;
        if (status == 0 && screen->caps.sparse_texture_full_array_cube_mipmaps != 0)
            status = 1070;
        if (status == 0 && screen->caps.query_sparse_texture_residency != 0)
            status = 1071;
        if (status == 0 && screen->caps.clamp_sparse_texture_lod != 1)
            status = 1072;
        if (status == 0 && screen->caps.allow_draw_out_of_order != 1)
            status = 1073;
        if (status == 0 && screen->caps.hardware_gl_select != 0)
            status = 1074;
        if (status == 0 && screen->caps.dithering != 0)
            status = 1075;
        if (status == 0 && screen->caps.fbfetch_zs != 1)
            status = 1076;
        if (status == 0 && screen->caps.timeline_semaphore_import != 1)
            status = 1077;
        if (status == 0 && screen->caps.device_protected_context != 0)
            status = 1078;
        if (status == 0 && screen->caps.allow_glthread_buffer_subdata_opt != 0)
            status = 1079;
        if (status == 0 && screen->caps.null_textures != 1)
            status = 1080;
        if (status == 0 && screen->caps.astc_void_extents_need_denorm_flush != 1)
            status = 1081;
        if (status == 0 && screen->caps.validate_all_dirty_states != 0)
            status = 1082;
        if (status == 0 && screen->caps.has_const_bw != 0)
            status = 1083;
        if (status == 0 && screen->caps.performance_monitor != 1)
            status = 1084;
        if (status == 0 && screen->caps.texture_sampler_independent != 1)
            status = 1085;
        if (status == 0 && screen->caps.astc_decode_mode != 0)
            status = 1086;
        if (status == 0 && screen->caps.shader_subgroup_quad_all_stages != 0)
            status = 1087;
        if (status == 0 && screen->caps.call_finalize_nir_in_linker != 1)
            status = 1088;
        if (status == 0 && screen->caps.mesh_shader != 1)
            status = 1089;
        if (status == 0 && screen->caps.representative_fragment_test != 0)
            status = 1090;
        if (status == 0 && screen->caps.prefer_persp != 0)
            status = 1091;
        if (status == 0 && screen->caps.blit_3d != 1)
            status = 1092;
        if (status == 0 && screen->caps.glsl_bindless_handles_are_32bit != 1)
            status = 1093;
        if (status == 0 && screen->caps.polygon_stipple != 0)
            status = 1094;
        if (status == 0 && screen->caps.disable_custom_border_color_caching != 0)
            status = 1095;
        if (status == 0 && screen->caps.needs_split_planar_samplers != 1)
            status = 1096;
        if (status == 0 && screen->caps.accelerated != -66003)
            status = 1097;
        if (status == 0 && screen->caps.min_texel_offset != -66004)
            status = 1098;
        if (status == 0 && screen->caps.max_texel_offset != -66005)
            status = 1099;
        if (status == 0 && screen->caps.min_texture_gather_offset != -66006)
            status = 1100;
        if (status == 0 && screen->caps.max_texture_gather_offset != -66007)
            status = 1101;
        if (status == 0 && screen->caps.max_dual_source_render_targets != 2147549656u)
            status = 1102;
        if (status == 0 && screen->caps.max_render_targets != 2147549657u)
            status = 1103;
        if (status == 0 && screen->caps.max_texture_2d_size != 2147549658u)
            status = 1104;
        if (status == 0 && screen->caps.max_texture_3d_levels != 2147549659u)
            status = 1105;
        if (status == 0 && screen->caps.max_texture_cube_levels != 2147549660u)
            status = 1106;
        if (status == 0 && screen->caps.max_stream_output_buffers != 2147549661u)
            status = 1107;
        if (status == 0 && screen->caps.max_texture_array_layers != 2147549662u)
            status = 1108;
        if (status == 0 && screen->caps.max_stream_output_separate_components != 2147549663u)
            status = 1109;
        if (status == 0 && screen->caps.max_stream_output_interleaved_components != 2147549664u)
            status = 1110;
        if (status == 0 && screen->caps.glsl_feature_level != 2147549665u)
            status = 1111;
        if (status == 0 && screen->caps.glsl_feature_level_compatibility != 2147549666u)
            status = 1112;
        if (status == 0 && screen->caps.essl_feature_level != 2147549667u)
            status = 1113;
        if (status == 0 && screen->caps.constant_buffer_offset_alignment != 2147549668u)
            status = 1114;
        if (status == 0 && screen->caps.timer_resolution != 2147549669u)
            status = 1115;
        if (status == 0 && screen->caps.min_map_buffer_alignment != 2147549670u)
            status = 1116;
        if (status == 0 && screen->caps.texture_buffer_offset_alignment != 2147549671u)
            status = 1117;
        if (status == 0 && screen->caps.linear_image_pitch_alignment != 2147549672u)
            status = 1118;
        if (status == 0 && screen->caps.linear_image_base_address_alignment != 2147549673u)
            status = 1119;
        if (status == 0 && screen->caps.texture_transfer_modes != 2147549674u)
            status = 1120;
        if (status == 0 && screen->caps.texture_border_color_quirk != 2147549675u)
            status = 1121;
        if (status == 0 && screen->caps.max_texel_buffer_elements != 2147549676u)
            status = 1122;
        if (status == 0 && screen->caps.max_viewports != 2147549677u)
            status = 1123;
        if (status == 0 && screen->caps.max_geometry_output_vertices != 2147549678u)
            status = 1124;
        if (status == 0 && screen->caps.max_geometry_total_output_components != 2147549679u)
            status = 1125;
        if (status == 0 && screen->caps.max_texture_gather_components != 2147549680u)
            status = 1126;
        if (status == 0 && screen->caps.max_vertex_streams != 2147549681u)
            status = 1127;
        if (status == 0 && screen->caps.vendor_id != 2147549682u)
            status = 1128;
        if (status == 0 && screen->caps.device_id != 2147549683u)
            status = 1129;
        if (status == 0 && screen->caps.video_memory != 2147549684u)
            status = 1130;
        if (status == 0 && screen->caps.max_vertex_attrib_stride != 2147549685u)
            status = 1131;
        if (status == 0 && screen->caps.max_shader_patch_varyings != 2147549686u)
            status = 1132;
        if (status == 0 && screen->caps.shader_buffer_offset_alignment != 2147549687u)
            status = 1133;
        if (status == 0 && screen->caps.pci_group != 2147549688u)
            status = 1134;
        if (status == 0 && screen->caps.pci_bus != 2147549689u)
            status = 1135;
        if (status == 0 && screen->caps.pci_device != 2147549690u)
            status = 1136;
        if (status == 0 && screen->caps.pci_function != 2147549691u)
            status = 1137;
        if (status == 0 && screen->caps.max_window_rectangles != 2147549692u)
            status = 1138;
        if (status == 0 && screen->caps.viewport_subpixel_bits != 2147549693u)
            status = 1139;
        if (status == 0 && screen->caps.rasterizer_subpixel_bits != 2147549694u)
            status = 1140;
        if (status == 0 && screen->caps.mixed_color_depth_bits != 2147549695u)
            status = 1141;
        if (status == 0 && screen->caps.fbfetch != 2147549696u)
            status = 1142;
        if (status == 0 && screen->caps.blend_equation_advanced != 2147549697u)
            status = 1143;
        if (status == 0 && screen->caps.sparse_buffer_page_size != 2147549698u)
            status = 1144;
        if (status == 0 && screen->caps.max_combined_shader_output_resources != 2147549699u)
            status = 1145;
        if (status == 0 && screen->caps.framebuffer_msaa_constraints != 2147549700u)
            status = 1146;
        if (status == 0 && screen->caps.context_priority_mask != 2147549701u)
            status = 1147;
        if (status == 0 && screen->caps.constbuf0_flags != 2147549702u)
            status = 1148;
        if (status == 0 && screen->caps.max_conservative_raster_subpixel_precision_bias != 2147549703u)
            status = 1149;
        if (status == 0 && screen->caps.max_gs_invocations != 2147549704u)
            status = 1150;
        if (status == 0 && screen->caps.max_shader_buffer_size != 2147549705u)
            status = 1151;
        if (status == 0 && screen->caps.max_combined_shader_buffers != 2147549706u)
            status = 1152;
        if (status == 0 && screen->caps.max_combined_image_uniforms != 2147549707u)
            status = 1153;
        if (status == 0 && screen->caps.max_combined_hw_atomic_counters != 2147549708u)
            status = 1154;
        if (status == 0 && screen->caps.max_combined_hw_atomic_counter_buffers != 2147549709u)
            status = 1155;
        if (status == 0 && screen->caps.max_texture_upload_memory_budget != 2147549710u)
            status = 1156;
        if (status == 0 && screen->caps.max_vertex_element_src_offset != 2147549711u)
            status = 1157;
        if (status == 0 && screen->caps.max_varyings != 2147549712u)
            status = 1158;
        if (status == 0 && screen->caps.ignored_output_varyings[0] != 9223372041149743633ull)
            status = 1159;
        if (status == 0 && screen->caps.ignored_output_varyings[1] != 9223372041149743634ull)
            status = 1160;
        if (status == 0 && screen->caps.ignored_output_varyings[2] != 9223372041149743635ull)
            status = 1161;
        if (status == 0 && screen->caps.ignored_output_varyings[3] != 9223372041149743636ull)
            status = 1162;
        if (status == 0 && screen->caps.ignored_output_varyings[4] != 9223372041149743637ull)
            status = 1163;
        if (status == 0 && screen->caps.ignored_output_varyings[5] != 9223372041149743638ull)
            status = 1164;
        if (status == 0 && screen->caps.ignored_output_varyings[6] != 9223372041149743639ull)
            status = 1165;
        if (status == 0 && screen->caps.ignored_output_varyings[7] != 9223372041149743640ull)
            status = 1166;
        if (status == 0 && screen->caps.dmabuf != 2147549721u)
            status = 1167;
        if (status == 0 && screen->caps.clip_planes != 2147549722u)
            status = 1168;
        if (status == 0 && screen->caps.max_vertex_buffers != 2147549723u)
            status = 1169;
        if (status == 0 && screen->caps.gl_begin_end_buffer_size != 2147549724u)
            status = 1170;
        if (status == 0 && screen->caps.glsl_zero_init != 2147549725u)
            status = 1171;
        if (status == 0 && screen->caps.max_texture_mb != 2147549726u)
            status = 1172;
        if (status == 0 && screen->caps.supported_prim_modes != 2147549727u)
            status = 1173;
        if (status == 0 && screen->caps.supported_prim_modes_with_restart != 2147549728u)
            status = 1174;
        if (status == 0 && screen->caps.max_sparse_texture_size != 2147549729u)
            status = 1175;
        if (status == 0 && screen->caps.max_sparse_3d_texture_size != 2147549730u)
            status = 1176;
        if (status == 0 && screen->caps.max_sparse_array_texture_layers != 2147549731u)
            status = 1177;
        if (status == 0 && screen->caps.max_constant_buffer_size != 2147549732u)
            status = 1178;
        if (status == 0 && screen->caps.query_timestamp_bits != 2147549733u)
            status = 1179;
        if (status == 0 && screen->caps.shader_subgroup_size != 2147549734u)
            status = 1180;
        if (status == 0 && screen->caps.shader_subgroup_supported_stages != 2147549735u)
            status = 1181;
        if (status == 0 && screen->caps.shader_subgroup_supported_features != 2147549736u)
            status = 1182;
        if (status == 0 && screen->caps.shader_pixel_local_storage_size != 2147549737u)
            status = 1183;
        if (status == 0 && screen->caps.shader_pixel_local_storage_fast_size != 2147549738u)
            status = 1184;
        if (status == 0 && screen->caps.multiview != 2147549739u)
            status = 1185;
        if (status == 0 && screen->caps.max_label_length != 2147549740u)
            status = 1186;
        if (status == 0 && screen->caps.max_timeline_semaphore_difference != 9223372041149743661ull)
            status = 1187;
        if (status == 0 && screen->caps.map_client_pointer != 2147549742u)
            status = 1188;
        if (status == 0 && screen->caps.min_vma != 9223372041149743663ull)
            status = 1189;
        if (status == 0 && screen->caps.max_vma != 9223372041149743664ull)
            status = 1190;
        if (status == 0 && screen->caps.hw_clear_buffer_sizes != 33585u)
            status = 1191;
        if (status == 0 && screen->caps.device_type != 2147549746u)
            status = 1192;
        if (status == 0 && screen->caps.vertex_input_alignment != 2147549747u)
            status = 1193;
        if (status == 0 && screen->caps.endianness != 2147549748u)
            status = 1194;
        if (status == 0 && screen->caps.point_size_fixed != 2147549749u)
            status = 1195;
        if (status == 0 && screen->caps.min_line_width != 1566.25f)
            status = 1196;
        if (status == 0 && screen->caps.min_line_width_aa != 1567.25f)
            status = 1197;
        if (status == 0 && screen->caps.max_line_width != 1568.25f)
            status = 1198;
        if (status == 0 && screen->caps.max_line_width_aa != 1569.25f)
            status = 1199;
        if (status == 0 && screen->caps.line_width_granularity != 1570.25f)
            status = 1200;
        if (status == 0 && screen->caps.min_point_size != 1571.25f)
            status = 1201;
        if (status == 0 && screen->caps.min_point_size_aa != 1572.25f)
            status = 1202;
        if (status == 0 && screen->caps.max_point_size != 1573.25f)
            status = 1203;
        if (status == 0 && screen->caps.max_point_size_aa != 1574.25f)
            status = 1204;
        if (status == 0 && screen->caps.point_size_granularity != 1575.25f)
            status = 1205;
        if (status == 0 && screen->caps.max_texture_anisotropy != 1576.25f)
            status = 1206;
        if (status == 0 && screen->caps.max_texture_lod_bias != 1577.25f)
            status = 1207;
        if (status == 0 && screen->caps.min_conservative_raster_dilate != 1578.25f)
            status = 1208;
        if (status == 0 && screen->caps.max_conservative_raster_dilate != 1579.25f)
            status = 1209;
        if (status == 0 && screen->caps.conservative_raster_dilate_granularity != 1580.25f)
            status = 1210;
        if (status == 0 && screen->caps.mesh.max_task_work_group_total_count != 2147549765u)
            status = 1211;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_total_count != 2147549766u)
            status = 1212;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_invocations != 2147549767u)
            status = 1213;
        if (status == 0 && screen->caps.mesh.max_task_work_group_invocations != 2147549768u)
            status = 1214;
        if (status == 0 && screen->caps.mesh.max_task_payload_size != 2147549769u)
            status = 1215;
        if (status == 0 && screen->caps.mesh.max_task_shared_memory_size != 2147549770u)
            status = 1216;
        if (status == 0 && screen->caps.mesh.max_mesh_shared_memory_size != 2147549771u)
            status = 1217;
        if (status == 0 && screen->caps.mesh.max_task_payload_and_shared_memory_size != 2147549772u)
            status = 1218;
        if (status == 0 && screen->caps.mesh.max_mesh_payload_and_shared_memory_size != 2147549773u)
            status = 1219;
        if (status == 0 && screen->caps.mesh.max_mesh_output_memory_size != 2147549774u)
            status = 1220;
        if (status == 0 && screen->caps.mesh.max_mesh_payload_and_output_memory_size != 2147549775u)
            status = 1221;
        if (status == 0 && screen->caps.mesh.max_mesh_output_vertices != 2147549776u)
            status = 1222;
        if (status == 0 && screen->caps.mesh.max_mesh_output_primitives != 2147549777u)
            status = 1223;
        if (status == 0 && screen->caps.mesh.max_mesh_output_components != 2147549778u)
            status = 1224;
        if (status == 0 && screen->caps.mesh.max_mesh_output_layers != 2147549779u)
            status = 1225;
        if (status == 0 && screen->caps.mesh.max_mesh_multiview_view_count != 2147549780u)
            status = 1226;
        if (status == 0 && screen->caps.mesh.mesh_output_per_vertex_granularity != 2147549781u)
            status = 1227;
        if (status == 0 && screen->caps.mesh.mesh_output_per_primitive_granularity != 2147549782u)
            status = 1228;
        if (status == 0 && screen->caps.mesh.max_preferred_task_work_group_invocations != 2147549783u)
            status = 1229;
        if (status == 0 && screen->caps.mesh.max_preferred_mesh_work_group_invocations != 2147549784u)
            status = 1230;
        if (status == 0 && screen->caps.mesh.mesh_prefers_local_invocation_vertex_output != 0)
            status = 1231;
        if (status == 0 && screen->caps.mesh.mesh_prefers_local_invocation_primitive_output != 1)
            status = 1232;
        if (status == 0 && screen->caps.mesh.mesh_prefers_compact_vertex_output != 1)
            status = 1233;
        if (status == 0 && screen->caps.mesh.mesh_prefers_compact_primitive_output != 0)
            status = 1234;
        if (status == 0 && screen->caps.mesh.max_task_work_group_count[0] != 2147549789u)
            status = 1235;
        if (status == 0 && screen->caps.mesh.max_task_work_group_count[1] != 2147549790u)
            status = 1236;
        if (status == 0 && screen->caps.mesh.max_task_work_group_count[2] != 2147549791u)
            status = 1237;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_count[0] != 2147549792u)
            status = 1238;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_count[1] != 2147549793u)
            status = 1239;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_count[2] != 2147549794u)
            status = 1240;
        if (status == 0 && screen->caps.mesh.max_task_work_group_size[0] != 2147549795u)
            status = 1241;
        if (status == 0 && screen->caps.mesh.max_task_work_group_size[1] != 2147549796u)
            status = 1242;
        if (status == 0 && screen->caps.mesh.max_task_work_group_size[2] != 2147549797u)
            status = 1243;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_size[0] != 2147549798u)
            status = 1244;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_size[1] != 2147549799u)
            status = 1245;
        if (status == 0 && screen->caps.mesh.max_mesh_work_group_size[2] != 2147549800u)
            status = 1246;
        if (status == 0 && screen->caps.mesh.pipeline_statistic_queries != 0)
            status = 1247;
        if (status == 0 && screen->compute_caps.address_bits != 2147549802u)
            status = 1248;
        if (status == 0 && screen->compute_caps.grid_dimension != 2147549803u)
            status = 1249;
        if (status == 0 && screen->compute_caps.max_grid_size[0] != 2147549804u)
            status = 1250;
        if (status == 0 && screen->compute_caps.max_grid_size[1] != 2147549805u)
            status = 1251;
        if (status == 0 && screen->compute_caps.max_grid_size[2] != 2147549806u)
            status = 1252;
        if (status == 0 && screen->compute_caps.max_block_size[0] != 2147549807u)
            status = 1253;
        if (status == 0 && screen->compute_caps.max_block_size[1] != 2147549808u)
            status = 1254;
        if (status == 0 && screen->compute_caps.max_block_size[2] != 2147549809u)
            status = 1255;
        if (status == 0 && screen->compute_caps.max_threads_per_block != 2147549810u)
            status = 1256;
        if (status == 0 && screen->compute_caps.max_local_size != 2147549811u)
            status = 1257;
        if (status == 0 && screen->compute_caps.max_clock_frequency != 2147549812u)
            status = 1258;
        if (status == 0 && screen->compute_caps.max_compute_units != 2147549813u)
            status = 1259;
        if (status == 0 && screen->compute_caps.max_subgroups != 2147549814u)
            status = 1260;
        if (status == 0 && screen->compute_caps.subgroup_sizes != 2147549815u)
            status = 1261;
        if (status == 0 && screen->compute_caps.max_variable_threads_per_block != 2147549816u)
            status = 1262;
        if (status == 0 && screen->compute_caps.max_mem_alloc_size != 9223372041149743737ull)
            status = 1263;
        if (status == 0 && screen->compute_caps.max_global_size != 9223372041149743738ull)
            status = 1264;
    }
    screen->destroy(screen);
    return status;
}

/* Two screens served at once: the second destroyed, the first still serves a context (each screen's key is its own).
 * 0 when it does; both screens are destroyed. */
int wc_caller_two_screens(uintptr_t first, uintptr_t second)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    two->destroy(two);
    struct pipe_context *ctx = one->context_create(one, NULL, 0);
    if (!ctx) {
        one->destroy(one);
        return 1;
    }
    ctx->destroy(ctx);
    one->destroy(one);
    return 0;
}

/* The plain data beside a program with every field the trait carries set to a value of its own (written by the
 * generator, which states in tests/served.rs the structure the implementation must receive); the program is the
 * caller's to set. */
static void filled_shader_state(struct pipe_shader_state *state)
{
    memset(state, 0, sizeof *state);
    state->stream_output.num_outputs = 128;
    state->stream_output.stride[0] = 40026u;
    state->stream_output.stride[1] = 40027u;
    state->stream_output.stride[2] = 40028u;
    state->stream_output.stride[3] = 40029u;
    state->stream_output.output[0].register_index = 14;
    state->stream_output.output[0].start_component = 3;
    state->stream_output.output[0].num_components = 2;
    state->stream_output.output[0].output_buffer = 3;
    state->stream_output.output[0].dst_offset = 7266;
    state->stream_output.output[0].stream = 1;
    state->stream_output.output[1].register_index = 20;
    state->stream_output.output[1].start_component = 3;
    state->stream_output.output[1].num_components = 1;
    state->stream_output.output[1].output_buffer = 2;
    state->stream_output.output[1].dst_offset = 7272;
    state->stream_output.output[1].stream = 1;
    state->stream_output.output[2].register_index = 26;
    state->stream_output.output[2].start_component = 3;
    state->stream_output.output[2].num_components = 7;
    state->stream_output.output[2].output_buffer = 1;
    state->stream_output.output[2].dst_offset = 7278;
    state->stream_output.output[2].stream = 1;
    state->stream_output.output[3].register_index = 32;
    state->stream_output.output[3].start_component = 3;
    state->stream_output.output[3].num_components = 6;
    state->stream_output.output[3].output_buffer = 7;
    state->stream_output.output[3].dst_offset = 7284;
    state->stream_output.output[3].stream = 1;
    state->stream_output.output[4].register_index = 38;
    state->stream_output.output[4].start_component = 3;
    state->stream_output.output[4].num_components = 5;
    state->stream_output.output[4].output_buffer = 6;
    state->stream_output.output[4].dst_offset = 7290;
    state->stream_output.output[4].stream = 1;
    state->stream_output.output[5].register_index = 44;
    state->stream_output.output[5].start_component = 3;
    state->stream_output.output[5].num_components = 4;
    state->stream_output.output[5].output_buffer = 5;
    state->stream_output.output[5].dst_offset = 7296;
    state->stream_output.output[5].stream = 1;
    state->stream_output.output[6].register_index = 50;
    state->stream_output.output[6].start_component = 3;
    state->stream_output.output[6].num_components = 3;
    state->stream_output.output[6].output_buffer = 4;
    state->stream_output.output[6].dst_offset = 7302;
    state->stream_output.output[6].stream = 1;
    state->stream_output.output[7].register_index = 56;
    state->stream_output.output[7].start_component = 3;
    state->stream_output.output[7].num_components = 2;
    state->stream_output.output[7].output_buffer = 3;
    state->stream_output.output[7].dst_offset = 7308;
    state->stream_output.output[7].stream = 1;
    state->stream_output.output[8].register_index = 62;
    state->stream_output.output[8].start_component = 3;
    state->stream_output.output[8].num_components = 1;
    state->stream_output.output[8].output_buffer = 2;
    state->stream_output.output[8].dst_offset = 7314;
    state->stream_output.output[8].stream = 1;
    state->stream_output.output[9].register_index = 5;
    state->stream_output.output[9].start_component = 3;
    state->stream_output.output[9].num_components = 7;
    state->stream_output.output[9].output_buffer = 1;
    state->stream_output.output[9].dst_offset = 7320;
    state->stream_output.output[9].stream = 1;
    state->stream_output.output[10].register_index = 11;
    state->stream_output.output[10].start_component = 3;
    state->stream_output.output[10].num_components = 6;
    state->stream_output.output[10].output_buffer = 7;
    state->stream_output.output[10].dst_offset = 7326;
    state->stream_output.output[10].stream = 1;
    state->stream_output.output[11].register_index = 17;
    state->stream_output.output[11].start_component = 3;
    state->stream_output.output[11].num_components = 5;
    state->stream_output.output[11].output_buffer = 6;
    state->stream_output.output[11].dst_offset = 7332;
    state->stream_output.output[11].stream = 1;
    state->stream_output.output[12].register_index = 23;
    state->stream_output.output[12].start_component = 3;
    state->stream_output.output[12].num_components = 4;
    state->stream_output.output[12].output_buffer = 5;
    state->stream_output.output[12].dst_offset = 7338;
    state->stream_output.output[12].stream = 1;
    state->stream_output.output[13].register_index = 29;
    state->stream_output.output[13].start_component = 3;
    state->stream_output.output[13].num_components = 3;
    state->stream_output.output[13].output_buffer = 4;
    state->stream_output.output[13].dst_offset = 7344;
    state->stream_output.output[13].stream = 1;
    state->stream_output.output[14].register_index = 35;
    state->stream_output.output[14].start_component = 3;
    state->stream_output.output[14].num_components = 2;
    state->stream_output.output[14].output_buffer = 3;
    state->stream_output.output[14].dst_offset = 7350;
    state->stream_output.output[14].stream = 1;
    state->stream_output.output[15].register_index = 41;
    state->stream_output.output[15].start_component = 3;
    state->stream_output.output[15].num_components = 1;
    state->stream_output.output[15].output_buffer = 2;
    state->stream_output.output[15].dst_offset = 7356;
    state->stream_output.output[15].stream = 1;
    state->stream_output.output[16].register_index = 47;
    state->stream_output.output[16].start_component = 3;
    state->stream_output.output[16].num_components = 7;
    state->stream_output.output[16].output_buffer = 1;
    state->stream_output.output[16].dst_offset = 7362;
    state->stream_output.output[16].stream = 1;
    state->stream_output.output[17].register_index = 53;
    state->stream_output.output[17].start_component = 3;
    state->stream_output.output[17].num_components = 6;
    state->stream_output.output[17].output_buffer = 7;
    state->stream_output.output[17].dst_offset = 7368;
    state->stream_output.output[17].stream = 1;
    state->stream_output.output[18].register_index = 59;
    state->stream_output.output[18].start_component = 3;
    state->stream_output.output[18].num_components = 5;
    state->stream_output.output[18].output_buffer = 6;
    state->stream_output.output[18].dst_offset = 7374;
    state->stream_output.output[18].stream = 1;
    state->stream_output.output[19].register_index = 2;
    state->stream_output.output[19].start_component = 3;
    state->stream_output.output[19].num_components = 4;
    state->stream_output.output[19].output_buffer = 5;
    state->stream_output.output[19].dst_offset = 7380;
    state->stream_output.output[19].stream = 1;
    state->stream_output.output[20].register_index = 8;
    state->stream_output.output[20].start_component = 3;
    state->stream_output.output[20].num_components = 3;
    state->stream_output.output[20].output_buffer = 4;
    state->stream_output.output[20].dst_offset = 7386;
    state->stream_output.output[20].stream = 1;
    state->stream_output.output[21].register_index = 14;
    state->stream_output.output[21].start_component = 3;
    state->stream_output.output[21].num_components = 2;
    state->stream_output.output[21].output_buffer = 3;
    state->stream_output.output[21].dst_offset = 7392;
    state->stream_output.output[21].stream = 1;
    state->stream_output.output[22].register_index = 20;
    state->stream_output.output[22].start_component = 3;
    state->stream_output.output[22].num_components = 1;
    state->stream_output.output[22].output_buffer = 2;
    state->stream_output.output[22].dst_offset = 7398;
    state->stream_output.output[22].stream = 1;
    state->stream_output.output[23].register_index = 26;
    state->stream_output.output[23].start_component = 3;
    state->stream_output.output[23].num_components = 7;
    state->stream_output.output[23].output_buffer = 1;
    state->stream_output.output[23].dst_offset = 7404;
    state->stream_output.output[23].stream = 1;
    state->stream_output.output[24].register_index = 32;
    state->stream_output.output[24].start_component = 3;
    state->stream_output.output[24].num_components = 6;
    state->stream_output.output[24].output_buffer = 7;
    state->stream_output.output[24].dst_offset = 7410;
    state->stream_output.output[24].stream = 1;
    state->stream_output.output[25].register_index = 38;
    state->stream_output.output[25].start_component = 3;
    state->stream_output.output[25].num_components = 5;
    state->stream_output.output[25].output_buffer = 6;
    state->stream_output.output[25].dst_offset = 7416;
    state->stream_output.output[25].stream = 1;
    state->stream_output.output[26].register_index = 44;
    state->stream_output.output[26].start_component = 3;
    state->stream_output.output[26].num_components = 4;
    state->stream_output.output[26].output_buffer = 5;
    state->stream_output.output[26].dst_offset = 7422;
    state->stream_output.output[26].stream = 1;
    state->stream_output.output[27].register_index = 50;
    state->stream_output.output[27].start_component = 3;
    state->stream_output.output[27].num_components = 3;
    state->stream_output.output[27].output_buffer = 4;
    state->stream_output.output[27].dst_offset = 7428;
    state->stream_output.output[27].stream = 1;
    state->stream_output.output[28].register_index = 56;
    state->stream_output.output[28].start_component = 3;
    state->stream_output.output[28].num_components = 2;
    state->stream_output.output[28].output_buffer = 3;
    state->stream_output.output[28].dst_offset = 7434;
    state->stream_output.output[28].stream = 1;
    state->stream_output.output[29].register_index = 62;
    state->stream_output.output[29].start_component = 3;
    state->stream_output.output[29].num_components = 1;
    state->stream_output.output[29].output_buffer = 2;
    state->stream_output.output[29].dst_offset = 7440;
    state->stream_output.output[29].stream = 1;
    state->stream_output.output[30].register_index = 5;
    state->stream_output.output[30].start_component = 3;
    state->stream_output.output[30].num_components = 7;
    state->stream_output.output[30].output_buffer = 1;
    state->stream_output.output[30].dst_offset = 7446;
    state->stream_output.output[30].stream = 1;
    state->stream_output.output[31].register_index = 11;
    state->stream_output.output[31].start_component = 3;
    state->stream_output.output[31].num_components = 6;
    state->stream_output.output[31].output_buffer = 7;
    state->stream_output.output[31].dst_offset = 7452;
    state->stream_output.output[31].stream = 1;
    state->stream_output.output[32].register_index = 17;
    state->stream_output.output[32].start_component = 3;
    state->stream_output.output[32].num_components = 5;
    state->stream_output.output[32].output_buffer = 6;
    state->stream_output.output[32].dst_offset = 7458;
    state->stream_output.output[32].stream = 1;
    state->stream_output.output[33].register_index = 23;
    state->stream_output.output[33].start_component = 3;
    state->stream_output.output[33].num_components = 4;
    state->stream_output.output[33].output_buffer = 5;
    state->stream_output.output[33].dst_offset = 7464;
    state->stream_output.output[33].stream = 1;
    state->stream_output.output[34].register_index = 29;
    state->stream_output.output[34].start_component = 3;
    state->stream_output.output[34].num_components = 3;
    state->stream_output.output[34].output_buffer = 4;
    state->stream_output.output[34].dst_offset = 7470;
    state->stream_output.output[34].stream = 1;
    state->stream_output.output[35].register_index = 35;
    state->stream_output.output[35].start_component = 3;
    state->stream_output.output[35].num_components = 2;
    state->stream_output.output[35].output_buffer = 3;
    state->stream_output.output[35].dst_offset = 7476;
    state->stream_output.output[35].stream = 1;
    state->stream_output.output[36].register_index = 41;
    state->stream_output.output[36].start_component = 3;
    state->stream_output.output[36].num_components = 1;
    state->stream_output.output[36].output_buffer = 2;
    state->stream_output.output[36].dst_offset = 7482;
    state->stream_output.output[36].stream = 1;
    state->stream_output.output[37].register_index = 47;
    state->stream_output.output[37].start_component = 3;
    state->stream_output.output[37].num_components = 7;
    state->stream_output.output[37].output_buffer = 1;
    state->stream_output.output[37].dst_offset = 7488;
    state->stream_output.output[37].stream = 1;
    state->stream_output.output[38].register_index = 53;
    state->stream_output.output[38].start_component = 3;
    state->stream_output.output[38].num_components = 6;
    state->stream_output.output[38].output_buffer = 7;
    state->stream_output.output[38].dst_offset = 7494;
    state->stream_output.output[38].stream = 1;
    state->stream_output.output[39].register_index = 59;
    state->stream_output.output[39].start_component = 3;
    state->stream_output.output[39].num_components = 5;
    state->stream_output.output[39].output_buffer = 6;
    state->stream_output.output[39].dst_offset = 7500;
    state->stream_output.output[39].stream = 1;
    state->stream_output.output[40].register_index = 2;
    state->stream_output.output[40].start_component = 3;
    state->stream_output.output[40].num_components = 4;
    state->stream_output.output[40].output_buffer = 5;
    state->stream_output.output[40].dst_offset = 7506;
    state->stream_output.output[40].stream = 1;
    state->stream_output.output[41].register_index = 8;
    state->stream_output.output[41].start_component = 3;
    state->stream_output.output[41].num_components = 3;
    state->stream_output.output[41].output_buffer = 4;
    state->stream_output.output[41].dst_offset = 7512;
    state->stream_output.output[41].stream = 1;
    state->stream_output.output[42].register_index = 14;
    state->stream_output.output[42].start_component = 3;
    state->stream_output.output[42].num_components = 2;
    state->stream_output.output[42].output_buffer = 3;
    state->stream_output.output[42].dst_offset = 7518;
    state->stream_output.output[42].stream = 1;
    state->stream_output.output[43].register_index = 20;
    state->stream_output.output[43].start_component = 3;
    state->stream_output.output[43].num_components = 1;
    state->stream_output.output[43].output_buffer = 2;
    state->stream_output.output[43].dst_offset = 7524;
    state->stream_output.output[43].stream = 1;
    state->stream_output.output[44].register_index = 26;
    state->stream_output.output[44].start_component = 3;
    state->stream_output.output[44].num_components = 7;
    state->stream_output.output[44].output_buffer = 1;
    state->stream_output.output[44].dst_offset = 7530;
    state->stream_output.output[44].stream = 1;
    state->stream_output.output[45].register_index = 32;
    state->stream_output.output[45].start_component = 3;
    state->stream_output.output[45].num_components = 6;
    state->stream_output.output[45].output_buffer = 7;
    state->stream_output.output[45].dst_offset = 7536;
    state->stream_output.output[45].stream = 1;
    state->stream_output.output[46].register_index = 38;
    state->stream_output.output[46].start_component = 3;
    state->stream_output.output[46].num_components = 5;
    state->stream_output.output[46].output_buffer = 6;
    state->stream_output.output[46].dst_offset = 7542;
    state->stream_output.output[46].stream = 1;
    state->stream_output.output[47].register_index = 44;
    state->stream_output.output[47].start_component = 3;
    state->stream_output.output[47].num_components = 4;
    state->stream_output.output[47].output_buffer = 5;
    state->stream_output.output[47].dst_offset = 7548;
    state->stream_output.output[47].stream = 1;
    state->stream_output.output[48].register_index = 50;
    state->stream_output.output[48].start_component = 3;
    state->stream_output.output[48].num_components = 3;
    state->stream_output.output[48].output_buffer = 4;
    state->stream_output.output[48].dst_offset = 7554;
    state->stream_output.output[48].stream = 1;
    state->stream_output.output[49].register_index = 56;
    state->stream_output.output[49].start_component = 3;
    state->stream_output.output[49].num_components = 2;
    state->stream_output.output[49].output_buffer = 3;
    state->stream_output.output[49].dst_offset = 7560;
    state->stream_output.output[49].stream = 1;
    state->stream_output.output[50].register_index = 62;
    state->stream_output.output[50].start_component = 3;
    state->stream_output.output[50].num_components = 1;
    state->stream_output.output[50].output_buffer = 2;
    state->stream_output.output[50].dst_offset = 7566;
    state->stream_output.output[50].stream = 1;
    state->stream_output.output[51].register_index = 5;
    state->stream_output.output[51].start_component = 3;
    state->stream_output.output[51].num_components = 7;
    state->stream_output.output[51].output_buffer = 1;
    state->stream_output.output[51].dst_offset = 7572;
    state->stream_output.output[51].stream = 1;
    state->stream_output.output[52].register_index = 11;
    state->stream_output.output[52].start_component = 3;
    state->stream_output.output[52].num_components = 6;
    state->stream_output.output[52].output_buffer = 7;
    state->stream_output.output[52].dst_offset = 7578;
    state->stream_output.output[52].stream = 1;
    state->stream_output.output[53].register_index = 17;
    state->stream_output.output[53].start_component = 3;
    state->stream_output.output[53].num_components = 5;
    state->stream_output.output[53].output_buffer = 6;
    state->stream_output.output[53].dst_offset = 7584;
    state->stream_output.output[53].stream = 1;
    state->stream_output.output[54].register_index = 23;
    state->stream_output.output[54].start_component = 3;
    state->stream_output.output[54].num_components = 4;
    state->stream_output.output[54].output_buffer = 5;
    state->stream_output.output[54].dst_offset = 7590;
    state->stream_output.output[54].stream = 1;
    state->stream_output.output[55].register_index = 29;
    state->stream_output.output[55].start_component = 3;
    state->stream_output.output[55].num_components = 3;
    state->stream_output.output[55].output_buffer = 4;
    state->stream_output.output[55].dst_offset = 7596;
    state->stream_output.output[55].stream = 1;
    state->stream_output.output[56].register_index = 35;
    state->stream_output.output[56].start_component = 3;
    state->stream_output.output[56].num_components = 2;
    state->stream_output.output[56].output_buffer = 3;
    state->stream_output.output[56].dst_offset = 7602;
    state->stream_output.output[56].stream = 1;
    state->stream_output.output[57].register_index = 41;
    state->stream_output.output[57].start_component = 3;
    state->stream_output.output[57].num_components = 1;
    state->stream_output.output[57].output_buffer = 2;
    state->stream_output.output[57].dst_offset = 7608;
    state->stream_output.output[57].stream = 1;
    state->stream_output.output[58].register_index = 47;
    state->stream_output.output[58].start_component = 3;
    state->stream_output.output[58].num_components = 7;
    state->stream_output.output[58].output_buffer = 1;
    state->stream_output.output[58].dst_offset = 7614;
    state->stream_output.output[58].stream = 1;
    state->stream_output.output[59].register_index = 53;
    state->stream_output.output[59].start_component = 3;
    state->stream_output.output[59].num_components = 6;
    state->stream_output.output[59].output_buffer = 7;
    state->stream_output.output[59].dst_offset = 7620;
    state->stream_output.output[59].stream = 1;
    state->stream_output.output[60].register_index = 59;
    state->stream_output.output[60].start_component = 3;
    state->stream_output.output[60].num_components = 5;
    state->stream_output.output[60].output_buffer = 6;
    state->stream_output.output[60].dst_offset = 7626;
    state->stream_output.output[60].stream = 1;
    state->stream_output.output[61].register_index = 2;
    state->stream_output.output[61].start_component = 3;
    state->stream_output.output[61].num_components = 4;
    state->stream_output.output[61].output_buffer = 5;
    state->stream_output.output[61].dst_offset = 7632;
    state->stream_output.output[61].stream = 1;
    state->stream_output.output[62].register_index = 8;
    state->stream_output.output[62].start_component = 3;
    state->stream_output.output[62].num_components = 3;
    state->stream_output.output[62].output_buffer = 4;
    state->stream_output.output[62].dst_offset = 7638;
    state->stream_output.output[62].stream = 1;
    state->stream_output.output[63].register_index = 14;
    state->stream_output.output[63].start_component = 3;
    state->stream_output.output[63].num_components = 2;
    state->stream_output.output[63].output_buffer = 3;
    state->stream_output.output[63].dst_offset = 7644;
    state->stream_output.output[63].stream = 1;
    state->stream_output.output[64].register_index = 20;
    state->stream_output.output[64].start_component = 3;
    state->stream_output.output[64].num_components = 1;
    state->stream_output.output[64].output_buffer = 2;
    state->stream_output.output[64].dst_offset = 7650;
    state->stream_output.output[64].stream = 1;
    state->stream_output.output[65].register_index = 26;
    state->stream_output.output[65].start_component = 3;
    state->stream_output.output[65].num_components = 7;
    state->stream_output.output[65].output_buffer = 1;
    state->stream_output.output[65].dst_offset = 7656;
    state->stream_output.output[65].stream = 1;
    state->stream_output.output[66].register_index = 32;
    state->stream_output.output[66].start_component = 3;
    state->stream_output.output[66].num_components = 6;
    state->stream_output.output[66].output_buffer = 7;
    state->stream_output.output[66].dst_offset = 7662;
    state->stream_output.output[66].stream = 1;
    state->stream_output.output[67].register_index = 38;
    state->stream_output.output[67].start_component = 3;
    state->stream_output.output[67].num_components = 5;
    state->stream_output.output[67].output_buffer = 6;
    state->stream_output.output[67].dst_offset = 7668;
    state->stream_output.output[67].stream = 1;
    state->stream_output.output[68].register_index = 44;
    state->stream_output.output[68].start_component = 3;
    state->stream_output.output[68].num_components = 4;
    state->stream_output.output[68].output_buffer = 5;
    state->stream_output.output[68].dst_offset = 7674;
    state->stream_output.output[68].stream = 1;
    state->stream_output.output[69].register_index = 50;
    state->stream_output.output[69].start_component = 3;
    state->stream_output.output[69].num_components = 3;
    state->stream_output.output[69].output_buffer = 4;
    state->stream_output.output[69].dst_offset = 7680;
    state->stream_output.output[69].stream = 1;
    state->stream_output.output[70].register_index = 56;
    state->stream_output.output[70].start_component = 3;
    state->stream_output.output[70].num_components = 2;
    state->stream_output.output[70].output_buffer = 3;
    state->stream_output.output[70].dst_offset = 7686;
    state->stream_output.output[70].stream = 1;
    state->stream_output.output[71].register_index = 62;
    state->stream_output.output[71].start_component = 3;
    state->stream_output.output[71].num_components = 1;
    state->stream_output.output[71].output_buffer = 2;
    state->stream_output.output[71].dst_offset = 7692;
    state->stream_output.output[71].stream = 1;
    state->stream_output.output[72].register_index = 5;
    state->stream_output.output[72].start_component = 3;
    state->stream_output.output[72].num_components = 7;
    state->stream_output.output[72].output_buffer = 1;
    state->stream_output.output[72].dst_offset = 7698;
    state->stream_output.output[72].stream = 1;
    state->stream_output.output[73].register_index = 11;
    state->stream_output.output[73].start_component = 3;
    state->stream_output.output[73].num_components = 6;
    state->stream_output.output[73].output_buffer = 7;
    state->stream_output.output[73].dst_offset = 7704;
    state->stream_output.output[73].stream = 1;
    state->stream_output.output[74].register_index = 17;
    state->stream_output.output[74].start_component = 3;
    state->stream_output.output[74].num_components = 5;
    state->stream_output.output[74].output_buffer = 6;
    state->stream_output.output[74].dst_offset = 7710;
    state->stream_output.output[74].stream = 1;
    state->stream_output.output[75].register_index = 23;
    state->stream_output.output[75].start_component = 3;
    state->stream_output.output[75].num_components = 4;
    state->stream_output.output[75].output_buffer = 5;
    state->stream_output.output[75].dst_offset = 7716;
    state->stream_output.output[75].stream = 1;
    state->stream_output.output[76].register_index = 29;
    state->stream_output.output[76].start_component = 3;
    state->stream_output.output[76].num_components = 3;
    state->stream_output.output[76].output_buffer = 4;
    state->stream_output.output[76].dst_offset = 7722;
    state->stream_output.output[76].stream = 1;
    state->stream_output.output[77].register_index = 35;
    state->stream_output.output[77].start_component = 3;
    state->stream_output.output[77].num_components = 2;
    state->stream_output.output[77].output_buffer = 3;
    state->stream_output.output[77].dst_offset = 7728;
    state->stream_output.output[77].stream = 1;
    state->stream_output.output[78].register_index = 41;
    state->stream_output.output[78].start_component = 3;
    state->stream_output.output[78].num_components = 1;
    state->stream_output.output[78].output_buffer = 2;
    state->stream_output.output[78].dst_offset = 7734;
    state->stream_output.output[78].stream = 1;
    state->stream_output.output[79].register_index = 47;
    state->stream_output.output[79].start_component = 3;
    state->stream_output.output[79].num_components = 7;
    state->stream_output.output[79].output_buffer = 1;
    state->stream_output.output[79].dst_offset = 7740;
    state->stream_output.output[79].stream = 1;
    state->stream_output.output[80].register_index = 53;
    state->stream_output.output[80].start_component = 3;
    state->stream_output.output[80].num_components = 6;
    state->stream_output.output[80].output_buffer = 7;
    state->stream_output.output[80].dst_offset = 7746;
    state->stream_output.output[80].stream = 1;
    state->stream_output.output[81].register_index = 59;
    state->stream_output.output[81].start_component = 3;
    state->stream_output.output[81].num_components = 5;
    state->stream_output.output[81].output_buffer = 6;
    state->stream_output.output[81].dst_offset = 7752;
    state->stream_output.output[81].stream = 1;
    state->stream_output.output[82].register_index = 2;
    state->stream_output.output[82].start_component = 3;
    state->stream_output.output[82].num_components = 4;
    state->stream_output.output[82].output_buffer = 5;
    state->stream_output.output[82].dst_offset = 7758;
    state->stream_output.output[82].stream = 1;
    state->stream_output.output[83].register_index = 8;
    state->stream_output.output[83].start_component = 3;
    state->stream_output.output[83].num_components = 3;
    state->stream_output.output[83].output_buffer = 4;
    state->stream_output.output[83].dst_offset = 7764;
    state->stream_output.output[83].stream = 1;
    state->stream_output.output[84].register_index = 14;
    state->stream_output.output[84].start_component = 3;
    state->stream_output.output[84].num_components = 2;
    state->stream_output.output[84].output_buffer = 3;
    state->stream_output.output[84].dst_offset = 7770;
    state->stream_output.output[84].stream = 1;
    state->stream_output.output[85].register_index = 20;
    state->stream_output.output[85].start_component = 3;
    state->stream_output.output[85].num_components = 1;
    state->stream_output.output[85].output_buffer = 2;
    state->stream_output.output[85].dst_offset = 7776;
    state->stream_output.output[85].stream = 1;
    state->stream_output.output[86].register_index = 26;
    state->stream_output.output[86].start_component = 3;
    state->stream_output.output[86].num_components = 7;
    state->stream_output.output[86].output_buffer = 1;
    state->stream_output.output[86].dst_offset = 7782;
    state->stream_output.output[86].stream = 1;
    state->stream_output.output[87].register_index = 32;
    state->stream_output.output[87].start_component = 3;
    state->stream_output.output[87].num_components = 6;
    state->stream_output.output[87].output_buffer = 7;
    state->stream_output.output[87].dst_offset = 7788;
    state->stream_output.output[87].stream = 1;
    state->stream_output.output[88].register_index = 38;
    state->stream_output.output[88].start_component = 3;
    state->stream_output.output[88].num_components = 5;
    state->stream_output.output[88].output_buffer = 6;
    state->stream_output.output[88].dst_offset = 7794;
    state->stream_output.output[88].stream = 1;
    state->stream_output.output[89].register_index = 44;
    state->stream_output.output[89].start_component = 3;
    state->stream_output.output[89].num_components = 4;
    state->stream_output.output[89].output_buffer = 5;
    state->stream_output.output[89].dst_offset = 7800;
    state->stream_output.output[89].stream = 1;
    state->stream_output.output[90].register_index = 50;
    state->stream_output.output[90].start_component = 3;
    state->stream_output.output[90].num_components = 3;
    state->stream_output.output[90].output_buffer = 4;
    state->stream_output.output[90].dst_offset = 7806;
    state->stream_output.output[90].stream = 1;
    state->stream_output.output[91].register_index = 56;
    state->stream_output.output[91].start_component = 3;
    state->stream_output.output[91].num_components = 2;
    state->stream_output.output[91].output_buffer = 3;
    state->stream_output.output[91].dst_offset = 7812;
    state->stream_output.output[91].stream = 1;
    state->stream_output.output[92].register_index = 62;
    state->stream_output.output[92].start_component = 3;
    state->stream_output.output[92].num_components = 1;
    state->stream_output.output[92].output_buffer = 2;
    state->stream_output.output[92].dst_offset = 7818;
    state->stream_output.output[92].stream = 1;
    state->stream_output.output[93].register_index = 5;
    state->stream_output.output[93].start_component = 3;
    state->stream_output.output[93].num_components = 7;
    state->stream_output.output[93].output_buffer = 1;
    state->stream_output.output[93].dst_offset = 7824;
    state->stream_output.output[93].stream = 1;
    state->stream_output.output[94].register_index = 11;
    state->stream_output.output[94].start_component = 3;
    state->stream_output.output[94].num_components = 6;
    state->stream_output.output[94].output_buffer = 7;
    state->stream_output.output[94].dst_offset = 7830;
    state->stream_output.output[94].stream = 1;
    state->stream_output.output[95].register_index = 17;
    state->stream_output.output[95].start_component = 3;
    state->stream_output.output[95].num_components = 5;
    state->stream_output.output[95].output_buffer = 6;
    state->stream_output.output[95].dst_offset = 7836;
    state->stream_output.output[95].stream = 1;
    state->stream_output.output[96].register_index = 23;
    state->stream_output.output[96].start_component = 3;
    state->stream_output.output[96].num_components = 4;
    state->stream_output.output[96].output_buffer = 5;
    state->stream_output.output[96].dst_offset = 7842;
    state->stream_output.output[96].stream = 1;
    state->stream_output.output[97].register_index = 29;
    state->stream_output.output[97].start_component = 3;
    state->stream_output.output[97].num_components = 3;
    state->stream_output.output[97].output_buffer = 4;
    state->stream_output.output[97].dst_offset = 7848;
    state->stream_output.output[97].stream = 1;
    state->stream_output.output[98].register_index = 35;
    state->stream_output.output[98].start_component = 3;
    state->stream_output.output[98].num_components = 2;
    state->stream_output.output[98].output_buffer = 3;
    state->stream_output.output[98].dst_offset = 7854;
    state->stream_output.output[98].stream = 1;
    state->stream_output.output[99].register_index = 41;
    state->stream_output.output[99].start_component = 3;
    state->stream_output.output[99].num_components = 1;
    state->stream_output.output[99].output_buffer = 2;
    state->stream_output.output[99].dst_offset = 7860;
    state->stream_output.output[99].stream = 1;
    state->stream_output.output[100].register_index = 47;
    state->stream_output.output[100].start_component = 3;
    state->stream_output.output[100].num_components = 7;
    state->stream_output.output[100].output_buffer = 1;
    state->stream_output.output[100].dst_offset = 7866;
    state->stream_output.output[100].stream = 1;
    state->stream_output.output[101].register_index = 53;
    state->stream_output.output[101].start_component = 3;
    state->stream_output.output[101].num_components = 6;
    state->stream_output.output[101].output_buffer = 7;
    state->stream_output.output[101].dst_offset = 7872;
    state->stream_output.output[101].stream = 1;
    state->stream_output.output[102].register_index = 59;
    state->stream_output.output[102].start_component = 3;
    state->stream_output.output[102].num_components = 5;
    state->stream_output.output[102].output_buffer = 6;
    state->stream_output.output[102].dst_offset = 7878;
    state->stream_output.output[102].stream = 1;
    state->stream_output.output[103].register_index = 2;
    state->stream_output.output[103].start_component = 3;
    state->stream_output.output[103].num_components = 4;
    state->stream_output.output[103].output_buffer = 5;
    state->stream_output.output[103].dst_offset = 7884;
    state->stream_output.output[103].stream = 1;
    state->stream_output.output[104].register_index = 8;
    state->stream_output.output[104].start_component = 3;
    state->stream_output.output[104].num_components = 3;
    state->stream_output.output[104].output_buffer = 4;
    state->stream_output.output[104].dst_offset = 7890;
    state->stream_output.output[104].stream = 1;
    state->stream_output.output[105].register_index = 14;
    state->stream_output.output[105].start_component = 3;
    state->stream_output.output[105].num_components = 2;
    state->stream_output.output[105].output_buffer = 3;
    state->stream_output.output[105].dst_offset = 7896;
    state->stream_output.output[105].stream = 1;
    state->stream_output.output[106].register_index = 20;
    state->stream_output.output[106].start_component = 3;
    state->stream_output.output[106].num_components = 1;
    state->stream_output.output[106].output_buffer = 2;
    state->stream_output.output[106].dst_offset = 7902;
    state->stream_output.output[106].stream = 1;
    state->stream_output.output[107].register_index = 26;
    state->stream_output.output[107].start_component = 3;
    state->stream_output.output[107].num_components = 7;
    state->stream_output.output[107].output_buffer = 1;
    state->stream_output.output[107].dst_offset = 7908;
    state->stream_output.output[107].stream = 1;
    state->stream_output.output[108].register_index = 32;
    state->stream_output.output[108].start_component = 3;
    state->stream_output.output[108].num_components = 6;
    state->stream_output.output[108].output_buffer = 7;
    state->stream_output.output[108].dst_offset = 7914;
    state->stream_output.output[108].stream = 1;
    state->stream_output.output[109].register_index = 38;
    state->stream_output.output[109].start_component = 3;
    state->stream_output.output[109].num_components = 5;
    state->stream_output.output[109].output_buffer = 6;
    state->stream_output.output[109].dst_offset = 7920;
    state->stream_output.output[109].stream = 1;
    state->stream_output.output[110].register_index = 44;
    state->stream_output.output[110].start_component = 3;
    state->stream_output.output[110].num_components = 4;
    state->stream_output.output[110].output_buffer = 5;
    state->stream_output.output[110].dst_offset = 7926;
    state->stream_output.output[110].stream = 1;
    state->stream_output.output[111].register_index = 50;
    state->stream_output.output[111].start_component = 3;
    state->stream_output.output[111].num_components = 3;
    state->stream_output.output[111].output_buffer = 4;
    state->stream_output.output[111].dst_offset = 7932;
    state->stream_output.output[111].stream = 1;
    state->stream_output.output[112].register_index = 56;
    state->stream_output.output[112].start_component = 3;
    state->stream_output.output[112].num_components = 2;
    state->stream_output.output[112].output_buffer = 3;
    state->stream_output.output[112].dst_offset = 7938;
    state->stream_output.output[112].stream = 1;
    state->stream_output.output[113].register_index = 62;
    state->stream_output.output[113].start_component = 3;
    state->stream_output.output[113].num_components = 1;
    state->stream_output.output[113].output_buffer = 2;
    state->stream_output.output[113].dst_offset = 7944;
    state->stream_output.output[113].stream = 1;
    state->stream_output.output[114].register_index = 5;
    state->stream_output.output[114].start_component = 3;
    state->stream_output.output[114].num_components = 7;
    state->stream_output.output[114].output_buffer = 1;
    state->stream_output.output[114].dst_offset = 7950;
    state->stream_output.output[114].stream = 1;
    state->stream_output.output[115].register_index = 11;
    state->stream_output.output[115].start_component = 3;
    state->stream_output.output[115].num_components = 6;
    state->stream_output.output[115].output_buffer = 7;
    state->stream_output.output[115].dst_offset = 7956;
    state->stream_output.output[115].stream = 1;
    state->stream_output.output[116].register_index = 17;
    state->stream_output.output[116].start_component = 3;
    state->stream_output.output[116].num_components = 5;
    state->stream_output.output[116].output_buffer = 6;
    state->stream_output.output[116].dst_offset = 7962;
    state->stream_output.output[116].stream = 1;
    state->stream_output.output[117].register_index = 23;
    state->stream_output.output[117].start_component = 3;
    state->stream_output.output[117].num_components = 4;
    state->stream_output.output[117].output_buffer = 5;
    state->stream_output.output[117].dst_offset = 7968;
    state->stream_output.output[117].stream = 1;
    state->stream_output.output[118].register_index = 29;
    state->stream_output.output[118].start_component = 3;
    state->stream_output.output[118].num_components = 3;
    state->stream_output.output[118].output_buffer = 4;
    state->stream_output.output[118].dst_offset = 7974;
    state->stream_output.output[118].stream = 1;
    state->stream_output.output[119].register_index = 35;
    state->stream_output.output[119].start_component = 3;
    state->stream_output.output[119].num_components = 2;
    state->stream_output.output[119].output_buffer = 3;
    state->stream_output.output[119].dst_offset = 7980;
    state->stream_output.output[119].stream = 1;
    state->stream_output.output[120].register_index = 41;
    state->stream_output.output[120].start_component = 3;
    state->stream_output.output[120].num_components = 1;
    state->stream_output.output[120].output_buffer = 2;
    state->stream_output.output[120].dst_offset = 7986;
    state->stream_output.output[120].stream = 1;
    state->stream_output.output[121].register_index = 47;
    state->stream_output.output[121].start_component = 3;
    state->stream_output.output[121].num_components = 7;
    state->stream_output.output[121].output_buffer = 1;
    state->stream_output.output[121].dst_offset = 7992;
    state->stream_output.output[121].stream = 1;
    state->stream_output.output[122].register_index = 53;
    state->stream_output.output[122].start_component = 3;
    state->stream_output.output[122].num_components = 6;
    state->stream_output.output[122].output_buffer = 7;
    state->stream_output.output[122].dst_offset = 7998;
    state->stream_output.output[122].stream = 1;
    state->stream_output.output[123].register_index = 59;
    state->stream_output.output[123].start_component = 3;
    state->stream_output.output[123].num_components = 5;
    state->stream_output.output[123].output_buffer = 6;
    state->stream_output.output[123].dst_offset = 8004;
    state->stream_output.output[123].stream = 1;
    state->stream_output.output[124].register_index = 2;
    state->stream_output.output[124].start_component = 3;
    state->stream_output.output[124].num_components = 4;
    state->stream_output.output[124].output_buffer = 5;
    state->stream_output.output[124].dst_offset = 8010;
    state->stream_output.output[124].stream = 1;
    state->stream_output.output[125].register_index = 8;
    state->stream_output.output[125].start_component = 3;
    state->stream_output.output[125].num_components = 3;
    state->stream_output.output[125].output_buffer = 4;
    state->stream_output.output[125].dst_offset = 8016;
    state->stream_output.output[125].stream = 1;
    state->stream_output.output[126].register_index = 14;
    state->stream_output.output[126].start_component = 3;
    state->stream_output.output[126].num_components = 2;
    state->stream_output.output[126].output_buffer = 3;
    state->stream_output.output[126].dst_offset = 8022;
    state->stream_output.output[126].stream = 1;
    state->stream_output.output[127].register_index = 20;
    state->stream_output.output[127].start_component = 3;
    state->stream_output.output[127].num_components = 1;
    state->stream_output.output[127].output_buffer = 2;
    state->stream_output.output[127].dst_offset = 8028;
    state->stream_output.output[127].stream = 1;
    state->report_compile_error = 1;
}

static void filled_compute_state(struct pipe_compute_state *state)
{
    memset(state, 0, sizeof *state);
    state->static_shared_mem = 2147556959u;
}


/* A program of the stage `stage` (a mesa_shader_stage) as st/mesa gives a driver one: a nir_shader of its own, with no
 * parent, as an address. */
uintptr_t wc_caller_program(int32_t stage)
{
    static const nir_shader_compiler_options options;
    return (uintptr_t)nir_shader_create(NULL, (mesa_shader_stage)stage, &options);
}

/* A program no driver took given back by its maker. */
void wc_caller_program_free(uintptr_t program)
{
    ralloc_free((void *)program);
}

/* A program made through the context at `context` by its maker `which` (0 to 5: create_vs_state, create_fs_state,
 * create_gs_state, create_tcs_state, create_tes_state, create_compute_state): no structure where `given` is 0; else one
 * of the form `form` (an enum pipe_shader_ir, or a value of none) carrying `program`. Its plain data: caller.c's own
 * where `filled` is 1; else zero with `num_outputs` streamed outputs counted, and where `filled` is 2 each output i
 * numbered by i: register_index i % 64, start_component i % 4, num_components i % 8, output_buffer i / 8 % 8,
 * dst_offset i, stream i / 4 % 4. The state made as an address, or 0. */
uintptr_t wc_caller_program_create(uintptr_t context, int which, int given, uint32_t form, uintptr_t program, int filled, uint32_t num_outputs)
{
    struct pipe_context *ctx = (struct pipe_context *)context;
    if (which == 5) {
        struct pipe_compute_state compute;
        if (filled)
            filled_compute_state(&compute);
        else
            memset(&compute, 0, sizeof compute);
        compute.ir_type = (enum pipe_shader_ir)form;
        compute.prog = (const void *)program;
        return (uintptr_t)ctx->create_compute_state(ctx, given ? &compute : NULL);
    }
    struct pipe_shader_state state;
    if (filled == 1) {
        filled_shader_state(&state);
    } else {
        memset(&state, 0, sizeof state);
        state.stream_output.num_outputs = num_outputs;
    }
    for (unsigned i = 0; filled == 2 && i < PIPE_MAX_SO_OUTPUTS; i++) {
        struct pipe_stream_output *output = &state.stream_output.output[i];
        output->register_index = i % 64;
        output->start_component = i % 4;
        output->num_components = i % 8;
        output->output_buffer = i / 8 % 8;
        output->dst_offset = i;
        output->stream = i / 4 % 4;
    }
    state.type = (enum pipe_shader_ir)form;
    state.ir.nir = (struct nir_shader *)program;
    const struct pipe_shader_state *passed = given ? &state : NULL;
    switch (which) {
    case 0:
        return (uintptr_t)ctx->create_vs_state(ctx, passed);
    case 1:
        return (uintptr_t)ctx->create_fs_state(ctx, passed);
    case 2:
        return (uintptr_t)ctx->create_gs_state(ctx, passed);
    case 3:
        return (uintptr_t)ctx->create_tcs_state(ctx, passed);
    case 4:
        return (uintptr_t)ctx->create_tes_state(ctx, passed);
    default:
        return 0;
    }
}

/* The program `state` (an address, 0 for none) bound through the context at `context` by the binder `which` (as
 * wc_caller_program_create's makers, bind_*_state). */
void wc_caller_program_bind(uintptr_t context, int which, uintptr_t state)
{
    struct pipe_context *ctx = (struct pipe_context *)context;
    void *bound = (void *)state;
    switch (which) {
    case 0:
        ctx->bind_vs_state(ctx, bound);
        break;
    case 1:
        ctx->bind_fs_state(ctx, bound);
        break;
    case 2:
        ctx->bind_gs_state(ctx, bound);
        break;
    case 3:
        ctx->bind_tcs_state(ctx, bound);
        break;
    case 4:
        ctx->bind_tes_state(ctx, bound);
        break;
    case 5:
        ctx->bind_compute_state(ctx, bound);
        break;
    default:
        break;
    }
}

/* The program `state` (an address) given back through the context at `context` by the pointer `which` (as
 * wc_caller_program_create's makers, delete_*_state). */
void wc_caller_program_delete(uintptr_t context, int which, uintptr_t state)
{
    struct pipe_context *ctx = (struct pipe_context *)context;
    void *given = (void *)state;
    switch (which) {
    case 0:
        ctx->delete_vs_state(ctx, given);
        break;
    case 1:
        ctx->delete_fs_state(ctx, given);
        break;
    case 2:
        ctx->delete_gs_state(ctx, given);
        break;
    case 3:
        ctx->delete_tcs_state(ctx, given);
        break;
    case 4:
        ctx->delete_tes_state(ctx, given);
        break;
    case 5:
        ctx->delete_compute_state(ctx, given);
        break;
    default:
        break;
    }
}

/* The draw `draw` given through the context at `context` as a hostile Mesa may give it (draw_vbo). Mesa's draw structure
 * starts with every byte 0xa5, so a field the glue reads that the draw does not set is not zero: a draw not indexed sets
 * no member of the index union beyond the address given, which must not be read. */
void wc_caller_draw(uintptr_t context, const struct wc_caller_draw *draw)
{
    struct pipe_context *ctx = (struct pipe_context *)context;
    struct pipe_draw_info info;
    memset(&info, 0xa5, sizeof info);
    info.mode = (enum mesa_prim)draw->mode;
    info.index_size = (uint16_t)draw->index_size;
    info.primitive_restart = draw->primitive_restart != 0;
    info.has_user_indices = draw->has_user_indices != 0;
    info.index_bounds_valid = draw->index_bounds_valid != 0;
    info.increment_draw_id = draw->increment_draw_id != 0;
    info.index_bias_varies = draw->index_bias_varies != 0;
    info.was_line_loop = draw->was_line_loop != 0;
    info._pad = draw->pad & 3;
    info.start_instance = draw->start_instance;
    info.instance_count = draw->instance_count;
    info.restart_index = draw->restart_index;
    info.min_index = draw->min_index;
    info.max_index = draw->max_index;
    if (draw->has_user_indices)
        info.index.user = (const void *)draw->index;
    else
        info.index.resource = (struct pipe_resource *)draw->index;
    struct pipe_draw_indirect_info indirect;
    memset(&indirect, 0, sizeof indirect);
    indirect.offset = draw->offset;
    indirect.stride = draw->stride;
    indirect.draw_count = draw->draw_count;
    indirect.indirect_draw_count_offset = draw->indirect_draw_count_offset;
    indirect.buffer = (struct pipe_resource *)draw->buffer;
    indirect.indirect_draw_count = (struct pipe_resource *)draw->indirect_draw_count;
    indirect.count_from_stream_output = (struct pipe_stream_output_target *)draw->count_from_stream_output;
    ctx->draw_vbo(ctx, draw->info_given ? &info : NULL, draw->drawid_offset, draw->indirect_given ? &indirect : NULL, (const struct pipe_draw_start_count_bias *)draw->draws, draw->num_draws);
}

/* `draw` given as wc_caller_draw gives it, its list (num_draws of them, at most WC_DRAW_LIST) first copied into caller.c's
 * own list, which wc_caller_scribble changes: the list Mesa gives is memory another thread may change while the call is
 * served. 0 when given, 2 for a list longer than WC_DRAW_LIST. */
int wc_caller_draw_listed(uintptr_t context, const struct wc_caller_draw *draw)
{
    if (draw->num_draws > WC_DRAW_LIST)
        return 2;
    memcpy(wc_draw_list, (const void *)draw->draws, draw->num_draws * sizeof wc_draw_list[0]);
    struct wc_caller_draw listed = *draw;
    listed.draws = (uintptr_t)wc_draw_list;
    wc_caller_draw(context, &listed);
    return 0;
}

/* Constant buffers set through a context of the first screen, each number a value of its own, of a stage past Mesa's
 * table: the first screen's resource at an offset and a size; WC_CONSTANT_BYTES constants in client memory, the bytes
 * 3 + 7 * i, with an offset the glue must not apply to them (Mesa's own reader copies from user_buffer's start,
 * u_inlines.h:754), filled just before that call; client memory of a length of 0; then none (the slot unbound). Then each
 * refused (reaching nothing): the client memory when its copy's allocation is refused and, as Mesa never would, the
 * second screen's resource. 0 when the context and both resources were made, else 2; everything is let go of and both
 * screens destroyed. */
int wc_caller_constant_buffers(uintptr_t first, uintptr_t second)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_context *ctx = one->context_create(one, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *a = one->resource_create(one, &templat);
    struct pipe_resource *other = two->resource_create(two, &templat);
    int status = 0;
    if (!ctx || !a || !other) {
        status = 2;
    } else {
        const unsigned top = WC_TOP_BIT_32 + WC_PAST_16_BITS;
        const mesa_shader_stage stage = (mesa_shader_stage)(WC_PAST_16_BITS + 5);
        struct pipe_constant_buffer buffer;
        memset(&buffer, 0, sizeof buffer);
        buffer.buffer = a;
        buffer.buffer_offset = top + 61;
        buffer.buffer_size = top + 62;
        ctx->set_constant_buffer(ctx, stage, top + 60, &buffer);
        struct pipe_constant_buffer client;
        memset(&client, 0, sizeof client);
        client.buffer_offset = top + 64;
        client.buffer_size = WC_CONSTANT_BYTES;
        client.user_buffer = wc_constant_client;
        for (unsigned i = 0; i < WC_CONSTANT_BYTES; i++)
            wc_constant_client[i] = (uint8_t)(3 + 7 * i);
        ctx->set_constant_buffer(ctx, stage, top + 63, &client);
        client.buffer_size = 0;
        ctx->set_constant_buffer(ctx, stage, top + 65, &client);
        ctx->set_constant_buffer(ctx, stage, top + 66, NULL);
        /* Out of memory for the copy of the constants: refused. */
        client.buffer_size = WC_CONSTANT_BYTES;
        wc_gallium_refuse_allocation(0);
        ctx->set_constant_buffer(ctx, stage, top + 63, &client);
        wc_gallium_refuse_allocation(-1);
        buffer.buffer = other;
        ctx->set_constant_buffer(ctx, stage, top + 60, &buffer);
    }
    if (other)
        resource_let_go(two, other);
    if (a)
        resource_let_go(one, a);
    if (ctx)
        ctx->destroy(ctx);
    two->destroy(two);
    one->destroy(one);
    return status;
}

/* The sample counts Mesa's frontend asks positions of (multisample.c:96 asks each sample of the framebuffer's count). */
static const unsigned WC_SAMPLE_COUNTS[] = {1, 2, 4, 8, 16};

/* Each sample's position as a context of the screen at `address` answers it, as Mesa's frontend asks
 * (get_sample_position), for 1, 2, 4, 8 and 16 samples in that order, each sample in order: two floats a sample (x, y),
 * 62 in all, written to `positions`. 0 when the context was made and has the pointer, else 2; the screen is destroyed. */
int wc_caller_sample_positions(uintptr_t address, float *positions)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    int status = 0;
    if (!ctx || !ctx->get_sample_position) {
        status = 2;
    } else {
        size_t at = 0;
        for (size_t count = 0; count < sizeof WC_SAMPLE_COUNTS / sizeof WC_SAMPLE_COUNTS[0]; count++) {
            for (unsigned sample = 0; sample < WC_SAMPLE_COUNTS[count]; sample++, at += 2)
                ctx->get_sample_position(ctx, WC_SAMPLE_COUNTS[count], sample, &positions[at]);
        }
    }
    if (ctx)
        ctx->destroy(ctx);
    screen->destroy(screen);
    return status;
}

/* A stream output target of the resource at `resource` (an address, 0 for none) and the range given, made through the
 * context at `context` as Mesa's frontend makes one (transformfeedback.c:445), as an address (0 for none). */
uintptr_t wc_caller_target(uintptr_t context, uintptr_t resource, uint32_t offset, uint32_t size)
{
    struct pipe_context *ctx = (struct pipe_context *)context;
    return (uintptr_t)ctx->create_stream_output_target(ctx, (struct pipe_resource *)resource, offset, size);
}

/* Whether Mesa's target at `target` is as a driver makes it (llvmpipe_create_so_target): 0 when it is, else the first
 * that is not: 2 its count not one reference, 3 its buffer not the resource, 4 its context not the context, 5 its
 * offset, 6 its size. */
int wc_caller_target_as_made(uintptr_t target, uintptr_t resource, uintptr_t context, uint32_t offset, uint32_t size)
{
    const struct pipe_stream_output_target *made = (const struct pipe_stream_output_target *)target;
    if (made->reference.count != 1)
        return 2;
    if (made->buffer != (struct pipe_resource *)resource)
        return 3;
    if (made->context != (struct pipe_context *)context)
        return 4;
    if (made->buffer_offset != offset)
        return 5;
    if (made->buffer_size != size)
        return 6;
    return 0;
}

/* Mesa's count of the target at `target`. */
int wc_caller_target_count(uintptr_t target)
{
    return ((struct pipe_stream_output_target *)target)->reference.count;
}

/* Mesa's reference of the target at `target` let go of as pipe_so_target_reference does (u_inlines.h:293): its count
 * one less (atomic), and at zero the target destroyed through the context at `context`. */
void wc_caller_target_let_go(uintptr_t context, uintptr_t target)
{
    struct pipe_context *ctx = (struct pipe_context *)context;
    struct pipe_stream_output_target *object = (struct pipe_stream_output_target *)target;
    if (__atomic_sub_fetch(&object->reference.count, 1, __ATOMIC_ACQ_REL) == 0)
        ctx->stream_output_target_destroy(ctx, object);
}

/* The target at `target` (or none, 0) destroyed through the context at `context` whatever its count, as Mesa never
 * would through another screen's context. */
void wc_caller_target_destroy(uintptr_t context, uintptr_t target)
{
    struct pipe_context *ctx = (struct pipe_context *)context;
    ctx->stream_output_target_destroy(ctx, (struct pipe_stream_output_target *)target);
}

/* Room for one entry past Mesa's bound of the targets bound (PIPE_MAX_SO_BUFFERS). */
#define WC_TARGETS_ROOM (PIPE_MAX_SO_BUFFERS + 1)

/* Targets bound through the context at `context` as a hostile Mesa may bind them (set_stream_output_targets): `count`
 * of them, the list of WC_TARGETS_ROOM addresses at `targets` (each 0 for none) given where `targets_given`, the
 * WC_TARGETS_ROOM offsets at `offsets` given where `offsets_given`, and the primitive. */
void wc_caller_targets(uintptr_t context, uint32_t count, const uintptr_t *targets, int targets_given, const uint32_t *offsets, int offsets_given, uint32_t output_prim)
{
    struct pipe_context *ctx = (struct pipe_context *)context;
    struct pipe_stream_output_target *list[WC_TARGETS_ROOM];
    unsigned given_offsets[WC_TARGETS_ROOM];
    for (unsigned i = 0; i < WC_TARGETS_ROOM; i++) {
        list[i] = (struct pipe_stream_output_target *)targets[i];
        given_offsets[i] = offsets[i];
    }
    ctx->set_stream_output_targets(ctx, count, targets_given ? list : NULL, offsets_given ? given_offsets : NULL, (enum mesa_prim)output_prim);
}

/* ---- serve.c driven through a stub table of C's own (tests/served.rs `every_copy_is_serve_c_s_own`) ----
 * Gallium lets the client change or free its memory as soon as a call returns, and another of its threads may change it
 * while the call runs: each list and each range of client memory a trampoline passes on is serve.c's own copy, written
 * by nothing else while the table's entry runs (the reason serve.rs gives for each slice it makes of one). Each stub
 * below first changes every byte of the client's memory the call named (WC_SCRIBBLED), then notes what serve.c passed
 * it, field by field: serve.c's own copy reads as the client gave it, the client's own memory as changed. Rust's real
 * entries copy at once, so this change can only be seen from C, before them. */
#include "table.h"

/* What each stub writes over the client's memory. */
#define WC_SCRIBBLED 0xa5
/* The most ranges of client memory one case names (draw_vbo's draws and indices), and the most values a stub notes. */
#define WC_SCRIBBLE_RANGES 2
#define WC_SEEN_ROOM 64
/* The keys the stub table hands out: the screen's, the context's, the one resource's, a vertex elements state's. */
#define WC_STUB_SCREEN 0x51
#define WC_STUB_CONTEXT 0x52
#define WC_STUB_RESOURCE 7
#define WC_STUB_ELEMENTS 0x53

struct wc_range {
    void *at;
    size_t length;
};

/* The client's memory the case named, what the stub noted, and how many copy entries ran. */
static struct wc_range wc_scribbled[WC_SCRIBBLE_RANGES];
static int64_t wc_seen[WC_SEEN_ROOM];
static size_t wc_seen_count;
static unsigned wc_stub_copies;

int wc_caller_copied(int which, int64_t *seen, uintptr_t room, uintptr_t *seen_count);

/* A copy entry begins: the client's memory changed, every byte of it. */
static void wc_stub_scribble(void)
{
    wc_stub_copies++;
    for (unsigned i = 0; i < WC_SCRIBBLE_RANGES; i++)
        if (wc_scribbled[i].at)
            memset(wc_scribbled[i].at, WC_SCRIBBLED, wc_scribbled[i].length);
}

static void wc_see(int64_t value)
{
    if (wc_seen_count < WC_SEEN_ROOM)
        wc_seen[wc_seen_count++] = value;
}

static void wc_see_bytes(const uint8_t *bytes, uintptr_t length)
{
    wc_see((int64_t)length);
    for (uintptr_t i = 0; i < length; i++)
        wc_see(bytes[i]);
}

/* The screen's making and the objects the cases need. */
static struct wc_flat_pipe_shader_caps wc_stub_shader_caps(uintptr_t screen, uintptr_t context, int32_t stage)
{
    (void)screen, (void)context, (void)stage;
    return (struct wc_flat_pipe_shader_caps){0};
}

static struct wc_flat_pipe_caps wc_stub_caps(uintptr_t screen, uintptr_t context, uint32_t constant_buffer0_size, uint8_t hardware_select)
{
    (void)screen, (void)context, (void)constant_buffer0_size, (void)hardware_select;
    return (struct wc_flat_pipe_caps){0};
}

static struct wc_flat_pipe_compute_caps wc_stub_compute_caps(uintptr_t screen, uintptr_t context)
{
    (void)screen, (void)context;
    return (struct wc_flat_pipe_compute_caps){0};
}

static struct wc_bytes wc_stub_name(uintptr_t screen, uintptr_t context)
{
    (void)screen, (void)context;
    return (struct wc_bytes){0};
}

static uintptr_t wc_stub_context_create(uintptr_t screen, uintptr_t context, uintptr_t priv, uint32_t flags)
{
    (void)screen, (void)context, (void)priv, (void)flags;
    return WC_STUB_CONTEXT;
}

/* Every destroy answers that the key was live, so C frees its own object. */
static uint8_t wc_stub_destroyed(uintptr_t screen, uintptr_t context)
{
    (void)screen, (void)context;
    return 1;
}

static uintptr_t wc_stub_resource_create(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_resource state)
{
    (void)screen, (void)context, (void)state;
    return WC_STUB_RESOURCE;
}

static uint8_t wc_stub_resource_destroy(uintptr_t screen, uintptr_t context, uintptr_t object)
{
    (void)screen, (void)context, (void)object;
    return 1;
}

/* The copy entries. */
static void wc_stub_set_constant_buffer(uintptr_t screen, uintptr_t context, int32_t shader, uint32_t index, uint8_t buf_given, struct wc_flat_pipe_constant_buffer buf, const uint8_t *buf_user_buffer, uintptr_t buf_user_buffer_length)
{
    (void)screen, (void)context, (void)shader, (void)index, (void)buf_given, (void)buf;
    wc_stub_scribble();
    wc_see_bytes(buf_user_buffer, buf_user_buffer_length);
}

static void wc_stub_draw_vbo(uintptr_t screen, uintptr_t context, struct wc_flat_pipe_draw_info info, uint32_t drawid_offset, uint8_t indirect_given, struct wc_flat_pipe_draw_indirect_info indirect, const struct wc_flat_pipe_draw_start_count_bias *draws, uintptr_t num_draws, const uint8_t *indices, uintptr_t index_bytes)
{
    (void)screen, (void)context, (void)info, (void)drawid_offset, (void)indirect_given, (void)indirect;
    wc_stub_scribble();
    wc_see((int64_t)num_draws);
    for (uintptr_t i = 0; i < num_draws; i++) {
        wc_see(draws[i].start);
        wc_see(draws[i].count);
        wc_see(draws[i].index_bias);
    }
    wc_see_bytes(indices, index_bytes);
}

static void wc_stub_flush_frontbuffer(uintptr_t screen, uintptr_t context, uintptr_t ctx, uintptr_t resource, uint32_t level, uint32_t layer, uint64_t winsys_drawable_handle, const struct wc_flat_pipe_box *subbox, uintptr_t nboxes)
{
    (void)screen, (void)context, (void)ctx, (void)resource, (void)level, (void)layer, (void)winsys_drawable_handle;
    wc_stub_scribble();
    wc_see((int64_t)nboxes);
    for (uintptr_t i = 0; i < nboxes; i++) {
        wc_see(subbox[i].x);
        wc_see(subbox[i].width);
        wc_see(subbox[i].y);
        wc_see(subbox[i].height);
        wc_see(subbox[i].z);
        wc_see(subbox[i].depth);
    }
}

static void wc_stub_buffer_subdata(uintptr_t screen, uintptr_t context, uintptr_t resource, uint32_t usage, uint32_t offset, const uint8_t *data, uintptr_t size)
{
    (void)screen, (void)context, (void)resource, (void)usage, (void)offset;
    wc_stub_scribble();
    wc_see_bytes(data, size);
}

static void wc_stub_texture_subdata(uintptr_t screen, uintptr_t context, uintptr_t resource, uint32_t level, uint32_t usage, struct wc_flat_pipe_box area, const uint8_t *data, uintptr_t data_length, uint32_t stride, uint64_t layer_stride)
{
    (void)screen, (void)context, (void)resource, (void)level, (void)usage, (void)area, (void)stride, (void)layer_stride;
    wc_stub_scribble();
    wc_see_bytes(data, data_length);
}

static void wc_stub_set_vertex_buffers(uintptr_t screen, uintptr_t context, const struct wc_flat_pipe_vertex_buffer *buffers, uintptr_t count)
{
    (void)screen, (void)context;
    wc_stub_scribble();
    wc_see((int64_t)count);
    for (uintptr_t i = 0; i < count; i++) {
        wc_see(buffers[i].is_user_buffer);
        wc_see(buffers[i].buffer_offset);
        wc_see((int64_t)buffers[i].buffer.resource);
    }
}

static void wc_stub_set_shader_buffers(uintptr_t screen, uintptr_t context, int32_t shader, uint32_t start_slot, uint32_t count, uint8_t buffers_given, const struct wc_flat_pipe_shader_buffer *buffers, uint32_t writable_bitmask)
{
    (void)screen, (void)context, (void)shader, (void)start_slot, (void)writable_bitmask;
    wc_stub_scribble();
    wc_see(count);
    for (uint32_t i = 0; buffers_given && i < count; i++) {
        wc_see((int64_t)buffers[i].buffer);
        wc_see(buffers[i].buffer_offset);
        wc_see(buffers[i].buffer_size);
    }
}

static void wc_stub_set_scissor_states(uintptr_t screen, uintptr_t context, uint32_t start_slot, const struct wc_flat_pipe_scissor_state *elements, uintptr_t count)
{
    (void)screen, (void)context, (void)start_slot;
    wc_stub_scribble();
    wc_see((int64_t)count);
    for (uintptr_t i = 0; i < count; i++) {
        wc_see(elements[i].minx);
        wc_see(elements[i].miny);
        wc_see(elements[i].maxx);
        wc_see(elements[i].maxy);
    }
}

/* (Each float noted as the whole number the cases give.) */
static void wc_stub_set_viewport_states(uintptr_t screen, uintptr_t context, uint32_t start_slot, const struct wc_flat_pipe_viewport_state *elements, uintptr_t count)
{
    (void)screen, (void)context, (void)start_slot;
    wc_stub_scribble();
    wc_see((int64_t)count);
    for (uintptr_t i = 0; i < count; i++) {
        for (unsigned axis = 0; axis < 3; axis++)
            wc_see((int64_t)elements[i].scale[axis]);
        for (unsigned axis = 0; axis < 3; axis++)
            wc_see((int64_t)elements[i].translate[axis]);
        wc_see(elements[i].swizzle_x);
        wc_see(elements[i].swizzle_y);
        wc_see(elements[i].swizzle_z);
        wc_see(elements[i].swizzle_w);
    }
}

static uintptr_t wc_stub_create_vertex_elements_state(uintptr_t screen, uintptr_t context, const struct wc_flat_pipe_vertex_element *elements, uintptr_t count)
{
    (void)screen, (void)context;
    wc_stub_scribble();
    wc_see((int64_t)count);
    for (uintptr_t i = 0; i < count; i++) {
        wc_see(elements[i].src_offset);
        wc_see(elements[i].vertex_buffer_index);
        wc_see(elements[i].dual_slot);
        wc_see(elements[i].src_format);
        wc_see(elements[i].src_stride);
        wc_see(elements[i].instance_divisor);
    }
    return WC_STUB_ELEMENTS;
}

static void wc_stub_bind_sampler_states(uintptr_t screen, uintptr_t context, int32_t shader, uint32_t start_slot, const uintptr_t *keys, uintptr_t count)
{
    (void)screen, (void)context, (void)shader, (void)start_slot;
    wc_stub_scribble();
    wc_see((int64_t)count);
    for (uintptr_t i = 0; i < count; i++)
        wc_see((int64_t)keys[i]);
}

static void wc_stub_set_stream_output_targets(uintptr_t screen, uintptr_t context, const uintptr_t *keys, const uint32_t *offsets, uintptr_t count, uint32_t output_prim)
{
    (void)screen, (void)context, (void)output_prim;
    wc_stub_scribble();
    wc_see((int64_t)count);
    for (uintptr_t i = 0; i < count; i++) {
        wc_see((int64_t)keys[i]);
        wc_see(offsets[i]);
    }
}

static void wc_stub_set_sampler_views(uintptr_t screen, uintptr_t context, int32_t shader, uint32_t start_slot, uint32_t unbind, const uintptr_t *keys, uintptr_t count, uint8_t given)
{
    (void)screen, (void)context, (void)shader, (void)start_slot, (void)unbind, (void)given;
    wc_stub_scribble();
    wc_see((int64_t)count);
    for (uintptr_t i = 0; i < count; i++)
        wc_see((int64_t)keys[i]);
}

static void wc_stub_set_shader_images(uintptr_t screen, uintptr_t context, int32_t shader, uint32_t start_slot, uint32_t count, uint32_t unbind_num_trailing_slots, uint8_t images_given, const struct wc_flat_pipe_image_view *images)
{
    (void)screen, (void)context, (void)shader, (void)start_slot, (void)unbind_num_trailing_slots;
    wc_stub_scribble();
    wc_see(count);
    for (uint32_t i = 0; images_given && i < count; i++) {
        wc_see((int64_t)images[i].resource);
        wc_see(images[i].format);
        wc_see(images[i].access);
        wc_see(images[i].shader_access);
        wc_see(images[i].u.tex.first_layer);
        wc_see(images[i].u.tex.last_layer);
        wc_see(images[i].u.tex.level);
        wc_see(images[i].u.tex.single_layer_view);
        wc_see(images[i].u.tex.is_2d_view_of_3d);
        wc_see(images[i].u.buf.offset);
        wc_see(images[i].u.buf.size);
        wc_see(images[i].u.tex2d_from_buf.offset);
        wc_see(images[i].u.tex2d_from_buf.row_stride);
        wc_see(images[i].u.tex2d_from_buf.width);
        wc_see(images[i].u.tex2d_from_buf.height);
    }
}

/* Every other entry is none: a case that reached one would end the test. */
static const struct wc_table wc_stub_table = {
    .context_create = wc_stub_context_create,
    .screen_destroy = wc_stub_destroyed,
    .context_destroy = wc_stub_destroyed,
    .get_name = wc_stub_name,
    .get_vendor = wc_stub_name,
    .get_device_vendor = wc_stub_name,
    .resource_create = wc_stub_resource_create,
    .resource_destroy = wc_stub_resource_destroy,
    .shader_caps = wc_stub_shader_caps,
    .caps = wc_stub_caps,
    .compute_caps = wc_stub_compute_caps,
    .set_constant_buffer = wc_stub_set_constant_buffer,
    .draw_vbo = wc_stub_draw_vbo,
    .flush_frontbuffer = wc_stub_flush_frontbuffer,
    .buffer_subdata = wc_stub_buffer_subdata,
    .texture_subdata = wc_stub_texture_subdata,
    .set_vertex_buffers = wc_stub_set_vertex_buffers,
    .set_shader_buffers = wc_stub_set_shader_buffers,
    .set_scissor_states = wc_stub_set_scissor_states,
    .set_viewport_states = wc_stub_set_viewport_states,
    .create_vertex_elements_state = wc_stub_create_vertex_elements_state,
    .bind_sampler_states = wc_stub_bind_sampler_states,
    .set_stream_output_targets = wc_stub_set_stream_output_targets,
    .set_sampler_views = wc_stub_set_sampler_views,
    .set_shader_images = wc_stub_set_shader_images,
};

/* The client's memory of a case, named for the stub to change. */
static void wc_scribble_range(unsigned at, void *memory, size_t length)
{
    wc_scribbled[at].at = memory;
    wc_scribbled[at].length = length;
}

/* After a case's call, while its client memory is still in scope: 0 when exactly one copy entry ran and every byte of
 * the client's memory it named reads as changed, 5 or 6 when not; the ranges forgotten either way. */
static int wc_copy_checked(void)
{
    int status = wc_stub_copies == 1 ? 0 : 5;
    for (unsigned i = 0; !status && i < WC_SCRIBBLE_RANGES; i++)
        for (size_t at = 0; wc_scribbled[i].at && at < wc_scribbled[i].length; at++)
            if (((const uint8_t *)wc_scribbled[i].at)[at] != WC_SCRIBBLED)
                status = 6;
    memset(wc_scribbled, 0, sizeof wc_scribbled);
    return status;
}

/* Case `which` (tests/served.rs COPIES, the same order) through a screen served by the stub table: the client's memory
 * filled, the call made, what the stub noted written to `seen` (at most `room`, their count to `seen_count`). 0 when the
 * one copy entry ran and every byte of the client's memory it named reads as changed after the call; 1 the screen, 2
 * the context, 3 the resource not made; 4 no such case; 5 not one copy entry; 6 the client's memory not changed. */
int wc_caller_copied(int which, int64_t *seen, uintptr_t room, uintptr_t *seen_count)
{
    memset(wc_scribbled, 0, sizeof wc_scribbled);
    wc_seen_count = 0;
    wc_stub_copies = 0;
    *seen_count = 0;
    struct pipe_screen *screen = (struct pipe_screen *)wc_screen_create(WC_STUB_SCREEN, &wc_stub_table);
    if (!screen)
        return 1;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    if (!ctx) {
        screen->destroy(screen);
        return 2;
    }
    /* A 4 by 2 texture of one byte a texel (R8_UNORM: blocks of 1 by 1, 8 bits). */
    struct pipe_resource templat = {0};
    templat.target = PIPE_TEXTURE_2D;
    templat.format = PIPE_FORMAT_R8_UNORM;
    templat.width0 = 4;
    templat.height0 = 2;
    templat.depth0 = 1;
    templat.array_size = 1;
    struct pipe_resource *resource = screen->resource_create(screen, &templat);
    if (!resource) {
        screen->destroy(screen);
        return 3;
    }
    int status = 0;
    switch (which) {
    case 0: {
        uint8_t constants[16] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16};
        const struct pipe_constant_buffer buf = {.buffer_size = sizeof constants, .user_buffer = constants};
        wc_scribble_range(0, constants, sizeof constants);
        ctx->set_constant_buffer(ctx, MESA_SHADER_FRAGMENT, 0, &buf);
        status = wc_copy_checked();
        break;
    }
    case 1: {
        struct pipe_draw_start_count_bias draws[2] = {{.start = 0, .count = 3, .index_bias = 7}, {.start = 1, .count = 2, .index_bias = -1}};
        uint16_t indices[3] = {0x0104, 0x0205, 0x0306};
        struct pipe_draw_info info = {0};
        info.mode = MESA_PRIM_TRIANGLES;
        info.index_size = sizeof indices[0];
        info.has_user_indices = 1;
        info.instance_count = 1;
        info.index.user = indices;
        wc_scribble_range(0, draws, sizeof draws);
        wc_scribble_range(1, indices, sizeof indices);
        ctx->draw_vbo(ctx, &info, 0, NULL, draws, 2);
        status = wc_copy_checked();
        break;
    }
    case 2: {
        struct pipe_box boxes[2] = {{.x = 1, .width = 2, .y = 3, .height = 4, .z = 5, .depth = 6}, {.x = 11, .width = 12, .y = 13, .height = 14, .z = 15, .depth = 16}};
        wc_scribble_range(0, boxes, sizeof boxes);
        screen->flush_frontbuffer(screen, ctx, resource, 0, 0, NULL, 2, boxes);
        status = wc_copy_checked();
        break;
    }
    case 3: {
        uint8_t data[8] = {21, 22, 23, 24, 25, 26, 27, 28};
        wc_scribble_range(0, data, sizeof data);
        ctx->buffer_subdata(ctx, resource, PIPE_MAP_WRITE, 0, sizeof data, data);
        status = wc_copy_checked();
        break;
    }
    case 4: {
        /* The whole texture: 2 rows of 4 bytes, a stride of 4, one layer. */
        uint8_t data[8] = {31, 32, 33, 34, 35, 36, 37, 38};
        const struct pipe_box area = {.x = 0, .width = 4, .y = 0, .height = 2, .z = 0, .depth = 1};
        wc_scribble_range(0, data, sizeof data);
        ctx->texture_subdata(ctx, resource, 0, PIPE_MAP_WRITE, &area, data, 4, sizeof data);
        status = wc_copy_checked();
        break;
    }
    case 5: {
        struct pipe_vertex_buffer buffers[2] = {{.is_user_buffer = false, .buffer_offset = 41, .buffer.resource = resource}, {.is_user_buffer = false, .buffer_offset = 42, .buffer.resource = NULL}};
        wc_scribble_range(0, buffers, sizeof buffers);
        ctx->set_vertex_buffers(ctx, 2, buffers);
        status = wc_copy_checked();
        break;
    }
    case 6: {
        struct pipe_shader_buffer buffers[2] = {{.buffer = resource, .buffer_offset = 51, .buffer_size = 52}, {.buffer = NULL, .buffer_offset = 53, .buffer_size = 54}};
        wc_scribble_range(0, buffers, sizeof buffers);
        ctx->set_shader_buffers(ctx, MESA_SHADER_FRAGMENT, 0, 2, buffers, 0);
        status = wc_copy_checked();
        break;
    }
    case 7: {
        struct pipe_scissor_state scissors[2] = {{.minx = 61, .miny = 62, .maxx = 63, .maxy = 64}, {.minx = 65, .miny = 66, .maxx = 67, .maxy = 68}};
        wc_scribble_range(0, scissors, sizeof scissors);
        ctx->set_scissor_states(ctx, 0, 2, scissors);
        status = wc_copy_checked();
        break;
    }
    case 8: {
        struct pipe_viewport_state viewport = {.scale = {1, 2, 3}, .translate = {4, 5, 6}, .swizzle_x = 7, .swizzle_y = 6, .swizzle_z = 5, .swizzle_w = 4};
        wc_scribble_range(0, &viewport, sizeof viewport);
        ctx->set_viewport_states(ctx, 0, 1, &viewport);
        status = wc_copy_checked();
        break;
    }
    case 9: {
        struct pipe_vertex_element elements[2] = {
            {.src_offset = 71, .vertex_buffer_index = 2, .dual_slot = 0, .src_format = (enum pipe_format)9, .src_stride = 72, .instance_divisor = 73},
            {.src_offset = 74, .vertex_buffer_index = 3, .dual_slot = 1, .src_format = (enum pipe_format)10, .src_stride = 75, .instance_divisor = 76},
        };
        wc_scribble_range(0, elements, sizeof elements);
        ctx->create_vertex_elements_state(ctx, 2, elements);
        status = wc_copy_checked();
        break;
    }
    case 10: {
        void *states[2] = {(void *)(uintptr_t)0x81, (void *)(uintptr_t)0x82};
        wc_scribble_range(0, states, sizeof states);
        ctx->bind_sampler_states(ctx, MESA_SHADER_FRAGMENT, 0, 2, states);
        status = wc_copy_checked();
        break;
    }
    case 11: {
        struct pipe_stream_output_target *targets[2] = {NULL, NULL};
        unsigned offsets[2] = {91, 92};
        wc_scribble_range(0, targets, sizeof targets);
        wc_scribble_range(1, offsets, sizeof offsets);
        ctx->set_stream_output_targets(ctx, 2, targets, offsets, MESA_PRIM_POINTS);
        status = wc_copy_checked();
        break;
    }
    case 12: {
        struct pipe_sampler_view *views[2] = {NULL, NULL};
        wc_scribble_range(0, views, sizeof views);
        ctx->set_sampler_views(ctx, MESA_SHADER_FRAGMENT, 0, 2, 0, views);
        status = wc_copy_checked();
        break;
    }
    case 13: {
        /* A view of the texture (`tex` copied) and of a buffer (`buf`). */
        struct pipe_resource buffer_template = templat;
        buffer_template.target = PIPE_BUFFER;
        struct pipe_resource *buffer = screen->resource_create(screen, &buffer_template);
        struct pipe_image_view images[2];
        memset(images, 0, sizeof images);
        images[0].resource = resource;
        images[0].format = (enum pipe_format)4;
        images[0].access = 5;
        images[0].shader_access = 6;
        images[0].u.tex.first_layer = 1;
        images[0].u.tex.last_layer = 2;
        images[0].u.tex.level = 3;
        /* (The two flags different from each other, so that either copied from the other shows; wc_caller_images gives
         * them each way round.) */
        images[0].u.tex.single_layer_view = false;
        images[0].u.tex.is_2d_view_of_3d = true;
        images[1].resource = buffer;
        images[1].format = (enum pipe_format)13;
        images[1].access = 14;
        images[1].shader_access = 15;
        images[1].u.buf.offset = 11;
        images[1].u.buf.size = 12;
        wc_scribble_range(0, images, sizeof images);
        ctx->set_shader_images(ctx, MESA_SHADER_FRAGMENT, 0, 2, 0, images);
        status = wc_copy_checked();
        break;
    }
    default:
        status = 4;
    }
    const size_t count = wc_seen_count < room ? wc_seen_count : room;
    memcpy(seen, wc_seen, count * sizeof *seen);
    *seen_count = count;
    screen->destroy(screen);
    return status;
}
