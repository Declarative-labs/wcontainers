//! Runs three cores on three threads that share one address space through three tasks while it changes.
//!
//! Each core stores its own bytes, the kernel narrows a shard, each core invalidates its own row over the shard's range
//! and keeps its copy outside the range, and the kernel asks about every core until no row may still hold the shard.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use support::SPACE_LENGTH;
use wcontainers_address_space::{AddressRange, AddressSpace};
use wcontainers_address_space_software_memory_management_unit::machine::{
    SoftwareAddressSpace, SoftwareLogicalCore,
};
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_logical_core::{AddressSpaceRanges, LogicalCore};
use wcontainers_memory_shard::{Access, DataPermission, MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

mod support;

use support::{LeakedBytes, leaked};

/// How many cores, and threads, the machine has.
const CORES: u64 = 3;

/// How many bytes each shard holds.
const SHARD_LENGTH: u64 = SPACE_LENGTH / u8::BITS as u64;

/// Where the shard the kernel narrows starts.
const NARROWED: u64 = SHARD_LENGTH;

/// Where the shard outside the narrowed range starts.
const KEPT: u64 = SHARD_LENGTH * 3;

/// How many times the scenario runs.
const RUNS: usize = 200;

/// How long a wait lasts before the test gives up on it: far longer than a thread of a loaded machine waits to run.
const PATIENCE: Duration = Duration::from_secs(u8::MAX as u64);

/// Yields until the condition holds; a core's thread that ends first, or a wait past the test's patience, fails the test.
fn wait_until(condition: impl Fn() -> bool, ended: impl Fn() -> bool, what: &str) {
    let deadline = Instant::now() + PATIENCE;
    while Instant::now() < deadline {
        if condition() {
            return;
        }
        assert!(!ended(), "a core's thread ended before {what}");
        thread::yield_now();
    }
    panic!("{what} never happened");
}

/// Returns the byte a core stores, its own.
fn byte_of(core: u64) -> u8 {
    u8::try_from(core + 1).expect("a core number fits a byte")
}

/// What a core saw on its thread.
struct Seen {
    core: u64,
    refused_after_narrowing: bool,
    kept_copy_hit: bool,
    invalidates: usize,
}

/// Runs one core's thread: it joins, stores at its own offsets in both shards, waits for the narrowing, then
/// invalidates its own row over the narrowed shard under the kernel's lock until the row is clear.
fn run_core(
    mut core: SoftwareLogicalCore<LeakedBytes>,
    space: Arc<Mutex<SoftwareAddressSpace<LeakedBytes>>>,
    table: SoftwareMemoryCapabilityTable<LeakedBytes>,
    start_in_task: u64,
    stored: Arc<AtomicU64>,
    narrowed: Arc<AtomicBool>,
) -> Seen {
    let number = core.core_index();
    let missing = core.set_memory_capabilities(&table, &mut [&mut *space.lock().unwrap()]);
    assert!(
        missing.is_empty(),
        "core {number} lacks {missing:?} it was handed"
    );
    for shard in [NARROWED, KEPT] {
        let address = start_in_task + shard + number;
        let Ok(mut bytes) = core.borrow_for_write(address, 1) else {
            panic!("core {number} could not store at {address:#x}");
        };
        assert!(bytes.write_array_at(u64::MIN, [byte_of(number)]));
    }
    stored.fetch_add(1, Ordering::SeqCst);
    wait_until(
        || narrowed.load(Ordering::SeqCst),
        || false,
        "the narrowing",
    );
    let ranges = [AddressRange {
        address: NARROWED,
        length: SHARD_LENGTH,
    }];
    let mut invalidates = usize::MIN;
    let deadline = Instant::now() + PATIENCE;
    loop {
        assert!(
            Instant::now() < deadline,
            "core {number}'s row never cleared"
        );
        let mut space = space.lock().unwrap();
        core.invalidate_translation_lookaside_buffer(&mut [AddressSpaceRanges {
            address_space: &mut *space,
            ranges: &ranges,
        }]);
        invalidates += 1;
        if !space.presumed_translation_lookaside_buffer_may_overlap(number, &ranges) {
            break;
        }
    }
    let hits = core.hits();
    let read = core
        .borrow_for_read(start_in_task + KEPT + number, 1, Access::Read)
        .ok()
        .and_then(|bytes| bytes.read_array_at::<1>(u64::MIN));
    assert_eq!(
        read,
        Some([byte_of(number)]),
        "core {number} read another byte"
    );
    let kept_copy_hit = core.hits() - hits == 1;
    let refused_after_narrowing = core
        .borrow_for_write(start_in_task + NARROWED + number, 1)
        .is_err();
    Seen {
        core: number,
        refused_after_narrowing,
        kept_copy_hit,
        invalidates,
    }
}

#[test]
fn three_cores_on_three_threads_store_and_clear_their_rows() {
    let read_write = MemoryPermissions {
        data: DataPermission::ReadWrite,
        execute: false,
    };
    let read_only = MemoryPermissions {
        data: DataPermission::Read,
        execute: false,
    };
    let mut most_questions = usize::MIN;
    let mut most_invalidates = usize::MIN;
    for _ in usize::MIN..RUNS {
        let empty = SoftwareMemoryCapabilityTable::<LeakedBytes>::new().expect("an empty table");
        let (cores, mut numbers) =
            SoftwareLogicalCore::new_machine(&support::kinds_of(CORES), &empty);
        let mut space =
            SoftwareAddressSpace::new_on(&mut numbers, SPACE_LENGTH).expect("a number is left");
        let (narrowed_view, kept_view) = (leaked(SHARD_LENGTH), leaked(SHARD_LENGTH));
        assert!(
            space
                .create(
                    NARROWED,
                    MemoryShard {
                        backing: narrowed_view,
                        permissions: read_write
                    }
                )
                .is_ok()
        );
        assert!(
            space
                .create(
                    KEPT,
                    MemoryShard {
                        backing: kept_view,
                        permissions: read_write
                    }
                )
                .is_ok()
        );
        let space = Arc::new(Mutex::new(space));
        let (stored, narrowed) = (
            Arc::new(AtomicU64::new(u64::MIN)),
            Arc::new(AtomicBool::new(false)),
        );
        let runs: Vec<_> = cores
            .into_iter()
            .map(|core| {
                let start_in_task = SPACE_LENGTH * (core.core_index() + 1);
                let mut table = SoftwareMemoryCapabilityTable::new().expect("an empty table");
                assert!(
                    table
                        .create(start_in_task, space.lock().unwrap().make_capability())
                        .is_ok()
                );
                let (space, stored, narrowed) = (
                    Arc::clone(&space),
                    Arc::clone(&stored),
                    Arc::clone(&narrowed),
                );
                thread::spawn(move || run_core(core, space, table, start_in_task, stored, narrowed))
            })
            .collect();
        wait_until(
            || stored.load(Ordering::SeqCst) == CORES,
            || runs.iter().any(|run| run.is_finished()),
            "every core stored",
        );
        for number in u64::MIN..CORES {
            for view in [narrowed_view, kept_view] {
                assert_eq!(view.read_array_at::<1>(number), Some([byte_of(number)]));
            }
        }
        assert!(
            space
                .lock()
                .unwrap()
                .set_permissions(&NARROWED, read_only)
                .is_ok()
        );
        narrowed.store(true, Ordering::SeqCst);
        let ranges = [AddressRange {
            address: NARROWED,
            length: SHARD_LENGTH,
        }];
        let mut questions = usize::MIN;
        let deadline = Instant::now() + PATIENCE;
        loop {
            assert!(Instant::now() < deadline, "a core's row never cleared");
            questions += 1;
            let space = space.lock().unwrap();
            if (u64::MIN..CORES).all(|number| {
                !space.presumed_translation_lookaside_buffer_may_overlap(number, &ranges)
            }) {
                break;
            }
            drop(space);
            thread::yield_now();
        }
        let mut seen: Vec<Seen> = runs
            .into_iter()
            .map(|run| run.join().expect("a core's thread ended"))
            .collect();
        seen.sort_by_key(|seen| seen.core);
        assert_eq!(
            seen.iter().map(|seen| seen.core).collect::<Vec<_>>(),
            (u64::MIN..CORES).collect::<Vec<_>>()
        );
        for seen in &seen {
            assert!(
                seen.refused_after_narrowing,
                "core {} wrote the narrowed shard",
                seen.core
            );
            assert!(
                seen.kept_copy_hit,
                "core {} dropped its copy outside the range",
                seen.core
            );
            most_invalidates = most_invalidates.max(seen.invalidates);
        }
        most_questions = most_questions.max(questions);
    }
    println!(
        "most rounds of questions before every row cleared: {most_questions}; most invalidates by one core: {most_invalidates}"
    );
}
