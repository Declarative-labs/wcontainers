//! A view a core can cache: bare bytes it can copy without the view's share, which is all a translation lookaside buffer keeps.
//! Only this crate can take bare bytes out of a view or read them back out of a board, so no kernel keeps a writable copy.
use alloc::vec::Vec;
use vstd::prelude::*;
use vstd::resource::frac::FracGhost;
use wcontainers_memory_shard::MemoryShard;
use wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier;
use wcontainers_volatile_bytes::{
    MemoryViewTarget, SharedVolatileBytesMut, VolatileBytes, VolatileBytesMut,
};
use wcontainers_volatile_bytes_counted::BareBytes;
// VERUS: spec functions exist only when Verus checks the crate, so their import is left out of plain builds.
#[cfg(verus_keep_ghost)]
use wcontainers_volatile_bytes_counted::counts;
// VERUS: proof functions exist only when Verus checks the crate, so their import is left out of plain builds.
#[cfg(verus_keep_ghost)]
use wcontainers_volatile_bytes::views_bytes_of;

verus! {

/// A value only this crate can make, which taking bare bytes out of a view requires.
pub struct BareBytesKey {
    _made_inside: (),
}

impl BareBytesKey {
    pub(crate) fn new() -> Self {
        BareBytesKey { _made_inside: () }
    }
}

/// The trait that seals `CachedView`: no type outside this crate can be a cached view, so the key `bare` takes reaches only views of
/// this crate, and no view of a kernel's own can keep the bare bytes a core takes out of it.
pub(crate) mod sealed {
    use vstd::prelude::*;

    verus! {

    pub trait OnlyThisCrate {
    }

    }  // verus!


}

pub trait CachedView: SharedVolatileBytesMut + Send + Sync + sealed::OnlyThisCrate {
    type Bare: BareBytes;

    spec fn bare_view(&self) -> Self::Bare;

    fn bare(&self, key: BareBytesKey) -> (bare: Self::Bare)
        ensures
            bare == self.bare_view(),
    ;

    proof fn lemma_bare_views_the_same_bytes(&self)
        ensures
            views_bytes_of(self.bare_view(), *self, 0, self.spec_view_target().length as int),
    ;

    /// Makes a view of bare bytes that holds the share the token is of their allocation.
    fn from_bare(
        bare: Self::Bare,
        share: Tracked<FracGhost<MemoryAllocationIdentifier>>,
        key: BareBytesKey,
    ) -> (view: Self)
        requires
            counts(bare, share@),
        ensures
            view.spec_view_target() == (MemoryViewTarget {
                ownership: share@,
                ..bare.spec_view_target()
            }),
            view.write_log_sequence() == bare.write_log_sequence(),
    ;

    /// Takes the view apart into its bare bytes and the token of its share.
    fn into_bare(self, key: BareBytesKey) -> (taken: (
        Self::Bare,
        Tracked<FracGhost<MemoryAllocationIdentifier>>,
    ))
        ensures
            self.spec_view_target() == (MemoryViewTarget {
                ownership: taken.1@,
                ..taken.0.spec_view_target()
            }),
            counts(taken.0, taken.1@),
    ;
}

/// A memory shard with its bare bytes in place of its view.
pub open spec fn bare_of<V: CachedView>(shard: MemoryShard<V>) -> MemoryShard<V::Bare> {
    MemoryShard { backing: shard.backing.bare_view(), permissions: shard.permissions }
}

/// The bare bytes of a memory shard keep its place, its length and its permissions.
pub proof fn lemma_bare_keeps_bytes<V: CachedView>(shard: MemoryShard<V>)
    ensures
        bare_of(shard).backing.spec_view_target().length == shard.backing.spec_view_target().length,
        bare_of(shard).backing.spec_view_target().ownership@
            == shard.backing.spec_view_target().ownership@,
        bare_of(shard).backing.spec_view_target().start == shard.backing.spec_view_target().start,
        bare_of(shard).permissions == shard.permissions,
{
    shard.backing.lemma_bare_views_the_same_bytes();
}

/// Whether the bare list holds, at each position, the same start and the bare bytes of the shard of the other.
pub open spec fn bares_of<V: CachedView>(
    shards: Seq<(u64, MemoryShard<V>)>,
    bare: Seq<(u64, MemoryShard<V::Bare>)>,
) -> bool {
    &&& bare.len() == shards.len()
    &&& forall|index: int|
        0 <= index < shards.len() ==> (#[trigger] bare[index]).0 == shards[index].0 && bare[index].1
            == bare_of(shards[index].1)
}

/// Placed bare bytes that only this crate can read: what a board holds for cores to copy.
pub struct BareCopies<B> {
    copies: Vec<(u64, MemoryShard<B>)>,
}

impl<B> View for BareCopies<B> {
    type V = Seq<(u64, MemoryShard<B>)>;

    closed spec fn view(&self) -> Seq<(u64, MemoryShard<B>)> {
        self.copies@
    }
}

impl<B> BareCopies<B> {
    pub(crate) fn from_vec(copies: Vec<(u64, MemoryShard<B>)>) -> (made: Self)
        ensures
            made@ == copies@,
    {
        BareCopies { copies }
    }

    pub(crate) fn len(&self) -> (length: usize)
        ensures
            length == self@.len(),
    {
        self.copies.len()
    }

    pub(crate) fn get(&self, index: usize) -> (copy: &(u64, MemoryShard<B>))
        requires
            index < self@.len(),
        ensures
            *copy == self@[index as int],
    {
        &self.copies[index]
    }
}

/// Copies the bare bytes of each shard into a new list.
pub(crate) fn bare_shards<V: CachedView>(shards: &Vec<(u64, MemoryShard<V>)>) -> (bare: BareCopies<
    V::Bare,
>)
    ensures
        bares_of(shards@, bare@),
{
    let mut bare: Vec<(u64, MemoryShard<V::Bare>)> = Vec::new();
    let mut index = 0;
    while index < shards.len()
        invariant
            index <= shards@.len(),
            bare@.len() == index,
            forall|earlier: int|
                0 <= earlier < index ==> (#[trigger] bare@[earlier]).0 == shards@[earlier].0
                    && bare@[earlier].1 == bare_of(shards@[earlier].1),
        decreases shards@.len() - index,
    {
        let shard = &shards[index].1;
        bare.push(
            (
                shards[index].0,
                MemoryShard {
                    backing: shard.backing.bare(BareBytesKey::new()),
                    permissions: shard.permissions,
                },
            ),
        );
        index = index + 1;
    }
    BareCopies::from_vec(bare)
}

} // verus!
