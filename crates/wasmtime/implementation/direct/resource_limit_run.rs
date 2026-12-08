//! Growths and memories the kernel refuses under the process's resource limits, as `memory.grow` and instances report.
//!
//! A limit holds for the whole process, so this binary has one test, which no other test runs beside.
#![cfg(target_os = "linux")]

use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
use wasmtime::{Instance, Memory, Module, Store, TypedFunc};
use wcontainers_wasmtime_direct::DirectWasmtime;

mod own_memory;

use own_memory::{WEBASSEMBLY_PAGE_BYTES, instantiate, own_memory_module, reserving_engine};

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
/// What `memory.grow` gives when the memory cannot grow: -1.
///
/// <https://webassembly.github.io/spec/core/exec/instructions.html#xref-syntax-instructions-syntax-instr-memory-mathsf-memory-grow>
const GROW_FAILED: u64 = u64::MAX;
/// The pages each test memory starts with.
const START_PAGES: u64 = 1;
/// The reservation of a memory that grows in place: four pages, past every growth here.
const ROOMY_PAGES: u64 = 4;
/// The reservation of a memory that moves when it grows: its one page.
const TIGHT_PAGES: u64 = 1;
/// The byte written at the start of each memory before a refused growth, which must still be there after it.
const MARK: u8 = 0xa5;

/// A limit on one of the process's resources, the bytes it takes now and some more, lifted when dropped.
struct Limited {
    resource: Resource,
    before: Rlimit,
}

impl Limited {
    /// Lets the resource take only `room` bytes more than it takes now.
    fn new(resource: Resource, room: u64) -> Limited {
        let before = getrlimit(resource);
        let key = match resource {
            Resource::Data => DATA_KEY,
            Resource::As => ADDRESS_SPACE_KEY,
            other => panic!("no line of the status for {other:?}"),
        };
        let current = Some(taken(key) + room);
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

/// A growth the limit refuses, of a memory made with the reservation, moving or not.
struct Refused {
    /// What the row tests.
    name: &'static str,
    resource: Resource,
    may_move: bool,
    reserved_pages: u64,
    grown_pages: u64,
    /// The bytes the resource may take more, past what it takes just before the growth.
    room: u64,
}

/// Returns an instance of a memory of [`START_PAGES`] with no maximum on an engine reserving the pages, moving or not.
fn made(
    wasmtime: &DirectWasmtime,
    reserved_pages: u64,
    may_move: bool,
) -> (Store<()>, Memory, TypedFunc<u64, u64>) {
    let engine = reserving_engine(wasmtime, reserved_pages * WEBASSEMBLY_PAGE_BYTES, may_move);
    let mut store = Store::new(&engine, ());
    let (memory, grow) = instantiate(&engine, &mut store, &own_memory_module(START_PAGES));
    (store, memory, grow)
}

/// Returns the size of the memory in pages and its first byte.
fn seen(store: &Store<()>, memory: &Memory) -> (u64, u8) {
    let mut byte = [u8::MIN];
    memory.read(store, usize::MIN, &mut byte).expect("a read");
    (
        memory.data_size(store) as u64 / WEBASSEMBLY_PAGE_BYTES,
        byte[0],
    )
}

/// A growth the kernel refuses gives -1 and leaves the size and bytes as they were, wherever the refusal falls.
///
/// A module whose memory the kernel refuses is not instantiated. Once the limit is lifted, the same growth gives the
/// size before.
///
/// The data limit counts private writable bytes, which a memory's growth opens; the address space limit counts every
/// mapping, which a move reserves. <https://man7.org/linux/man-pages/man2/setrlimit.2.html>
/// <https://webassembly.github.io/spec/core/exec/instructions.html#xref-syntax-instructions-syntax-instr-memory-mathsf-memory-grow>
#[test]
fn growth_the_kernel_refuses_gives_minus_one_and_changes_nothing() {
    let wasmtime = DirectWasmtime::default();
    let half_page = WEBASSEMBLY_PAGE_BYTES / 2;
    let rows = [
        Refused {
            name: "in place, a memory that may not move: opening the pages",
            resource: Resource::Data,
            may_move: false,
            reserved_pages: ROOMY_PAGES,
            grown_pages: 1,
            room: half_page,
        },
        Refused {
            name: "in place, a memory that may move: opening the pages",
            resource: Resource::Data,
            may_move: true,
            reserved_pages: ROOMY_PAGES,
            grown_pages: 1,
            room: half_page,
        },
        Refused {
            name: "a move: opening the bytes copied to the new reservation",
            resource: Resource::Data,
            may_move: true,
            reserved_pages: TIGHT_PAGES,
            grown_pages: 1,
            room: half_page,
        },
        Refused {
            name: "a move: opening the pages grown, after the copy",
            resource: Resource::Data,
            may_move: true,
            reserved_pages: TIGHT_PAGES,
            grown_pages: 2,
            room: WEBASSEMBLY_PAGE_BYTES + half_page,
        },
        Refused {
            name: "a move: reserving the new reservation of two pages and a guard",
            resource: Resource::As,
            may_move: true,
            reserved_pages: TIGHT_PAGES,
            grown_pages: 1,
            room: 2 * WEBASSEMBLY_PAGE_BYTES,
        },
    ];
    // For each row: what the refused growth gives, the size and first byte after it, then the same once lifted.
    let observed: Vec<_> = rows
        .iter()
        .map(|row| {
            let (mut store, memory, grow) = made(&wasmtime, row.reserved_pages, row.may_move);
            memory
                .write(&mut store, usize::MIN, &[MARK])
                .expect("a write");
            // A thread's first call maps wasmtime's signal stack, so one runs before the limit: a growth of no pages.
            assert_eq!(
                grow.call(&mut store, u64::MIN).expect("a call"),
                START_PAGES,
                "memory.grow of no pages gives the size: {}",
                row.name
            );
            let limited = Limited::new(row.resource, row.room);
            let refused = grow.call(&mut store, row.grown_pages).expect("a call");
            drop(limited);
            let after_refused = seen(&store, &memory);
            let lifted = grow.call(&mut store, row.grown_pages).expect("a call");
            (
                row.name,
                refused,
                after_refused,
                lifted,
                seen(&store, &memory),
            )
        })
        .collect();
    let expected: Vec<_> = rows
        .iter()
        .map(|row| {
            (
                row.name,
                GROW_FAILED,
                (START_PAGES, MARK),
                START_PAGES,
                (START_PAGES + row.grown_pages, MARK),
            )
        })
        .collect();
    assert_eq!(
        observed, expected,
        "for each row: the refused growth, the size and first byte, the growth lifted, the size and first byte"
    );
    // A memory of its own the kernel refuses to open: instantiation fails, and is taken once the limit is lifted.
    let engine = reserving_engine(&wasmtime, ROOMY_PAGES * WEBASSEMBLY_PAGE_BYTES, true);
    let module = Module::new(&engine, own_memory_module(START_PAGES)).expect("a module");
    let mut store = Store::new(&engine, ());
    let limited = Limited::new(Resource::Data, half_page);
    let refused = Instance::new(&mut store, &module, &[]).is_err();
    drop(limited);
    assert!(
        refused,
        "an instance whose memory the kernel refuses to open"
    );
    assert!(
        Instance::new(&mut store, &module, &[]).is_ok(),
        "an instance once the limit is lifted"
    );
}
