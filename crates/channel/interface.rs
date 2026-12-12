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
    type Writer: ChannelWriter<M>;

    type Reader: ChannelReader<M>;

    fn into_halves(self) -> (halves: (Self::Writer, Self::Reader))
        ensures
            halves.0.history().channel_identifier == halves.1.history().channel_identifier,
            halves.0.history().written.len() == 0,
            halves.0.history().written_from.len() == 0,
            halves.1.history().deliveries.len() == 0,
            halves.0.is_writable(),
    ;

    /// Relates a writer and a reader of one channel: each knows a prefix of what the other has done.
    proof fn lemma_relate_halves(tracked writer: &Self::Writer, tracked reader: &Self::Reader)
        requires
            writer.history().channel_identifier == reader.history().channel_identifier,
        ensures
            reader.history().written.is_prefix_of(writer.history().written),
            reader.history().written_from.is_prefix_of(writer.history().written_from),
            writer.history().deliveries.is_prefix_of(reader.history().deliveries),
    ;
}

/// A message, or the close that ends the messages of a channel.
pub enum Written<Message> {
    Message(Message),
    Close,
}

/// The written and delivered messages of one channel, as far as one of its halves knows.
pub ghost struct ChannelHistory<M> {
    /// The identity of the channel, which its writer and its reader have in common.
    pub channel_identifier: vstd::resource::Loc,
    /// The messages that `write` has accepted, oldest first, and after them the close if the writer has closed.
    pub written: Seq<Written<M>>,
    /// Memory inside the buffers of the write that each message in `written` came from, oldest first.
    pub written_from: Seq<wcontainers_volatile_bytes::MemoryViewTarget>,
    /// Each message that `read` has returned, oldest first, as the position in `written` of the write it came from.
    pub deliveries: Seq<nat>,
}

/// The operations of a channel that accept messages from a writer.
pub trait ChannelWriter<M: Message> {
    /// The reason that the channel is not writable.
    type NotWritableError;

    type WriteError;

    /// The bytes that a write hands over, which the channel may lend to a reader.
    type WriteBuffer: VolatileBytes;

    /// The history of the channel, as far as this writer knows.
    spec fn history(&self) -> ChannelHistory<M>;

    spec fn is_writable(&self) -> bool;

    /// Whether the channel is in the state that this error reports.
    spec fn write_error_is_applicable(&self, error: Self::WriteError) -> bool;

    /// Writes whole messages from the buffers in order, once, and returns the number of bytes written.
    fn write(&mut self, buffers: &[Self::WriteBuffer]) -> (wrote: Result<usize, Self::WriteError>)
        requires
            old(self).is_writable(),
            !is_closed(old(self).history().written),
        ensures
            final(self).history().channel_identifier == old(self).history().channel_identifier,
            final(self).history().deliveries == old(self).history().deliveries,
            old(self).history().written_from.is_prefix_of(final(self).history().written_from),
            forall|index: int|
                old(self).history().written.len() <= index < final(self).history().written.len()
                    ==> lies_in(
                    #[trigger] final(self).history().written_from[index],
                    M::length(),
                    view_targets(buffers@),
                ),
            match wrote {
                Ok(count) => {
                    &&& count == 0 ==> are_empty(view_targets(buffers@))
                    &&& old(self).history().written.is_prefix_of(final(self).history().written)
                    &&& deserializes_to(
                        view_targets(buffers@),
                        count,
                        messages_of(
                            final(self).history().written.skip(
                                old(self).history().written.len() as int,
                            ),
                        ),
                    )
                    &&& forall|index: int|
                        old(self).history().written.len() <= index
                            < final(self).history().written.len()
                            ==> #[trigger] final(self).history().written[index] is Message
                },
                Err(error) => final(self).history().written == old(self).history().written && old(
                    self,
                ).write_error_is_applicable(error),
            },
    ;

    /// Ends the messages, so that the reader finds the close after them.
    fn close(&mut self)
        requires
            !is_closed(old(self).history().written),
        ensures
            final(self).history() == (ChannelHistory {
                written: old(self).history().written.push(Written::Close),
                ..old(self).history()
            }),
    ;

    /// Returns Ok exactly when a `write` has nothing to wait for, and otherwise the reason.
    // VERUS: no clause on when a future becomes ready, so the wait is a poll step and not a future.
    fn poll_writable(&mut self, context: &mut Context<'_>) -> (polled: Result<
        (),
        Self::NotWritableError,
    >)
        ensures
            final(self).history().channel_identifier == old(self).history().channel_identifier,
            final(self).history().written == old(self).history().written,
            final(self).history().written_from == old(self).history().written_from,
            old(self).history().deliveries.is_prefix_of(final(self).history().deliveries),
            polled is Ok <==> final(self).is_writable(),
    ;

    /// Reports Ready exactly when every message in `history().written` has been delivered.
    // VERUS: no clause on when a future becomes ready, so the wait is a poll step and not a future.
    fn poll_delivered(&mut self, context: &mut Context<'_>) -> (polled: Poll<()>)
        ensures
            final(self).history().channel_identifier == old(self).history().channel_identifier,
            final(self).history().written == old(self).history().written,
            final(self).history().written_from == old(self).history().written_from,
            old(self).history().deliveries.is_prefix_of(final(self).history().deliveries),
            polled is Ready <==> forall|position: nat|
                position < final(self).history().written.len()
                    ==> #[trigger] final(self).history().deliveries.contains(position),
    ;
}

/// The operations of a channel that lend its messages to a reader.
pub trait ChannelReader<M: Message> {
    #[allow(
        reviewable::explicit_shared_error,
        reason = "read_into only runs read and passes its error on unchanged"
    )]
    type ReadError;

    type PeekError;

    type NotReadableError;

    type Borrowed<'channel>: LentBytes where Self: 'channel;

    type Peeked<'channel>: LentBytes where Self: 'channel;

    spec fn delivery_guarantee() -> DeliveryGuarantee;

    /// The history of the channel, as far as this reader knows.
    spec fn history(&self) -> ChannelHistory<M>;

    /// Each message that `read` or `peek` lends next, at most `limit` of them, oldest first, as its position in `history().written`.
    spec fn readable(&self, limit: NonZeroU64) -> Seq<nat>;

    broadcast proof fn lemma_always_true(&self, first: NonZeroU64, second: NonZeroU64)
        ensures
            #![trigger self.readable(first), self.readable(second)]
            self.readable(first).len() > 0 <==> self.readable(second).len() > 0,
            forall|index: int|
                0 <= index < self.history().written.len() - 1
                    ==> #[trigger] self.history().written[index] is Message,
            forall|index: int|
                0 <= index < self.readable(first).len()
                    && self.history().written[#[trigger] self.readable(
                    first,
                )[index] as int] is Close ==> self.readable(first).len() == 1,
            !delivers_each(
                Self::delivery_guarantee().count,
                self.history().written.len(),
                self.history().deliveries,
            ) ==> exists|index: int|
                0 <= index < self.readable(first).len() && !self.history().deliveries.contains(
                    #[trigger] self.readable(first)[index],
                ),
    ;

    spec fn read_error_is_applicable(&self, error: Self::ReadError) -> bool;

    spec fn peek_error_is_applicable(&self, error: Self::PeekError) -> bool;

    /// Lends the next messages, at most `limit` of them, which are counted as delivered when the borrowed bytes are dropped.
    fn read(&mut self, limit: NonZeroU64) -> (borrowed: Result<
        Written<Self::Borrowed<'_>>,
        Self::ReadError,
    >)
        requires
            old(self).readable(limit).len() > 0,
        ensures
            delivers(
                Self::delivery_guarantee(),
                old(self).history().written.len(),
                old(self).history().deliveries + old(self).readable(limit),
            ),
            match borrowed {
                Ok(read) => {
                    &&& final(self).history() == (ChannelHistory {
                        deliveries: old(self).history().deliveries + old(self).readable(limit),
                        ..old(self).history()
                    })
                    &&& old(self).readable(limit).len() <= limit.get()
                    &&& match read {
                        Written::Message(bytes) => {
                            &&& are_messages(old(self).history().written, old(self).readable(limit))
                            &&& lends(
                                bytes,
                                messages_of(old(self).history().written),
                                old(self).history().written_from,
                                old(self).readable(limit),
                            )
                        },
                        Written::Close => !are_messages(
                            old(self).history().written,
                            old(self).readable(limit),
                        ),
                    }
                },
                Err(error) => final(self).history() == old(self).history() && old(
                    self,
                ).read_error_is_applicable(error),
            },
    ;

    /// Lends the next messages, at most `limit` of them, which stay undelivered.
    fn peek(&self, limit: NonZeroU64) -> (peeked: Result<
        Written<Self::Peeked<'_>>,
        Self::PeekError,
    >)
        requires
            self.readable(limit).len() > 0,
        ensures
            delivers(
                Self::delivery_guarantee(),
                self.history().written.len(),
                self.history().deliveries + self.readable(limit),
            ),
            match peeked {
                Ok(peeked) => {
                    &&& self.readable(limit).len() <= limit.get()
                    &&& match peeked {
                        Written::Message(bytes) => {
                            &&& are_messages(self.history().written, self.readable(limit))
                            &&& lends(
                                bytes,
                                messages_of(self.history().written),
                                self.history().written_from,
                                self.readable(limit),
                            )
                        },
                        Written::Close => !are_messages(
                            self.history().written,
                            self.readable(limit),
                        ),
                    }
                },
                Err(error) => self.peek_error_is_applicable(error),
            },
    ;

    /// Returns Ok exactly when a `read` would lend messages, and otherwise the reason.
    // VERUS: no clause on when a future becomes ready, so the wait is a poll step and not a future.
    fn poll_readable(&mut self, context: &mut Context<'_>) -> (polled: Result<
        (),
        Self::NotReadableError,
    >)
        ensures
            final(self).history().channel_identifier == old(self).history().channel_identifier,
            final(self).history().deliveries == old(self).history().deliveries,
            old(self).history().written.is_prefix_of(final(self).history().written),
            old(self).history().written_from.is_prefix_of(final(self).history().written_from),
            polled is Ok <==> exists|limit: NonZeroU64|
                (#[trigger] final(self).readable(limit)).len() > 0,
    ;

    /// Copies the next messages, at most `limit` of them, into the buffer, and returns the number of bytes placed.
    // VERUS: a loop keeps only its invariants, so the body is checked as one piece to keep what `read` ensured.
    #[verifier::loop_isolation(false)]
    fn read_into<Bytes: VolatileBytesMut>(
        &mut self,
        buffer: &mut Bytes,
        limit: NonZeroU64,
    ) -> (read: Result<Written<usize>, Self::ReadError>)
        requires
            old(self).readable(limit).len() > 0,
            old(buffer).spec_view_target().length == M::length() * limit.get(),
        ensures
            delivers(
                Self::delivery_guarantee(),
                old(self).history().written.len(),
                old(self).history().deliveries + old(self).readable(limit),
            ),
            final(buffer).spec_view_target() == old(buffer).spec_view_target(),
            match read {
                Ok(read) => {
                    &&& final(self).history() == (ChannelHistory {
                        deliveries: old(self).history().deliveries + old(self).readable(limit),
                        ..old(self).history()
                    })
                    &&& old(self).readable(limit).len() <= limit.get()
                    &&& match read {
                        Written::Message(count) => {
                            &&& are_messages(old(self).history().written, old(self).readable(limit))
                            &&& count == vstd::math::min(
                                (M::length() * old(self).readable(limit).len()) as int,
                                usize::MAX as int,
                            )
                            &&& wrote_written_bytes::<M>(
                                old(buffer).write_log_sequence(),
                                final(buffer).write_log_sequence(),
                                old(buffer).spec_view_target(),
                                count,
                                old(self).history().written_from,
                                old(self).readable(limit),
                            )
                        },
                        Written::Close => !are_messages(
                            old(self).history().written,
                            old(self).readable(limit),
                        ) && *final(buffer) == *old(buffer),
                    }
                },
                Err(error) => final(self).history() == old(self).history() && old(
                    self,
                ).read_error_is_applicable(error) && *final(buffer) == *old(buffer),
            },
    {
        let borrowed = match self.read(limit)? {
            Written::Message(borrowed) => borrowed,
            Written::Close => {
                return Ok(Written::Close);
            },
        };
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
                        old(self).history().written_from[positions[index
                            / M::length() as int] as int],
                        (index % M::length() as int) as u64,
                        seq![#[trigger] placed[index]],
                    ),
            decreases lent - count as u64,
        {
            if count == usize::MAX {
                return Ok(Written::Message(count));
            }
            let mut byte = [u8::MIN];
            borrowed.read_at(count as u64, &mut byte);
            buffer.write_array_at(count as u64, byte);
            proof {
                placed = placed.push(byte[0]);
            }
            count += 1;
        }
        Ok(Written::Message(count))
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

/// Whether the last of the written entries is the close.
pub open spec fn is_closed<M>(written: Seq<Written<M>>) -> bool {
    written.len() > 0 && written.last() is Close
}

/// Whether the entry at each of the positions is a message.
pub open spec fn are_messages<M>(written: Seq<Written<M>>, positions: Seq<nat>) -> bool {
    forall|index: int|
        0 <= index < positions.len() ==> written[#[trigger] positions[index] as int] is Message
}

/// The message at each position where the entry is a message.
pub open spec fn messages_of<M>(written: Seq<Written<M>>) -> Seq<M> {
    written.map_values(
        |entry: Written<M>|
            match entry {
                Written::Message(message) => message,
                Written::Close => arbitrary(),
            },
    )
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

/// Whether each of the `written` messages has been delivered when the count says that each arrives.
pub open spec fn delivers_each(count: DeliveryCount, written: nat, deliveries: Seq<nat>) -> bool {
    (count is ExactlyOnce || count is AtLeastOnce) ==> forall|position: nat|
        position < written ==> #[trigger] deliveries.contains(position)
}

#[cfg_attr(verus_keep_ghost, verifier::broadcast_use_by_default_when_this_crate_is_imported)]
pub broadcast group group_channel_default {
    ChannelReader::lemma_always_true,
}

} // verus!
