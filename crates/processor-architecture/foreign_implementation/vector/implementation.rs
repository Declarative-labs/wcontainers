use alloc::borrow::Cow;
use alloc::collections::TryReserveError;
use alloc::vec::Vec;
use core::num::NonZeroUsize;

use vstd::prelude::*;

use crate::{MemoryDelta, MemorySink, ProcessorArchitecture};

verus! {

/// Appends each mutation to the vector, with its bytes copied.
// VERUS: no closure that captures a mutable reference, so a list of changes is a sink itself.
#[allow(reviewable::implementation_not_verified, reason = "TODO: prove it against the trait's contract, then remove this line")]
#[verifier::external]
impl<Architecture: ProcessorArchitecture> MemorySink<Architecture> for Vec<
    MemoryDelta<'_, Architecture>,
> {
    type Error = TryReserveError;

    spec fn received(&self) -> Seq<MemoryDelta<'static, Architecture>> {
        arbitrary()
    }

    fn receive(&mut self, mutation: MemoryDelta<'_, Architecture>) -> Result<(), TryReserveError> {
        let owned = match mutation {
            MemoryDelta::PermissionAssignment {
                addresses,
                permission,
            } => MemoryDelta::PermissionAssignment { addresses, permission },
            MemoryDelta::ValueAssignment { start, bytes } => {
                let mut copied = Vec::new();
                copied.try_reserve_exact(bytes.len())?;
                copied.extend_from_slice(&bytes);
                MemoryDelta::ValueAssignment { start, bytes: Cow::Owned(copied) }
            },
        };
        self.try_reserve(NonZeroUsize::MIN.get())?;
        self.push(owned);
        Ok(())
    }
}

} // verus!
