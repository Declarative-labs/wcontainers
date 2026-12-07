//! Checks what this implementation does where the interfaces leave a choice.
//!
//! It lends what a copy allows, holds every change that fits, answers no for a core with nothing left to drop, and plans an
//! invalidate from its counters: a core up to date, or one change behind inside the ranges, keeps its copies outside them;
//! a core further behind drops every copy, and so does a borrow that finds no shard.
mod support;

use support::*;
use wcontainers_address_space::{AddressRange, AddressSpace};
use wcontainers_logical_core::{AddressSpaceRanges, LogicalCore};
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_shard::{Access, DataPermission, MemoryPermissions, MemoryShard};

/// How many shards of one length fit side by side in an address space.
const SHARDS_IN_SPACE: u64 = u8::BITS as u64;

/// The length of the tests' shards.
const SHARD_LENGTH: u64 = SPACE_LENGTH / SHARDS_IN_SPACE;

/// Where the tests' first shard starts in its address space.
const FIRST: u64 = SHARD_LENGTH;

/// Where the tests' second shard starts in its address space, apart from the first.
const SECOND: u64 = SHARD_LENGTH * 3;

const READ_WRITE: MemoryPermissions = MemoryPermissions {
    data: DataPermission::ReadWrite,
    execute: false,
};

const READ_ONLY: MemoryPermissions = MemoryPermissions {
    data: DataPermission::Read,
    execute: false,
};

fn shard(permissions: MemoryPermissions) -> MemoryShard<LeakedBytes> {
    MemoryShard {
        backing: leaked(SHARD_LENGTH),
        permissions,
    }
}

fn all_of(space: &SoftwareAddressSpace<LeakedBytes>) -> [AddressRange; 1] {
    [AddressRange {
        address: u64::MIN,
        length: space.len(),
    }]
}

fn over(start: u64) -> [AddressRange; 1] {
    [AddressRange {
        address: start,
        length: SHARD_LENGTH,
    }]
}

/// Makes the last core of a machine, joined to an address space of two read-write shards with a copy of each.
fn joined(
    cores: u64,
) -> (
    SoftwareLogicalCore<LeakedBytes>,
    SoftwareAddressSpace<LeakedBytes>,
    SoftwareMemoryCapabilityTable<LeakedBytes>,
) {
    let (mut core, mut numbers) = last_core(cores);
    let mut space = space_on(&mut numbers, SPACE_LENGTH);
    assert!(space.create(FIRST, shard(READ_WRITE)).is_ok());
    assert!(space.create(SECOND, shard(READ_WRITE)).is_ok());
    let mut table = new_table();
    assert!(table.create(SPACE_LENGTH, space.make_capability()).is_ok());
    assert!(
        core.set_memory_capabilities(&table, &mut [&mut space])
            .is_empty()
    );
    for start in [FIRST, SECOND] {
        assert!(core.borrow_for_write(SPACE_LENGTH + start, 1).is_ok());
    }
    assert_eq!(core.copy_count(), 2);
    (core, space, table)
}

/// Invalidates the ranges of the address space on the core.
fn invalidate(
    core: &mut SoftwareLogicalCore<LeakedBytes>,
    space: &mut SoftwareAddressSpace<LeakedBytes>,
    ranges: &[AddressRange],
) {
    core.invalidate_translation_lookaside_buffer(&mut [AddressSpaceRanges {
        address_space: space,
        ranges,
    }]);
}

/// Checks that a borrow of the second shard after an invalidate hits a kept copy, or fills one when none was kept.
fn second_is_kept(core: &mut SoftwareLogicalCore<LeakedBytes>, kept: bool) {
    let (hits, fills) = (core.hits(), core.fills());
    assert!(
        core.borrow_for_read(SPACE_LENGTH + SECOND, 1, Access::Read)
            .is_ok()
    );
    assert_eq!(core.hits() - hits, u64::from(kept));
    assert_eq!(core.fills() - fills, u64::from(!kept));
}

#[test]
fn an_up_to_date_core_keeps_its_copies_outside_the_ranges() {
    for cores in [1, MANY_CORES] {
        let (mut core, mut space, _table) = joined(cores);
        invalidate(&mut core, &mut space, &over(FIRST));
        assert_eq!(
            core.copy_count(),
            1,
            "the copy outside the range was dropped"
        );
        second_is_kept(&mut core, true);
        assert!(
            !space
                .presumed_translation_lookaside_buffer_may_overlap(core.core_index(), &over(FIRST))
        );
    }
}

#[test]
fn answers_no_for_a_cleared_row_over_one_range_or_several() {
    for cores in [1, MANY_CORES] {
        let (mut core, mut space, _table) = joined(cores);
        assert!(space.set_permissions(&FIRST, READ_ONLY).is_ok());
        let both = [over(FIRST)[0], over(SECOND)[0]];
        assert!(space.presumed_translation_lookaside_buffer_may_overlap(core.core_index(), &both));
        invalidate(&mut core, &mut space, &both);
        for ranges in [&over(FIRST)[..], &over(SECOND)[..], &both[..]] {
            assert!(
                !space.presumed_translation_lookaside_buffer_may_overlap(core.core_index(), ranges),
                "a cleared row was said to may still hold a shard over {} ranges",
                ranges.len()
            );
        }
    }
}

#[test]
fn a_core_one_change_behind_keeps_its_copies_outside_ranges_that_cover_the_change() {
    for cores in [1, MANY_CORES] {
        let (mut core, mut space, _table) = joined(cores);
        assert!(space.set_permissions(&FIRST, READ_ONLY).is_ok());
        invalidate(&mut core, &mut space, &over(FIRST));
        assert_eq!(
            core.copy_count(),
            1,
            "the copy outside the range was dropped"
        );
        second_is_kept(&mut core, true);
        assert!(
            core.borrow_for_write(SPACE_LENGTH + FIRST, 1).is_err(),
            "the changed shard was lent for its old permissions"
        );
    }
}

#[test]
fn a_core_one_change_behind_drops_every_copy_for_ranges_that_miss_the_change() {
    for cores in [1, MANY_CORES] {
        let (mut core, mut space, _table) = joined(cores);
        assert!(space.set_permissions(&FIRST, READ_ONLY).is_ok());
        invalidate(&mut core, &mut space, &over(SECOND));
        assert_eq!(core.copy_count(), 0);
        second_is_kept(&mut core, false);
        assert!(core.borrow_for_write(SPACE_LENGTH + FIRST, 1).is_err());
        assert!(
            !space.presumed_translation_lookaside_buffer_may_overlap(
                core.core_index(),
                &all_of(&space)
            )
        );
    }
}

#[test]
fn a_core_two_changes_behind_drops_every_copy() {
    for cores in [1, MANY_CORES] {
        let (mut core, mut space, _table) = joined(cores);
        assert!(space.set_permissions(&FIRST, READ_ONLY).is_ok());
        assert!(space.set_permissions(&FIRST, READ_WRITE).is_ok());
        invalidate(&mut core, &mut space, &over(FIRST));
        assert_eq!(core.copy_count(), 0);
        second_is_kept(&mut core, false);
    }
}

#[test]
fn lends_a_joined_shard_for_reading_and_writing_again_and_again() {
    for cores in [1, MANY_CORES] {
        let (mut core, _space, _table) = joined(cores);
        for start in [FIRST, SECOND] {
            let address = SPACE_LENGTH + start;
            for length in [1, SHARD_LENGTH] {
                let (hits, fills) = (core.hits(), core.fills());
                assert!(core.borrow_for_write(address, length).is_ok());
                let written = (core.hits() - hits, core.fills() - fills);
                assert!(core.borrow_for_read(address, length, Access::Read).is_ok());
                assert_eq!(
                    (written, core.hits() - hits),
                    ((1, 0), 2),
                    "a borrow of {length} at {address:#x} inside a held copy did not hit it"
                );
            }
        }
        assert_eq!(core.copy_count(), 2);
    }
}

#[test]
fn drops_its_copies_of_an_address_space_where_a_borrow_finds_no_shard() {
    for (address, length) in [
        (SPACE_LENGTH + FIRST, SHARD_LENGTH + 1),
        (SPACE_LENGTH + SECOND - 1, 1),
    ] {
        let (mut core, _space, _table) = joined(MANY_CORES);
        let fills = core.fills();
        assert!(core.borrow_for_read(address, length, Access::Read).is_err());
        assert_eq!(
            core.fills() - fills,
            1,
            "a borrow no copy allows did not read the page table"
        );
        assert_eq!(
            core.copy_count(),
            0,
            "copies of the address space were kept after a borrow found no shard"
        );
        second_is_kept(&mut core, false);
    }
}

#[test]
fn lends_through_a_shard_a_change_made_read_only_until_the_core_invalidates_it() {
    let (mut core, mut space, _table) = joined(MANY_CORES);
    let address = SPACE_LENGTH + FIRST;
    assert!(space.set_permissions(&FIRST, READ_ONLY).is_ok());
    assert!(
        core.borrow_for_write(address, SHARD_LENGTH).is_ok(),
        "the copy the core holds still allows writing"
    );
    let ranges = all_of(&space);
    assert!(space.presumed_translation_lookaside_buffer_may_overlap(core.core_index(), &ranges));
    invalidate(&mut core, &mut space, &ranges);
    assert!(!space.presumed_translation_lookaside_buffer_may_overlap(core.core_index(), &ranges));
    assert!(core.borrow_for_write(address, 1).is_err());
    assert!(
        core.borrow_for_read(address, SHARD_LENGTH, Access::Read)
            .is_ok()
    );
}

#[test]
fn a_new_address_space_says_no_for_every_core() {
    for cores in [1, MANY_CORES] {
        let (_, mut numbers) = last_core(cores);
        let space = space_on(&mut numbers, SPACE_LENGTH);
        let ranges = all_of(&space);
        for core in u64::MIN..cores {
            assert!(!space.presumed_translation_lookaside_buffer_may_overlap(core, &ranges));
        }
    }
}

#[test]
fn a_core_that_never_joined_says_no_after_changes() {
    for cores in [1, MANY_CORES] {
        let (core, mut numbers) = last_core(cores);
        let mut space = space_on(&mut numbers, SPACE_LENGTH);
        assert!(space.create(FIRST, shard(READ_WRITE)).is_ok());
        assert!(space.set_permissions(&FIRST, READ_ONLY).is_ok());
        space.drop(&FIRST);
        let ranges = all_of(&space);
        for index in u64::MIN..cores {
            assert!(
                !space.presumed_translation_lookaside_buffer_may_overlap(index, &ranges),
                "core {index} never joined"
            );
        }
        assert_eq!(core.core_index(), cores - 1);
    }
}

#[test]
fn an_address_space_made_alone_says_no_for_every_core_after_changes() {
    for mut space in [
        SoftwareAddressSpace::<LeakedBytes>::new().expect("an empty address space"),
        SoftwareAddressSpace::<LeakedBytes>::new_covering(SPACE_LENGTH),
    ] {
        assert!(space.create(FIRST, shard(READ_WRITE)).is_ok());
        assert!(space.set_permissions(&FIRST, READ_ONLY).is_ok());
        space.drop(&FIRST);
        let ranges = all_of(&space);
        for index in [u64::MIN, MANY_CORES] {
            assert!(!space.presumed_translation_lookaside_buffer_may_overlap(index, &ranges));
        }
    }
}

#[test]
fn address_spaces_made_alone_have_one_capability_per_length() {
    let first = SoftwareAddressSpace::<LeakedBytes>::new_covering(SPACE_LENGTH);
    let second = SoftwareAddressSpace::<LeakedBytes>::new_covering(SPACE_LENGTH);
    assert!(first.make_capability() == second.make_capability());
    let shorter = SoftwareAddressSpace::<LeakedBytes>::new_covering(SHARD_LENGTH);
    assert!(!(first.make_capability() == shorter.make_capability()));
}

#[test]
fn an_address_space_made_by_new_covers_every_address() {
    let space = SoftwareAddressSpace::<LeakedBytes>::new().expect("an empty address space");
    assert_eq!(space.len(), u64::MAX);
    assert_eq!(
        SoftwareAddressSpace::<LeakedBytes>::new_covering(SPACE_LENGTH).len(),
        SPACE_LENGTH
    );
}

#[test]
fn keeps_what_it_joined_across_task_switches() {
    let (mut core, mut space, table) = joined(MANY_CORES);
    let empty = new_table();
    assert!(core.set_memory_capabilities(&empty, &mut []).is_empty());
    assert!(
        core.set_memory_capabilities(&table, &mut []).is_empty(),
        "the core kept its row while no task held the space"
    );
    assert!(
        core.borrow_for_read(SPACE_LENGTH + FIRST, 1, Access::Read)
            .is_ok()
    );
    assert!(
        core.set_memory_capabilities(&empty, &mut [&mut space])
            .is_empty()
    );
    assert_eq!(
        core.set_memory_capabilities(&table, &mut []),
        vec![SPACE_LENGTH],
        "the core left the space it was handed"
    );
}

#[test]
fn holds_every_change_that_fits() {
    let mut space = SoftwareAddressSpace::<LeakedBytes>::new_covering(SPACE_LENGTH);
    assert!(space.create(FIRST, shard(READ_WRITE)).is_ok());
    assert!(space.create(FIRST * 2, shard(READ_WRITE)).is_ok());
    assert!(space.duplicate_within(&FIRST, FIRST * 4).is_ok());
    for offset in [1, SHARD_LENGTH / 2] {
        let start = FIRST * 4;
        assert!(space.split(&start, offset).is_ok());
        assert_eq!(
            space
                .lookup(start + offset)
                .map(|(found, shard)| (found, shard.backing.len())),
            Some((start + offset, SHARD_LENGTH - offset))
        );
        space.drop(&(start + offset));
        assert!(
            space
                .create(
                    start + offset,
                    MemoryShard {
                        backing: leaked(SHARD_LENGTH - offset),
                        permissions: READ_WRITE
                    }
                )
                .is_ok()
        );
        space.drop(&start);
        space.drop(&(start + offset));
        assert!(space.duplicate_within(&FIRST, start).is_ok());
    }
    for data in [
        DataPermission::None,
        DataPermission::Read,
        DataPermission::ReadWrite,
    ] {
        for execute in [false, true] {
            let permissions = MemoryPermissions { data, execute };
            assert!(space.set_permissions(&FIRST, permissions).is_ok());
            let Some((_, held)) = space.lookup(FIRST) else {
                panic!("the shard is no longer held");
            };
            assert!(matches!(
                (held.permissions.data, data),
                (DataPermission::None, DataPermission::None)
                    | (DataPermission::Read, DataPermission::Read)
                    | (DataPermission::ReadWrite, DataPermission::ReadWrite)
            ));
            assert_eq!(held.permissions.execute, execute);
        }
    }
    let mut other = SoftwareAddressSpace::<LeakedBytes>::new_covering(SPACE_LENGTH);
    for (from, to) in [(FIRST * 2, FIRST), (FIRST * 4, SECOND)] {
        assert!(other.duplicate_from(&mut space, &from, to).is_ok());
        assert_eq!(
            other
                .lookup(to)
                .map(|(start, shard)| (start, shard.backing.len())),
            Some((to, SHARD_LENGTH))
        );
    }
    let mut table = new_table();
    let other_length = SPACE_LENGTH / SHARDS_IN_SPACE;
    let short = SoftwareAddressSpace::<LeakedBytes>::new_covering(other_length);
    assert!(table.create(SPACE_LENGTH, space.make_capability()).is_ok());
    assert!(
        table
            .create(SPACE_LENGTH * 2, other.make_capability())
            .is_ok()
    );
    assert!(
        table
            .create(SPACE_LENGTH * 3, short.make_capability())
            .is_ok()
    );
    assert!(
        table
            .duplicate_within(&SPACE_LENGTH, SPACE_LENGTH * 4)
            .is_ok()
    );
    assert!(
        table
            .duplicate_within(&(SPACE_LENGTH * 3), SPACE_LENGTH * 5)
            .is_ok()
    );
    assert_eq!(
        table.lookup(SPACE_LENGTH * 3 - 1).map(|(start, _)| start),
        Some(SPACE_LENGTH * 2)
    );
    assert_eq!(
        table.lookup(SPACE_LENGTH * 5 - 1).map(|(start, _)| start),
        Some(SPACE_LENGTH * 4)
    );
    assert_eq!(
        table
            .lookup(SPACE_LENGTH * 5 + other_length - 1)
            .map(|(start, _)| start),
        Some(SPACE_LENGTH * 5)
    );
    assert!(table.lookup(SPACE_LENGTH * 5 + other_length).is_none());
    let mut task = new_table();
    for (from, to) in [
        (SPACE_LENGTH * 2, u64::MIN),
        (SPACE_LENGTH * 3, SPACE_LENGTH),
    ] {
        assert!(task.duplicate_from(&mut table, &from, to).is_ok());
    }
    assert!(task.lookup(SPACE_LENGTH - 1).is_some_and(
        |(start, capability)| start == u64::MIN && *capability == other.make_capability()
    ));
    assert!(
        task.lookup(SPACE_LENGTH + other_length - 1)
            .is_some_and(|(start, capability)| start == SPACE_LENGTH
                && *capability == short.make_capability())
    );
}

#[test]
fn counts_each_address_space_it_joins_and_each_it_leaves() {
    for cores in [1, MANY_CORES] {
        let (mut core, mut numbers) = last_core(cores);
        let mut first = space_on(&mut numbers, SPACE_LENGTH);
        let mut second = space_on(&mut numbers, SPACE_LENGTH);
        let mut table = new_table();
        assert!(table.create(SPACE_LENGTH, first.make_capability()).is_ok());
        assert!(
            table
                .create(SPACE_LENGTH * 2, second.make_capability())
                .is_ok()
        );
        let empty = new_table();
        let counts = |core: &SoftwareLogicalCore<LeakedBytes>| (core.joins(), core.leaves());
        assert_eq!(counts(&core), (0, 0));
        for (memory, handed_both, expected) in [
            (&table, true, (2, 0)),
            (&table, true, (2, 0)),
            (&empty, false, (2, 1)),
            (&empty, true, (2, 2)),
            (&table, true, (4, 2)),
        ] {
            let missing = if handed_both {
                core.set_memory_capabilities(memory, &mut [&mut first, &mut second])
            } else {
                core.set_memory_capabilities(memory, &mut [&mut first])
            };
            assert!(missing.is_empty());
            assert_eq!(
                counts(&core),
                expected,
                "joins and leaves after handing {} address spaces",
                if handed_both { 2 } else { 1 }
            );
        }
    }
}
