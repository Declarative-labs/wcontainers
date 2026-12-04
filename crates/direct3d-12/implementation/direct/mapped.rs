//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The Mapped line's records (src/api.rs `Exception::Mapped`): what the calling glue keeps of memory the system's Map
//! lends, until its Unmap.
//!
//! - Only a buffer the calling glue recorded (CreateCommittedResource of a buffer description, buffers.rs `BufferRecord`)
//!   is lent, its one subresource (0), its length the width recorded: a buffer's data is its width's bytes. Anything else
//!   (a texture, whose layout this line does not describe; a resource the glue did not record; another subresource) is
//!   refused before the system is called.
//! - One view per resource (of its one subresource lent), which every nested Map shares: d3d12.h counts nested Maps ("The first call to
//!   Map allocates a CPU virtual address range ... The last call to Unmap deallocates"), and the address stays the same
//!   while the resource stays mapped. Each Map and Unmap is still passed to the system, so that its count is the glue's
//!   own plus any Map under way.
//! - A view is recorded only after the system's Map succeeded, and ended before the system's Unmap: the system's count is
//!   never below the glue's, so a view is never of memory the system no longer lends. The last Unmap through the glue takes
//!   the view out, and the caller revokes it before the system's Unmap; an Unmap with no Map through the glue is refused.
//! - A nested Map the system answers another address for is not shared: the caller ends it again and refuses it.
//! - Nothing of either side runs under the lock: a value taken out is dropped by the caller after it is released.

use std::sync::{Mutex, PoisonError};

use wcontainers_component_object_model_direct::ForeignLent;

use crate::buffers::BufferRecord;

/// The length a Map of `subresource` of a resource lends: the width of a buffer the glue recorded, of its one subresource
/// (0); none for any other, and none for a width the process cannot hold.
pub(crate) fn mapped_length(record: Option<&BufferRecord>, subresource: u32) -> Option<usize> {
    let record = record?;
    if subresource != 0 {
        return None;
    }
    usize::try_from(record.width()).ok()
}

/// The key of the view an Unmap of `subresource` of the resource whose object is `resource` ends: the resource's, of its
/// one subresource lent (0); none for any other subresource, which no Map through the glue lent.
pub(crate) fn lent_key(resource: usize, subresource: u32) -> Option<usize> {
    (subresource == 0).then_some(resource)
}

/// A resource whose memory the system lends through the glue: its key (the resource's object), how many Maps through the
/// glue no Unmap has ended, the address the system lent, and the view every one of them shares.
struct View<V> {
    key: usize,
    maps: u64,
    address: usize,
    view: V,
}

/// The views of the resources whose memory the system lends through the glue.
pub(crate) struct Views<V>(Mutex<Vec<View<V>>>);

impl<V: Clone> Views<V> {
    pub(crate) const fn new() -> Views<V> {
        Views(Mutex::new(Vec::new()))
    }

    /// After a Map of the resource `key` for which the system lent `address`: the view of the subresource, shared with every Map no
    /// Unmap has ended, or `fresh` (a view of `address`) where there is none; none for an address other than the view's
    /// (the caller ends that Map again). The second value is `fresh` when it is not used, for the caller to drop under no
    /// lock.
    pub(crate) fn shared(&self, key: usize, address: usize, fresh: V) -> (Option<V>, Option<V>) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match held.iter_mut().find(|view| view.key == key) {
            Some(view) if view.address == address => match view.maps.checked_add(1) {
                Some(maps) => {
                    view.maps = maps;
                    (Some(view.view.clone()), Some(fresh))
                }
                None => (None, Some(fresh)),
            },
            Some(_) => (None, Some(fresh)),
            None => {
                held.push(View {
                    key,
                    maps: 1,
                    address,
                    view: fresh.clone(),
                });
                (Some(fresh), None)
            }
        }
    }

    /// Before the system's Unmap of `key`: none when no Map through the glue holds the subresource (the Unmap is refused);
    /// else one Map ended, with the view when it was the last (the caller revokes it before the system's Unmap).
    pub(crate) fn ended(&self, key: usize) -> Option<Option<V>> {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let at = held.iter().position(|view| view.key == key)?;
        if held[at].maps > 1 {
            held[at].maps -= 1;
            return Some(None);
        }
        Some(Some(held.swap_remove(at).view))
    }

    /// How many Maps through the glue no Unmap has ended, over every subresource.
    pub(crate) fn outstanding(&self) -> u64 {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .map(|view| view.maps)
            .sum()
    }
}

/// The calling glue's views of the system's memory.
pub(crate) static VIEWS: Views<ForeignLent> = Views::new();

/// How many Maps through the calling glue no Unmap has ended, which a test reads.
pub fn mapped_outstanding() -> u64 {
    VIEWS.outstanding()
}

#[cfg(test)]
#[path = "mapped_tests.rs"]
mod mapped_tests;
