//! The tests every implementation of wcontainers-wasmtime runs, written against its trait alone.
#![cfg(target_os = "linux")]

use std::ops::Range;
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::path::Path;

use rustix::fs::{MemfdFlags, Mode, OFlags, SealFlags};
use wasm_encoder::{
    CodeSection, EntityType, ExportKind, ExportSection, Function, FunctionSection, ImportSection,
    MemArg, MemArgTarget, MemorySection, TypeSection, ValType,
};
use wasmtime::{Config, Engine, Instance, MemoryType, Store, TypedFunc};
use wcontainers_abi::{Access, SystemCallRequest};
use wcontainers_executor::{
    InterruptResponse, MemoryFaultResponse, SystemCallResponse, TrapHandler,
};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};
use wcontainers_wasmtime::{Errno, Wasmtime};

/// Tuning number: how many host pages each test's files and memories hold.
///
/// <https://github.com/Declarative-labs/wcontainers/blob/executor-wasmtime/docs/status-executor-wasmtime.md#tuning-numbers>
const PAGES: usize = 4;
/// Tuning number: the guard after each test's memories, in host pages.
///
/// <https://github.com/Declarative-labs/wcontainers/blob/executor-wasmtime/docs/status-executor-wasmtime.md#tuning-numbers>
const GUARD_PAGES: usize = 2;
/// A value the tests write and read back: every byte different, so that a byte out of place shows.
const WORD: u64 = u64::from_le_bytes(*b"the_word");
/// The name of each test's memory files, which only debugging shows.
const FILE_NAME: &str = env!("CARGO_PKG_NAME");
/// The import the test module takes its memory from, and the names of its two functions.
const MODULE: &str = "env";
const MEMORY: &str = "memory";
const LOAD: &str = "load";
const STORE: &str = "store";
/// The bytes of a WebAssembly page.
///
/// <https://webassembly.github.io/spec/core/exec/runtime.html#memory-instances>
const WASM_PAGE_BYTES: u64 = 1 << 16;
/// The reservation of the store test's engine: one WebAssembly page.
const STORE_RESERVATION_BYTES: u64 = WASM_PAGE_BYTES;
/// The WebAssembly pages of the store test's memory: all its reservation holds.
const WASM_PAGES: usize = (STORE_RESERVATION_BYTES / WASM_PAGE_BYTES) as usize;
/// One host page: the fewest whole host pages that hold a byte.
const ONE_PAGE: usize = 1;
/// A byte, by which the mappings the tests refuse are not whole host pages.
const MISALIGNMENT: u64 = size_of::<u8>() as u64;
/// The test module's one memory, the first.
const MEMORY_INDEX: u32 = u32::MIN;
/// The test module's types and functions: the load first, then the store.
const LOAD_TYPE: u32 = u32::MIN;
const STORE_TYPE: u32 = LOAD_TYPE + 1;
const LOAD_FUNCTION: u32 = LOAD_TYPE;
const STORE_FUNCTION: u32 = STORE_TYPE;
/// The parameters of the test module's functions: the address, then the value stored.
const ADDRESS_PARAMETER: u32 = u32::MIN;
const VALUE_PARAMETER: u32 = ADDRESS_PARAMETER + 1;
/// The guard after the store test's memory, which its engine is configured with: one WebAssembly page.
const STORE_GUARD_BYTES: u64 = WASM_PAGE_BYTES;
/// The guard after the bounds test's host memory: one WebAssembly page.
const BOUNDED_GUARD_BYTES: u64 = WASM_PAGE_BYTES;
/// The WebAssembly pages of the bounds test's memory and its host memory: one more than its guard holds.
const BOUNDED_PAGES: u64 = BOUNDED_GUARD_BYTES / WASM_PAGE_BYTES + 1;
/// The growth test's memory: its pages at first and the most it grows to, all its host memory holds.
const FIRST_PAGES: u64 = 1;
const GROWN_PAGES: u64 = FIRST_PAGES + 1;
/// The growth test module's two functions and their types: `memory.grow`, then `memory.size`.
const GROW: &str = "grow";
const SIZE: &str = "size";
const GROW_TYPE: u32 = u32::MIN;
const SIZE_TYPE: u32 = GROW_TYPE + 1;
/// The log2 of the smallest page size a memory may declare: one byte.
///
/// <https://github.com/WebAssembly/custom-page-sizes/blob/main/proposals/custom-page-sizes/Overview.md>
const BYTE_PAGE_SIZE_LOG2: u8 = 0;

fn page() -> usize {
    rustix::param::page_size()
}

/// Returns a memory file of the length that cannot shrink.
fn sealed_file(length: usize) -> OwnedFd {
    let file = rustix::fs::memfd_create(FILE_NAME, MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING)
        .expect("a memory file");
    rustix::fs::ftruncate(&file, length as u64).expect("the file's length");
    rustix::fs::fcntl_add_seals(&file, SealFlags::SHRINK).expect("the file's seal");
    file
}

fn read_word<W: Wasmtime>(wasmtime: &W, memory: &W::HostMemory, at: u64) -> u64 {
    let bytes = wasmtime
        .host_memory_bytes(memory, at..at + size_of::<u64>() as u64)
        .expect("offsets inside the memory");
    let mut word = [u8::MIN; size_of::<u64>()];
    assert_eq!(bytes.len(), word.len() as u64, "the bytes lent");
    bytes.read(&mut word);
    u64::from_le_bytes(word)
}

fn write_word<W: Wasmtime>(wasmtime: &W, memory: &W::HostMemory, at: u64, value: u64) {
    let mut bytes = wasmtime
        .host_memory_bytes(memory, at..at + size_of::<u64>() as u64)
        .expect("offsets inside the memory");
    assert_eq!(bytes.len(), size_of::<u64>() as u64, "the bytes lent");
    bytes.write(&value.to_le_bytes());
}

/// Checks that a host memory shows its file's bytes, both ways, and lends nothing past its length or for reversed offsets.
pub fn host_memory_shows_its_file<W: Wasmtime>(wasmtime: W) {
    let length = PAGES * page();
    let file = sealed_file(length);
    let at = page() as u64;
    rustix::io::pwrite(&file, &WORD.to_le_bytes(), at).expect("a write to the file");
    let memory = wasmtime
        .new_host_memory(file.as_fd(), length, GUARD_PAGES * page())
        .expect("a host memory");
    assert_eq!(read_word(&wasmtime, &memory, at), WORD, "the file's bytes");
    write_word(&wasmtime, &memory, at, !WORD);
    let mut word = [u8::MIN; size_of::<u64>()];
    rustix::io::pread(&file, &mut word, at).expect("a read of the file");
    assert_eq!(
        u64::from_le_bytes(word),
        !WORD,
        "the file after a write to the memory"
    );
    let end = length as u64;
    for past in [
        u64::MIN..end + 1,
        end..end + 1,
        end + 1..end + 1,
        end + 1..end + 2,
        u64::MAX - 1..u64::MAX,
        end + 2..end + 1,
    ] {
        assert!(
            wasmtime.host_memory_bytes(&memory, past.clone()).is_none(),
            "bytes at {past:#x?}, past the length, were lent"
        );
    }
    // Each start ends one byte before it: at the first byte, at a page and at the length.
    for start in [MISALIGNMENT, page() as u64, end] {
        assert!(
            wasmtime
                .host_memory_bytes(&memory, start..start - MISALIGNMENT)
                .is_none(),
            "bytes were lent for offsets {start:#x} to one byte before it"
        );
    }
    // Each start lies past the length and ends exactly at it, so the end alone would be taken.
    for start in [end + MISALIGNMENT, end + page() as u64, u64::MAX] {
        assert!(
            wasmtime.host_memory_bytes(&memory, start..end).is_none(),
            "bytes were lent for offsets {start:#x} back to the length"
        );
    }
    let last = wasmtime
        .host_memory_bytes(&memory, end - MISALIGNMENT..end)
        .expect("the last byte");
    assert_eq!(last.len(), MISALIGNMENT, "the last byte alone");
    let at_end = wasmtime
        .host_memory_bytes(&memory, end..end)
        .expect("no bytes at the length");
    assert_eq!(at_end.len(), u64::MIN, "no bytes at the length");
    let at_start = wasmtime
        .host_memory_bytes(&memory, u64::MIN..u64::MIN)
        .expect("no bytes at the start");
    assert_eq!(at_start.len(), u64::MIN, "no bytes at the start");
    let whole = wasmtime
        .host_memory_bytes(&memory, 0..length as u64)
        .expect("the whole length");
    assert_eq!(whole.len(), length as u64, "the whole length's bytes");
    let mut last = [u8::MIN; size_of::<u64>()];
    assert!(
        at + last.len() as u64 <= whole.len(),
        "the offset's bytes lie inside"
    );
    whole.read_at(at, &mut last);
    assert_eq!(u64::from_le_bytes(last), !WORD, "the bytes at the offset");
    let none = wasmtime
        .host_memory_bytes(&memory, at..at)
        .expect("no bytes inside the length");
    assert_eq!(none.len(), u64::MIN, "no bytes");
    // Offsets that end where the guard would, were it at the start, are lent as any inside the length.
    let to_the_guard = (GUARD_PAGES * page()) as u64;
    let lent = wasmtime
        .host_memory_bytes(&memory, at..to_the_guard)
        .expect("offsets inside the length that end at the guard's length");
    assert_eq!(
        lent.len(),
        to_the_guard - at,
        "the bytes up to the guard's length"
    );
    assert!(
        wasmtime
            .host_memory_bytes(&memory, at + size_of::<u64>() as u64..at)
            .is_none(),
        "bytes were lent for offsets that end before they start"
    );
}

/// Checks that a file mapped into two memories shows each one's writes in the other.
pub fn map_file_shares_pages_between_memories<W: Wasmtime>(wasmtime: W) {
    let length = PAGES * page();
    let (first_file, second_file) = (sealed_file(length), sealed_file(length));
    let guard = GUARD_PAGES * page();
    let first = wasmtime
        .new_host_memory(first_file.as_fd(), length, guard)
        .expect("a host memory");
    let second = wasmtime
        .new_host_memory(second_file.as_fd(), length, guard)
        .expect("a host memory");
    let page = page() as u64;
    assert_eq!(
        wasmtime.map_file(&second, 2 * page..2 * page + page, first_file.as_fd(), page),
        Ok(())
    );
    write_word(&wasmtime, &first, page, WORD);
    assert_eq!(
        read_word(&wasmtime, &second, 2 * page),
        WORD,
        "the shared page"
    );
    write_word(&wasmtime, &second, 2 * page, !WORD);
    assert_eq!(
        read_word(&wasmtime, &first, page),
        !WORD,
        "the page after a write through the other"
    );
    assert_eq!(
        read_word(&wasmtime, &second, page),
        0,
        "a page the mapping left alone"
    );
}

/// Checks that every mapping that could leave a page faulting is refused.
pub fn mappings_that_could_fault_are_refused<W: Wasmtime>(wasmtime: W) {
    let length = PAGES * page();
    let guard = GUARD_PAGES * page();
    let unsealed = rustix::fs::memfd_create(FILE_NAME, MemfdFlags::CLOEXEC).expect("a memory file");
    rustix::fs::ftruncate(&unsealed, length as u64).expect("the file's length");
    assert!(
        matches!(
            wasmtime.new_host_memory(unsealed.as_fd(), length, guard),
            Err(Errno::INVAL)
        ),
        "a file that may shrink was mapped"
    );
    let misalignment = MISALIGNMENT as usize;
    for short_by in [page(), misalignment, length] {
        let short = sealed_file(length - short_by);
        assert!(
            matches!(
                wasmtime.new_host_memory(short.as_fd(), length, guard),
                Err(Errno::INVAL)
            ),
            "a file {short_by:#x} bytes shorter than the memory was mapped"
        );
    }
    // Each file holds exactly the length asked, so that only the length or the guard can refuse it.
    for (taken, taken_guard) in [
        (length + misalignment, guard),
        (length - misalignment, guard),
        (length, guard + misalignment),
        (length, guard - misalignment),
        (length + misalignment, guard + misalignment),
        // Off in opposite ways, so that their sum is whole pages.
        (length + misalignment, guard - misalignment),
        (length - misalignment, guard + misalignment),
        // Less than a page, and less than the other.
        (misalignment, guard),
        (length, misalignment),
        (page(), guard + misalignment),
    ] {
        let exact = sealed_file(taken);
        assert!(
            matches!(
                wasmtime.new_host_memory(exact.as_fd(), taken, taken_guard),
                Err(Errno::INVAL)
            ),
            "a length of {taken:#x} with a guard of {taken_guard:#x}, part of a page, was taken"
        );
    }
    let unguarded = sealed_file(length);
    assert!(
        wasmtime
            .new_host_memory(unguarded.as_fd(), length, usize::MIN)
            .is_ok(),
        "a guard of no bytes, whole pages of none, was refused"
    );
    let file = sealed_file(length);
    let memory = wasmtime
        .new_host_memory(file.as_fd(), length, guard)
        .expect("a host memory");
    let page = page() as u64;
    let length = length as u64;
    let top = u64::MAX - (page - 1);
    for (addresses, offset) in [
        (length - page..length + page, u64::MIN),
        (length..length + page, u64::MIN),
        (length + page..length + 2 * page, u64::MIN),
        (top - page..top, u64::MIN),
        (MISALIGNMENT..page, u64::MIN),
        (page - MISALIGNMENT..2 * page, u64::MIN),
        (u64::MIN..page, MISALIGNMENT),
        (u64::MIN..page, page - MISALIGNMENT),
        (u64::MIN..MISALIGNMENT, u64::MIN),
        (u64::MIN..page - MISALIGNMENT, u64::MIN),
        (u64::MIN..page + MISALIGNMENT, u64::MIN),
        (MISALIGNMENT..page + MISALIGNMENT, u64::MIN),
        (0..page, length),
        (0..2 * page, length - page),
        (0..page, top),
    ] {
        assert_eq!(
            wasmtime.map_file(&memory, addresses.clone(), file.as_fd(), offset),
            Err(Errno::INVAL),
            "{addresses:#x?} mapped from {offset:#x}"
        );
    }
    // Each start ends one byte before it, so one end of the two is not whole pages.
    for start in [MISALIGNMENT, page, length] {
        assert_eq!(
            wasmtime.map_file(&memory, start..start - MISALIGNMENT, file.as_fd(), u64::MIN),
            Err(Errno::INVAL),
            "addresses {start:#x} to one byte before it mapped"
        );
    }
    // Each file holds exactly the bytes asked from its offset, so that only the addresses can refuse them.
    for (addresses, offset) in [
        (u64::MIN..page + MISALIGNMENT, u64::MIN),
        (u64::MIN..page - MISALIGNMENT, u64::MIN),
        (page..2 * page + MISALIGNMENT, page),
        (length..length + page, u64::MIN),
        (length - page..length + page, u64::MIN),
        (length + page..length + 2 * page, page),
    ] {
        let exact = sealed_file(
            usize::try_from(offset + addresses.end - addresses.start).expect("a length fits"),
        );
        assert_eq!(
            wasmtime.map_file(&memory, addresses.clone(), exact.as_fd(), offset),
            Err(Errno::INVAL),
            "{addresses:#x?} mapped from {offset:#x} of a file that holds exactly them"
        );
    }
    // Addresses of no page that are not whole pages, and whole pages that start past the length and end at it.
    for addresses in [
        MISALIGNMENT..MISALIGNMENT,
        page + MISALIGNMENT..page + MISALIGNMENT,
        length + page..length,
        top..length,
    ] {
        assert_eq!(
            wasmtime.map_file(&memory, addresses.clone(), file.as_fd(), u64::MIN),
            Err(Errno::INVAL),
            "{addresses:#x?} mapped"
        );
    }
    assert_eq!(
        wasmtime.map_file(
            &memory,
            length - page..length,
            unsealed.as_fd(),
            length - page
        ),
        Err(Errno::INVAL),
        "the last page of a file that may shrink mapped at the end of the memory"
    );
    // The interface states no answer for addresses of no page, nor for whole pages that end before they start; a
    // mapping of no address changes nothing, and a refused one changes nothing either.
    write_word(&wasmtime, &memory, page, WORD);
    for addresses in [page..page, 2 * page..page] {
        let _ = wasmtime.map_file(&memory, addresses.clone(), file.as_fd(), u64::MIN);
        assert_eq!(
            read_word(&wasmtime, &memory, page),
            WORD,
            "the page after a mapping of {addresses:#x?}"
        );
    }
    let short = sealed_file(length as usize - misalignment);
    for (addresses, offset) in [
        (0..length, u64::MIN),
        (length - page..length, length - page),
    ] {
        assert_eq!(
            wasmtime.map_file(&memory, addresses.clone(), short.as_fd(), offset),
            Err(Errno::INVAL),
            "{addresses:#x?} mapped from {offset:#x} of a file a byte shorter"
        );
    }
    assert_eq!(
        wasmtime.map_file(&memory, length - page..length, file.as_fd(), u64::MIN),
        Ok(()),
        "the last page of the memory"
    );
    assert_eq!(
        wasmtime.map_file(&memory, u64::MIN..page, file.as_fd(), length - page),
        Ok(()),
        "the last page of the file"
    );
    assert_eq!(
        wasmtime.map_file(&memory, length - page..length, file.as_fd(), length - page),
        Ok(()),
        "the last page of the file at the end of the memory"
    );
}

/// Returns a memory file of the host pages that cannot shrink, each page starting with [`WORD`] changed by its index.
fn numbered_file(pages: usize) -> OwnedFd {
    let file = sealed_file(pages * page());
    for index in 0..pages {
        let at = (index * page()) as u64;
        rustix::io::pwrite(&file, &(WORD ^ index as u64).to_le_bytes(), at)
            .expect("a write to the file");
    }
    file
}

/// Checks that host memories and mappings of any whole host pages are taken, not only of even or matching counts.
///
/// Counts, guards, files and offsets differ in every relation to each other; each memory shows its file's pages in
/// order and lends nothing past its own length.
pub fn whole_host_pages_of_any_count_are_taken<W: Wasmtime>(wasmtime: W) {
    // Each row: the length, the guard and the file, in host pages.
    for (pages, guard_pages, file_pages) in [
        (ONE_PAGE, usize::MIN, ONE_PAGE),
        (ONE_PAGE, ONE_PAGE, ONE_PAGE),
        (PAGES - 1, ONE_PAGE, PAGES - 1),
        (ONE_PAGE, PAGES - 1, PAGES),
        (PAGES - 1, PAGES + 1, PAGES + 1),
        (PAGES + 1, PAGES - 1, PAGES + 1),
        // Files longer than the length and the guard together, with a guard and with none.
        (ONE_PAGE, ONE_PAGE, PAGES),
        (ONE_PAGE, usize::MIN, PAGES - 1),
        // A file longer than the length, shorter than the length and the guard together.
        (ONE_PAGE, PAGES - 1, PAGES - 2),
    ] {
        let (length, guard) = (pages * page(), guard_pages * page());
        let file = numbered_file(file_pages);
        let memory = wasmtime
            .new_host_memory(file.as_fd(), length, guard)
            .unwrap_or_else(|error| {
                panic!("a length of {length:#x} with a guard of {guard:#x} was refused: {error}")
            });
        for index in 0..pages {
            assert_eq!(
                read_word(&wasmtime, &memory, (index * page()) as u64),
                WORD ^ index as u64,
                "page {index} of a host memory of {length:#x} with a guard of {guard:#x}"
            );
        }
        let end = length as u64;
        assert!(
            wasmtime.host_memory_bytes(&memory, end..end + 1).is_none(),
            "a byte past a length of {length:#x}, inside a file of {file_pages} pages, was lent"
        );
    }
    // Each memory: its length and its guard in host pages, the length longer than the guard, shorter and equal; each
    // row: the first and the end page of the addresses, the offset page and the file's pages.
    for (pages, guard_pages, rows) in [
        (PAGES + 1, GUARD_PAGES, &LONGER_THAN_ITS_GUARD[..]),
        (
            ONE_PAGE,
            GUARD_PAGES,
            &[(usize::MIN, ONE_PAGE, ONE_PAGE, PAGES - 1)][..],
        ),
        (
            GUARD_PAGES,
            GUARD_PAGES,
            &[(ONE_PAGE, GUARD_PAGES, PAGES, PAGES + 1)][..],
        ),
    ] {
        let file = sealed_file(pages * page());
        let memory = wasmtime
            .new_host_memory(file.as_fd(), pages * page(), guard_pages * page())
            .expect("a host memory");
        for &(start, end, offset, file_pages) in rows {
            assert_maps(&wasmtime, &memory, start..end, offset, file_pages);
        }
    }
}

/// Mappings into a memory one page longer than [`PAGES`] with a guard of [`GUARD_PAGES`].
///
/// Each row: the first and the end page of the addresses, the offset page and the file's pages.
const LONGER_THAN_ITS_GUARD: [(usize, usize, usize, usize); 10] = [
    (ONE_PAGE, PAGES, usize::MIN, PAGES - 1),
    (usize::MIN, PAGES + 1, usize::MIN, PAGES + 1),
    (PAGES - 1, PAGES, PAGES - 1, PAGES + 1),
    (usize::MIN, PAGES - 1, ONE_PAGE, PAGES + 1),
    // A file offset past the memory's length (a place in the file, not an address), from a file longer than the memory.
    (usize::MIN, ONE_PAGE, PAGES + 2, PAGES + 3),
    // A file offset inside the memory's length whose end lies past it.
    (usize::MIN, PAGES - 1, PAGES - 1, 2 * PAGES - 2),
    // A file offset exactly at the memory's length, at the memory's last page.
    (PAGES, PAGES + 1, PAGES + 1, PAGES + 2),
    // Addresses past the end of a file shorter than the guard.
    (PAGES, PAGES + 1, usize::MIN, ONE_PAGE),
    // Addresses that start at the end of a file as long as the guard.
    (GUARD_PAGES, PAGES - 1, usize::MIN, GUARD_PAGES),
    // A file offset as long as the guard.
    (ONE_PAGE, GUARD_PAGES, GUARD_PAGES, PAGES),
];

/// Checks that the pages of the file from the offset page are taken over the pages of the memory, each where it belongs.
fn assert_maps<W: Wasmtime>(
    wasmtime: &W,
    memory: &W::HostMemory,
    pages: Range<usize>,
    offset: usize,
    file_pages: usize,
) {
    let mapped = numbered_file(file_pages);
    let addresses = (pages.start * page()) as u64..(pages.end * page()) as u64;
    assert_eq!(
        wasmtime.map_file(
            memory,
            addresses.clone(),
            mapped.as_fd(),
            (offset * page()) as u64
        ),
        Ok(()),
        "{addresses:#x?} from page {offset} of a file of {file_pages} pages"
    );
    for index in pages.clone() {
        assert_eq!(
            read_word(wasmtime, memory, (index * page()) as u64),
            WORD ^ (offset + index - pages.start) as u64,
            "page {index} after {addresses:#x?} was mapped from page {offset}"
        );
    }
}

/// Returns the documented answer to a mapping of a file that holds the seals.
///
/// `EINVAL` for a file that may shrink; else the kernel's `EPERM` for a file sealed against writing, which no shared
/// writable mapping may show (<https://man7.org/linux/man-pages/man2/fcntl.2.html#File_Sealing>); else success.
fn answer_to_seals(seals: SealFlags) -> Result<(), Errno> {
    if !seals.contains(SealFlags::SHRINK) {
        Err(Errno::INVAL)
    } else if seals.intersects(SealFlags::WRITE.union(SealFlags::FUTURE_WRITE)) {
        Err(Errno::PERM)
    } else {
        Ok(())
    }
}

/// Checks that a word written to the memory at the address is in the file at the offset: the mapping is shared.
fn assert_shared<W: Wasmtime>(
    wasmtime: &W,
    memory: &W::HostMemory,
    at: u64,
    file: &OwnedFd,
    offset: u64,
    value: u64,
) {
    write_word(wasmtime, memory, at, value);
    let mut word = [u8::MIN; size_of::<u64>()];
    let count = rustix::io::pread(file, &mut word, offset).expect("a read of the file");
    assert_eq!(
        (count, u64::from_le_bytes(word)),
        (word.len(), value),
        "the file's word at {offset:#x}, written to the memory at {at:#x}"
    );
}

/// Returns no seal, every named seal alone, and every pair of them.
fn seal_sets() -> Vec<SealFlags> {
    let seals: Vec<SealFlags> = SealFlags::all()
        .iter_names()
        .map(|(_, seal)| seal)
        .collect();
    let mut sets = vec![SealFlags::empty()];
    for (index, seal) in seals.iter().enumerate() {
        sets.push(*seal);
        sets.extend(seals[index + 1..].iter().map(|other| seal.union(*other)));
    }
    sets
}

/// Returns a memory file of the kind and length that holds [`WORD`] at its second page, then the seals.
fn file_with_seals(kind: MemfdFlags, length: usize, seals: SealFlags) -> OwnedFd {
    let file =
        rustix::fs::memfd_create(FILE_NAME, MemfdFlags::CLOEXEC | kind).expect("a memory file");
    rustix::fs::ftruncate(&file, length as u64).expect("the file's length");
    rustix::io::pwrite(&file, &WORD.to_le_bytes(), page() as u64).expect("a write to the file");
    rustix::fs::fcntl_add_seals(&file, seals)
        .unwrap_or_else(|error| panic!("the seals {seals:?}: {error}"));
    file
}

/// Checks each set of no seal, one or two seals on each kind of memory file against [`answer_to_seals`].
///
/// A host memory made shows its file and shares what is written to it; a page mapped shares it too, and a refused
/// mapping leaves the page it was asked over as it was.
///
/// <https://man7.org/linux/man-pages/man2/fcntl.2.html#File_Sealing>
pub fn each_seal_set_gets_its_documented_answer<W: Wasmtime>(wasmtime: W) {
    let length = PAGES * page();
    let guard = GUARD_PAGES * page();
    let host_file = sealed_file(length);
    let memory = wasmtime
        .new_host_memory(host_file.as_fd(), length, guard)
        .expect("a host memory");
    let at = page() as u64;
    let kinds = [MemfdFlags::ALLOW_SEALING, MemfdFlags::NOEXEC_SEAL];
    for (kind, added) in kinds
        .into_iter()
        .flat_map(|kind| seal_sets().into_iter().map(move |added| (kind, added)))
    {
        let file = file_with_seals(kind, length, added);
        // The seals held may be more than those added: an executable file sealed against execution is also sealed
        // against shrinking, growing and writing (https://docs.kernel.org/userspace-api/mfd_noexec.html).
        let seals = rustix::fs::fcntl_get_seals(&file).expect("the file's seals");
        let answer = answer_to_seals(seals);
        let made = wasmtime.new_host_memory(file.as_fd(), length, guard);
        let made_answer = made.as_ref().map(|_| ()).map_err(|error| *error);
        assert_eq!(
            made_answer, answer,
            "a host memory over a file sealed {seals:?}"
        );
        if let Ok(made) = made {
            assert_eq!(
                read_word(&wasmtime, &made, at),
                WORD,
                "the file sealed {seals:?}"
            );
            assert_shared(&wasmtime, &made, at, &file, at, !WORD);
            write_word(&wasmtime, &made, at, WORD);
        }
        write_word(&wasmtime, &memory, at, !WORD);
        let mapped = wasmtime.map_file(&memory, at..at + at, file.as_fd(), at);
        assert_eq!(
            mapped, answer,
            "a page of a file sealed {seals:?} mapped over a host memory"
        );
        let shown = if mapped.is_ok() { WORD } else { !WORD };
        assert_eq!(
            read_word(&wasmtime, &memory, at),
            shown,
            "the page asked for, after the mapping of a file sealed {seals:?}"
        );
        if mapped.is_ok() {
            assert_shared(&wasmtime, &memory, at, &file, at, !WORD);
        }
    }
}

/// Ways of opening a file again that the kernel refuses to map shared and writable.
///
/// For reading alone, or for writing alone: `EACCES` (<https://man7.org/linux/man-pages/man2/mmap.2.html>).
const REOPENINGS: [OFlags; 2] = [OFlags::RDONLY, OFlags::WRONLY];

/// The folder whose entries open this process's descriptors again, each by its number.
///
/// <https://man7.org/linux/man-pages/man5/proc_pid_fd.5.html>
const OWN_DESCRIPTORS: &str = "/proc/self/fd";

/// Checks that a file opened only for reading or only for writing is refused with the kernel's `EACCES`.
///
/// A host memory over it is not made, and a page asked over a host memory is left as it was and still shared.
pub fn file_not_open_for_reading_and_writing_is_refused<W: Wasmtime>(wasmtime: W) {
    let length = PAGES * page();
    let guard = GUARD_PAGES * page();
    let host_file = sealed_file(length);
    let memory = wasmtime
        .new_host_memory(host_file.as_fd(), length, guard)
        .expect("a host memory");
    let file = sealed_file(length);
    let at = page() as u64;
    for flags in REOPENINGS {
        let path = Path::new(OWN_DESCRIPTORS).join(file.as_raw_fd().to_string());
        let reopened = rustix::fs::open(path, flags | OFlags::CLOEXEC, Mode::empty())
            .expect("the file opened again");
        assert_eq!(
            wasmtime
                .new_host_memory(reopened.as_fd(), length, guard)
                .err(),
            Some(Errno::ACCESS),
            "a host memory over a file opened {flags:?}"
        );
        write_word(&wasmtime, &memory, at, WORD);
        assert_eq!(
            wasmtime.map_file(&memory, at..at + at, reopened.as_fd(), at),
            Err(Errno::ACCESS),
            "a page of a file opened {flags:?} mapped over a host memory"
        );
        assert_shared(&wasmtime, &memory, at, &host_file, at, !WORD);
    }
}

/// Checks that a file that cannot be sealed, an unnamed one of the temporary folder, may shrink and is refused.
///
/// <https://man7.org/linux/man-pages/man2/open.2.html> (`O_TMPFILE`)
pub fn file_that_cannot_be_sealed_is_refused<W: Wasmtime>(wasmtime: W) {
    let length = PAGES * page();
    let guard = GUARD_PAGES * page();
    let unnamed = rustix::fs::open(
        std::env::temp_dir(),
        OFlags::TMPFILE | OFlags::RDWR | OFlags::CLOEXEC,
        Mode::RUSR | Mode::WUSR,
    )
    .expect("an unnamed file");
    rustix::fs::ftruncate(&unnamed, length as u64).expect("the file's length");
    assert!(
        matches!(
            wasmtime.new_host_memory(unnamed.as_fd(), length, guard),
            Err(Errno::INVAL)
        ),
        "a host memory over a file that cannot be sealed"
    );
    let file = sealed_file(length);
    let memory = wasmtime
        .new_host_memory(file.as_fd(), length, guard)
        .expect("a host memory");
    assert_eq!(
        wasmtime.map_file(&memory, 0..page() as u64, unnamed.as_fd(), u64::MIN),
        Err(Errno::INVAL),
        "a file that cannot be sealed mapped over a host memory"
    );
}

/// Checks that a store's memory over a host memory is that memory: guest loads and stores meet the bytes lent.
pub fn store_memory_is_the_host_memory<W: Wasmtime>(wasmtime: W) {
    let engine = Engine::new(&store_config(&wasmtime)).expect("an engine");
    let wasm_pages = WASM_PAGES;
    let length = usize::try_from(WASM_PAGE_BYTES).expect("a page fits") * wasm_pages;
    let file = sealed_file(length);
    let memory = wasmtime
        .new_host_memory(file.as_fd(), length, STORE_GUARD_BYTES as usize)
        .expect("a host memory");
    let mut store = Store::new(&engine, ());
    let (pages, more) = (wasm_pages as u64, wasm_pages as u64 + 1);
    let one_more_byte = MemoryType::builder()
        .memory64(true)
        .page_size_log2(BYTE_PAGE_SIZE_LOG2)
        .min(STORE_RESERVATION_BYTES)
        .max(Some(STORE_RESERVATION_BYTES + 1))
        .build()
        .expect("a type of pages of one byte");
    for too_big in [
        MemoryType::new64(more, Some(more)),
        MemoryType::new64(pages, Some(more)),
        MemoryType::new(
            more.try_into().expect("pages fit"),
            Some(more.try_into().expect("pages fit")),
        ),
        one_more_byte,
    ] {
        assert!(
            wasmtime
                .new_memory(&mut store, too_big.clone(), &memory)
                .is_err(),
            "a memory of {too_big:?}, larger than its host memory, was made"
        );
    }
    let ty = MemoryType::new64(wasm_pages as u64, Some(wasm_pages as u64));
    let store_memory = wasmtime
        .new_memory(&mut store, ty, &memory)
        .expect("a store memory");
    let module = wasmtime::Module::new(&engine, module_bytes(wasm_pages as u64)).expect("a module");
    let instance = Instance::new(&mut store, &module, &[store_memory.into()]).expect("an instance");
    let load: TypedFunc<u64, u64> = instance.get_typed_func(&mut store, LOAD).expect("load");
    let store_word: TypedFunc<(u64, u64), ()> =
        instance.get_typed_func(&mut store, STORE).expect("store");
    let at = page() as u64;
    write_word(&wasmtime, &memory, at, WORD);
    assert_eq!(
        load.call(&mut store, at).expect("a load"),
        WORD,
        "the word a guest loaded"
    );
    store_word.call(&mut store, (at, !WORD)).expect("a store");
    assert_eq!(
        read_word(&wasmtime, &memory, at),
        !WORD,
        "the word a guest stored"
    );
}

/// Returns the configuration of the store tests' engines, which takes its memories from the implementation.
fn store_config<W: Wasmtime>(wasmtime: &W) -> Config {
    let mut config = Config::new();
    config
        .wasm_memory64(true)
        .memory_may_move(false)
        .memory_reservation(STORE_RESERVATION_BYTES)
        .memory_guard_size(STORE_GUARD_BYTES);
    wasmtime.with_host_memory(&mut config);
    config
}

/// Checks that engines configured alike, asking one value for memories of one type, each get their own host memory.
pub fn store_memory_is_made_for_each_engine<W: Wasmtime>(wasmtime: W) {
    let length = usize::try_from(STORE_RESERVATION_BYTES).expect("a length fits");
    let ty = MemoryType::new64(WASM_PAGES as u64, Some(WASM_PAGES as u64));
    let at = page();
    let engines = [
        Engine::new(&store_config(&wasmtime)).expect("an engine"),
        Engine::new(&store_config(&wasmtime)).expect("another engine"),
    ];
    for (engine, configured) in engines.iter().enumerate() {
        let file = sealed_file(length);
        let memory = wasmtime
            .new_host_memory(file.as_fd(), length, STORE_GUARD_BYTES as usize)
            .expect("a host memory");
        let mut store = Store::new(configured, ());
        let store_memory = wasmtime
            .new_memory(&mut store, ty.clone(), &memory)
            .unwrap_or_else(|error| panic!("engine {engine}'s store memory: {error}"));
        store_memory
            .write(&mut store, at, &WORD.to_le_bytes())
            .expect("a write inside the memory");
        assert_eq!(
            read_word(&wasmtime, &memory, at as u64),
            WORD,
            "engine {engine}'s write, in its host memory"
        );
    }
}

/// Checks that a store's memory has the type asked for: of 32-bit and of 64-bit addresses, and of pages of one byte.
pub fn store_memory_is_of_the_type_asked_for<W: Wasmtime>(wasmtime: W) {
    let mut config = store_config(&wasmtime);
    config.wasm_custom_page_sizes(true);
    let engine = Engine::new(&config).expect("an engine");
    let length = usize::try_from(STORE_RESERVATION_BYTES).expect("a length fits");
    let pages = u32::try_from(WASM_PAGES).expect("the pages fit");
    let byte_pages = MemoryType::builder()
        .memory64(true)
        .page_size_log2(BYTE_PAGE_SIZE_LOG2)
        .min(STORE_RESERVATION_BYTES)
        .max(Some(STORE_RESERVATION_BYTES))
        .build()
        .expect("a type of pages of one byte");
    for ty in [
        MemoryType::new(pages, Some(pages)),
        MemoryType::new64(pages.into(), Some(pages.into())),
        byte_pages,
    ] {
        let file = sealed_file(length);
        let memory = wasmtime
            .new_host_memory(file.as_fd(), length, STORE_GUARD_BYTES as usize)
            .expect("a host memory");
        let mut store = Store::new(&engine, ());
        let store_memory = wasmtime
            .new_memory(&mut store, ty.clone(), &memory)
            .unwrap_or_else(|error| panic!("a store memory of {ty:?}: {error}"));
        assert_eq!(store_memory.ty(&store), ty, "the store memory's type");
    }
}

/// Checks that a memory whose type has no maximum is refused even when its minimum fits, since it could outgrow its host memory.
pub fn store_memory_of_no_maximum_is_refused<W: Wasmtime>(wasmtime: W) {
    let engine = Engine::new(&store_config(&wasmtime)).expect("an engine");
    let length = usize::try_from(WASM_PAGE_BYTES).expect("a page fits") * WASM_PAGES;
    let file = sealed_file(length);
    let memory = wasmtime
        .new_host_memory(file.as_fd(), length, STORE_GUARD_BYTES as usize)
        .expect("a host memory");
    let mut store = Store::new(&engine, ());
    let unbounded = MemoryType::new64(WASM_PAGES as u64, None);
    assert!(
        wasmtime.new_memory(&mut store, unbounded, &memory).is_err(),
        "a memory that could outgrow its host memory was made"
    );
}

/// Checks that a store's memory is refused to an engine whose reservation or guard passes its host memory's.
///
/// wasmtime leaves out the bounds checks that the engine's reservation and guard cover. The host memory's guard is
/// shorter than its length, so that a guard measured against the length shows.
///
/// <https://docs.rs/wasmtime/latest/wasmtime/trait.MemoryCreator.html#tymethod.new_memory>
pub fn store_memory_past_its_host_memory_is_refused<W: Wasmtime>(wasmtime: W) {
    let length_bytes = BOUNDED_PAGES * WASM_PAGE_BYTES;
    let length = usize::try_from(length_bytes).expect("a length fits");
    let file = sealed_file(length);
    let memory = wasmtime
        .new_host_memory(file.as_fd(), length, BOUNDED_GUARD_BYTES as usize)
        .expect("a host memory");
    let ty = MemoryType::new64(BOUNDED_PAGES, Some(BOUNDED_PAGES));
    let host_page = page() as u64;
    for (reservation, guard, fits) in [
        (length_bytes, BOUNDED_GUARD_BYTES, true),
        // A guard shorter than the host memory's, of one host page or of none, fits too.
        (length_bytes, host_page, true),
        (length_bytes, u64::MIN, true),
        (length_bytes + MISALIGNMENT, BOUNDED_GUARD_BYTES, false),
        (length_bytes + host_page, BOUNDED_GUARD_BYTES, false),
        (length_bytes + WASM_PAGE_BYTES, BOUNDED_GUARD_BYTES, false),
        (length_bytes, BOUNDED_GUARD_BYTES + MISALIGNMENT, false),
        (length_bytes, BOUNDED_GUARD_BYTES + host_page, false),
        (length_bytes, BOUNDED_GUARD_BYTES + WASM_PAGE_BYTES, false),
        (
            length_bytes + WASM_PAGE_BYTES,
            BOUNDED_GUARD_BYTES + WASM_PAGE_BYTES,
            false,
        ),
    ] {
        let mut config = Config::new();
        config
            .wasm_memory64(true)
            .memory_may_move(false)
            .memory_reservation(reservation)
            .memory_guard_size(guard);
        wasmtime.with_host_memory(&mut config);
        let engine = Engine::new(&config).expect("an engine");
        let mut store = Store::new(&engine, ());
        assert_eq!(
            wasmtime.new_memory(&mut store, ty.clone(), &memory).is_ok(),
            fits,
            "an engine reserving {reservation:#x} with a guard of {guard:#x} over a host memory of {length:#x} with a \
             guard of {BOUNDED_GUARD_BYTES:#x}"
        );
    }
}

/// Checks that a store's memory refused to an engine that makes its own memories leaves the host memory to no later memory.
pub fn refused_store_memory_leaves_its_host_memory_to_no_other<W: Wasmtime>(wasmtime: W) {
    let length = usize::try_from(WASM_PAGE_BYTES).expect("a page fits") * WASM_PAGES;
    let file = sealed_file(length);
    let memory = wasmtime
        .new_host_memory(file.as_fd(), length, STORE_GUARD_BYTES as usize)
        .expect("a host memory");
    let at = page() as u64;
    write_word(&wasmtime, &memory, at, WORD);
    let ty = MemoryType::new64(WASM_PAGES as u64, Some(WASM_PAGES as u64));
    let mut own_memories = Config::new();
    own_memories.wasm_memory64(true);
    let engine = Engine::new(&own_memories).expect("an engine");
    let mut store = Store::new(&engine, ());
    assert!(
        wasmtime.new_memory(&mut store, ty, &memory).is_err(),
        "a memory was made on an engine that makes its own"
    );
    let engine = Engine::new(&store_config(&wasmtime)).expect("an engine");
    let mut store = Store::new(&engine, ());
    let module = wasmtime::Module::new(&engine, own_memory_module_bytes(WASM_PAGES as u64))
        .expect("a module");
    let instance = Instance::new(&mut store, &module, &[]).expect("an instance");
    let own = instance
        .get_memory(&mut store, MEMORY)
        .expect("the module's memory");
    let mut word = [u8::MIN; size_of::<u64>()];
    own.read(&store, page(), &mut word)
        .expect("a read inside the memory");
    assert_eq!(
        u64::from_le_bytes(word),
        u64::MIN,
        "a module's own memory starts zeroed, and is not the host memory"
    );
}

/// Returns a module that defines and exports a 64-bit memory of the pages.
fn own_memory_module_bytes(pages: u64) -> Vec<u8> {
    let mut memories = MemorySection::new();
    memories.memory(wasm_encoder::MemoryType {
        minimum: pages,
        maximum: Some(pages),
        memory64: true,
        shared: false,
        page_size_log2: None,
    });
    let mut exports = ExportSection::new();
    exports.export(MEMORY, ExportKind::Memory, MEMORY_INDEX);
    let mut module = wasm_encoder::Module::new();
    module.section(&memories).section(&exports);
    module.finish()
}

/// Checks that a store's memory over a host memory grows by WebAssembly's `memory.grow` inside the host memory alone.
///
/// <https://webassembly.github.io/spec/core/exec/instructions.html#xref-syntax-instructions-syntax-instr-memory-mathsf-memory-grow>
pub fn store_memory_grows_inside_its_host_memory<W: Wasmtime>(wasmtime: W) {
    let mut config = Config::new();
    config
        .wasm_memory64(true)
        .memory_may_move(false)
        .memory_reservation(GROWN_PAGES * WASM_PAGE_BYTES)
        .memory_guard_size(STORE_GUARD_BYTES);
    wasmtime.with_host_memory(&mut config);
    let engine = Engine::new(&config).expect("an engine");
    let length = usize::try_from(GROWN_PAGES * WASM_PAGE_BYTES).expect("a length fits");
    let file = sealed_file(length);
    let memory = wasmtime
        .new_host_memory(file.as_fd(), length, STORE_GUARD_BYTES as usize)
        .expect("a host memory");
    let mut store = Store::new(&engine, ());
    let ty = MemoryType::new64(FIRST_PAGES, Some(GROWN_PAGES));
    let store_memory = wasmtime
        .new_memory(&mut store, ty, &memory)
        .expect("a store memory");
    let module = wasmtime::Module::new(&engine, growing_module_bytes()).expect("a module");
    let instance = Instance::new(&mut store, &module, &[store_memory.into()]).expect("an instance");
    let grow: TypedFunc<u64, u64> = instance.get_typed_func(&mut store, GROW).expect("grow");
    let size: TypedFunc<(), u64> = instance.get_typed_func(&mut store, SIZE).expect("size");
    assert_eq!(size.call(&mut store, ()).expect("a size"), FIRST_PAGES);
    assert_eq!(
        grow.call(&mut store, GROWN_PAGES - FIRST_PAGES)
            .expect("a growth"),
        FIRST_PAGES,
        "memory.grow gives the size before"
    );
    assert_eq!(size.call(&mut store, ()).expect("a size"), GROWN_PAGES);
    assert_eq!(
        grow.call(&mut store, FIRST_PAGES).expect("a growth"),
        u64::MAX,
        "memory.grow past the maximum gives -1"
    );
    assert_eq!(size.call(&mut store, ()).expect("a size"), GROWN_PAGES);
}

/// Returns a module importing a 64-bit memory of [`FIRST_PAGES`] to [`GROWN_PAGES`] pages that exports its
/// `memory.grow` and its `memory.size`.
fn growing_module_bytes() -> Vec<u8> {
    let mut types = TypeSection::new();
    types.ty().function([ValType::I64], [ValType::I64]);
    types.ty().function([], [ValType::I64]);
    let mut imports = ImportSection::new();
    imports.import(
        MODULE,
        MEMORY,
        EntityType::Memory(wasm_encoder::MemoryType {
            minimum: FIRST_PAGES,
            maximum: Some(GROWN_PAGES),
            memory64: true,
            shared: false,
            page_size_log2: None,
        }),
    );
    let mut functions = FunctionSection::new();
    functions.function(GROW_TYPE);
    functions.function(SIZE_TYPE);
    let mut exports = ExportSection::new();
    exports.export(GROW, ExportKind::Func, GROW_TYPE);
    exports.export(SIZE, ExportKind::Func, SIZE_TYPE);
    let mut code = CodeSection::new();
    let mut grow = Function::new([]);
    grow.instructions()
        .local_get(ADDRESS_PARAMETER)
        .memory_grow(MEMORY_INDEX)
        .end();
    code.function(&grow);
    let mut size = Function::new([]);
    size.instructions().memory_size(MEMORY_INDEX).end();
    code.function(&size);
    let mut module = wasm_encoder::Module::new();
    module
        .section(&types)
        .section(&imports)
        .section(&functions)
        .section(&exports)
        .section(&code);
    module.finish()
}

/// Checks that the handler is lent inside the call alone, and not twice at once.
pub fn trap_handler_is_lent_inside_the_call_only<W: Wasmtime>(wasmtime: W) {
    assert!(
        wasmtime.with_trap_handler(|_| ()).is_none(),
        "a handler was lent outside a call"
    );
    let mut handler = Counting::default();
    let lent = wasmtime.call_with_trap_handler(&mut handler, || {
        wasmtime.with_trap_handler(|handler| {
            handler.handle_interrupt();
            wasmtime.with_trap_handler(|_| ()).is_none()
        })
    });
    assert_eq!(
        lent,
        Some(true),
        "the handler was lent once, and not again inside"
    );
    assert!(
        wasmtime.with_trap_handler(|_| ()).is_none(),
        "a handler was lent after its call"
    );
    assert_eq!(
        handler.interrupts, 1,
        "the interrupts the handler was given"
    );
}

/// Checks that the handler of a call in progress is lent on its own thread alone.
pub fn trap_handler_is_lent_on_the_thread_of_the_call_only<W: Wasmtime + Sync>(wasmtime: W) {
    let mut handler = Counting::default();
    let (here, elsewhere) = wasmtime.call_with_trap_handler(&mut handler, || {
        let elsewhere = std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    wasmtime
                        .with_trap_handler(|handler| handler.handle_interrupt())
                        .is_some()
                })
                .join()
                .expect("the other thread")
        });
        let here = wasmtime
            .with_trap_handler(|handler| handler.handle_interrupt())
            .is_some();
        (here, elsewhere)
    });
    assert_eq!(
        (here, elsewhere),
        (true, false),
        "lent on the call's thread, and not on another"
    );
    assert_eq!(
        handler.interrupts, 1,
        "the interrupts the handler was given"
    );
}

/// Checks that a call inside a call lends its own handler, and the outer call's handler again once it returns.
pub fn trap_handler_of_an_outer_call_is_lent_again_after_an_inner_call<W: Wasmtime>(wasmtime: W) {
    let mut outer = Counting::default();
    let mut inner = Counting::default();
    let lent = wasmtime.call_with_trap_handler(&mut outer, || {
        let inside = wasmtime.call_with_trap_handler(&mut inner, || {
            wasmtime.with_trap_handler(|handler| handler.handle_interrupt())
        });
        let after = wasmtime.with_trap_handler(|handler| handler.handle_interrupt());
        (inside.is_some(), after.is_some())
    });
    assert_eq!(
        lent,
        (true, true),
        "a handler was lent inside the inner call and after it"
    );
    assert_eq!(
        outer.interrupts, 1,
        "the interrupts the outer handler was given"
    );
    assert_eq!(
        inner.interrupts, 1,
        "the interrupts the inner handler was given"
    );
    assert!(
        wasmtime.with_trap_handler(|_| ()).is_none(),
        "a handler was lent after the outer call"
    );
}

/// A handler that counts interrupts and ends everything else.
#[derive(Default)]
struct Counting {
    interrupts: usize,
}

impl TrapHandler for Counting {
    fn handle_system_call(&mut self, _: SystemCallRequest) -> SystemCallResponse {
        SystemCallResponse::Terminate
    }

    fn handle_memory_fault(&mut self, _: u64, _: Access) -> MemoryFaultResponse {
        MemoryFaultResponse::Terminate
    }

    fn handle_interrupt(&mut self) -> InterruptResponse {
        self.interrupts += 1;
        InterruptResponse::Continue
    }
}

/// Returns a module importing a 64-bit memory of the pages that exports a load and a store of a word at an address.
fn module_bytes(pages: u64) -> Vec<u8> {
    let word = MemArg {
        offset: u64::MIN,
        align: size_of::<u64>().trailing_zeros(),
        target: MemArgTarget::Memory(MEMORY_INDEX),
        ordering: None,
    };
    let mut types = TypeSection::new();
    types.ty().function([ValType::I64], [ValType::I64]);
    types.ty().function([ValType::I64, ValType::I64], []);
    let mut imports = ImportSection::new();
    imports.import(
        MODULE,
        MEMORY,
        EntityType::Memory(wasm_encoder::MemoryType {
            minimum: pages,
            maximum: Some(pages),
            memory64: true,
            shared: false,
            page_size_log2: None,
        }),
    );
    let mut functions = FunctionSection::new();
    functions.function(LOAD_TYPE);
    functions.function(STORE_TYPE);
    let mut exports = ExportSection::new();
    exports.export(LOAD, ExportKind::Func, LOAD_FUNCTION);
    exports.export(STORE, ExportKind::Func, STORE_FUNCTION);
    let mut code = CodeSection::new();
    let mut load = Function::new([]);
    load.instructions()
        .local_get(ADDRESS_PARAMETER)
        .i64_load(word)
        .end();
    code.function(&load);
    let mut store = Function::new([]);
    store
        .instructions()
        .local_get(ADDRESS_PARAMETER)
        .local_get(VALUE_PARAMETER)
        .i64_store(word)
        .end();
    code.function(&store);
    let mut module = wasm_encoder::Module::new();
    module
        .section(&types)
        .section(&imports)
        .section(&functions)
        .section(&exports)
        .section(&code);
    module.finish()
}

/// Runs each suite function above as its own test on the implementation, made anew for every test.
#[macro_export]
macro_rules! tests {
    ($wasmtime:expr) => {
        #[test]
        fn host_memory_shows_its_file() {
            $crate::host_memory_shows_its_file($wasmtime);
        }

        #[test]
        fn map_file_shares_pages_between_memories() {
            $crate::map_file_shares_pages_between_memories($wasmtime);
        }

        #[test]
        fn mappings_that_could_fault_are_refused() {
            $crate::mappings_that_could_fault_are_refused($wasmtime);
        }

        #[test]
        fn whole_host_pages_of_any_count_are_taken() {
            $crate::whole_host_pages_of_any_count_are_taken($wasmtime);
        }

        #[test]
        fn each_seal_set_gets_its_documented_answer() {
            $crate::each_seal_set_gets_its_documented_answer($wasmtime);
        }

        #[test]
        fn file_that_cannot_be_sealed_is_refused() {
            $crate::file_that_cannot_be_sealed_is_refused($wasmtime);
        }

        #[test]
        fn file_not_open_for_reading_and_writing_is_refused() {
            $crate::file_not_open_for_reading_and_writing_is_refused($wasmtime);
        }

        #[test]
        fn trap_handler_is_lent_on_the_thread_of_the_call_only() {
            $crate::trap_handler_is_lent_on_the_thread_of_the_call_only($wasmtime);
        }

        #[test]
        fn store_memory_is_the_host_memory() {
            $crate::store_memory_is_the_host_memory($wasmtime);
        }

        #[test]
        fn store_memory_grows_inside_its_host_memory() {
            $crate::store_memory_grows_inside_its_host_memory($wasmtime);
        }

        #[test]
        fn store_memory_is_made_for_each_engine() {
            $crate::store_memory_is_made_for_each_engine($wasmtime);
        }

        #[test]
        fn store_memory_is_of_the_type_asked_for() {
            $crate::store_memory_is_of_the_type_asked_for($wasmtime);
        }

        #[test]
        fn store_memory_of_no_maximum_is_refused() {
            $crate::store_memory_of_no_maximum_is_refused($wasmtime);
        }

        #[test]
        fn store_memory_past_its_host_memory_is_refused() {
            $crate::store_memory_past_its_host_memory_is_refused($wasmtime);
        }

        #[test]
        fn refused_store_memory_leaves_its_host_memory_to_no_other() {
            $crate::refused_store_memory_leaves_its_host_memory_to_no_other($wasmtime);
        }

        #[test]
        fn trap_handler_is_lent_inside_the_call_only() {
            $crate::trap_handler_is_lent_inside_the_call_only($wasmtime);
        }

        #[test]
        fn trap_handler_of_an_outer_call_is_lent_again_after_an_inner_call() {
            $crate::trap_handler_of_an_outer_call_is_lent_again_after_an_inner_call($wasmtime);
        }
    };
}
