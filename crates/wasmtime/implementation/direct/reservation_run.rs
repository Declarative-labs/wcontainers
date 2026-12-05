//! The reservations under host memories and the engine's own memories, as the process's own map shows them.
#![cfg(target_os = "linux")]

use std::os::fd::{AsFd, OwnedFd};

use rustix::fs::{MemfdFlags, SealFlags};
use wasm_encoder::{
    CodeSection, ExportKind, ExportSection, Function, FunctionSection, MemorySection, TypeSection,
    ValType,
};
use wasmtime::{Config, Engine, Instance, Store, TypedFunc};
use wcontainers_volatile_bytes::VolatileBytes;
use wcontainers_wasmtime::{Errno, Wasmtime};
use wcontainers_wasmtime_direct::DirectWasmtime;

/// The name of the unmapping test's memory file, which the process's map shows beside each mapping of it.
const FILE_NAME: &str = "a host memory unmapped when dropped";
/// The name of the flags test's memory file, which no other test's map line holds.
const FLAGS_FILE_NAME: &str = "a host memory whose guard is read";
/// The process's map of its own addresses, one line for each mapping.
///
/// <https://man7.org/linux/man-pages/man5/proc_pid_maps.5.html>
const MAPS: &str = "/proc/self/maps";
/// The process's map with each mapping's details, among them its flags.
///
/// <https://man7.org/linux/man-pages/man5/proc_pid_smaps.5.html>
const SMAPS: &str = "/proc/self/smaps";
/// The start of the line of a mapping's flags in [`SMAPS`].
const FLAGS_KEY: &str = "VmFlags:";
/// A mapping's permissions in [`MAPS`] when it allows nothing and is private, copied on write.
const PRIVATE_NOTHING: &str = "---p";
/// A mapping's permissions in [`MAPS`] when it is readable and writable and private.
const PRIVATE_READ_WRITE: &str = "rw-p";
/// A mapping's permissions in [`MAPS`] when it is readable and writable and shared.
const SHARED_READ_WRITE: &str = "rw-s";
/// The name of the permissions test's memory file.
const PERMISSIONS_FILE_NAME: &str = "a host memory whose permissions are read";
/// The name of the overflow test's memory file.
const OVERFLOW_FILE_NAME: &str = "a host memory whose guard passes the address space";
/// The flag of a mapping that reserves no swap space, which `MAP_NORESERVE` gives.
const NO_SWAP_RESERVED: &str = "nr";
/// The bytes of a WebAssembly page.
///
/// <https://webassembly.github.io/spec/core/exec/runtime.html#memory-instances>
const WEBASSEMBLY_PAGE_BYTES: u64 = 1 << 16;
/// The name a test module exports its own memory under, and its `memory.grow`.
const OWN_MEMORY_EXPORT: &str = "memory";
const GROW_EXPORT: &str = "grow";
/// The test module's one memory, the first, and its one function and type, the first.
const OWN_MEMORY_INDEX: u32 = u32::MIN;
const GROW_FUNCTION: u32 = u32::MIN;
/// The parameter of `grow`: the pages to grow by.
const PAGES_PARAMETER: u32 = u32::MIN;
/// What `memory.grow` gives when the memory cannot grow: -1.
///
/// <https://webassembly.github.io/spec/core/exec/instructions.html#xref-syntax-instructions-syntax-instr-memory-mathsf-memory-grow>
const GROW_FAILED: u64 = u64::MAX;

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

/// Returns the start and end of a line of the process's map.
fn addresses(line: &str) -> (u64, u64) {
    let range = line
        .split_whitespace()
        .next()
        .expect("a mapping's addresses");
    let (start, end) = range.split_once('-').expect("a start and an end");
    let parse = |address| u64::from_str_radix(address, 16).expect("a hexadecimal address");
    (parse(start), parse(end))
}

#[test]
fn unmapped_when_its_last_holder_drops() {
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
        guard_line.split_whitespace().nth(1),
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
        .filter_map(|line| line.split_whitespace().nth(1))
        .collect();
    assert_eq!(
        permissions,
        [SHARED_READ_WRITE, SHARED_READ_WRITE],
        "the permissions of the memory's mapping and of the file mapped over it"
    );
    drop(memory);
}

/// A guard that would take the reservation past the end of the address space is refused.
#[test]
fn guard_past_the_address_space_is_refused() {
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
    let mut config = Config::new();
    config
        .wasm_memory64(true)
        .memory_may_move(true)
        .memory_reservation(WEBASSEMBLY_PAGE_BYTES)
        .memory_guard_size(WEBASSEMBLY_PAGE_BYTES);
    wasmtime.with_host_memory(&mut config);
    Engine::new(&config).expect("an engine")
}

/// Returns a module that defines a 64-bit memory of the pages with no maximum and exports it and its `memory.grow`.
fn own_memory_module(pages: u64) -> Vec<u8> {
    let mut types = TypeSection::new();
    types.ty().function([ValType::I64], [ValType::I64]);
    let mut functions = FunctionSection::new();
    functions.function(GROW_FUNCTION);
    let mut memories = MemorySection::new();
    memories.memory(wasm_encoder::MemoryType {
        minimum: pages,
        maximum: None,
        memory64: true,
        shared: false,
        page_size_log2: None,
    });
    let mut exports = ExportSection::new();
    exports.export(OWN_MEMORY_EXPORT, ExportKind::Memory, OWN_MEMORY_INDEX);
    exports.export(GROW_EXPORT, ExportKind::Func, GROW_FUNCTION);
    let mut code = CodeSection::new();
    let mut grow = Function::new([]);
    grow.instructions()
        .local_get(PAGES_PARAMETER)
        .memory_grow(OWN_MEMORY_INDEX)
        .end();
    code.function(&grow);
    let mut module = wasm_encoder::Module::new();
    module
        .section(&types)
        .section(&functions)
        .section(&memories)
        .section(&exports)
        .section(&code);
    module.finish()
}

/// A memory the engine makes for itself grows only inside the reservation it was made with.
#[test]
fn own_memory_grows_only_inside_its_reservation() {
    let wasmtime = DirectWasmtime::default();
    let engine = own_memory_engine(&wasmtime);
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
        opened.split_whitespace().nth(1),
        Some(PRIVATE_READ_WRITE),
        "the opened page's permissions: {opened}"
    );
    let closed = maps
        .lines()
        .find(|line| addresses(line).0 == opened_end)
        .expect("a mapping right after the opened page");
    assert_eq!(
        closed.split_whitespace().nth(1),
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
