//! The share tokens a view holds of its allocation, the bare bytes below views, which hold no share, and each logical core's own
//! way to the host's memory, which carries that core's allocation log.
//! The honest view lives in the crate of the core and address space, which alone may take bare bytes out of a view.
#![no_std]
#![allow(unused_imports, unused_variables, dead_code)]

use vstd::prelude::*;
use vstd::resource::frac::FracGhost;
use vstd::resource::Loc;
use wcontainers_machine_owned::MachineIdentifier;
use wcontainers_memory::allocation_log::{MemoryAllocationChange, MemoryAllocationLog};
use wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier;
use wcontainers_volatile_bytes::{
    MemoryViewTarget, SharedVolatileBytesMut, VolatileBytes, VolatileBytesMut,
};
// VERUS: proof functions exist only when Verus checks the crate, so their import is left out of plain builds.
#[cfg(verus_keep_ghost)]
use wcontainers_volatile_bytes::memory_allocation::{MemoryWrite, MemoryWriteLog};
#[cfg(verus_keep_ghost)]
use wcontainers_volatile_bytes::{ever_holds, views_bytes_of, writes_to};

verus! {

/// Bytes that may be copied freely, so they hold no share: what a core copies into its translation lookaside buffer.
pub trait BareBytes: VolatileBytesMut + Copy + Send + Sync + 'static {
    /// One logical core's own way to the memory these bytes are made of.
    type CoreMemory: HostCoreMemory<Self> + Send;

    /// Returns bytes of `length` of these bytes from `offset`, with an empty write log.
    fn slice_bare(&self, offset: u64, length: u64) -> (sliced: Self)
        requires
            offset + length <= self.spec_view_target().length,
        ensures
            views_bytes_of(sliced, *self, offset as int, length as int),
            sliced.write_log_sequence() == Seq::<MemoryWrite>::empty(),
    ;

    /// Appends the write log of the other bare bytes to this one's, and changes nothing else.
    fn append_write_log(&mut self, other: Self)
        ensures
            final(self).spec_view_target() == old(self).spec_view_target(),
            final(self).write_log_sequence() == old(self).write_log_sequence()
                + other.write_log_sequence(),
    ;

    /// Cuts these bytes at `offset`, keeping the bytes before it and returning the rest with an empty write log.
    fn split_off_bare(&mut self, offset: u64) -> (rest: Self)
        requires
            offset <= old(self).spec_view_target().length,
        ensures
            views_bytes_of(*final(self), *old(self), 0, offset as int),
            final(self).spec_view_target().ownership == old(self).spec_view_target().ownership,
            views_bytes_of(
                rest,
                *old(self),
                offset as int,
                old(self).spec_view_target().length - offset,
            ),
            final(self).write_log_sequence() == old(self).write_log_sequence(),
            rest.write_log_sequence() == Seq::<MemoryWrite>::empty(),
    ;

    /// Takes back the bytes right after these, appending their write log.
    fn unsplit_bare(&mut self, rest: Self)
        requires
            rest.spec_view_target().ownership@ == old(self).spec_view_target().ownership@,
            rest.spec_view_target().start == old(self).spec_view_target().start + old(
                self,
            ).spec_view_target().length,
            old(self).spec_view_target().length + rest.spec_view_target().length <= u64::MAX,
        ensures
            views_bytes_of(
                *final(self),
                *old(self),
                0,
                old(self).spec_view_target().length + rest.spec_view_target().length,
            ),
            final(self).spec_view_target().ownership == old(self).spec_view_target().ownership,
            final(self).write_log_sequence() == old(self).write_log_sequence()
                + rest.write_log_sequence(),
    ;
}

/// One logical core's own way to the host's memory, which carries that core's allocation log.
pub trait HostCoreMemory<B: VolatileBytesMut> {
    spec fn allocation_log_sequence(&self) -> Seq<MemoryAllocationChange>;

    proof fn borrow_allocation_log(tracked &self) -> (tracked log: &MemoryAllocationLog)
        ensures
            wcontainers_memory::allocation_log::allocation_log_as_sequence(*log)
                == self.allocation_log_sequence(),
    ;

    /// Makes bytes of the allocation the token names, from its start, every byte zero, and logs that allocation.
    fn make(
        &mut self,
        length: u64,
        allocation: Ghost<FracGhost<MemoryAllocationIdentifier>>,
    ) -> (made: Option<B>)
        ensures
            made matches Some(bytes) ==> {
                &&& bytes.spec_view_target().ownership == allocation@
                &&& bytes.spec_view_target().start == 0
                &&& bytes.spec_view_target().length == length
                &&& forall|offset: u64|
                    offset < length ==> #[trigger] ever_holds(
                        bytes.spec_view_target(),
                        offset,
                        Seq::empty().push(0u8),
                    )
                &&& final(self).allocation_log_sequence() == old(
                    self,
                ).allocation_log_sequence().push(MemoryAllocationChange::Allocated(allocation@@))
            },
            made is None ==> final(self).allocation_log_sequence() == old(
                self,
            ).allocation_log_sequence(),
    ;

    /// Ends the allocation whose whole token it is handed with all its bytes, and logs that.
    fn end(&mut self, bytes: B, allocation: Tracked<FracGhost<MemoryAllocationIdentifier>>)
        requires
            allocation@.frac() == 1real,
            allocation@@.location == allocation@.id(),
            bytes.spec_view_target().ownership@ == allocation@@,
            bytes.spec_view_target().start == 0,
            bytes.spec_view_target().length == allocation@@.length,
        ensures
            final(self).allocation_log_sequence() == old(self).allocation_log_sequence().push(
                MemoryAllocationChange::Deallocated(allocation@@),
            ),
    ;
}

/// Whether the token is of the bytes' allocation, and its identifier names the token's own identity.
pub open spec fn counts<B: VolatileBytes>(
    bytes: B,
    token: FracGhost<MemoryAllocationIdentifier>,
) -> bool {
    &&& bytes.spec_view_target().ownership@ == token@
    &&& (token@.location == token.id())
}

/// Makes the token of a new allocation of `length` bytes of the machine's memory: all of it, whose identifier names its own
/// identity.
pub proof fn fresh_token(machine: MachineIdentifier, length: u64) -> (tracked token: FracGhost<
    MemoryAllocationIdentifier,
>)
    ensures
        token.frac() == 1real,
        token@.machine == machine,
        token@.length == length,
        token@.location == token.id(),
{
    let tracked mut token = FracGhost::new(
        MemoryAllocationIdentifier { location: arbitrary(), machine, length },
    );
    token.update(MemoryAllocationIdentifier { location: token.id(), machine, length });
    token
}

/// Writes through bare bytes, as a view over them does; the view's target keeps the bare bytes' allocation and start.
pub fn write_bare<B: BareBytes, const LENGTH: usize>(
    bare: &mut B,
    offset: u64,
    bytes: [u8; LENGTH],
    Ghost(target): Ghost<MemoryViewTarget>,
)
    requires
        offset + LENGTH <= old(bare).spec_view_target().length,
        target.ownership@ == old(bare).spec_view_target().ownership@,
        target.start == old(bare).spec_view_target().start,
    ensures
        final(bare).spec_view_target() == old(bare).spec_view_target(),
        ever_holds(target, offset, bytes@),
        final(bare).write_log_sequence() == old(bare).write_log_sequence() + writes_to(
            target,
            offset,
            bytes@,
        ),
{
    bare.write_array_at(offset, bytes);
    proof {
        assert(writes_to(target, offset, bytes@) =~= writes_to(
            old(bare).spec_view_target(),
            offset,
            bytes@,
        ));
    }
}

/// Copies between bare bytes, as a view over them does; each view's target keeps its bare bytes' allocation and start.
pub fn copy_bare<B: BareBytes>(
    bare: &mut B,
    offset: u64,
    source: &B,
    source_offset: u64,
    length: usize,
    Ghost(target): Ghost<MemoryViewTarget>,
    Ghost(source_target): Ghost<MemoryViewTarget>,
)
    requires
        offset + length <= old(bare).spec_view_target().length,
        source_offset + length <= source.spec_view_target().length,
        target.ownership@ == old(bare).spec_view_target().ownership@,
        target.start == old(bare).spec_view_target().start,
        source_target.ownership@ == source.spec_view_target().ownership@,
        source_target.start == source.spec_view_target().start,
    ensures
        final(bare).spec_view_target() == old(bare).spec_view_target(),
        exists|bytes: Seq<u8>|
            {
                &&& bytes.len() == length
                &&& #[trigger] ever_holds(source_target, source_offset, bytes)
                &&& ever_holds(target, offset, bytes)
                &&& final(bare).write_log_sequence() == old(bare).write_log_sequence() + writes_to(
                    target,
                    offset,
                    bytes,
                )
            },
{
    bare.copy_from(offset, source, source_offset, length);
    proof {
        let moved = choose|moved: Seq<u8>|
            {
                &&& moved.len() == length
                &&& #[trigger] ever_holds(source.spec_view_target(), source_offset, moved)
                &&& ever_holds(old(bare).spec_view_target(), offset, moved)
                &&& bare.write_log_sequence() == old(bare).write_log_sequence() + writes_to(
                    old(bare).spec_view_target(),
                    offset,
                    moved,
                )
            };
        assert(writes_to(target, offset, moved) =~= writes_to(
            old(bare).spec_view_target(),
            offset,
            moved,
        ));
        assert(ever_holds(source_target, source_offset, moved));
        assert(ever_holds(target, offset, moved));
    }
}

} // verus!
