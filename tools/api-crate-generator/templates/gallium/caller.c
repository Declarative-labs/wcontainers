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
#include "util/blend.h"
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
/* serve.c's: how many objects of C's (contexts, resources) the screen at `address` holds. */
size_t wc_gallium_held(uintptr_t address);
/* serve.c's: asks for its allocation `count` from now on this thread to be refused (negative: none). */
void wc_gallium_refuse_allocation(int64_t count);
int drmGetCap(int fd, uint64_t capability, uint64_t *value);

/* FILLED */
/* RESOURCE FILLED */
/* A key no call ever handed out. */
#define WC_NEVER_HANDED_OUT ((void *)(uintptr_t)0x7f00ff)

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
    /* At slots 3 and 4 of the geometry stage, so the stage and the first slot are values of their own. */
    ctx->bind_sampler_states(ctx, MESA_SHADER_GEOMETRY, 3, 2, samplers);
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

/* States of every kind and a resource made and never given back, then the context destroyed, a second context never
 * destroyed, and the screen destroyed: the implementation's values, and what serve.c holds for them, end with the
 * screen. 0 when each was made; the screen is destroyed. */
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
    int status = 0;
    if (!made_blend(ctx) || !made_rasterizer(ctx) || !made_sampler(ctx, 0.0f, 1.0f) || !made_sampler(ctx, 1.0f, 2.0f) ||
        !ctx->create_depth_stencil_alpha_state(ctx, &depth) || !ctx->create_vertex_elements_state(ctx, 1, &element) ||
        !screen->resource_create(screen, &templat))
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
