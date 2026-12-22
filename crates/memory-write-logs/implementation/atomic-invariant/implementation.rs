#![no_std]

mod allocation_logs;
mod allocation_tokens;
mod log_core;
mod log_lemmas;
mod logged_accesses;
mod membership;
mod memory_allocation;
mod shares;
mod traits;
mod writer_state;

use vstd::prelude::*;

use crate::allocation_logs::AddressSpaceAnchor;
use crate::allocation_tokens::{
    AllocationRecord, AttachmentToken, EndedState, OwnershipToken, TurnToken,
};
use crate::memory_allocation::{OpenWriterLog, TrackedMemoryWriteLogs};
use crate::writer_state::WriterState;

verus! {

// VERUS: the plain build keeps the fields of a proof-only struct but erases the proof code that reads them, so each struct here allows its unread fields.
/// The logs of every writer, kept as one map of proof data.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct KeptMemoryWriteLogs {
    tracked logs: TrackedMemoryWriteLogs,
}

/// One open writer's own entry of the logs, which nobody else adds to.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct KeptWriterLog {
    tracked log: OpenWriterLog,
}

/// The write logs of one allocation, which are its one central record.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub tracked struct MemoryWriteLogs {
    tracked central: KeptAllocationRecord,
}

/// The central record of one allocation, kept as the record of that allocation.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct KeptAllocationRecord {
    pub(crate) tracked record: AllocationRecord,
}

impl KeptAllocationRecord {
    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        self.record.is_kept()
    }
}

/// A fraction of one attachment of an allocation, which reaches the attachment's fraction of the allocation's ownership.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub tracked struct AttachmentFractionToken {
    tracked token: AttachmentToken,
}

/// The evidence of one address space's identity, which is the one anchor of its membership.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub tracked struct AddressSpaceToken {
    tracked kept: KeptAddressSpaceAnchor,
}

/// The anchor of an address space's membership, kept as the anchor that it is.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct KeptAddressSpaceAnchor {
    pub(crate) tracked anchor: AddressSpaceAnchor,
}

impl KeptAddressSpaceAnchor {
    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        self.anchor.is_kept()
    }
}

/// A fraction of one allocation's ownership, with the entry at the allocation's identity.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub tracked struct OwnershipFractionToken {
    tracked token: OwnershipToken,
}

/// One instance of something that writes sequentially, with its evidence of who else can still write.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub struct MemoryWriter {
    state: Tracked<WriterState>,
}

/// A fraction of one address space's membership that no memory writer holds, with what it held.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub tracked struct AddressSpaceMembershipToken {
    tracked state: EndedState,
}

/// The one turn of an allocation while no memory writer has it.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub tracked struct AccessTurn {
    tracked turn: TurnToken,
}

} // verus!
