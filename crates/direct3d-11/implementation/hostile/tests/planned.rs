//! The lies of the bytes, each told at exactly the call its plan names (src/glue_hostile.rs): the caller's bytes
//! (`LyingBytes`) and the bytes a Map lends (`plan_bytes`), called directly, apart from any drive. In a program of their
//! own, so that a lie that makes a drive never return (tests/lies.rs, which then ends the process) cannot keep these from
//! running. Each test prints nothing; an assertion names what was not as planned.

#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Once};
use std::thread;
use std::time::{Duration, Instant};
use wcontainers_memory_write_logs::memory_writer::MemoryWriter;

use wcontainers_direct3d_11_hostile::{
    self as hostile, BytesLie, BytesWay, Lie, LyingBytes, Site, Way, When,
};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// The one test running: held by each test for its whole run (the generator opens every test with it, src/glue_write.rs
/// `serialized`), so that the tests run one at a time on any number of test threads: the lies planned, the objects alive
/// and the calls counted are the whole program's.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Waits until no other test of this file runs, holds that until the guard drops, and starts the test honest (`honest`).
/// A test that failed while holding it leaves it to the next (the lock is taken back, not refused), and whatever that
/// test planned is undone here.
fn serial() -> std::sync::MutexGuard<'static, ()> {
    let guard = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    honest_start();
    guard
}

/// How long making every lie honest again may take: it takes a few locks only, so a longer wait is a lock never given
/// back.
const HONEST_WITHIN: Duration = Duration::from_secs(10);

/// No lie planned, none of the bytes a Map lends, no re-entry, no lie of identity, and no call blocked; fails the test,
/// by an assertion, when that is not done within `HONEST_WITHIN`.
fn honest_start() {
    let (done, finished) = std::sync::mpsc::channel::<()>();
    thread::spawn(move || {
        hostile::plan(None);
        hostile::on_reentry(None);
        hostile::identity_lies(false, false);
        let _ = done.send(());
    });
    assert!(
        finished.recv_timeout(HONEST_WITHIN).is_ok(),
        "every lie made honest within {HONEST_WITHIN:?}"
    );
}

/// How long other calls may take while one is blocked by a lie.
const OTHERS_WITHIN: Duration = Duration::from_secs(60);
/// How long to wait for a blocking lie to be met.
const MET_WITHIN: Duration = Duration::from_secs(20);

/// The lies panic thousands of times: the default hook would print each.
fn quiet() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| std::panic::set_hook(Box::new(|_| {})));
}

/// Ends the process with `LIE HANG` when `body` takes longer than `limit`: a hang must not pass for a slow run.
fn within<R>(what: &str, limit: Duration, body: impl FnOnce() -> R) -> R {
    let (done, finished) = std::sync::mpsc::channel::<()>();
    let what = what.to_string();
    let watchdog = thread::spawn(move || {
        if finished.recv_timeout(limit).is_err() {
            println!("LIE HANG: {what} did not end within {limit:?}");
            std::process::exit(3);
        }
    });
    let answer = body();
    let _ = done.send(());
    let _ = watchdog.join();
    answer
}

/// Counts each re-entry from now on (`on_reentry`); the count it returns starts at 0.
fn count_reentries() -> Arc<AtomicU64> {
    let reentries = Arc::new(AtomicU64::new(0));
    let counted = Arc::clone(&reentries);
    hostile::on_reentry(Some(Arc::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
    })));
    reentries
}

/// Runs `blocked` on a thread while blocking lies block; returns the blocks it began and what it returned.
///
/// Its one block is released once seen; none is counted where it ended first, within `MET_WITHIN`.
fn blocks_of<T: Send + 'static>(blocked: impl FnOnce() -> T + Send + 'static) -> (u64, T) {
    let begun = hostile::blocks_begun();
    let worker = thread::spawn(blocked);
    let start = Instant::now();
    while hostile::blocked() == 0 && !worker.is_finished() && start.elapsed() < MET_WITHIN {
        thread::sleep(Duration::from_millis(1));
    }
    let blocks = hostile::blocks_begun() - begun;
    hostile::release();
    let returned = within("a released call", OTHERS_WITHIN, || {
        worker.join().expect("the blocked call ended")
    });
    (blocks, returned)
}

/// The caller's bytes lie at exactly the call `LyingBytes::lying` names, and bytes of `lengths` never lie.
///
/// Calls are counted from 0 over all their methods: a call back into the glue there and nowhere else, or one call that
/// waits at the gate.
#[test]
fn the_callers_bytes_lie_at_exactly_the_call_named() {
    let _serial = serial();
    quiet();
    hostile::plan(None);
    let reentries = count_reentries();
    let mut bytes = LyingBytes::lying(BytesWay::Reenter, 2);
    let mut seen = Vec::new();
    let _ = bytes.len();
    seen.push(reentries.load(Ordering::SeqCst));
    let _: [u8; 4] = bytes.read_array_at(&mut MemoryWriter::new(), 0);
    seen.push(reentries.load(Ordering::SeqCst));
    bytes.write_at(&mut MemoryWriter::new(), 0, &[1]);
    seen.push(reentries.load(Ordering::SeqCst));
    bytes.read_at(&mut MemoryWriter::new(), 0, &mut [0; 2]);
    seen.push(reentries.load(Ordering::SeqCst));
    bytes.write_array_at(&mut MemoryWriter::new(), 0, [1_u8; 2]);
    seen.push(reentries.load(Ordering::SeqCst));
    assert_eq!(
        seen,
        [0, 0, 1, 1, 1],
        "one re-entry, at call 2 of any of the methods"
    );
    assert_eq!(
        (bytes.asked(), hostile::lies_told()),
        (5, 1),
        "five calls asked, one lie told"
    );
    let honest = LyingBytes::lengths(&[64]);
    let lengths: Vec<u64> = (0..3).map(|_| honest.len()).collect();
    assert_eq!(
        (lengths, reentries.load(Ordering::SeqCst)),
        (vec![64; 3], 1),
        "bytes of lengths answer them and never lie"
    );
    hostile::on_reentry(None);
    hostile::set_blocking(true);
    let (blocks, length) = blocks_of(|| LyingBytes::lying(BytesWay::Block, 0).len());
    hostile::set_blocking(false);
    assert_eq!(
        (blocks, length),
        (1, 64),
        "one block, at call 0, then the length"
    );
    hostile::plan(None);
}

/// The bytes a Map lends tell the planned lie of bytes (`plan_bytes`) at exactly the calls its `When` names.
///
/// Calls are counted from 0 since the plan over all their methods (`Every(0)`: none), and each of the five methods tells
/// the lie at its own call. Every other plan (honest, of the methods, of two lies) ends a lying plan of bytes, and a plan
/// of bytes ends a plan of the drops. Only a blocking plan makes blocking lies block.
#[test]
fn the_bytes_a_map_lends_lie_at_exactly_the_calls_planned() {
    let _serial = serial();
    quiet();
    fn calls(bytes: &mut hostile::HostileBytes, reentries: &AtomicU64, count: u64) -> Vec<u64> {
        reentries.store(0, Ordering::SeqCst);
        (0..count)
            .map(|at| {
                if at % 2 == 0 {
                    let _ = bytes.len();
                } else {
                    bytes.write_at(&mut MemoryWriter::new(), 0, &[1]);
                }
                reentries.load(Ordering::SeqCst)
            })
            .collect()
    }
    let reentries = count_reentries();
    let mut bytes = hostile::HostileBytes::new();
    // `At(at)` is told inside the method called `at`th: before it, no re-entry; from it on, one.
    let told_inside: [[u64; 5]; 5] = [
        [1, 1, 1, 1, 1],
        [0, 1, 1, 1, 1],
        [0, 0, 1, 1, 1],
        [0, 0, 0, 1, 1],
        [0, 0, 0, 0, 1],
    ];
    for (at, wanted) in (0..).zip(told_inside) {
        hostile::plan_bytes(BytesLie {
            way: BytesWay::Reenter,
            when: When::At(at),
        });
        reentries.store(0, Ordering::SeqCst);
        let mut seen = [0; 5];
        let _ = bytes.len();
        seen[0] = reentries.load(Ordering::SeqCst);
        let _: [u8; 4] = bytes.read_array_at(&mut MemoryWriter::new(), 0);
        seen[1] = reentries.load(Ordering::SeqCst);
        bytes.read_at(&mut MemoryWriter::new(), 0, &mut [0; 2]);
        seen[2] = reentries.load(Ordering::SeqCst);
        bytes.write_array_at(&mut MemoryWriter::new(), 0, [1_u8; 2]);
        seen[3] = reentries.load(Ordering::SeqCst);
        bytes.write_at(&mut MemoryWriter::new(), 0, &[1]);
        seen[4] = reentries.load(Ordering::SeqCst);
        assert_eq!(
            (seen, hostile::lies_told()),
            (wanted, 1),
            "At({at}): told inside len, read_array_at, read_at, write_array_at or write_at, in that order"
        );
    }
    hostile::plan_bytes(BytesLie {
        way: BytesWay::Reenter,
        when: When::At(1),
    });
    assert_eq!(
        (calls(&mut bytes, &reentries, 4), hostile::lies_told()),
        (vec![0, 1, 1, 1], 1),
        "At(1): call 1 only"
    );
    hostile::plan_bytes(BytesLie {
        way: BytesWay::Reenter,
        when: When::Every(2),
    });
    assert_eq!(
        (calls(&mut bytes, &reentries, 5), hostile::lies_told()),
        (vec![1, 1, 2, 2, 3], 3),
        "Every(2): calls 0, 2 and 4 of the new plan"
    );
    let (blocks, length) = blocks_of(|| LyingBytes::lying(BytesWay::Block, 0).len());
    assert_eq!(
        (blocks, length),
        (0, 64),
        "a plan of re-entering bytes makes no blocking lie block"
    );
    hostile::plan_bytes(BytesLie {
        way: BytesWay::Reenter,
        when: When::Every(0),
    });
    assert_eq!(
        (calls(&mut bytes, &reentries, 3), hostile::lies_told()),
        (vec![0, 0, 0], 0),
        "Every(0): none"
    );
    let lying = BytesLie {
        way: BytesWay::Reenter,
        when: When::Every(1),
    };
    hostile::plan_bytes(lying);
    hostile::plan(None);
    assert_eq!(
        (calls(&mut bytes, &reentries, 3), hostile::lies_told()),
        (vec![0, 0, 0], 0),
        "an honest plan after a lying plan of bytes: none"
    );
    hostile::plan_bytes(lying);
    hostile::plan(Some(Lie {
        site: Site::Method,
        way: Way::Reenter,
        when: When::Every(1),
    }));
    assert_eq!(
        (calls(&mut bytes, &reentries, 3), hostile::lies_told()),
        (vec![0, 0, 0], 0),
        "a plan of the methods after a lying plan of bytes: none in the bytes"
    );
    hostile::plan_bytes(lying);
    hostile::plan_both(
        Lie {
            site: Site::Method,
            way: Way::Reenter,
            when: When::Every(1),
        },
        Lie {
            site: Site::Hash,
            way: Way::Reenter,
            when: When::Every(1),
        },
    );
    assert_eq!(
        (calls(&mut bytes, &reentries, 3), hostile::lies_told()),
        (vec![0, 0, 0], 0),
        "a plan of two lies after a lying plan of bytes: none in the bytes"
    );
    hostile::plan(Some(Lie {
        site: Site::Drop,
        way: Way::Reenter,
        when: When::Every(1),
    }));
    hostile::plan_bytes(BytesLie {
        way: BytesWay::Reenter,
        when: When::Every(0),
    });
    drop(hostile::HostileBytes::new());
    assert_eq!(
        (hostile::calls_at(Site::Drop), hostile::lies_told()),
        (1, 0),
        "a plan of bytes after a plan of the drops: a drop counted, none told"
    );
    hostile::plan(Some(Lie {
        site: Site::Method,
        way: Way::Reenter,
        when: When::Every(1),
    }));
    let (blocks, _) = blocks_of(|| LyingBytes::lying(BytesWay::Block, 0).len());
    assert_eq!(
        blocks, 0,
        "a plan of re-entering methods makes no blocking lie block"
    );
    hostile::plan(Some(Lie {
        site: Site::Method,
        way: Way::Block,
        when: When::At(0),
    }));
    let (blocks, _) = blocks_of(|| LyingBytes::lying(BytesWay::Block, 0).len());
    assert_eq!(
        blocks, 1,
        "a plan of blocking methods makes a blocking lie block"
    );
    hostile::on_reentry(None);
    hostile::plan_bytes(BytesLie {
        way: BytesWay::Block,
        when: When::At(0),
    });
    let (blocks, _) = blocks_of(|| hostile::HostileBytes::new().len());
    assert_eq!(
        (blocks, hostile::lies_told()),
        (1, 1),
        "a planned block of bytes blocks once, at call 0"
    );
    hostile::plan(None);
    drop(bytes);
}
