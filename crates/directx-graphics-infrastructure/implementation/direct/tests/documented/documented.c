/* Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
 *
 * The C between directx-graphics-infrastructure's two glues (src/glue_between.rs). */
#include "between.h"

#include "../../../../../directx-graphics-infrastructure/implementation/direct/tests/documented/calls.h"

KNOWN(KNOWN_CALLS_DIRECTX_GRAPHICS_INFRASTRUCTURE)
HEADER_TABLES(ENTRIES_CALLS_DIRECTX_GRAPHICS_INFRASTRUCTURE)

void between_export(uint32_t at, const void *entry) { exports_directx_graphics_infrastructure[at] = entry; }
