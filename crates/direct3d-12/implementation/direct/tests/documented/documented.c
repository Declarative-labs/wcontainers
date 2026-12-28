/* Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
 *
 * The C between direct3d-12's two glues (src/glue_between.rs). */
#include "between.h"

#include "../../../../../direct3d-common/implementation/direct/tests/documented/calls.h"
#include "../../../../../directx-graphics-infrastructure/implementation/direct/tests/documented/calls.h"
#include "../../../../../direct3d-12/implementation/direct/tests/documented/calls.h"

KNOWN(KNOWN_CALLS_DIRECT3D_COMMON KNOWN_CALLS_DIRECTX_GRAPHICS_INFRASTRUCTURE KNOWN_CALLS_DIRECT3D_12)
HEADER_TABLES(ENTRIES_CALLS_DIRECT3D_COMMON ENTRIES_CALLS_DIRECTX_GRAPHICS_INFRASTRUCTURE ENTRIES_CALLS_DIRECT3D_12)

void between_export(uint32_t at, const void *entry) { exports_direct3d_12[at] = entry; }
