#![no_std]

mod foreign_implementation {
    #[path = "byte/implementation.rs"]
    mod byte;
}

use core::num::NonZeroU64;
use core::task::{Context, Poll};
use vstd::prelude::*;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

verus! {

/// The number of times that each written message arrives.
pub enum DeliveryCount {
    ExactlyOnce,
    AtMostOnce,
    AtLeastOnce,
    Any,
}

/// The order in which the written messages arrive.
pub enum DeliveryOrder {
    AsWritten,
    Any,
}

pub struct DeliveryGuarantee {
    pub count: DeliveryCount,
    pub order: DeliveryOrder,
}

/// A message that a channel carries as bytes.
pub trait Message: Sized {
    /// The messages, in order, that the bytes of one buffer are, if they are whole messages and nothing else.
    spec fn deserialize(bytes: Seq<u8>) -> Option<Seq<Self>>;

    /// The number of bytes that one message takes.
    spec fn length() -> nat;
}

/// Bytes that `read` or `peek` lends.
pub trait LentBytes {
    /// How many bytes there are.
    spec fn length(&self) -> u64;

    /// Whether the byte at the index held the value at some moment.
    spec fn ever_held(&self, index: int, value: u8) -> bool;

    fn len(&self) -> (length: u64)
        ensures
            length == self.length(),
    ;

    /// Copies bytes from the offset into the whole buffer.
    fn read_at(&self, offset: u64, into: &mut [u8])
        requires
            offset + old(into)@.len() <= self.length(),
        ensures
            final(into)@.len() == old(into)@.len(),
            forall|index: int|
                0 <= index < final(into)@.len() ==> self.ever_held(
                    offset + index,
                    #[trigger] final(into)@[index],
                ),
    ;
}

/// A carrier of messages from a writer to a reader.
pub trait Channel<M: Message> {
    type WriteError;

    #[allow(
        reviewable::explicit_shared_error,
        reason = "read_into only runs read and passes its error on unchanged"
    )]
    type ReadError;

    type PeekError;

    /// The bytes that a write hands over, which the channel may lend to a reader.
    type WriteBuffer: VolatileBytes;

    type Borrowed<'channel>: LentBytes where Self: 'channel;

    type Peeked<'channel>: LentBytes where Self: 'channel;

    spec fn delivery_guarantee() -> DeliveryGuarantee;

    /// The messages that `write` has accepted, oldest first.
    spec fn written(&self) -> Seq<M>;

    /// Memory inside the buffers of the write that each message in `written()` came from, oldest first.
    spec fn written_from(&self) -> Seq<wcontainers_volatile_bytes::MemoryViewTarget>;

    /// Each message that `read` has returned, oldest first, as the position in `written()` of the write it came from.
    spec fn deliveries(&self) -> Seq<nat>;

    /// Each message that `read` or `peek` lends next, at most `limit` of them, oldest first, as its position in `written()`.
    spec fn readable(&self, limit: NonZeroU64) -> Seq<nat>;

    /// Whether the channel is in the state that this error reports.
    spec fn write_error_is_applicable(&self, error: Self::WriteError) -> bool;

    /// Whether the channel is in the state that this error reports.
    spec fn read_error_is_applicable(&self, error: Self::ReadError) -> bool;

    /// Whether the channel is in the state that this error reports.
    spec fn peek_error_is_applicable(&self, error: Self::PeekError) -> bool;

    /// Shows that a limit is only an upper bound: messages are readable with one limit exactly when with any other.
    broadcast proof fn lemma_always_true(&self, first: NonZeroU64, second: NonZeroU64)
        ensures
            #![trigger self.readable(first), self.readable(second)]
            self.readable(first).len() > 0 <==> self.readable(second).len() > 0,
    ;

    /// Writes whole messages from the buffers in order, once, and returns the number of bytes written.
    fn write(&mut self, buffers: &[Self::WriteBuffer]) -> (wrote: Result<usize, Self::WriteError>)
        ensures
            final(self).deliveries() == old(self).deliveries(),
            old(self).written_from().is_prefix_of(final(self).written_from()),
            forall|index: int|
                old(self).written().len() <= index < final(self).written().len() ==> lies_in(
                    #[trigger] final(self).written_from()[index],
                    M::length(),
                    view_targets(buffers@),
                ),
            match wrote {
                Ok(count) => {
                    &&& count == 0 ==> are_empty(view_targets(buffers@))
                    &&& old(self).written().is_prefix_of(final(self).written())
                    &&& deserializes_to(
                        view_targets(buffers@),
                        count,
                        final(self).written().skip(old(self).written().len() as int),
                    )
                },
                Err(error) => final(self).written() == old(self).written() && old(
                    self,
                ).write_error_is_applicable(error),
            },
    ;

    /// Lends the next messages, at most `limit` of them, which are counted as delivered when the borrowed bytes are dropped.
    fn read(&mut self, limit: NonZeroU64) -> (borrowed: Result<Self::Borrowed<'_>, Self::ReadError>)
        ensures
            final(self).written() == old(self).written(),
            final(self).written_from() == old(self).written_from(),
            final(self).deliveries() == old(self).deliveries() + old(self).readable(limit),
            delivers(
                Self::delivery_guarantee(),
                old(self).written().len(),
                old(self).deliveries() + old(self).readable(limit),
            ),
            match borrowed {
                Ok(bytes) => {
                    &&& old(self).readable(limit).len() > 0
                    &&& old(self).readable(limit).len() <= limit.get()
                    &&& lends(
                        bytes,
                        old(self).written(),
                        old(self).written_from(),
                        old(self).readable(limit),
                    )
                },
                Err(error) => old(self).readable(limit).len() == 0 && old(
                    self,
                ).read_error_is_applicable(error),
            },
    ;

    /// Lends the next messages, at most `limit` of them, which stay undelivered.
    fn peek(&self, limit: NonZeroU64) -> (peeked: Result<Self::Peeked<'_>, Self::PeekError>)
        ensures
            delivers(
                Self::delivery_guarantee(),
                self.written().len(),
                self.deliveries() + self.readable(limit),
            ),
            match peeked {
                Ok(bytes) => {
                    &&& self.readable(limit).len() > 0
                    &&& self.readable(limit).len() <= limit.get()
                    &&& lends(bytes, self.written(), self.written_from(), self.readable(limit))
                },
                Err(error) => self.readable(limit).len() == 0 && self.peek_error_is_applicable(
                    error,
                ),
            },
    ;

    /// Reports Ready exactly when a `read` would lend messages.
    // VERUS: no clause on when a future becomes ready, so the wait is a poll step and not a future.
    fn poll_readable(&self, context: &mut Context<'_>) -> (polled: Poll<()>)
        ensures
            polled is Ready <==> exists|limit: NonZeroU64|
                (#[trigger] self.readable(limit)).len() > 0,
    ;

    /// Reports Ready exactly when every message in `written()` has been delivered.
    // VERUS: no clause on when a future becomes ready, so the wait is a poll step and not a future.
    fn poll_delivered(&self, context: &mut Context<'_>) -> (polled: Poll<()>)
        ensures
            polled is Ready <==> forall|position: nat|
                position < self.written().len() ==> #[trigger] self.deliveries().contains(position),
    ;

    /// Copies the next messages, at most `limit` of them, into the buffer, and returns the number of bytes placed.
    // VERUS: a loop keeps only its invariants, so the body is checked as one piece to keep what `read` ensured.
    #[verifier::loop_isolation(false)]
    fn read_into<Bytes: VolatileBytesMut>(
        &mut self,
        buffer: &mut Bytes,
        limit: NonZeroU64,
    ) -> (read: Result<usize, Self::ReadError>)
        requires
            old(buffer).spec_view_target().length == M::length() * limit.get(),
        ensures
            final(self).written() == old(self).written(),
            final(self).written_from() == old(self).written_from(),
            final(self).deliveries() == old(self).deliveries() + old(self).readable(limit),
            delivers(
                Self::delivery_guarantee(),
                old(self).written().len(),
                old(self).deliveries() + old(self).readable(limit),
            ),
            final(buffer).spec_view_target() == old(buffer).spec_view_target(),
            match read {
                Ok(count) => {
                    &&& 0 < old(self).readable(limit).len() <= limit.get()
                    &&& count == vstd::math::min(
                        (M::length() * old(self).readable(limit).len()) as int,
                        usize::MAX as int,
                    )
                    &&& wrote_written_bytes::<M>(
                        old(buffer).write_log_sequence(),
                        final(buffer).write_log_sequence(),
                        old(buffer).spec_view_target(),
                        count,
                        old(self).written_from(),
                        old(self).readable(limit),
                    )
                },
                Err(error) => old(self).readable(limit).len() == 0 && old(
                    self,
                ).read_error_is_applicable(error) && *final(buffer) == *old(buffer),
            },
    {
        let borrowed = self.read(limit)?;
        let ghost length = buffer.spec_view_target().length;
        let lent = borrowed.len();
        let mut count = usize::MIN;
        let ghost target = old(buffer).spec_view_target();
        let ghost positions = old(self).readable(limit);
        let ghost mut placed = Seq::<u8>::empty();
        proof {
            let (messages, most) = (positions.len(), limit.get() as nat);
            assert(M::length() * messages <= M::length() * most) by (nonlinear_arith)
                requires
                    messages <= most,
            ;
        }
        while (count as u64) < lent
            invariant
                count as u64 <= lent == borrowed.length() <= length,
                buffer.spec_view_target() == target,
                buffer.write_log_sequence() == old(buffer).write_log_sequence()
                    + wcontainers_volatile_bytes::writes_to(target, 0, placed),
                placed.len() == count,
                wcontainers_volatile_bytes::ever_holds(target, 0, placed),
                forall|index: int|
                    0 <= index < count ==> wcontainers_volatile_bytes::ever_holds(
                        old(self).written_from()[positions[index / M::length() as int] as int],
                        (index % M::length() as int) as u64,
                        seq![#[trigger] placed[index]],
                    ),
            decreases lent - count as u64,
        {
            if count == usize::MAX {
                return Ok(count);
            }
            let mut byte = [u8::MIN];
            borrowed.read_at(count as u64, &mut byte);
            buffer.write_array_at(count as u64, byte);
            proof {
                placed = placed.push(byte[0]);
            }
            count += 1;
        }
        Ok(count)
    }
}

/// The memory that each buffer is a view of.
pub open spec fn view_targets<Bytes: VolatileBytes>(buffers: Seq<Bytes>) -> Seq<
    wcontainers_volatile_bytes::MemoryViewTarget,
> {
    buffers.map_values(|buffer: Bytes| buffer.spec_view_target())
}

/// Whether the lent bytes held the messages at the positions, and every value they held was held by the buffers each message was written from.
pub open spec fn lends<M: Message, Bytes: LentBytes>(
    bytes: Bytes,
    written: Seq<M>,
    written_from: Seq<wcontainers_volatile_bytes::MemoryViewTarget>,
    positions: Seq<nat>,
) -> bool {
    &&& bytes.length() == M::length() * positions.len()
    &&& exists|values: Seq<u8>|
        {
            &&& values.len() == bytes.length()
            &&& forall|index: int|
                0 <= index < values.len() ==> bytes.ever_held(index, #[trigger] values[index])
            &&& M::deserialize(values) == Some(delivered_messages(written, positions))
        }
    &&& forall|index: int, value: u8| #[trigger]
        bytes.ever_held(index, value) ==> wcontainers_volatile_bytes::ever_holds(
            written_from[positions[index / M::length() as int] as int],
            (index % M::length() as int) as u64,
            seq![value],
        )
}

/// Whether the write log grew by exactly `count` bytes from the start of the target, each a value that its message's byte in `written_from` held.
pub open spec fn wrote_written_bytes<M: Message>(
    earlier: Seq<wcontainers_volatile_bytes::memory_allocation::MemoryWrite>,
    later: Seq<wcontainers_volatile_bytes::memory_allocation::MemoryWrite>,
    target: wcontainers_volatile_bytes::MemoryViewTarget,
    count: usize,
    written_from: Seq<wcontainers_volatile_bytes::MemoryViewTarget>,
    positions: Seq<nat>,
) -> bool {
    exists|values: Seq<u8>|
        {
            &&& values.len() == count
            &&& #[trigger] wcontainers_volatile_bytes::ever_holds(target, 0, values)
            &&& later == earlier + wcontainers_volatile_bytes::writes_to(target, 0, values)
            &&& forall|index: int|
                0 <= index < count ==> wcontainers_volatile_bytes::ever_holds(
                    written_from[positions[index / M::length() as int] as int],
                    (index % M::length() as int) as u64,
                    seq![#[trigger] values[index]],
                )
        }
}

/// Whether the first `length` bytes from the start of the memory lie inside one of the buffers.
pub open spec fn lies_in(
    memory: wcontainers_volatile_bytes::MemoryViewTarget,
    length: nat,
    targets: Seq<wcontainers_volatile_bytes::MemoryViewTarget>,
) -> bool {
    exists|index: int|
        0 <= index < targets.len() && {
            &&& #[trigger] targets[index].ownership@ == memory.ownership@
            &&& targets[index].start <= memory.start
            &&& memory.start + length <= targets[index].start + targets[index].length
        }
}

/// Whether none of the buffers has a byte.
pub open spec fn are_empty(targets: Seq<wcontainers_volatile_bytes::MemoryViewTarget>) -> bool {
    forall|index: int| 0 <= index < targets.len() ==> #[trigger] targets[index].length == 0
}

/// Whether the first `count` bytes of the buffers, taken in order, deserialize to exactly the messages.
pub open spec fn deserializes_to<M: Message>(
    targets: Seq<wcontainers_volatile_bytes::MemoryViewTarget>,
    count: usize,
    messages: Seq<M>,
) -> bool {
    exists|held: Seq<Seq<u8>>|
        {
            &&& #[trigger] held.len() == targets.len()
            &&& held.flatten().len() == count
            &&& forall|index: int|
                0 <= index < held.len() ==> #[trigger] is_held_in_order(targets, held, index)
            &&& deserialize_each(held) == Some(messages)
        }
}

/// Whether the buffer at the index held the bytes from its start, with every buffer before it processed whole.
pub open spec fn is_held_in_order(
    targets: Seq<wcontainers_volatile_bytes::MemoryViewTarget>,
    held: Seq<Seq<u8>>,
    index: int,
) -> bool {
    &&& held[index].len() <= targets[index].length
    &&& wcontainers_volatile_bytes::ever_holds(targets[index], 0, held[index])
    &&& held[index].len() > 0 ==> forall|earlier: int|
        0 <= earlier < index ==> #[trigger] held[earlier].len() == targets[earlier].length
}

/// The messages that the bytes of each buffer are, buffer after buffer, if each holds whole messages and nothing else.
pub open spec fn deserialize_each<M: Message>(held: Seq<Seq<u8>>) -> Option<Seq<M>>
    decreases held.len(),
{
    if held.len() == 0 {
        Some(Seq::empty())
    } else {
        match (deserialize_each::<M>(held.drop_last()), M::deserialize(held.last())) {
            (Some(earlier), Some(last)) => Some(earlier + last),
            _ => None,
        }
    }
}

/// The messages that the deliveries name, in the order they were delivered.
pub open spec fn delivered_messages<M>(written: Seq<M>, deliveries: Seq<nat>) -> Seq<M> {
    deliveries.map_values(|position: nat| written[position as int])
}

/// Whether no write is delivered twice when the count allows each at most once.
pub open spec fn count_allows(count: DeliveryCount, deliveries: Seq<nat>) -> bool {
    (count is ExactlyOnce || count is AtMostOnce) ==> forall|earlier: int, later: int|
        0 <= earlier < later < deliveries.len() ==> #[trigger] deliveries[earlier]
            != #[trigger] deliveries[later]
}

/// Whether the deliveries come in the order of their writes when that order is kept.
pub open spec fn order_allows(order: DeliveryOrder, deliveries: Seq<nat>) -> bool {
    order is AsWritten ==> forall|earlier: int, later: int|
        0 <= earlier < later < deliveries.len() ==> #[trigger] deliveries[earlier]
            <= #[trigger] deliveries[later]
}

/// Whether the deliveries pass over no write when each must arrive and order is kept.
pub open spec fn skips_nothing(guarantee: DeliveryGuarantee, deliveries: Seq<nat>) -> bool {
    ((guarantee.count is ExactlyOnce || guarantee.count is AtLeastOnce)
        && guarantee.order is AsWritten) ==> {
        &&& deliveries.len() > 0 ==> deliveries[0] == 0
        &&& forall|index: int|
            0 < index < deliveries.len() ==> #[trigger] deliveries[index] <= deliveries[index - 1]
                + 1
    }
}

/// Whether each delivery names one of the `written` messages and together they keep the guarantee.
pub open spec fn delivers(
    guarantee: DeliveryGuarantee,
    written: nat,
    deliveries: Seq<nat>,
) -> bool {
    &&& forall|index: int| 0 <= index < deliveries.len() ==> #[trigger] deliveries[index] < written
    &&& count_allows(guarantee.count, deliveries)
    &&& order_allows(guarantee.order, deliveries)
    &&& skips_nothing(guarantee, deliveries)
}

#[cfg_attr(verus_keep_ghost, verifier::broadcast_use_by_default_when_this_crate_is_imported)]
pub broadcast group group_channel_default {
    Channel::lemma_always_true,
}

} // verus!
