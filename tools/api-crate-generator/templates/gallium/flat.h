/* Mesa's structures as the glue copies them: no bit-field, no union, every object its address. */
#ifndef WC_GALLIUM_FLAT_H
#define WC_GALLIUM_FLAT_H

#include <stddef.h>
#include <stdint.h>

@STRUCTURES@
/* Each structure Mesa passes, flattened (flat.c). */
@FLATTENED@
#endif
