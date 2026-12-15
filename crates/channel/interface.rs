#![no_std]

mod foreign_implementation {
    #[path = "byte/implementation.rs"]
    mod byte;
}

use core::num::NonZeroU64;
use core::task::{Context, Poll};
use thiserror::Error;
use vstd::prelude::*;
use wcontainers_byte_sink::ByteSink;
use wcontainers_byte_source::{ByteExpectation, ByteSource};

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

    /// The number of bytes that the message takes.
    spec fn length(&self) -> nat;
}

/// A carrier of messages from a writer to a reader.
pub trait Channel<M: Message> {
    type Writer: ChannelWriter<M>;

    type Reader: ChannelReader<M>;

    fn into_halves(self) -> (halves: (Self::Writer, Self::Reader))
        ensures
            halves.0.history().channel_identifier == halves.1.history().channel_identifier,
            halves.0.history().written.len() == 0,
            halves.1.history().deliveries.len() == 0,
            halves.0.is_writable(),
        no_unwind
    ;

    /// Relates a writer and a reader of one channel: each knows a prefix of what the other has done.
    proof fn lemma_relate_halves(tracked writer: &Self::Writer, tracked reader: &Self::Reader)
        requires
            writer.history().channel_identifier == reader.history().channel_identifier,
        ensures
            reader.history().written.is_prefix_of(writer.history().written),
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
    /// Each message or close that `read` has returned, oldest first, as its position in `written`.
    pub deliveries: Seq<nat>,
}

/// The operations of a channel that accept messages from a writer.
pub trait ChannelWriter<M: Message> {
    /// The reason that the channel is not writable.
    type NotWritableError;

    type WriteError;

    /// The source that a write moves into the channel.
    type Source: ByteSource;

    /// The history of the channel, as far as this writer knows.
    spec fn history(&self) -> ChannelHistory<M>;

    spec fn is_writable(&self) -> bool;

    /// Writes the `length` bytes of the source as whole messages, all of them or none.
    fn write(&mut self, source: Self::Source, length: usize) -> (wrote: Result<
        (),
        Self::WriteError,
    >)
        requires
            old(self).is_writable(),
            !is_closed(old(self).history().written),
            source.will_produce() matches Some(expected) && expected.len() == length,
        ensures
            match wrote {
                Ok(()) => exists|bytes: Seq<u8>|
                    {
                        &&& are_expected(source.will_produce(), bytes)
                        &&& #[trigger] M::deserialize(bytes) matches Some(messages)
                        &&& final(self).history() == (ChannelHistory {
                            written: old(self).history().written + messages.map_values(
                                |message: M| Written::Message(message),
                            ),
                            ..old(self).history()
                        })
                    },
                Err(_) => final(self).history() == old(self).history(),
            },
        no_unwind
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
        no_unwind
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
            old(self).history().deliveries.is_prefix_of(final(self).history().deliveries),
            polled is Ok <==> final(self).is_writable(),
        no_unwind
    ;

    /// Reports Ready exactly when every entry in `history().written` has been delivered.
    // VERUS: no clause on when a future becomes ready, so the wait is a poll step and not a future.
    fn poll_delivered(&mut self, context: &mut Context<'_>) -> (polled: Poll<()>)
        ensures
            final(self).history().channel_identifier == old(self).history().channel_identifier,
            final(self).history().written == old(self).history().written,
            old(self).history().deliveries.is_prefix_of(final(self).history().deliveries),
            polled is Ready <==> forall|position: nat|
                position < final(self).history().written.len()
                    ==> #[trigger] final(self).history().deliveries.contains(position),
        no_unwind
    ;
}

/// The operations of a channel that stream its messages to a reader.
pub trait ChannelReader<M: Message> {
    type ReadError;

    type PeekError;

    type NotReadableError;

    spec fn delivery_guarantee() -> DeliveryGuarantee;

    /// The history of the channel, as far as this reader knows.
    spec fn history(&self) -> ChannelHistory<M>;

    /// Each message or close that `read` or `peek` will return next, at most `limit` bytes together, oldest first, as its position in `history().written`.
    spec fn will_read(&self, limit: NonZeroU64) -> Seq<nat>;

    broadcast proof fn lemma_always_true(&self, first: NonZeroU64, second: NonZeroU64)
        ensures
            #![trigger self.will_read(first), self.will_read(second)]
            first.get() <= second.get() ==> self.will_read(first).is_prefix_of(
                self.will_read(second),
            ),
            (self.will_read(second).len() > 0 && match self.history().written[self.will_read(
                second,
            )[0] as int] {
                Written::Message(message) => message.length() <= first.get(),
                Written::Close => true,
            }) ==> self.will_read(first).len() > 0,
            are_messages(self.history().written, self.will_read(first)) ==> total_length(
                delivered_messages(messages_of(self.history().written), self.will_read(first)),
            ) <= first.get(),
            forall|index: int|
                0 <= index < self.history().written.len() - 1
                    ==> #[trigger] self.history().written[index] is Message,
            forall|index: int|
                0 <= index < self.will_read(first).len()
                    && self.history().written[#[trigger] self.will_read(
                    first,
                )[index] as int] is Close ==> self.will_read(first).len() == 1,
            !delivers_each(
                Self::delivery_guarantee().count,
                self.history().written.len(),
                self.history().deliveries,
            ) ==> exists|limit: NonZeroU64| (#[trigger] self.will_read(limit)).len() > 0,
            (!delivers_each(
                Self::delivery_guarantee().count,
                self.history().written.len(),
                self.history().deliveries,
            ) && self.will_read(first).len() > 0) ==> exists|index: int|
                0 <= index < self.will_read(first).len() && !self.history().deliveries.contains(
                    #[trigger] self.will_read(first)[index],
                ),
            delivers(
                Self::delivery_guarantee(),
                self.history().written.len(),
                self.history().deliveries + self.will_read(first),
            ),
            is_closed(self.history().written) && self.history().deliveries.contains(
                (self.history().written.len() - 1) as nat,
            ) ==> self.will_read(first).len() == 0,
    ;

    /// Reads at most `limit` bytes of whole messages into the sink, returning the number of bytes, and counts them as delivered.
    fn read<Sink: ByteSink>(&mut self, sink: &mut Sink, limit: NonZeroU64) -> (read: Result<
        Written<usize>,
        ReadToSinkError<Self::ReadError, Sink::Error>,
    >)
        requires
            exists|any: NonZeroU64| (#[trigger] old(self).will_read(any)).len() > 0,
            old(sink).capacity() matches Some(capacity) ==> old(sink).has_written().len()
                + limit.get() <= capacity,
        ensures
            final(sink).capacity() == old(sink).capacity(),
            match read {
                Ok(read) => {
                    &&& old(self).will_read(limit).len() > 0
                    &&& final(self).history() == (ChannelHistory {
                        deliveries: old(self).history().deliveries + old(self).will_read(limit),
                        ..old(self).history()
                    })
                    &&& wrote_messages(
                        old(sink).has_written(),
                        final(sink).has_written(),
                        read,
                        old(self).history().written,
                        old(self).will_read(limit),
                    )
                },
                Err(error) => {
                    &&& final(self).history() == old(self).history()
                    &&& old(sink).has_written().is_prefix_of(final(sink).has_written())
                    &&& error is ExceedsLimit ==> {
                        &&& final(sink).has_written() == old(sink).has_written()
                        &&& old(self).will_read(limit).len() == 0
                    }
                },
            },
        no_unwind
    ;

    /// Reads at most `limit` bytes of whole messages into the sink, returning the number of bytes, and leaves them undelivered.
    fn peek<Sink: ByteSink>(&self, sink: &mut Sink, limit: NonZeroU64) -> (peeked: Result<
        Written<usize>,
        ReadToSinkError<Self::PeekError, Sink::Error>,
    >)
        requires
            exists|any: NonZeroU64| (#[trigger] self.will_read(any)).len() > 0,
            old(sink).capacity() matches Some(capacity) ==> old(sink).has_written().len()
                + limit.get() <= capacity,
        ensures
            final(sink).capacity() == old(sink).capacity(),
            match peeked {
                Ok(peeked) => {
                    &&& self.will_read(limit).len() > 0
                    &&& wrote_messages(
                        old(sink).has_written(),
                        final(sink).has_written(),
                        peeked,
                        self.history().written,
                        self.will_read(limit),
                    )
                },
                Err(error) => {
                    &&& old(sink).has_written().is_prefix_of(final(sink).has_written())
                    &&& error is ExceedsLimit ==> {
                        &&& final(sink).has_written() == old(sink).has_written()
                        &&& self.will_read(limit).len() == 0
                    }
                },
            },
        no_unwind
    ;

    /// Returns Ok exactly when a `read` would read messages or return the close, and otherwise the reason.
    // VERUS: no clause on when a future becomes ready, so the wait is a poll step and not a future.
    fn poll_readable(&mut self, context: &mut Context<'_>) -> (polled: Result<
        (),
        Self::NotReadableError,
    >)
        ensures
            final(self).history().channel_identifier == old(self).history().channel_identifier,
            final(self).history().deliveries == old(self).history().deliveries,
            old(self).history().written.is_prefix_of(final(self).history().written),
            polled is Ok <==> exists|limit: NonZeroU64|
                (#[trigger] final(self).will_read(limit)).len() > 0,
        no_unwind
    ;
}

#[derive(Debug, Error, PartialEq)]
#[verifier::external_derive]
pub enum ReadToSinkError<ChannelError, SinkError> {
    #[error(transparent)]
    Channel(ChannelError),
    #[error(transparent)]
    Sink(SinkError),
    #[error("the next message is longer than the limit")]
    ExceedsLimit,
}

/// Whether the bytes are all that the source produces, each as expected.
pub open spec fn are_expected<Expected: ByteExpectation>(
    will_produce: Option<Seq<Expected>>,
    bytes: Seq<u8>,
) -> bool {
    &&& will_produce matches Some(expected)
    &&& bytes.len() == expected.len()
    &&& forall|index: int|
        0 <= index < bytes.len() ==> (#[trigger] expected[index]).is_met_by(bytes[index])
}

/// Whether the sink's bytes grew by exactly the messages at the positions, as many bytes as `read` holds, or by nothing for the close.
pub open spec fn wrote_messages<M: Message>(
    earlier: Seq<u8>,
    later: Seq<u8>,
    read: Written<usize>,
    written: Seq<Written<M>>,
    positions: Seq<nat>,
) -> bool {
    match read {
        Written::Message(count) => {
            &&& are_messages(written, positions)
            &&& exists|bytes: Seq<u8>|
                {
                    &&& bytes.len() == count
                    &&& later == earlier + bytes
                    &&& #[trigger] M::deserialize(bytes) == Some(
                        delivered_messages(messages_of(written), positions),
                    )
                }
        },
        Written::Close => !are_messages(written, positions) && later == earlier,
    }
}

/// The number of bytes that the messages take together.
pub open spec fn total_length<M: Message>(messages: Seq<M>) -> nat {
    messages.fold_left(0nat, |sum: nat, message: M| sum + message.length())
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
