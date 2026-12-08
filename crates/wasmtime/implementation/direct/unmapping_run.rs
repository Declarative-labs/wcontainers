//! Reservations unmapped, as the process's own map shows them, in a binary of their own so no other test maps meanwhile.
#![cfg(target_os = "linux")]

use std::os::fd::AsFd;
use std::sync::{Mutex, MutexGuard, PoisonError};

use rustix::fs::{MemfdFlags, SealFlags};
use wasmtime::Store;
use wcontainers_wasmtime::Wasmtime;
use wcontainers_wasmtime_direct::DirectWasmtime;

mod own_memory;
mod process_map;

use own_memory::{WEBASSEMBLY_PAGE_BYTES, instantiate, own_memory_module, reserving_engine};

use process_map::{MAPS, PRIVATE_NOTHING, addresses, permissions};

/// The name of the test's memory file, which the process's map shows beside its mapping.
const FILE_NAME: &str = "a host memory whose guard is unmapped when dropped";
/// The host pages of the test's memory and of its guard, which differ so that a guard of the length shows.
const LENGTH_PAGES: usize = 2;
const GUARD_PAGES: usize = LENGTH_PAGES + 1;
/// The pages the moving test grows its memory to from one reserved, and its moves: doubling, at 2 and 3 pages.
const MOVING_PAGES: u64 = 3;
const MOVES_TO_THREE_PAGES: usize = 2;

/// Held by each test while it runs, so that no other test maps or unmaps meanwhile.
static ALONE: Mutex<()> = Mutex::new(());

/// Returns the hold that keeps the other tests waiting.
fn alone() -> MutexGuard<'static, ()> {
    ALONE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Returns the lines of the process's map that allow nothing and hold an address of the range.
fn private_nothing_in(range: std::ops::Range<u64>) -> Vec<String> {
    std::fs::read_to_string(MAPS)
        .expect("the process's map")
        .lines()
        .filter(|line| {
            let (start, end) = addresses(line);
            start < range.end && range.start < end && permissions(line) == Some(PRIVATE_NOTHING)
        })
        .map(str::to_owned)
        .collect()
}

#[test]
fn guard_is_unmapped_with_the_memory() {
    let _alone = alone();
    let page = rustix::param::page_size();
    let length = LENGTH_PAGES * page;
    let guard = GUARD_PAGES * page;
    let file = rustix::fs::memfd_create(FILE_NAME, MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING)
        .expect("a memory file");
    rustix::fs::ftruncate(&file, length as u64).expect("the file's length");
    rustix::fs::fcntl_add_seals(&file, SealFlags::SHRINK).expect("the file's seal");
    let memory = DirectWasmtime::default()
        .new_host_memory(file.as_fd(), length, guard)
        .expect("a host memory");
    let maps = std::fs::read_to_string(MAPS).expect("the process's map");
    let (base, end) = addresses(
        maps.lines()
            .find(|line| line.contains(FILE_NAME))
            .expect("the memory's mapping"),
    );
    assert_eq!(end - base, length as u64, "the memory's mapping");
    let guard_range = end..end + guard as u64;
    let guards = private_nothing_in(guard_range.clone());
    assert!(
        guards.iter().any(|line| {
            let (start, end) = addresses(line);
            start <= guard_range.start && guard_range.end <= end
        }),
        "one mapping allowing nothing holds the whole guard: {guards:?}"
    );
    drop(memory);
    assert_eq!(
        private_nothing_in(base..guard_range.end),
        Vec::<String>::new(),
        "mappings of the reservation left after its memory was dropped"
    );
}

/// A memory of the engine's own that moves as it grows leaves no mapping where it was.
#[test]
fn own_memory_unmaps_each_reservation_it_moves_from() {
    let _alone = alone();
    let wasmtime = DirectWasmtime::default();
    let engine = reserving_engine(&wasmtime, WEBASSEMBLY_PAGE_BYTES, true);
    let mut store = Store::new(&engine, ());
    let (memory, grow) = instantiate(&engine, &mut store, &own_memory_module(1));
    let mut left = Vec::new();
    for pages in 1..MOVING_PAGES {
        let before = memory.data_ptr(&store).addr() as u64;
        assert_eq!(grow.call(&mut store, 1).expect("a growth"), pages);
        if memory.data_ptr(&store).addr() as u64 != before {
            left.push(before);
        }
    }
    assert_eq!(
        left.len(),
        MOVES_TO_THREE_PAGES,
        "the moves, from {left:x?}"
    );
    let maps = std::fs::read_to_string(MAPS).expect("the process's map");
    for base in left {
        let holding: Vec<&str> = maps
            .lines()
            .filter(|line| (addresses(line).0..addresses(line).1).contains(&base))
            .collect();
        assert_eq!(
            holding,
            Vec::<&str>::new(),
            "mappings at {base:#x}, moved from"
        );
    }
}
