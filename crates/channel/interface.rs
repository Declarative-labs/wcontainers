#![no_std]

use core::convert::Infallible;
use core::num::NonZeroU64;
use core::task::Poll;
use thiserror::Error;
use vstd::prelude::*;
use wcontainers_byte_sink::ByteSink;
use wcontainers_byte_source::ByteSource;
use wcontainers_delivery_count::DeliveryCount;
use wcontainers_delivery_order::DeliveryOrder;
use wcontainers_indexer::Indexer;
use wcontainers_infallible_waker::InfallibleContext;
use wcontainers_message::Message;

verus! {

/// A carrier of messages from a writer to a reader.
pub trait Channel<
    M: Message,
    Count: DeliveryCount,
    Order: DeliveryOrder<Written<M>>,
    Index: Indexer<M>,
    Source: ByteSource,
> {
    type Writer: ChannelWriter<M, Count, Order, Source>;

    type Reader: ChannelReader<M, Count, Order, Index>;

    fn into_halves(self) -> (halves: (Self::Writer, Self::Reader))
        ensures
            halves.0.history().channel_identifier == halves.1.channel_identifier(),
            halves.0.history().written.len() == 0,
            halves.1.viewed_tags() == Set::<Index::Tag>::empty(),
            forall|tag: Index::Tag| (#[trigger] halves.1.tag_history(tag)).written.len() == 0,
            halves.1.indexer().received_without_view().len() == 0,
            halves.0.is_writable(),
        no_unwind
    ;

    /// Relates a writer and a tag that has no view: the tag's history is of the writer's messages with the tag, in order.
    proof fn lemma_relate_tag(
        tracked writer: &Self::Writer,
        tracked reader: &Self::Reader,
        tag: Index::Tag,
    )
        requires
            writer.history().channel_identifier == reader.channel_identifier(),
            !reader.viewed_tags().contains(tag),
        ensures
            is_history_of_tag::<M, Index>(
                reader.indexer().config(),
                reader.tag_history(tag),
                tag,
                writer.history(),
            ),
    ;

    /// Relates a writer and a view of one channel: the view reads the writer's messages with its tag, in order.
    proof fn lemma_relate_view(
        tracked writer: &Self::Writer,
        tracked view: &<Self::Reader as ChannelReader<M, Count, Order, Index>>::View,
    )
        requires
            writer.history().channel_identifier == view.tag_history().channel_identifier,
        ensures
            is_history_of_tag::<M, Index>(
                view.indexer_config(),
                view.tag_history(),
                view.tag(),
                writer.history(),
            ),
    ;
}

/// A channel with no "wire" between its halves, which transfers each write to its reader itself.
///
/// A "wire" is defined as the unreliable substrate (typically literal hardware wires) that we have to trust to transmit messages.
pub trait DirectChannel<
    M: Message,
    Count: DeliveryCount,
    Order: DeliveryOrder<Written<M>>,
    Index: Indexer<M>,
    Source: ByteSource,
>: Channel<
    M,
    Count,
    Order,
    Index,
    Source,
    Reader: ChannelReader<
        M,
        Count,
        Order,
        Index,
        View: TagReader<M, Count, Order, ReadError = Infallible, PeekError = Infallible>,
    >,
> {
    /// Brings the view's tag history up to date with every write of the writer that the view reads.
    proof fn observe_writes(
        tracked writer: &Self::Writer,
        tracked view: &mut <Self::Reader as ChannelReader<M, Count, Order, Index>>::View,
    )
        requires
            writer.history().channel_identifier == old(view).tag_history().channel_identifier,
        ensures
            final(view).tag_history().channel_identifier == old(
                view,
            ).tag_history().channel_identifier,
            final(view).tag() == old(view).tag(),
            final(view).indexer_config() == old(view).indexer_config(),
            final(view).tag_history().written == entries_tagged::<M, Index>(
                old(view).indexer_config(),
                writer.history().written,
                old(view).tag(),
            ),
            final(view).tag_history().deliveries == old(view).tag_history().deliveries,
            old(view).tag_history().dropped.is_prefix_of(final(view).tag_history().dropped),
    ;

    /// Brings the tag history of each tag with no view up to date with every write of the writer.
    proof fn observe_writes_without_view(tracked writer: &Self::Writer, tracked reader: &mut Self::Reader)
        requires
            writer.history().channel_identifier == old(reader).channel_identifier(),
        ensures
            final(reader).indexer() == old(reader).indexer(),
            final(reader).channel_identifier() == old(reader).channel_identifier(),
            final(reader).viewed_tags() == old(reader).viewed_tags(),
            forall|tag: Index::Tag|
                if final(reader).viewed_tags().contains(tag) {
                    #[trigger] final(reader).tag_history(tag) == old(reader).tag_history(tag)
                } else {
                    #[trigger] final(reader).tag_history(tag) == (ChannelHistory {
                        written: entries_tagged::<M, Index>(
                            old(reader).indexer().config(),
                            writer.history().written,
                            tag,
                        ),
                        ..old(reader).tag_history(tag)
                    })
                },
    ;

    /// Relates the reader to its writer: the indexer receives nothing malformed, since what the writer wrote never is.
    proof fn lemma_nothing_is_malformed(tracked reader: &Self::Reader)
        ensures
            reader.indexer().received_malformed().len() == 0,
    ;
}

/// The half of a channel that opens one view for each tag of its messages and reads nothing itself.
pub trait ChannelReader<
    M: Message,
    Count: DeliveryCount,
    Order: DeliveryOrder<Written<M>>,
    Index: Indexer<M>,
> {
    /// A reader of the messages with one tag.
    type View: TagReader<M, Count, Order, Tag = Index::Tag, IndexerConfig = Index::Config>;

    spec fn channel_identifier(&self) -> vstd::resource::Loc;

    /// The tags that have a view.
    spec fn viewed_tags(&self) -> Set<Index::Tag>;

    /// The history of the messages with the tag while the tag has no view, as far as this half knows.
    spec fn tag_history(&self, tag: Index::Tag) -> ChannelHistory<M>;

    /// The indexer, which receives each message that has a tag with no view.
    spec fn indexer(&self) -> Index;

    broadcast proof fn lemma_always_true(&self, tag: Index::Tag)
        ensures
            #![trigger self.tag_history(tag)]
            Count::minimum() == 0 || self.tag_history(tag).dropped.len() == 0,
    ;

    /// Opens the view of the tag, which continues the tag's history.
    fn open_view(&mut self, tag: Index::Tag) -> (view: Self::View)
        requires
            !old(self).viewed_tags().contains(tag),
        ensures
            final(self).indexer().config() == old(self).indexer().config(),
            final(self).channel_identifier() == old(self).channel_identifier(),
            final(self).viewed_tags() == old(self).viewed_tags().insert(tag),
            view.tag() == tag,
            view.indexer_config() == old(self).indexer().config(),
            view.tag_history() == old(self).tag_history(tag),
            view.tag_history().channel_identifier == old(self).channel_identifier(),
            final(self).indexer().received_without_view() == old(
                self,
            ).indexer().received_without_view(),
            forall|other: Index::Tag|
                other != tag ==> #[trigger] final(self).tag_history(other) == old(self).tag_history(
                    other,
                ),
        no_unwind
    ;

    /// Closes the view, which frees its tag for a later view that continues the tag's history.
    fn close_view(&mut self, view: Self::View)
        requires
            view.tag_history().channel_identifier == old(self).channel_identifier(),
        ensures
            final(self).indexer().config() == old(self).indexer().config(),
            final(self).channel_identifier() == old(self).channel_identifier(),
            final(self).viewed_tags() == old(self).viewed_tags().remove(view.tag()),
            old(self).indexer().received_without_view().is_prefix_of(
                final(self).indexer().received_without_view(),
            ),
            has_grown_without_view::<M, Index>(
                final(self).tag_history(view.tag()),
                view.tag_history(),
                view.tag(),
                received_since::<M, Index>(
                    final(self).indexer().received_without_view(),
                    old(self).indexer().received_without_view(),
                    view.tag(),
                ),
            ),
            forall|other: Index::Tag|
                other != view.tag() ==> {
                    &&& #[trigger] final(self).tag_history(other) == old(self).tag_history(other)
                    &&& received_since::<M, Index>(
                        final(self).indexer().received_without_view(),
                        old(self).indexer().received_without_view(),
                        other,
                    ).len() == 0
                },
        no_unwind
    ;

    /// Reports a tag that has a waiting message and no view, exactly when there is one.
    // VERUS: no clause on when a future becomes ready, so the wait is a poll step and not a future.
    fn poll_unviewed_tag(&mut self, context: &mut InfallibleContext<'_>) -> (polled: Poll<
        Index::Tag,
    >)
        ensures
            final(self).indexer().config() == old(self).indexer().config(),
            final(self).channel_identifier() == old(self).channel_identifier(),
            final(self).viewed_tags() == old(self).viewed_tags(),
            old(self).indexer().received_without_view().is_prefix_of(
                final(self).indexer().received_without_view(),
            ),
            forall|tag: Index::Tag|
                if final(self).viewed_tags().contains(tag) {
                    (#[trigger] received_since::<M, Index>(
                        final(self).indexer().received_without_view(),
                        old(self).indexer().received_without_view(),
                        tag,
                    )).len() == 0
                } else {
                    has_grown_without_view::<M, Index>(
                        final(self).tag_history(tag),
                        old(self).tag_history(tag),
                        tag,
                        received_since::<M, Index>(
                            final(self).indexer().received_without_view(),
                            old(self).indexer().received_without_view(),
                            tag,
                        ),
                    )
                },
            forall|tag: Index::Tag|
                !final(self).viewed_tags().contains(tag) ==> is_settled_without_view::<
                    M,
                    Count,
                    Index,
                >(
                    #[trigger] final(self).tag_history(tag),
                    tag,
                    final(self).indexer().received_without_view(),
                ),
            polled matches Poll::Ready(tag) ==> {
                &&& !final(self).viewed_tags().contains(tag)
                &&& has_waiting_message::<M, Count>(final(self).tag_history(tag))
            },
            polled is Pending ==> forall|tag: Index::Tag|
                !final(self).viewed_tags().contains(tag) ==> !has_waiting_message::<M, Count>(
                    #[trigger] final(self).tag_history(tag),
                ),
        no_unwind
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
    /// Each message or close that the channel has dropped and will never deliver, oldest first, as its position in `written`.
    pub dropped: Seq<nat>,
}

/// The operations of a channel that accept messages from a writer.
pub trait ChannelWriter<
    M: Message,
    Count: DeliveryCount,
    Order: DeliveryOrder<Written<M>>,
    Source: ByteSource,
> {
    /// The reason that the channel is not writable.
    type NotWritableError;

    type WriteError;

    /// The history of the channel, as far as this writer knows.
    spec fn history(&self) -> ChannelHistory<M>;

    spec fn is_writable(&self) -> bool;

    broadcast proof fn lemma_always_true(&self)
        ensures
            #![trigger self.history()]
            Count::minimum() == 0 || self.history().dropped.len() == 0,
            delivers::<M, Count, Order>(self.history().written, self.history().deliveries),
    ;

    /// Writes the `length` bytes of the source as whole messages, all of them or none.
    fn write(&mut self, source: Source, length: usize) -> (wrote: Result<
        (),
        WriteFromSourceError<Source, M::MalformedError, Self::WriteError>,
    >)
        requires
            old(self).is_writable(),
            !is_closed(old(self).history().written),
            source.will_produce() matches Some(expected) && expected.len() == length,
        ensures
            match wrote {
                Ok(()) => exists|bytes: Seq<u8>|
                    {
                        &&& wcontainers_byte_source::are_expected(source.will_produce(), bytes)
                        &&& #[trigger] M::deserialize(bytes) matches Some(messages)
                        &&& final(self).history() == (ChannelHistory {
                            written: old(self).history().written + messages.map_values(
                                |message: M| Written::Message(message),
                            ),
                            ..old(self).history()
                        })
                    },
                Err(failed) => {
                    &&& final(self).history() == old(self).history()
                    &&& exists|consumed: nat|
                        consumed <= length && failed.unwritten.will_produce() == Some(
                            #[trigger] (source.will_produce()->0).skip(consumed as int),
                        )
                    &&& failed.error is Transmission ==> failed.unwritten.will_produce()
                        == source.will_produce()
                    &&& failed.error is Malformed ==> exists|bytes: Seq<u8>|
                        wcontainers_byte_source::are_expected(source.will_produce(), bytes)
                            && #[trigger] M::deserialize(bytes) is None
                },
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
    fn poll_writable(&mut self, context: &mut InfallibleContext<'_>) -> (polled: Result<
        (),
        Self::NotWritableError,
    >)
        ensures
            final(self).history().channel_identifier == old(self).history().channel_identifier,
            final(self).history().written == old(self).history().written,
            old(self).history().deliveries.is_prefix_of(final(self).history().deliveries),
            old(self).history().dropped.is_prefix_of(final(self).history().dropped),
            polled is Ok <==> final(self).is_writable(),
        no_unwind
    ;

    /// Reports Ready exactly when every entry in `history().written` has been delivered or dropped.
    // VERUS: no clause on when a future becomes ready, so the wait is a poll step and not a future.
    fn poll_delivered(&mut self, context: &mut InfallibleContext<'_>) -> (polled: Poll<()>)
        ensures
            final(self).history().channel_identifier == old(self).history().channel_identifier,
            final(self).history().written == old(self).history().written,
            old(self).history().deliveries.is_prefix_of(final(self).history().deliveries),
            old(self).history().dropped.is_prefix_of(final(self).history().dropped),
            polled is Ready <==> are_accounted_for::<Count>(
                final(self).history().written.len(),
                final(self).history().deliveries,
                final(self).history().dropped,
            ),
        no_unwind
    ;
}

/// The reader of the messages of a channel, scoped to one tag.
pub trait TagReader<M: Message, Count: DeliveryCount, Order: DeliveryOrder<Written<M>>> {
    type Tag;

    type IndexerConfig;

    type ReadError;

    type PeekError;

    type NotReadableError;

    /// The tag whose messages this reader reads.
    spec fn tag(&self) -> Self::Tag;

    /// The configuration of the indexer that tags this reader's messages, which never changes.
    spec fn indexer_config(&self) -> Self::IndexerConfig;

    /// The history of the messages with this reader's tag, as far as this reader knows.
    spec fn tag_history(&self) -> ChannelHistory<M>;

    /// Each message or close that `read` or `peek` will return next, at most `limit` bytes in all, oldest first, as its position in `tag_history().written`.
    spec fn will_read(&self, limit: NonZeroU64) -> Seq<nat>;

    broadcast proof fn lemma_always_true(&self, first: NonZeroU64, second: NonZeroU64)
        ensures
            #![trigger self.will_read(first), self.will_read(second)]
            first.get() <= second.get() ==> self.will_read(first).is_prefix_of(
                self.will_read(second),
            ),
            (self.will_read(second).len() > 0 && match self.tag_history().written[self.will_read(
                second,
            )[0] as int] {
                Written::Message(message) => message.length() <= first.get(),
                Written::Close => true,
            }) ==> self.will_read(first).len() > 0,
            are_messages(self.tag_history().written, self.will_read(first)) ==> total_length(
                delivered_messages(messages_of(self.tag_history().written), self.will_read(first)),
            ) <= first.get(),
            forall|index: int|
                0 <= index < self.tag_history().written.len() - 1
                    ==> #[trigger] self.tag_history().written[index] is Message,
            forall|index: int|
                0 <= index < self.will_read(first).len()
                    && self.tag_history().written[#[trigger] self.will_read(
                    first,
                )[index] as int] is Close ==> self.will_read(first).len() == 1,
            Count::minimum() == 0 || self.tag_history().dropped.len() == 0,
            forall|index: int|
                0 <= index < self.tag_history().dropped.len() ==> {
                    &&& #[trigger] self.tag_history().dropped[index]
                        < self.tag_history().written.len()
                    &&& !self.tag_history().deliveries.contains(self.tag_history().dropped[index])
                },
            forall|index: int|
                0 <= index < self.will_read(first).len() ==> !self.tag_history().dropped.contains(
                    #[trigger] self.will_read(first)[index],
                ),
            !are_accounted_for::<Count>(
                self.tag_history().written.len(),
                self.tag_history().deliveries,
                self.tag_history().dropped,
            ) ==> exists|limit: NonZeroU64| (#[trigger] self.will_read(limit)).len() > 0,
            (!are_accounted_for::<Count>(
                self.tag_history().written.len(),
                self.tag_history().deliveries,
                self.tag_history().dropped,
            ) && self.will_read(first).len() > 0) ==> exists|index: int|
                0 <= index < self.will_read(first).len() && !is_delivered::<Count>(
                    self.tag_history().deliveries,
                    #[trigger] self.will_read(first)[index],
                ),
            delivers::<M, Count, Order>(
                self.tag_history().written,
                self.tag_history().deliveries + self.will_read(first),
            ),
            is_closed(self.tag_history().written) && self.tag_history().deliveries.contains(
                (self.tag_history().written.len() - 1) as nat,
            ) ==> self.will_read(first).len() == 0,
    ;

    /// Reads at most `limit` bytes of whole messages into the sink, returning the number of bytes, and counts them as delivered.
    fn read<Sink: ByteSink>(&mut self, sink: &mut Sink, limit: NonZeroU64) -> (read: Result<
        Written<usize>,
        ReadToSinkError<Self::ReadError, Sink::Error>,
    >)
        requires
            exists|any: NonZeroU64| (#[trigger] old(self).will_read(any)).len() > 0,
            old(sink).capacity() matches Some(capacity) ==> old(sink).received().len()
                + limit.get() <= capacity,
        ensures
            final(self).tag() == old(self).tag(),
            final(self).indexer_config() == old(self).indexer_config(),
            final(sink).capacity() == old(sink).capacity(),
            match read {
                Ok(read) => {
                    &&& old(self).will_read(limit).len() > 0
                    &&& final(self).tag_history() == (ChannelHistory {
                        deliveries: old(self).tag_history().deliveries + old(self).will_read(limit),
                        ..old(self).tag_history()
                    })
                    &&& wrote_messages(
                        old(sink).received(),
                        final(sink).received(),
                        read,
                        old(self).tag_history().written,
                        old(self).will_read(limit),
                    )
                },
                Err(error) => {
                    &&& final(self).tag_history() == old(self).tag_history()
                    &&& wrote_start_of_messages(
                        old(sink).received(),
                        final(sink).received(),
                        old(self).tag_history().written,
                        old(self).will_read(limit),
                    )
                    &&& error is ExceedsLimit ==> old(self).will_read(limit).len() == 0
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
            old(sink).capacity() matches Some(capacity) ==> old(sink).received().len()
                + limit.get() <= capacity,
        ensures
            final(sink).capacity() == old(sink).capacity(),
            match peeked {
                Ok(peeked) => {
                    &&& self.will_read(limit).len() > 0
                    &&& wrote_messages(
                        old(sink).received(),
                        final(sink).received(),
                        peeked,
                        self.tag_history().written,
                        self.will_read(limit),
                    )
                },
                Err(error) => {
                    &&& wrote_start_of_messages(
                        old(sink).received(),
                        final(sink).received(),
                        self.tag_history().written,
                        self.will_read(limit),
                    )
                    &&& error is ExceedsLimit ==> self.will_read(limit).len() == 0
                },
            },
        no_unwind
    ;

    /// Returns Ok exactly when a `read` would read messages or return the close, and otherwise the reason.
    // VERUS: no clause on when a future becomes ready, so the wait is a poll step and not a future.
    fn poll_readable(&mut self, context: &mut InfallibleContext<'_>) -> (polled: Result<
        (),
        Self::NotReadableError,
    >)
        ensures
            final(self).tag() == old(self).tag(),
            final(self).indexer_config() == old(self).indexer_config(),
            final(self).tag_history().channel_identifier == old(
                self,
            ).tag_history().channel_identifier,
            final(self).tag_history().deliveries == old(self).tag_history().deliveries,
            old(self).tag_history().written.is_prefix_of(final(self).tag_history().written),
            old(self).tag_history().dropped.is_prefix_of(final(self).tag_history().dropped),
            polled is Ok <==> exists|limit: NonZeroU64|
                (#[trigger] final(self).will_read(limit)).len() > 0,
        no_unwind
    ;
}

#[derive(Debug, Error, PartialEq)]
#[verifier::external_derive]
pub enum ReadToSinkError<TransmissionError, SinkError> {
    #[error(transparent)]
    Transmission(TransmissionError),
    #[error(transparent)]
    Sink(SinkError),
    #[error("the next message is longer than the limit")]
    ExceedsLimit,
}

#[derive(Debug, Error, PartialEq)]
#[verifier::external_derive]
#[error("the channel did not write the source: {error}")]
pub struct WriteFromSourceError<Source, MalformedError, TransmissionError> {
    /// The source that the write was given, which produces the bytes that the write did not read from it.
    pub unwritten: Source,
    pub error: NotWrittenError<MalformedError, TransmissionError>,
}

#[derive(Debug, Error, PartialEq)]
#[verifier::external_derive]
pub enum NotWrittenError<MalformedError, TransmissionError> {
    #[error("the bytes of the source are malformed: {0}")]
    Malformed(MalformedError),
    #[error(transparent)]
    Transmission(TransmissionError),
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

/// Whether the sink's bytes grew by nothing but bytes from the start of the messages at the positions, and not by all of them.
pub open spec fn wrote_start_of_messages<M: Message>(
    earlier: Seq<u8>,
    later: Seq<u8>,
    written: Seq<Written<M>>,
    positions: Seq<nat>,
) -> bool {
    if positions.len() > 0 && are_messages(written, positions) {
        exists|bytes: Seq<u8>, count: nat|
            {
                &&& count < bytes.len()
                &&& later == earlier + #[trigger] bytes.take(count as int)
                &&& M::deserialize(bytes) == Some(
                    delivered_messages(messages_of(written), positions),
                )
            }
    } else {
        later == earlier
    }
}

/// The number of bytes that the messages take together.
pub open spec fn total_length<M: Message>(messages: Seq<M>) -> nat {
    messages.fold_left(0nat, |sum: nat, message: M| sum + message.length())
}

/// Whether the view of the tag reads the entry: a message with that tag, or the close.
pub open spec fn is_tagged<M: Message, Index: Indexer<M>>(
    config: Index::Config,
    entry: Written<M>,
    tag: Index::Tag,
) -> bool {
    match entry {
        Written::Message(message) => Index::tags(config, message).contains(tag),
        Written::Close => true,
    }
}

/// The positions of the entries that the view of the tag reads, in order.
pub open spec fn positions_tagged<M: Message, Index: Indexer<M>>(
    config: Index::Config,
    written: Seq<Written<M>>,
    tag: Index::Tag,
) -> Seq<nat> {
    Seq::new(written.len(), |position: int| position as nat).filter(
        |position: nat| is_tagged::<M, Index>(config, written[position as int], tag),
    )
}

/// The entries that the view of the tag reads, in order.
pub open spec fn entries_tagged<M: Message, Index: Indexer<M>>(
    config: Index::Config,
    written: Seq<Written<M>>,
    tag: Index::Tag,
) -> Seq<Written<M>> {
    written.filter(|entry: Written<M>| is_tagged::<M, Index>(config, entry, tag))
}

/// Whether the tag's history knows the writer's messages with the tag, in order, and each one that the writer knows as delivered or dropped.
pub open spec fn is_history_of_tag<M: Message, Index: Indexer<M>>(
    config: Index::Config,
    tag_history: ChannelHistory<M>,
    tag: Index::Tag,
    writer: ChannelHistory<M>,
) -> bool {
    &&& tag_history.written.is_prefix_of(entries_tagged::<M, Index>(config, writer.written, tag))
    &&& forall|index: int|
        0 <= index < positions_tagged::<M, Index>(config, writer.written, tag).len()
            && writer.deliveries.contains(
            #[trigger] positions_tagged::<M, Index>(config, writer.written, tag)[index],
        ) ==> index < tag_history.written.len() && tag_history.deliveries.contains(index as nat)
    &&& forall|index: int|
        0 <= index < tag_history.written.len() && writer.dropped.contains(
            #[trigger] positions_tagged::<M, Index>(config, writer.written, tag)[index],
        ) ==> tag_history.deliveries.contains(index as nat) || tag_history.dropped.contains(
            index as nat,
        )
}

/// Whether the indexer reads the entry when the tag has no view: a message that it does not leave for a view.
pub open spec fn is_read_without_view<M: Message, Index: Indexer<M>>(
    entry: Written<M>,
    tag: Index::Tag,
) -> bool {
    entry matches Written::Message(message) && Index::reads_without_view(message, tag)
}

/// The messages with the tag that the indexer received after the earlier record, oldest first.
pub open spec fn received_since<M: Message, Index: Indexer<M>>(
    later: Seq<(M, Index::Tag)>,
    earlier: Seq<(M, Index::Tag)>,
    tag: Index::Tag,
) -> Seq<M> {
    later.skip(earlier.len() as int).filter(|entry: (M, Index::Tag)| entry.1 == tag).map_values(
        |entry: (M, Index::Tag)| entry.0,
    )
}

/// Whether the later history is the earlier one after a time with no view of the tag: the indexer received the messages, and the close needs no reader.
pub open spec fn has_grown_without_view<M: Message, Index: Indexer<M>>(
    later: ChannelHistory<M>,
    earlier: ChannelHistory<M>,
    tag: Index::Tag,
    received: Seq<M>,
) -> bool {
    &&& later.channel_identifier == earlier.channel_identifier
    &&& earlier.written.is_prefix_of(later.written)
    &&& earlier.deliveries.is_prefix_of(later.deliveries)
    &&& delivered_messages(
        messages_of(later.written),
        later.deliveries.skip(earlier.deliveries.len() as int).filter(
            |position: nat| later.written[position as int] is Message,
        ),
    ) == received.filter(|message: M| Index::reads_without_view(message, tag))
    &&& forall|index: int|
        0 <= index < received.len() ==> later.written.contains(
            Written::Message(#[trigger] received[index]),
        )
    &&& earlier.dropped.is_prefix_of(later.dropped)
}

/// Whether each message that the indexer reads is delivered or dropped, and the indexer has received each one that waits.
pub open spec fn is_settled_without_view<M: Message, Count: DeliveryCount, Index: Indexer<M>>(
    history: ChannelHistory<M>,
    tag: Index::Tag,
    received: Seq<(M, Index::Tag)>,
) -> bool {
    &&& forall|position: nat|
        position < history.written.len() && is_read_without_view::<M, Index>(
            #[trigger] history.written[position as int],
            tag,
        ) ==> is_delivered::<Count>(history.deliveries, position) || history.dropped.contains(
            position,
        )
    &&& forall|position: nat|
        position < history.written.len() && #[trigger] history.written[position as int] is Message
            && !is_delivered::<Count>(history.deliveries, position) && !history.dropped.contains(
            position,
        ) ==> received.contains((history.written[position as int]->0, tag))
}

/// Whether a message of the history has been neither delivered nor dropped.
pub open spec fn has_waiting_message<M, Count: DeliveryCount>(history: ChannelHistory<M>) -> bool {
    exists|position: nat|
        position < history.written.len() && #[trigger] history.written[position as int] is Message
            && !is_delivered::<Count>(history.deliveries, position) && !history.dropped.contains(
            position,
        )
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

/// Whether no write is delivered more often than the count allows.
pub open spec fn count_allows<Count: DeliveryCount>(deliveries: Seq<nat>) -> bool {
    Count::maximum() matches Some(maximum) ==> forall|position: nat| #[trigger]
        deliveries.to_multiset().count(position) <= maximum
}

/// Whether no message is delivered before one that must arrive before it.
pub open spec fn order_allows<M, Order: DeliveryOrder<Written<M>>>(
    written: Seq<Written<M>>,
    deliveries: Seq<nat>,
) -> bool {
    forall|earlier: int, later: int|
        0 <= earlier < later < deliveries.len() ==> !Order::must_precede(
            written,
            #[trigger] deliveries[later],
            #[trigger] deliveries[earlier],
        )
}

/// Whether, when no message may be dropped, each delivery comes after every message that must arrive before it.
pub open spec fn skips_nothing<M, Count: DeliveryCount, Order: DeliveryOrder<Written<M>>>(
    written: Seq<Written<M>>,
    deliveries: Seq<nat>,
) -> bool {
    Count::minimum() > 0 ==> forall|index: int, before: nat|
        0 <= index < deliveries.len() && #[trigger] Order::must_precede(
            written,
            before,
            deliveries[index],
        ) ==> deliveries.take(index).contains(before)
}

/// Whether each delivery names one of the written messages and together they keep the guarantee.
pub open spec fn delivers<M, Count: DeliveryCount, Order: DeliveryOrder<Written<M>>>(
    written: Seq<Written<M>>,
    deliveries: Seq<nat>,
) -> bool {
    &&& forall|index: int|
        0 <= index < deliveries.len() ==> #[trigger] deliveries[index] < written.len()
    &&& count_allows::<Count>(deliveries)
    &&& order_allows::<M, Order>(written, deliveries)
    &&& skips_nothing::<M, Count, Order>(written, deliveries)
}

/// Whether the message at the position has been delivered once and as often as the count requires.
pub open spec fn is_delivered<Count: DeliveryCount>(deliveries: Seq<nat>, position: nat) -> bool {
    deliveries.to_multiset().count(position) >= vstd::math::max(Count::minimum() as int, 1)
}

/// Whether each of the `written` messages has been delivered or dropped.
pub open spec fn are_accounted_for<Count: DeliveryCount>(
    written: nat,
    deliveries: Seq<nat>,
    dropped: Seq<nat>,
) -> bool {
    forall|position: nat|
        position < written ==> #[trigger] is_delivered::<Count>(deliveries, position)
            || #[trigger] dropped.contains(position)
}

#[cfg_attr(verus_keep_ghost, verifier::broadcast_use_by_default_when_this_crate_is_imported)]
pub broadcast group group_channel_default {
    ChannelReader::lemma_always_true,
    TagReader::lemma_always_true,
    ChannelWriter::lemma_always_true,
}

} // verus!
