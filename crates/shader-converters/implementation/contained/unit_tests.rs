//! The contained converters' own tests of what the shared suite cannot reach: the memory bound, and the
//! pool of instances that conversions on many threads share.

use super::*;
use std::sync::mpsc;
use std::sync::{Arc, Barrier};
use std::time::Duration;
use wcontainers_shader_converters::NO_FLAGS;

/// Held by each test that takes instances of the pool, so that one test's count of them is not
/// another's.
static POOL: Mutex<()> = Mutex::new(());

/// A shader every conversion here reads: `texels.hlsl`'s `cs_texels`, as the shared suite has it.
const TEXELS: &[u8] = include_bytes!("../../conformance/shaders/cs_texels.dxil");

/// Far longer than a conversion of `TEXELS` takes while an instance is free.
const PATIENCE: Duration = Duration::from_secs(120);

/// The instances the pool holds, as `loaded` makes it.
fn pool_instances() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from)
}

/// Converts `TEXELS` on a thread of its own and says whether it finished within `PATIENCE`, with
/// what it gave.
fn converted_in_time() -> Option<Result<Buffers, Failure>> {
    let (sent, received) = mpsc::channel();
    std::thread::spawn(move || {
        let converters = ContainedShaderConverters::new(());
        let _ = sent.send(converters.call(Function::DxilDeclaredRegisters, TEXELS, NO_FLAGS));
    });
    received.recv_timeout(PATIENCE).ok()
}

/// A write's vectors are taken whole and in order, and the count it answers is all their bytes: two
/// vectors of three and four bytes at addresses 32 and 40 of memory whose vector table is at 16.
#[test]
fn a_write_takes_every_byte_of_every_vector() {
    let mut data = vec![0u8; 64];
    for (i, (base, len)) in [(32u32, 3u32), (40, 4)].into_iter().enumerate() {
        let at = 16 + i * 8;
        data[at..at + 4].copy_from_slice(&base.to_le_bytes());
        data[at + 4..at + 8].copy_from_slice(&len.to_le_bytes());
    }
    data[32..35].copy_from_slice(b"abc");
    data[40..44].copy_from_slice(b"defg");
    let (kept, written) = gathered(&data, 16, 2).unwrap();
    assert_eq!((kept, written), (b"abcdefg".to_vec(), 7));
}

/// Growth up to the bound is allowed; growth past it is refused, and from then on every growth of the
/// same run is refused.
#[test]
fn the_memory_bound_refuses_growth_past_it_for_the_rest_of_the_run() {
    let mut state = State::default();
    assert!(state.memory_growing(0, MEMORY_BOUND, None).unwrap());
    assert!(!state.past_memory_bound);
    assert!(!state.memory_growing(0, MEMORY_BOUND + 1, None).unwrap());
    assert!(state.past_memory_bound);
    assert!(!state.memory_growing(0, 1, None).unwrap());
}

/// A shader larger than the memory bound ends its conversion by that bound.
#[test]
fn a_shader_past_the_memory_bound_ends_by_it() {
    let _pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
    let large = vec![0u8; MEMORY_BOUND + 1];
    let ended = ContainedShaderConverters::new(()).call(Function::DxilViews, &large, NO_FLAGS);
    assert_eq!(
        ended,
        Err(Failure::Ended(format!(
            "dxil-spirv ran past its memory bound of {MEMORY_BOUND} bytes"
        )))
    );
}

/// A conversion waits while no more instances went back than it saw, until one does; one that saw fewer than have
/// gone back by now does not wait, as one may be free.
#[test]
fn a_wait_ends_with_an_instance_that_went_back_since() {
    let _pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
    returned();
    let now = *RETURNED.0.lock().unwrap_or_else(|e| e.into_inner());
    let waited = |seen: u64| {
        let (sent, passed) = mpsc::channel();
        std::thread::spawn(move || {
            wait_past(seen);
            let _ = sent.send(());
        });
        passed
    };
    assert_eq!(waited(now - 1).recv_timeout(PATIENCE), Ok(()));
    let waiting = waited(now);
    let early = waiting.recv_timeout(Duration::from_secs(1));
    assert_eq!(early, Err(mpsc::RecvTimeoutError::Timeout));
    returned();
    assert_eq!(waiting.recv_timeout(PATIENCE), Ok(()));
}

/// The pool's instances go back when a thread's last value is dropped, while the thread lives on; and
/// a conversion that finds every instance taken waits, then starts once one goes back.
#[test]
fn instances_go_back_to_the_pool_and_waiting_conversions_start() {
    let _pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
    let n = pool_instances();
    // Every instance taken and given back by threads that then stay alive: a further conversion
    // finds them all free.
    let alive = Arc::new(Barrier::new(n + 1));
    let done = Arc::new(Barrier::new(n + 1));
    let threads: Vec<_> = (0..n)
        .map(|_| {
            let (alive, done) = (alive.clone(), done.clone());
            std::thread::spawn(move || {
                let converters = ContainedShaderConverters::new(());
                let held = converters.call(Function::DxilDeclaredRegisters, TEXELS, NO_FLAGS);
                drop(converters);
                alive.wait();
                done.wait();
                held
            })
        })
        .collect();
    alive.wait();
    let after = converted_in_time().expect("a conversion while every thread lives on");
    done.wait();
    let first = threads
        .into_iter()
        .map(|t| t.join().unwrap())
        .collect::<Vec<_>>();
    assert!(first.iter().all(|f| f == &after), "{first:?} {after:?}");
    assert!(after.is_ok(), "{after:?}");
    // Every instance held by a live value: a further conversion waits until one goes back.
    let holding = Arc::new(Barrier::new(n + 1));
    let (release, released) = mpsc::channel::<()>();
    let released = Arc::new(std::sync::Mutex::new(released));
    let holders: Vec<_> = (0..n)
        .map(|_| {
            let (holding, released) = (holding.clone(), released.clone());
            std::thread::spawn(move || {
                let converters = ContainedShaderConverters::new(());
                let held = converters.call(Function::DxilDeclaredRegisters, TEXELS, NO_FLAGS);
                holding.wait();
                let _ = released.lock().unwrap().recv();
                drop(converters);
                held
            })
        })
        .collect();
    holding.wait();
    let (sent, waited) = mpsc::channel();
    std::thread::spawn(move || {
        let converters = ContainedShaderConverters::new(());
        let _ = sent.send(converters.call(Function::DxilDeclaredRegisters, TEXELS, NO_FLAGS));
    });
    assert!(
        waited.recv_timeout(Duration::from_secs(2)).is_err(),
        "a conversion started with every instance held"
    );
    release.send(()).unwrap();
    let late = waited
        .recv_timeout(PATIENCE)
        .expect("a start once an instance went back");
    assert_eq!(late, after);
    for _ in 1..n {
        release.send(()).unwrap();
    }
    for h in holders {
        assert_eq!(h.join().unwrap(), after);
    }
}

/// What a conversion of the shader changed so that an assertion fails gives.
fn stated() -> Result<Buffers, Failure> {
    Err(Failure::Ended(format!(
        "dxil-spirv stopped: wasm trap: wasm `unreachable` instruction executed: {} failed at \
         dxil-spirv/third_party/bc-decoder/llvm_decoder.cpp:90",
        wcontainers_shader_converters_conformance::MAGIC_ASSERTION
    )))
}

/// A failed assertion ends the conversion with what the converter wrote to standard error after the
/// trap it ends by, and the next call on the same value starts a fresh instance.
#[test]
fn a_failed_assertion_ends_the_run_with_what_it_wrote() {
    let _pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
    let changed = wcontainers_shader_converters_conformance::texels_without_bitcode_magic();
    // The calls run on a thread of their own, each awaited for `PATIENCE`: a write the host counted
    // short would keep the module writing, and the run would end only by its fuel. Such a run keeps
    // its instance, which every later test of the pool waits for, so the binary ends there, failed.
    let (sent, received) = mpsc::channel();
    std::thread::spawn(move || {
        let converters = ContainedShaderConverters::new(());
        for _ in 0..2 {
            let _ = sent.send(converters.call(Function::DxilToSpirv, &changed, NO_FLAGS));
        }
        let _ = sent.send(converters.call(Function::DxilDeclaredRegisters, TEXELS, NO_FLAGS));
    });
    let next = |what: &str| {
        received.recv_timeout(PATIENCE).unwrap_or_else(|_| {
            eprintln!("{what} did not end within {PATIENCE:?}");
            std::process::exit(1)
        })
    };
    for run in 0..2 {
        assert_eq!(
            next("a conversion of the changed shader"),
            stated(),
            "run {run}"
        );
    }
    let [registers, none] = next("the registers' read").unwrap();
    // Seven resources, three words each.
    assert_eq!((registers.len(), none.len()), (7 * 3 * 4, 0));
}

/// A start that fails, and a run that ends, give their instance back at once: each counts one back, so that a
/// conversion waiting for one starts, and the thread keeps none.
#[test]
fn an_ended_conversion_gives_its_instance_back_at_once() {
    let _pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
    let returned = || *RETURNED.0.lock().unwrap_or_else(|e| e.into_inner());
    let large = vec![0u8; MEMORY_BOUND + 1];
    let changed = wcontainers_shader_converters_conformance::texels_without_bitcode_magic();
    let converters = ContainedShaderConverters::new(());
    for (function, shader) in [
        (Function::DxilViews, &large),
        (Function::DxilToSpirv, &changed),
    ] {
        let before = returned();
        let ended = converters.call(function, shader, NO_FLAGS);
        assert!(matches!(ended, Err(Failure::Ended(_))), "{ended:?}");
        assert_eq!(returned(), before + 1, "{function:?}");
        assert!(SESSION.with_borrow(Option::is_none), "{function:?}");
    }
}

/// A thread that holds the pool's last instance and reads another shader gives the first one's back before it
/// takes one for the other, so it does not wait for itself.
#[test]
fn the_last_instance_goes_from_one_shader_to_the_next() {
    let _pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
    let others = pool_instances() - 1;
    let holding = Arc::new(Barrier::new(others + 1));
    let done = Arc::new(Barrier::new(others + 1));
    let holders: Vec<_> = (0..others)
        .map(|_| {
            let (holding, done) = (holding.clone(), done.clone());
            std::thread::spawn(move || {
                let converters = ContainedShaderConverters::new(());
                let held = converters.call(Function::DxilDeclaredRegisters, TEXELS, NO_FLAGS);
                holding.wait();
                done.wait();
                held.is_ok()
            })
        })
        .collect();
    holding.wait();
    let (sent, received) = mpsc::channel();
    std::thread::spawn(move || {
        let converters = ContainedShaderConverters::new(());
        let first = converters.call(Function::DxilDeclaredRegisters, TEXELS, NO_FLAGS);
        // The same shader with a byte past its end is another.
        let mut longer = TEXELS.to_vec();
        longer.push(0);
        let second = converters.call(Function::DxilDeclaredRegisters, &longer, NO_FLAGS);
        let _ = sent.send((first, second));
    });
    let both = received.recv_timeout(PATIENCE);
    done.wait();
    assert!(holders.into_iter().all(|h| h.join().unwrap()));
    let (first, second) =
        both.expect("a second shader's start while the thread held the last instance");
    assert!(first.is_ok(), "{first:?}");
    assert!(!matches!(second, Err(Failure::Ended(_))), "{second:?}");
}

/// What an earlier call on the same shader wrote, and whether it asked for too much memory, is not said of the next
/// one.
#[test]
fn a_call_answers_for_itself_alone() {
    let _pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
    let changed = wcontainers_shader_converters_conformance::texels_without_bitcode_magic();
    let converters = ContainedShaderConverters::new(());
    // No DXBC program: refused, and its instance kept for the next call.
    let refused = converters.call(Function::DxbcToIr, &changed, NO_FLAGS);
    assert!(matches!(refused, Err(Failure::Refused(_))), "{refused:?}");
    SESSION.with_borrow_mut(|session| {
        let state = session
            .as_mut()
            .expect("the instance kept")
            .store
            .data_mut();
        state.error.extend_from_slice(b"what an earlier call wrote");
        state.past_memory_bound = true;
    });
    let ended = converters.call(Function::DxilToSpirv, &changed, NO_FLAGS);
    assert_eq!(ended, stated());
}
