//! Resolving a state's changes: which change holds each address where changes overlap, the changes of a writable run
//! compared a window at a time joined back into one, and the word a resolved state holds where a program can execute it.

use std::borrow::Cow;
use std::collections::BinaryHeap;

use wcontainers_processor_architecture::{MemoryDelta, MemorySink};
use wcontainers_processor_architecture_arm64::{Arm64, DataAccess, InstructionFetch, User};

use crate::{
    MappedRange, Reach, Resolved, find_latest, find_step_skipping_word, join_across_windows,
};

/// The runs `find_latest` gives for reaches written as (start, end, place of the change in the state's list).
fn latest(reaches: &[(u64, u64, usize)]) -> Vec<(u64, u64, usize)> {
    let mut reaches: Vec<Reach> = reaches
        .iter()
        .map(|&(start, end, change)| Reach {
            addresses: start..end,
            change,
        })
        .collect();
    let mut latest = Vec::new();
    find_latest(
        &mut reaches,
        &mut Vec::new(),
        &mut BinaryHeap::new(),
        &mut latest,
    );
    latest
        .iter()
        .map(|run| (run.addresses.start, run.addresses.end, run.change))
        .collect()
}

/// Each address the reaches cover is held by the latest change that reaches it, the one with the highest place, and
/// the answer is one run for each stretch one change holds, in address order, with nothing where no reach is.
#[test]
fn each_address_is_held_by_the_latest_change_that_reaches_it() {
    // An earlier change inside a later one: the later one holds all of it, as one run.
    assert_eq!(latest(&[(0, 10, 2), (3, 5, 1)]), [(0, 10, 2)]);
    // A later change inside an earlier one splits it.
    assert_eq!(
        latest(&[(0, 10, 1), (3, 5, 2)]),
        [(0, 3, 1), (3, 5, 2), (5, 10, 1)]
    );
    // One change in two pieces, as a value that runs past the last address goes on from zero: the gap stays out.
    assert_eq!(
        latest(&[(0, 2, 1), (8, 10, 1), (8, 9, 0)]),
        [(0, 2, 1), (8, 10, 1)]
    );
    // Reaches apart are their own answer, in address order.
    assert_eq!(latest(&[(5, 6, 0), (0, 2, 1)]), [(0, 2, 1), (5, 6, 0)]);
}

/// The value changes a hook receives.
struct Changes(Vec<(u64, Vec<u8>)>);

impl MemorySink<Arm64<User>> for Changes {
    fn on_memory_mutated(&mut self, mutation: MemoryDelta<'_, Arm64<User>>) {
        if let MemoryDelta::ValueAssignment { start, bytes } = mutation {
            self.0.push((start, bytes.into_owned()));
        }
    }
}

fn value(start: u64, bytes: &[u8]) -> MemoryDelta<'static, Arm64<User>> {
    MemoryDelta::ValueAssignment {
        start,
        bytes: Cow::Owned(bytes.to_vec()),
    }
}

/// A change that runs to the end of its window is held, and joined to one that starts where it ended in the next
/// window; a change that starts anywhere else is passed on apart.
#[test]
fn a_change_across_two_windows_is_one_change_and_others_stay_apart() {
    let mut pending = None;
    let mut hook = Changes(Vec::new());
    join_across_windows(&mut pending, value(14, &[1, 2]), 16, &mut hook);
    assert!(hook.0.is_empty());
    join_across_windows(&mut pending, value(16, &[3]), 32, &mut hook);
    assert_eq!(hook.0, [(14, vec![1, 2, 3])]);
    join_across_windows(&mut pending, value(30, &[4, 5]), 32, &mut hook);
    join_across_windows(&mut pending, value(40, &[6]), 48, &mut hook);
    assert_eq!(
        hook.0,
        [(14, vec![1, 2, 3]), (30, vec![4, 5]), (40, vec![6])]
    );
    assert!(pending.is_none());
}

/// A state whose one page at 0x1000 the program may fetch from or not, holding NOP (0xD503201F) at its start.
fn to_resolved(
    instruction_fetch: InstructionFetch,
) -> (Resolved, Vec<MemoryDelta<'static, Arm64<User>>>) {
    let resolved = Resolved {
        mapped: vec![MappedRange {
            addresses: 0x1000..0x2000,
            data_access: DataAccess::ReadOnly,
            instruction_fetch,
        }],
        values: vec![Reach {
            addresses: 0x1000..0x1004,
            change: 0,
        }],
        ..Resolved::default()
    };
    (
        resolved,
        vec![value(0x1000, &0xD503_201F_u32.to_le_bytes())],
    )
}

/// A word after which the chip takes no step counts only where a program can execute it: on a page it may fetch from,
/// at an address a multiple of four.
#[test]
fn a_step_skipping_word_counts_only_where_a_program_can_execute_it() {
    let nop = [(u32::MAX, 0xD503_201F)];
    let any = [(0, 0)];
    let (resolved, memory) = to_resolved(InstructionFetch::Allowed);
    assert!(find_step_skipping_word(&nop, 0x1000, &memory, &resolved));
    assert!(!find_step_skipping_word(&nop, 0x1004, &memory, &resolved));
    assert!(!find_step_skipping_word(&any, 0x1002, &memory, &resolved));
    assert!(!find_step_skipping_word(&any, 0x3000, &memory, &resolved));
    let (resolved, memory) = to_resolved(InstructionFetch::Forbidden);
    assert!(!find_step_skipping_word(&nop, 0x1000, &memory, &resolved));
}
