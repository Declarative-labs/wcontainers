//! The cost of a switch back: what one load of a task's table costs when the core has already joined every address space of
//! it, counted and timed, for tasks with 1, 4 and 64 address spaces; the core answers from its marks, in a constant number of
//! steps, and a changed table, a leave, or a task past the marks it keeps takes the slow path.
use std::time::Instant;

use wcontainers_address_space_software_memory_management_unit::machine::KEPT;
use wcontainers_address_space_software_memory_management_unit::table::clone_capability;
use wcontainers_logical_core::*;
use wcontainers_memory_shard::{DataPermission, MemoryPermissions, MemoryShard};

mod support;

use support::*;

/// How many bytes each address space covers, all of them its one shard.
const VIEW_SIZE: usize = 0x1000;

/// The capability comparisons that find a capability among one known capability: the one that says they are equal.
const FOUND_AMONG_ONE: u64 = 1;

/// The capability comparisons that find a capability is not the one known capability: the one that says they differ and the one
/// that orders them.
const NOT_FOUND_AMONG_ONE: u64 = 2;

type Space = SoftwareAddressSpace<View>;
type Table = SoftwareMemoryCapabilityTable<View>;
type Core = SoftwareLogicalCore<View>;

/// Makes an address space of the machine with one writable shard over all of it.
fn space(memory: &StaticMemoryOfMachine, core: &mut Core) -> Space {
    let writable = MemoryPermissions {
        data: DataPermission::ReadWrite,
        execute: false,
    };
    let mut made = space_on(memory, VIEW_SIZE as u64);
    let backing = view_of(core, VIEW_SIZE as u64);
    assert!(
        made.create(
            0,
            MemoryShard {
                backing,
                permissions: writable
            }
        )
        .is_ok(),
        "shard"
    );
    made
}

/// A task: its table and, for each start, which address space sits there.
struct Task {
    table: Table,
    places: Vec<(u64, usize)>,
}

fn task(memory: &StaticMemoryOfMachine, spaces: &[Space], indexes: &[usize]) -> Task {
    let mut table: Table = new_table(memory);
    let mut places = Vec::new();
    for (slot, index) in indexes.iter().enumerate() {
        let start = slot as u64 * VIEW_SIZE as u64;
        assert!(
            table
                .create(start, spaces[*index].as_capability().clone())
                .is_ok(),
            "place"
        );
        places.push((start, *index));
    }
    Task { table, places }
}

/// The kernel's switch: one load with nothing handed; only if the core asks, the asked address spaces.
fn switch(core: &mut Core, task: &Task, spaces: &mut [Space]) {
    let mut nothing: [&mut Space; 0] = [];
    let missing = core.set_memory_capabilities(&task.table, &mut nothing);
    if missing.is_empty() {
        return;
    }
    let wanted: Vec<usize> = missing
        .iter()
        .map(|start| {
            task.places
                .iter()
                .find(|(place, _)| place == start)
                .expect("asked start is the task's")
                .1
        })
        .collect();
    let mut handed: Vec<&mut Space> = spaces
        .iter_mut()
        .enumerate()
        .filter(|(index, _)| wanted.contains(index))
        .map(|(_, space)| space)
        .collect();
    assert!(
        core.set_memory_capabilities(&task.table, &mut handed)
            .is_empty(),
        "joined every address space asked for"
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Counts {
    compared: u64,
    looked_at: u64,
    copied: u64,
    marks_compared: u64,
}

fn counts(core: &Core) -> Counts {
    Counts {
        compared: core.compared(),
        looked_at: core.looked_at(),
        copied: core.copied(),
        marks_compared: core.marks_compared(),
    }
}

fn since(before: Counts, after: Counts) -> Counts {
    Counts {
        compared: after.compared - before.compared,
        looked_at: after.looked_at - before.looked_at,
        copied: after.copied - before.copied,
        marks_compared: after.marks_compared - before.marks_compared,
    }
}

/// One machine with `count` address spaces for task A and one more for task B; core 0 has switched to A and then to B.
fn machine(count: usize) -> (Core, Vec<Space>, Task, Task) {
    let (memory, mut cores) = new_machine(1);
    let mut spaces: Vec<Space> = (0..=count).map(|_| space(&memory, &mut cores[0])).collect();
    let a: Vec<usize> = (0..count).collect();
    let task_a = task(&memory, &spaces, &a);
    let task_b = task(&memory, &spaces, &[count]);
    let mut core = cores.into_iter().next().expect("core 0");
    switch(&mut core, &task_a, &mut spaces);
    switch(&mut core, &task_b, &mut spaces);
    (core, spaces, task_a, task_b)
}

#[test]
fn switch_back_counts_and_times() {
    println!(
        "address spaces | capability comparisons | table entries looked at | table entries copied | marks compared | ns per switch back (1,000,000, A and B in turn)"
    );
    for count in [1usize, 4, 64] {
        let (mut core, _spaces, task_a, task_b) = machine(count);
        let mut nothing: [&mut Space; 0] = [];
        let before = counts(&core);
        assert!(
            core.set_memory_capabilities(&task_a.table, &mut nothing)
                .is_empty(),
            "switch back to A asks for nothing"
        );
        let back_to_a = since(before, counts(&core));
        assert_eq!(
            (back_to_a.compared, back_to_a.looked_at, back_to_a.copied),
            (0, 0, 0),
            "a switch back looks at no address space"
        );
        // The core compares the mark of the table it reads through (B's), then its kept places in order until one matches: A's mark
        // went to the first kept place when the core moved on to B, so two marks are compared.
        assert_eq!(
            back_to_a.marks_compared, 2,
            "a switch back to the table in the first kept place compares two marks"
        );
        let started = Instant::now();
        for round in 0..1_000_000u32 {
            let table = if round % 2 == 0 {
                &task_b.table
            } else {
                &task_a.table
            };
            let missing = core.set_memory_capabilities(table, &mut nothing);
            assert!(missing.is_empty());
        }
        let elapsed = started.elapsed();
        println!(
            "{count:>3} | {} | {} | {} | {} | {:.1}",
            back_to_a.compared,
            back_to_a.looked_at,
            back_to_a.copied,
            back_to_a.marks_compared,
            elapsed.as_nanos() as f64 / 1_000_000.0
        );
    }
}

/// The counts of one load of the task's table with nothing handed, which must ask for nothing.
fn load_with_nothing(core: &mut Core, task: &Task) -> Counts {
    let mut nothing: [&mut Space; 0] = [];
    let before = counts(core);
    assert!(
        core.set_memory_capabilities(&task.table, &mut nothing)
            .is_empty(),
        "a core that joined every address space of the task asks for nothing"
    );
    since(before, counts(core))
}

#[test]
fn handing_the_table_it_reads_through_again_compares_one_mark() {
    let one_mark = Counts {
        compared: 0,
        looked_at: 0,
        copied: 0,
        marks_compared: 1,
    };
    let two_marks = Counts {
        marks_compared: 2,
        ..one_mark
    };
    for count in [1usize, 4, 64] {
        // The core reads through B, and keeps A's mark in its first kept place.
        let (mut core, _spaces, task_a, task_b) = machine(count);
        assert_eq!(load_with_nothing(&mut core, &task_b), one_mark, "B again");
        assert_eq!(
            load_with_nothing(&mut core, &task_b),
            one_mark,
            "B a third time"
        );
        // A from the first kept place; B takes that place.
        assert_eq!(
            load_with_nothing(&mut core, &task_a),
            two_marks,
            "back to A"
        );
        assert_eq!(load_with_nothing(&mut core, &task_a), one_mark, "A again");
        assert_eq!(
            load_with_nothing(&mut core, &task_b),
            two_marks,
            "back to B"
        );
    }
}

#[test]
fn a_change_a_first_load_and_the_marks_kept() {
    // What a change to a table costs: 1,000,000 create-and-drop pairs on a table holding `count` capabilities.
    for count in [1usize, 4, 64] {
        let (memory, mut cores) = new_machine(1);
        let mut spaces: Vec<Space> = (0..=count).map(|_| space(&memory, &mut cores[0])).collect();
        let a: Vec<usize> = (0..count).collect();
        let mut task_a = task(&memory, &spaces, &a);
        let extra = spaces[count].as_capability().clone();
        let far = 0x1000_0000u64;
        let started = Instant::now();
        for _ in 0..1_000_000u32 {
            assert!(task_a.table.create(far, clone_capability(&extra)).is_ok());
            task_a.table.drop(&far);
        }
        let change = started.elapsed().as_nanos() as f64 / 2_000_000.0;
        // A first load: a fresh core of the machine loads A, is asked for every start, and is handed every address space.
        let mut core = cores.into_iter().next().expect("core 0");
        let started = Instant::now();
        switch(&mut core, &task_a, &mut spaces);
        let first = started.elapsed().as_nanos();
        // The change count moved: the next load of A is a slow one, then a switch back is fast again.
        let mut nothing: [&mut Space; 0] = [];
        let other = task(&memory, &spaces, &[count]);
        switch(&mut core, &other, &mut spaces);
        assert!(task_a.table.create(far, clone_capability(&extra)).is_ok());
        let before = counts(&core);
        let missing = core.set_memory_capabilities(&task_a.table, &mut nothing);
        let after_change = since(before, counts(&core));
        assert!(
            missing.is_empty(),
            "the core joined the gained address space with the other task"
        );
        assert_eq!(
            after_change.looked_at,
            (count + 1) as u64,
            "a changed table takes the slow path"
        );
        println!(
            "{count:>3} spaces: one change (create or drop) {change:.1} ns; first load (two loads, every space handed) {first} ns; entries looked at by the load after a change: {}",
            after_change.looked_at
        );
        let _ = other;
    }
    println!("marks a core keeps: the table it reads through plus {KEPT} kept copies");
}

#[test]
fn a_slow_load_counts_each_entry_and_each_comparison() {
    let (memory, mut cores) = new_machine(1);
    let mut joined = space(&memory, &mut cores[0]);
    let other = space(&memory, &mut cores[0]);
    let mut core = cores.into_iter().next().expect("core 0");
    let starts = [u64::MIN, VIEW_SIZE as u64, 2 * VIEW_SIZE as u64];
    let mut table: Table = new_table(&memory);
    for start in &starts[..2] {
        assert!(table.create(*start, joined.as_capability().clone()).is_ok());
    }
    let before = counts(&core);
    assert!(
        core.set_memory_capabilities(&table, &mut [&mut joined])
            .is_empty(),
        "the core joined the one address space of the table"
    );
    let first = since(before, counts(&core));
    assert_eq!(
        (first.looked_at, first.copied),
        (starts[..2].len() as u64 + 1, starts[..2].len() as u64),
        "(entries and handed address spaces looked at, entries copied) of a first load of two entries with one handed"
    );
    assert!(
        table
            .create(starts[2], other.as_capability().clone())
            .is_ok()
    );
    let mut nothing: [&mut Space; 0] = [];
    let before = counts(&core);
    let missing = core.set_memory_capabilities(&table, &mut nothing);
    let load = since(before, counts(&core));
    assert_eq!(
        missing,
        vec![starts[2]],
        "the core asks for the one it has not joined"
    );
    // The core knows one capability: the two starts of the joined one are found in one comparison each and the other one is not
    // found in two. The changed table is copied and looked at whole, and nothing was handed.
    assert_eq!(
        (load.compared, load.looked_at, load.copied),
        (
            2 * FOUND_AMONG_ONE + NOT_FOUND_AMONG_ONE,
            starts.len() as u64,
            starts.len() as u64
        ),
        "(capability comparisons, entries and handed address spaces looked at, entries copied) of a load after a change"
    );
}

#[test]
fn more_tasks_than_marks() {
    // `tasks` tasks of one address space each, switched in turn for three rounds: how many loads in the last round compared anything.
    for tasks in [2usize, KEPT, KEPT + 1, KEPT + 2, 2 * KEPT] {
        let (memory, mut cores) = new_machine(1);
        let mut spaces: Vec<Space> = (0..tasks).map(|_| space(&memory, &mut cores[0])).collect();
        let all: Vec<Task> = (0..tasks)
            .map(|index| task(&memory, &spaces, &[index]))
            .collect();
        let mut core = cores.into_iter().next().expect("core 0");
        for _ in 0..2 {
            for each in &all {
                switch(&mut core, each, &mut spaces);
            }
        }
        let mut slow = 0;
        for each in &all {
            let before = counts(&core);
            switch(&mut core, each, &mut spaces);
            if since(before, counts(&core)).looked_at > 0 {
                slow += 1;
            }
        }
        println!(
            "{tasks:>2} tasks in turn: {slow} of {tasks} switch backs in the third round took the slow path; marks held {}",
            core.marks()
        );
        // Each task's table was found fully joined, and the core marks the table it reads through and keeps the others' marks in
        // its places, filled in turn: one mark per task until the places are full.
        assert_eq!(
            core.marks(),
            tasks.min(KEPT + 1),
            "the core holds a mark of each task until its places are full"
        );
        if tasks <= KEPT + 1 {
            assert_eq!(
                slow, 0,
                "a task the core keeps a mark of took the slow path"
            );
        } else {
            // The places are refilled in turn, so a cycle of more tasks than places finds each task's mark already replaced.
            assert_eq!(
                slow, tasks,
                "a switch back in a cycle longer than the core's places took the fast path"
            );
        }
    }
}

#[test]
fn a_leave_forgets_every_mark() {
    let (memory, mut cores) = new_machine(1);
    let mut spaces: Vec<Space> = (0..3).map(|_| space(&memory, &mut cores[0])).collect();
    let task_a = task(&memory, &spaces, &[0, 1]);
    let task_b = task(&memory, &spaces, &[2]);
    let mut core = cores.into_iter().next().expect("core 0");
    switch(&mut core, &task_a, &mut spaces);
    switch(&mut core, &task_b, &mut spaces);
    let held = core.marks();
    // The core is handed address space 1, which task B does not hold: it leaves it.
    let (_, rest) = spaces.split_at_mut(1);
    let mut handed = [&mut rest[0]];
    assert!(
        core.set_memory_capabilities(&task_b.table, &mut handed)
            .is_empty()
    );
    let after_leave = core.marks();
    let mut nothing: [&mut Space; 0] = [];
    let before = counts(&core);
    let missing = core.set_memory_capabilities(&task_a.table, &mut nothing);
    let back = since(before, counts(&core));
    println!(
        "marks before the leave {held}, after {after_leave}; switch back to A after the leave asks for {missing:?} with {back:?}"
    );
    // Before the leave the core read through B's table and kept A's mark; the load that left forgets every mark, then marks the
    // table it found fully joined (task B), so that one alone is held.
    assert_eq!(held, 2, "the core held a mark of A and of B");
    assert_eq!(after_leave, 1, "only the mark of B is held after the leave");
    assert_eq!(
        back.looked_at, 2,
        "the switch back to A after the leave takes the slow path"
    );
    assert_eq!(
        missing,
        vec![VIEW_SIZE as u64],
        "A's address space at its second start was left"
    );
}
