use vstd::prelude::*;
use wcontainers_capability_table::CapabilityConfig;

use crate::MemoryShard;

verus! {

/// A shard given to a table to hold, which is its own config.
impl<MemoryView> CapabilityConfig<MemoryShard<MemoryView>> for MemoryShard<MemoryView> {
    open spec fn describes(self, shard: MemoryShard<MemoryView>) -> bool {
        shard == self
    }
}

} // verus!
