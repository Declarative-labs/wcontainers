//! The cost of the batched invalidate: counts the core's drops and row updates for
//! today's one-address-space body, a batch of one and a batch of three, and asks each address space about the core after.
#![allow(unused_imports)]
use std::sync::atomic::{AtomicU8, Ordering};

use wcontainers_address_space::*;
use wcontainers_address_space_software_memory_management_unit::machine::{
    SoftwareAddressSpace, SoftwareLogicalCore,
};
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_capability_table::*;
use wcontainers_logical_core::*;
use wcontainers_memory_capability_table::*;
use wcontainers_memory_shard::{DataPermission, MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::{SharedVolatileBytes, VolatileBytes, VolatileBytesMut};

const VIEW_SIZE: usize = 0x1000;

static MEMORY: [AtomicU8; 3 * VIEW_SIZE] = [const { AtomicU8::new(0) }; 3 * VIEW_SIZE];

/// A view of a range of one static array of atomic bytes.
#[derive(Clone, Copy)]
struct StaticBytes {
    start: usize,
    length: usize,
}

impl VolatileBytes for StaticBytes {
    fn len(&self) -> u64 {
        self.length as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        let offset = usize::try_from(offset).ok()?;
        if offset.checked_add(LENGTH)? > self.length {
            return None;
        }
        Some(std::array::from_fn(|index| {
            MEMORY[self.start + offset + index].load(Ordering::SeqCst)
        }))
    }
}

impl VolatileBytesMut for StaticBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> bool {
        let Ok(offset) = usize::try_from(offset) else {
            return false;
        };
        if offset
            .checked_add(LENGTH)
            .is_none_or(|end| end > self.length)
        {
            return false;
        }
        for (index, byte) in bytes.into_iter().enumerate() {
            MEMORY[self.start + offset + index].store(byte, Ordering::SeqCst);
        }
        true
    }

    fn copy_from(
        &mut self,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) -> usize {
        let mut count = 0;
        while count < length {
            match source.read_array_at::<1>(source_offset + count as u64) {
                Some(byte) if self.write_array_at(offset + count as u64, byte) => count += 1,
                _ => break,
            }
        }
        count
    }
}

impl SharedVolatileBytes for StaticBytes {
    fn narrow(&mut self, offset: u64, length: u64) -> Self {
        StaticBytes {
            start: self.start + offset as usize,
            length: length as usize,
        }
    }
}

/// Where each address space starts in the task.
const STARTS: [u64; 3] = [0x1_0000, 0x2_0000, 0x3_0000];

/// Three address spaces of one shard each, a task that holds all three, and core 0 holding a copy of each shard.
fn setup() -> (
    SoftwareLogicalCore<StaticBytes>,
    Vec<SoftwareAddressSpace<StaticBytes>>,
) {
    let writable = MemoryPermissions {
        data: DataPermission::ReadWrite,
        execute: false,
    };
    let mut spaces = Vec::new();
    let mut table = SoftwareMemoryCapabilityTable::<StaticBytes>::new()
        .ok()
        .expect("table");
    let (cores, mut numbers) = SoftwareLogicalCore::<StaticBytes>::new_machine(&table);
    for (number, start_in_task) in STARTS.iter().enumerate() {
        let mut space = SoftwareAddressSpace::<StaticBytes>::new_on(&mut numbers, VIEW_SIZE as u64)
            .expect("a number is left");
        let backing = StaticBytes {
            start: number * VIEW_SIZE,
            length: VIEW_SIZE,
        };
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
    let mut handed: Vec<&mut SoftwareAddressSpace<StaticBytes>> = spaces.iter_mut().collect();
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
        length: VIEW_SIZE as u64,
    }]
}

#[test]
fn batch_cost() {
    let ranges = whole();
    let tags = if false {
        "no tags, drops everything once"
    } else {
        "honest"
    };

    // Today's one-address-space body, called directly.
    let (mut core, mut spaces) = setup();
    let (drops, updates) = (core.drops(), core.row_updates());
    core.invalidate_one(&mut spaces[0], ranges.as_slice());
    let today = (
        core.drops() - drops,
        core.row_updates() - updates,
        core.copy_count(),
    );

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
    println!("today's one-address-space body: {today:?}");
    println!("batch of one: {one:?}");
    println!("batch of three: {three:?}");
    println!("empty batch: {none:?}");
    println!("may overlap after the batch of three, per address space: {answers:?}");

    assert_eq!(
        one, today,
        "a batch of one does the same work as today's call"
    );
    assert_eq!(
        answers,
        vec![false, false, false],
        "each address space says no for the core"
    );
    assert_eq!(none, (0, 0, 3), "an empty batch does nothing");
    assert_eq!(three, (3, 3, 0), "one drop per address space");
}
