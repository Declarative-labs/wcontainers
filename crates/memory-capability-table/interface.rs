#![no_std]

use thiserror::Error;
use vstd::prelude::*;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_memory_shard::{Access, MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

verus! {

/// The permission enforced view of a memory shard map that guest programs use (through an executor).
pub trait GuestMemoryAccess<MemoryView: VolatileBytes> {
    /// The shards reached, under their starting virtual addresses.
    spec fn shards(&self) -> Map<u64, MemoryShard<MemoryView>>;

    type ReadOnlyBytes<'memory>: VolatileBytes where Self: 'memory;

    type WritableBytes<'memory>: VolatileBytesMut where Self: 'memory;

    /// Lends the bytes from an address for reading, if one shard holds them all and allows the access.
    fn borrow_for_read(&self, address: u64, length: u64, access: Access) -> (borrowed: Result<
        Self::ReadOnlyBytes<'_>,
        BorrowForReadError,
    >)
        ensures
            match borrowed {
                Ok(bytes) => exists|start: u64|
                    {
                        let shard = self.shards().index(start);

                        &&& #[trigger] self.shards().contains_key(start)
                        &&& shard_allows_access(start, shard, address, length as nat, access)
                        &&& wcontainers_volatile_bytes::views_bytes_of(
                            bytes,
                            shard.backing,
                            address - start,
                            length as int,
                        )
                    },
                Err(_) => !shards_allow_access(self.shards(), address, length as nat, access),
            },
    ;

    /// Lends the bytes from an address for writing, if one shard holds them all and allows writing.
    fn borrow_for_write(&mut self, address: u64, length: u64) -> (borrowed: Result<
        Self::WritableBytes<'_>,
        BorrowForWriteError,
    >)
        ensures
            final(self).shards() == old(self).shards(),
            match borrowed {
                Ok(bytes) => exists|start: u64|
                    {
                        let shard = old(self).shards().index(start);

                        &&& #[trigger] old(self).shards().contains_key(start)
                        &&& shard_allows_access(start, shard, address, length as nat, Access::Write)
                        &&& wcontainers_volatile_bytes::views_bytes_of(
                            bytes,
                            shard.backing,
                            address - start,
                            length as int,
                        )
                    },
                Err(_) => !shards_allow_access(
                    old(self).shards(),
                    address,
                    length as nat,
                    Access::Write,
                ),
            },
    ;
}

/// The memory a task holds, as shards under their starting virtual addresses.
pub trait MemoryCapabilityTable<MemoryView: VolatileBytes>: CapabilityTable<
    u64,
    MemoryShard<MemoryView>,
    MemoryShard<MemoryView>,
    MemoryError,
    MemoryError,
    MemoryError,
    MemoryError,
> + GuestMemoryAccess<MemoryView> {
    proof fn lemma_shards_are_disjoint(&self)
        ensures
            shards_are_disjoint(self.state()),
    ;

    proof fn lemma_reached_shards_are_held(&self)
        ensures
            self.shards() == self.state(),
    ;

    /// Looks up the shard that contains an address, with the address the shard starts at.
    fn lookup(&self, address: u64) -> (found: Option<(u64, &MemoryShard<MemoryView>)>)
        ensures
            ({
                let shards = self.state();
                match found {
                    Some((start, shard)) => {
                        &&& shards.contains_key(start)
                        &&& *shard == shards.index(start)
                        &&& contains_address(start, *shard, address)
                    },
                    None => forall|start: u64| #[trigger]
                        shards.contains_key(start) ==> !contains_address(
                            start,
                            shards.index(start),
                            address,
                        ),
                }
            }),
    ;

    fn set_permissions(&mut self, address: &u64, permissions: MemoryPermissions) -> (set: Result<
        (),
        SetPermissionsError,
    >)
        ensures
            ({
                let before = old(self).state();
                let after = final(self).state();
                match set {
                    Ok(_) => {
                        let shard = before.index(*address);
                        let changed = after.index(*address);

                        &&& before.contains_key(*address)
                        &&& after.contains_key(*address)
                        &&& after.remove(*address) == before.remove(*address)
                        &&& changed.backing == shard.backing
                        &&& changed.permissions == permissions
                    },
                    Err(SetPermissionsError::NothingHeld) => !before.contains_key(*address) && after
                        == before,
                    Err(SetPermissionsError::Failed(_)) => before.contains_key(*address) && after
                        == before,
                }
            }),
    ;

    /// Splits a shard `offset` bytes in, into two views of its allocation with its permissions.
    fn split(&mut self, address: &u64, offset: u64) -> (split: Result<(), SplitError>)
        ensures
            ({
                let before = old(self).state();
                let after = final(self).state();
                match split {
                    Ok(_) => {
                        let shard = before.index(*address);
                        let second_address = (*address + offset) as u64;
                        let first = after.index(*address);
                        let second = after.index(second_address);

                        &&& before.contains_key(*address)
                        &&& 0 < offset < shard.backing.spec_view_target().length
                        &&& *address + offset <= u64::MAX
                        &&& after.contains_key(*address)
                        &&& after.contains_key(second_address)
                        &&& after.remove(*address).remove(second_address) == before.remove(*address)
                        &&& wcontainers_volatile_bytes::views_bytes_of(
                            first.backing,
                            shard.backing,
                            0,
                            offset as int,
                        )
                        &&& wcontainers_volatile_bytes::views_bytes_of(
                            second.backing,
                            shard.backing,
                            offset as int,
                            shard.backing.spec_view_target().length - offset,
                        )
                        &&& first.permissions == shard.permissions
                        &&& second.permissions == shard.permissions
                    },
                    Err(SplitError::NothingHeld) => !before.contains_key(*address) && after
                        == before,
                    Err(SplitError::OutsideShard) => before.contains_key(*address) && !(0 < offset
                        < before.index(*address).backing.spec_view_target().length) && after
                        == before,
                    Err(SplitError::Failed(_)) => before.contains_key(*address) && after == before,
                }
            }),
    ;
}

pub open spec fn shards_are_disjoint<MemoryView: VolatileBytes>(
    shards: Map<u64, MemoryShard<MemoryView>>,
) -> bool {
    forall|first: u64, second: u64|
        #![trigger shards.contains_key(first), shards.contains_key(second)]
        shards.contains_key(first) && shards.contains_key(second) && first != second ==> first
            + shards.index(first).backing.spec_view_target().length <= second || second
            + shards.index(second).backing.spec_view_target().length <= first
}

/// Whether a shard that starts at `start` contains an address.
pub open spec fn contains_address<MemoryView: VolatileBytes>(
    start: u64,
    shard: MemoryShard<MemoryView>,
    address: u64,
) -> bool {
    start <= address < start + shard.backing.spec_view_target().length
}

/// Whether a shard that starts at `start` holds the `length` bytes from an address and its permissions allow an access.
pub open spec fn shard_allows_access<MemoryView: VolatileBytes>(
    start: u64,
    shard: MemoryShard<MemoryView>,
    address: u64,
    length: nat,
    access: Access,
) -> bool {
    let MemoryPermissions { data, execute } = shard.permissions;

    &&& contains_address(start, shard, address)
    &&& address + length <= start + shard.backing.spec_view_target().length
    &&& match access {
        Access::Read => data is Read || data is ReadWrite,
        Access::Write => data is ReadWrite,
        Access::Execute => execute,
    }
}

/// Whether one shard holds the `length` bytes from an address and its permissions allow an access.
pub open spec fn shards_allow_access<MemoryView: VolatileBytes>(
    shards: Map<u64, MemoryShard<MemoryView>>,
    address: u64,
    length: nat,
    access: Access,
) -> bool {
    exists|start: u64| #[trigger]
        shards.contains_key(start) && shard_allows_access(
            start,
            shards.index(start),
            address,
            length,
            access,
        )
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum MemoryError {
    #[error("the shard would overlap a shard the task already holds")]
    Overlap,
    #[error("no memory is left")]
    OutOfMemory,
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum BorrowForReadError {
    #[error("no one shard holds all the bytes and allows the access")]
    NotAllowed,
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum BorrowForWriteError {
    #[error("no one shard holds all the bytes and allows writing")]
    NotWritable,
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum SetPermissionsError {
    #[error("no shard is held at the address")]
    NothingHeld,
    #[error(transparent)]
    Failed(MemoryError),
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum SplitError {
    #[error("no shard is held at the address")]
    NothingHeld,
    #[error("the offset does not lie inside the shard")]
    OutsideShard,
    #[error(transparent)]
    Failed(MemoryError),
}

} // verus!
