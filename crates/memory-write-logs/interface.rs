#![no_std]

pub mod allocation_ownership;
pub mod memory_allocation;
pub mod memory_writer;
pub mod writer_policy;

use vstd::prelude::*;

use crate::allocation_ownership::AllocationAttachmentFraction;
use crate::memory_allocation::*;
use crate::memory_writer::*;

verus! {

/// The chip's semantics regarding memory access ordering.
pub ghost enum Coherence {
    /// All cores agree on one order of the accesses to an address, and a read returns the latest write before it in that order.
    Coherent,
    /// Reads may not always reflect writes that happened before the read.
    NonCoherent,
}

/// The memory target that a memory view points to.
pub ghost struct MemoryViewTarget {
    pub attachment: AllocationAttachmentFraction,
    /// How many bytes into that allocation the view starts.
    pub start: nat,
    pub length: u64,
}

/// Whether the memory writer belongs to the address space of the bytes' attachment, so that it is a writer of their allocation.
pub open spec fn may_access(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
) -> bool {
    writer_state.belongs_to(attachment.identifier.address_space)
}

/// Whether the memory writer may access the bytes, and the policy allows each of its writes of the values from the offset on.
pub open spec fn may_write(
    writer_state: MemoryWriterState,
    target: MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
) -> bool {
    &&& may_access(writer_state, target.attachment)
    &&& forall|index: int|
        0 <= index < values.len() ==> (target.attachment.ownership.allocation.policy.allows)(
            #[trigger] writes_to(writer_state, target, offset, values)[index],
        )
}

/// Whether the memory writer may write any values, up to the length, to the bytes from the offset on.
pub open spec fn may_write_any(
    writer_state: MemoryWriterState,
    target: MemoryViewTarget,
    offset: u64,
    length: int,
) -> bool {
    forall|values: Seq<u8>|
        values.len() <= length ==> #[trigger] may_write(writer_state, target, offset, values)
}

/// Whether the bytes from the offset on had exactly these values when their policy became active, and it allows only coherent writes elsewhere.
pub open spec fn is_never_written_holding(
    target: MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
) -> bool {
    let start = target.start + offset;
    &&& forall|index: int|
        0 <= index < values.len()
            ==> target.attachment.ownership.allocation.policy_starting_values.index(
            (start + index) as nat,
        ) =~= ISet::<u8>::empty().insert(#[trigger] values[index])
    &&& forall|write: ByteValue| #[trigger]
        (target.attachment.ownership.allocation.policy.allows)(write)
            ==> write.attachment.coherence is Coherent && !(start <= write.position < start
            + values.len())
}

/// Whether each value was, at one moment, in its own byte of the target from the offset on.
pub open spec fn ever_holds(target: MemoryViewTarget, offset: u64, bytes: Seq<u8>) -> bool {
    forall|index: int|
        0 <= index < bytes.len() ==> allocation_ever_holds(
            target.attachment.ownership.allocation.identifier,
            target.start as int + offset + index,
            #[trigger] bytes[index],
        )
}

/// Whether each read of the values came after a checkpoint and was logged as `read_is_logged` says, or nothing changed when the bytes are non-coherent.
pub open spec fn reads_are_logged(
    after: MemoryWriterState,
    before: MemoryWriterState,
    target: MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
) -> bool
    decreases values.len(),
{
    if values.len() == 0 || target.attachment.identifier.coherence is NonCoherent {
        after == before
    } else {
        exists|middle: MemoryWriterState, checkpointed: MemoryWriterState|
            #![trigger is_after_checkpoint(checkpointed, middle, target.attachment)]
            reads_are_logged(middle, before, target, offset, values.drop_last())
                && is_after_checkpoint(checkpointed, middle, target.attachment) && read_is_logged(
                after,
                checkpointed,
                target.attachment,
                (target.start + offset + values.len() - 1) as nat,
                values.last(),
            )
    }
}

/// Whether the memory writer gained a write of each value, each after a checkpoint, in its log in the allocation and among all its writes.
pub open spec fn writes_are_logged(
    after: MemoryWriterState,
    before: MemoryWriterState,
    target: MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
) -> bool
    decreases values.len(),
{
    if values.len() == 0 {
        after == before
    } else {
        exists|middle: MemoryWriterState, checkpointed: MemoryWriterState|
            #![trigger is_after_checkpoint(checkpointed, middle, target.attachment)]
            writes_are_logged(middle, before, target, offset, values.drop_last())
                && is_after_checkpoint(checkpointed, middle, target.attachment) && after
                == with_event(
                checkpointed,
                target.attachment,
                WriterEvent::Write(writes_to(checkpointed, target, offset, values).last()),
            )
    }
}

/// The writes of the values by the memory writer, each to its own byte of the target from the offset on.
pub open spec fn writes_to(
    writer_state: MemoryWriterState,
    target: MemoryViewTarget,
    offset: u64,
    bytes: Seq<u8>,
) -> Seq<ByteValue> {
    Seq::new(
        bytes.len(),
        |index: int|
            write_through(
                writer_state,
                target.attachment,
                (target.start + offset + index) as nat,
                bytes[index],
            ),
    )
}

} // verus!
