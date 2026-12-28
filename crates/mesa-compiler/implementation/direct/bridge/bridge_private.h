/* What the bridge's own files share and Rust does not call. */
#ifndef WCONTAINERS_NIR_BRIDGE_PRIVATE_H
#define WCONTAINERS_NIR_BRIDGE_PRIVATE_H

#include <stdlib.h>

#include "bridge.h"
#include "steps.h"
#include "flat.h"
#include "nir.h"

#ifdef __cplusplus
extern "C" {
#endif

mesa_shader_stage wc_mesa_stage(enum wc_stage stage);

/* The built-in of a stage input's or output's slot, and its location in the common form where it
 * has none (Mesa's slot for one not taken). */
enum wc_builtin wc_builtin_at(const nir_shader *nir, bool output, unsigned slot, uint32_t *location);

/* The clean-up every route starts from: functions inlined, variables in SSA, constants folded. */
void wc_optimize(nir_shader *nir);

/* Whether the bridge's removal of dead variables may remove `var` (nir_remove_dead_variables_options): every one but
 * an output declared invariant, whose own variable is the one record of its declaration once IO is lowered (flat.c
 * reads it). */
bool wc_removable_variable(nir_variable *var, void *data);

/* OpenGL's buffer accesses (a block index and a byte offset: load_ubo, load_ssbo, store_ssbo, the
 * storage atomics, get_ssbo_size) as derefs of one variable a block, an array of 32-bit words.
 * `uniform_bytes` gives each uniform block's size by its index; uniform block i binds at i and
 * storage block j at `storage_base` plus j. Workgroup memory, which the linker
 * makes byte offsets too (load_shared, store_shared, the shared atomics), the same way: one
 * workgroup variable of words. False when memory ran out: the program is then not to be used. */
bool wc_nir_buffers_as_words(nir_shader *nir, const uint32_t *uniform_bytes, uint32_t uniforms,
                             uint32_t storage_base);

/* Whether the bridge's own allocation now is to be refused, as if the system had none: false unless a test asked for
 * it (wc_refuse_allocation). Each of the bridge's allocations goes through wc_malloc, wc_calloc or wc_realloc, and
 * wc_nir_serialize's buffer through this too. */
bool wc_allocation_refused(void);
#define wc_malloc(size) (wc_allocation_refused() ? NULL : malloc(size))
#define wc_calloc(count, size) (wc_allocation_refused() ? NULL : calloc((count), (size)))
#define wc_realloc(at, size) (wc_allocation_refused() ? NULL : realloc((at), (size)))

/* Asks for the bridge's allocation `count` from now on this thread (0: the next) to be refused and the ones after it
 * made; a negative count refuses none. Returns whether the refusal asked before was made. */
bool wc_refuse_allocation(int64_t count);

/* The limits the GLSL front gives the linker that no program's own constants show (a test reads them): the
 * transform feedback components interleaved and separate, and the dual-source draw buffers, written to `out`;
 * returns how many it wrote (0 when `room` is too small). */
#define WC_GLSL_STREAM_LIMITS 3
uint32_t wc_glsl_stream_limits(uint32_t *out, uint32_t room);

#ifdef __cplusplus
}
#endif


/* The generic slots a program's stage values take (VARYING_SLOT_VAR0 to VAR31): a slot number `at` past them is
 * refused, never added to VARYING_SLOT_VAR0 (which a number near 2^32 wraps past the check). */
#define WC_GENERIC_SLOTS (VARYING_SLOT_VAR31 - VARYING_SLOT_VAR0 + 1)
#endif
