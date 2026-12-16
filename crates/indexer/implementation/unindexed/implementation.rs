#![no_std]

use vstd::prelude::*;
use wcontainers_indexer::{Indexer, Tags};
use wcontainers_message::Message;

verus! {

/// The indexer that gives every message one tag.
pub struct Unindexed;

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

impl<M: Message> Indexer<M> for Unindexed {
    type Tag = ();

    type Tags = OnlyTag;

    open spec fn tags(message: M) -> Set<()> {
        set![()]
    }

    fn compute_tags(_bytes: &[u8]) -> OnlyTag {
        proof {
            assert(seq![()].to_set() =~= set![()]) by {
                assert(seq![()][0] == ());
            }
        }
        OnlyTag
    }
}

} // verus!
