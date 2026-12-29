//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Where each entry of each table of direct3d-common and each field of each of its structures lies, as its glues have them, by documented names.
//!
//! The crate's own files are compiled again here, so that it ships no list a test alone reads. The C between the glues says where the header has each.

#[expect(dead_code, reason = "the tables alone are read here")]
#[path = "../../abi.rs"]
mod abi;
#[path = "../../data.rs"]
mod data;

#[allow(unused_imports, reason = "the crate may lay out no structure")]
use {abi::*, core::mem::offset_of, data::*};

/// Writes down where each entry of each table lies.
macro_rules! entries {
    ($($table:ident of $interface:ident { $($of:ident::$method:ident is $entry:ident,)* })*) => {
        &[$($((stringify!($interface), concat!(stringify!($of), "::", stringify!($method)), offset_of!($table, $entry)),)*)*]
    };
}

/// Writes down how each structure is laid out.
macro_rules! layouts {
    ($($mirror:ident of $structure:ident { $($field:ident at $($path:ident).+,)* })*) => {
        &[$((stringify!($structure), [size_of::<$mirror>(), align_of::<$mirror>()], &[$((stringify!($field), offset_of!($mirror, $($path).+)),)*]),)*]
    };
}

/// Each entry of each table: the table's interface, the method's documented path, and how many bytes into the table it is.
pub const ENTRIES: &[(&str, &str, usize)] = entries! {
    BlobTable of ID3DBlob {
        ID3DBlob::GetBufferPointer is blob_get_buffer_pointer,
        ID3DBlob::GetBufferSize is blob_get_buffer_size,
    }
    DestructionNotifierTable of ID3DDestructionNotifier {
        ID3DDestructionNotifier::RegisterDestructionCallback is destruction_notifier_register_destruction_callback,
        ID3DDestructionNotifier::UnregisterDestructionCallback is destruction_notifier_unregister_destruction_callback,
    }
};

/// Each structure: its documented name, its size and alignment, and where each of its fields lies.
pub const LAYOUTS: &[(&str, [usize; 2], &[(&str, usize)])] = layouts! {};
