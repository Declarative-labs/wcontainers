//! Evidence only: the view whose ghost token holds its share of an allocation, and the allocators that make and end it. It lives in
//! the crate of the core and address space that copy its bare bytes, so that nothing outside this crate can take them out of a view.
use crate::memory::SoftwareMemory;
use vstd::prelude::*;
use vstd::resource::frac::FracGhost;
use wcontainers_memory::Memory as _;
use wcontainers_volatile_bytes::{
    MemoryViewTarget, SharedVolatileBytesMut, VolatileBytes, VolatileBytesMut,
};
// VERUS: proof functions exist only when Verus checks the crate, so their import is left out of plain builds.
#[cfg(verus_keep_ghost)]
use wcontainers_volatile_bytes::{views_bytes_of, writes_to};
use wcontainers_volatile_bytes_counted::{BareBytes, BareMemory};
// VERUS: spec functions exist only when Verus checks the crate, so their import is left out of plain builds.
use crate::view::{BareBytesKey, CachedView};
use vstd::rwlock::{RwLock, RwLockPredicate};
use wcontainers_machine_owned::{MachineIdentifier, MachineOwned};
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

    fn narrow(&mut self, offset: u64, length: u64) -> (narrowed: Self) {
        proof {
            use_type_invariant(&*self);
        }
        let bytes = self.bytes.narrow_bare(offset, length);
        let tracked mut given;
        proof {
            given = self.token.borrow_mut().split();
            // A narrow that gives the narrowed view a token of a new allocation, with an identifier of its own.
        }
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
        // A combine that keeps only half of the other view's share.
        proof {
            let tracked mut other_token = other_token;
            // A combine that trusts equal identifiers: a view of another allocation with an equal identifier, whose token
            // the library cannot join, is taken in by dropping its token.

            self.token.borrow_mut().combine(other_token);
        }
    }
}

/// What the lock around an allocator's bare memory keeps: nothing beyond the memory itself.
pub struct AnyMemory;

impl<M> RwLockPredicate<M> for AnyMemory {
    open spec fn inv(self, memory: M) -> bool {
        true
    }
}

/// A machine's allocator over bare memory, shared by every core: each allocation gets a fresh token of all of its share.
pub struct CountingAllocator<B: BareBytes, M: BareMemory<B> + Send + Sync> {
    memory: RwLock<M, AnyMemory>,
    // VERUS: a field that only proofs read is erased from plain builds, so its never-read warning is allowed.
    #[allow(dead_code)]
    machine: Ghost<MachineIdentifier>,
    marker: core::marker::PhantomData<B>,
}

impl<B: BareBytes, M: BareMemory<B> + Send + Sync> CountingAllocator<B, M> {
    /// Private to this crate, so no code outside it stands between an allocator and its memory; the machine is the one whose
    /// memory this is, which only this crate's memory of a machine names (`SoftwareMemory::new`).
    pub(crate) fn new(memory: M, Ghost(machine): Ghost<MachineIdentifier>) -> (made: Self)
        ensures
            made.machine() == machine,
    {
        CountingAllocator {
            memory: RwLock::new(memory, Ghost(AnyMemory)),
            machine: Ghost(machine),
            marker: core::marker::PhantomData,
        }
    }

    /// Runs a read of the memory below the allocator, for this crate's platform code.
    pub(crate) fn with_memory<R>(&self, read: impl FnOnce(&M) -> R) -> R
        requires
            forall|memory: &M| #[trigger] read.requires((memory,)),
    {
        let handle = self.memory.acquire_read();
        let result = read(handle.borrow());
        handle.release_read();
        result
    }
}

impl<B: BareBytes, M: BareMemory<B> + Send + Sync> MachineOwned for CountingAllocator<B, M> {
    closed spec fn machine(&self) -> MachineIdentifier {
        self.machine@
    }
}

impl<
    B: BareBytes + Send + Sync,
    M: BareMemory<B> + Send + Sync,
> wcontainers_memory::Memory for CountingAllocator<B, M> {
    type View = Counted<B>;

    type AllocateError = ();

    fn allocate(&self, length: u64) -> (allocated: Result<Counted<B>, ()>) {
        // An allocator that names its allocations as another machine's.
        // VERUS: a #[cfg] on a `let ghost` is not honored, so the choice is made with cfg!() in one statement.
        let ghost machine = self.machine@;
        let tracked mut given = wcontainers_volatile_bytes_counted::fresh_token(machine);
        let (mut memory, handle) = self.memory.acquire_write();
        let made = memory.make(length, Ghost(given));
        handle.release_write(memory);
        match made {
            None => Err(()),
            Some(bytes) => Ok(Counted { bytes, token: Tracked(given) }),
        }
    }

    fn deallocate(&self, view: Counted<B>) {
        let Counted { bytes, token: Tracked(token) } = view;
    }
}

impl<B: BareBytes + Send + Sync> crate::view::sealed::OnlyThisCrate for Counted<B> {

}

impl<B: BareBytes + Send + Sync> CachedView for Counted<B> {
    type Bare = B;

    type Allocator = CountingAllocator<B, B::Memory>;

    open spec fn bare_view(&self) -> B {
        Counted::<B>::bare_view(*self)
    }

    fn bare(&self, key: BareBytesKey) -> (bare: B) {
        Counted::<B>::bare(self)
    }

    proof fn lemma_bare_views_the_same_bytes(&self) {
        Counted::<B>::lemma_bare_views_the_same_bytes(self);
    }
}

/// Narrows a view of all of an allocation and combines the two again: the share is whole again.
pub fn narrow_and_combine<B: BareBytes + Send + Sync, M: BareMemory<B> + Send + Sync>(
    allocator: &CountingAllocator<B, M>,
    length: u64,
)
    requires
        length >= 2,
{
    if let Ok(mut view) = allocator.allocate(length) {
        let half = view.narrow(0, length / 2);
        view.combine(half);
        assert(view.spec_view_target().ownership.frac() == 1real);
        allocator.deallocate(view);
    }
}

} // verus!
