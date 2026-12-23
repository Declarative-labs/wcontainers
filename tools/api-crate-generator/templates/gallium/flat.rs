//! Mesa's structures as the glue's C copies them (flat.h): mirrors with C's layout (no bit-field, no union, each
//! object its key), the keys and client memory each names, and the trait's owned structure made from each.

use wcontainers_gallium::Gallium;

use crate::FieldLayout;
use crate::held::{Held, Keys, ObjectKind, each, flag, within};

// @STRUCTURES@
/// Each flat form's index in flat.c's `wc_flat_size` and its size in Rust.
pub const SIZES: &[(u32, usize)] = &[
    // @SIZES@
];

/// Every field of every flat form, in flat.c's `wc_flat_layout` order: its Mesa structure, its name, its offset and size
/// in the Rust mirror, its width if Mesa declares it a bit-field, and whether its size in Mesa is its size here (a
/// number, a flag, an object, client memory or a color; not a structure, flattened, nor a bit-field), or at least its
/// size there (an enumeration, which Mesa may pack).
pub const FIELDS: &[FieldLayout] = &[
    // @FIELDS@
];

/// The fields of Mesa's structures the flat forms do not carry (`FIELDS_LEFT_OUT` of the generator, each with its reason
/// in interface.rs): with FIELDS, every field of each structure.
pub const LEFT_OUT: &[(&str, &str)] = &[
    // @LEFT_OUT@
];

/// Every declared value of the trait (values.rs) with its C name, in flat.c's `wc_value` order.
pub fn values() -> Vec<(&'static str, i64)> {
    vec![
        // @VALUES@
    ]
}
