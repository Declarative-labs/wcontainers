#![no_std]

use vstd::prelude::*;
use wcontainers_byte_source::ByteSource;
use wcontainers_message::Message;

verus! {

/// The decision maker for attaching tags to messages.
pub trait Indexer<M: Message> {
    type Tag;

    type Tags: Tags<Self::Tag>;

    type Config;

    fn new(config: Self::Config) -> (indexer: Self) where Self: Sized
        ensures
            indexer.config() == config,
            indexer.received_without_view().len() == 0,
            indexer.received_malformed().len() == 0,
        no_unwind
    ;

    spec fn config(&self) -> Self::Config;

    spec fn tags(config: Self::Config, message: M) -> Set<Self::Tag>;

    broadcast proof fn lemma_always_true(config: Self::Config, message: M)
        ensures
            #![trigger Self::tags(config, message)]
            exists|tag: Self::Tag| #[trigger]
                Self::tags(config, message).contains(tag),
    ;

    fn compute_tags<Source: ByteSource>(&self, source: Source, length: usize) -> (computed:
        Self::Tags)
        requires
            produces_one_message::<M, Source>(source, length),
        ensures
            exists|bytes: Seq<u8>|
                wcontainers_byte_source::are_expected(source.will_produce(), bytes)
                    && computed.order().to_set() == Self::tags(
                    self.config(),
                    #[trigger] M::deserialize(bytes)->0[0],
                ),
            computed.order().no_duplicates(),
        no_unwind
    ;

    spec fn reads_without_view(message: M, tag: Self::Tag) -> bool;

    /// Each message that `receive_without_view` has received, with its tag, oldest first.
    spec fn received_without_view(&self) -> Seq<(M, Self::Tag)>;

    /// Receives unread messages with tags that don't have an open view.
    ///
    /// "read" being returned true treats the message as having been read,
    /// while returning false treats the message as having been peeked.
    fn receive_without_view<Source: ByteSource>(
        &mut self,
        source: Source,
        length: usize,
        tag: &Self::Tag,
    ) -> (read: bool)
        requires
            produces_one_message::<M, Source>(source, length),
            forall|bytes: Seq<u8>|
                wcontainers_byte_source::are_expected(source.will_produce(), bytes) ==> Self::tags(
                    old(self).config(),
                    #[trigger] M::deserialize(bytes)->0[0],
                ).contains(*tag),
        ensures
            exists|bytes: Seq<u8>|
                {
                    &&& wcontainers_byte_source::are_expected(source.will_produce(), bytes)
                    &&& read == Self::reads_without_view(
                        #[trigger] M::deserialize(bytes)->0[0],
                        *tag,
                    )
                    &&& final(self).received_without_view() == old(
                        self,
                    ).received_without_view().push((M::deserialize(bytes)->0[0], *tag))
                },
            final(self).received_malformed() == old(self).received_malformed(),
            final(self).config() == old(self).config(),
        no_unwind
    ;

    /// Each run of malformed bytes that `receive_malformed` has received, oldest first.
    spec fn received_malformed(&self) -> Seq<Seq<u8>>;

    /// Receives a run of bytes that arrived malformed, with the reason, which no view reads.
    fn receive_malformed<Source: ByteSource>(
        &mut self,
        source: Source,
        length: usize,
        reason: M::MalformedError,
    )
        requires
            source.will_produce() matches Some(expected) && expected.len() == length,
            exists|bytes: Seq<u8>|
                wcontainers_byte_source::are_expected(source.will_produce(), bytes)
                    && #[trigger] M::deserialize(bytes) is None,
        ensures
            exists|bytes: Seq<u8>|
                {
                    &&& wcontainers_byte_source::are_expected(source.will_produce(), bytes)
                    &&& #[trigger] M::deserialize(bytes) is None
                    &&& final(self).received_malformed() == old(self).received_malformed().push(
                        bytes,
                    )
                },
            final(self).received_without_view() == old(self).received_without_view(),
            final(self).config() == old(self).config(),
        no_unwind
    ;
}

pub trait Tags<Tag> {
    spec fn order(&self) -> Seq<Tag>;

    fn as_slice(&self) -> (slice: &[Tag])
        ensures
            slice@ == self.order(),
        no_unwind
    ;
}

/// Whether the source produces `length` bytes, and every run of bytes that it may produce is exactly one message.
pub open spec fn produces_one_message<M: Message, Source: ByteSource>(
    source: Source,
    length: usize,
) -> bool {
    &&& source.will_produce() matches Some(expected)
    &&& expected.len() == length
    &&& exists|bytes: Seq<u8>| wcontainers_byte_source::are_expected(source.will_produce(), bytes)
    &&& forall|bytes: Seq<u8>|
        wcontainers_byte_source::are_expected(source.will_produce(), bytes) ==> (
        #[trigger] M::deserialize(bytes)) is Some && M::deserialize(bytes)->0.len() == 1
}

#[cfg_attr(verus_keep_ghost, verifier::broadcast_use_by_default_when_this_crate_is_imported)]
pub broadcast group group_indexer_default {
    Indexer::lemma_always_true,
}

} // verus!
