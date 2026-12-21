#![no_std]

mod byte_history;

use vstd::invariant::{AtomicInvariant, InvariantPredicate};
use vstd::open_atomic_invariant;
use vstd::prelude::*;

use wcontainers_memory_write_logs::allocation_ownership::*;
use wcontainers_memory_write_logs::allocation_ownership::{
    AddressSpaceEvidence as _, AllocationAttachmentFractionToken as _,
};
use wcontainers_memory_write_logs::memory_allocation::MemoryWriteLogs as _;
use wcontainers_memory_write_logs::memory_allocation::*;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs::memory_writer::*;
use wcontainers_memory_write_logs::writer_policy::*;
use wcontainers_memory_write_logs::*;
use wcontainers_memory_write_logs_atomic_invariant::{
    AttachmentFractionToken, MemoryWriteLogs, MemoryWriter,
};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

use crate::byte_history::*;

verus! {

/// What the bytes' logs are kept with: the contents they record and the attachment the bytes are reached through.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) ghost struct LogsKey {
    pub(crate) contents: Seq<u8>,
    pub(crate) attachment: AllocationAttachmentFraction,
}

/// The logs of the bytes' allocation, with the history that ties them to the contents.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct HeldLogs {
    pub(crate) tracked logs: MemoryWriteLogs,
    pub(crate) ghost history: ByteHistory,
}

/// The rule that the held logs are of the attachment's allocation and that their history keeps the contents.
pub(crate) struct KeepsContents;

impl InvariantPredicate<LogsKey, HeldLogs> for KeepsContents {
    closed spec fn inv(key: LogsKey, held: HeldLogs) -> bool {
        &&& held.logs.allocation_location()
            == key.attachment.ownership.allocation.identifier.location
        &&& keeps_contents(held.logs.logs(), held.history, key.contents, key.attachment)
    }
}

/// The attachment the bytes are reached through, and their allocation's logs, which any of its memory writers opens.
// VERUS: the plain build keeps the fields of a proof-only struct but erases the proof code that reads them, so the struct allows its unread fields.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct SliceProof {
    tracked attachment: AttachmentFractionToken,
    // VERUS: an invariant keeps its constant for life, so a write takes it out of the `Option` and puts back one made with the new contents.
    tracked logs: Option<AtomicInvariant<LogsKey, HeldLogs, KeepsContents>>,
}

/// Whether the proof holds the attachment and the logs of the contents, with every write allowed.
spec fn holds_contents(proof: SliceProof, contents: Seq<u8>) -> bool {
    let attachment = proof.attachment.attachment();
    &&& contents.len() <= usize::MAX
    &&& proof.logs is Some
    &&& proof.logs->Some_0.constant() == (LogsKey { contents, attachment })
    &&& proof.logs->Some_0.namespace() == allocation_write_logs_namespace()
    &&& attachment.owns_its_allocation()
    &&& attachment.identifier.coherence is Coherent
    &&& forall|write: ByteValue| #[trigger] (attachment.ownership.allocation.policy.allows)(write)
}

/// The bytes of the attachment from its start on.
spec fn target_of(attachment: AllocationAttachmentFraction, length: nat) -> MemoryViewTarget {
    MemoryViewTarget { attachment, start: 0, length: length as u64 }
}

/// The contents with the values in place of the bytes from the offset on.
spec fn written(contents: Seq<u8>, offset: int, values: Seq<u8>) -> Seq<u8> {
    Seq::new(
        contents.len(),
        |index: int|
            if offset <= index < offset + values.len() {
                values[index - offset]
            } else {
                contents[index]
            },
    )
}

/// A slice held exclusively, which a source or a sink reaches in place.
pub struct ExclusiveSlice<'bytes> {
    bytes: &'bytes mut [u8],
    proof: Tracked<SliceProof>,
}

impl<'bytes> ExclusiveSlice<'bytes> {
    #[verifier::type_invariant]
    spec fn holds_its_contents(self) -> bool {
        holds_contents(self.proof@, self.bytes@)
    }

    /// The values the bytes hold.
    spec fn contents(&self) -> Seq<u8> {
        self.bytes@
    }

    /// Makes the volatile bytes of a slice that the caller has with exclusive access while they live, in a new address space the memory writer is all of.
    #[allow(unused_variables, reason = "only proof code uses the memory writer, and the plain build has none")]
    pub fn new(bytes: &'bytes mut [u8], memory_writer: &mut MemoryWriter) -> (slice: ExclusiveSlice<
        'bytes,
    >)
        ensures
            slice.spec_view_target().start == 0,
            slice.spec_view_target().length == old(bytes)@.len(),
            slice.spec_view_target().attachment.ownership.is_fully_coherent(),
            forall|position: nat|
                position < old(bytes)@.len()
                    ==> #[trigger] slice.spec_view_target().attachment.ownership.allocation.policy_starting_values.index(
                    position,
                ) == ISet::<u8>::empty().insert(old(bytes)@[position as int]),
            has_exclusive_access(
                final(memory_writer).writer_state(),
                slice.spec_view_target().attachment,
            ),
            forall|write: ByteValue| #[trigger]
                (slice.spec_view_target().attachment.ownership.allocation.policy.allows)(write),
            slice.spec_view_target().attachment.ownership.allocation.policy.access_ordering is Parallel,
            ({
                let address_space = slice.spec_view_target().attachment.identifier.address_space;
                &&& !old(memory_writer).writer_state().belongs_to(address_space)
                &&& final(memory_writer).writer_state() == (MemoryWriterState {
                    memberships: old(memory_writer).writer_state().memberships.insert(
                        address_space,
                        final(memory_writer).writer_state().membership(address_space),
                    ),
                    ..old(memory_writer).writer_state()
                })
            }),
        no_unwind
    {
        let ghost contents = bytes@;
        let tracked proof;
        proof {
            vstd::slice::axiom_spec_len(&*bytes);
            assert(usize::MAX <= u64::MAX);
            let tracked (evidence, membership) = MemoryWriter::new_address_space();
            let address_space = evidence.identity();
            let unjoined = memory_writer.writer_state();
            memory_writer.lemma_membership_fraction_is_bounded(&membership);
            memory_writer.combine_membership(address_space, membership);
            let identifier = MemoryAllocationIdentifier {
                location: arbitrary(),
                machine: arbitrary(),
                length: contents.len() as u64,
                initial_contents: contents,
            };
            let policy = WriterPolicy {
                allows: |write: ByteValue| true,
                access_ordering: AccessOrdering::Parallel,
            };
            let tracked (ownership, mut logs, _turn) = MemoryWriter::new_allocation(
                identifier,
                policy,
            );
            let before = logs.logs();
            let tracked attachment = memory_writer.attach_first(
                &mut logs,
                ownership,
                &evidence,
                Coherence::Coherent,
            );
            let attached = memory_writer.writer_state();
            assert(attached.memberships =~= unjoined.memberships.insert(
                address_space,
                attached.membership(address_space),
            ));
            let history = ByteHistory {
                moments: |writer: MemoryWriterIdentifier, index: int| 0,
                now: 1,
                latest_write: |position: int| None,
                read_write: |writer: MemoryWriterIdentifier, index: int| None,
            };
            assert forall|writer: MemoryWriterIdentifier, index: int|
                !#[trigger] is_access(logs.logs(), writer, index) by {
                if is_access(logs.logs(), writer, index) {
                    lemma_access_kept(before, logs.logs(), writer, index);
                }
            }
            assert forall|writer: MemoryWriterIdentifier, index: int, position: int|
                !#[trigger] is_write_to(logs.logs(), writer, index, position) by {
                if is_write_to(logs.logs(), writer, index, position) {
                    assert(is_access(logs.logs(), writer, index));
                }
            }
            assert forall|writer: MemoryWriterIdentifier, index: int|
                !#[trigger] is_read(logs.logs(), writer, index) by {
                if is_read(logs.logs(), writer, index) {
                    assert(is_access(logs.logs(), writer, index));
                }
            }
            let key = LogsKey { contents, attachment: attachment.attachment() };
            assert(keeps_contents(logs.logs(), history, contents, key.attachment));
            let tracked held = HeldLogs { logs, history };
            assert(has_exclusive_access(attached, attachment.attachment()));
            assert forall|position: nat| position < contents.len() implies #[trigger] attachment.attachment().ownership.allocation.policy_starting_values.index(
                position,
            ) == ISet::<u8>::empty().insert(contents[position as int]) by {
                assert(identifier.initial_values().index(position) == ISet::<u8>::empty().insert(
                    contents[position as int],
                ));
            }
            let tracked logs_invariant = AtomicInvariant::<_, _, KeepsContents>::new(
                key,
                held,
                allocation_write_logs_namespace(),
            );
            proof = SliceProof { attachment, logs: Some(logs_invariant) };
        }
        ExclusiveSlice { bytes, proof: Tracked(proof) }
    }
}

/// Records the reads of the values from the offset on, each after a checkpoint, in the held logs of the contents.
proof fn record_reads(
    tracked memory_writer: &mut MemoryWriter,
    tracked held: &mut HeldLogs,
    tracked attachment: &AttachmentFractionToken,
    contents: Seq<u8>,
    offset: u64,
    values: Seq<u8>,
)
    requires
        KeepsContents::inv(LogsKey { contents, attachment: attachment.attachment() }, *old(held)),
        attachment.attachment().owns_its_allocation(),
        attachment.attachment().identifier.coherence is Coherent,
        forall|write: ByteValue| #[trigger]
            (attachment.attachment().ownership.allocation.policy.allows)(write),
        may_access(old(memory_writer).writer_state(), attachment.attachment()),
        offset + values.len() <= contents.len(),
        values == contents.subrange(offset as int, offset + values.len()),
    ensures
        KeepsContents::inv(LogsKey { contents, attachment: attachment.attachment() }, *final(held)),
        reads_are_logged(
            final(memory_writer).writer_state(),
            old(memory_writer).writer_state(),
            target_of(attachment.attachment(), contents.len()),
            offset,
            values,
        ),
        final(memory_writer).writer_state() == (MemoryWriterState {
            memberships: old(memory_writer).writer_state().memberships.insert(
                attachment.attachment().identifier.address_space,
                final(memory_writer).writer_state().membership(attachment.attachment().identifier.address_space),
            ),
            ..old(memory_writer).writer_state()
        }),
    decreases values.len(),
{
    let target = target_of(attachment.attachment(), contents.len());
    if values.len() == 0 {
        assert(old(memory_writer).writer_state().memberships.insert(
            attachment.attachment().identifier.address_space,
            old(memory_writer).writer_state().membership(attachment.attachment().identifier.address_space),
        ) =~= old(memory_writer).writer_state().memberships);
    }
    if values.len() > 0 {
        let last = values.len() - 1;
        assert(values.drop_last() =~= contents.subrange(offset as int, offset + last));
        record_reads(memory_writer, held, attachment, contents, offset, values.drop_last());
        let middle = memory_writer.writer_state();
        let unchecked = held.logs.logs();
        memory_writer.observe_checkpoint(&mut held.logs, attachment);
        lemma_checkpoint_keeps_contents(
            unchecked,
            held.logs.logs(),
            held.history,
            contents,
            attachment.attachment(),
        );
        held.history = after_checkpoint(unchecked, held.history);
        let checkpointed = memory_writer.writer_state();
        let position = offset + last;
        let value = values.last();
        assert(value == contents[position]);
        held.logs.lemma_is_consistent();
        let logs = held.logs.logs();
        let allocation = attachment.attachment().ownership.allocation;
        let address_space = attachment.attachment().identifier.address_space;
        let membership = checkpointed.membership(address_space);
        let location = allocation.identifier.location;
        lemma_contents_are_possible(
            logs,
            held.history,
            contents,
            attachment.attachment(),
            position,
            followed(membership.log(location), membership.identifier(location)),
        );
        assert(logs_allow_read(
            logs,
            allocation.policy.allows,
            membership.identifier(location),
            membership.log(location),
            membership.known_sealed_logs.index(location),
            allocation,
            position as nat,
            value,
        ));
        memory_writer.observe_read(&mut held.logs, attachment, position as nat, value);
        let after = memory_writer.writer_state();
        let identifier = membership.identifier(location);
        let read = WriterEvent::Read(
            write_through(checkpointed, attachment.attachment(), position as nat, value),
        );
        if after.membership(address_space).log(location) == membership.log(location) {
            assert(held.logs.logs() =~= logs);
        } else {
            let possible = choose|possible: WriterEventLogs| #[trigger]
                logs_allow_read(
                    possible,
                    allocation.policy.allows,
                    membership.identifier(location),
                    membership.log(location),
                    membership.known_sealed_logs.index(location),
                    allocation,
                    position as nat,
                    value,
                ) && {
                    &&& after == if has_exclusive_access(checkpointed, attachment.attachment())
                        && has_non_coherent_write(possible, allocation.policy_epoch) {
                        checkpointed
                    } else {
                        with_event(checkpointed, attachment.attachment(), read)
                    }
                };
            assert(after == with_event(checkpointed, attachment.attachment(), read));
            assert(held.logs.logs() == with_added(logs, identifier, read));
            lemma_access_keeps_contents(
                logs,
                held.history,
                contents,
                attachment.attachment(),
                identifier,
                read,
            );
            held.history = after_access(logs, held.history, identifier, read);
        }
        assert(is_after_checkpoint(checkpointed, middle, target.attachment));
        let space = attachment.attachment().identifier.address_space;
        assert(memory_writer.writer_state().memberships =~= old(memory_writer).writer_state().memberships.insert(
            space,
            memory_writer.writer_state().membership(space),
        ));
    }
}

/// Records the writes of the values from the offset on, each after a checkpoint, in the held logs of the contents.
proof fn record_writes(
    tracked memory_writer: &mut MemoryWriter,
    tracked held: &mut HeldLogs,
    tracked attachment: &AttachmentFractionToken,
    contents: Seq<u8>,
    offset: u64,
    values: Seq<u8>,
)
    requires
        KeepsContents::inv(LogsKey { contents, attachment: attachment.attachment() }, *old(held)),
        attachment.attachment().owns_its_allocation(),
        attachment.attachment().identifier.coherence is Coherent,
        forall|write: ByteValue| #[trigger]
            (attachment.attachment().ownership.allocation.policy.allows)(write),
        may_access(old(memory_writer).writer_state(), attachment.attachment()),
        offset + values.len() <= contents.len(),
    ensures
        KeepsContents::inv(
            LogsKey {
                contents: written(contents, offset as int, values),
                attachment: attachment.attachment(),
            },
            *final(held),
        ),
        writes_are_logged(
            final(memory_writer).writer_state(),
            old(memory_writer).writer_state(),
            target_of(attachment.attachment(), contents.len()),
            offset,
            values,
        ),
    decreases values.len(),
{
    let target = target_of(attachment.attachment(), contents.len());
    if values.len() == 0 {
        assert(written(contents, offset as int, values) =~= contents);
    } else {
        let last = values.len() - 1;
        record_writes(memory_writer, held, attachment, contents, offset, values.drop_last());
        let before = written(contents, offset as int, values.drop_last());
        let middle = memory_writer.writer_state();
        let unchecked = held.logs.logs();
        memory_writer.observe_checkpoint(&mut held.logs, attachment);
        lemma_checkpoint_keeps_contents(
            unchecked,
            held.logs.logs(),
            held.history,
            before,
            attachment.attachment(),
        );
        held.history = after_checkpoint(unchecked, held.history);
        let checkpointed = memory_writer.writer_state();
        let position = offset + last;
        let value = values.last();
        held.logs.lemma_is_consistent();
        let logs = held.logs.logs();
        let address_space = attachment.attachment().identifier.address_space;
        let location = attachment.attachment().ownership.allocation.identifier.location;
        let identifier = checkpointed.membership(address_space).identifier(location);
        let write = WriterEvent::Write(
            write_through(checkpointed, attachment.attachment(), position as nat, value),
        );
        memory_writer.observe_write(&mut held.logs, attachment, position as nat, value);
        assert(held.logs.logs() == with_added(logs, identifier, write));
        lemma_access_keeps_contents(
            logs,
            held.history,
            before,
            attachment.attachment(),
            identifier,
            write,
        );
        held.history = after_access(logs, held.history, identifier, write);
        assert(contents_after(before, write) =~= written(contents, offset as int, values));
        assert(is_after_checkpoint(checkpointed, middle, target.attachment));
        assert(writes_to(checkpointed, target, offset, values).last() == write_through(
            checkpointed,
            attachment.attachment(),
            position as nat,
            value,
        ));
    }
}

/// Writes the values to the bytes from the offset on, and records each write in the bytes' logs.
#[allow(unused_variables, reason = "only proof code uses the memory writer and the proof, and the plain build has none")]
#[allow(reviewable::proof_only_argument, reason = "VERUS lends a field of a type with an invariant only as a call argument, so the store and its record share one call")]
fn write_logged(
    bytes: &mut [u8],
    proof: &mut Tracked<SliceProof>,
    memory_writer: &mut MemoryWriter,
    offset: u64,
    values: &[u8],
)
    requires
        holds_contents(old(proof)@, old(bytes)@),
        offset + values@.len() <= old(bytes)@.len(),
        may_access(old(memory_writer).writer_state(), old(proof)@.attachment.attachment()),
    ensures
        holds_contents(final(proof)@, final(bytes)@),
        final(proof)@.attachment.attachment() == old(proof)@.attachment.attachment(),
        final(bytes)@.len() == old(bytes)@.len(),
        writes_are_logged(
            final(memory_writer).writer_state(),
            old(memory_writer).writer_state(),
            target_of(old(proof)@.attachment.attachment(), old(bytes)@.len()),
            offset,
            values@,
        ),
    no_unwind
{
    proof {
        assert(usize::MAX <= u64::MAX);
    }
    // VERUS: vstd's specification of `copy_from_slice` does not mark it as never unwinding, so the bytes are copied one at a time.
    let start = offset as usize;
    let mut index = usize::MIN;
    while index < values.len()
        invariant
            bytes@.len() == old(bytes)@.len(),
            bytes@.len() <= usize::MAX,
            start == offset,
            start + values@.len() <= bytes@.len(),
            index <= values@.len(),
            forall|position: int|
                0 <= position < bytes@.len() ==> #[trigger] bytes@[position] == if start <= position
                    < start + index {
                    values@[position - start]
                } else {
                    old(bytes)@[position]
                },
        decreases values@.len() - index,
    {
        bytes[start + index] = values[index];
        index += 1;
    }
    proof {
        assert(bytes@ =~= written(old(bytes)@, offset as int, values@));
        let tracked logs_invariant = proof.borrow_mut().logs.tracked_take();
        let tracked mut held = logs_invariant.into_inner();
        record_writes(
            memory_writer,
            &mut held,
            &proof.borrow().attachment,
            old(bytes)@,
            offset,
            values@,
        );
        let key = LogsKey { contents: bytes@, attachment: proof@.attachment.attachment() };
        let tracked renewed = AtomicInvariant::<_, _, KeepsContents>::new(
            key,
            held,
            allocation_write_logs_namespace(),
        );
        proof.borrow_mut().logs = Some(renewed);
    }
}

/// Copies the bytes of the other slice from its offset to the bytes from the offset on, and records each read and write.
#[allow(unused_variables, reason = "only proof code uses the memory writer and the proof, and the plain build has none")]
#[allow(reviewable::proof_only_argument, reason = "VERUS lends a field of a type with an invariant only as a call argument, so the store and its record share one call")]
fn copy_and_record(
    bytes: &mut [u8],
    proof: &mut Tracked<SliceProof>,
    memory_writer: &mut MemoryWriter,
    offset: u64,
    source: &ExclusiveSlice,
    source_offset: u64,
    length: usize,
)
    requires
        holds_contents(old(proof)@, old(bytes)@),
        offset + length <= old(bytes)@.len(),
        source_offset + length <= source.contents().len(),
        may_access(old(memory_writer).writer_state(), old(proof)@.attachment.attachment()),
        may_access(old(memory_writer).writer_state(), source.proof@.attachment.attachment()),
    ensures
        holds_contents(final(proof)@, final(bytes)@),
        final(proof)@.attachment.attachment() == old(proof)@.attachment.attachment(),
        final(bytes)@.len() == old(bytes)@.len(),
        exists|values: Seq<u8>, read: MemoryWriter|
            {
                &&& values.len() == length
                &&& #[trigger] reads_are_logged(
                    read.writer_state(),
                    old(memory_writer).writer_state(),
                    target_of(source.proof@.attachment.attachment(), source.contents().len()),
                    source_offset,
                    values,
                )
                &&& writes_are_logged(
                    final(memory_writer).writer_state(),
                    read.writer_state(),
                    target_of(old(proof)@.attachment.attachment(), old(bytes)@.len()),
                    offset,
                    values,
                )
            },
    no_unwind
{
    proof {
        use_type_invariant(source);
        assert(usize::MAX <= u64::MAX);
    }
    let start = offset as usize;
    let source_start = source_offset as usize;
    let ghost values = source.bytes@.subrange(source_start as int, source_start + length);
    // VERUS: vstd's specification of `copy_from_slice` does not mark it as never unwinding, so the bytes are copied one at a time.
    let mut index = usize::MIN;
    while index < length
        invariant
            bytes@.len() == old(bytes)@.len(),
            bytes@.len() <= usize::MAX,
            source.bytes@.len() <= usize::MAX,
            start == offset,
            source_start == source_offset,
            start + length <= bytes@.len(),
            source_start + length <= source.bytes@.len(),
            values == source.bytes@.subrange(source_start as int, source_start + length),
            index <= length,
            forall|position: int|
                0 <= position < bytes@.len() ==> #[trigger] bytes@[position] == if start <= position
                    < start + index {
                    values[position - start]
                } else {
                    old(bytes)@[position]
                },
        decreases length - index,
    {
        bytes[start + index] = source.bytes[source_start + index];
        index += 1;
    }
    let ghost unread = memory_writer.writer_state();
    open_atomic_invariant!(source.proof.borrow().logs.tracked_borrow() => held => {
        proof {
            record_reads(
                memory_writer,
                &mut held,
                &source.proof.borrow().attachment,
                source.bytes@,
                source_offset,
                values,
            );
        }
    });
    let ghost read = *memory_writer;
    proof {
        assert(bytes@ =~= written(old(bytes)@, offset as int, values));
        let tracked logs_invariant = proof.borrow_mut().logs.tracked_take();
        let tracked mut held = logs_invariant.into_inner();
        record_writes(
            memory_writer,
            &mut held,
            &proof.borrow().attachment,
            old(bytes)@,
            offset,
            values,
        );
        let key = LogsKey { contents: bytes@, attachment: proof@.attachment.attachment() };
        let tracked renewed = AtomicInvariant::<_, _, KeepsContents>::new(
            key,
            held,
            allocation_write_logs_namespace(),
        );
        proof.borrow_mut().logs = Some(renewed);
        assert(reads_are_logged(
            read.writer_state(),
            unread,
            target_of(source.proof@.attachment.attachment(), source.bytes@.len()),
            source_offset,
            values,
        ));
    }
}

/// A slice held exclusively, which a source or a sink reaches in place.
impl VolatileBytes for ExclusiveSlice<'_> {
    type MemoryWriter = MemoryWriter;

    // A slice of this program's own memory is ordinary cached memory, so its bytes are coherent.
    open spec fn coherence() -> Coherence {
        Coherence::Coherent
    }

    closed spec fn spec_view_target(&self) -> MemoryViewTarget {
        target_of(self.proof@.attachment.attachment(), self.bytes@.len())
    }

    proof fn lemma_attachment_has_coherence_of_bytes(tracked &self) {
        use_type_invariant(self);
    }

    fn len(&self) -> u64 {
        proof {
            use_type_invariant(self);
            assert(usize::MAX <= u64::MAX);
        }
        self.bytes.len() as u64
    }

    fn read_array_at<const LENGTH: usize>(
        &self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
    ) -> [u8; LENGTH] {
        let mut bytes: [u8; LENGTH] = wcontainers_standard_library_assumptions::fill_array(u8::MIN);
        self.read_at(memory_writer, offset, &mut bytes);
        bytes
    }

    #[allow(unused_variables, reason = "only proof code uses the memory writer, and the plain build has none")]
    fn read_at(&self, memory_writer: &mut MemoryWriter, offset: u64, into: &mut [u8]) {
        proof {
            use_type_invariant(self);
            assert(usize::MAX <= u64::MAX);
        }
        let start = offset as usize;
        let mut index = usize::MIN;
        // VERUS: vstd's specification of `copy_from_slice` does not mark it as never unwinding, so the bytes are copied one at a time.
        while index < into.len()
            invariant
                into@.len() == old(into)@.len(),
                start == offset,
                start + into@.len() <= self.bytes@.len(),
                self.bytes@.len() <= usize::MAX,
                index <= into@.len(),
                forall|position: int|
                    0 <= position < index ==> #[trigger] into@[position] == self.bytes@[start
                        + position],
            decreases into@.len() - index,
        {
            into[index] = self.bytes[start + index];
            index += 1;
        }
        proof {
            assert(into@ =~= self.bytes@.subrange(start as int, start + into@.len()));
        }
        open_atomic_invariant!(self.proof.borrow().logs.tracked_borrow() => held => {
            proof {
                record_reads(
                    memory_writer,
                    &mut held,
                    &self.proof.borrow().attachment,
                    self.bytes@,
                    offset,
                    into@,
                );
            }
        });
    }
}

/// A slice held exclusively, which a source or a sink reaches in place.
impl VolatileBytesMut for ExclusiveSlice<'_> {
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    ) {
        // VERUS: vstd marks `as_slice`, but not the coercion of `&bytes`, as never unwinding, so the slice is taken with `as_slice`.
        self.write_at(memory_writer, offset, bytes.as_slice());
    }

    fn write_at(&mut self, memory_writer: &mut MemoryWriter, offset: u64, bytes: &[u8]) {
        proof {
            use_type_invariant(&*self);
        }
        // VERUS: a field of a struct with a type invariant is lent mutably only as an argument of a call, so the write is a call that takes both fields.
        write_logged(self.bytes, &mut self.proof, memory_writer, offset, bytes);
    }

    fn copy_from(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) {
        proof {
            use_type_invariant(&*self);
            use_type_invariant(source);
            assert(wcontainers_memory_write_logs::may_write(
                memory_writer.writer_state(),
                self.spec_view_target(),
                offset,
                Seq::<u8>::empty(),
            ));
        }
        // VERUS: a field of a struct with a type invariant is lent mutably only as an argument of a call, so the write is a call that takes both fields.
        copy_and_record(
            self.bytes,
            &mut self.proof,
            memory_writer,
            offset,
            source,
            source_offset,
            length,
        );
    }
}

} // verus!
