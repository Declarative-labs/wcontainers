//! Reservations unmapped, as the process's own map shows them, in a binary of their own so no other test maps meanwhile.
#![cfg(target_os = "linux")]

use std::os::fd::{AsFd, OwnedFd};

use rustix::fs::{MemfdFlags, SealFlags};
use wasmtime::Store;
use wcontainers_wasmtime::Wasmtime;
use wcontainers_wasmtime_direct::DirectWasmtime;

mod own_memory;
mod process_map;

use own_memory::{WEBASSEMBLY_PAGE_BYTES, guarded_engine, instantiate, own_memory_module};

use process_map::{MAPS, PRIVATE_NOTHING, addresses, alone, permissions};

/// The name of the test's memory file, which the process's map shows beside its mapping.
const FILE_NAME: &str = "a host memory whose guard is unmapped when dropped";
/// The name of the file of the memory made just before it.
const FENCE_FILE_NAME: &str = "a host memory made just before the one whose guard is read";
/// The host pages of the test's memories and of their guards: a guard longer than the length, then one shorter than half
/// of it, so that no reservation of fewer bytes than the length and the guard together holds both.
const SHAPES: [(usize, usize); 2] = [(2, 3), (3, 1)];
/// The pages the moving test grows its memory to from one reserved, and its moves: doubling, at 2 and 3 pages.
const MOVING_PAGES: u64 = 3;
const MOVES_TO_THREE_PAGES: usize = 2;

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

/// Returns a memory file of the length, named, that cannot shrink.
fn sealed_file(name: &str, length: usize) -> OwnedFd {
    let file = rustix::fs::memfd_create(name, MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING)
        .expect("a memory file");
    rustix::fs::ftruncate(&file, length as u64).expect("the file's length");
    rustix::fs::fcntl_add_seals(&file, SealFlags::SHRINK).expect("the file's seal");
    file
}

/// For each shape, the memory's mapping is its length, one mapping allowing nothing holds its whole guard right after it,
/// and nothing of either is left once it is dropped.
///
/// Each memory is made right after another, below which the kernel places it (INFERRED from its choosing the highest free
/// addresses), so that a mapping that passed its reservation would land on that memory's own pages and be read here.
#[test]
fn guard_is_unmapped_with_the_memory() {
    let _alone = alone();
    let page = rustix::param::page_size();
    let wasmtime = DirectWasmtime::default();
    for (length_pages, guard_pages) in SHAPES {
        let length = length_pages * page;
        let guard = guard_pages * page;
        let fence_file = sealed_file(FENCE_FILE_NAME, length);
        let fence = wasmtime
            .new_host_memory(fence_file.as_fd(), length, guard)
            .expect("the host memory made first");
        let file = sealed_file(FILE_NAME, length);
        let memory = wasmtime
            .new_host_memory(file.as_fd(), length, guard)
            .expect("a host memory");
        let maps = std::fs::read_to_string(MAPS).expect("the process's map");
        let (base, end) = addresses(
            maps.lines()
                .find(|line| line.contains(FILE_NAME))
                .expect("the memory's mapping"),
        );
        assert_eq!(
            end - base,
            length as u64,
            "the memory's mapping, of {length_pages} pages with a guard of {guard_pages}"
        );
        let guard_range = end..end + guard as u64;
        let guards = private_nothing_in(guard_range.clone());
        assert!(
            guards.iter().any(|line| {
                let (start, end) = addresses(line);
                start <= guard_range.start && guard_range.end <= end
            }),
            "one mapping allowing nothing holds the whole guard of {guard_pages} pages after {length_pages}: {guards:?}"
        );
        drop(memory);
        assert_eq!(
            private_nothing_in(base..guard_range.end),
            Vec::<String>::new(),
            "mappings of the reservation of {length_pages} pages left after its memory was dropped"
        );
        drop(fence);
    }
}

/// A memory of the engine's own that moves as it grows leaves no mapping where it was.
#[test]
fn own_memory_unmaps_each_reservation_it_moves_from() {
    let _alone = alone();
    let wasmtime = DirectWasmtime::default();
    let engine = guarded_engine(
        &wasmtime,
        WEBASSEMBLY_PAGE_BYTES,
        WEBASSEMBLY_PAGE_BYTES,
        true,
    );
    let mut store = Store::new(&engine, ());
    let (memory, grow, _) = instantiate(&engine, &mut store, &own_memory_module(1));
    let mut left = Vec::new();
    for pages in 1..MOVING_PAGES {
        let before = memory.data_ptr(&store).addr() as u64;
        assert_eq!(grow.call(&mut store, 1).expect("a growth"), pages);
        if memory.data_ptr(&store).addr() as u64 == before {
            continue;
        }
        left.push(before);
        // Read before the next growth, which may map a new reservation where this one was.
        let maps = std::fs::read_to_string(MAPS).expect("the process's map");
        let holding: Vec<&str> = maps
            .lines()
            .filter(|line| (addresses(line).0..addresses(line).1).contains(&before))
            .collect();
        assert_eq!(
            holding,
            Vec::<&str>::new(),
            "mappings at {before:#x}, moved from"
        );
    }
    assert_eq!(
        left.len(),
        MOVES_TO_THREE_PAGES,
        "the moves, from {left:x?}"
    );
}
