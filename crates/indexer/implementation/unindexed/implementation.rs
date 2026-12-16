#![no_std]

use vstd::prelude::*;
use wcontainers_indexer::{Indexer, Tags};
use wcontainers_message::Message;

verus! {

/// The indexer that gives every message one tag.
pub struct Unindexed<M> {
    received: Ghost<Seq<(M, ())>>,
}

/// The one tag that every message has.
pub struct OnlyTag;

impl Tags<()> for OnlyTag {
    open spec fn order(&self) -> Seq<()> {
        seq![()]
    }

    fn as_slice(&self) -> &[()] {
        (&[()]).as_slice()
    }
}

impl<M: Message> Indexer<M> for Unindexed<M> {
    type Tag = ();

    type Tags = OnlyTag;

    type Config = ();

    fn new(_config: ()) -> Self {
        Unindexed { received: Ghost(Seq::empty()) }
    }

    open spec fn tags(message: M) -> Set<()> {
        set![()]
    }

    proof fn lemma_always_true(message: M) {
        assert(Self::tags(message).contains(()));
    }

    fn compute_tags(_bytes: &[u8]) -> OnlyTag {
        proof {
            assert(seq![()].to_set() =~= set![()]) by {
                assert(seq![()][0] == ());
            }
        }
        OnlyTag
    }

    open spec fn reads_without_view(message: M, tag: ()) -> bool {
        false
    }

    closed spec fn received_without_view(&self) -> Seq<(M, ())> {
        self.received@
    }

    fn receive_without_view(&mut self, _bytes: &[u8], _tag: &()) -> bool {
        self.received = Ghost(self.received@.push((M::deserialize(_bytes@)->0[0], ())));
        false
    }
}

} // verus!
