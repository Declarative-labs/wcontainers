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
use wcontainers_memory_write_logs::memory_allocation::ByteValue;

use crate::allocation_tokens::{AttachmentToken, EndedState, OpenedLogs, OwnershipToken};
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

/// The write logs of one allocation as a core has them for the one step it opens them for.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub tracked struct MemoryWriteLogs {
    tracked opened: OpenedLogs,
}

/// A fraction of one attachment of an allocation, which reaches the attachment's fraction of the allocation's ownership.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub tracked struct AllocationAttachmentFractionToken {
    tracked token: AttachmentToken,
}

/// The evidence of one address space's identity.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub tracked struct AddressSpaceEvidence {
    ghost identity: vstd::resource::Loc,
}

/// A fraction of one allocation's ownership, with the reference to the allocation's write logs.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub tracked struct AllocationOwnershipFractionToken {
    tracked token: OwnershipToken,
}

/// One instance of something that writes sequentially, with its evidence of who else can still write.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub struct MemoryWriter {
    state: Tracked<WriterState>,
}

/// A fraction of the tasks of one address space that are no memory writer's, with what they had.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub tracked struct AddressSpaceMembershipToken {
    tracked state: EndedState,
}

} // verus!
