//! Dropped memory shards are kept under their address and the drop epoch of the change that dropped them, taken back only under
//! both, and a new allocation reads zero in every byte.
use wcontainers_address_space::*;
use wcontainers_memory_shard::{DataPermission, MemoryPermissions, MemoryShard};
mod support;

use support::*;

/// How many bytes each shard holds.
const SHARD_LENGTH: u64 = u8::BITS as u64;

/// How many shards the address space holds and drops in turn.
const SHARDS: u64 = u8::BITS as u64;

/// Places `SHARDS` shards side by side in a new address space of the core's machine.
fn space_with_shards(
    memory: &StaticMemoryOfMachine,
    core: &mut SoftwareLogicalCore<View>,
) -> SoftwareAddressSpace<View> {
    let readable = MemoryPermissions {
        data: DataPermission::Read,
        execute: false,
    };
    let mut space = space_on(memory, SHARD_LENGTH * SHARDS);
    for shard in u64::MIN..SHARDS {
        let backing = view_of(core, SHARD_LENGTH);
        assert!(
            space
                .create(
                    shard * SHARD_LENGTH,
                    MemoryShard {
                        backing,
                        permissions: readable
                    }
                )
                .is_ok()
        );
    }
    space
}

#[test]
fn each_drop_takes_a_new_epoch_and_a_shard_comes_back_only_under_its_address_and_epoch() {
    let (memory, mut core) = last_core(1);
    let mut space = space_with_shards(&memory, &mut core);
    let mut epochs = Vec::new();
    for shard in u64::MIN..SHARDS {
        let epoch = space.read_next_drop_epoch();
        assert!(!epochs.contains(&epoch), "a drop epoch is given once");
        epochs.push(epoch);
        space.drop(&(shard * SHARD_LENGTH));
    }
    assert!(
        !epochs.contains(&space.read_next_drop_epoch()),
        "the next drop epoch is none a held shard carries"
    );
    for (shard, epoch) in (u64::MIN..SHARDS).rev().zip(epochs.iter().copied().rev()) {
        let address = shard * SHARD_LENGTH;
        let elsewhere = DroppedMemoryShardIdentifier {
            address: address + 1,
            drop_epoch: epoch,
        };
        assert!(space.take_dropped_memory_shard(elsewhere).is_none());
        let other_epoch = DroppedMemoryShardIdentifier {
            address,
            drop_epoch: epoch + 1,
        };
        assert!(space.take_dropped_memory_shard(other_epoch).is_none());
        let named = DroppedMemoryShardIdentifier {
            address,
            drop_epoch: epoch,
        };
        let taken = space
            .take_dropped_memory_shard(named)
            .expect("the shard dropped under its address and epoch");
        assert_eq!(taken.backing.len(), SHARD_LENGTH);
        assert!(
            space.take_dropped_memory_shard(named).is_none(),
            "a shard is taken back once"
        );
        core.deallocate(taken.backing);
    }
}

#[test]
fn a_shard_taken_back_from_the_middle_leaves_the_others_under_their_epochs() {
    let (memory, mut core) = last_core(1);
    let mut space = space_with_shards(&memory, &mut core);
    let mut named = Vec::new();
    for shard in u64::MIN..SHARDS {
        let address = shard * SHARD_LENGTH;
        named.push(DroppedMemoryShardIdentifier {
            address,
            drop_epoch: space.read_next_drop_epoch(),
        });
        space.drop(&address);
    }
    let middle = named.remove(named.len() / 2);
    assert!(space.take_dropped_memory_shard(middle).is_some());
    for identifier in named {
        assert!(space.take_dropped_memory_shard(identifier).is_some());
    }
}

#[test]
fn every_byte_of_a_new_allocation_reads_zero() {
    let (_, mut core) = last_core(1);
    for length in [u64::MIN, 1, SHARD_LENGTH, SPACE_LENGTH] {
        let view = view_of(&mut core, length);
        for offset in u64::MIN..length {
            assert_eq!(view.read_array_at::<1>(offset), [0]);
        }
    }
}
