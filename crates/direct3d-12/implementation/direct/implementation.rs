//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The library d3d12.dll, and the debug layer's interfaces its objects answer through its C ABI: the serving glue (raw C calls in, any implementation of the traits out) and the
//! calling glue (the C side's objects as an implementation of the traits). Every `unsafe` of the API is here, each marked.

#[path = "abi.rs"]
mod abi;
#[path = "addresses.rs"]
mod addresses;
#[path = "buffers.rs"]
mod buffers;
#[path = "call.rs"]
mod call;
#[path = "data.rs"]
mod data;
#[path = "descriptors.rs"]
mod descriptors;
#[path = "heaps.rs"]
mod heaps;
#[path = "mapped.rs"]
mod mapped;
#[path = "serve.rs"]
mod serve;

#[allow(
    unused_imports,
    reason = "what another crate of the set names is public; a module may have none"
)]
pub use abi::*;
pub use buffers::buffers_ranged;
#[allow(
    unused_imports,
    reason = "what another crate of the set names is public; a module may have none"
)]
pub use call::*;
pub use data::LAYOUTS;
pub use heaps::heaps_numbered;
pub use mapped::mapped_outstanding;
#[allow(
    unused_imports,
    reason = "what another crate of the set names is public; a module may have none"
)]
pub use serve::*;

use wcontainers_component_object_model_direct::GlueKey;

#[expect(
    unsafe_code,
    reason = "the glue's key, which only this crate's glue holds"
)]
// SAFETY: kept in this private static and passed only to the COM crate's glue functions.
static KEY: GlueKey = unsafe { GlueKey::new() };
