//! What a draw's range says of itself.

use crate::Gpu;
use crate::draw::DrawRange;

impl<B: Gpu> DrawRange<'_, B> {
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
}
