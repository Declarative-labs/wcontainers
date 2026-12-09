//! The cost of joining and leaving address spaces, as the moves of the core's joined capabilities in their vector.
//!
//! The rule the code documents: the core keeps them sorted in a vector whose free places are one run between them, the gap. An
//! entry is added or taken out at the gap; reaching its place first moves each entry between the gap and that place across the gap,
//! one move each, and with no free place nothing moves. A vector with no free place is made again, twice as long and at least four
//! places, before a join, with the gap after the last entry. A load handles the address spaces it is handed in increasing order of
//! capability, whatever order they are handed in. Each address space made later has a larger number, so the order they were made in
//! is the order of their capabilities.
//!
//! The checks count the moves the core reports against `Rule`, the rule written again here apart from the code, and against the
//! bound the rule gives a load: the walk of the gap back to the load's first place, at most the entries before the load, and then
//! forward over each entry at most once, at most the entries after it.
use wcontainers_address_space::*;
use wcontainers_logical_core::*;

mod support;

use support::*;

/// How many addresses each address space covers.
const LENGTH: u64 = 0x1000;

/// How many address spaces a task holds.
const SPACES: usize = 64;

type Space = SoftwareAddressSpace<View>;

/// The rule the code documents, over the order the address spaces were made in.
struct Rule {
    known: Vec<usize>,
    places: usize,
    front: usize,
    moved: u64,
    made: u64,
}

impl Rule {
    fn new() -> Rule {
        Rule {
            known: Vec::new(),
            places: 0,
            front: 0,
            moved: 0,
            made: 0,
        }
    }

    /// Moves the gap to a place: each entry between moves across, unless there is no free place.
    fn reach(&mut self, place: usize) {
        if self.places > self.known.len() {
            self.moved += self.front.abs_diff(place) as u64;
        }
        self.front = place;
    }

    fn join(&mut self, made: usize) {
        if self.places == self.known.len() {
            self.places = (self.places * 2).max(4);
            self.made += 1;
            self.front = self.known.len();
        }
        let place = self.known.iter().filter(|&&known| known < made).count();
        self.reach(place);
        self.known.insert(place, made);
        self.front += 1;
    }

    fn leave(&mut self, made: usize) {
        let place = self
            .known
            .iter()
            .position(|&known| known == made)
            .expect("joined");
        self.reach(place);
        self.known.remove(place);
    }

    /// A load of a task that holds `held` and hands `handed`, each address space named by the order it was made in.
    fn load(&mut self, held: &[usize], handed: &[usize]) {
        let mut in_order = handed.to_vec();
        in_order.sort_unstable();
        for made in in_order {
            let known = self.known.contains(&made);
            match (held.contains(&made), known) {
                (true, false) => self.join(made),
                (false, true) => self.leave(made),
                _ => {}
            }
        }
    }
}

/// A machine of one core, `count` address spaces on it in the order they were made, and its memory.
fn machine_with(count: usize) -> (SoftwareLogicalCore<View>, Vec<Space>, StaticMemoryOfMachine) {
    let (memory, mut cores) = new_machine(1);
    let core = cores.pop().expect("the machine has a core");
    let spaces: Vec<Space> = (0..count).map(|_| space_on(&memory, LENGTH)).collect();
    (core, spaces, memory)
}

/// A table placing the address spaces named, one after another from address 0.
fn table_of(
    memory: &StaticMemoryOfMachine,
    spaces: &[Space],
    held: &[usize],
) -> SoftwareMemoryCapabilityTable<View> {
    let mut table = new_table(memory);
    for (slot, &made) in held.iter().enumerate() {
        assert!(
            table
                .create(slot as u64 * LENGTH, spaces[made].as_capability().clone())
                .is_ok()
        );
    }
    table
}

/// Loads a task that holds `held`, handing the address spaces named in `handed` in that order, on the core and on the rule, and
/// checks that the core moved what the rule moved, and no more than the bound for a load allows.
fn load(
    core: &mut SoftwareLogicalCore<View>,
    rule: &mut Rule,
    memory: &StaticMemoryOfMachine,
    spaces: &mut [Space],
    held: &[usize],
    handed: &[usize],
) {
    let table = table_of(memory, spaces, held);
    let before = core.moved_in_place();
    let entries_before = rule.known.len() as u64;
    let mut by_made: Vec<Option<&mut Space>> = spaces.iter_mut().map(Some).collect();
    let mut handing: Vec<&mut Space> = handed
        .iter()
        .map(|&made| by_made[made].take().expect("handed once"))
        .collect();
    let missing = core.set_memory_capabilities(&table, &mut handing);
    rule.load(held, handed);
    assert!(missing.is_empty() || held.iter().any(|made| !handed.contains(made)));
    let entries_after = rule.known.len() as u64;
    assert_eq!(core.moved_in_place(), rule.moved, "moves");
    assert_eq!(core.places_made(), rule.made, "vectors made again");
    assert!(core.moved_in_place() - before <= entries_before + entries_after);
}

/// The address spaces from `from` to below `to`, newest first.
fn newest_first(from: usize, to: usize) -> Vec<usize> {
    (from..to).rev().collect()
}

#[test]
fn joining_in_either_order_moves_no_entry_and_makes_the_vector_again_five_times() {
    for handed in [(0..SPACES).collect(), newest_first(0, SPACES)] {
        let (mut core, mut spaces, memory) = machine_with(SPACES);
        let mut rule = Rule::new();
        let all: Vec<usize> = (0..SPACES).collect();
        load(&mut core, &mut rule, &memory, &mut spaces, &all, &handed);
        assert_eq!(core.joins(), SPACES as u64);
        // Each join adds after every entry already joined, at the gap; four places, then 8, 16, 32 and 64.
        assert_eq!(core.moved_in_place(), 0);
        assert_eq!(core.places_made(), 5);
    }
}

#[test]
fn leaving_in_either_order_and_joining_again_moves_no_entry() {
    for handed in [(0..SPACES).collect(), newest_first(0, SPACES)] {
        let (mut core, mut spaces, memory) = machine_with(SPACES);
        let mut rule = Rule::new();
        let all: Vec<usize> = (0..SPACES).collect();
        load(&mut core, &mut rule, &memory, &mut spaces, &all, &all);
        // A task with an empty table: each handed address space is left, the first first. The vector is full, so there is no gap
        // to move, and each leave then takes the entry right after the gap.
        load(&mut core, &mut rule, &memory, &mut spaces, &[], &handed);
        assert_eq!(core.leaves(), SPACES as u64);
        assert_eq!(core.moved_in_place(), 0);
        // A leave never makes the vector again, and joining all again moves nothing either.
        load(&mut core, &mut rule, &memory, &mut spaces, &all, &handed);
        assert_eq!(core.moved_in_place(), 0);
        assert_eq!(core.places_made(), 5);
    }
}

#[test]
fn joining_between_every_two_joined_moves_each_entry_once() {
    for spaces_each in [SPACES, 4 * SPACES, 16 * SPACES] {
        let (mut core, mut spaces, memory) = machine_with(2 * spaces_each);
        let mut rule = Rule::new();
        let evens: Vec<usize> = (0..2 * spaces_each).step_by(2).collect();
        let all: Vec<usize> = (0..2 * spaces_each).collect();
        load(&mut core, &mut rule, &memory, &mut spaces, &evens, &evens);
        assert_eq!(core.moved_in_place(), 0);
        // Every odd one joins between two even ones, handed newest first. The full vector is made again with the gap after the
        // last entry, the gap walks back to place 1 over every entry but the first, and then each join moves the next even one.
        let odds_newest_first: Vec<usize> = (1..2 * spaces_each).step_by(2).rev().collect();
        load(
            &mut core,
            &mut rule,
            &memory,
            &mut spaces,
            &all,
            &odds_newest_first,
        );
        let walk_back = spaces_each as u64 - 1;
        let one_each = spaces_each as u64 - 1;
        assert_eq!(core.moved_in_place(), walk_back + one_each);
        assert_eq!(core.joins(), 2 * spaces_each as u64);
    }
}

#[test]
fn leaving_every_other_one_moves_each_entry_after_the_first_leave_once() {
    let (mut core, mut spaces, memory) = machine_with(2 * SPACES);
    let mut rule = Rule::new();
    let all: Vec<usize> = (0..2 * SPACES).collect();
    let evens: Vec<usize> = (0..2 * SPACES).step_by(2).collect();
    load(&mut core, &mut rule, &memory, &mut spaces, &all, &all);
    // The vector is full: the first leave, at place 1, moves nothing; each later leave moves the even one before it.
    load(
        &mut core,
        &mut rule,
        &memory,
        &mut spaces,
        &evens,
        &newest_first(0, 2 * SPACES),
    );
    assert_eq!(core.leaves(), SPACES as u64);
    assert_eq!(core.moved_in_place(), SPACES as u64 - 1);
}

#[test]
fn loads_that_join_and_leave_together_move_as_the_rule_does() {
    // Three loads over the same address spaces, each joining some and leaving others, handed in a scattered order.
    let count = 3 * SPACES;
    let (mut core, mut spaces, memory) = machine_with(count);
    let mut rule = Rule::new();
    let scattered: Vec<usize> = (0..count).map(|at| (at * 37) % count).collect();
    for keep in [3, 2, 5] {
        let held: Vec<usize> = (0..count).filter(|made| made % keep != 1).collect();
        load(
            &mut core,
            &mut rule,
            &memory,
            &mut spaces,
            &held,
            &scattered,
        );
    }
    assert!(core.joins() > 0 && core.leaves() > 0);
}
