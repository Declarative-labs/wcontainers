//! The proof steps of the views, which record each copy and each change to a view's attachment.
//!
//! A copy records its reads and writes in the held logs; a view's attachment divides, adds, moves to another address
//! space, is destroyed and takes a new writer policy.
use vstd::invariant::InvariantPredicate;
use vstd::prelude::*;
use vstd::resource::map::GhostPersistentPointsTo;
use wcontainers_memory_write_logs::allocation_ownership::*;
use wcontainers_memory_write_logs::allocation_ownership::{
    AddressSpaceToken as _, AllocationAttachmentFractionToken as _,
    AllocationOwnershipFractionToken as _,
};
use wcontainers_memory_write_logs::memory_allocation::MemoryWriteLogs as _;
use wcontainers_memory_write_logs::memory_allocation::*;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs::memory_writer::*;
use wcontainers_memory_write_logs::writer_policy::*;
use wcontainers_memory_write_logs::*;
use wcontainers_memory_write_logs_atomic_invariant::{
    AddressSpaceToken, AttachmentFractionToken, MemoryWriteLogs, MemoryWriter,
};

use crate::{HeldLogs, KeepsLogs, LogsKey, PointerProof};

verus! {

/// Whether every log of the earlier logs is the start of the same writer's log in the later ones.
pub(crate) open spec fn extends(later: WriterEventLogs, earlier: WriterEventLogs) -> bool {
    forall|writer: MemoryWriterIdentifier| #[trigger]
        earlier.contains_key(writer) ==> later.contains_key(writer) && earlier.index(
            writer,
        )@.is_prefix_of(later.index(writer)@)
}

/// What `MemoryWriter::observe_read` requires of a value read with exclusive access: one possible for the logs, unless a write was non-coherent.
pub(crate) open spec fn exclusive_read_is_possible(
    writer_state: MemoryWriterState,
    logs: WriterEventLogs,
    attachment: AllocationAttachmentFraction,
    position: nat,
    value: u8,
) -> bool {
    let membership = writer_state.membership(attachment.identifier.address_space);
    let allocation = attachment.ownership.allocation;
    let location = allocation.identifier.location;
    has_exclusive_access(writer_state, attachment) && !has_non_coherent_write(
        logs,
        allocation.policy_epoch,
    ) ==> is_possible_value(
        logs,
        followed(membership.log(location), membership.identifier(location)),
        allocation,
        position,
        value,
    )
}

/// What `MemoryWriter::observe_read` requires of a value read beside other writers: some logs that extend what the memory writer knows allow it.
pub(crate) open spec fn shared_read_is_allowed(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
    position: nat,
    value: u8,
) -> bool {
    let membership = writer_state.membership(attachment.identifier.address_space);
    let allocation = attachment.ownership.allocation;
    let location = allocation.identifier.location;
    !has_exclusive_access(writer_state, attachment) ==> exists|possible: WriterEventLogs|
     #[trigger]
        logs_allow_read(
            possible,
            allocation.policy.allows,
            membership.identifier(location),
            membership.log(location),
            membership.known_sealed_logs.index(location),
            allocation,
            position,
            value,
        )
}

/// The memory writer after reads of the values from the position on, each right after the one before.
pub(crate) open spec fn after_reads(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
    position: nat,
    values: Seq<u8>,
) -> MemoryWriterState
    decreases values.len(),
{
    if values.len() == 0 {
        writer_state
    } else {
        let before = after_reads(writer_state, attachment, position, values.drop_last());
        with_event(
            before,
            attachment,
            WriterEvent::Read(
                write_through(
                    before,
                    attachment,
                    (position + values.len() - 1) as nat,
                    values.last(),
                ),
            ),
        )
    }
}

/// The memory writer with its log in the attachment's allocation replaced by the given one.
pub(crate) open spec fn with_log(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
    log: WriterEventLog,
) -> MemoryWriterState {
    let address_space = attachment.identifier.address_space;
    let allocation = attachment.ownership.allocation.identifier.location;
    let membership = writer_state.membership(address_space);
    MemoryWriterState {
        memberships: writer_state.memberships.insert(
            address_space,
            AddressSpaceMembership {
                logs: membership.logs.insert(allocation, (membership.identifier(allocation), log)),
                ..membership
            },
        ),
        ..writer_state
    }
}

/// Whether the longer events are the events with reads added, each of a position below the bound.
pub(crate) open spec fn adds_reads_below(
    events: Seq<WriterEvent>,
    longer: Seq<WriterEvent>,
    bound: nat,
) -> bool {
    &&& events.len() <= longer.len()
    &&& longer.take(events.len() as int) == events
    &&& forall|index: int|
        events.len() <= index < longer.len() ==> #[trigger] longer[index] is Read
            && longer[index]->Read_0.position < bound
}

/// Whether the memory writer's log in the allocation is checkpointed and counts in full each sealed log it knows.
pub(crate) open spec fn is_current(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
) -> bool {
    let membership = writer_state.membership(attachment.identifier.address_space);
    let allocation = attachment.ownership.allocation.identifier.location;
    &&& is_checkpointed(writer_state, attachment)
    &&& membership.non_exclusive_checkpoints.get(allocation) == if has_exclusive_access(
        writer_state,
        attachment,
    ) {
        None
    } else {
        Some(attachment.identifier)
    }
    &&& forall|other: MemoryWriterIdentifier| #[trigger]
        membership.known_sealed_logs.index(allocation).contains_key(other) ==> count(
            membership.log(allocation).counts(),
            other,
        ) == membership.known_sealed_logs.index(allocation).index(other)@.len()
}

/// Shows that the address of a later position is the address of an earlier one moved on by the difference.
pub(crate) proof fn lemma_address_of_later(base: usize, start: nat, offset: nat)
    requires
        start + offset <= usize::MAX,
    ensures
        crate::address_of(base, start).wrapping_add(offset as usize) == crate::address_of(
            base,
            start + offset,
        ),
{
}

/// Shows that a log is the start of a log that starts with it.
proof fn lemma_extends_is_transitive(
    later: WriterEventLogs,
    middle: WriterEventLogs,
    earlier: WriterEventLogs,
)
    requires
        extends(later, middle),
        extends(middle, earlier),
    ensures
        extends(later, earlier),
{
    assert forall|writer: MemoryWriterIdentifier| #[trigger]
        earlier.contains_key(writer) implies later.contains_key(writer) && earlier.index(
        writer,
    )@.is_prefix_of(later.index(writer)@) by {
        let a = earlier.index(writer)@;
        let b = middle.index(writer)@;
        let c = later.index(writer)@;
        assert(a =~= b.subrange(0, a.len() as int));
        assert(b =~= c.subrange(0, b.len() as int));
        assert(a =~= c.subrange(0, a.len() as int));
    }
}

/// Shows that logs gaining only checkpoints and seals start with the logs they were.
proof fn lemma_checkpoints_extend(before: WriterEventLogs, after: WriterEventLogs)
    requires
        adds_only_checkpoints_to_logs(before, after),
    ensures
        extends(after, before),
{
    assert forall|writer: MemoryWriterIdentifier| #[trigger]
        before.contains_key(writer) implies after.contains_key(writer) && before.index(
        writer,
    )@.is_prefix_of(after.index(writer)@) by {
        assert(adds_only_checkpoints(before.index(writer)@, after.index(writer)@));
    }
}

/// Shows that logs whose one log grew start with the logs they were.
proof fn lemma_log_growth_extends(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    longer: WriterEventLog,
)
    requires
        logs.contains_key(writer),
        logs.index(writer)@.is_prefix_of(longer@),
    ensures
        extends(logs.insert(writer, longer), logs),
{
    assert forall|other: MemoryWriterIdentifier| #[trigger]
        logs.contains_key(other) implies logs.insert(writer, longer).contains_key(other)
        && logs.index(other)@.is_prefix_of(logs.insert(writer, longer).index(other)@) by {
        if other != writer {
            assert(logs.index(other)@ =~= logs.index(other)@.subrange(
                0,
                logs.index(other)@.len() as int,
            ));
        }
    }
}

/// Shows that the held logs keep their predicate when the logs grow into ones that start with them.
proof fn lemma_growth_keeps_snapshots(key: LogsKey, before: HeldLogs, after: HeldLogs)
    requires
        KeepsLogs::inv(key, before),
        after.logs.allocation_location() == before.logs.allocation_location(),
        after.snapshots == before.snapshots,
        after.taken == before.taken,
        extends(after.logs.logs(), before.logs.logs()),
    ensures
        KeepsLogs::inv(key, after),
{
    assert forall|snapshot: nat| #[trigger] after.snapshots@.contains_key(snapshot) implies {
        &&& snapshot < after.taken
        &&& extends(after.logs.logs(), after.snapshots@.index(snapshot))
        &&& logs_are_consistent(after.snapshots@.index(snapshot))
    } by {
        lemma_extends_is_transitive(
            after.logs.logs(),
            before.logs.logs(),
            before.snapshots@.index(snapshot),
        );
    }
}

/// Shows that the events with reads, writes or nothing added after them have the same latest checkpoint and counts.
proof fn lemma_accesses_keep_counts(events: Seq<WriterEvent>, event: WriterEvent)
    requires
        !(event is Checkpoint),
    ensures
        last_checkpoint(events.push(event)) == last_checkpoint(events),
        WriterEventLog(events.push(event)).counts() == WriterEventLog(events).counts(),
{
    assert(events.push(event).drop_last() =~= events);
    let latest = last_checkpoint(events);
    if latest >= 0 {
        lemma_last_checkpoint_bounds(events);
        assert(events.push(event)[latest] == events[latest]);
    }
}

/// Shows that the latest checkpoint, if any, is a checkpoint among the events.
proof fn lemma_last_checkpoint_bounds(events: Seq<WriterEvent>)
    ensures
        -1 <= last_checkpoint(events) < events.len(),
        last_checkpoint(events) >= 0 ==> events[last_checkpoint(events)] is Checkpoint,
    decreases events.len(),
{
    if events.len() > 0 && !(events.last() is Checkpoint) {
        lemma_last_checkpoint_bounds(events.drop_last());
        if last_checkpoint(events) >= 0 {
            assert(events.drop_last()[last_checkpoint(events)] == events[last_checkpoint(events)]);
        }
    }
}

/// Shows that a read or a write keeps the memory writer current, with the same access and knowledge.
proof fn lemma_access_keeps_current(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
    event: WriterEvent,
)
    requires
        is_current(writer_state, attachment),
        event is Read || event is Write,
    ensures
        is_current(with_event(writer_state, attachment, event), attachment),
        has_exclusive_access(with_event(writer_state, attachment, event), attachment)
            == has_exclusive_access(writer_state, attachment),
        with_event(writer_state, attachment, event).identity == writer_state.identity,
        with_event(writer_state, attachment, event).memberships.dom()
            == writer_state.memberships.dom(),
        may_access(with_event(writer_state, attachment, event), attachment) == may_access(
            writer_state,
            attachment,
        ),
{
    let after = with_event(writer_state, attachment, event);
    let address_space = attachment.identifier.address_space;
    let allocation = attachment.ownership.allocation.identifier.location;
    let log = writer_state.membership(address_space).log(allocation);
    lemma_accesses_keep_counts(log@, event);
    assert(after.membership(address_space).log(allocation)@ == log@.push(event));
    assert forall|space: AddressSpaceLoc| #[trigger]
        after.membership(space).membership_fraction == writer_state.membership(
            space,
        ).membership_fraction by {
        if space != address_space {
            assert(after.membership(space) == writer_state.membership(space));
        }
    }
    assert(after.memberships.dom() =~= writer_state.memberships.dom());
    assert(has_exclusive_access(after, attachment) == has_exclusive_access(
        writer_state,
        attachment,
    ));
}

/// Shows that a current memory writer is after a checkpoint that adds nothing.
proof fn lemma_current_is_after_checkpoint(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
)
    requires
        is_current(writer_state, attachment),
    ensures
        is_after_checkpoint(writer_state, writer_state, attachment),
{
    let address_space = attachment.identifier.address_space;
    let allocation = attachment.ownership.allocation.identifier.location;
    let membership = writer_state.membership(address_space);
    assert(writer_state.memberships.insert(address_space, membership) =~= writer_state.memberships);
    if has_exclusive_access(writer_state, attachment) {
        assert(membership.non_exclusive_checkpoints.remove(allocation)
            =~= membership.non_exclusive_checkpoints);
    } else {
        assert(membership.non_exclusive_checkpoints.insert(allocation, attachment.identifier)
            =~= membership.non_exclusive_checkpoints);
    }
    assert(adds_only_checkpoints(membership.log(allocation)@, membership.log(allocation)@)) by {
        assert(membership.log(allocation)@.take(membership.log(allocation)@.len() as int)
            =~= membership.log(allocation)@);
    }
}

/// Shows that a memory writer just after a checkpoint is current.
proof fn lemma_checkpoint_is_current(
    after: MemoryWriterState,
    before: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
)
    requires
        is_after_checkpoint(after, before, attachment),
    ensures
        is_current(after, attachment),
        after.identity == before.identity,
        after.memberships.dom() == before.memberships.dom(),
        may_access(after, attachment) == may_access(before, attachment),
{
    let address_space = attachment.identifier.address_space;
    assert(after.memberships.dom() =~= before.memberships.dom());
}

/// Shows that the logs a memory writer with exclusive access found, which the logs now start with, are the logs now.
proof fn lemma_exclusive_logs_are_kept(
    found: WriterEventLogs,
    current: WriterEventLogs,
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
)
    requires
        are_logs_of_exclusive_writer(found, writer_state, attachment),
        are_logs_of_exclusive_writer(current, writer_state, attachment),
        logs_are_consistent(found),
        extends(current, found),
    ensures
        current == found,
{
    let membership = writer_state.membership(attachment.identifier.address_space);
    let allocation = attachment.ownership.allocation.identifier.location;
    let own = membership.identifier(allocation);
    let log = membership.log(allocation);
    assert forall|writer: MemoryWriterIdentifier|
        current.contains_key(writer) implies #[trigger] found.contains_key(writer) by {
        if writer != own {
            assert(current.index(writer).is_sealed());
            assert(count(log.counts(), writer) == current.index(writer)@.len());
            lemma_last_checkpoint_bounds(log@);
            let latest = last_checkpoint(log@);
            if latest < 0 {
                assert(log.counts() == WriterEventCounts::empty());
            } else {
                assert(found.index(own)@[latest] == log@[latest]);
                assert(checkpoint_count(found.index(own)@[latest], writer) > 0);
            }
        }
    }
    assert forall|writer: MemoryWriterIdentifier| #[trigger]
        found.contains_key(writer) implies current.contains_key(writer) && current.index(writer)
        == found.index(writer) by {
        assert(current.contains_key(writer) && found.index(writer)@.is_prefix_of(
            current.index(writer)@,
        ));
        if writer != own {
            let short = found.index(writer)@;
            let long = current.index(writer)@;
            assert(found.index(writer).is_sealed() && count(log.counts(), writer) == short.len());
            assert(current.index(writer).is_sealed() && count(log.counts(), writer) == long.len());
            assert(short =~= long.subrange(0, short.len() as int));
            assert(short =~= long);
            assert(current.index(writer) == WriterEventLog(long));
            assert(found.index(writer) == WriterEventLog(short));
        } else {
            assert(current.index(own) == log);
            assert(found.index(own) == log);
        }
    }
    assert(current.dom() =~= found.dom());
    assert(current =~= found);
}

/// Makes a checkpoint in the held logs, and a snapshot of the logs as they then are.
pub(crate) proof fn checkpoint_and_snapshot(
    tracked memory_writer: &mut MemoryWriter,
    tracked held: &mut HeldLogs,
    tracked attachment: &AttachmentFractionToken,
    key: LogsKey,
) -> (tracked snapshot: GhostPersistentPointsTo<nat, WriterEventLogs>)
    requires
        KeepsLogs::inv(key, *old(held)),
        key.location == attachment.attachment().ownership.allocation.identifier.location,
        attachment.attachment().owns_its_allocation(),
        may_access(old(memory_writer).writer_state(), attachment.attachment()),
    ensures
        KeepsLogs::inv(key, *final(held)),
        is_after_checkpoint(
            final(memory_writer).writer_state(),
            old(memory_writer).writer_state(),
            attachment.attachment(),
        ),
        logs_have_log(
            final(held).logs.logs(),
            final(memory_writer).writer_state(),
            attachment.attachment(),
        ),
        snapshot.id() == key.snapshots,
        snapshot@.1 == final(held).logs.logs(),
        logs_are_consistent(final(held).logs.logs()),
        has_exclusive_access(final(memory_writer).writer_state(), attachment.attachment())
            ==> are_logs_of_exclusive_writer(
            final(held).logs.logs(),
            final(memory_writer).writer_state(),
            attachment.attachment(),
        ),
{
    let before = held.logs.logs();
    let old_held = *held;
    memory_writer.observe_checkpoint(&mut held.logs, attachment);
    let after = held.logs.logs();
    lemma_checkpoints_extend(before, after);
    lemma_growth_keeps_snapshots(key, old_held, *held);
    held.logs.lemma_is_consistent();
    if has_exclusive_access(memory_writer.writer_state(), attachment.attachment()) {
        memory_writer.lemma_exclusive_access_knows_the_logs(&held.logs, attachment);
    }
    let grown = *held;
    let tracked point = held.snapshots.insert(held.taken, after);
    held.taken = held.taken + 1;
    assert forall|snapshot: nat| #[trigger] held.snapshots@.contains_key(snapshot) implies {
        &&& snapshot < held.taken
        &&& extends(held.logs.logs(), held.snapshots@.index(snapshot))
        &&& logs_are_consistent(held.snapshots@.index(snapshot))
    } by {
        if snapshot == grown.taken {
            assert forall|writer: MemoryWriterIdentifier| #[trigger]
                after.contains_key(writer) implies after.contains_key(writer) && after.index(
                writer,
            )@.is_prefix_of(after.index(writer)@) by {
                assert(after.index(writer)@ =~= after.index(writer)@.subrange(
                    0,
                    after.index(writer)@.len() as int,
                ));
            }
        } else {
            assert(grown.snapshots@.contains_key(snapshot));
        }
    }
    point.persist()
}

/// Records the reads of the values the copy loaded from the offset on, after the checkpoint it made before the copy.
pub(crate) proof fn record_loads(
    tracked memory_writer: &mut MemoryWriter,
    tracked held: &mut HeldLogs,
    tracked attachment: &AttachmentFractionToken,
    tracked snapshot: &GhostPersistentPointsTo<nat, WriterEventLogs>,
    key: LogsKey,
    unread: MemoryWriterState,
    found: WriterEventLogs,
    target: MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
)
    requires
        KeepsLogs::inv(key, *old(held)),
        key.location == attachment.attachment().ownership.allocation.identifier.location,
        attachment.attachment().owns_its_allocation(),
        attachment.attachment().identifier.coherence is Coherent,
        target.attachment == attachment.attachment(),
        0 < values.len(),
        is_after_checkpoint(old(memory_writer).writer_state(), unread, attachment.attachment()),
        may_access(unread, attachment.attachment()),
        snapshot.id() == key.snapshots,
        snapshot@.1 == found,
        has_exclusive_access(old(memory_writer).writer_state(), attachment.attachment()) ==> {
            &&& are_logs_of_exclusive_writer(
                found,
                old(memory_writer).writer_state(),
                attachment.attachment(),
            )
            &&& logs_are_consistent(found)
        },
        !has_exclusive_access(old(memory_writer).writer_state(), attachment.attachment())
            ==> logs_have_log(
            old(held).logs.logs(),
            old(memory_writer).writer_state(),
            attachment.attachment(),
        ),
        loads_are_allowed(
            old(memory_writer).writer_state(),
            found,
            attachment.attachment(),
            (target.start + offset) as nat,
            values,
        ),
    ensures
        KeepsLogs::inv(key, *final(held)),
        reads_are_logged(final(memory_writer).writer_state(), unread, target, offset, values),
        final(memory_writer).writer_state().identity == unread.identity,
        final(memory_writer).writer_state().memberships.dom() == unread.memberships.dom(),
{
    let checkpointed = memory_writer.writer_state();
    snapshot.agree(&held.snapshots);
    assert(held.snapshots@.contains_key(snapshot@.0));
    if has_exclusive_access(checkpointed, attachment.attachment()) {
        memory_writer.lemma_exclusive_access_knows_the_logs(&held.logs, attachment);
        lemma_exclusive_logs_are_kept(
            found,
            held.logs.logs(),
            checkpointed,
            attachment.attachment(),
        );
    }
    let old_held = *held;
    lemma_checkpoint_is_current(checkpointed, unread, attachment.attachment());
    record_reads(
        memory_writer,
        &mut held.logs,
        attachment,
        unread,
        checkpointed,
        found,
        target,
        offset,
        values,
    );
    let address_space = attachment.attachment().identifier.address_space;
    let allocation = attachment.attachment().ownership.allocation.identifier.location;
    let own = checkpointed.membership(address_space).identifier(allocation);
    let log = memory_writer.writer_state().membership(address_space).log(allocation);
    assert(old_held.logs.logs().index(own)@.is_prefix_of(log@));
    lemma_log_growth_extends(old_held.logs.logs(), own, log);
    lemma_growth_keeps_snapshots(key, old_held, *held);
}

/// Whether each value meets what `MemoryWriter::observe_read` asks of a value loaded at the memory writer's state, from the first position on.
pub(crate) open spec fn loads_are_allowed(
    writer_state: MemoryWriterState,
    logs: WriterEventLogs,
    attachment: AllocationAttachmentFraction,
    first: nat,
    values: Seq<u8>,
) -> bool {
    forall|index: int|
        #![trigger values[index]]
        0 <= index < values.len() ==> {
            &&& exclusive_read_is_possible(
                writer_state,
                logs,
                attachment,
                (first + index) as nat,
                values[index],
            )
            &&& shared_read_is_allowed(
                after_reads(writer_state, attachment, first, values.take(index)),
                attachment,
                (first + index) as nat,
                values[index],
            )
        }
}

/// Shows that the values but the last meet what observe_read asks, and what it asks of the last.
proof fn lemma_loads_of_prefix(
    writer_state: MemoryWriterState,
    logs: WriterEventLogs,
    attachment: AllocationAttachmentFraction,
    first: nat,
    values: Seq<u8>,
)
    requires
        values.len() > 0,
        loads_are_allowed(writer_state, logs, attachment, first, values),
    ensures
        loads_are_allowed(writer_state, logs, attachment, first, values.drop_last()),
        exclusive_read_is_possible(
            writer_state,
            logs,
            attachment,
            (first + values.len() - 1) as nat,
            values.last(),
        ),
        shared_read_is_allowed(
            after_reads(writer_state, attachment, first, values.drop_last()),
            attachment,
            (first + values.len() - 1) as nat,
            values.last(),
        ),
{
    hide(exclusive_read_is_possible);
    hide(shared_read_is_allowed);
    hide(after_reads);
    let shorter = values.drop_last();
    assert forall|index: int| #![trigger shorter[index]] 0 <= index < shorter.len() implies {
        &&& exclusive_read_is_possible(
            writer_state,
            logs,
            attachment,
            (first + index) as nat,
            shorter[index],
        )
        &&& shared_read_is_allowed(
            after_reads(writer_state, attachment, first, shorter.take(index)),
            attachment,
            (first + index) as nat,
            shorter[index],
        )
    } by {
        assert(shorter[index] == values[index]);
        assert(shorter.take(index) =~= values.take(index));
    }
    let last = values.len() - 1;
    assert(values.take(last) =~= shorter);
    assert(values[last] == values.last());
}

/// Shows what a memory writer with its log in the allocation replaced keeps.
proof fn lemma_with_log(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
    log: WriterEventLog,
)
    requires
        writer_state.belongs_to(attachment.identifier.address_space),
    ensures
        ({
            let address_space = attachment.identifier.address_space;
            let allocation = attachment.ownership.allocation.identifier.location;
            let after = with_log(writer_state, attachment, log);
            let then = writer_state.membership(address_space);
            let now = after.membership(address_space);
            &&& now.log(allocation) == log
            &&& now.identifier(allocation) == then.identifier(allocation)
            &&& now.known_sealed_logs == then.known_sealed_logs
            &&& now.exclusive_checkpoints == then.exclusive_checkpoints
            &&& now.logs.contains_key(allocation)
            &&& after.identity == writer_state.identity
            &&& after.memberships.dom() == writer_state.memberships.dom()
            &&& has_exclusive_access(after, attachment) == has_exclusive_access(
                writer_state,
                attachment,
            )
            &&& may_access(after, attachment) == may_access(writer_state, attachment)
            &&& is_current(writer_state, attachment) && !log.is_sealed() && log.counts()
                == then.log(allocation).counts() ==> is_current(after, attachment)
        }),
{
    let address_space = attachment.identifier.address_space;
    let after = with_log(writer_state, attachment, log);
    assert forall|space: AddressSpaceLoc| #[trigger]
        after.membership(space).membership_fraction == writer_state.membership(
            space,
        ).membership_fraction by {
        if space != address_space {
            assert(after.membership(space) == writer_state.membership(space));
        }
    }
    assert(after.memberships.dom() =~= writer_state.memberships.dom());
}

/// Shows that a memory writer with its own log put back is the memory writer.
proof fn lemma_with_own_log(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
)
    requires
        writer_state.belongs_to(attachment.identifier.address_space),
        writer_state.membership(attachment.identifier.address_space).logs.contains_key(
            attachment.ownership.allocation.identifier.location,
        ),
    ensures
        with_log(
            writer_state,
            attachment,
            writer_state.membership(attachment.identifier.address_space).log(
                attachment.ownership.allocation.identifier.location,
            ),
        ) == writer_state,
{
    let address_space = attachment.identifier.address_space;
    let allocation = attachment.ownership.allocation.identifier.location;
    let membership = writer_state.membership(address_space);
    assert(membership.logs.insert(
        allocation,
        (membership.identifier(allocation), membership.log(allocation)),
    ) =~= membership.logs);
    assert(writer_state.memberships.insert(address_space, membership) =~= writer_state.memberships);
}

/// Shows that a read added to a memory writer with its log replaced is the memory writer with the longer log.
proof fn lemma_read_after_log(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
    log: WriterEventLog,
    event: WriterEvent,
)
    requires
        writer_state.belongs_to(attachment.identifier.address_space),
        event is Read,
    ensures
        with_event(with_log(writer_state, attachment, log), attachment, event) == with_log(
            writer_state,
            attachment,
            WriterEventLog(log@.push(event)),
        ),
{
    let address_space = attachment.identifier.address_space;
    let allocation = attachment.ownership.allocation.identifier.location;
    let middle = with_log(writer_state, attachment, log);
    let after = with_event(middle, attachment, event);
    let wanted = with_log(writer_state, attachment, WriterEventLog(log@.push(event)));
    assert(after.membership(address_space).logs =~= wanted.membership(address_space).logs);
    assert(after.memberships =~= wanted.memberships);
}

/// Shows what a logged read leaves: the memory writer as it was, which only exclusive access allows, or with the read added.
proof fn lemma_read_outcome(
    after: MemoryWriterState,
    checkpointed: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
    position: nat,
    value: u8,
)
    requires
        read_is_logged(after, checkpointed, attachment, position, value),
    ensures
        after == checkpointed && has_exclusive_access(checkpointed, attachment) || after
            == with_event(
            checkpointed,
            attachment,
            WriterEvent::Read(write_through(checkpointed, attachment, position, value)),
        ),
{
}

/// Shows that a read logged right after the reads of the values before it logs the reads of all the values.
proof fn lemma_reads_logged_step(
    after: MemoryWriterState,
    middle: MemoryWriterState,
    checkpoint: MemoryWriterState,
    unread: MemoryWriterState,
    target: MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
)
    requires
        values.len() > 0,
        target.attachment.identifier.coherence is Coherent,
        reads_are_logged(middle, unread, target, offset, values.drop_last()),
        is_after_checkpoint(checkpoint, middle, target.attachment),
        read_is_logged(
            after,
            checkpoint,
            target.attachment,
            (target.start + offset + values.len() - 1) as nat,
            values.last(),
        ),
    ensures
        reads_are_logged(after, unread, target, offset, values),
{
}

/// Shows that events with reads added below a bound have them added below any larger bound.
proof fn lemma_reads_below_larger(
    events: Seq<WriterEvent>,
    longer: Seq<WriterEvent>,
    bound: nat,
    larger: nat,
)
    requires
        adds_reads_below(events, longer, bound),
        bound <= larger,
    ensures
        adds_reads_below(events, longer, larger),
{
}

/// Shows that events with reads added below a bound and one more read below it have reads added below it.
proof fn lemma_one_more_read_below(
    events: Seq<WriterEvent>,
    longer: Seq<WriterEvent>,
    event: WriterEvent,
    bound: nat,
)
    requires
        adds_reads_below(events, longer, bound),
        event is Read,
        event->Read_0.position < bound,
    ensures
        adds_reads_below(events, longer.push(event), bound),
{
    assert(longer.push(event).take(events.len() as int) =~= longer.take(events.len() as int));
    assert forall|index: int|
        events.len() <= index < longer.push(event).len() implies #[trigger] longer.push(
        event,
    )[index] is Read && longer.push(event)[index]->Read_0.position < bound by {
        if index < longer.len() {
            assert(longer.push(event)[index] == longer[index]);
        }
    }
}

/// Records each read of the values from the offset on, the first after the checkpoint and each later one right after the one before.
#[verifier::spinoff_prover]
proof fn record_reads(
    tracked memory_writer: &mut MemoryWriter,
    tracked logs: &mut MemoryWriteLogs,
    tracked attachment: &AttachmentFractionToken,
    unread: MemoryWriterState,
    checkpointed: MemoryWriterState,
    found: WriterEventLogs,
    target: MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
)
    requires
        0 < values.len(),
        old(memory_writer).writer_state() == checkpointed,
        target.attachment == attachment.attachment(),
        attachment.attachment().owns_its_allocation(),
        attachment.attachment().identifier.coherence is Coherent,
        old(logs).allocation_location()
            == attachment.attachment().ownership.allocation.identifier.location,
        is_after_checkpoint(checkpointed, unread, attachment.attachment()),
        is_current(checkpointed, attachment.attachment()),
        may_access(checkpointed, attachment.attachment()),
        logs_have_log(old(logs).logs(), checkpointed, attachment.attachment()),
        has_exclusive_access(checkpointed, attachment.attachment()) ==> old(logs).logs() == found
            && logs_are_consistent(found),
        loads_are_allowed(
            checkpointed,
            found,
            attachment.attachment(),
            (target.start + offset) as nat,
            values,
        ),
    ensures
        final(logs).allocation_location() == old(logs).allocation_location(),
        reads_are_logged(final(memory_writer).writer_state(), unread, target, offset, values),
        ({
            let address_space = attachment.attachment().identifier.address_space;
            let allocation = attachment.attachment().ownership.allocation.identifier.location;
            let membership = checkpointed.membership(address_space);
            let log = final(memory_writer).writer_state().membership(address_space).log(allocation);
            &&& final(memory_writer).writer_state() == with_log(
                checkpointed,
                attachment.attachment(),
                log,
            )
            &&& adds_reads_below(
                membership.log(allocation)@,
                log@,
                (target.start + offset + values.len()) as nat,
            )
            &&& final(logs).logs() == old(logs).logs().insert(
                membership.identifier(allocation),
                log,
            )
            &&& is_current(final(memory_writer).writer_state(), attachment.attachment())
            &&& !has_exclusive_access(checkpointed, attachment.attachment())
                ==> final(memory_writer).writer_state() == after_reads(
                checkpointed,
                attachment.attachment(),
                (target.start + offset) as nat,
                values,
            )
        }),
    decreases values.len(),
{
    hide(loads_are_allowed);
    let att = attachment.attachment();
    let address_space = att.identifier.address_space;
    let allocation = att.ownership.allocation.identifier.location;
    let membership = checkpointed.membership(address_space);
    let own = membership.identifier(allocation);
    let first = (target.start + offset) as nat;
    let position = (first + values.len() - 1) as nat;
    let value = values.last();
    let shorter = values.drop_last();
    lemma_loads_of_prefix(checkpointed, found, att, first, values);
    if values.len() > 1 {
        record_reads(
            memory_writer,
            logs,
            attachment,
            unread,
            checkpointed,
            found,
            target,
            offset,
            shorter,
        );
    } else {
        lemma_with_own_log(checkpointed, att);
        assert(old(logs).logs().insert(own, membership.log(allocation)) =~= old(logs).logs());
        assert(membership.log(allocation)@.take(membership.log(allocation)@.len() as int)
            =~= membership.log(allocation)@);
        assert(after_reads(checkpointed, att, first, shorter) == checkpointed);
    }
    let middle = memory_writer.writer_state();
    let middle_log = middle.membership(address_space).log(allocation);
    let middle_logs = logs.logs();
    lemma_with_log(checkpointed, att, middle_log);
    let earlier = if values.len() > 1 {
        middle
    } else {
        unread
    };
    let checkpoint = if values.len() > 1 {
        middle
    } else {
        checkpointed
    };
    if values.len() > 1 {
        lemma_current_is_after_checkpoint(middle, att);
    }
    if has_exclusive_access(checkpointed, att) {
        assert(is_checkpoint_at(found, own, 0));
        lemma_reads_keep_possible_values(
            found,
            own,
            middle_log,
            att.ownership.allocation,
            position,
            value,
        );
        assert(middle_logs == found.insert(own, middle_log));
    }
    memory_writer.observe_read(logs, attachment, position, value);
    let after = memory_writer.writer_state();
    lemma_reads_logged_step(after, earlier, checkpoint, unread, target, offset, values);
    lemma_read_outcome(after, middle, att, position, value);
    let read = WriterEvent::Read(write_through(middle, att, position, value));
    if after == middle {
        assert(logs.logs() =~= old(logs).logs().insert(own, middle_log));
        lemma_reads_below_larger(
            membership.log(allocation)@,
            middle_log@,
            position,
            (first + values.len()) as nat,
        );
    } else {
        lemma_read_after_log(checkpointed, att, middle_log, read);
        lemma_access_keeps_current(middle, att, read);
        let longer = WriterEventLog(middle_log@.push(read));
        lemma_with_log(checkpointed, att, longer);
        lemma_reads_below_larger(
            membership.log(allocation)@,
            middle_log@,
            position,
            (first + values.len()) as nat,
        );
        lemma_one_more_read_below(
            membership.log(allocation)@,
            middle_log@,
            read,
            (first + values.len()) as nat,
        );
        assert(logs.logs() =~= old(logs).logs().insert(own, longer));
    }
}

/// Shows that reads of other bytes added to the own log change nothing about which values are possible for a byte.
proof fn lemma_reads_keep_possible_values(
    found: WriterEventLogs,
    own: MemoryWriterIdentifier,
    longer: WriterEventLog,
    allocation: MemoryAllocation,
    position: nat,
    value: u8,
)
    requires
        found.contains_key(own),
        found.index(own)@.len() > 0,
        !found.index(own).is_sealed(),
        adds_reads_below(found.index(own)@, longer@, position),
    ensures
        is_possible_value(
            found.insert(own, longer),
            followed(longer, own),
            allocation,
            position,
            value,
        ) == is_possible_value(found, followed(found.index(own), own), allocation, position, value),
        has_non_coherent_write(found.insert(own, longer), allocation.policy_epoch)
            == has_non_coherent_write(found, allocation.policy_epoch),
    decreases longer@.len() - found.index(own)@.len(),
{
    let log = found.index(own)@;
    if longer@.len() == log.len() {
        assert(longer@ =~= log);
        assert(longer == found.index(own));
        assert(found.insert(own, longer) =~= found);
    } else {
        let shorter = WriterEventLog(longer@.drop_last());
        assert(adds_reads_below(log, shorter@, position)) by {
            assert(shorter@.take(log.len() as int) =~= longer@.take(log.len() as int));
            assert forall|index: int|
                log.len() <= index < shorter@.len() implies #[trigger] shorter@[index] is Read
                && shorter@[index]->Read_0.position < position by {
                assert(shorter@[index] == longer@[index]);
            }
        }
        lemma_reads_keep_possible_values(found, own, shorter, allocation, position, value);
        let middle = found.insert(own, shorter);
        let event = longer@.last();
        assert(event == longer@[longer@.len() - 1]);
        assert(shorter@.len() > 0);
        assert(!shorter.is_sealed()) by {
            if shorter@.len() > log.len() {
                assert(shorter@.last() == longer@[shorter@.len() - 1]);
            } else {
                assert(shorter@ =~= log);
            }
        }
        lemma_read_keeps_possible_values(middle, own, event, allocation, position, value);
        assert(middle.index(own) == shorter);
        assert(shorter@.push(event) =~= longer@);
        assert(middle.insert(own, WriterEventLog(shorter@.push(event))) =~= found.insert(
            own,
            longer,
        ));
    }
}

/// Shows that one read of another byte added to the own log changes nothing about which values are possible for a byte.
proof fn lemma_read_keeps_possible_values(
    logs: WriterEventLogs,
    own: MemoryWriterIdentifier,
    event: WriterEvent,
    allocation: MemoryAllocation,
    position: nat,
    value: u8,
)
    requires
        logs.contains_key(own),
        logs.index(own)@.len() > 0,
        !logs.index(own).is_sealed(),
        event is Read,
        event->Read_0.position < position,
    ensures
        ({
            let longer = WriterEventLog(logs.index(own)@.push(event));
            let grown = logs.insert(own, longer);
            &&& is_possible_value(grown, followed(longer, own), allocation, position, value)
                == is_possible_value(
                logs,
                followed(logs.index(own), own),
                allocation,
                position,
                value,
            )
            &&& has_non_coherent_write(grown, allocation.policy_epoch) == has_non_coherent_write(
                logs,
                allocation.policy_epoch,
            )
        }),
{
    let log = logs.index(own);
    let longer = WriterEventLog(log@.push(event));
    let grown = logs.insert(own, longer);
    let length = log@.len() as int;
    let reader = followed(log, own);
    let grown_reader = followed(longer, own);
    lemma_accesses_keep_counts(log@, event);
    assert(!longer.is_sealed());
    // Exclusive checkpoints are the same: the own log stays open and starts the same.
    assert forall|writer: MemoryWriterIdentifier, checkpoint: int|
        has_event_at(logs, writer, checkpoint) implies #[trigger] is_exclusive_checkpoint(
        grown,
        writer,
        checkpoint,
    ) == is_exclusive_checkpoint(logs, writer, checkpoint) by {
        assert(grown.index(writer)@[checkpoint] == logs.index(writer)@[checkpoint]);
        assert(grown.index(own)@[0] == logs.index(own)@[0]);
        let counts = logs.index(writer)@[checkpoint]->Checkpoint_counts;
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            grown.contains_key(other) && other != writer implies ({
            ||| grown.index(other).is_sealed() && count(counts, other) == grown.index(other)@.len()
            ||| count(grown.index(other)@[0]->Checkpoint_counts, writer) > checkpoint
        }) == ({
            ||| logs.index(other).is_sealed() && count(counts, other) == logs.index(other)@.len()
            ||| count(logs.index(other)@[0]->Checkpoint_counts, writer) > checkpoint
        }) by {
            if other == own {
                assert(grown.index(own) == longer);
            }
        }
        if is_exclusive_checkpoint(grown, writer, checkpoint) {
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                logs.contains_key(other) && other != writer implies {
                ||| logs.index(other).is_sealed() && count(counts, other) == logs.index(
                    other,
                )@.len()
                ||| count(logs.index(other)@[0]->Checkpoint_counts, writer) > checkpoint
            } by {
                assert(grown.contains_key(other));
            }
        }
        if is_exclusive_checkpoint(logs, writer, checkpoint) {
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                grown.contains_key(other) && other != writer implies {
                ||| grown.index(other).is_sealed() && count(counts, other) == grown.index(
                    other,
                )@.len()
                ||| count(grown.index(other)@[0]->Checkpoint_counts, writer) > checkpoint
            } by {
                assert(logs.contains_key(other));
            }
        }
    }
    // The events that fix the byte, and the values they fix it to, are the same.
    assert forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, writer, index) implies fixed_value(
        grown,
        writer,
        index,
        allocation,
        position,
    ) == fixed_value(logs, writer, index, allocation, position) by {
        assert(grown.index(writer)@[index] == logs.index(writer)@[index]);
        assert(grown.index(writer)@.take(index) =~= logs.index(writer)@.take(index));
        let latest = last_checkpoint(logs.index(writer)@.take(index));
        lemma_last_checkpoint_bounds(logs.index(writer)@.take(index));
        if latest >= 0 {
            assert(has_event_at(logs, writer, latest));
        }
    }
    assert forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        fixes_byte(grown, allocation, position, writer, index) == fixes_byte(
            logs,
            allocation,
            position,
            writer,
            index,
        ) by {
        if writer == own && index == length {
            assert(grown.index(own)@[index] == event);
            assert(accessed_value(event, allocation, position) is None);
        } else if has_event_at(logs, writer, index) {
        } else {
            assert(!has_event_at(grown, writer, index));
        }
    }
    assert forall|
        writer: MemoryWriterIdentifier,
        index: int,
        other: MemoryWriterIdentifier,
        later: int,
    | #[trigger]
        fixes_byte(logs, allocation, position, other, later) implies #[trigger] happens_before(
        grown,
        writer,
        index,
        other,
        later,
    ) == happens_before(logs, writer, index, other, later) by {
        if happens_before(grown, writer, index, other, later) && !(writer == other && index
            < later) {
            let checkpoint = choose|checkpoint: int|
                0 <= checkpoint < later && #[trigger] checkpoint_count(
                    grown.index(other)@[checkpoint],
                    writer,
                ) > index;
            assert(grown.index(other)@[checkpoint] == logs.index(other)@[checkpoint]);
        }
        if happens_before(logs, writer, index, other, later) && !(writer == other && index
            < later) {
            let checkpoint = choose|checkpoint: int|
                0 <= checkpoint < later && #[trigger] checkpoint_count(
                    logs.index(other)@[checkpoint],
                    writer,
                ) > index;
            assert(grown.index(other)@[checkpoint] == logs.index(other)@[checkpoint]);
        }
    }
    assert forall|other: MemoryWriterIdentifier, later: int| #[trigger]
        fixes_byte(logs, allocation, position, other, later) implies (later < count(
        grown_reader,
        other,
    )) == (later < count(reader, other)) by {
        if other == own {
            assert(count(grown_reader, own) == length + 1);
            assert(count(reader, own) == length);
        } else {
            assert(count(grown_reader, other) == count(longer.counts(), other));
        }
    }
    assert forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        fixes_byte(logs, allocation, position, writer, index) implies is_replaced(
        grown,
        grown_reader,
        allocation,
        position,
        writer,
        index,
    ) == is_replaced(logs, reader, allocation, position, writer, index) by {
        if is_replaced(grown, grown_reader, allocation, position, writer, index) {
            let (other, later) = choose|other: MemoryWriterIdentifier, later: int| #[trigger]
                fixes_byte(grown, allocation, position, other, later) && happens_before(
                    grown,
                    writer,
                    index,
                    other,
                    later,
                ) && later < count(grown_reader, other);
            assert(fixes_byte(logs, allocation, position, other, later));
        }
        if is_replaced(logs, reader, allocation, position, writer, index) {
            let (other, later) = choose|other: MemoryWriterIdentifier, later: int| #[trigger]
                fixes_byte(logs, allocation, position, other, later) && happens_before(
                    logs,
                    writer,
                    index,
                    other,
                    later,
                ) && later < count(reader, other);
            assert(fixes_byte(grown, allocation, position, other, later));
        }
    }
    if is_possible_value(grown, grown_reader, allocation, position, value) {
        if exists|writer: MemoryWriterIdentifier, index: int| #[trigger]
            fixes_byte(grown, allocation, position, writer, index) && fixed_value(
                grown,
                writer,
                index,
                allocation,
                position,
            ) == Some(value) && !is_replaced(
                grown,
                grown_reader,
                allocation,
                position,
                writer,
                index,
            ) {
            let (writer, index) = choose|writer: MemoryWriterIdentifier, index: int| #[trigger]
                fixes_byte(grown, allocation, position, writer, index) && fixed_value(
                    grown,
                    writer,
                    index,
                    allocation,
                    position,
                ) == Some(value) && !is_replaced(
                    grown,
                    grown_reader,
                    allocation,
                    position,
                    writer,
                    index,
                );
            assert(fixes_byte(logs, allocation, position, writer, index));
        } else {
            assert forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
                fixes_byte(logs, allocation, position, writer, index) implies index >= count(
                reader,
                writer,
            ) by {
                assert(fixes_byte(grown, allocation, position, writer, index));
            }
        }
    }
    if is_possible_value(logs, reader, allocation, position, value) {
        if exists|writer: MemoryWriterIdentifier, index: int| #[trigger]
            fixes_byte(logs, allocation, position, writer, index) && fixed_value(
                logs,
                writer,
                index,
                allocation,
                position,
            ) == Some(value) && !is_replaced(logs, reader, allocation, position, writer, index) {
            let (writer, index) = choose|writer: MemoryWriterIdentifier, index: int| #[trigger]
                fixes_byte(logs, allocation, position, writer, index) && fixed_value(
                    logs,
                    writer,
                    index,
                    allocation,
                    position,
                ) == Some(value) && !is_replaced(logs, reader, allocation, position, writer, index);
            assert(fixes_byte(grown, allocation, position, writer, index));
        } else {
            assert forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
                fixes_byte(grown, allocation, position, writer, index) implies index >= count(
                grown_reader,
                writer,
            ) by {
                assert(fixes_byte(logs, allocation, position, writer, index));
            }
        }
    }
    // The writes are the same.

    if has_non_coherent_write(grown, allocation.policy_epoch) {
        let (writer, index) = choose|writer: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(grown, writer, index) && grown.index(writer)@[index] is Write && {
                let write = grown.index(writer)@[index]->Write_0;
                write.policy_epoch == allocation.policy_epoch
                    && write.attachment.coherence is NonCoherent
            };
        assert(has_event_at(logs, writer, index));
        assert(grown.index(writer)@[index] == logs.index(writer)@[index]);
    }
    if has_non_coherent_write(logs, allocation.policy_epoch) {
        let (writer, index) = choose|writer: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(logs, writer, index) && logs.index(writer)@[index] is Write && {
                let write = logs.index(writer)@[index]->Write_0;
                write.policy_epoch == allocation.policy_epoch
                    && write.attachment.coherence is NonCoherent
            };
        assert(has_event_at(grown, writer, index));
        assert(grown.index(writer)@[index] == logs.index(writer)@[index]);
    }
}

/// Makes a checkpoint and records the writes of the values from the offset on, and keeps the held logs' predicate.
pub(crate) proof fn record_stores(
    tracked memory_writer: &mut MemoryWriter,
    tracked held: &mut HeldLogs,
    tracked attachment: &AttachmentFractionToken,
    key: LogsKey,
    target: MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
)
    requires
        KeepsLogs::inv(key, *old(held)),
        key.location == attachment.attachment().ownership.allocation.identifier.location,
        attachment.attachment().owns_its_allocation(),
        target.attachment == attachment.attachment(),
        0 < values.len(),
        may_write(old(memory_writer).writer_state(), target, offset, values),
    ensures
        KeepsLogs::inv(key, *final(held)),
        writes_are_logged(
            final(memory_writer).writer_state(),
            old(memory_writer).writer_state(),
            target,
            offset,
            values,
        ),
{
    let unchecked = memory_writer.writer_state();
    let before = held.logs.logs();
    let old_held = *held;
    memory_writer.observe_checkpoint(&mut held.logs, attachment);
    lemma_checkpoints_extend(before, held.logs.logs());
    lemma_growth_keeps_snapshots(key, old_held, *held);
    let checkpointed = memory_writer.writer_state();
    lemma_checkpoint_is_current(checkpointed, unchecked, attachment.attachment());
    let middle_held = *held;
    record_writes(memory_writer, &mut held.logs, attachment, unchecked, target, offset, values);
    let address_space = attachment.attachment().identifier.address_space;
    let allocation = attachment.attachment().ownership.allocation.identifier.location;
    let own = checkpointed.membership(address_space).identifier(allocation);
    let log = memory_writer.writer_state().membership(address_space).log(allocation);
    lemma_log_growth_extends(middle_held.logs.logs(), own, log);
    lemma_growth_keeps_snapshots(key, middle_held, *held);
}

/// Records each write of the values from the offset on, the first after the checkpoint and each later one right after the one before.
proof fn record_writes(
    tracked memory_writer: &mut MemoryWriter,
    tracked logs: &mut MemoryWriteLogs,
    tracked attachment: &AttachmentFractionToken,
    unchecked: MemoryWriterState,
    target: MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
)
    requires
        0 < values.len(),
        target.attachment == attachment.attachment(),
        attachment.attachment().owns_its_allocation(),
        old(logs).allocation_location()
            == attachment.attachment().ownership.allocation.identifier.location,
        is_after_checkpoint(old(memory_writer).writer_state(), unchecked, attachment.attachment()),
        is_current(old(memory_writer).writer_state(), attachment.attachment()),
        logs_have_log(old(logs).logs(), old(memory_writer).writer_state(), attachment.attachment()),
        may_write(unchecked, target, offset, values),
    ensures
        final(logs).allocation_location() == old(logs).allocation_location(),
        writes_are_logged(final(memory_writer).writer_state(), unchecked, target, offset, values),
        ({
            let address_space = attachment.attachment().identifier.address_space;
            let allocation = attachment.attachment().ownership.allocation.identifier.location;
            let membership = old(memory_writer).writer_state().membership(address_space);
            let log = final(memory_writer).writer_state().membership(address_space).log(allocation);
            &&& membership.log(allocation)@.is_prefix_of(log@)
            &&& final(memory_writer).writer_state().membership(address_space).identifier(allocation)
                == membership.identifier(allocation)
            &&& final(logs).logs() == old(logs).logs().insert(
                membership.identifier(allocation),
                log,
            )
            &&& is_current(final(memory_writer).writer_state(), attachment.attachment())
            &&& may_access(final(memory_writer).writer_state(), attachment.attachment())
            &&& final(memory_writer).writer_state().identity == unchecked.identity
        }),
    decreases values.len(),
{
    let checkpointed = memory_writer.writer_state();
    let address_space = attachment.attachment().identifier.address_space;
    let allocation = attachment.attachment().ownership.allocation.identifier.location;
    let membership = checkpointed.membership(address_space);
    let own = membership.identifier(allocation);
    let last = values.len() - 1;
    let position = (target.start + offset + last) as nat;
    let value = values.last();
    let shorter = values.drop_last();
    lemma_checkpoint_is_current(checkpointed, unchecked, attachment.attachment());
    if values.len() > 1 {
        assert(may_write(unchecked, target, offset, shorter)) by {
            assert forall|index: int| 0 <= index < shorter.len() implies (
            target.attachment.ownership.allocation.policy.allows)(
                #[trigger] writes_to(unchecked, target, offset, shorter)[index],
            ) by {
                assert(writes_to(unchecked, target, offset, shorter)[index] == writes_to(
                    unchecked,
                    target,
                    offset,
                    values,
                )[index]);
            }
        }
        record_writes(memory_writer, logs, attachment, unchecked, target, offset, shorter);
    } else {
        assert(logs.logs().insert(own, membership.log(allocation)) =~= logs.logs());
        assert(membership.log(allocation)@.is_prefix_of(membership.log(allocation)@)) by {
            assert(membership.log(allocation)@ =~= membership.log(allocation)@.subrange(
                0,
                membership.log(allocation)@.len() as int,
            ));
        }
    }
    let middle = memory_writer.writer_state();
    let middle_log = middle.membership(address_space).log(allocation);
    let middle_logs = logs.logs();
    let checkpoint = if values.len() > 1 {
        middle
    } else {
        checkpointed
    };
    if values.len() > 1 {
        lemma_current_is_after_checkpoint(middle, attachment.attachment());
    }
    let write = write_through(middle, attachment.attachment(), position, value);
    assert(write == writes_to(unchecked, target, offset, values)[last]);
    assert(write == writes_to(checkpoint, target, offset, values).last());
    memory_writer.observe_write(logs, attachment, position, value);
    let after = memory_writer.writer_state();
    assert(writes_are_logged(after, unchecked, target, offset, values)) by {
        assert(is_after_checkpoint(
            checkpoint,
            if values.len() > 1 {
                middle
            } else {
                unchecked
            },
            attachment.attachment(),
        ));
        assert(writes_are_logged(
            if values.len() > 1 {
                middle
            } else {
                unchecked
            },
            unchecked,
            target,
            offset,
            shorter,
        ));
    }
    lemma_access_keeps_current(middle, attachment.attachment(), WriterEvent::Write(write));
    let longer = after.membership(address_space).log(allocation);
    assert(longer@ == middle_log@.push(WriterEvent::Write(write)));
    assert(membership.log(allocation)@.is_prefix_of(longer@)) by {
        assert(membership.log(allocation)@ =~= middle_log@.subrange(
            0,
            membership.log(allocation)@.len() as int,
        ));
        assert(middle_log@ =~= longer@.subrange(0, middle_log@.len() as int));
        assert(membership.log(allocation)@ =~= longer@.subrange(
            0,
            membership.log(allocation)@.len() as int,
        ));
    }
    assert(logs.logs() =~= old(logs).logs().insert(own, longer));
}

/// Shows that writes the memory writer may make it may still make after steps that keep its identity and memberships.
pub(crate) proof fn lemma_writes_stay_allowed(
    later: MemoryWriterState,
    earlier: MemoryWriterState,
    target: MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
)
    requires
        may_write(earlier, target, offset, values),
        later.identity == earlier.identity,
        later.memberships.dom() == earlier.memberships.dom(),
        later.owned_turns == earlier.owned_turns,
    ensures
        may_write(later, target, offset, values),
{
    assert(writes_to(later, target, offset, values) =~= writes_to(earlier, target, offset, values));
}

/// Divides the view's attachment in two halves, the second for a view that starts the offset further on.
pub(crate) proof fn split_view(tracked proof: &mut PointerProof, offset: nat) -> (tracked part:
    PointerProof)
    ensures
        final(proof).logs == old(proof).logs,
        final(proof).start == old(proof).start,
        part.logs == old(proof).logs,
        part.start == old(proof).start + offset,
        is_divided_into(
            old(proof).attachment.attachment(),
            final(proof).attachment.attachment(),
            part.attachment.attachment(),
        ),
{
    proof.attachment.lemma_always_true();
    let whole = proof.attachment.attachment();
    let tracked attachment = proof.attachment.split_to(
        whole.attachment_fraction / 2real,
        whole.ownership.ownership_fraction / 2real,
    );
    PointerProof { attachment, logs: proof.logs, start: proof.start + offset }
}

/// Adds another view's attachment of the same attachment to this view's.
pub(crate) proof fn combine_views(tracked proof: &mut PointerProof, tracked other: PointerProof)
    requires
        other.attachment.attachment().identifier == old(proof).attachment.attachment().identifier,
        other.attachment.attachment().owns_its_allocation(),
        old(proof).attachment.attachment().owns_its_allocation(),
    ensures
        final(proof).logs == old(proof).logs,
        final(proof).start == old(proof).start,
        is_sum_of(
            final(proof).attachment.attachment(),
            old(proof).attachment.attachment(),
            other.attachment.attachment(),
        ),
{
    let tracked PointerProof { attachment, logs: _, start: _ } = other;
    proof.attachment.combine(attachment);
}

/// Gives the other view a new attachment to the address space, made of part of its ownership, and adds the rest of its old one to this view's.
pub(crate) proof fn attach_view(
    tracked proof: &mut PointerProof,
    tracked copy: &mut PointerProof,
    tracked logs: &mut MemoryWriteLogs,
    tracked address_space: &AddressSpaceToken,
    ownership_fraction: real,
)
    requires
        old(copy).attachment.attachment().identifier == old(
            proof,
        ).attachment.attachment().identifier,
        old(copy).attachment.attachment().owns_its_allocation(),
        old(proof).attachment.attachment().owns_its_allocation(),
        0real < ownership_fraction < old(copy).attachment.attachment().ownership.ownership_fraction,
        old(
            proof,
        ).attachment.attachment().ownership.allocation.policy.access_ordering matches AccessOrdering::Serial {
            turn,
        } ==> address_space.relevant_turns().contains(turn@),
        old(logs).allocation_location() == old(
            proof,
        ).attachment.attachment().ownership.allocation.identifier.location,
    ensures
        final(logs).allocation_location() == old(logs).allocation_location(),
        final(logs).logs() == old(logs).logs(),
        final(proof).logs == old(proof).logs,
        final(proof).start == old(proof).start,
        final(copy).logs == old(copy).logs,
        final(copy).start == old(copy).start,
        ({
            let this = old(proof).attachment.attachment();
            let other = old(copy).attachment.attachment();
            final(proof).attachment.attachment() == (AllocationAttachmentFraction {
                attachment_fraction: this.attachment_fraction + other.attachment_fraction,
                ownership: AllocationOwnershipFraction {
                    ownership_fraction: this.ownership.ownership_fraction
                        + other.ownership.ownership_fraction - ownership_fraction,
                    attachments: this.ownership.attachments.union(other.ownership.attachments),
                    destroyed: this.ownership.destroyed.union(other.ownership.destroyed),
                    ..this.ownership
                },
                ..this
            })
        }),
        final(copy).attachment.attachment().attachment_fraction == 1real,
        final(copy).attachment.attachment().identifier.allocation == old(
            proof,
        ).attachment.attachment().identifier.allocation,
        final(copy).attachment.attachment().identifier.address_space == address_space.identity(),
        final(copy).attachment.attachment().identifier.coherence == Coherence::Coherent,
        final(copy).attachment.attachment().ownership == (AllocationOwnershipFraction {
            ownership_fraction: ownership_fraction,
            attachments: ISet::<AllocationAttachment>::empty().insert(
                final(copy).attachment.attachment().identifier,
            ),
            destroyed: ISet::<AllocationAttachment>::empty(),
            ..old(proof).attachment.attachment().ownership
        }),
{
    let this = proof.attachment.attachment();
    let other = copy.attachment.attachment();
    proof.attachment.borrow_ownership_mut().lemma_fractions_agree(
        copy.attachment.borrow_ownership(),
    );
    let tracked piece = copy.attachment.borrow_ownership_mut().split_to(ownership_fraction);
    if copy.attachment.attachment().ownership.ownership_fraction
        + piece.ownership().ownership_fraction > 1real {
        copy.attachment.borrow_ownership_mut().lemma_fractions_of_two_allocations(&piece);
    }
    let tracked mut attached = MemoryWriter::attach_subsequent(
        logs,
        piece,
        address_space,
        Coherence::Coherent,
    );
    vstd::modes::tracked_swap(&mut copy.attachment, &mut attached);
    proof.attachment.combine(attached);
    assert(final(copy).attachment.attachment().ownership.attachments =~= ISet::<
        AllocationAttachment,
    >::empty().insert(copy.attachment.attachment().identifier));
}

/// Destroys the other view's attachment and adds the ownership that was inside to this view's attachment.
pub(crate) proof fn destroy_view(
    tracked proof: &mut PointerProof,
    tracked other: PointerProof,
    tracked logs: &mut MemoryWriteLogs,
)
    requires
        other.attachment.attachment().attachment_fraction == 1real,
        other.attachment.attachment().owns_its_allocation(),
        other.attachment.attachment().ownership.allocation.identifier == old(
            proof,
        ).attachment.attachment().ownership.allocation.identifier,
        old(logs).allocation_location() == old(
            proof,
        ).attachment.attachment().ownership.allocation.identifier.location,
    ensures
        final(logs).allocation_location() == old(logs).allocation_location(),
        final(logs).logs() == old(logs).logs(),
        final(proof).logs == old(proof).logs,
        final(proof).start == old(proof).start,
        ({
            let this = old(proof).attachment.attachment();
            let destroyed = other.attachment.attachment();
            final(proof).attachment.attachment() == (AllocationAttachmentFraction {
                ownership: AllocationOwnershipFraction {
                    ownership_fraction: this.ownership.ownership_fraction
                        + destroyed.ownership.ownership_fraction,
                    attachments: this.ownership.attachments.union(destroyed.ownership.attachments),
                    destroyed: this.ownership.destroyed.union(destroyed.ownership.destroyed).insert(
                        destroyed.identifier,
                    ),
                    ..this.ownership
                },
                ..this
            })
        }),
{
    let this = proof.attachment.attachment();
    let destroyed = other.attachment.attachment();
    let tracked PointerProof { attachment, logs: _, start: _ } = other;
    let tracked ownership = MemoryWriter::destroy_attachment(logs, attachment);
    proof.attachment.borrow_ownership_mut().combine(ownership);
    assert(proof.attachment.attachment().ownership.destroyed =~= this.ownership.destroyed.union(
        destroyed.ownership.destroyed,
    ).insert(destroyed.identifier));
}

/// Replaces the writer policy of the view's allocation, which the memory writer has exclusive access to.
pub(crate) proof fn replace_view_policy(
    tracked proof: PointerProof,
    tracked memory_writer: &MemoryWriter,
    tracked logs: &mut MemoryWriteLogs,
    policy: WriterPolicy,
) -> (tracked replaced: PointerProof)
    requires
        proof.attachment.attachment().attachment_fraction == 1real,
        proof.attachment.attachment().owns_its_allocation(),
        may_replace_policy(memory_writer.writer_state(), proof.attachment.attachment()),
        policy.access_ordering matches AccessOrdering::Serial { turn }
            ==> memory_writer.writer_state().membership(
            proof.attachment.attachment().identifier.address_space,
        ).relevant_turns.contains(turn@),
        old(logs).allocation_location()
            == proof.attachment.attachment().ownership.allocation.identifier.location,
    ensures
        final(logs).allocation_location() == old(logs).allocation_location(),
        final(logs).logs() == old(logs).logs(),
        replaced.logs == proof.logs,
        replaced.start == proof.start,
        is_policy_replaced(
            replaced.attachment.attachment(),
            proof.attachment.attachment(),
            memory_writer.writer_state(),
            policy,
            old(logs).logs(),
        ),
{
    let tracked PointerProof { attachment, logs: invariant, start } = proof;
    let tracked attachment = memory_writer.replace_policy(logs, attachment, policy);
    PointerProof { attachment, logs: invariant, start }
}

} // verus!
