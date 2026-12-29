/* Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
 *
 * The C between direct3d-11's two glues (src/glue_between.rs). */
#include "../../../../../component-object-model/implementation/direct/tests/documented/names.h"
#include "../../../../../direct3d-common/implementation/direct/tests/documented/names.h"
#include "../../../../../directx-graphics-infrastructure/implementation/direct/tests/documented/names.h"
#include "../../../../../direct3d-11/implementation/direct/tests/documented/names.h"
#define INTERFACES(row) INTERFACES_COMPONENT_OBJECT_MODEL(row) INTERFACES_DIRECT3D_COMMON(row) INTERFACES_DIRECTX_GRAPHICS_INFRASTRUCTURE(row) INTERFACES_DIRECT3D_11(row)
#define METHODS(row) METHODS_COMPONENT_OBJECT_MODEL(row) METHODS_DIRECT3D_COMMON(row) METHODS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row) METHODS_DIRECT3D_11(row)
#define EXPORTS(row) EXPORTS_COMPONENT_OBJECT_MODEL(row) EXPORTS_DIRECT3D_COMMON(row) EXPORTS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row) EXPORTS_DIRECT3D_11(row)
#define STRUCTURES(size, field) STRUCTURES_COMPONENT_OBJECT_MODEL(size, field) STRUCTURES_DIRECT3D_COMMON(size, field) STRUCTURES_DIRECTX_GRAPHICS_INFRASTRUCTURE(size, field) STRUCTURES_DIRECT3D_11(size, field)
#define FIELDS(row) FIELDS_COMPONENT_OBJECT_MODEL(row) FIELDS_DIRECT3D_COMMON(row) FIELDS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row) FIELDS_DIRECT3D_11(row)
#define LENGTHS(row) LENGTHS_COMPONENT_OBJECT_MODEL(row) LENGTHS_DIRECT3D_COMMON(row) LENGTHS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row) LENGTHS_DIRECT3D_11(row)
#define IDS(row) IDS_COMPONENT_OBJECT_MODEL(row) IDS_DIRECT3D_COMMON(row) IDS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row) IDS_DIRECT3D_11(row)
#define CONSTANTS(row) CONSTANTS_COMPONENT_OBJECT_MODEL(row) CONSTANTS_DIRECT3D_COMMON(row) CONSTANTS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row) CONSTANTS_DIRECT3D_11(row)

#include "between.h"
#include "../../../../../direct3d-common/implementation/direct/tests/documented/calls.h"
#include "../../../../../directx-graphics-infrastructure/implementation/direct/tests/documented/calls.h"
#include "../../../../../direct3d-11/implementation/direct/tests/documented/calls.h"
#include "facts.h"
#include "made_up.h"

void between_export(uint32_t at, const void *entry) { exports_direct3d_11[at] = entry; }
