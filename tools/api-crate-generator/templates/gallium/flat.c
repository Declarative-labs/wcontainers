/* Each structure Mesa passes, copied into its flat form; and each flat form's size, which the Rust side checks. */
#include <string.h>

#include "pipe/p_context.h"
#include "pipe/p_defines.h"
#include "pipe/p_screen.h"
#include "pipe/p_state.h"
#include "util/u_transfer_helper.h"
#include "util/blend.h"
#include "compiler/shader_enums.h"

#include "flat.h"

@PROTOTYPES@
size_t wc_flat_size(unsigned which);
size_t wc_flat_layout(unsigned which, unsigned what);
int64_t wc_value(unsigned which);

@FUNCTIONS@size_t wc_flat_size(unsigned which)
{
    switch (which) {
@SIZES@        default: return 0;
    }
}

/* Field `which` of FIELDS in flat.rs: `what` 0 its offset in the flat form, 1 its size there, 2 its offset in Mesa's
 * structure (from the structure holding it, for a nested one), 3 its size there; a bit-field's Mesa offset and size are
 * WC_BIT_FIELD (no offsetof); a field not listed, WC_NO_FIELD. */
#define WC_BIT_FIELD ((size_t)-1)
#define WC_NO_FIELD ((size_t)-2)
size_t wc_flat_layout(unsigned which, unsigned what)
{
    switch (which * 4 + what) {
@LAYOUTS@        default: return WC_NO_FIELD;
    }
}

/* Value `which` of values() in flat.rs, as C computes it from Mesa's headers. */
int64_t wc_value(unsigned which)
{
    switch (which) {
@VALUES@        default: return INT64_MIN;
    }
}
