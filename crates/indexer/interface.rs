#![no_std]

use vstd::prelude::*;
use wcontainers_message::Message;

verus! {

/// The decision maker for attaching tags to messages.
pub trait Indexer<M: Message> {
    type Tag;

    type Tags: Tags<Self::Tag>;

    type Config;

    fn new(config: Self::Config) -> (indexer: Self) where Self: Sized
        ensures
            indexer.received_without_view().len() == 0,
            indexer.received_malformed().len() == 0,
        no_unwind
    ;

    spec fn tags(message: M) -> Set<Self::Tag>;

    broadcast proof fn lemma_always_true(message: M)
        ensures
            #![trigger Self::tags(message)]
            exists|tag: Self::Tag| #[trigger]
                Self::tags(message).contains(tag),
    ;

    fn compute_tags(bytes: &[u8]) -> (computed: Self::Tags)
        requires
            M::deserialize(bytes@) matches Some(messages) && messages.len() == 1,
        ensures
            computed.order().to_set() == Self::tags(M::deserialize(bytes@)->0[0]),
        no_unwind
    ;

    spec fn reads_without_view(message: M, tag: Self::Tag) -> bool;

    /// Each message that `receive_without_view` has received, with its tag, oldest first.
    spec fn received_without_view(&self) -> Seq<(M, Self::Tag)>;

    /// Receives unread messages with tags that don't have an open view.
    ///
    /// "read" being returned true treats the message as having been read,
    /// while returning false treats the message as having been peeked.
    fn receive_without_view(&mut self, bytes: &[u8], tag: &Self::Tag) -> (read: bool)
        requires
            M::deserialize(bytes@) matches Some(messages) && messages.len() == 1,
            Self::tags(M::deserialize(bytes@)->0[0]).contains(*tag),
        ensures
            read == Self::reads_without_view(M::deserialize(bytes@)->0[0], *tag),
            final(self).received_without_view() == old(self).received_without_view().push(
                (M::deserialize(bytes@)->0[0], *tag),
            ),
            final(self).received_malformed() == old(self).received_malformed(),
        no_unwind
    ;

    /// Each run of malformed bytes that `receive_malformed` has received, oldest first.
    spec fn received_malformed(&self) -> Seq<Seq<u8>>;

    /// Receives a run of bytes that arrived malformed, with the reason, which no view reads.
    fn receive_malformed(&mut self, bytes: &[u8], reason: M::MalformedError)
        requires
            M::deserialize(bytes@) is None,
        ensures
            final(self).received_malformed() == old(self).received_malformed().push(bytes@),
            final(self).received_without_view() == old(self).received_without_view(),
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

#[cfg_attr(verus_keep_ghost, verifier::broadcast_use_by_default_when_this_crate_is_imported)]
pub broadcast group group_indexer_default {
    Indexer::lemma_always_true,
}

} // verus!
