/* The serving glue's first slice: one trampoline per pointer, flattening what Mesa passes and calling Rust's table
 * by value; C frees what it allocated only when Rust answers that it was live. */
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "pipe/p_context.h"
#include "pipe/p_defines.h"
#include "pipe/p_screen.h"
#include "pipe/p_state.h"

#include "flat.h"

struct wc_keys {
    uint32_t count;
    uintptr_t keys[PIPE_MAX_SAMPLERS];
};

struct wc_vertex_elements {
    uint32_t count;
    struct wc_flat_pipe_vertex_element elements[PIPE_MAX_ATTRIBS];
};

/* Rust's table (serve.rs `Table`, the same order). */
struct wc_table {
@TABLE@};

struct wc_screen {
    struct pipe_screen base;
    uintptr_t key;
    const struct wc_table *table;
};

struct wc_context {
    struct pipe_context base;
    uintptr_t key;
    struct wc_screen *screen;
};

static void wc_context_pointers(struct pipe_context *pipe);
uintptr_t wc_screen_create(uintptr_t key, const struct wc_table *table);
size_t wc_table_size(void);

@TRAMPOLINES@static void wc_context_pointers(struct pipe_context *pipe)
{
@CONTEXT_POINTERS@}

uintptr_t wc_screen_create(uintptr_t key, const struct wc_table *table)
{
    struct wc_screen *s = calloc(1, sizeof *s);
    if (!s || !table)
        return 0;
    s->key = key;
    s->table = table;
    struct pipe_screen *screen = &s->base;
@SCREEN_POINTERS@    return (uintptr_t)screen;
}

/* The table's size, which the Rust side checks against its own. */
size_t wc_table_size(void)
{
    return sizeof(struct wc_table);
}
