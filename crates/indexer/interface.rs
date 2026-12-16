#![no_std]

use vstd::prelude::*;
use wcontainers_message::Message;

verus! {

/// The decision maker for attaching tags to messages.
pub trait Indexer<M: Message> {
    type Tag;

    type Tags: Tags<Self::Tag>;

    spec fn tags(message: M) -> Set<Self::Tag>;

    fn compute_tags(bytes: &[u8]) -> (computed: Self::Tags)
        requires
            M::deserialize(bytes@) matches Some(messages) && messages.len() == 1,
        ensures
            computed.order().to_set() == Self::tags(M::deserialize(bytes@)->0[0]),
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

} // verus!
