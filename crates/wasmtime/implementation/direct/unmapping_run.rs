//! A dropped host memory's whole reservation, as the process's own map shows it, alone in its binary so no test maps meanwhile.
#![cfg(target_os = "linux")]

use std::os::fd::AsFd;

use rustix::fs::{MemfdFlags, SealFlags};
use wcontainers_wasmtime::Wasmtime;
use wcontainers_wasmtime_direct::DirectWasmtime;

/// The name of the test's memory file, which the process's map shows beside its mapping.
const FILE_NAME: &str = "a host memory whose guard is unmapped when dropped";
/// The process's map of its own addresses, one line for each mapping.
///
/// <https://man7.org/linux/man-pages/man5/proc_pid_maps.5.html>
const MAPS: &str = "/proc/self/maps";
/// A mapping's permissions in [`MAPS`] when it allows nothing and is private, as a reservation's guard is.
const PRIVATE_NOTHING: &str = "---p";
/// The host pages of the test's memory and of its guard, which differ so that a guard of the length shows.
const LENGTH_PAGES: usize = 2;
const GUARD_PAGES: usize = LENGTH_PAGES + 1;

/// Returns the start, the end and the permissions of a line of the process's map.
fn mapping(line: &str) -> (u64, u64, &str) {
    let mut fields = line.split_whitespace();
    let range = fields.next().expect("a mapping's addresses");
    let permissions = fields.next().expect("a mapping's permissions");
    let (start, end) = range.split_once('-').expect("a start and an end");
    let parse = |address| u64::from_str_radix(address, 16).expect("a hexadecimal address");
    (parse(start), parse(end), permissions)
}

/// Returns the lines of the process's map that allow nothing and hold an address of the range.
fn private_nothing_in(range: std::ops::Range<u64>) -> Vec<String> {
    std::fs::read_to_string(MAPS)
        .expect("the process's map")
        .lines()
        .filter(|line| {
            let (start, end, permissions) = mapping(line);
            start < range.end && range.start < end && permissions == PRIVATE_NOTHING
        })
        .map(str::to_owned)
        .collect()
}

#[test]
fn guard_is_unmapped_with_the_memory() {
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
    let (base, end, _) = mapping(
        maps.lines()
            .find(|line| line.contains(FILE_NAME))
            .expect("the memory's mapping"),
    );
    assert_eq!(end - base, length as u64, "the memory's mapping");
    let guard_range = end..end + guard as u64;
    let guards = private_nothing_in(guard_range.clone());
    assert!(
        guards.iter().any(|line| {
            let (start, end, _) = mapping(line);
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
