//! The reservations under host memories and the engine's own memories, as the process's own map shows them and as they grow.
#![cfg(target_os = "linux")]

use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::path::Path;
use std::time::{Duration, Instant};

use rustix::fs::{MemfdFlags, Mode, OFlags, SealFlags};
use wasmtime::{Config, Engine, Instance, Store, TypedFunc};
use wcontainers_volatile_bytes::VolatileBytes;
use wcontainers_wasmtime::{Errno, Wasmtime};
use wcontainers_wasmtime_direct::DirectWasmtime;

mod memory_grow;
mod own_memory;
mod process_map;

use memory_grow::GROW_FAILED;
use own_memory::{
    GROW_EXPORT, OWN_MEMORY_EXPORT, WEBASSEMBLY_PAGE_BYTES, bounded_memory_module, guarded_engine,
    instantiate, own_memory_module,
};
use process_map::{MAPS, PRIVATE_NOTHING, addresses, alone, permissions};

/// The name of the unmapping test's memory file, which the process's map shows beside each mapping of it.
const FILE_NAME: &str = "a host memory unmapped when dropped";
/// The name of the flags test's memory file, which no other test's map line holds.
const FLAGS_FILE_NAME: &str = "a host memory whose guard is read";
/// The process's map with each mapping's details, among them its flags.
///
/// <https://man7.org/linux/man-pages/man5/proc_pid_smaps.5.html>
const SMAPS: &str = "/proc/self/smaps";
/// The start of the line of a mapping's flags in [`SMAPS`].
const FLAGS_KEY: &str = "VmFlags:";
/// A mapping's permissions in [`MAPS`] when it is readable and writable and private.
const PRIVATE_READ_WRITE: &str = "rw-p";
/// A mapping's permissions in [`MAPS`] when it is readable and writable and shared.
const SHARED_READ_WRITE: &str = "rw-s";
/// The name of the permissions test's memory file.
const PERMISSIONS_FILE_NAME: &str = "a host memory whose permissions are read";
/// The name of the refused mapping test's memory file.
const REFUSED_FILE_NAME: &str = "a host memory over which a mapping is refused";
/// The host pages of the refused mapping test's memory, so that its page in the middle has a page on each side.
const REFUSED_PAGES: usize = 3;
/// The folder whose entries open this process's descriptors again, each by its number.
///
/// <https://man7.org/linux/man-pages/man5/proc_pid_fd.5.html>
const OWN_DESCRIPTORS: &str = "/proc/self/fd";
/// The name of the overflow test's memory file.
const OVERFLOW_FILE_NAME: &str = "a host memory whose guard passes the address space";
/// The flag of a mapping that reserves no swap space, which `MAP_NORESERVE` gives.
const NO_SWAP_RESERVED: &str = "nr";
/// The pages the moving test grows its memory to, one at a time from one.
const MOVING_PAGES: u64 = 9;
/// The moves growing one page at a time from one reserved to [`MOVING_PAGES`]: doubling, at 2, 3, 5 and 9 pages.
const MOVES_TO_NINE_PAGES: usize = 4;
/// The capacity of the moving test's memory after its last move, twice the 8 pages before it.
const MOVED_CAPACITY_PAGES: u64 = 16;
/// The pages the cost test grows its memories to, one at a time from one: a GiB.
const COST_PAGES: u64 = 1 << 14;
/// The timed runs of the cost test; the fastest is reported, as the one least disturbed by other work on the machine.
const COST_RUNS: usize = 5;

/// Returns a memory file of the length that cannot shrink.
fn sealed_file(name: &str, length: usize) -> OwnedFd {
    let file = rustix::fs::memfd_create(name, MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING)
        .expect("a memory file");
    rustix::fs::ftruncate(&file, length as u64).expect("the file's length");
    rustix::fs::fcntl_add_seals(&file, SealFlags::SHRINK).expect("the file's seal");
    file
}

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
    let _alone = alone();
    let page = rustix::param::page_size();
    let length = 2 * page;
    let file = sealed_file(FILE_NAME, length);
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

/// The guard after a host memory is the rest of its reservation: private, allowing nothing, reserving no swap.
#[test]
fn guard_is_private_and_reserves_no_swap() {
    let _alone = alone();
    let page = rustix::param::page_size();
    let length = 2 * page;
    let file = sealed_file(FLAGS_FILE_NAME, length);
    let wasmtime = DirectWasmtime::default();
    let memory = wasmtime
        .new_host_memory(file.as_fd(), length, page)
        .expect("a host memory");
    let smaps = std::fs::read_to_string(SMAPS).expect("the process's detailed map");
    let lines: Vec<&str> = smaps.lines().collect();
    let file_line = lines
        .iter()
        .find(|line| line.contains(FLAGS_FILE_NAME))
        .expect("the memory's mapping");
    let (_, file_end) = addresses(file_line);
    let guard_at = lines
        .iter()
        .position(|line| {
            line.split_once('-')
                .and_then(|(start, _)| u64::from_str_radix(start, 16).ok())
                == Some(file_end)
        })
        .expect("a mapping right after the memory");
    let guard_line = lines[guard_at];
    assert_eq!(
        permissions(guard_line),
        Some(PRIVATE_NOTHING),
        "the guard's permissions: {guard_line}"
    );
    let flags = lines[guard_at + 1..]
        .iter()
        .find_map(|line| line.strip_prefix(FLAGS_KEY))
        .expect("the guard's flags");
    assert!(
        flags
            .split_whitespace()
            .any(|flag| flag == NO_SWAP_RESERVED),
        "the guard's flags: {flags}"
    );
    drop(memory);
}

/// A host memory's bytes, and a file mapped over them, are readable, writable and shared with the file.
#[test]
fn host_memory_is_readable_writable_and_shared() {
    let _alone = alone();
    let page = rustix::param::page_size();
    let length = 2 * page;
    let file = sealed_file(PERMISSIONS_FILE_NAME, length);
    let wasmtime = DirectWasmtime::default();
    let memory = wasmtime
        .new_host_memory(file.as_fd(), length, page)
        .expect("a host memory");
    let addresses = page as u64..length as u64;
    assert_eq!(
        wasmtime.map_file(&memory, addresses, file.as_fd(), u64::MIN),
        Ok(())
    );
    let maps = std::fs::read_to_string(MAPS).expect("the process's map");
    let permissions: Vec<&str> = maps
        .lines()
        .filter(|line| line.contains(PERMISSIONS_FILE_NAME))
        .filter_map(permissions)
        .collect();
    assert_eq!(
        permissions,
        [SHARED_READ_WRITE, SHARED_READ_WRITE],
        "the permissions of the memory's mapping and of the file mapped over it"
    );
    drop(memory);
}

/// A file mapping the kernel refuses, of a file open only for reading, leaves the memory's map as it was.
///
/// The memory stays one readable, writable and shared mapping of its file, so no byte of it faults. The map is read, not
/// the bytes, so that a page left inaccessible shows as a failure here rather than as a fault.
/// <https://man7.org/linux/man-pages/man2/mmap.2.html> (`EACCES`)
#[test]
fn refused_file_mapping_leaves_the_map_as_it_was() {
    let _alone = alone();
    let page = rustix::param::page_size();
    let length = REFUSED_PAGES * page;
    let file = sealed_file(REFUSED_FILE_NAME, length);
    let wasmtime = DirectWasmtime::default();
    let memory = wasmtime
        .new_host_memory(file.as_fd(), length, page)
        .expect("a host memory");
    let lines_of_the_file = || -> Vec<String> {
        std::fs::read_to_string(MAPS)
            .expect("the process's map")
            .lines()
            .filter(|line| line.contains(REFUSED_FILE_NAME))
            .map(str::to_owned)
            .collect()
    };
    let before = lines_of_the_file();
    let spans: Vec<(u64, Option<&str>)> = before
        .iter()
        .map(|line| {
            let (start, end) = addresses(line);
            (end - start, permissions(line))
        })
        .collect();
    assert_eq!(
        spans,
        [(length as u64, Some(SHARED_READ_WRITE))],
        "the memory's mapping before the refused one"
    );
    let path = Path::new(OWN_DESCRIPTORS).join(file.as_raw_fd().to_string());
    let read_only = rustix::fs::open(path, OFlags::RDONLY | OFlags::CLOEXEC, Mode::empty())
        .expect("the file opened again for reading");
    assert_eq!(
        wasmtime.map_file(
            &memory,
            page as u64..2 * page as u64,
            read_only.as_fd(),
            page as u64
        ),
        Err(Errno::ACCESS),
        "the middle page of a file open only for reading"
    );
    assert_eq!(
        lines_of_the_file(),
        before,
        "the memory's mapping after the refused one"
    );
    drop(memory);
}

/// A guard that would take the reservation past the end of the address space is refused.
#[test]
fn guard_past_the_address_space_is_refused() {
    let _alone = alone();
    let page = rustix::param::page_size();
    let length = 2 * page;
    let file = sealed_file(OVERFLOW_FILE_NAME, length);
    let wasmtime = DirectWasmtime::default();
    let last_whole_pages = usize::MAX - (page - 1);
    assert_eq!(
        wasmtime
            .new_host_memory(file.as_fd(), length, last_whole_pages)
            .err(),
        Some(Errno::INVAL),
        "a guard of {last_whole_pages:#x} after {length:#x} bytes"
    );
}

/// Returns an engine that takes its memories from the value, reserving one WebAssembly page and a guard of one.
fn own_memory_engine(wasmtime: &DirectWasmtime) -> Engine {
    guarded_engine(
        wasmtime,
        WEBASSEMBLY_PAGE_BYTES,
        WEBASSEMBLY_PAGE_BYTES,
        true,
    )
}

/// The offset of the last byte of the page.
fn last_byte_of(page: u64) -> usize {
    usize::try_from((page + 1) * WEBASSEMBLY_PAGE_BYTES - 1).expect("an offset fits")
}

/// The byte the moving test writes at the end of the page, a different one for each page.
fn mark_of(page: u64) -> u8 {
    u8::try_from(page + 1).expect("a mark fits")
}

/// A memory the engine makes for itself and lets move grows past its reservation as `memory.grow` says, keeping its bytes.
///
/// Each growth gives the size before, new pages hold zeros, and every byte written before a move is still there after it.
///
/// <https://webassembly.github.io/spec/core/exec/instructions.html#xref-syntax-instructions-syntax-instr-memory-mathsf-memory-grow>
#[test]
fn own_memory_that_may_move_grows_past_its_reservation_keeping_its_bytes() {
    let _alone = alone();
    let wasmtime = DirectWasmtime::default();
    let engine = own_memory_engine(&wasmtime);
    let mut store = Store::new(&engine, ());
    let (memory, grow, _) = instantiate(&engine, &mut store, &own_memory_module(1));
    let mut bases = vec![memory.data_ptr(&store).addr()];
    memory
        .write(&mut store, last_byte_of(u64::MIN), &[mark_of(u64::MIN)])
        .expect("a write of the first page");
    for pages in 1..MOVING_PAGES {
        assert_eq!(
            grow.call(&mut store, 1).expect("a growth"),
            pages,
            "memory.grow gives the size before"
        );
        assert_eq!(
            memory.data_size(&store) as u64,
            (pages + 1) * WEBASSEMBLY_PAGE_BYTES,
            "the size after a growth to {} pages",
            pages + 1
        );
        let mut byte = [u8::MAX];
        memory
            .read(&store, last_byte_of(pages), &mut byte)
            .expect("a read of the new page");
        assert_eq!(byte, [u8::MIN], "the new page {pages} holds zeros");
        memory
            .write(&mut store, last_byte_of(pages), &[mark_of(pages)])
            .expect("a write of the new page");
        let base = memory.data_ptr(&store).addr();
        if bases.last() != Some(&base) {
            bases.push(base);
        }
    }
    for page in u64::MIN..MOVING_PAGES {
        let mut byte = [u8::MIN];
        memory
            .read(&store, last_byte_of(page), &mut byte)
            .expect("a read of a page");
        assert_eq!(byte, [mark_of(page)], "the byte written to page {page}");
    }
    assert_eq!(
        bases.len() - 1,
        MOVES_TO_NINE_PAGES,
        "the moves, at bases {bases:x?}"
    );
    // The last move took twice the 8 pages before it, then the engine's guard of one page.
    let base = memory.data_ptr(&store).addr() as u64;
    let opened_end = base + MOVING_PAGES * WEBASSEMBLY_PAGE_BYTES;
    let maps = std::fs::read_to_string(MAPS).expect("the process's map");
    let closed = maps
        .lines()
        .find(|line| addresses(line).0 == opened_end)
        .expect("a mapping right after the opened pages");
    assert_eq!(
        (permissions(closed), addresses(closed).1),
        (
            Some(PRIVATE_NOTHING),
            base + MOVED_CAPACITY_PAGES * WEBASSEMBLY_PAGE_BYTES + WEBASSEMBLY_PAGE_BYTES
        ),
        "the closed part after the last move: {closed}"
    );
}

/// A memory the engine makes for itself and lets move grows by many pages at once from any size, as `memory.grow` says.
///
/// Each row is the pages at first, the engine's reservation, and the pages grown by. The growth gives the size before,
/// the new pages hold zeros, the bytes of the pages before are kept, and the memory moves only when it grows past its
/// reservation. The rows start below the reservation and grow past it, to it, or inside it, and start at it and grow
/// past it.
///
/// <https://webassembly.github.io/spec/core/exec/instructions.html#xref-syntax-instructions-syntax-instr-memory-mathsf-memory-grow>
#[test]
fn own_memory_that_may_move_grows_by_many_pages_from_any_size() {
    let _alone = alone();
    let wasmtime = DirectWasmtime::default();
    for (first, reserved, grown) in [
        (1, 4, 4),
        (2, 4, 3),
        (1, 2, 8),
        (1, 4, 3),
        (2, 4, 1),
        (3, 3, 2),
    ] {
        let row = format!("{first} pages reserving {reserved}, grown by {grown}");
        let engine = guarded_engine(
            &wasmtime,
            reserved * WEBASSEMBLY_PAGE_BYTES,
            WEBASSEMBLY_PAGE_BYTES,
            true,
        );
        let mut store = Store::new(&engine, ());
        let (memory, grow, load) = instantiate(&engine, &mut store, &own_memory_module(first));
        for page in u64::MIN..first {
            memory
                .write(&mut store, last_byte_of(page), &[mark_of(page)])
                .expect("a write of a page");
        }
        let base = memory.data_ptr(&store).addr();
        assert_eq!(
            grow.call(&mut store, grown).expect("a growth"),
            first,
            "memory.grow gives the size before: {row}"
        );
        // The guest loads the last byte of each new page before the host reads any, so a closed page is a trap here.
        let loads: Vec<Option<u32>> = (first..first + grown)
            .map(|page| {
                let address = last_byte_of(page) as u64 - WEBASSEMBLY_PAGE_BYTES;
                load.call(&mut store, address).ok()
            })
            .collect();
        let zeros = (first..first + grown).map(|_| Some(u32::from(u8::MIN)));
        assert_eq!(
            loads,
            zeros.collect::<Vec<_>>(),
            "the guest's load of the last byte of each new page: {row}"
        );
        let mut bytes = Vec::new();
        for page in u64::MIN..first + grown {
            let mut byte = [u8::MAX];
            memory
                .read(&store, last_byte_of(page), &mut byte)
                .expect("a read of a page");
            bytes.push(byte[0]);
        }
        let expected: Vec<u8> = (u64::MIN..first + grown)
            .map(|page| if page < first { mark_of(page) } else { u8::MIN })
            .collect();
        assert_eq!(
            (
                memory.data_size(&store) as u64 / WEBASSEMBLY_PAGE_BYTES,
                bytes,
                memory.data_ptr(&store).addr() != base
            ),
            (first + grown, expected, first + grown > reserved),
            "the pages, the last byte of each and whether it moved: {row}"
        );
    }
}

/// A memory the engine makes for itself and lets move refuses a growth past its type's maximum, and takes one to it.
#[test]
fn own_memory_that_may_move_grows_up_to_its_maximum() {
    let _alone = alone();
    let wasmtime = DirectWasmtime::default();
    let engine = own_memory_engine(&wasmtime);
    let mut store = Store::new(&engine, ());
    let maximum = 3;
    let (memory, grow, _) = instantiate(
        &engine,
        &mut store,
        &bounded_memory_module(1, Some(maximum)),
    );
    assert_eq!(
        grow.call(&mut store, maximum).expect("a growth"),
        GROW_FAILED,
        "memory.grow past the maximum gives -1"
    );
    assert_eq!(
        grow.call(&mut store, maximum - 1).expect("a growth"),
        1,
        "memory.grow to the maximum gives the size before"
    );
    assert_eq!(
        memory.data_size(&store) as u64,
        maximum * WEBASSEMBLY_PAGE_BYTES,
        "the size at the maximum"
    );
}

/// What a growth costs: a memory grown one page at a time to a GiB, reserving it all or one page and moving.
///
/// Every page is written once after its growth, so each move copies bytes the host backs.
#[test]
#[ignore = "a measurement, run alone"]
fn growth_cost() {
    let _alone = alone();
    let wasmtime = DirectWasmtime::default();
    let total = COST_PAGES * WEBASSEMBLY_PAGE_BYTES;
    for (name, reservation) in [("in place", total), ("moving", WEBASSEMBLY_PAGE_BYTES)] {
        let engine = guarded_engine(&wasmtime, reservation, WEBASSEMBLY_PAGE_BYTES, true);
        let mut fastest = Duration::MAX;
        let mut slowest_growth = Duration::ZERO;
        for _ in 0..COST_RUNS {
            let mut store = Store::new(&engine, ());
            let (memory, grow, _) = instantiate(&engine, &mut store, &own_memory_module(1));
            let start = Instant::now();
            let mut slowest = Duration::ZERO;
            for pages in 1..COST_PAGES {
                let before = Instant::now();
                assert_eq!(grow.call(&mut store, 1).expect("a growth"), pages);
                slowest = slowest.max(before.elapsed());
                memory
                    .write(&mut store, last_byte_of(pages), &[u8::MAX])
                    .expect("a write of the new page");
            }
            let took = start.elapsed();
            if took < fastest {
                (fastest, slowest_growth) = (took, slowest);
            }
        }
        println!(
            "GROWTH {name}: {} growths to {total:#x} bytes in {fastest:?}, {:?} each, the slowest {slowest_growth:?}",
            COST_PAGES - 1,
            fastest / u32::try_from(COST_PAGES - 1).expect("a count fits")
        );
    }
}

/// A memory the engine makes for itself but may not move grows only inside the reservation it was made with.
#[test]
fn own_memory_that_may_not_move_grows_only_inside_its_reservation() {
    let _alone = alone();
    let wasmtime = DirectWasmtime::default();
    let engine = guarded_engine(
        &wasmtime,
        WEBASSEMBLY_PAGE_BYTES,
        WEBASSEMBLY_PAGE_BYTES,
        false,
    );
    let mut store = Store::new(&engine, ());
    let module = wasmtime::Module::new(&engine, own_memory_module(1)).expect("a module");
    let instance = Instance::new(&mut store, &module, &[]).expect("an instance");
    let grow: TypedFunc<u64, u64> = instance
        .get_typed_func(&mut store, GROW_EXPORT)
        .expect("grow");
    assert_eq!(
        grow.call(&mut store, 1).expect("a growth"),
        GROW_FAILED,
        "memory.grow past the reservation gives -1"
    );
    let memory = instance
        .get_memory(&mut store, OWN_MEMORY_EXPORT)
        .expect("the memory");
    assert_eq!(
        memory.data_size(&store) as u64,
        WEBASSEMBLY_PAGE_BYTES,
        "the size after a refused growth"
    );
}

/// The inaccessible part of a memory the engine makes for itself is the rest of its reservation, then the engine's guard.
///
/// The minimum, the reservation and the guard all differ, so that a guard of another of them shows.
#[test]
fn own_memory_guard_is_the_engine_guard_after_its_reservation() {
    let _alone = alone();
    let wasmtime = DirectWasmtime::default();
    let reservation = 3 * WEBASSEMBLY_PAGE_BYTES;
    let guard = 2 * WEBASSEMBLY_PAGE_BYTES;
    let mut config = Config::new();
    config
        .wasm_memory64(true)
        .memory_may_move(true)
        .memory_reservation(reservation)
        .memory_guard_size(guard);
    wasmtime.with_host_memory(&mut config);
    let engine = Engine::new(&config).expect("an engine");
    let mut store = Store::new(&engine, ());
    let module = wasmtime::Module::new(&engine, own_memory_module(1)).expect("a module");
    let instance = Instance::new(&mut store, &module, &[]).expect("an instance");
    let memory = instance
        .get_memory(&mut store, OWN_MEMORY_EXPORT)
        .expect("the memory");
    let base = memory.data_ptr(&store).addr() as u64;
    let opened_end = base + WEBASSEMBLY_PAGE_BYTES;
    let maps = std::fs::read_to_string(MAPS).expect("the process's map");
    let opened = maps
        .lines()
        .find(|line| addresses(line).1 == opened_end)
        .expect("a mapping ending after the opened page");
    assert_eq!(
        permissions(opened),
        Some(PRIVATE_READ_WRITE),
        "the opened page's permissions: {opened}"
    );
    let closed = maps
        .lines()
        .find(|line| addresses(line).0 == opened_end)
        .expect("a mapping right after the opened page");
    assert_eq!(
        permissions(closed),
        Some(PRIVATE_NOTHING),
        "the closed part's permissions: {closed}"
    );
    assert_eq!(
        addresses(closed).1,
        base + reservation + guard,
        "the closed part's end: {closed}"
    );
}

/// A memory the engine makes for itself whose minimum passes the engine's reservation is reserved whole.
#[test]
fn own_memory_larger_than_the_reservation_is_made_whole() {
    let _alone = alone();
    let wasmtime = DirectWasmtime::default();
    let engine = own_memory_engine(&wasmtime);
    let mut store = Store::new(&engine, ());
    let pages = 2;
    let module = wasmtime::Module::new(&engine, own_memory_module(pages)).expect("a module");
    let instance = Instance::new(&mut store, &module, &[]).expect("an instance");
    let memory = instance
        .get_memory(&mut store, OWN_MEMORY_EXPORT)
        .expect("the memory");
    let size = pages * WEBASSEMBLY_PAGE_BYTES;
    assert_eq!(memory.data_size(&store) as u64, size, "the memory's size");
    let last = usize::try_from(size).expect("a size fits") - 1;
    let mut byte = [u8::MAX];
    memory
        .read(&store, last, &mut byte)
        .expect("a read of the last byte");
    assert_eq!(byte, [u8::MIN], "a new memory's last byte");
}
