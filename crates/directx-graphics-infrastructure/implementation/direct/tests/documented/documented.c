/* Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
 *
 * The C between directx-graphics-infrastructure's two glues (src/glue_between.rs). */
#include "../../../../../component-object-model/implementation/direct/tests/documented/names.h"
#include "../../../../../directx-graphics-infrastructure/implementation/direct/tests/documented/names.h"
#define INTERFACES(row) INTERFACES_COMPONENT_OBJECT_MODEL(row) INTERFACES_DIRECTX_GRAPHICS_INFRASTRUCTURE(row)
#define METHODS(row) METHODS_COMPONENT_OBJECT_MODEL(row) METHODS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row)
#define EXPORTS(row) EXPORTS_COMPONENT_OBJECT_MODEL(row) EXPORTS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row)
#define STRUCTURES(size, field) STRUCTURES_COMPONENT_OBJECT_MODEL(size, field) STRUCTURES_DIRECTX_GRAPHICS_INFRASTRUCTURE(size, field)
#define FIELDS(row) FIELDS_COMPONENT_OBJECT_MODEL(row) FIELDS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row)
#define LENGTHS(row) LENGTHS_COMPONENT_OBJECT_MODEL(row) LENGTHS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row)
#define IDS(row) IDS_COMPONENT_OBJECT_MODEL(row) IDS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row)
#define CONSTANTS(row) CONSTANTS_COMPONENT_OBJECT_MODEL(row) CONSTANTS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row)

#include "between.h"
#include "../../../../../directx-graphics-infrastructure/implementation/direct/tests/documented/calls.h"
#include "facts.h"
#include "made_up.h"

void between_export(uint32_t at, const void *entry) { exports_directx_graphics_infrastructure[at] = entry; }
