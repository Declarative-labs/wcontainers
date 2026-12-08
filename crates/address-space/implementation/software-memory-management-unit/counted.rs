//! The view whose ghost token holds its share of an allocation. It lives in
//! the crate of the core and address space that copy its bare bytes, so that nothing outside this crate can take them out of a view.
use vstd::prelude::*;
use vstd::resource::frac::FracGhost;
use wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier;
use wcontainers_volatile_bytes::{
    MemoryViewTarget, SharedVolatileBytesMut, VolatileBytes, VolatileBytesMut,
};
// VERUS: proof functions exist only when Verus checks the crate, so their import is left out of plain builds.
#[cfg(verus_keep_ghost)]
use wcontainers_volatile_bytes::{views_bytes_of, writes_to};
use wcontainers_volatile_bytes_counted::BareBytes;
// VERUS: spec functions exist only when Verus checks the crate, so their import is left out of plain builds.
use crate::view::{BareBytesKey, CachedView};
#[cfg(verus_keep_ghost)]
use wcontainers_volatile_bytes_counted::counts;

verus! {

/// A view: bare bytes and the library's ghost token of its part of the allocation, which is gone at run time.
pub struct Counted<B: BareBytes> {
    bytes: B,
    token: Tracked<
        FracGhost<wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier>,
    >,
}

impl<B: BareBytes> Counted<B> {
    #[verifier::type_invariant]
    spec fn is_counted(self) -> bool {
        counts(self.bytes, self.token@)
    }

    /// The bare bytes, which a core may copy.
    pub closed spec fn bare_view(self) -> B {
        self.bytes
    }

    fn bare(&self) -> (bare: B)
        ensures
            bare == self.bare_view(),
    {
        self.bytes
    }

    pub proof fn lemma_bare_views_the_same_bytes(&self)
        ensures
            views_bytes_of(self.bare_view(), *self, 0, self.spec_view_target().length as int),
    {
    }
}

impl<B: BareBytes> VolatileBytes for Counted<B> {
    closed spec fn spec_view_target(&self) -> MemoryViewTarget {
        // VERUS: a spec function on `&self` cannot use the type invariant, so bytes not counted keep the bare bytes' own target.
        if counts(self.bytes, self.token@) {
            MemoryViewTarget { ownership: self.token@, ..self.bytes.spec_view_target() }
        } else {
            self.bytes.spec_view_target()
        }
    }

    fn len(&self) -> (length: u64) {
        self.bytes.len()
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> (bytes: [u8; LENGTH]) {
        proof {
            use_type_invariant(self);
        }
        self.bytes.read_array_at(offset)
    }
}

impl<B: BareBytes> VolatileBytesMut for Counted<B> {
    closed spec fn write_log_sequence(&self) -> Seq<
        wcontainers_volatile_bytes::memory_allocation::MemoryWrite,
    > {
        self.bytes.write_log_sequence()
    }

    proof fn borrow_write_log(tracked &self) -> (tracked log:
        &wcontainers_volatile_bytes::memory_allocation::MemoryWriteLog) {
        self.bytes.borrow_write_log()
    }

    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) {
        proof {
            use_type_invariant(&*self);
        }
        let ghost before = self.bytes;
        let mut bare = self.bytes;
        bare.write_array_at(offset, bytes);
        self.bytes = bare;
        proof {
            assert(writes_to(before.spec_view_target(), offset, bytes@) =~= writes_to(
                old(self).spec_view_target(),
                offset,
                bytes@,
            ));
        }
    }

    fn copy_from(&mut self, offset: u64, source: &Self, source_offset: u64, length: usize) {
        proof {
            use_type_invariant(&*self);
            use_type_invariant(source);
        }
        let ghost before = self.bytes;
        let mut bare = self.bytes;
        bare.copy_from(offset, &source.bytes, source_offset, length);
        self.bytes = bare;
        proof {
            let moved = choose|moved: Seq<u8>|
                {
                    &&& moved.len() == length
                    &&& #[trigger] wcontainers_volatile_bytes::ever_holds(
                        source.bytes.spec_view_target(),
                        source_offset,
                        moved,
                    )
                    &&& wcontainers_volatile_bytes::ever_holds(
                        before.spec_view_target(),
                        offset,
                        moved,
                    )
                    &&& bare.write_log_sequence() == before.write_log_sequence() + writes_to(
                        before.spec_view_target(),
                        offset,
                        moved,
                    )
                };
            assert(wcontainers_volatile_bytes::ever_holds(
                source.spec_view_target(),
                source_offset,
                moved,
            ));
            assert(wcontainers_volatile_bytes::ever_holds(
                old(self).spec_view_target(),
                offset,
                moved,
            ));
            assert(writes_to(before.spec_view_target(), offset, moved) =~= writes_to(
                old(self).spec_view_target(),
                offset,
                moved,
            ));
        }
    }
}

impl<B: BareBytes> SharedVolatileBytesMut for Counted<B> {
    proof fn borrow_ownership(tracked &self) -> (tracked ownership: &FracGhost<
        wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier,
    >) {
        use_type_invariant(self);
        self.token.borrow()
    }

    proof fn lemma_shares_are_bounded(tracked &mut self, tracked other: &Self) {
        use_type_invariant(&*self);
        use_type_invariant(other);
        self.token.borrow_mut().bounded_with(other.token.borrow());
    }

    fn slice(&mut self, offset: u64, length: u64) -> (sliced: Self) {
        proof {
            use_type_invariant(&*self);
        }
        let bytes = self.bytes.slice_bare(offset, length);
        let tracked given = self.token.borrow_mut().split();
        Counted { bytes, token: Tracked(given) }
    }

    fn combine(&mut self, other: Self) {
        proof {
            use_type_invariant(&*self);
            use_type_invariant(&other);
        }
        let Counted { bytes: other_bytes, token: Tracked(other_token) } = other;
        let mut bytes = self.bytes;
        bytes.append_write_log(other_bytes);
        self.bytes = bytes;
        proof {
            self.token.borrow_mut().combine(other_token);
        }
    }

    fn split_off(&mut self, offset: u64) -> (rest: Self) {
        proof {
            use_type_invariant(&*self);
        }
        let mut bytes = self.bytes;
        let rest = bytes.split_off_bare(offset);
        self.bytes = bytes;
        let tracked given = self.token.borrow_mut().split();
        Counted { bytes: rest, token: Tracked(given) }
    }

    fn unsplit(&mut self, rest: Self) {
        proof {
            use_type_invariant(&*self);
            use_type_invariant(&rest);
        }
        let Counted { bytes: rest_bytes, token: Tracked(rest_token) } = rest;
        let mut bytes = self.bytes;
        bytes.unsplit_bare(rest_bytes);
        self.bytes = bytes;
        proof {
            self.token.borrow_mut().combine(rest_token);
        }
    }
}

impl<B: BareBytes> crate::view::sealed::OnlyThisCrate for Counted<B> {

}

impl<B: BareBytes> CachedView for Counted<B> {
    type Bare = B;

    open spec fn bare_view(&self) -> B {
        Counted::<B>::bare_view(*self)
    }

    fn bare(&self, key: BareBytesKey) -> (bare: B) {
        Counted::<B>::bare(self)
    }

    proof fn lemma_bare_views_the_same_bytes(&self) {
        Counted::<B>::lemma_bare_views_the_same_bytes(self);
    }

    fn from_bare(
        bare: B,
        share: Tracked<FracGhost<MemoryAllocationIdentifier>>,
        key: BareBytesKey,
    ) -> (view: Self) {
        Counted { bytes: bare, token: share }
    }

    fn into_bare(self, key: BareBytesKey) -> (taken: (
        B,
        Tracked<FracGhost<MemoryAllocationIdentifier>>,
    )) {
        proof {
            use_type_invariant(&self);
        }
        let Counted { bytes, token } = self;
        (bytes, token)
    }
}

} // verus!
