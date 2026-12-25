//! The contained converters' own tests of what the shared suite cannot reach: the memory bound, and the
//! pool of instances that conversions on many threads share.

use super::*;
use std::sync::Barrier;
use std::sync::mpsc;
use std::time::Duration;
use wcontainers_shader_converters::NO_FLAGS;

/// A shader every conversion here reads: `texels.hlsl`'s `cs_texels`, as the shared suite has it.
const TEXELS: &[u8] = include_bytes!("../../conformance/shaders/cs_texels.dxil");

/// Far longer than a conversion of `TEXELS` takes while an instance is free.
const PATIENCE: Duration = Duration::from_secs(120);

/// A test's own pool, which no thread another test left behind takes from or gives back to.
fn pool(instances: u32) -> Arc<Pool> {
    Arc::new(Pool::new(instances))
}

/// How many of `pool`'s instances are free.
fn free(pool: &Pool) -> u32 {
    *pool.free.lock().unwrap()
}

/// Reads `TEXELS`' declared registers through `converters`.
fn registers(converters: &ContainedShaderConverters) -> Result<Buffers, Failure> {
    converters.call(Function::DxilDeclaredRegisters, TEXELS, NO_FLAGS)
}

/// What `work` gives on a thread of its own, once it is done.
fn beside<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> mpsc::Receiver<T> {
    let (sent, received) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sent.send(work());
    });
    received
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
    let large = vec![0u8; MEMORY_BOUND + 1];
    let converters = ContainedShaderConverters::of(&pool(1));
    let ended = converters.call(Function::DxilViews, &large, NO_FLAGS);
    assert_eq!(
        ended,
        Err(Failure::Ended(format!(
            "dxil-spirv ran past its memory bound of {MEMORY_BOUND} bytes"
        )))
    );
}

/// A pool gives out as many permits as it has instances, then makes the next asker wait until one is dropped.
#[test]
fn a_permit_past_the_last_instance_waits_for_one_dropped() {
    let pool = pool(2);
    let [first, second] = [pool.permit(), pool.permit()];
    assert_eq!(free(&pool), 0);
    let asked = {
        let pool = pool.clone();
        beside(move || pool.permit())
    };
    let early = asked.recv_timeout(Duration::from_secs(1));
    assert!(matches!(early, Err(mpsc::RecvTimeoutError::Timeout)));
    drop(first);
    let third = asked
        .recv_timeout(PATIENCE)
        .expect("a permit once one is dropped");
    assert_eq!(free(&pool), 0);
    drop((second, third));
    assert_eq!(free(&pool), 2);
}

/// Whoever holds a permit finds an instance: of a pool of one, whose instance goes from a conversion that succeeded, and
/// from one that failed to start, to a conversion waiting for it on another thread.
#[test]
fn an_instance_is_back_before_its_permit() {
    let past = format!("dxil-spirv ran past its memory bound of {MEMORY_BOUND} bytes");
    let failure = |started: Result<Session, Failure>| started.err().map(|e| format!("{e:?}"));
    let past = failure(Err(Failure::Ended(past)));
    for (shader, ended) in [
        (Arc::new(TEXELS.to_vec()), None),
        (Arc::new(vec![0u8; MEMORY_BOUND + 1]), past),
    ] {
        let pool = pool(1);
        for round in 0..200 {
            // Both wait for this one, and the first to have waited is the first to have it.
            let held = pool.permit();
            let first = {
                let (pool, shader) = (pool.clone(), shader.clone());
                beside(move || failure(started(&pool, Function::DxilViews, &shader)))
            };
            std::thread::sleep(Duration::from_millis(1));
            let next = {
                let pool = pool.clone();
                beside(move || failure(started(&pool, Function::DxilViews, TEXELS)))
            };
            drop(held);
            let got = [first, next].map(|answer| answer.recv_timeout(PATIENCE));
            assert_eq!(got, [Ok(ended.clone()), Ok(None)], "round {round}");
        }
    }
}

/// Each permit given back wakes a conversion that waits for one: two given back together, two.
#[test]
fn two_permits_given_back_together_wake_two_that_wait() {
    let pool = pool(2);
    for round in 0..50 {
        let both = [pool.permit(), pool.permit()];
        let waiting = [(); 2].map(|()| {
            let pool = pool.clone();
            beside(move || pool.permit())
        });
        // Long enough for both to wait, in most rounds.
        std::thread::sleep(Duration::from_millis(10));
        drop(both);
        // The first permit is held here until the second has come.
        let given = waiting.map(|permit| permit.recv_timeout(PATIENCE).ok());
        assert!(given.iter().all(Option::is_some), "round {round}");
    }
}

/// The process' own pool holds an instance for each thread the host runs. They go back when a thread's last value is
/// dropped, while the thread lives on; and a conversion that finds every instance taken waits, then starts once one
/// goes back.
#[test]
fn instances_go_back_to_the_pool_and_waiting_conversions_start() {
    // No other test here takes from the process' pool.
    let further = || beside(|| registers(&ContainedShaderConverters::new(())));
    let n = std::thread::available_parallelism().map_or(1, usize::from);
    // Every instance taken and given back by threads that then stay alive: a further conversion
    // finds them all free.
    let alive = Arc::new(Barrier::new(n + 1));
    let done = Arc::new(Barrier::new(n + 1));
    let threads: Vec<_> = (0..n)
        .map(|_| {
            let (alive, done) = (alive.clone(), done.clone());
            std::thread::spawn(move || {
                let converters = ContainedShaderConverters::new(());
                let held = registers(&converters);
                drop(converters);
                alive.wait();
                done.wait();
                held
            })
        })
        .collect();
    alive.wait();
    let after = further().recv_timeout(PATIENCE);
    let after = after.expect("a conversion while every thread lives on");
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
    let released = Arc::new(Mutex::new(released));
    let holders: Vec<_> = (0..n)
        .map(|_| {
            let (holding, released) = (holding.clone(), released.clone());
            std::thread::spawn(move || {
                let converters = ContainedShaderConverters::new(());
                let held = registers(&converters);
                holding.wait();
                let _ = released.lock().unwrap().recv();
                drop(converters);
                held
            })
        })
        .collect();
    holding.wait();
    let waited = further();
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
/// trap it ends by, and the next call on the same value starts a fresh instance, of a pool of one.
#[test]
fn a_failed_assertion_ends_the_run_with_what_it_wrote() {
    let pool = pool(1);
    let changed = wcontainers_shader_converters_conformance::texels_without_bitcode_magic();
    // On a thread of their own, awaited for `PATIENCE`: a write the host counted short would keep the module writing,
    // and the run would end only by its fuel.
    let runs = beside(move || {
        let converters = ContainedShaderConverters::of(&pool);
        let ended = [(); 2].map(|()| converters.call(Function::DxilToSpirv, &changed, NO_FLAGS));
        (ended, registers(&converters))
    });
    let (ended, read) = runs.recv_timeout(PATIENCE).expect("three runs that end");
    assert_eq!(ended, [stated(), stated()]);
    let [registers, none] = read.unwrap();
    // Seven resources, three words each.
    assert_eq!((registers.len(), none.len()), (7 * 3 * 4, 0));
}

/// A start that fails, and a run that ends, give their instance back at once, so that a conversion waiting for one
/// starts, and the thread keeps none.
#[test]
fn an_ended_conversion_gives_its_instance_back_at_once() {
    let pool = pool(1);
    let large = vec![0u8; MEMORY_BOUND + 1];
    let changed = wcontainers_shader_converters_conformance::texels_without_bitcode_magic();
    let converters = ContainedShaderConverters::of(&pool);
    for (function, shader) in [
        (Function::DxilViews, &large),
        (Function::DxilToSpirv, &changed),
    ] {
        let ended = converters.call(function, shader, NO_FLAGS);
        assert!(matches!(ended, Err(Failure::Ended(_))), "{ended:?}");
        assert_eq!(free(&pool), 1, "{function:?}");
        assert!(SESSION.with_borrow(Option::is_none), "{function:?}");
        let other = pool.clone();
        let further = beside(move || registers(&ContainedShaderConverters::of(&other)));
        let further = further.recv_timeout(PATIENCE);
        assert!(further.expect("a start").is_ok(), "{function:?}");
    }
}

/// A thread that holds the pool's last instance and reads another shader gives the first one's back before it
/// takes one for the other, so it does not wait for itself.
#[test]
fn the_last_instance_goes_from_one_shader_to_the_next() {
    let pool = pool(1);
    let both = beside(move || {
        let converters = ContainedShaderConverters::of(&pool);
        let first = registers(&converters);
        // The same shader with a byte past its end is another.
        let mut longer = TEXELS.to_vec();
        longer.push(0);
        let second = converters.call(Function::DxilDeclaredRegisters, &longer, NO_FLAGS);
        (first, second)
    });
    let (first, second) = both
        .recv_timeout(PATIENCE)
        .expect("a second shader's start while the thread held the last instance");
    assert!(first.is_ok(), "{first:?}");
    assert!(!matches!(second, Err(Failure::Ended(_))), "{second:?}");
}

/// Calls on one shader share the thread's instance, whichever value makes them, and a value of another pool takes one
/// of its own pool.
#[test]
fn a_shaders_calls_share_an_instance_of_their_own_pool() {
    let [a, b] = [pool(2), pool(2)];
    let values = [&a, &a, &b].map(ContainedShaderConverters::of);
    for (value, left) in values.iter().zip([[1, 2], [1, 2], [2, 1]]) {
        assert!(registers(value).is_ok());
        assert_eq!([free(&a), free(&b)], left);
    }
    // The thread's last value gives its instance back, no other.
    for (left, value) in values.into_iter().enumerate().rev() {
        assert_eq!([free(&a), free(&b)], [2, 1], "{left} beside it");
        drop(value);
    }
    assert_eq!([free(&a), free(&b)], [2, 2]);
}

/// What an earlier call on the same shader wrote, and whether it asked for too much memory, is not said of the next
/// one.
#[test]
fn a_call_answers_for_itself_alone() {
    let changed = wcontainers_shader_converters_conformance::texels_without_bitcode_magic();
    let converters = ContainedShaderConverters::of(&pool(1));
    // No DXBC program: refused, and its instance kept for the next call.
    let refused = converters.call(Function::DxbcToIr, &changed, NO_FLAGS);
    assert!(matches!(refused, Err(Failure::Refused(_))), "{refused:?}");
    SESSION.with_borrow_mut(|session| {
        let state = session
            .as_mut()
            .expect("the instance kept")
            .held
            .store
            .data_mut();
        state.error.extend_from_slice(b"what an earlier call wrote");
        state.past_memory_bound = true;
    });
    let ended = converters.call(Function::DxilToSpirv, &changed, NO_FLAGS);
    assert_eq!(ended, stated());
}

/// Calls on one shader run in one instance, whose bound of instructions they share: a second call leaves less than the first,
/// and one on another shader starts from the whole of it.
#[test]
fn calls_on_one_shader_run_in_one_instance() {
    let converters = ContainedShaderConverters::of(&pool(2));
    let left = || {
        SESSION.with_borrow(|session| {
            let held = &session.as_ref().expect("an instance kept").held;
            held.store.get_fuel().unwrap()
        })
    };
    let mut other = TEXELS.to_vec();
    other.push(0);
    let read = |shader: &[u8]| {
        let _ = converters.call(Function::DxilDeclaredRegisters, shader, NO_FLAGS);
        left()
    };
    let [first, second, third] = [(); 3].map(|()| read(TEXELS));
    assert!(first > second && second > third, "{first} {second} {third}");
    assert!(read(&other) > second);
    assert_eq!(read(TEXELS), first);
}

/// What a conversion writes to standard error is kept up to 4 KiB in all, however many writes it comes in.
#[test]
fn what_a_conversion_writes_is_kept_to_its_bound() {
    let pool = pool(1);
    let changed = wcontainers_shader_converters_conformance::texels_without_bitcode_magic();
    let mut session = started(&pool, Function::DxilToSpirv, &changed).expect("a session");
    session.held.store.data_mut().error = vec![b'x'; KEPT_ERROR_BYTES - 1];
    let run = run(&mut session, Function::DxilToSpirv, NO_FLAGS);
    assert!(matches!(run, Err(Run::Ended(_))));
    assert_eq!(session.held.store.data().error.len(), KEPT_ERROR_BYTES);
}
