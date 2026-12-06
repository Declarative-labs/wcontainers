//! The cost of the batched invalidate, as the core's drops and row updates.
//!
//! It counts them for a batch of one, a batch of three and an empty batch, and asks each address space about the core after.
use wcontainers_address_space::*;
use wcontainers_address_space_software_memory_management_unit::machine::{
    SoftwareAddressSpace, SoftwareLogicalCore,
};
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_capability_table::*;
use wcontainers_logical_core::*;
use wcontainers_memory_shard::{DataPermission, MemoryPermissions, MemoryShard};
mod support;

use support::{LeakedBytes, leaked};

/// How many addresses each address space covers, and how many bytes its one shard holds.
const VIEW_SIZE: u64 = support::SPACE_LENGTH / u8::BITS as u64;

/// Where each address space starts in the task.
const STARTS: [u64; 3] = [VIEW_SIZE, VIEW_SIZE * 2, VIEW_SIZE * 3];

/// Makes three address spaces of one shard each, a task that holds all three, and core 0 holding a copy of each shard.
fn setup() -> (
    SoftwareLogicalCore<LeakedBytes>,
    Vec<SoftwareAddressSpace<LeakedBytes>>,
) {
    let writable = MemoryPermissions {
        data: DataPermission::ReadWrite,
        execute: false,
    };
    let mut spaces = Vec::new();
    let mut table = SoftwareMemoryCapabilityTable::<LeakedBytes>::new()
        .ok()
        .expect("table");
    let (cores, mut numbers) = SoftwareLogicalCore::<LeakedBytes>::new_machine(
        &support::kinds_of(STARTS.len() as u64),
        &table,
    );
    for start_in_task in STARTS.iter() {
        let mut space = SoftwareAddressSpace::<LeakedBytes>::new_on(&mut numbers, VIEW_SIZE)
            .expect("a number is left");
        let backing = leaked(VIEW_SIZE);
        assert!(
            space
                .create(
                    0,
                    MemoryShard {
                        backing,
                        permissions: writable
                    }
                )
                .is_ok(),
            "shard"
        );
        assert!(
            table
                .create(*start_in_task, space.make_capability())
                .is_ok(),
            "capability"
        );
        spaces.push(space);
    }
    let mut core = cores.into_iter().next().expect("core 0");
    let mut handed: Vec<&mut SoftwareAddressSpace<LeakedBytes>> = spaces.iter_mut().collect();
    let missing = core.set_memory_capabilities(&table, &mut handed);
    assert!(missing.is_empty(), "joined every address space in one load");
    for start_in_task in STARTS {
        assert!(core.borrow_for_write(start_in_task + 8, 1).is_ok(), "fill");
    }
    assert_eq!(core.copy_count(), 3, "one copy of each address space");
    (core, spaces)
}

fn whole() -> Vec<AddressRange> {
    vec![AddressRange {
        address: 0,
        length: VIEW_SIZE,
    }]
}

#[test]
fn batch_cost() {
    let ranges = whole();
    // A batch of one.
    let (mut core, mut spaces) = setup();
    let (drops, updates) = (core.drops(), core.row_updates());
    core.invalidate_translation_lookaside_buffer(&mut [AddressSpaceRanges {
        address_space: &mut spaces[0],
        ranges: ranges.as_slice(),
    }]);
    let one = (
        core.drops() - drops,
        core.row_updates() - updates,
        core.copy_count(),
    );

    // A batch of three.
    let (mut core, mut spaces) = setup();
    let (drops, updates) = (core.drops(), core.row_updates());
    {
        let [first, second, third] = &mut spaces[..] else {
            panic!("three")
        };
        core.invalidate_translation_lookaside_buffer(&mut [
            AddressSpaceRanges {
                address_space: first,
                ranges: ranges.as_slice(),
            },
            AddressSpaceRanges {
                address_space: second,
                ranges: ranges.as_slice(),
            },
            AddressSpaceRanges {
                address_space: third,
                ranges: ranges.as_slice(),
            },
        ]);
    }
    let three = (
        core.drops() - drops,
        core.row_updates() - updates,
        core.copy_count(),
    );
    let answers: Vec<bool> = spaces
        .iter()
        .map(|space| {
            space.presumed_translation_lookaside_buffer_may_overlap(
                core.core_index(),
                ranges.as_slice(),
            )
        })
        .collect();

    // An empty batch.
    let (mut core, _spaces) = setup();
    let (drops, updates) = (core.drops(), core.row_updates());
    core.invalidate_translation_lookaside_buffer(&mut []);
    let none = (
        core.drops() - drops,
        core.row_updates() - updates,
        core.copy_count(),
    );

    println!("(drops, row updates, copies left)");
    println!("batch of one: {one:?}");
    println!("batch of three: {three:?}");
    println!("empty batch: {none:?}");
    println!("may overlap after the batch of three, per address space: {answers:?}");

    assert_eq!(
        one,
        (1, 1, 0),
        "a batch of one drops and updates once, and drops every copy over the range's addresses, of any address space"
    );
    assert_eq!(
        answers,
        vec![false, false, false],
        "each address space says no for the core"
    );
    assert_eq!(none, (0, 0, 3), "an empty batch does nothing");
    assert_eq!(three, (3, 3, 0), "one drop per address space");
}
