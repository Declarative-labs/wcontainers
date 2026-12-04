//! A host memory's addresses go back to the host when its last holder drops, as the process's own map shows.
#![cfg(target_os = "linux")]

use std::os::fd::AsFd;

use rustix::fs::{MemfdFlags, SealFlags};
use wcontainers_volatile_bytes::VolatileBytes;
use wcontainers_wasmtime::Wasmtime;
use wcontainers_wasmtime_direct::DirectWasmtime;

/// The name of this test's memory file, which the process's map shows beside each mapping of it.
const FILE_NAME: &str = "a host memory unmapped when dropped";
/// The process's map of its own addresses, one line for each mapping.
///
/// <https://man7.org/linux/man-pages/man5/proc_pid_maps.5.html>
const MAPS: &str = "/proc/self/maps";

/// The mappings of this test's memory file in the process's map.
fn mappings_of_the_file() -> usize {
    std::fs::read_to_string(MAPS)
        .expect("the process's map")
        .lines()
        .filter(|line| line.contains(FILE_NAME))
        .count()
}

#[test]
fn unmapped_when_its_last_holder_drops() {
    let page = rustix::param::page_size();
    let length = 2 * page;
    let file = rustix::fs::memfd_create(FILE_NAME, MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING)
        .expect("a memory file");
    rustix::fs::ftruncate(&file, length as u64).expect("the file's length");
    rustix::fs::fcntl_add_seals(&file, SealFlags::SHRINK).expect("the file's seal");
    let wasmtime = DirectWasmtime::default();
    let memory = wasmtime
        .new_host_memory(file.as_fd(), length, page)
        .expect("a host memory");
    let bytes = wasmtime
        .host_memory_bytes(&memory, u64::MIN..length as u64)
        .expect("the whole length");
    drop(memory);
    assert_eq!(
        mappings_of_the_file(),
        1,
        "the bytes keep the memory mapped"
    );
    assert_eq!(bytes.len(), length as u64);
    drop(bytes);
    assert_eq!(
        mappings_of_the_file(),
        usize::MIN,
        "a mapping of the memory was left"
    );
}
