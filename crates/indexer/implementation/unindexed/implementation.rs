#![no_std]

use vstd::prelude::*;
use wcontainers_byte_source::ByteSource;
use wcontainers_indexer::{Indexer, Tags};
use wcontainers_message::Message;

verus! {

/// The indexer that gives every message one tag.
pub struct Unindexed<M> {
    received: Ghost<Seq<(M, ())>>,
    malformed: Ghost<Seq<Seq<u8>>>,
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
        Unindexed { received: Ghost(Seq::empty()), malformed: Ghost(Seq::empty()) }
    }

    open spec fn config(&self) -> () {
        ()
    }

    open spec fn tags(config: (), message: M) -> Set<()> {
        set![()]
    }

    proof fn lemma_always_true(config: (), message: M) {
        assert(Self::tags(config, message).contains(()));
    }

    fn compute_tags<Source: ByteSource>(&self, _source: Source, _length: usize) -> OnlyTag {
        proof {
            let bytes = choose|bytes: Seq<u8>|
                wcontainers_byte_source::are_expected(_source.will_produce(), bytes);
            assert(wcontainers_byte_source::are_expected(_source.will_produce(), bytes));
            assert(seq![()].to_set() =~= set![()]) by {
                assert(seq![()][0] == ());
            }
            assert(Self::tags((), M::deserialize(bytes)->0[0]) == set![()]);
        }
        OnlyTag
    }

    open spec fn reads_without_view(message: M, tag: ()) -> bool {
        false
    }

    closed spec fn received_without_view(&self) -> Seq<(M, ())> {
        self.received@
    }

    fn receive_without_view<Source: ByteSource>(
        &mut self,
        _source: Source,
        _length: usize,
        _tag: &(),
    ) -> bool {
        let ghost bytes = choose|bytes: Seq<u8>|
            wcontainers_byte_source::are_expected(_source.will_produce(), bytes);
        self.received = Ghost(self.received@.push((M::deserialize(bytes)->0[0], ())));
        false
    }

    closed spec fn received_malformed(&self) -> Seq<Seq<u8>> {
        self.malformed@
    }

    fn receive_malformed<Source: ByteSource>(
        &mut self,
        _source: Source,
        _length: usize,
        _reason: M::MalformedError,
    ) {
        let ghost bytes = choose|bytes: Seq<u8>| #[trigger]
            wcontainers_byte_source::are_expected(_source.will_produce(), bytes) && M::deserialize(
                bytes,
            ) is None;
        self.malformed = Ghost(self.malformed@.push(bytes));
    }
}

} // verus!
