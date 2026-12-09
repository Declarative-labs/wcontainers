//! The cost of joining and leaving address spaces, as the moves of the core's joined capabilities and boards in their vectors.
//!
//! The core keeps them sorted, in the first places of a vector it makes again, twice as long and at least four places, only when
//! every place is taken. A join moves each later entry one place on, and a leave moves each later entry one place back, as an
//! insert into or a removal from a sorted array does; nothing else is copied. Each address space made later has a larger number,
//! so joining them in the order they were made adds each at the end, and joining them in the other order adds each at the front.
use wcontainers_address_space::*;
use wcontainers_logical_core::*;

mod support;

use support::*;

/// How many addresses each address space covers.
const LENGTH: u64 = 0x1000;

/// How many address spaces a task holds.
const SPACES: usize = 64;

type Space = SoftwareAddressSpace<View>;

/// Makes `SPACES` address spaces on a new machine of one core, and a table placing them one after another from address 0.
fn task() -> (
    SoftwareLogicalCore<View>,
    Vec<Space>,
    SoftwareMemoryCapabilityTable<View>,
    StaticMemoryOfMachine,
) {
    let (memory, mut cores) = new_machine(1);
    let core = cores.pop().expect("the machine has a core");
    let spaces: Vec<Space> = (0..SPACES).map(|_| space_on(&memory, LENGTH)).collect();
    let mut table = new_table(&memory);
    for (slot, space) in spaces.iter().enumerate() {
        assert!(
            table
                .create(slot as u64 * LENGTH, space.as_capability().clone())
                .is_ok()
        );
    }
    (core, spaces, table, memory)
}

/// How many times a vector that starts with no places and holds `count` entries is made again, by the rule the module states:
/// when every place is taken, twice as many places and at least four.
fn times_made_for(count: usize) -> u64 {
    let (mut places, mut made) = (0usize, 0u64);
    for held in 0..count {
        if held == places {
            places = (places * 2).max(4);
            made += 1;
        }
    }
    made
}

/// Joins every address space of the task in one load, handed in the given order.
fn join(
    core: &mut SoftwareLogicalCore<View>,
    table: &SoftwareMemoryCapabilityTable<View>,
    handed: Vec<&mut Space>,
) {
    let mut handed = handed;
    let missing = core.set_memory_capabilities(table, &mut handed);
    assert!(missing.is_empty(), "every address space joined");
}

#[test]
fn joining_in_the_order_made_moves_no_entry_and_makes_each_vector_again_five_times() {
    let (mut core, mut spaces, table, _memory) = task();
    join(&mut core, &table, spaces.iter_mut().collect());
    assert_eq!(core.joins(), SPACES as u64);
    // Four places, then 8, 16, 32 and 64, for each of the two vectors.
    assert_eq!(times_made_for(SPACES), 5);
    assert_eq!(core.places_made(), 2 * 5);
    assert_eq!(core.moved_in_place(), 0);
}

#[test]
fn joining_in_the_other_order_moves_every_entry_already_joined_once_per_join() {
    let (mut core, mut spaces, table, _memory) = task();
    join(&mut core, &table, spaces.iter_mut().rev().collect());
    assert_eq!(core.joins(), SPACES as u64);
    // The k-th join, counting from 0, adds at the front of k entries: 0 + 1 + ... + 63, in each of the two vectors.
    let moved: u64 = (0..SPACES as u64).sum();
    assert_eq!(moved, 2016);
    assert_eq!(core.moved_in_place(), 2 * moved);
    assert_eq!(core.places_made(), 2 * 5);
}

#[test]
fn leaving_from_the_front_moves_every_later_entry_and_from_the_back_moves_none() {
    for from_the_front in [true, false] {
        let (mut core, mut spaces, table, memory) = task();
        join(&mut core, &table, spaces.iter_mut().collect());
        let before = core.moved_in_place();
        // A task with an empty table: each handed address space is left, in the order handed.
        let empty = new_table(&memory);
        let mut handed: Vec<&mut Space> = if from_the_front {
            spaces.iter_mut().collect()
        } else {
            spaces.iter_mut().rev().collect()
        };
        let missing = core.set_memory_capabilities(&empty, &mut handed);
        assert!(missing.is_empty());
        assert_eq!(core.leaves(), SPACES as u64);
        // Leaving the first of k entries moves the k - 1 after it: 63 + 62 + ... + 0, in each of the two vectors.
        let expected: u64 = if from_the_front {
            (0..SPACES as u64).sum()
        } else {
            0
        };
        assert_eq!(
            core.moved_in_place() - before,
            2 * expected,
            "from the front: {from_the_front}"
        );
        // A leave never makes a vector again.
        assert_eq!(core.places_made(), 2 * 5);
        // Each address space joins again, at the end, with no entry moved and no vector made again.
        let before = core.moved_in_place();
        join(&mut core, &table, spaces.iter_mut().collect());
        assert_eq!(core.moved_in_place(), before);
        assert_eq!(core.places_made(), 2 * 5);
    }
}
