/* The hostile C caller of the serving glue's first slice: it calls a served screen's pointers as Mesa would, and as
 * Mesa never would (a key never handed out, a key of another kind, a state given back twice, no template, lists past
 * their bound). Each case returns 0 when what C sees holds; the Rust test (tests/served.rs) checks what reached the
 * implementation. Built with the direct crate's `hostile` feature only. */
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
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
int wc_caller_programs_left(void);
int wc_caller_leaks_now(void);
int wc_caller_leaks_checked(void);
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
int wc_caller_questions(uintptr_t address, int rounds, uint8_t *flags, uint64_t *numbers);
int wc_caller_clear(uintptr_t address);
int wc_caller_clear_surfaces(uintptr_t first, uintptr_t second);
int wc_caller_buffers(uintptr_t first, uintptr_t second);
int wc_caller_images(uintptr_t first, uintptr_t second);
int wc_caller_mappings(uintptr_t first, uintptr_t second, uint8_t *seen, uint64_t *numbers);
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
int wc_caller_mixed_view(uintptr_t address, int member);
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
/* serve.c's: the count the allocation refused since the last ask asked for; 0 for none. */
size_t wc_gallium_refused_count(void);
int drmGetCap(int fd, uint64_t capability, uint64_t *value);

/* FILLED */
/* RESOURCE FILLED */
/* The fuzzer's state (wc_caller_fuzz): its generator (splitmix64), the screen and its two contexts, and the objects it
 * holds, each slot one of Mesa's references or none. */
#define WC_FUZZ_SLOTS 6
#define WC_FUZZ_STATE_KINDS 11
struct wc_fuzz {
    uint64_t state;
    struct pipe_screen *screen;
    struct pipe_context *ctx[2];
    struct pipe_resource *resources[WC_FUZZ_SLOTS];
    struct pipe_sampler_view *views[WC_FUZZ_SLOTS];
    struct pipe_stream_output_target *targets[WC_FUZZ_SLOTS];
    struct pipe_query *queries[WC_FUZZ_SLOTS];
    struct pipe_fence_handle *fences[WC_FUZZ_SLOTS];
    struct pipe_transfer *transfers[WC_FUZZ_SLOTS];
    /* Whether each transfer is the transfer helper's (texture_map) or the buffer's (buffer_map). */
    int helper[WC_FUZZ_SLOTS];
    /* The states each context made (blend, depth stencil alpha, rasterizer, sampler, vertex elements, then the six
     * stages' programs): keys of the glue, which a call may give again after their end, or to the other context. */
    void *states[2][WC_FUZZ_STATE_KINDS][WC_FUZZ_SLOTS];
    /* Keys given back, which a call gives again as Mesa never would. */
    void *stale[WC_FUZZ_SLOTS];
    /* Set when a map answered other than it was asked (wc_caller_fuzz's status 3). */
    int wrong;
};

/* The next 64 bits of the fuzzer's generator. */
static uint64_t wc_fuzz_next(struct wc_fuzz *f)
{
    uint64_t z = (f->state += 0x9e3779b97f4a7c15ull);
    z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ull;
    z = (z ^ (z >> 27)) * 0x94d049bb133111ebull;
    return z ^ (z >> 31);
}

/* A number below `bound` (none for 0). */
static unsigned wc_fuzz_below(struct wc_fuzz *f, uint64_t bound)
{
    return bound ? (unsigned)(wc_fuzz_next(f) % bound) : 0;
}

/* `bits` random bits (at most 64), as the widest number; small numbers, the edges and any bits, each as often. */
static uint64_t wc_fuzz_bits(struct wc_fuzz *f, unsigned bits)
{
    const uint64_t mask = bits >= 64 ? ~0ull : ((1ull << bits) - 1);
    switch (wc_fuzz_below(f, 4)) {
    case 0:
        return wc_fuzz_below(f, 8) & mask;
    case 1:
        return (wc_fuzz_below(f, 2) ? mask : mask >> 1) & mask;
    default:
        return wc_fuzz_next(f) & mask;
    }
}

/* A float: zero, one, a negative, a huge one, infinity, NaN, or any bits. */
static float wc_fuzz_float(struct wc_fuzz *f)
{
    union { uint32_t bits; float value; } any;
    static const float kept[] = {0.0f, 1.0f, -2.5f, 1e30f, -1e-30f};
    const unsigned pick = wc_fuzz_below(f, 8);
    if (pick < 5)
        return kept[pick];
    any.bits = pick == 5 ? 0x7f800000u : pick == 6 ? 0x7fc00001u : (uint32_t)wc_fuzz_next(f);
    return any.value;
}

/* FUZZ FILLED */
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

/* A view of filled_view's `member` (the test gives 3: its union said tex2d_from_buf while its target is a buffer), made
 * of a resource and let go of. 0 when Mesa's view holds the template whole (2 nothing made, 10 plus a check of
 * view_as_templated); all is destroyed. */
int wc_caller_mixed_view(uintptr_t address, int member)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *resource = ctx ? screen->resource_create(screen, &templat) : NULL;
    struct pipe_sampler_view view_templat;
    filled_view(&view_templat, member);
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

/* The flags of a blit, each its own bit of `filled_blit`'s `flags` (tests/served.rs's `blit_done` reads them the same
 * way), and the three sets of them the blits that reach the implementation give: each flag set in one and clear in
 * another, and no two flags alike in all three, so that a flag copied from another shows. */
#define WC_BLIT_SAMPLE0_ONLY 1u
#define WC_BLIT_SCISSOR_ENABLE 2u
#define WC_BLIT_SWIZZLE_ENABLE 4u
#define WC_BLIT_WINDOW_RECTANGLE_INCLUDE 8u
#define WC_BLIT_RENDER_CONDITION_ENABLE 16u
#define WC_BLIT_ALPHA_BLEND 32u
#define WC_BLIT_FLAGS_FIRST 25u
#define WC_BLIT_FLAGS_SECOND 42u
#define WC_BLIT_FLAGS_THIRD 52u

/* A blit to `dst` from `src`, every other field a value of its own, each flag its bit of `flags` and `rectangles` window
 * rectangles counted, all of them filled (tests/served.rs's `blit_done` states what the implementation must
 * receive). */
static void filled_blit(struct pipe_blit_info *info, struct pipe_resource *dst, struct pipe_resource *src, unsigned flags, unsigned rectangles)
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
    info->sample0_only = (flags & WC_BLIT_SAMPLE0_ONLY) != 0;
    info->scissor_enable = (flags & WC_BLIT_SCISSOR_ENABLE) != 0;
    info->scissor.minx = WC_TOP_BIT_32 + WC_PAST_16_BITS + 24;
    info->scissor.miny = WC_TOP_BIT_32 + WC_PAST_16_BITS + 25;
    info->scissor.maxx = WC_TOP_BIT_32 + WC_PAST_16_BITS + 26;
    info->scissor.maxy = WC_TOP_BIT_32 + WC_PAST_16_BITS + 27;
    info->swizzle_enable = (flags & WC_BLIT_SWIZZLE_ENABLE) != 0;
    for (unsigned i = 0; i < 4; i++)
        info->swizzle[i] = (uint8_t)(31 + i);
    info->window_rectangle_include = (flags & WC_BLIT_WINDOW_RECTANGLE_INCLUDE) != 0;
    info->num_window_rectangles = rectangles;
    for (unsigned i = 0; i < PIPE_MAX_WINDOW_RECTANGLES; i++) {
        info->window_rectangles[i].minx = WC_TOP_BIT_32 + WC_PAST_16_BITS + 40 + 4 * i;
        info->window_rectangles[i].miny = WC_TOP_BIT_32 + WC_PAST_16_BITS + 41 + 4 * i;
        info->window_rectangles[i].maxx = WC_TOP_BIT_32 + WC_PAST_16_BITS + 42 + 4 * i;
        info->window_rectangles[i].maxy = WC_TOP_BIT_32 + WC_PAST_16_BITS + 43 + 4 * i;
    }
    info->render_condition_enable = (flags & WC_BLIT_RENDER_CONDITION_ENABLE) != 0;
    info->alpha_blend = (flags & WC_BLIT_ALPHA_BLEND) != 0;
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
        filled_blit(&info, b, a, WC_BLIT_FLAGS_FIRST, PIPE_MAX_WINDOW_RECTANGLES);
        ctx->blit(ctx, &info);
        filled_blit(&info, a, b, WC_BLIT_FLAGS_SECOND, 0);
        ctx->blit(ctx, &info);
        filled_blit(&info, NULL, a, WC_BLIT_FLAGS_THIRD, 1);
        ctx->blit(ctx, &info);
        ctx->blit(ctx, NULL);
        filled_blit(&info, b, a, WC_BLIT_FLAGS_FIRST, PIPE_MAX_WINDOW_RECTANGLES + 1);
        ctx->blit(ctx, &info);
        filled_blit(&info, b, a, WC_BLIT_FLAGS_FIRST, UINT32_MAX);
        ctx->blit(ctx, &info);
        /* (Counts a copy through 16 bits, or without the top bit, would read as all of them.) */
        filled_blit(&info, b, a, WC_BLIT_FLAGS_FIRST, WC_PAST_16_BITS + PIPE_MAX_WINDOW_RECTANGLES);
        ctx->blit(ctx, &info);
        filled_blit(&info, b, a, WC_BLIT_FLAGS_FIRST, WC_TOP_BIT_32 + PIPE_MAX_WINDOW_RECTANGLES);
        ctx->blit(ctx, &info);
        filled_blit(&info, other, a, WC_BLIT_FLAGS_FIRST, 0);
        ctx->blit(ctx, &info);
        filled_blit(&info, b, other, WC_BLIT_FLAGS_FIRST, 0);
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

/* Every question an implementation answers with a flag or a number, asked `rounds` times in turn of objects of the
 * screen's own (a fence, a resource, a query counted and one only ended). Each round writes its WC_FLAGS_ASKED answers
 * to `flags` (1 for true) and its WC_NUMBERS_ASKED to `numbers`, in the order asked. 0 when every object was made, else 2;
 * every object is given back and the context and the screen are destroyed. */
#define WC_FLAGS_ASKED 6
#define WC_NUMBERS_ASKED 2
int wc_caller_questions(uintptr_t address, int rounds, uint8_t *flags, uint64_t *numbers)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *resource = screen->resource_create(screen, &templat);
    struct pipe_fence_handle *fence = NULL;
    struct pipe_query *counter = NULL, *stamp = NULL;
    int status = 0;
    if (ctx) {
        ctx->flush(ctx, &fence, 0);
        counter = ctx->create_query(ctx, PIPE_QUERY_OCCLUSION_COUNTER, 0);
        stamp = ctx->create_query(ctx, PIPE_QUERY_TIMESTAMP, 0);
    }
    if (!resource || !fence || !counter || !stamp)
        status = 2;
    for (int round = 0; !status && round < rounds; round++) {
        union pipe_query_result result;
        const bool asked[WC_FLAGS_ASKED] = {
            screen->fence_finish(screen, ctx, fence, 0),
            screen->is_format_supported(screen, PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_TEXTURE_2D, 1, 1, PIPE_BIND_SAMPLER_VIEW),
            ctx->end_query(ctx, stamp),
            ctx->generate_mipmap(ctx, resource, PIPE_FORMAT_R8G8B8A8_UNORM, 0, 1, 0, 0),
            ctx->get_query_result(ctx, counter, true, &result),
            ctx->get_query_result(ctx, stamp, true, &result),
        };
        for (int i = 0; i < WC_FLAGS_ASKED; i++)
            *flags++ = asked[i];
        const uint64_t told[WC_NUMBERS_ASKED] = {ctx->get_timestamp(ctx), ctx->get_device_reset_status(ctx)};
        for (int i = 0; i < WC_NUMBERS_ASKED; i++)
            *numbers++ = told[i];
    }
    if (counter)
        ctx->destroy_query(ctx, counter);
    if (stamp)
        ctx->destroy_query(ctx, stamp);
    if (fence)
        screen->fence_reference(screen, &fence, NULL);
    if (resource)
        resource_let_go(screen, resource);
    if (ctx)
        ctx->destroy(ctx);
    screen->destroy(screen);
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

/* The bytes of one mapping wc_caller_mappings reads (the recording implementation's MAPPED_BYTES). */
#define WC_MAPPED_BYTES 64

/* Mappings through a context of the first screen (tests/served.rs's `mappings_run`): its buffer mapped for reading and
 * writing with a box of values of its own (`filled_box` from 80), its lent bytes read into `seen` and its strides into
 * `numbers`, then written, flushed through Mesa's own transfer_flush_region with another box (from 90), written again and
 * given back; its texture mapped for writing at level 2 through Mesa's own texture_map (the transfer helper's
 * transfer_map), read into `seen` after the first and `numbers` after the first two, written and given back through
 * Mesa's own texture_unmap. Each transfer holds a reference of its resource until its unmap, and is in the screen's list
 * until then. Then as Mesa never would, each reaching nothing: a map with no transfer asked (by buffer_map and by
 * texture_map), no box or no resource, a persistent or coherent one (each asking no allocation), the second screen's
 * buffer and texture; an unmap of no
 * transfer; a flush with no box, and one whose copy C could not allocate; a transfer of the second screen's context
 * given back through the first's (then through its own), by buffer_unmap and by texture_unmap. Then C's transfer refused (the mapping made and given back at once,
 * unchanged), and the buffer left mapped at the screen's end. 0 when every object was made and every check held, else the
 * number of the first that did not; everything is let go of and both screens destroyed. */
int wc_caller_mappings(uintptr_t first, uintptr_t second, uint8_t *seen, uint64_t *numbers)
{
    struct pipe_screen *one = (struct pipe_screen *)first, *two = (struct pipe_screen *)second;
    struct pipe_context *ctx = one->context_create(one, NULL, 0);
    struct pipe_context *elsewhere = two->context_create(two, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *texture = one->resource_create(one, &templat);
    templat.target = PIPE_BUFFER;
    struct pipe_resource *buffer = one->resource_create(one, &templat);
    struct pipe_resource *other = two->resource_create(two, &templat);
    filled_resource(&templat);
    struct pipe_resource *other_texture = two->resource_create(two, &templat);
    int status = 0;
    if (!ctx || !elsewhere || !texture || !buffer || !other || !other_texture) {
        status = 1;
    } else {
        struct pipe_box box, region;
        filled_box(&box, 80);
        filled_box(&region, 90);
        const size_t held = wc_gallium_held(first);
        struct pipe_transfer *transfer = NULL;
        /* (A level of its own, past every usage given: Mesa maps a buffer at level 0, which the glue does not ask.) */
        uint8_t *bytes = ctx->buffer_map(ctx, buffer, 5, PIPE_MAP_READ_WRITE, &box, &transfer);
        if (!bytes || !transfer)
            status = 2;
        else if (transfer->resource != buffer || transfer->level != 5 || transfer->usage != PIPE_MAP_READ_WRITE || memcmp(&transfer->box, &box, sizeof box) != 0)
            status = 3;
        else if (buffer->reference.count != 2 || wc_gallium_held(first) != held + 1)
            status = 4;
        if (status == 0) {
            memcpy(seen, bytes, WC_MAPPED_BYTES);
            numbers[0] = transfer->stride;
            numbers[1] = transfer->layer_stride;
            for (unsigned i = 0; i < WC_MAPPED_BYTES; i++)
                bytes[i] = (uint8_t)(0x80 + i);
            ctx->transfer_flush_region(ctx, transfer, &region);
            /* No box, and no allocation for C's copy: each flush reaches nothing. */
            ctx->transfer_flush_region(ctx, transfer, NULL);
            wc_gallium_refuse_allocation(0);
            ctx->transfer_flush_region(ctx, transfer, &region);
            wc_gallium_refuse_allocation(-1);
            for (unsigned i = 0; i < WC_MAPPED_BYTES; i++)
                bytes[i] = (uint8_t)(0x40 + i);
            ctx->buffer_unmap(ctx, transfer);
            if (buffer->reference.count != 1 || wc_gallium_held(first) != held)
                status = 5;
        }
        transfer = NULL;
        bytes = status ? NULL : ctx->texture_map(ctx, texture, 4, PIPE_MAP_WRITE, &box, &transfer);
        if (status == 0 && (!bytes || !transfer))
            status = 6;
        else if (status == 0 && (transfer->resource != texture || transfer->level != 4 || transfer->usage != PIPE_MAP_WRITE || memcmp(&transfer->box, &box, sizeof box) != 0))
            status = 7;
        if (status == 0) {
            memcpy(seen + WC_MAPPED_BYTES, bytes, WC_MAPPED_BYTES);
            numbers[2] = transfer->stride;
            numbers[3] = transfer->layer_stride;
            for (unsigned i = 0; i < WC_MAPPED_BYTES; i++)
                bytes[i] = (uint8_t)(0x10 + i);
            ctx->texture_unmap(ctx, transfer);
            if (texture->reference.count != 1 || wc_gallium_held(first) != held)
                status = 8;
        }
        /* Each refused, mapping nothing: the transfer asked is set to none where one is asked. */
        if (status == 0 && (ctx->buffer_map(ctx, buffer, 0, PIPE_MAP_READ, &box, NULL) || ctx->texture_map(ctx, texture, 0, PIPE_MAP_READ, &box, NULL)))
            status = 9;
        /* (Neither a map with no box nor one of no resource asks an allocation.) */
        wc_gallium_refuse_allocation(0);
        transfer = (struct pipe_transfer *)&box;
        if (status == 0 && (ctx->buffer_map(ctx, buffer, 0, PIPE_MAP_READ, NULL, &transfer) || transfer))
            status = 10;
        transfer = (struct pipe_transfer *)&box;
        if (status == 0 && (ctx->buffer_map(ctx, NULL, 0, PIPE_MAP_READ, &box, &transfer) || transfer))
            status = 11;
        /* A persistent or coherent map, by buffer_map and through the transfer helper by texture_map: refused, asking
         * nothing of the implementation (Mesa is lent a copy). */
        transfer = (struct pipe_transfer *)&box;
        if (status == 0 && (ctx->buffer_map(ctx, buffer, 0, PIPE_MAP_READ | PIPE_MAP_PERSISTENT, &box, &transfer) || transfer))
            status = 24;
        transfer = (struct pipe_transfer *)&box;
        if (status == 0 && (ctx->buffer_map(ctx, buffer, 0, PIPE_MAP_WRITE | PIPE_MAP_COHERENT, &box, &transfer) || transfer))
            status = 25;
        transfer = (struct pipe_transfer *)&box;
        if (status == 0 && (ctx->texture_map(ctx, texture, 0, PIPE_MAP_READ | PIPE_MAP_PERSISTENT, &box, &transfer) || transfer))
            status = 26;
        transfer = (struct pipe_transfer *)&box;
        if (status == 0 && (ctx->texture_map(ctx, texture, 0, PIPE_MAP_WRITE | PIPE_MAP_COHERENT, &box, &transfer) || transfer))
            status = 27;
        if (status == 0 && wc_gallium_refused_count() != 0)
            status = 12;
        wc_gallium_refuse_allocation(-1);
        transfer = (struct pipe_transfer *)&box;
        if (status == 0 && (ctx->buffer_map(ctx, other, 0, PIPE_MAP_READ, &box, &transfer) || transfer))
            status = 13;
        transfer = (struct pipe_transfer *)&box;
        if (status == 0 && (ctx->texture_map(ctx, other_texture, 0, PIPE_MAP_READ, &box, &transfer) || transfer))
            status = 20;
        ctx->buffer_unmap(ctx, NULL);
        /* A transfer of the second screen's context given back through the first's: refused, it stays; then through its
         * own. */
        transfer = NULL;
        if (status == 0 && !elsewhere->buffer_map(elsewhere, other, 0, PIPE_MAP_READ, &box, &transfer))
            status = 14;
        const size_t held_elsewhere = wc_gallium_held(second);
        if (status == 0) {
            ctx->buffer_unmap(ctx, transfer);
            if (other->reference.count != 2 || wc_gallium_held(second) != held_elsewhere)
                status = 15;
            elsewhere->buffer_unmap(elsewhere, transfer);
            if (status == 0 && (other->reference.count != 1 || wc_gallium_held(second) != held_elsewhere - 1))
                status = 16;
        }
        /* The same through the transfer helper: a texture's transfer of the second screen's context given back through the
         * first's texture_unmap, refused, then through its own. */
        transfer = NULL;
        if (status == 0 && !elsewhere->texture_map(elsewhere, other_texture, 1, PIPE_MAP_READ, &box, &transfer))
            status = 21;
        if (status == 0) {
            ctx->texture_unmap(ctx, transfer);
            if (other_texture->reference.count != 2 || wc_gallium_held(second) != held_elsewhere)
                status = 22;
            elsewhere->texture_unmap(elsewhere, transfer);
            if (status == 0 && (other_texture->reference.count != 1 || wc_gallium_held(second) != held_elsewhere - 1))
                status = 23;
        }
        /* C's transfer refused: the implementation's mapping given back at once, unchanged. */
        wc_gallium_refuse_allocation(0);
        transfer = (struct pipe_transfer *)&box;
        if (status == 0 && (ctx->buffer_map(ctx, buffer, 0, PIPE_MAP_READ, &box, &transfer) || transfer))
            status = 17;
        wc_gallium_refuse_allocation(-1);
        if (status == 0 && (buffer->reference.count != 1 || wc_gallium_held(first) != held))
            status = 18;
        /* Left mapped: the screen's end frees the transfer. */
        transfer = NULL;
        if (status == 0 && !ctx->buffer_map(ctx, buffer, 0, PIPE_MAP_WRITE, &box, &transfer))
            status = 19;
    }
    if (other_texture)
        resource_let_go(two, other_texture);
    if (other)
        resource_let_go(two, other);
    if (buffer)
        resource_let_go(one, buffer);
    if (texture)
        resource_let_go(one, texture);
    if (elsewhere)
        elsewhere->destroy(elsewhere);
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

/* How many programs made here (wc_caller_program) are not yet freed. */
static atomic_int wc_caller_programs;
static void wc_caller_program_freed(void *program)
{
    atomic_fetch_sub(&wc_caller_programs, 1);
}

int wc_caller_programs_left(void)
{
    return atomic_load(&wc_caller_programs);
}

/* 1 when a program made here was not freed, or memory nothing reaches is left now (LeakSanitizer's report printed), 0
 * when neither is: a program is told in every build, other memory in one with LeakSanitizer. */
int wc_caller_leaks_now(void)
{
    return wc_caller_programs_left() || (__lsan_do_recoverable_leak_check && __lsan_do_recoverable_leak_check()) ? 1 : 0;
}

/* Whether this build checks for leaks (LeakSanitizer's check is linked): 1, else 0. */
int wc_caller_leaks_checked(void)
{
    return __lsan_do_recoverable_leak_check ? 1 : 0;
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
 * filled by u_init_pipe_screen_caps as a driver accelerated by hardware fills it (accel 1), with the two flags the glue
 * cannot serve false: Mesa is lent a copy of a mapping's bytes, so no mapping is persistent or coherent, and client
 * memory as a vertex buffer is not carried. 0 when every byte of the two `caps` is equal, else 2 plus the offset of the first
 * that differs; the served screen is destroyed. */
int wc_caller_caps(uintptr_t address)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_screen *reference = calloc(1, sizeof *reference);
    if (!reference)
        return 1;
    memcpy((void *)reference->shader_caps, screen->shader_caps, sizeof screen->shader_caps);
    u_init_pipe_screen_caps(reference, 1);
    /* (Mesa declares the screen's caps const: a driver writes them while it makes its screen, as here.) */
    ((struct pipe_caps *)&reference->caps)->buffer_map_persistent_coherent = false;
    ((struct pipe_caps *)&reference->caps)->user_vertex_buffers = false;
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

/* CAPS FILLED */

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

/* PROGRAMS FILLED */

/* A program of the stage `stage` (a mesa_shader_stage) as st/mesa gives a driver one: a nir_shader of its own, with no
 * parent, as an address. It is counted until it is freed. */
uintptr_t wc_caller_program(int32_t stage)
{
    static const nir_shader_compiler_options options;
    nir_shader *program = nir_shader_create(NULL, (mesa_shader_stage)stage, &options);
    ralloc_set_destructor(program, wc_caller_program_freed);
    atomic_fetch_add(&wc_caller_programs, 1);
    return (uintptr_t)program;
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

/* A buffer's mapping: the key the stub hands out, and the bytes it lends. */
#define WC_STUB_MAPPING 0x54
static const uint8_t wc_stub_mapped[4] = {61, 62, 63, 64};
/* Whether the stub refuses to copy a mapping's bytes (as Rust does for a key it does not hold). */
static int wc_stub_refuses_bytes;

static struct wc_lent wc_stub_buffer_map(uintptr_t screen, uintptr_t context, uintptr_t resource, uint32_t level, uint32_t usage, struct wc_flat_pipe_box box)
{
    (void)screen, (void)context, (void)resource, (void)level, (void)usage, (void)box;
    return (struct wc_lent){.key = WC_STUB_MAPPING, .length = sizeof wc_stub_mapped};
}

static uint8_t wc_stub_mapped_bytes(uintptr_t screen, uintptr_t context, uintptr_t mapping, uint8_t *bytes, uintptr_t length)
{
    (void)screen, (void)context, (void)mapping;
    if (!bytes || length != sizeof wc_stub_mapped || wc_stub_refuses_bytes)
        return 0;
    memcpy(bytes, wc_stub_mapped, sizeof wc_stub_mapped);
    return 1;
}

/* An unmap notes what serve.c passed and answers that the key was not held, so C keeps the transfer (and the client's
 * memory the case reads after the call) until the screen's end. */
static uint8_t wc_stub_buffer_unmap(uintptr_t screen, uintptr_t context, uintptr_t mapping, const uint8_t *written, uintptr_t length)
{
    (void)screen, (void)context, (void)mapping;
    wc_stub_scribble();
    wc_see_bytes(written, length);
    return 0;
}

static void wc_stub_transfer_flush_region(uintptr_t screen, uintptr_t context, uintptr_t mapping, const uint8_t *written, uintptr_t length, struct wc_flat_pipe_box box)
{
    (void)screen, (void)context, (void)mapping, (void)box;
    wc_stub_scribble();
    wc_see_bytes(written, length);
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
    .buffer_map = wc_stub_buffer_map,
    .transfer_map = wc_stub_buffer_map,
    .mapped_bytes = wc_stub_mapped_bytes,
    .buffer_unmap = wc_stub_buffer_unmap,
    .transfer_unmap = wc_stub_buffer_unmap,
    .transfer_flush_region = wc_stub_transfer_flush_region,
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
 * the context, 3 the resource not made; 4 no such case; 5 not one copy entry; 6 the client's memory not changed; 7 the
 * buffer's mapping not made; 8 a mapping lent whose bytes the table did not copy. */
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
    case 14:
    case 15:
    case 17: {
        /* A buffer's lent bytes written, then flushed (14) or given back (15); a texture's mapped through the transfer
         * helper, written and given back through it (17). The lent bytes are the client's memory. */
        const struct pipe_box box = {.x = 0, .width = 4, .y = 0, .height = 1, .z = 0, .depth = 1};
        struct pipe_transfer *transfer = NULL;
        uint8_t *bytes = which == 17 ? ctx->texture_map(ctx, resource, 0, PIPE_MAP_WRITE, &box, &transfer) : ctx->buffer_map(ctx, resource, 0, PIPE_MAP_WRITE, &box, &transfer);
        if (!bytes || !transfer) {
            status = 7;
            break;
        }
        for (uint8_t i = 0; i < sizeof wc_stub_mapped; i++)
            bytes[i] = (uint8_t)((which == 14 ? 71 : which == 15 ? 81 : 91) + i);
        wc_scribble_range(0, bytes, sizeof wc_stub_mapped);
        if (which == 14)
            ctx->transfer_flush_region(ctx, transfer, &box);
        else if (which == 15)
            ctx->buffer_unmap(ctx, transfer);
        else
            ctx->texture_unmap(ctx, transfer);
        status = wc_copy_checked();
        break;
    }
    case 16: {
        /* A mapping whose bytes Rust does not copy (the key not held there): nothing lent, no transfer given back. */
        const struct pipe_box box = {.x = 0, .width = 4, .y = 0, .height = 1, .z = 0, .depth = 1};
        struct pipe_transfer *transfer = (struct pipe_transfer *)&box;
        wc_stub_refuses_bytes = 1;
        const void *bytes = ctx->buffer_map(ctx, resource, 0, PIPE_MAP_WRITE, &box, &transfer);
        wc_stub_refuses_bytes = 0;
        status = bytes || transfer ? 8 : 0;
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

/* FLAT FILLED */

/* ---- The fuzzer: every served pointer called at random, as Mesa calls it and as it never would. ---- */

/* A slot of the fuzzer's, at random. */
#define WC_FUZZ_SLOT(f) wc_fuzz_below((f), WC_FUZZ_SLOTS)

/* One of the two contexts; the second only where `either`. */
static struct pipe_context *wc_fuzz_ctx(struct wc_fuzz *f, int either)
{
    return f->ctx[either ? wc_fuzz_below(f, 2) : 0];
}

/* A resource the fuzzer holds, or none (a slot left empty). */
static struct pipe_resource *wc_fuzz_resource(struct wc_fuzz *f)
{
    return f->resources[WC_FUZZ_SLOT(f)];
}

/* One of Mesa's references of a resource let go of, as pipe_resource_reference does. */
static void wc_fuzz_resource_let_go(struct wc_fuzz *f, struct pipe_resource **slot)
{
    if (*slot)
        resource_let_go(f->screen, *slot);
    *slot = NULL;
}

/* A state key to give a binder or a deleter: mostly one the context made, else none, another context's, one given back
 * already, or one never handed out (each refused by the glue as Mesa never gives them). */
static void *wc_fuzz_key(struct wc_fuzz *f, int which, int context)
{
    switch (wc_fuzz_below(f, 10)) {
    case 0:
        return NULL;
    case 1:
        return f->states[!context][which][WC_FUZZ_SLOT(f)];
    case 2:
        return f->stale[WC_FUZZ_SLOT(f)];
    case 3:
        return WC_NEVER_HANDED_OUT;
    default:
        return f->states[context][which][WC_FUZZ_SLOT(f)];
    }
}

/* A state made into a slot of the context's: the slot's earlier state given back first. */
static void wc_fuzz_keep_state(struct wc_fuzz *f, int which, int context, void *made, void (*delete)(struct pipe_context *, void *))
{
    const unsigned slot = WC_FUZZ_SLOT(f);
    void *earlier = f->states[context][which][slot];
    if (earlier) {
        delete(f->ctx[context], earlier);
        f->stale[WC_FUZZ_SLOT(f)] = earlier;
    }
    f->states[context][which][slot] = made;
}

static void wc_fuzz_delete_program(struct pipe_context *ctx, void *state, int which)
{
    wc_caller_program_delete((uintptr_t)ctx, which, (uintptr_t)state);
}

/* The deleter of each state kind (programs by wc_caller_program_delete). */
static void wc_fuzz_delete(struct wc_fuzz *f, int which, int context, void *state)
{
    struct pipe_context *ctx = f->ctx[context];
    switch (which) {
    case 0:
        ctx->delete_blend_state(ctx, state);
        break;
    case 1:
        ctx->delete_depth_stencil_alpha_state(ctx, state);
        break;
    case 2:
        ctx->delete_rasterizer_state(ctx, state);
        break;
    case 3:
        ctx->delete_sampler_state(ctx, state);
        break;
    case 4:
        ctx->delete_vertex_elements_state(ctx, state);
        break;
    default:
        wc_fuzz_delete_program(ctx, state, which - 5);
        break;
    }
}

/* Every state of a context given back, its slots emptied (before the context's end, as st/mesa does). */
static void wc_fuzz_states_given_back(struct wc_fuzz *f, int context)
{
    for (int which = 0; which < WC_FUZZ_STATE_KINDS; which++) {
        for (unsigned slot = 0; slot < WC_FUZZ_SLOTS; slot++) {
            void *state = f->states[context][which][slot];
            f->states[context][which][slot] = NULL;
            if (state)
                wc_fuzz_delete(f, which, context, state);
        }
    }
}

/* A box: mostly small and inside a resource, sometimes any numbers. */
static void wc_fuzz_box(struct wc_fuzz *f, struct pipe_box *box)
{
    if (wc_fuzz_below(f, 4) == 0) {
        wc_fuzz_pipe_box(f, box);
        return;
    }
    memset(box, 0, sizeof *box);
    box->x = (int32_t)wc_fuzz_below(f, 8);
    box->y = (int32_t)wc_fuzz_below(f, 8);
    box->width = (int32_t)wc_fuzz_below(f, 64);
    box->height = (int32_t)wc_fuzz_below(f, 4) + 1;
    box->depth = 1;
}

/* A slot's transfer given back through the pointer that made it (or none). */
static void wc_fuzz_unmap(struct wc_fuzz *f, unsigned slot)
{
    struct pipe_transfer *transfer = f->transfers[slot];
    f->transfers[slot] = NULL;
    if (!transfer)
        return;
    if (f->helper[slot])
        f->ctx[0]->texture_unmap(f->ctx[0], transfer);
    else
        f->ctx[0]->buffer_unmap(f->ctx[0], transfer);
}

/* A program of a stage made by its maker `which` (0 to 5) through a context: NIR mostly, sometimes another form or no
 * structure, whose program the fuzzer gives back itself (the glue takes only NIR). */
static void wc_fuzz_program(struct wc_fuzz *f, int which)
{
    static const int32_t stages[] = {MESA_SHADER_VERTEX, MESA_SHADER_FRAGMENT, MESA_SHADER_GEOMETRY, MESA_SHADER_TESS_CTRL, MESA_SHADER_TESS_EVAL, MESA_SHADER_COMPUTE};
    const int context = (int)wc_fuzz_below(f, 2);
    const int given = wc_fuzz_below(f, 8) != 0;
    const uint32_t form = wc_fuzz_below(f, 8) ? PIPE_SHADER_IR_NIR : (uint32_t)wc_fuzz_bits(f, 32);
    const uintptr_t program = wc_caller_program(stages[which]);
    const uintptr_t made = wc_caller_program_create((uintptr_t)f->ctx[context], which, given, form, program, (int)wc_fuzz_below(f, 3), wc_fuzz_below(f, PIPE_MAX_SO_OUTPUTS + 2));
    if (!given || form != PIPE_SHADER_IR_NIR)
        wc_caller_program_free(program);
    if (made) {
        const unsigned slot = WC_FUZZ_SLOT(f);
        void *earlier = f->states[context][5 + which][slot];
        if (earlier) {
            wc_fuzz_delete(f, 5 + which, context, earlier);
            f->stale[WC_FUZZ_SLOT(f)] = earlier;
        }
        f->states[context][5 + which][slot] = (void *)made;
    }
}

/* The number of calls the fuzzer has: each case of wc_fuzz_call. */
#define WC_FUZZ_CALLS 64

/* One call of the fuzzer's, the case `which`. */
static void wc_fuzz_call(struct wc_fuzz *f, unsigned which)
{
    const int context = (int)wc_fuzz_below(f, 2);
    struct pipe_context *ctx = f->ctx[context];
    struct pipe_screen *screen = f->screen;
    switch (which) {
    case 0: {
        /* A resource made into a slot (a buffer or a texture, small), the slot's earlier one let go of. */
        struct pipe_resource templat;
        filled_resource(&templat);
        templat.target = wc_fuzz_below(f, 4) ? (wc_fuzz_below(f, 2) ? PIPE_BUFFER : PIPE_TEXTURE_2D) : (enum pipe_texture_target)wc_fuzz_below(f, PIPE_MAX_TEXTURE_TYPES + 2);
        templat.width0 = wc_fuzz_below(f, 4) ? wc_fuzz_below(f, 256) + 1 : (uint32_t)wc_fuzz_bits(f, 32);
        templat.height0 = (uint16_t)(wc_fuzz_below(f, 8) + 1);
        templat.depth0 = 1;
        templat.array_size = 1;
        templat.last_level = (uint8_t)wc_fuzz_below(f, 3);
        templat.bind = (unsigned)wc_fuzz_bits(f, 32);
        /* A format of Mesa's mostly, else filled_resource's own, past them. */
        if (wc_fuzz_below(f, 4))
            templat.format = (enum pipe_format)wc_fuzz_below(f, PIPE_FORMAT_COUNT);
        const unsigned slot = WC_FUZZ_SLOT(f);
        struct pipe_resource *made = screen->resource_create(screen, wc_fuzz_below(f, 16) ? &templat : NULL);
        wc_fuzz_resource_let_go(f, &f->resources[slot]);
        f->resources[slot] = made;
        break;
    }
    case 1: {
        /* A slot's resource let go of through a context (resource_release) or as pipe_resource_reference does. */
        const unsigned slot = WC_FUZZ_SLOT(f);
        struct pipe_resource *resource = f->resources[slot];
        f->resources[slot] = NULL;
        if (resource && wc_fuzz_below(f, 2))
            f->ctx[0]->resource_release(f->ctx[0], resource);
        else if (resource)
            resource_let_go(screen, resource);
        else
            f->ctx[0]->resource_release(f->ctx[0], NULL);
        break;
    }
    case 2: {
        struct pipe_blend_state state;
        wc_fuzz_pipe_blend_state(f, &state);
        void *made = ctx->create_blend_state(ctx, wc_fuzz_below(f, 16) ? &state : NULL);
        if (made)
            wc_fuzz_keep_state(f, 0, context, made, ctx->delete_blend_state);
        break;
    }
    case 3:
        ctx->bind_blend_state(ctx, wc_fuzz_key(f, 0, context));
        break;
    case 4: {
        struct pipe_depth_stencil_alpha_state state;
        wc_fuzz_pipe_depth_stencil_alpha_state(f, &state);
        void *made = ctx->create_depth_stencil_alpha_state(ctx, wc_fuzz_below(f, 16) ? &state : NULL);
        if (made)
            wc_fuzz_keep_state(f, 1, context, made, ctx->delete_depth_stencil_alpha_state);
        break;
    }
    case 5:
        ctx->bind_depth_stencil_alpha_state(ctx, wc_fuzz_key(f, 1, context));
        break;
    case 6: {
        struct pipe_rasterizer_state state;
        wc_fuzz_pipe_rasterizer_state(f, &state);
        void *made = ctx->create_rasterizer_state(ctx, wc_fuzz_below(f, 16) ? &state : NULL);
        if (made)
            wc_fuzz_keep_state(f, 2, context, made, ctx->delete_rasterizer_state);
        break;
    }
    case 7:
        ctx->bind_rasterizer_state(ctx, wc_fuzz_key(f, 2, context));
        break;
    case 8: {
        struct pipe_sampler_state state;
        wc_fuzz_pipe_sampler_state(f, &state);
        void *made = ctx->create_sampler_state(ctx, wc_fuzz_below(f, 16) ? &state : NULL);
        if (made)
            wc_fuzz_keep_state(f, 3, context, made, ctx->delete_sampler_state);
        break;
    }
    case 9: {
        /* Samplers bound: a list of keys up to one past the bound, at a slot up to past it. */
        void *states[PIPE_MAX_SAMPLERS + 2];
        const unsigned count = wc_fuzz_below(f, PIPE_MAX_SAMPLERS + 2);
        for (unsigned i = 0; i < count; i++)
            states[i] = wc_fuzz_key(f, 3, context);
        ctx->bind_sampler_states(ctx, (mesa_shader_stage)wc_fuzz_below(f, MESA_SHADER_STAGES + 1), wc_fuzz_below(f, PIPE_MAX_SAMPLERS + 2), count, wc_fuzz_below(f, 16) ? states : NULL);
        break;
    }
    case 10: {
        struct pipe_vertex_element elements[PIPE_MAX_ATTRIBS + 1];
        const unsigned count = wc_fuzz_below(f, PIPE_MAX_ATTRIBS + 2);
        for (unsigned i = 0; i < count; i++)
            wc_fuzz_pipe_vertex_element(f, &elements[i]);
        void *made = ctx->create_vertex_elements_state(ctx, count, wc_fuzz_below(f, 16) ? elements : NULL);
        if (made)
            wc_fuzz_keep_state(f, 4, context, made, ctx->delete_vertex_elements_state);
        break;
    }
    case 11:
        ctx->bind_vertex_elements_state(ctx, wc_fuzz_key(f, 4, context));
        break;
    case 12: {
        /* A state of any kind given back from a slot (refused and kept by the glue when it is not the context's). */
        const int kind = (int)wc_fuzz_below(f, WC_FUZZ_STATE_KINDS);
        const unsigned slot = WC_FUZZ_SLOT(f);
        void *state = f->states[context][kind][slot];
        f->states[context][kind][slot] = NULL;
        if (state) {
            wc_fuzz_delete(f, kind, context, state);
            f->stale[WC_FUZZ_SLOT(f)] = state;
        } else {
            wc_fuzz_delete(f, kind, context, wc_fuzz_key(f, kind, context));
        }
        break;
    }
    case 13: {
        struct pipe_blend_color color;
        wc_fuzz_pipe_blend_color(f, &color);
        ctx->set_blend_color(ctx, wc_fuzz_below(f, 16) ? &color : NULL);
        break;
    }
    case 14: {
        struct pipe_stencil_ref ref;
        wc_fuzz_pipe_stencil_ref(f, &ref);
        ctx->set_stencil_ref(ctx, ref);
        break;
    }
    case 15: {
        struct pipe_clip_state clip;
        wc_fuzz_pipe_clip_state(f, &clip);
        ctx->set_clip_state(ctx, wc_fuzz_below(f, 16) ? &clip : NULL);
        break;
    }
    case 16: {
        struct pipe_poly_stipple stipple;
        wc_fuzz_pipe_poly_stipple(f, &stipple);
        ctx->set_polygon_stipple(ctx, wc_fuzz_below(f, 16) ? &stipple : NULL);
        break;
    }
    case 17: {
        struct pipe_scissor_state scissors[PIPE_MAX_VIEWPORTS + 2];
        const unsigned count = wc_fuzz_below(f, PIPE_MAX_VIEWPORTS + 2);
        for (unsigned i = 0; i < count; i++)
            wc_fuzz_pipe_scissor_state(f, &scissors[i]);
        ctx->set_scissor_states(ctx, wc_fuzz_below(f, PIPE_MAX_VIEWPORTS + 2), count, wc_fuzz_below(f, 16) ? scissors : NULL);
        break;
    }
    case 18: {
        struct pipe_viewport_state viewports[PIPE_MAX_VIEWPORTS + 2];
        const unsigned count = wc_fuzz_below(f, PIPE_MAX_VIEWPORTS + 2);
        for (unsigned i = 0; i < count; i++)
            wc_fuzz_pipe_viewport_state(f, &viewports[i]);
        ctx->set_viewport_states(ctx, wc_fuzz_below(f, PIPE_MAX_VIEWPORTS + 2), count, wc_fuzz_below(f, 16) ? viewports : NULL);
        break;
    }
    case 19:
        ctx->set_sample_mask(ctx, (unsigned)wc_fuzz_bits(f, 32));
        break;
    case 20:
        ctx->set_patch_vertices(ctx, (uint8_t)wc_fuzz_bits(f, 8));
        break;
    case 21:
        ctx->set_active_query_state(ctx, wc_fuzz_below(f, 2));
        break;
    case 22:
        ctx->texture_barrier(ctx, (unsigned)wc_fuzz_bits(f, 32));
        break;
    case 23:
        ctx->memory_barrier(ctx, (unsigned)wc_fuzz_bits(f, 32));
        break;
    case 24:
        (void)ctx->get_device_reset_status(ctx);
        (void)ctx->get_timestamp(ctx);
        break;
    case 25:
        (void)screen->is_format_supported(screen, (enum pipe_format)wc_fuzz_bits(f, 32), (enum pipe_texture_target)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32));
        (void)screen->get_name(screen);
        (void)screen->get_vendor(screen);
        (void)screen->get_device_vendor(screen);
        break;
    case 26: {
        /* A view made into a slot of a resource held (or none), the slot's earlier view let go of. */
        struct pipe_sampler_view templat;
        filled_view(&templat, (int)wc_fuzz_below(f, 3));
        templat.format = (enum pipe_format)wc_fuzz_bits(f, 16);
        struct pipe_resource *resource = wc_fuzz_resource(f);
        struct pipe_sampler_view *made = f->ctx[0]->create_sampler_view(f->ctx[0], resource, wc_fuzz_below(f, 16) ? &templat : NULL);
        const unsigned slot = WC_FUZZ_SLOT(f);
        if (f->views[slot])
            view_let_go(f->ctx[0], f->views[slot]);
        f->views[slot] = made;
        break;
    }
    case 27: {
        /* A view let go of through the context (sampler_view_release) or as pipe_sampler_view_reference does. */
        const unsigned slot = WC_FUZZ_SLOT(f);
        struct pipe_sampler_view *view = f->views[slot];
        f->views[slot] = NULL;
        if (view && wc_fuzz_below(f, 2))
            f->ctx[0]->sampler_view_release(f->ctx[0], view);
        else if (view)
            view_let_go(f->ctx[0], view);
        else
            f->ctx[0]->sampler_view_release(f->ctx[0], NULL);
        break;
    }
    case 28: {
        struct pipe_sampler_view *views[PIPE_MAX_SHADER_SAMPLER_VIEWS + 2];
        const unsigned count = wc_fuzz_below(f, 8) ? wc_fuzz_below(f, 8) : wc_fuzz_below(f, PIPE_MAX_SHADER_SAMPLER_VIEWS + 2);
        for (unsigned i = 0; i < count; i++)
            views[i] = f->views[WC_FUZZ_SLOT(f)];
        f->ctx[0]->set_sampler_views(f->ctx[0], (mesa_shader_stage)wc_fuzz_below(f, MESA_SHADER_STAGES + 1), wc_fuzz_below(f, 4) ? wc_fuzz_below(f, 8) : (unsigned)wc_fuzz_bits(f, 32), count, wc_fuzz_below(f, 4) ? wc_fuzz_below(f, 4) : (unsigned)wc_fuzz_bits(f, 32), wc_fuzz_below(f, 16) ? views : NULL);
        break;
    }
    case 29: {
        struct pipe_framebuffer_state framebuffer;
        filled_framebuffer(&framebuffer, wc_fuzz_resource(f), wc_fuzz_resource(f), wc_fuzz_below(f, 2), wc_fuzz_below(f, 2));
        if (wc_fuzz_below(f, 4) == 0)
            framebuffer.nr_cbufs = (uint8_t)wc_fuzz_below(f, PIPE_MAX_COLOR_BUFS + 1);
        f->ctx[0]->set_framebuffer_state(f->ctx[0], wc_fuzz_below(f, 16) ? &framebuffer : NULL);
        break;
    }
    case 30:
    case 31:
    case 32:
    case 33:
    case 34:
    case 35:
        wc_fuzz_program(f, (int)which - 30);
        break;
    case 36: {
        /* A program bound by its binder (any of the six). */
        const int stage = (int)wc_fuzz_below(f, 6);
        wc_caller_program_bind((uintptr_t)ctx, stage, (uintptr_t)wc_fuzz_key(f, 5 + stage, context));
        break;
    }
    case 37: {
        /* A stream output target made into a slot on a resource held (or none), the slot's earlier one let go of. */
        struct pipe_stream_output_target *made = f->ctx[0]->create_stream_output_target(f->ctx[0], wc_fuzz_resource(f), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32));
        const unsigned slot = WC_FUZZ_SLOT(f);
        if (f->targets[slot])
            wc_caller_target_let_go((uintptr_t)f->ctx[0], (uintptr_t)f->targets[slot]);
        f->targets[slot] = made;
        break;
    }
    case 38: {
        uintptr_t targets[PIPE_MAX_SO_BUFFERS + 2];
        uint32_t offsets[PIPE_MAX_SO_BUFFERS + 2];
        const unsigned count = wc_fuzz_below(f, PIPE_MAX_SO_BUFFERS + 2);
        for (unsigned i = 0; i < count; i++) {
            targets[i] = (uintptr_t)f->targets[WC_FUZZ_SLOT(f)];
            offsets[i] = (uint32_t)wc_fuzz_bits(f, 32);
        }
        wc_caller_targets((uintptr_t)f->ctx[0], count, targets, wc_fuzz_below(f, 16) != 0, offsets, wc_fuzz_below(f, 2), (uint32_t)wc_fuzz_bits(f, 32));
        break;
    }
    case 39: {
        /* A draw: a list of draws, the indices a buffer held, client memory or none, and an indirect draw or not. */
        struct pipe_draw_start_count_bias draws[4];
        uint8_t user[64];
        const unsigned count = wc_fuzz_below(f, 5);
        for (unsigned i = 0; i < count; i++) {
            draws[i].start = wc_fuzz_below(f, 4) ? wc_fuzz_below(f, 8) : (unsigned)wc_fuzz_bits(f, 32);
            draws[i].count = wc_fuzz_below(f, 4) ? wc_fuzz_below(f, 8) : (unsigned)wc_fuzz_bits(f, 32);
            draws[i].index_bias = (int)wc_fuzz_bits(f, 32);
        }
        for (unsigned i = 0; i < sizeof user; i++)
            user[i] = (uint8_t)wc_fuzz_next(f);
        struct wc_caller_draw draw;
        memset(&draw, 0, sizeof draw);
        draw.info_given = wc_fuzz_below(f, 16) != 0;
        draw.mode = (uint32_t)wc_fuzz_below(f, 20);
        static const uint32_t index_sizes[] = {0, 1, 2, 4};
        draw.index_size = wc_fuzz_below(f, 8) ? index_sizes[wc_fuzz_below(f, 4)] : (uint32_t)wc_fuzz_bits(f, 16);
        draw.primitive_restart = wc_fuzz_below(f, 2);
        /* Client indices only within the bytes given: each draw then counts at most 8 from at most 8 (64 bytes of 4). */
        draw.has_user_indices = draw.index_size && draw.index_size <= 4 && wc_fuzz_below(f, 2);
        for (unsigned i = 0; draw.has_user_indices && i < count; i++) {
            draws[i].start = wc_fuzz_below(f, 8);
            draws[i].count = wc_fuzz_below(f, 8);
        }
        draw.index_bounds_valid = wc_fuzz_below(f, 2);
        draw.increment_draw_id = wc_fuzz_below(f, 2);
        draw.index_bias_varies = wc_fuzz_below(f, 2);
        draw.was_line_loop = wc_fuzz_below(f, 2);
        draw.start_instance = (uint32_t)wc_fuzz_bits(f, 32);
        draw.instance_count = (uint32_t)wc_fuzz_bits(f, 32);
        draw.restart_index = (uint32_t)wc_fuzz_bits(f, 32);
        draw.min_index = (uint32_t)wc_fuzz_bits(f, 32);
        draw.max_index = (uint32_t)wc_fuzz_bits(f, 32);
        draw.drawid_offset = (uint32_t)wc_fuzz_bits(f, 32);
        draw.num_draws = count;
        draw.index = draw.has_user_indices ? (uintptr_t)user : (uintptr_t)wc_fuzz_resource(f);
        draw.draws = count || wc_fuzz_below(f, 2) ? (uintptr_t)draws : 0;
        draw.indirect_given = wc_fuzz_below(f, 4) == 0;
        draw.offset = (uint32_t)wc_fuzz_bits(f, 32);
        draw.stride = (uint32_t)wc_fuzz_bits(f, 32);
        draw.draw_count = (uint32_t)wc_fuzz_bits(f, 32);
        draw.indirect_draw_count_offset = (uint32_t)wc_fuzz_bits(f, 32);
        draw.buffer = (uintptr_t)wc_fuzz_resource(f);
        draw.indirect_draw_count = (uintptr_t)wc_fuzz_resource(f);
        draw.count_from_stream_output = (uintptr_t)f->targets[WC_FUZZ_SLOT(f)];
        wc_caller_draw((uintptr_t)f->ctx[0], &draw);
        break;
    }
    case 40: {
        struct pipe_blit_info info;
        filled_blit(&info, wc_fuzz_resource(f), wc_fuzz_resource(f), (unsigned)wc_fuzz_bits(f, 6), (unsigned)wc_fuzz_bits(f, 4));
        f->ctx[0]->blit(f->ctx[0], wc_fuzz_below(f, 16) ? &info : NULL);
        break;
    }
    case 41: {
        struct pipe_box box;
        wc_fuzz_box(f, &box);
        f->ctx[0]->resource_copy_region(f->ctx[0], wc_fuzz_resource(f), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), wc_fuzz_resource(f), (unsigned)wc_fuzz_bits(f, 32), wc_fuzz_below(f, 16) ? &box : NULL);
        f->ctx[0]->flush_resource(f->ctx[0], wc_fuzz_resource(f));
        break;
    }
    case 42: {
        /* Data written into a buffer: at most the bytes the fuzzer holds, any offset. */
        uint8_t data[64];
        for (unsigned i = 0; i < sizeof data; i++)
            data[i] = (uint8_t)wc_fuzz_next(f);
        f->ctx[0]->buffer_subdata(f->ctx[0], wc_fuzz_resource(f), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), wc_fuzz_below(f, sizeof data + 1), wc_fuzz_below(f, 16) ? data : NULL);
        break;
    }
    case 43: {
        /* Data written into a texture: a box of at most 4 by 4 by 1 pixels (or blocks) of at most 32 bytes, the strides to
         * match, and the bytes the fuzzer holds of that much. */
        uint8_t data[4 * 4 * 32];
        for (unsigned i = 0; i < sizeof data; i++)
            data[i] = (uint8_t)wc_fuzz_next(f);
        struct pipe_box box;
        memset(&box, 0, sizeof box);
        box.width = (int32_t)wc_fuzz_below(f, 5);
        box.height = (int32_t)wc_fuzz_below(f, 5);
        box.depth = (int16_t)wc_fuzz_below(f, 2);
        f->ctx[0]->texture_subdata(f->ctx[0], wc_fuzz_resource(f), wc_fuzz_below(f, 4), (unsigned)wc_fuzz_bits(f, 32), wc_fuzz_below(f, 16) ? &box : NULL, wc_fuzz_below(f, 16) ? data : NULL, 4 * 32, sizeof data);
        break;
    }
    case 44: {
        /* A query made into a slot: one begun and ended (occlusion), one only ended (timestamp, GPU finished), or any type. */
        static const unsigned types[] = {PIPE_QUERY_OCCLUSION_COUNTER, PIPE_QUERY_TIMESTAMP, PIPE_QUERY_GPU_FINISHED};
        const unsigned type = wc_fuzz_below(f, 8) ? types[wc_fuzz_below(f, 3)] : (unsigned)wc_fuzz_bits(f, 32);
        struct pipe_query *made = f->ctx[0]->create_query(f->ctx[0], type, (unsigned)wc_fuzz_bits(f, 32));
        const unsigned slot = WC_FUZZ_SLOT(f);
        if (f->queries[slot])
            f->ctx[0]->destroy_query(f->ctx[0], f->queries[slot]);
        f->queries[slot] = made;
        break;
    }
    case 45:
        (void)f->ctx[0]->begin_query(f->ctx[0], f->queries[WC_FUZZ_SLOT(f)]);
        break;
    case 46:
        (void)f->ctx[0]->end_query(f->ctx[0], f->queries[WC_FUZZ_SLOT(f)]);
        break;
    case 47: {
        union pipe_query_result result;
        (void)f->ctx[0]->get_query_result(f->ctx[0], f->queries[WC_FUZZ_SLOT(f)], wc_fuzz_below(f, 2), wc_fuzz_below(f, 16) ? &result : NULL);
        break;
    }
    case 48:
        f->ctx[0]->render_condition(f->ctx[0], f->queries[WC_FUZZ_SLOT(f)], wc_fuzz_below(f, 2), (enum pipe_render_cond_flag)wc_fuzz_bits(f, 32));
        break;
    case 49: {
        const unsigned slot = WC_FUZZ_SLOT(f);
        struct pipe_query *query = f->queries[slot];
        f->queries[slot] = NULL;
        if (query)
            f->ctx[0]->destroy_query(f->ctx[0], query);
        break;
    }
    case 50: {
        /* A flush, its fence into a slot (the slot's earlier one let go of first), or no fence asked. */
        const unsigned slot = WC_FUZZ_SLOT(f);
        screen->fence_reference(screen, &f->fences[slot], NULL);
        f->ctx[0]->flush(f->ctx[0], wc_fuzz_below(f, 2) ? &f->fences[slot] : NULL, (unsigned)wc_fuzz_bits(f, 32));
        break;
    }
    case 51: {
        /* A fence waited on, through the context or none; another reference of it kept in another slot. */
        const unsigned slot = WC_FUZZ_SLOT(f), other = WC_FUZZ_SLOT(f);
        (void)screen->fence_finish(screen, wc_fuzz_below(f, 2) ? f->ctx[0] : NULL, f->fences[slot], wc_fuzz_below(f, 2) ? 0 : (uint64_t)wc_fuzz_bits(f, 64));
        if (other != slot)
            screen->fence_reference(screen, &f->fences[other], f->fences[slot]);
        break;
    }
    case 52: {
        struct pipe_box boxes[2];
        wc_fuzz_box(f, &boxes[0]);
        wc_fuzz_box(f, &boxes[1]);
        const unsigned count = wc_fuzz_below(f, 3);
        screen->flush_frontbuffer(screen, wc_fuzz_below(f, 2) ? f->ctx[0] : NULL, wc_fuzz_resource(f), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), (void *)(uintptr_t)wc_fuzz_next(f), count, count ? boxes : NULL);
        break;
    }
    case 53:
        (void)f->ctx[0]->generate_mipmap(f->ctx[0], wc_fuzz_resource(f), (enum pipe_format)wc_fuzz_bits(f, 16), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32));
        break;
    case 54: {
        struct pipe_scissor_state scissor;
        wc_fuzz_pipe_scissor_state(f, &scissor);
        union pipe_color_union color;
        for (unsigned i = 0; i < 4; i++)
            color.ui[i] = (uint32_t)wc_fuzz_next(f);
        ctx->clear(ctx, (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), (uint8_t)wc_fuzz_bits(f, 8), wc_fuzz_below(f, 2) ? &scissor : NULL, wc_fuzz_below(f, 16) ? &color : NULL, (double)wc_fuzz_float(f), (unsigned)wc_fuzz_bits(f, 32));
        break;
    }
    case 55: {
        struct pipe_surface surface;
        filled_surface(&surface, wc_fuzz_resource(f));
        union pipe_color_union color;
        for (unsigned i = 0; i < 4; i++)
            color.ui[i] = (uint32_t)wc_fuzz_next(f);
        f->ctx[0]->clear_render_target(f->ctx[0], wc_fuzz_below(f, 16) ? &surface : NULL, wc_fuzz_below(f, 16) ? &color : NULL, (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), wc_fuzz_below(f, 2));
        f->ctx[0]->clear_depth_stencil(f->ctx[0], wc_fuzz_below(f, 16) ? &surface : NULL, (unsigned)wc_fuzz_bits(f, 32), (double)wc_fuzz_float(f), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), (unsigned)wc_fuzz_bits(f, 32), wc_fuzz_below(f, 2));
        break;
    }
    case 56: {
        struct pipe_grid_info grid;
        filled_grid(&grid, wc_fuzz_resource(f), wc_fuzz_resource(f));
        grid.work_dim = (unsigned)wc_fuzz_bits(f, 32);
        f->ctx[0]->launch_grid(f->ctx[0], wc_fuzz_below(f, 16) ? &grid : NULL);
        break;
    }
    case 57: {
        struct pipe_vertex_buffer buffers[PIPE_MAX_ATTRIBS + 2];
        const unsigned count = wc_fuzz_below(f, 8) ? wc_fuzz_below(f, 4) : wc_fuzz_below(f, PIPE_MAX_ATTRIBS + 2);
        for (unsigned i = 0; i < count; i++) {
            memset(&buffers[i], 0, sizeof buffers[i]);
            buffers[i].is_user_buffer = wc_fuzz_below(f, 8) == 0;
            buffers[i].buffer_offset = (unsigned)wc_fuzz_bits(f, 32);
            if (buffers[i].is_user_buffer)
                buffers[i].buffer.user = &buffers[i];
            else
                buffers[i].buffer.resource = wc_fuzz_resource(f);
        }
        f->ctx[0]->set_vertex_buffers(f->ctx[0], count, wc_fuzz_below(f, 16) ? buffers : NULL);
        break;
    }
    case 58: {
        struct pipe_shader_buffer buffers[PIPE_MAX_SHADER_BUFFERS + 2];
        const unsigned count = wc_fuzz_below(f, 8) ? wc_fuzz_below(f, 4) : wc_fuzz_below(f, PIPE_MAX_SHADER_BUFFERS + 2);
        for (unsigned i = 0; i < count; i++) {
            memset(&buffers[i], 0, sizeof buffers[i]);
            buffers[i].buffer = wc_fuzz_resource(f);
            buffers[i].buffer_offset = (unsigned)wc_fuzz_bits(f, 32);
            buffers[i].buffer_size = (unsigned)wc_fuzz_bits(f, 32);
        }
        f->ctx[0]->set_shader_buffers(f->ctx[0], (mesa_shader_stage)wc_fuzz_below(f, MESA_SHADER_STAGES + 1), wc_fuzz_below(f, 4) ? wc_fuzz_below(f, 8) : (unsigned)wc_fuzz_bits(f, 32), count, wc_fuzz_below(f, 16) ? buffers : NULL, (unsigned)wc_fuzz_bits(f, 32));
        break;
    }
    case 59: {
        struct pipe_image_view images[PIPE_MAX_SHADER_IMAGES + 2];
        const unsigned count = wc_fuzz_below(f, 8) ? wc_fuzz_below(f, 4) : wc_fuzz_below(f, PIPE_MAX_SHADER_IMAGES + 2);
        for (unsigned i = 0; i < count; i++) {
            memset(&images[i], 0, sizeof images[i]);
            images[i].resource = wc_fuzz_resource(f);
            images[i].format = (enum pipe_format)wc_fuzz_bits(f, 16);
            images[i].access = (uint16_t)wc_fuzz_bits(f, 16);
            images[i].shader_access = (uint16_t)wc_fuzz_bits(f, 16);
            images[i].u.buf.offset = (unsigned)wc_fuzz_bits(f, 32);
            images[i].u.buf.size = (unsigned)wc_fuzz_bits(f, 32);
        }
        f->ctx[0]->set_shader_images(f->ctx[0], (mesa_shader_stage)wc_fuzz_below(f, MESA_SHADER_STAGES + 1), wc_fuzz_below(f, 4) ? wc_fuzz_below(f, 8) : (unsigned)wc_fuzz_bits(f, 32), count, wc_fuzz_below(f, 4) ? wc_fuzz_below(f, 4) : (unsigned)wc_fuzz_bits(f, 32), wc_fuzz_below(f, 16) ? images : NULL);
        break;
    }
    case 60: {
        /* A constant buffer: a resource held, client memory of at most the bytes held, or none. */
        uint8_t client[64];
        for (unsigned i = 0; i < sizeof client; i++)
            client[i] = (uint8_t)wc_fuzz_next(f);
        struct pipe_constant_buffer buffer;
        memset(&buffer, 0, sizeof buffer);
        buffer.buffer_offset = (unsigned)wc_fuzz_bits(f, 32);
        if (wc_fuzz_below(f, 2)) {
            buffer.user_buffer = client;
            buffer.buffer_size = wc_fuzz_below(f, sizeof client + 1);
        } else {
            buffer.buffer = wc_fuzz_resource(f);
            buffer.buffer_size = (unsigned)wc_fuzz_bits(f, 32);
        }
        f->ctx[0]->set_constant_buffer(f->ctx[0], (mesa_shader_stage)wc_fuzz_below(f, MESA_SHADER_STAGES + 1), wc_fuzz_below(f, PIPE_MAX_CONSTANT_BUFFERS + 2), wc_fuzz_below(f, 16) ? &buffer : NULL);
        break;
    }
    case 61: {
        /* A map into a slot (a buffer's, or a texture's through the transfer helper), the slot's earlier one given back
         * first; the bytes lent read and written whole. */
        const unsigned slot = WC_FUZZ_SLOT(f);
        wc_fuzz_unmap(f, slot);
        struct pipe_box box;
        wc_fuzz_box(f, &box);
        static const unsigned usages[] = {PIPE_MAP_READ, PIPE_MAP_WRITE, PIPE_MAP_READ_WRITE, PIPE_MAP_WRITE | PIPE_MAP_DISCARD_RANGE, PIPE_MAP_READ | PIPE_MAP_PERSISTENT, PIPE_MAP_WRITE | PIPE_MAP_COHERENT};
        const unsigned usage = wc_fuzz_below(f, 8) ? usages[wc_fuzz_below(f, 6)] : (unsigned)wc_fuzz_bits(f, 32);
        struct pipe_resource *resource = wc_fuzz_resource(f);
        struct pipe_transfer *transfer = NULL;
        /* (The transfer helper reads the resource before it calls the glue, u_transfer_helper.c:370: it is given one.) */
        const int helper = resource && wc_fuzz_below(f, 2);
        const unsigned level = helper ? wc_fuzz_below(f, 3) : 0;
        uint8_t *bytes = helper ? f->ctx[0]->texture_map(f->ctx[0], resource, level, usage, &box, &transfer) : f->ctx[0]->buffer_map(f->ctx[0], resource, level, usage, &box, &transfer);
        /* Bytes and a transfer together or neither; the transfer of the resource, level and usage asked (the transfer helper
         * clears flags of its own before it calls the glue, u_transfer_helper.c: its usage is not stated); nothing lent for
         * a persistent or coherent map. */
        /* (A transfer's usage is a bit-field: the usage it can hold is the one asked as the field keeps it.) */
        struct pipe_transfer kept;
        kept.usage = (enum pipe_map_flags)usage;
        if (!bytes != !transfer || (transfer && (transfer->resource != resource || transfer->level != level || (!helper && transfer->usage != kept.usage))) || (bytes && (usage & (PIPE_MAP_PERSISTENT | PIPE_MAP_COHERENT)))) {
            fprintf(stderr, "FUZZ MAP WRONG: helper %d bytes %d transfer %d resource %d level %u/%u usage %#x/%#x\n", helper, bytes != NULL, transfer != NULL, transfer ? transfer->resource == resource : -1, transfer ? transfer->level : 0, level, transfer ? transfer->usage : 0, usage);
            f->wrong = 1;
        }
        if (bytes && transfer) {
            /* The recording implementation lends its MAPPED_BYTES whatever the box. */
            for (unsigned i = 0; i < WC_MAPPED_BYTES; i++)
                bytes[i] = (uint8_t)(bytes[i] + 1);
            f->transfers[slot] = transfer;
            f->helper[slot] = helper;
        }
        break;
    }
    case 62: {
        /* A slot's transfer flushed (through Mesa's own transfer_flush_region) and given back, or one only flushed. */
        const unsigned slot = WC_FUZZ_SLOT(f);
        struct pipe_box box;
        wc_fuzz_box(f, &box);
        if (f->transfers[slot])
            f->ctx[0]->transfer_flush_region(f->ctx[0], f->transfers[slot], wc_fuzz_below(f, 16) ? &box : NULL);
        if (wc_fuzz_below(f, 2))
            wc_fuzz_unmap(f, slot);
        break;
    }
    case 63: {
        /* A new second context, and the old one's end, its states given back first, as st/mesa does; where none is made
         * (a context the implementation refuses or panics making) the old one stays. */
        struct pipe_context *made = screen->context_create(screen, (void *)(uintptr_t)wc_fuzz_next(f), (unsigned)wc_fuzz_bits(f, 32));
        if (made) {
            wc_fuzz_states_given_back(f, 1);
            f->ctx[1]->destroy(f->ctx[1]);
            f->ctx[1] = made;
        }
        break;
    }
    default:
        /* A case number with no case: the fuzzer's count of its cases is wrong. */
        f->wrong = 1;
        break;
    }
}

/* Fuzzes the screen at `address` with `calls` calls of the generator seeded by `seed`, then lets go of everything and
 * destroys the screen. `made[i]` counts the calls of case i; `room` must be the fuzzer's number of cases. 0 when both
 * contexts were made and every map lent bytes with a transfer as asked; 2 when a context was not made; 3 when a map
 * answered bytes without a transfer or a transfer without bytes, a transfer of another resource, level or usage, or bytes
 * of a persistent or coherent one, or a case number had no case; 4 (nothing called, the screen destroyed) when `room` is
 * not the number of cases. */
int wc_caller_fuzz(uintptr_t address, uint64_t seed, uint64_t calls, uint64_t *made, size_t room);
int wc_caller_fuzz(uintptr_t address, uint64_t seed, uint64_t calls, uint64_t *made, size_t room)
{
    if (room != WC_FUZZ_CALLS) {
        struct pipe_screen *screen = (struct pipe_screen *)address;
        screen->destroy(screen);
        return 4;
    }
    struct wc_fuzz *f = calloc(1, sizeof *f);
    if (!f)
        return 1;
    f->state = seed;
    f->screen = (struct pipe_screen *)address;
    f->ctx[0] = f->screen->context_create(f->screen, NULL, 0);
    f->ctx[1] = f->screen->context_create(f->screen, NULL, 0);
    int status = f->ctx[0] && f->ctx[1] ? 0 : 2;
    for (uint64_t call = 0; status == 0 && call < calls; call++) {
        const unsigned which = wc_fuzz_below(f, WC_FUZZ_CALLS);
        made[which]++;
        wc_fuzz_call(f, which);
        if (f->wrong)
            status = 3;
    }
    /* Everything let go of as st/mesa does at its end: transfers, the bindings' objects, states, then the contexts. */
    for (unsigned slot = 0; f->ctx[0] && slot < WC_FUZZ_SLOTS; slot++) {
        wc_fuzz_unmap(f, slot);
        if (f->views[slot])
            view_let_go(f->ctx[0], f->views[slot]);
        if (f->targets[slot])
            wc_caller_target_let_go((uintptr_t)f->ctx[0], (uintptr_t)f->targets[slot]);
        if (f->queries[slot])
            f->ctx[0]->destroy_query(f->ctx[0], f->queries[slot]);
        f->screen->fence_reference(f->screen, &f->fences[slot], NULL);
    }
    for (int context = 0; context < 2; context++) {
        if (f->ctx[context]) {
            wc_fuzz_states_given_back(f, context);
            f->ctx[context]->destroy(f->ctx[context]);
        }
    }
    for (unsigned slot = 0; slot < WC_FUZZ_SLOTS; slot++)
        wc_fuzz_resource_let_go(f, &f->resources[slot]);
    f->screen->destroy(f->screen);
    free(f);
    return status;
}

/* G4: the implementation calling back into the context it is serving, from inside a call (as Mesa's blitter, a helper a
 * driver calls, binds states and draws through the very context it serves): through the context at `context`, the blend
 * state `kept` made before bound; a blend state made, bound and given back; a blend color set; and the buffer `buffer`
 * mapped for writing, its first byte written 0x5a, and given back. 0 when the state and the map were made, else 2 for the
 * state and 3 for the map. */
int wc_caller_reenter(uintptr_t context, uintptr_t kept, uintptr_t buffer);
int wc_caller_reenter(uintptr_t context, uintptr_t kept, uintptr_t buffer)
{
    struct pipe_context *ctx = (struct pipe_context *)context;
    ctx->bind_blend_state(ctx, (void *)kept);
    void *made = made_blend(ctx);
    if (!made)
        return 2;
    ctx->bind_blend_state(ctx, made);
    ctx->delete_blend_state(ctx, made);
    struct pipe_blend_color color;
    memset(&color, 0, sizeof color);
    color.color[0] = 0.5f;
    ctx->set_blend_color(ctx, &color);
    struct pipe_box box;
    memset(&box, 0, sizeof box);
    box.width = 4;
    box.height = 1;
    box.depth = 1;
    struct pipe_transfer *transfer = NULL;
    uint8_t *bytes = ctx->buffer_map(ctx, (struct pipe_resource *)buffer, 0, PIPE_MAP_WRITE, &box, &transfer);
    if (!bytes || !transfer)
        return 3;
    bytes[0] = 0x5a;
    ctx->buffer_unmap(ctx, transfer);
    return 0;
}

/* Each of the `count` usages at `usages` asked of a buffer by buffer_map, then of a texture by texture_map (through the
 * transfer helper), through a context of its own on the screen at `address`; each map served given back at once.
 * `served[i]` tells what buffer_map gave for usage i: 1 for its bytes plus 2 for its transfer (3 served, 0 refused);
 * `served[count + i]` the same for texture_map. 0 when the context and both resources were made (1 otherwise, nothing
 * mapped). The resources are let go of and the context destroyed; the screen is not. */
int wc_caller_map_usages(uintptr_t address, const uint32_t *usages, size_t count, uint8_t *served);
int wc_caller_map_usages(uintptr_t address, const uint32_t *usages, size_t count, uint8_t *served)
{
    struct pipe_screen *screen = (struct pipe_screen *)address;
    struct pipe_context *ctx = screen->context_create(screen, NULL, 0);
    struct pipe_resource templat;
    filled_resource(&templat);
    struct pipe_resource *texture = ctx ? screen->resource_create(screen, &templat) : NULL;
    templat.target = PIPE_BUFFER;
    struct pipe_resource *buffer = ctx ? screen->resource_create(screen, &templat) : NULL;
    int status = ctx && texture && buffer ? 0 : 1;
    struct pipe_box box;
    filled_box(&box, 80);
    for (size_t at = 0; status == 0 && at < count; at++) {
        for (size_t kind = 0; kind < 2; kind++) {
            struct pipe_transfer *transfer = NULL;
            void *bytes = kind == 0 ? ctx->buffer_map(ctx, buffer, 0, usages[at], &box, &transfer) : ctx->texture_map(ctx, texture, 0, usages[at], &box, &transfer);
            served[kind * count + at] = (uint8_t)((bytes != NULL) | ((transfer != NULL) << 1));
            if (transfer && kind == 0)
                ctx->buffer_unmap(ctx, transfer);
            else if (transfer)
                ctx->texture_unmap(ctx, transfer);
        }
    }
    if (buffer)
        resource_let_go(screen, buffer);
    if (texture)
        resource_let_go(screen, texture);
    if (ctx)
        ctx->destroy(ctx);
    return status;
}

/* A blend state made through the context at `context` (made_blend's), as an address; 0 for none. */
uintptr_t wc_caller_blend(uintptr_t context);
uintptr_t wc_caller_blend(uintptr_t context)
{
    return (uintptr_t)made_blend((struct pipe_context *)context);
}

/* The blend state `state` given back through the context at `context`. */
void wc_caller_blend_delete(uintptr_t context, uintptr_t state);
void wc_caller_blend_delete(uintptr_t context, uintptr_t state)
{
    struct pipe_context *ctx = (struct pipe_context *)context;
    ctx->delete_blend_state(ctx, (void *)state);
}

/* The bytes 1, 2, 3, 4 written at the start of the resource `buffer` through the context at `context` (buffer_subdata):
 * a call whose client memory the recording implementation is lent, so that its `during` runs inside it. */
void wc_caller_subdata_once(uintptr_t context, uintptr_t buffer);
void wc_caller_subdata_once(uintptr_t context, uintptr_t buffer)
{
    struct pipe_context *ctx = (struct pipe_context *)context;
    static const uint8_t data[4] = {1, 2, 3, 4};
    ctx->buffer_subdata(ctx, (struct pipe_resource *)buffer, PIPE_MAP_WRITE, 0, sizeof data, data);
}
