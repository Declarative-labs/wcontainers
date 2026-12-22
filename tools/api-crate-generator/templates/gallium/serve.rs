//! The serving glue's first slice: the screen's and the context's life and the five states. Each entry of `Table` is
//! called by its trampoline in serve.c with keys and flat copies by value; it finds the screen and the objects by key,
//! refuses a key not held, and calls the implementation with no lock held. Rust follows no pointer of Mesa's.

use wcontainers_gallium::{Gallium, GalliumContext, values};

use crate::flat::*;
use crate::held::Held;
use crate::registry::{self, Map};

/// An implementation the glue can serve: its objects may be used from Mesa's threads.
pub trait Servable: Gallium<KindsBound> + Send + Sync + 'static {}

impl<G: Gallium<KindsBound> + Send + Sync + 'static> Servable for G {}

/// A bounded list of keys (states at slots), as serve.c's `struct wc_keys`: `count` of them, at most SAMPLERS.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KeysList {
    /// How many keys are given.
    pub count: u32,
    /// The keys (zero names none).
    pub keys: [usize; SAMPLERS],
}

/// A bounded list of vertex elements, as serve.c's `struct wc_vertex_elements`: `count` of them, at most ATTRIBUTES.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct VertexElementsList {
    /// How many elements are given.
    pub count: u32,
    /// The elements.
    pub elements: [FlatVertexElement; ATTRIBUTES],
}

/// The Rust functions serve.c's trampolines call, as serve.c's `struct wc_table` (the same order).
#[repr(C)]
pub struct Table {
    // @TABLE@
}

/// A screen being served: the implementation, the objects Mesa holds by key, and the table its trampolines call.
pub struct Served<G: Servable> {
    /// The implementation.
    pub screen: G,
    /// Each context Mesa holds, by key.
    pub contexts: Map<G::Context>,
    // @MAPS@
    /// The table serve.c's trampolines call; it lives as long as the screen is served.
    pub table: Table,
}

impl<G: Servable> Served<G> {
    /// A screen of the implementation, with nothing held yet.
    pub fn new(screen: G) -> Served<G> {
        Served {
            screen,
            contexts: Map::default(),
            // @NEW_MAPS@
            table: Table {
                // @FILLED@
            },
        }
    }
}

#[cfg(mesa)]
#[expect(unsafe_code, reason = "serve.c defines wc_screen_create as declared here")]
unsafe extern "C" {
    fn wc_screen_create(key: usize, table: *const Table) -> usize;
}

/// Serves an implementation: the address of the `struct pipe_screen` Mesa calls (a number Rust never follows), or None
/// where C could not allocate it.
#[cfg(mesa)]
pub fn serve<G: Servable>(screen: G) -> Option<usize> {
    let served = std::sync::Arc::new(Served::new(screen));
    let key = registry::keep_screen(std::sync::Arc::clone(&served));
    #[expect(unsafe_code, reason = "serve.c: wc_screen_create takes the screen's key and a pointer to its table, which lives as long as the screen is served (the Arc kept in the registry until the screen's destroy), reads only the table's address and allocates the C screen")]
    // SAFETY: our own C function, given a number and a pointer to our own table, kept alive by the registry.
    let address = unsafe { wc_screen_create(key, &raw const served.table) };
    if address == 0 {
        let _ = registry::take_screen::<Served<G>>(key);
        return None;
    }
    Some(address)
}
