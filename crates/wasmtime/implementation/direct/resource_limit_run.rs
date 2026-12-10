//! Growths and memories the kernel refuses under the process's resource limits, as `memory.grow` and instances report.
//!
//! A limit holds for the whole process, so this binary has one test, which no other test runs beside.
//!
//! Each limit leaves room for one host page less than the step it refuses takes, so any step that takes less (a smaller
//! guard, a smaller length, fewer bytes opened, no guard) would fit where the right one is refused. Every memory has a
//! guard of many pages, so even a fraction of it is many pages.
#![cfg(target_os = "linux")]

use std::os::fd::AsFd;

use rustix::fs::{MemfdFlags, SealFlags};
use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
use wasmtime::{Engine, Instance, Memory, Module, Store, Trap, TypedFunc};
use wcontainers_wasmtime::{Errno, Wasmtime};
use wcontainers_wasmtime_direct::DirectWasmtime;

mod memory_grow;
mod own_memory;

use memory_grow::GROW_FAILED;
use own_memory::{WEBASSEMBLY_PAGE_BYTES, guarded_engine, instantiate, own_memory_module};

/// The process's status, which holds the bytes its private writable mappings and its whole address space take.
///
/// <https://man7.org/linux/man-pages/man5/proc_pid_status.5.html>
const STATUS: &str = "/proc/self/status";
/// The line of [`STATUS`] that gives the bytes the data limit counts: private writable mappings.
const DATA_KEY: &str = "VmData:";
/// The line of [`STATUS`] that gives the bytes the address space limit counts: every mapping.
const ADDRESS_SPACE_KEY: &str = "VmSize:";
/// The bytes of the unit that [`STATUS`] gives its sizes in, a kibibyte.
const STATUS_UNIT_BYTES: u64 = 1 << 10;
/// The guard of every memory here, in pages: many, so that a quarter or a half of it is many pages too.
const GUARD_PAGES: u64 = 64;
/// The reservation, in pages, of the memories whose making the address space limit refuses.
const MADE_RESERVED_PAGES: u64 = 64;
/// The pages and the reservation of the memory whose opening the data limit refuses when it is made.
const MADE_OPENED_PAGES: u64 = 4;
const MADE_OPENED_RESERVED_PAGES: u64 = 8;
/// The pages the empty memory grows by, from none reserved, in a move whose opening the data limit refuses.
const EMPTY_GROWN_PAGES: u64 = 1;
/// The byte written at the start of each memory before a refused growth, which must still be there after it.
const MARK: u8 = 0xa5;

/// A limit on one of the process's resources, the bytes it takes now and some more, lifted when dropped.
struct Limited {
    resource: Resource,
    before: Rlimit,
}

impl Limited {
    /// Lets the resource take one host page less than `needed` bytes more than it takes now.
    fn short_of(resource: Resource, needed: u64) -> Limited {
        let before = getrlimit(resource);
        let key = match resource {
            Resource::Data => DATA_KEY,
            Resource::As => ADDRESS_SPACE_KEY,
            other => panic!("no line of the status for {other:?}"),
        };
        let current = Some(taken(key) + needed - rustix::param::page_size() as u64);
        setrlimit(
            resource,
            Rlimit {
                current,
                maximum: before.maximum,
            },
        )
        .expect("a lower limit");
        Limited { resource, before }
    }
}

impl Drop for Limited {
    fn drop(&mut self) {
        setrlimit(self.resource, self.before).expect("the limit as it was");
    }
}

/// Returns the bytes the line of the process's status gives.
fn taken(key: &str) -> u64 {
    let status = std::fs::read_to_string(STATUS).expect("the process's status");
    let line = status
        .lines()
        .find(|line| line.starts_with(key))
        .expect("the line of the status");
    let units: u64 = line
        .split_whitespace()
        .nth(1)
        .expect("a size")
        .parse()
        .expect("a count");
    units * STATUS_UNIT_BYTES
}

/// Returns the bytes of the pages.
fn bytes_of(pages: u64) -> u64 {
    pages * WEBASSEMBLY_PAGE_BYTES
}

/// A growth the limit refuses, of a memory with the guard of [`GUARD_PAGES`], moving or not.
struct Refused {
    /// What the row tests.
    name: &'static str,
    resource: Resource,
    may_move: bool,
    start_pages: u64,
    reserved_pages: u64,
    grown_pages: u64,
    /// The bytes the refused step takes more than the process takes just before the growth.
    needed: u64,
}

/// A memory of an instance with its `memory.grow` and its load of a byte.
struct Made {
    store: Store<()>,
    memory: Memory,
    grow: TypedFunc<u64, u64>,
    load: TypedFunc<u64, u32>,
}

/// Returns an engine reserving the pages with the guard of [`GUARD_PAGES`], letting its memories move or not.
fn engine(wasmtime: &DirectWasmtime, reserved_pages: u64, may_move: bool) -> Engine {
    guarded_engine(
        wasmtime,
        bytes_of(reserved_pages),
        bytes_of(GUARD_PAGES),
        may_move,
    )
}

/// Returns an instance of a memory of the pages with no maximum on an engine reserving the pages, moving or not.
fn made(wasmtime: &DirectWasmtime, row: &Refused) -> Made {
    let engine = engine(wasmtime, row.reserved_pages, row.may_move);
    let mut store = Store::new(&engine, ());
    let (memory, grow, load) =
        instantiate(&engine, &mut store, &own_memory_module(row.start_pages));
    Made {
        store,
        memory,
        grow,
        load,
    }
}

/// What a memory shows: its size in pages, its first byte, and the trap of a load of the byte just past its size.
fn seen(made: &mut Made) -> (u64, u8, Option<Trap>) {
    let size = made.memory.data_size(&made.store) as u64;
    let mut first = [u8::MAX];
    made.memory
        .read(&made.store, usize::MIN, &mut first)
        .expect("a read");
    let past = made
        .load
        .call(&mut made.store, size - WEBASSEMBLY_PAGE_BYTES)
        .err()
        .map(|error| *error.downcast_ref::<Trap>().expect("a trap"));
    (size / WEBASSEMBLY_PAGE_BYTES, first[0], past)
}

/// Returns whether the instance of the module is refused one host page short of the bytes needed, then made once lifted.
///
/// A store and an instance are made first and dropped, so what the allocator keeps of them is not taken from the room.
fn instance_refused(
    engine: &Engine,
    module: &Module,
    resource: Resource,
    needed: u64,
) -> (bool, bool) {
    let mut first = Store::new(engine, ());
    Instance::new(&mut first, module, &[]).expect("an instance before the limit");
    drop(first);
    let mut store = Store::new(engine, ());
    let limited = Limited::short_of(resource, needed);
    let refused = Instance::new(&mut store, module, &[]).is_err();
    drop(limited);
    (refused, Instance::new(&mut store, module, &[]).is_ok())
}

/// A growth the kernel refuses gives -1 and leaves the size, the bytes and the trap past the size as they were.
///
/// This holds wherever the refusal falls, and the memory stays where it was: it moves only when it grows. A module whose memory the kernel refuses to open or to reserve with its guard
/// is not instantiated, and a host memory whose reservation and guard it refuses is not made, with the kernel's `ENOMEM`
/// (<https://man7.org/linux/man-pages/man2/mmap.2.html>). Once the limit is lifted, the same growth gives the size
/// before, and the same instance and host memory are made.
///
/// The data limit counts private writable bytes, which a memory's growth opens; the address space limit counts every
/// mapping, which a move reserves. A move reserves twice the length, or the size asked when that is more, and the
/// guard, then opens the size asked there while the old reservation stays open. <https://man7.org/linux/man-pages/man2/setrlimit.2.html>
/// <https://webassembly.github.io/spec/core/exec/instructions.html#xref-syntax-instructions-syntax-instr-memory-mathsf-memory-grow>
/// <https://webassembly.github.io/spec/core/exec/instructions.html#memory-instructions>
#[test]
fn growth_the_kernel_refuses_gives_minus_one_and_changes_nothing() {
    let wasmtime = DirectWasmtime::default();
    let guard = bytes_of(GUARD_PAGES);
    // First, a move of an empty memory whose opening is refused: it copies no byte, so its answer and its size are read
    // before any byte is reached.
    let empty = Refused {
        name: "a move of an empty memory from no reservation: opening the size asked in the new reservation",
        resource: Resource::Data,
        may_move: true,
        start_pages: u64::MIN,
        reserved_pages: u64::MIN,
        grown_pages: EMPTY_GROWN_PAGES,
        needed: bytes_of(EMPTY_GROWN_PAGES),
    };
    let mut made_empty = made(&wasmtime, &empty);
    assert_eq!(
        made_empty
            .grow
            .call(&mut made_empty.store, u64::MIN)
            .expect("a call"),
        u64::MIN,
        "memory.grow of no pages gives the size: {}",
        empty.name
    );
    let limited = Limited::short_of(empty.resource, empty.needed);
    let refused = made_empty
        .grow
        .call(&mut made_empty.store, empty.grown_pages)
        .expect("a call");
    drop(limited);
    // Checked before the growth lifted, which copies the size the refused growth set out of the old reservation.
    assert_eq!(
        (
            refused,
            made_empty.memory.data_size(&made_empty.store) as u64
        ),
        (GROW_FAILED, u64::MIN),
        "the refused growth and the size after it: {}",
        empty.name
    );
    let lifted = made_empty
        .grow
        .call(&mut made_empty.store, empty.grown_pages)
        .expect("a call");
    assert_eq!(
        (
            lifted,
            made_empty.memory.data_size(&made_empty.store) as u64
        ),
        (u64::MIN, bytes_of(EMPTY_GROWN_PAGES)),
        "the same growth lifted and the size after it: {}",
        empty.name
    );
    drop(made_empty);
    let rows = [
        Refused {
            name: "in place, a memory that may not move: opening the pages grown",
            resource: Resource::Data,
            may_move: false,
            start_pages: 2,
            reserved_pages: 8,
            grown_pages: 4,
            needed: bytes_of(4),
        },
        Refused {
            name: "in place, a memory that may move: opening the pages grown",
            resource: Resource::Data,
            may_move: true,
            start_pages: 2,
            reserved_pages: 8,
            grown_pages: 4,
            needed: bytes_of(4),
        },
        Refused {
            name: "a move from a full reservation: opening the size asked in the new reservation",
            resource: Resource::Data,
            may_move: true,
            start_pages: 1,
            reserved_pages: 1,
            grown_pages: 3,
            needed: bytes_of(4),
        },
        Refused {
            name: "a move from below the reservation: opening the size asked in the new reservation",
            resource: Resource::Data,
            may_move: true,
            start_pages: 2,
            reserved_pages: 4,
            grown_pages: 4,
            needed: bytes_of(6),
        },
        Refused {
            name: "a move from a full reservation: reserving twice the length and the guard",
            resource: Resource::As,
            may_move: true,
            start_pages: 1,
            reserved_pages: 1,
            grown_pages: 1,
            needed: bytes_of(2) + guard,
        },
        Refused {
            name: "a move from below the reservation: reserving twice the length and the guard",
            resource: Resource::As,
            may_move: true,
            start_pages: 1,
            reserved_pages: 4,
            grown_pages: 4,
            needed: bytes_of(8) + guard,
        },
    ];
    // For each row: whether the memory stayed and what it shows after the refused growth, then the same growth lifted.
    let observed: Vec<_> = rows
        .iter()
        .map(|row| {
            let mut made = made(&wasmtime, row);
            made.memory
                .write(&mut made.store, usize::MIN, &[MARK])
                .expect("a write");
            // A thread's first call maps wasmtime's signal stack, so one runs before the limit: a growth of no pages.
            assert_eq!(
                made.grow.call(&mut made.store, u64::MIN).expect("a call"),
                row.start_pages,
                "memory.grow of no pages gives the size: {}",
                row.name
            );
            let base = made.memory.data_ptr(&made.store).addr();
            let limited = Limited::short_of(row.resource, row.needed);
            let refused = made
                .grow
                .call(&mut made.store, row.grown_pages)
                .expect("a call");
            drop(limited);
            // Checked before any load, which a size the growth set past the reservation would let reach unmapped bytes.
            assert_eq!(
                (refused, made.memory.data_size(&made.store) as u64),
                (GROW_FAILED, bytes_of(row.start_pages)),
                "the refused growth and the size after it: {}",
                row.name
            );
            let kept_in_place = made.memory.data_ptr(&made.store).addr() == base;
            let after_refused = seen(&mut made);
            let lifted = made
                .grow
                .call(&mut made.store, row.grown_pages)
                .expect("a call");
            (
                row.name,
                kept_in_place,
                after_refused,
                lifted,
                seen(&mut made),
            )
        })
        .collect();
    let expected: Vec<_> = rows
        .iter()
        .map(|row| {
            (
                row.name,
                true,
                (row.start_pages, MARK, Some(Trap::MemoryOutOfBounds)),
                row.start_pages,
                (
                    row.start_pages + row.grown_pages,
                    MARK,
                    Some(Trap::MemoryOutOfBounds),
                ),
            )
        })
        .collect();
    assert_eq!(
        observed, expected,
        "for each row: whether the memory stayed in place and what it shows after the refused growth, then the same \
         growth lifted and what the memory shows"
    );
    // A memory of its own the kernel refuses to open, and one whose reservation and guard it refuses.
    let opened = engine(&wasmtime, MADE_OPENED_RESERVED_PAGES, true);
    let opened_module =
        Module::new(&opened, own_memory_module(MADE_OPENED_PAGES)).expect("a module");
    let reserved = engine(&wasmtime, MADE_RESERVED_PAGES, true);
    let reserved_module = Module::new(&reserved, own_memory_module(1)).expect("a module");
    assert_eq!(
        [
            instance_refused(
                &opened,
                &opened_module,
                Resource::Data,
                bytes_of(MADE_OPENED_PAGES)
            ),
            instance_refused(
                &reserved,
                &reserved_module,
                Resource::As,
                bytes_of(MADE_RESERVED_PAGES) + guard
            ),
        ],
        [(true, true); 2],
        "an instance whose memory the kernel refuses to open, then to reserve with its guard: refused, then made lifted"
    );
    // A host memory whose reservation and guard the address space limit refuses.
    let length = bytes_of(MADE_RESERVED_PAGES);
    let file = rustix::fs::memfd_create(
        "a host memory the limit refuses",
        MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING,
    )
    .expect("a memory file");
    rustix::fs::ftruncate(&file, length).expect("the file's length");
    rustix::fs::fcntl_add_seals(&file, SealFlags::SHRINK).expect("the file's seal");
    let (length_bytes, guard_bytes) = (
        usize::try_from(length).expect("a length fits"),
        usize::try_from(guard).expect("a guard fits"),
    );
    let limited = Limited::short_of(Resource::As, length + guard);
    let refused = wasmtime
        .new_host_memory(file.as_fd(), length_bytes, guard_bytes)
        .err();
    drop(limited);
    assert_eq!(
        refused,
        Some(Errno::NOMEM),
        "a host memory whose reservation and guard the kernel refuses"
    );
    assert!(
        wasmtime
            .new_host_memory(file.as_fd(), length_bytes, guard_bytes)
            .is_ok(),
        "the host memory once the limit is lifted"
    );
}
