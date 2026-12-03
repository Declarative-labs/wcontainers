#![no_std]

mod foreign_implementation {
    #[path = "byte/implementation.rs"]
    mod byte;
}

use core::future::Future;
use core::num::NonZeroU64;
#[cfg(verus_keep_ghost)]
use vstd::future::FutureSpec;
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

/// A carrier of messages from a writer to a reader.
pub trait Channel<M: Message> {
    type WriteError;

    #[allow(
        reviewable::explicit_shared_error,
        reason = "read_into only runs read and passes its error on unchanged"
    )]
    type ReadError;

    type PeekError;

    /// The bytes that a write hands over, which the channel may lend to a reader while the write waits.
    type WriteBuffer: VolatileBytes;

    /// What `write` returns, which completes when the write did.
    type Write<'call>: Future<Output = Result<usize, Self::WriteError>> where Self: 'call;

    type Borrowed<'channel>: VolatileBytes where Self: 'channel;

    type Peeked<'channel>: VolatileBytes where Self: 'channel;

    spec fn delivery_guarantee() -> DeliveryGuarantee;

    /// The messages that `write` has accepted, oldest first.
    spec fn written(&self) -> Seq<M>;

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

    /// Writes whole messages from the buffers in order, once, and completes with the number of bytes written.
    fn write<'call>(&'call mut self, buffers: &'call [Self::WriteBuffer]) -> (writing: Self::Write<
        'call,
    >)
        ensures
            writing.obeys_future_laws(),
            final(self).deliveries() == old(self).deliveries(),
            match writing@ {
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
    // TODO: state what holds when the borrow ends: `written()` is as it was, and `deliveries()` grew by
    // `readable(limit)`.
    fn read(&mut self, limit: NonZeroU64) -> (borrowed: Result<Self::Borrowed<'_>, Self::ReadError>)
        ensures
            delivers(
                Self::delivery_guarantee(),
                old(self).written().len(),
                old(self).deliveries() + old(self).readable(limit),
            ),
            match borrowed {
                Ok(bytes) => {
                    &&& old(self).readable(limit).len() > 0
                    &&& old(self).readable(limit).len() <= limit.get()
                    &&& deserializes_to(
                        Seq::empty().push(bytes.spec_view_target()),
                        bytes.spec_view_target().length as usize,
                        delivered_messages(old(self).written(), old(self).readable(limit)),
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
            match peeked {
                Ok(bytes) => {
                    &&& self.readable(limit).len() > 0
                    &&& self.readable(limit).len() <= limit.get()
                    &&& deserializes_to(
                        Seq::empty().push(bytes.spec_view_target()),
                        bytes.spec_view_target().length as usize,
                        delivered_messages(self.written(), self.readable(limit)),
                    )
                },
                Err(error) => self.readable(limit).len() == 0 && self.peek_error_is_applicable(
                    error,
                ),
            },
    ;

    /// Copies the next messages into the buffers, one message for each buffer in order, and returns the number of bytes placed.
    // TODO: state, once `read` says what holds when its borrow ends: `written()` is as it was, the buffers are
    // the same views, the guarantee holds over both logs, and the bytes placed are exactly the messages delivered.
    fn read_into<Bytes: VolatileBytesMut>(&mut self, buffers: &mut [Bytes]) -> (read: Result<
        usize,
        Self::ReadError,
    >)
        requires
            forall|index: int|
                0 <= index < old(buffers)@.len() ==> (#[trigger] old(
                    buffers,
                )@[index]).spec_view_target().length == M::length(),
    {
        let Some(limit) = NonZeroU64::new(buffers.len() as u64) else {
            return Ok(usize::MIN);
        };
        let borrowed = self.read(limit)?;
        let mut count = usize::MIN;
        for index in usize::MIN..buffers.len()
            invariant
                buffers@.len() == old(buffers)@.len(),
        {
            let length = buffers[index].len();
            let mut offset = u64::MIN;
            while offset < length
                invariant
                    offset <= length,
                    index < buffers@.len(),
                    buffers@.len() == old(buffers)@.len(),
                decreases length - offset,
            {
                if count == usize::MAX {
                    return Ok(count);
                }
                match borrowed.read_array_at(count as u64) {
                    Some([byte]) => {
                        if !buffers[index].write_array_at(offset, [byte]) {
                            return Ok(count);
                        }
                        count += 1;
                        offset += 1;
                    },
                    None => return Ok(count),
                }
            }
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
    &&& wcontainers_volatile_bytes::ever_holds(
        targets[index],
        0,
        held[index],
        held[index].len() as usize,
    )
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

} // verus!
