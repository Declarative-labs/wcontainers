//! What a draw says of itself.

use crate::Gpu;
use crate::draw::{DrawCall, DrawRange, IndexBinding};
use crate::error::GpuError;

impl<'a, B: Gpu> DrawCall<'a, B> {
    /// The indices the draw reads: of a draw without indices none, whatever [`DrawCall::index`] names.
    pub fn indices(&self) -> Option<&IndexBinding<'a, B>> {
        self.range.indices(self.index.as_ref())
    }
}

impl GpuError {
    /// Why a back end refuses a draw whose range [`DrawRange::overflows`].
    pub const RANGE_OVERFLOWS: &'static str =
        "a draw's range past the largest vertex, index or instance";
}

impl<B: Gpu> DrawRange<'_, B> {
    /// `bound`, the indices bound beside the range, where it reads indices: a draw without them reads none.
    pub fn indices<T>(&self, bound: Option<T>) -> Option<T> {
        match self {
            DrawRange::Indexed { .. } | DrawRange::IndexedIndirect { .. } => bound,
            DrawRange::Vertices { .. } | DrawRange::Indirect { .. } => None,
        }
    }

    /// Whether a direct draw is of no vertex, no index or no instance: it fetches nothing, wherever its range lies, and
    /// draws nothing.
    pub fn is_empty(&self) -> bool {
        match *self {
            DrawRange::Vertices {
                count, instances, ..
            }
            | DrawRange::Indexed {
                count, instances, ..
            } => count == 0 || instances == 0,
            DrawRange::Indirect { .. } | DrawRange::IndexedIndirect { .. } => false,
        }
    }

    /// Whether a direct draw that is not empty goes past the largest vertex, index or instance there is: `first + count` or
    /// `first_instance + instances` fits in no `u32`, which no such draw may ask.
    pub fn overflows(&self) -> bool {
        match *self {
            DrawRange::Vertices {
                first,
                count,
                first_instance,
                instances,
            }
            | DrawRange::Indexed {
                first,
                count,
                first_instance,
                instances,
                ..
            } => {
                let past = |first: u32, n: u32| first.checked_add(n).is_none();
                !self.is_empty() && (past(first, count) || past(first_instance, instances))
            }
            DrawRange::Indirect { .. } | DrawRange::IndexedIndirect { .. } => false,
        }
    }
}
