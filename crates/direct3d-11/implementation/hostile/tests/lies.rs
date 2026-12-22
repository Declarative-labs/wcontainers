//! The hostile implementation set (src/glue_hostile.rs) through both glues, for every safe trait src/trust.rs lists:
//! the caller's bytes (lengths that change, re-entry, calls that never return; never a panic, as the buffer traits never
//! unwind), the implementation's methods and its objects' `Drop` (panics, re-entry, calls that never return), the bytes
//! its Map lends (re-entry, calls that never return, lying lengths and contents), its objects' `PartialEq` and `Hash`,
//! which the glue asks to find the object served for an
//! equal value (panics, re-entry, calls that never return, and answers equal always, never, or one hash for all), and
//! their `Clone`, which panics and must never be asked. The generated
//! driver calls every method the calling glue carries on every object it could make. Each test prints `LIE <what>: ...`.
//! A report of AddressSanitizer, a hang (`LIE HANG`, or the run's time limit) or a crash other than a caught panic is a
//! failure. Run one test per process.

#![forbid(unsafe_code)]

use std::sync::{Arc, Once};
use std::thread;
use std::time::{Duration, Instant};
use wcontainers_memory_write_logs::memory_writer::MemoryWriter;

use wcontainers_component_object_model::structures::Hmodule;
use wcontainers_direct3d_11::enumerations::{CreateDeviceFlag, Map, Usage};
use wcontainers_direct3d_11::names::{
    ID3D11_DEVICE_CONTEXT_GET_DATA, ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS,
    ID3D11_DEVICE_CONTEXT_UNMAP, ID3D11_DEVICE_CONTEXT_UPDATE_SUBRESOURCE,
    ID3D11_DEVICE_CREATE_INPUT_LAYOUT, ID3D11_DEVICE_CREATE_RASTERIZER_STATE,
    ID3D11_DEVICE_CREATE_TEXTURE_2D,
};
use wcontainers_direct3d_11::structures::{
    BufferDesc, Texture1DDesc, Texture2DDesc, Texture3DDesc,
};
use wcontainers_direct3d_11::{Device as _, DeviceContext as _, Direct3D11 as _, ResourceRef};
use wcontainers_direct3d_11_hostile::{
    self as hostile, BytesLie, BytesWay, Driven, Fuzzed, Lie, LyingBytes, Objects, Rng, Site, Way,
    When, drive, fuzz, make_all,
};
use wcontainers_direct3d_common::enumerations::{DriverType, FeatureLevel};
use wcontainers_directx_graphics_infrastructure::enumerations::Format;
use wcontainers_directx_graphics_infrastructure::names::{
    IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_HWND, IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
};
use wcontainers_directx_graphics_infrastructure::structures::SampleDesc;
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
/// D3D_FEATURE_LEVEL_11_0 and D3D11_SDK_VERSION.
const LEVELS: [FeatureLevel; 1] = [FeatureLevel(0xb000)];
const SDK_VERSION: u32 = 7;
/// D3D11_MAP_READ, WRITE, READ_WRITE and WRITE_DISCARD.
const MAP_TYPES: [Map; 4] = [Map(1), Map(2), Map(3), Map(4)];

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

/// Every object the makers can make, with a buffer and a texture of valid descriptions given first (a maker passes
/// zeros, which the glue refuses), so that the views and the rest are made from them.
fn world() -> Objects {
    let mut objects = Objects::new();
    make_all(&mut objects);
    seed_resources(&mut objects);
    make_all(&mut objects);
    objects
}

/// Gives a buffer and a texture of valid descriptions where none is held.
fn seed_resources(objects: &mut Objects) {
    let made = objects.device().map(|device| {
        let buffer = if objects.buffer().is_none() {
            device.create_buffer(&buffer_desc(), None).ok()
        } else {
            None
        };
        let texture = if objects.texture_2d().is_none() {
            device.create_texture_2d(&texture_desc(), &[]).ok()
        } else {
            None
        };
        (buffer, texture)
    });
    if let Some((buffer, texture)) = made {
        if let Some(buffer) = buffer {
            objects.put_buffer(buffer);
        }
        if let Some(texture) = texture {
            objects.put_texture_2d(texture);
        }
    }
}

fn texture_desc() -> Texture2DDesc {
    Texture2DDesc {
        width: 4,
        height: 4,
        mip_levels: 1,
        array_size: 1,
        format: Format(28),
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        usage: Usage(0),
        bind_flags: 0x28,
        cpu_access_flags: 0,
        misc_flags: 0,
    }
}

fn honest() -> LyingBytes {
    LyingBytes::lengths(&[64])
}

fn plan(site: Site, way: Way, when: When) {
    hostile::plan(Some(Lie { site, way, when }));
}

/// Honest again; prints what is left alive, and fails when the glue asked a trait it never asks.
fn settle(what: &str, before: i64) {
    hostile::plan(None);
    hostile::on_reentry(None);
    let never = hostile::never_asked_calls();
    println!(
        "LIE {what}: objects of the implementation alive {} (before {before}), never-asked calls {never}",
        hostile::live()
    );
    assert_eq!(never, 0, "the glue asked an implementation's Clone");
}

fn show(what: &str, driven: Driven) {
    println!(
        "LIE {what}: called {}, skipped {}, panicked back {}",
        driven.called, driven.skipped, driven.panicked
    );
}

/// How many calls of the implementation's methods an honest world and drive make.
fn honest_calls() -> u64 {
    hostile::plan(None);
    let objects = world();
    let _ = drive(&objects, &honest);
    drop(objects);
    hostile::calls_at(Site::Method)
}

/// The calls `At` tries: about `samples` of them, spread over `total`.
fn sampled(total: u64, samples: u64) -> impl Iterator<Item = u64> {
    let step = (total / samples.max(1)).max(1);
    (0..total).step_by(usize::try_from(step).unwrap_or(1))
}

/// Runs `blocked` on a thread while blocking lies block; each time a call is blocked, runs `others` here, which must end
/// within `OTHERS_WITHIN`, then releases the blocked call. Returns how many blocks were met and the longest `others`.
fn while_blocked(
    rounds: usize,
    blocked: impl FnOnce() + Send + 'static,
    others: impl Fn(),
) -> (usize, Duration) {
    hostile::set_blocking(true);
    let mut seen = hostile::blocks_begun();
    let worker = thread::spawn(blocked);
    let mut met = 0;
    let mut longest = Duration::ZERO;
    for _ in 0..rounds {
        // A new block, or the worker's end.
        let start = Instant::now();
        while hostile::blocks_begun() == seen
            && !worker.is_finished()
            && start.elapsed() < MET_WITHIN
        {
            thread::sleep(Duration::from_millis(1));
        }
        if hostile::blocks_begun() == seen {
            break;
        }
        seen = hostile::blocks_begun();
        met += 1;
        let began = Instant::now();
        within("other calls while one is blocked", OTHERS_WITHIN, &others);
        longest = longest.max(began.elapsed());
        hostile::release();
    }
    hostile::set_blocking(false);
    within("the blocked call after its release", OTHERS_WITHIN, || {
        let _ = worker.join();
    });
    (met, longest)
}

#[test]
fn an_honest_drive_reaches_every_method() {
    let _serial = serial();
    quiet();
    let before = hostile::live();
    let objects = world();
    println!("LIE honest: kinds with an object {}", objects.kinds_held());
    let driven = within("an honest drive", OTHERS_WITHIN, || {
        drive(&objects, &honest)
    });
    show("honest", driven);
    println!(
        "LIE honest: calls of the implementation's methods {}",
        hostile::calls_at(Site::Method)
    );
    assert!(driven.called > 0);
    drop(objects);
    settle("honest", before);
}

#[test]
fn the_callers_bytes_change_their_length_on_every_call() {
    let _serial = serial();
    quiet();
    let before = hostile::live();
    let objects = world();
    let sequences: [&[u64]; 9] = [
        &[0, 8],
        &[8, 0],
        &[16, 4096],
        &[4096, 16],
        &[u64::MAX],
        &[1 << 40, 0],
        &[0],
        &[3, 1 << 20],
        &[1 << 20, 3],
    ];
    for lengths in sequences {
        let driven = within("a drive with changing lengths", OTHERS_WITHIN, || {
            drive(&objects, &|| LyingBytes::lengths(lengths))
        });
        show(&format!("caller's bytes, lengths {lengths:?}"), driven);
    }
    drop(objects);
    settle("caller's bytes, lengths", before);
}

#[test]
fn the_callers_bytes_reenter_the_glue() {
    let _serial = serial();
    quiet();
    let before = hostile::live();
    let shared = Arc::new(world());
    // A call back into the glue from inside the bytes: every method again, on the same objects.
    let inner = Arc::clone(&shared);
    hostile::on_reentry(Some(Arc::new(move || {
        let _ = drive(&inner, &honest);
    })));
    for at in 0..3 {
        let driven = within("a drive with re-entering bytes", OTHERS_WITHIN * 5, || {
            drive(&shared, &|| LyingBytes::lying(BytesWay::Reenter, at))
        });
        show(&format!("caller's bytes, re-enter at call {at}"), driven);
    }
    hostile::on_reentry(None);
    drop(shared);
    settle("caller's bytes, re-enter", before);
}

#[test]
fn the_callers_bytes_never_return() {
    let _serial = serial();
    quiet();
    let before = hostile::live();
    for at in 0..2 {
        let (met, longest) = while_blocked(
            256,
            move || {
                let objects = world();
                let _ = drive(&objects, &|| LyingBytes::lying(BytesWay::Block, at));
            },
            || {
                let objects = world();
                let _ = drive(&objects, &honest);
            },
        );
        println!(
            "LIE caller's bytes, never return at call {at}: blocked {met} times, every other drive ended (longest {longest:?})"
        );
    }
    settle("caller's bytes, never return", before);
}

#[test]
fn the_implementations_methods_panic() {
    let _serial = serial();
    quiet();
    let before = hostile::live();
    let total = honest_calls();
    println!("LIE implementation's methods: an honest world and drive make {total} calls");
    let mut whens: Vec<When> = [1, 2, 3, 5, 7, 11].into_iter().map(When::Every).collect();
    whens.extend(sampled(total, 150).map(When::At));
    let mut panicked = 0;
    for when in &whens {
        plan(Site::Method, Way::Panic, *when);
        let objects = world();
        let driven = within("a drive with panicking methods", OTHERS_WITHIN, || {
            drive(&objects, &honest)
        });
        panicked += hostile::lies_told();
        drop(objects);
        let _ = driven;
    }
    println!(
        "LIE implementation's methods, panic: {} plans, {panicked} panics told, every one caught",
        whens.len()
    );
    settle("implementation's methods, panic", before);
}

#[test]
fn the_implementations_methods_reenter_the_glue() {
    let _serial = serial();
    quiet();
    let before = hostile::live();
    let total = honest_calls();
    // A call back into the glue from inside a method: a new world made and driven, then dropped.
    hostile::on_reentry(Some(Arc::new(|| {
        let objects = world();
        let _ = drive(&objects, &honest);
    })));
    let mut told = 0;
    let mut whens: Vec<When> = vec![When::Every(97), When::Every(211)];
    whens.extend(sampled(total, 40).map(When::At));
    for when in &whens {
        plan(Site::Method, Way::Reenter, *when);
        hostile::on_reentry(Some(Arc::new(|| {
            let objects = world();
            let _ = drive(&objects, &honest);
        })));
        let objects = world();
        let _ = within(
            "a drive with re-entering methods",
            OTHERS_WITHIN * 10,
            || drive(&objects, &honest),
        );
        told += hostile::lies_told();
        drop(objects);
    }
    // And on the same objects as the call under way.
    let shared = Arc::new(world());
    let inner = Arc::clone(&shared);
    plan(Site::Method, Way::Reenter, When::Every(53));
    hostile::on_reentry(Some(Arc::new(move || {
        let _ = drive(&inner, &honest);
    })));
    let _ = within(
        "a drive re-entering on its own objects",
        OTHERS_WITHIN * 10,
        || drive(&shared, &honest),
    );
    told += hostile::lies_told();
    hostile::on_reentry(None);
    drop(shared);
    println!(
        "LIE implementation's methods, re-enter: {} plans, {told} re-entries",
        whens.len() + 1
    );
    settle("implementation's methods, re-enter", before);
}

#[test]
fn the_implementations_methods_never_return() {
    let _serial = serial();
    quiet();
    let before = hostile::live();
    let total = honest_calls();
    let mut met = 0;
    let mut longest = Duration::ZERO;
    let samples: Vec<u64> = sampled(total, 30).collect();
    for at in &samples {
        plan(Site::Method, Way::Block, When::At(*at));
        let (blocked, took) = while_blocked(
            1,
            || {
                let objects = world();
                let _ = drive(&objects, &honest);
            },
            || {
                let objects = world();
                let _ = drive(&objects, &honest);
            },
        );
        met += blocked;
        longest = longest.max(took);
    }
    println!(
        "LIE implementation's methods, never return: {} plans, blocked {met} times, every other drive ended (longest {longest:?})",
        samples.len()
    );
    settle("implementation's methods, never return", before);
}

/// The objects' `PartialEq` and `Hash`, which the serving glue asks each time it serves an implementation's value: each
/// panics, re-enters the glue and never returns (other drives go on) while every object hashes alike (so that `PartialEq`
/// is asked too), and they answer equal always or hash every object alike. Every lie is told at its own site; drives
/// end, nothing is left alive, and no lie reaches C. Two devices made one after the other are two objects unless both
/// lie at once (equal always, one hash for all): then the second is served as the first.
#[test]
fn the_implementations_identity_lies() {
    let _serial = serial();
    quiet();
    let before = hostile::live();
    for (site, what) in [(Site::Equal, "PartialEq"), (Site::Hash, "Hash")] {
        hostile::identity_lies(false, true);
        let mut told = 0;
        for every in [1, 2, 3] {
            plan(site, Way::Panic, When::Every(every));
            let objects = world();
            let _ = within("a drive with a panicking identity", OTHERS_WITHIN, || {
                drive(&objects, &honest)
            });
            drop(objects);
            told += hostile::lies_told();
        }
        println!("LIE implementation's {what}, panic: {told} panics told");
        assert!(told > 0, "{what}: the panics were told");
        assert!(
            hostile::calls_at(site) > 0,
            "{what}: its own site counted its calls"
        );
        told = 0;
        for every in [1, 3] {
            plan(site, Way::Reenter, When::Every(every));
            // A device made, served while the glue serves another value (a whole drive at each of the many asks of
            // `PartialEq` while every object hashes alike would not end in any time limit).
            hostile::on_reentry(Some(Arc::new(|| {
                let objects = Objects::new();
                let _ = objects.api.create_device(
                    None,
                    DriverType(1),
                    Hmodule(0),
                    CreateDeviceFlag(0),
                    &LEVELS,
                    SDK_VERSION,
                );
            })));
            let objects = world();
            let _ = within(
                "a drive with a re-entering identity",
                OTHERS_WITHIN * 10,
                || drive(&objects, &honest),
            );
            drop(objects);
            told += hostile::lies_told();
        }
        hostile::on_reentry(None);
        println!("LIE implementation's {what}, re-enter: {told} re-entries");
        assert!(told > 0, "{what}: the re-entries were told");
        let mut met = 0;
        for at in 0..20 {
            plan(site, Way::Block, When::At(at * 7));
            let (blocked, _) = while_blocked(
                1,
                || {
                    let objects = world();
                    let _ = drive(&objects, &honest);
                    drop(objects);
                },
                || {
                    let objects = world();
                    let _ = drive(&objects, &honest);
                },
            );
            met += blocked;
        }
        println!(
            "LIE implementation's {what}, never return: blocked {met} times, every other drive ended"
        );
        assert!(met > 0, "{what}: a call was blocked");
    }
    for (equal_always, hash_alike) in [(false, false), (true, false), (false, true), (true, true)] {
        hostile::plan(None);
        hostile::identity_lies(equal_always, hash_alike);
        let objects = world();
        let driven = within("a drive with lying identity", OTHERS_WITHIN, || {
            drive(&objects, &honest)
        });
        show(
            &format!("PartialEq equal always {equal_always}, one hash for all {hash_alike}"),
            driven,
        );
        let device = || {
            objects
                .api
                .create_device(
                    None,
                    DriverType(1),
                    Hmodule(0),
                    CreateDeviceFlag(0),
                    &LEVELS,
                    SDK_VERSION,
                )
                .expect("a device")
                .0
        };
        let (first, second) = (device(), device());
        assert_eq!(
            first == second,
            equal_always && hash_alike,
            "two devices are one only when both lie (equal always {equal_always}, one hash {hash_alike})"
        );
        drop((first, second, objects));
    }
    hostile::identity_lies(false, false);
    settle("implementation's PartialEq and Hash", before);
}

#[test]
fn the_implementations_drops_lie() {
    let _serial = serial();
    quiet();
    let before = hostile::live();
    let mut told = 0;
    for every in [1, 2, 3] {
        plan(Site::Drop, Way::Panic, When::Every(every));
        let objects = world();
        let _ = within("a drive with panicking drops", OTHERS_WITHIN, || {
            drive(&objects, &honest)
        });
        drop(objects);
        told += hostile::lies_told();
    }
    println!("LIE implementation's Drop, panic: {told} panics told");
    told = 0;
    for every in [1, 3] {
        plan(Site::Drop, Way::Reenter, When::Every(every));
        hostile::on_reentry(Some(Arc::new(|| {
            let objects = world();
            let _ = drive(&objects, &honest);
        })));
        let objects = world();
        let _ = within("a drive with re-entering drops", OTHERS_WITHIN * 10, || {
            drive(&objects, &honest)
        });
        drop(objects);
        told += hostile::lies_told();
    }
    hostile::on_reentry(None);
    println!("LIE implementation's Drop, re-enter: {told} re-entries");
    let mut met = 0;
    for at in 0..20 {
        plan(Site::Drop, Way::Block, When::At(at * 7));
        let (blocked, _) = while_blocked(
            1,
            || {
                let objects = world();
                let _ = drive(&objects, &honest);
                drop(objects);
            },
            || {
                let objects = world();
                let _ = drive(&objects, &honest);
            },
        );
        met += blocked;
    }
    println!(
        "LIE implementation's Drop, never return: blocked {met} times, every other drive ended"
    );
    settle("implementation's Drop", before);
}

fn new_device() -> (
    hostile::Objects,
    Option<(
        wcontainers_direct3d_11_direct::SystemDevice<hostile::Api>,
        wcontainers_direct3d_11_direct::SystemDeviceContext<hostile::Api>,
    )>,
) {
    let objects = Objects::new();
    let made = objects
        .api
        .create_device(
            None,
            DriverType(1),
            Hmodule(0),
            CreateDeviceFlag(0),
            &LEVELS,
            SDK_VERSION,
        )
        .ok()
        .map(|(device, _, context)| (device, context));
    (objects, made)
}

fn buffer_desc() -> BufferDesc {
    BufferDesc {
        byte_width: 4096,
        usage: Usage(2),
        bind_flags: 1,
        cpu_access_flags: 0x3_0000,
        misc_flags: 0,
        structure_byte_stride: 0,
    }
}

/// Maps the buffer every way, uses the bytes lent through every method, and unmaps; returns how many Maps succeeded.
fn use_mapped(
    context: &wcontainers_direct3d_11_direct::SystemDeviceContext<hostile::Api>,
    buffer: &wcontainers_direct3d_11_direct::SystemBuffer<hostile::Api>,
) -> usize {
    let mut mapped = 0;
    for map_type in MAP_TYPES {
        let Ok(mut lent) = context.map(ResourceRef::Buffer(buffer), 0, map_type, 0) else {
            continue;
        };
        mapped += 1;
        let length = usize::try_from(lent.data.len()).unwrap_or(0).min(1 << 20);
        lent.data
            .write(&mut MemoryWriter::new(), &vec![0x5a; length]);
        let mut back = vec![0; length];
        lent.data.read(&mut MemoryWriter::new(), &mut back);
        let _ = lent.data.read_array_at::<8>(&mut MemoryWriter::new(), 0);
        lent.data
            .write_array_at(&mut MemoryWriter::new(), 0, [0x3c_u8; 8]);
        context.unmap(ResourceRef::Buffer(buffer), 0);
        // After its Unmap the memory is gone: a write is kept nowhere and a read gives zeros (past a shorter end too,
        // where the view gives zero for each byte outside).
        lent.data.write(&mut MemoryWriter::new(), &[1; 16]);
        assert_eq!(
            lent.data.read_array_at::<16>(&mut MemoryWriter::new(), 0),
            [0; 16],
            "lent memory written after its Unmap"
        );
    }
    mapped
}

/// Two lies at once: an Unmap of the implementation panics while the glue holds a Map's bytes, whose `Drop` panics too.
///
/// The Unmap is of a refused lending or of a lent one. Each entry answers a failure (Map: E_FAIL; Unmap: nothing, and
/// the subresource is free again) and the process lives: the value drops alone and caught, never while the call's
/// panic unwinds (which aborts the process).
#[test]
fn a_call_and_the_held_values_drop_panic_at_once() {
    let _serial = serial();
    quiet();
    let before = hostile::live();
    // The hostile implementation answers the levels 11_0 and 11_1 in turn, and 11_1 is refused: the second try is 11_0.
    let (objects, made) = new_device();
    let (objects, made) = if made.is_some() {
        (objects, made)
    } else {
        new_device()
    };
    let Some((device, context)) = made else {
        panic!("no device")
    };
    let buffer = device
        .create_buffer(&buffer_desc(), None)
        .expect("a buffer");
    let failed = Err(wcontainers_component_object_model::constants::E_FAIL);
    let drops = Lie {
        site: Site::Drop,
        way: Way::Panic,
        when: When::Every(1),
    };
    let unmaps = || hostile::reached(ID3D11_DEVICE_CONTEXT_UNMAP);
    // Map whose lending is refused (no length for a buffer's subresource 1): the implementation's Unmap, with the drop.
    hostile::plan_both(
        Lie {
            site: Site::Method,
            way: Way::Panic,
            when: When::At(1),
        },
        drops,
    );
    let unmapped = unmaps();
    let answer = within(
        "a refused Map whose Unmap and drop panic",
        OTHERS_WITHIN,
        || {
            context
                .map(ResourceRef::Buffer(&buffer), 1, Map(2), 0)
                .map(drop)
        },
    );
    hostile::plan(None);
    println!(
        "LIE AT ONCE a refused Map: answered {answer:?}, Unmaps {} (before {unmapped})",
        unmaps()
    );
    assert_eq!(
        (answer, unmaps()),
        (failed, unmapped + 1),
        "a refused lending is given back by the implementation's Unmap, which panics"
    );
    // Unmap of a lent Map: the implementation's Unmap, with the drop.
    // The hostile implementation's lying pitches refuse some lendings: an honest Map is tried until one is lent.
    let lent = (0..32)
        .map(|_| context.map(ResourceRef::Buffer(&buffer), 0, Map(2), 0))
        .find(Result::is_ok)
        .unwrap_or(Err(wcontainers_component_object_model::constants::E_FAIL));
    println!(
        "LIE AT ONCE an honest Map before the implementation's Unmap: {}",
        if lent.is_ok() { "lent" } else { "refused" }
    );
    assert!(
        lent.is_ok(),
        "an honest Map before the implementation's Unmap"
    );
    let unmapped = unmaps();
    hostile::plan_both(
        Lie {
            site: Site::Method,
            way: Way::Panic,
            when: When::At(0),
        },
        drops,
    );
    within("an Unmap whose call and drop panic", OTHERS_WITHIN, || {
        context.unmap(ResourceRef::Buffer(&buffer), 0)
    });
    let (told, unmapped_now) = (hostile::lies_told(), unmaps());
    hostile::plan(None);
    drop(lent);
    println!("LIE AT ONCE Unmap: lies told {told}, Unmaps {unmapped_now} (before {unmapped})");
    assert_eq!(
        told, 2,
        "Unmap: the implementation's Unmap panicked, and so did the Mapped's drop"
    );
    assert_eq!(
        unmapped_now,
        unmapped + 1,
        "Unmap: the implementation's Unmap was asked once"
    );
    // The lending ended: the subresource maps again (a Map refused for a lying pitch is tried again).
    let again = (0..32)
        .map(|_| context.map(ResourceRef::Buffer(&buffer), 0, Map(2), 0))
        .find(Result::is_ok);
    assert!(
        again.is_some(),
        "the subresource is free after the implementation's Unmap panicked"
    );
    context.unmap(ResourceRef::Buffer(&buffer), 0);
    drop(again);
    println!(
        "LIE a call and the held value's drop at once: a refused lending's Unmap and a lent one's Unmap each answered, the process lives"
    );
    drop((buffer, context, device, objects));
    settle("a call and the held value's drop at once", before);
    assert_eq!(hostile::live(), before, "every object made died");
}

#[test]
fn the_bytes_a_map_lends_lie() {
    let _serial = serial();
    quiet();
    let before = hostile::live();
    let (objects, made) = new_device();
    let Some((device, context)) = made else {
        panic!("no device")
    };
    let buffer = device
        .create_buffer(&buffer_desc(), None)
        .expect("a buffer");
    let mut mapped = 0;
    // Lying lengths and contents alone, many times over (the lengths take turns).
    hostile::plan(None);
    for _ in 0..64 {
        mapped += within("Maps of lying bytes", OTHERS_WITHIN, || {
            use_mapped(&context, &buffer)
        });
    }
    println!("LIE Map's bytes, lying lengths and contents: {mapped} Maps of 256 succeeded");
    // Re-entry: the same buffer unmapped and mapped again from inside the bytes' methods.
    let (inner_context, inner_buffer) = (context.clone(), buffer.clone());
    let mut told = 0;
    for every in [1, 2, 3] {
        hostile::plan_bytes(BytesLie {
            way: BytesWay::Reenter,
            when: When::Every(every),
        });
        let (c, b) = (inner_context.clone(), inner_buffer.clone());
        hostile::on_reentry(Some(Arc::new(move || {
            c.unmap(ResourceRef::Buffer(&b), 0);
            let _ = use_mapped(&c, &b);
        })));
        for _ in 0..16 {
            let _ = within("Maps of re-entering bytes", OTHERS_WITHIN, || {
                use_mapped(&context, &buffer)
            });
        }
        told += hostile::lies_told();
    }
    hostile::on_reentry(None);
    drop((inner_context, inner_buffer));
    println!("LIE Map's bytes, re-enter: {told} re-entries");
    // Never returning: another buffer of another device is mapped meanwhile.
    let mut met = 0;
    for at in 0..24 {
        hostile::plan_bytes(BytesLie {
            way: BytesWay::Block,
            when: When::At(at),
        });
        let (c, b) = (context.clone(), buffer.clone());
        let (blocked, _) = while_blocked(
            1,
            move || {
                let _ = use_mapped(&c, &b);
            },
            || {
                let (_objects, made) = new_device();
                if let Some((other_device, other_context)) = made
                    && let Ok(other) = other_device.create_buffer(&buffer_desc(), None)
                {
                    let _ = use_mapped(&other_context, &other);
                }
            },
        );
        met += blocked;
    }
    println!("LIE Map's bytes, never return: blocked {met} times, every other Map ended");
    drop((buffer, context, device, objects));
    settle("Map's bytes", before);
}

/// Fuzzing every method the calling glue carries, through both glues, with random arguments: values with edges,
/// structures of random bytes, slices of one length per call, objects held or none, the caller's bytes of lengths that
/// change; each round of 50,000 calls under a lie of the hostile implementation picked at random (one round in three
/// honest), some objects dropped and made again every 4096 calls. FUZZ_SEED and FUZZ_CALLS choose the run.
#[test]
#[ignore = "a long run: FUZZ_SEED and FUZZ_CALLS"]
fn fuzz_every_method() {
    let _serial = serial();
    quiet();
    let number = |name: &str, default: u64| {
        std::env::var(name)
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(default)
    };
    let seed = number("FUZZ_SEED", 1);
    let calls = number("FUZZ_CALLS", 100_000);
    // FUZZ_TWO=1: every round tells two lies at once, a panic of a method and of the drops of the values held.
    let two_at_once = number("FUZZ_TWO", 0) == 1;
    let before = hostile::live();
    let mut rng = Rng::new(seed);
    let mut lies = Rng::new(seed ^ 0x5eed_0f11e5);
    let mut objects = world();
    hostile::on_reentry(Some(Arc::new(|| {
        let objects = Objects::new();
        let _ = objects.api.create_device(
            None,
            DriverType(1),
            Hmodule(0),
            CreateDeviceFlag(0),
            &LEVELS,
            SDK_VERSION,
        );
    })));
    let mut total = Fuzzed::default();
    let mut told = 0;
    let mut done = 0;
    let started = Instant::now();
    while done < calls {
        let round = (calls - done).min(50_000);
        if two_at_once {
            // A method panics, and every few drops of the implementation's values panic too, often in the same entry (the
            // strides are small, so the two meet).
            hostile::plan_both(
                Lie {
                    site: Site::Method,
                    way: Way::Panic,
                    when: When::Every(1 + lies.step() % 5),
                },
                Lie {
                    site: Site::Drop,
                    way: Way::Panic,
                    when: When::Every(1 + lies.step() % 3),
                },
            );
        } else if lies.below(3) == 0 {
            hostile::plan(None);
        } else {
            // One of the four sites, or the bytes a Map lends (which only re-enter: they never unwind).
            let when = When::Every(7 + lies.step() % 500);
            match [Site::Method, Site::Drop, Site::Equal, Site::Hash].get(lies.below(5)) {
                Some(site) => plan(*site, [Way::Panic, Way::Reenter][lies.below(2)], when),
                None => hostile::plan_bytes(BytesLie {
                    way: BytesWay::Reenter,
                    when,
                }),
            }
        }
        let fuzzed = within("a fuzzing round", OTHERS_WITHIN * 5, || {
            fuzz(&mut objects, &mut rng, round, &seed_resources)
        });
        told += hostile::lies_told();
        total.driven.called += fuzzed.driven.called;
        total.driven.skipped += fuzzed.driven.skipped;
        total.driven.panicked += fuzzed.driven.panicked;
        total.remade += fuzzed.remade;
        done += round;
    }
    hostile::plan(None);
    hostile::on_reentry(None);
    println!(
        "FUZZ seed {seed}{}: calls {calls} in {:?}; called {}, skipped {}, panicked back {}; lies told {told}; objects made again {} times; kinds held at the end {}",
        if two_at_once {
            " (two lies at once)"
        } else {
            ""
        },
        started.elapsed(),
        total.driven.called,
        total.driven.skipped,
        total.driven.panicked,
        total.remade,
        objects.kinds_held()
    );
    // Objects in lists reached the implementation at exactly the places and paths each API's OBJECT_PATHS lists: every
    // field and union member of every list, and none the list leaves out.
    let listed = |rows: &[(&str, &str)]| {
        let mut rows: Vec<(String, String)> = rows
            .iter()
            .map(|(place, path)| (place.to_string(), path.to_string()))
            .collect();
        rows.sort();
        rows
    };
    println!(
        "FUZZ seed {seed}: places and paths objects in lists reached, Direct3D 11 {:?}, DXGI {:?}",
        hostile::object_paths_reached(),
        wcontainers_directx_graphics_infrastructure_hostile::object_paths_reached()
    );
    assert_eq!(
        hostile::object_paths_reached(),
        listed(&hostile::OBJECT_PATHS),
        "Direct3D 11: the places and paths objects in lists reached are not those OBJECT_PATHS lists"
    );
    assert_eq!(
        wcontainers_directx_graphics_infrastructure_hostile::object_paths_reached(),
        listed(&wcontainers_directx_graphics_infrastructure_hostile::OBJECT_PATHS),
        "DXGI: the places and paths objects in lists reached are not those OBJECT_PATHS lists"
    );
    assert_eq!(
        wcontainers_direct3d_common_hostile::object_paths_reached(),
        listed(&wcontainers_direct3d_common_hostile::OBJECT_PATHS),
        "d3dcommon: the places and paths objects in lists reached are not those OBJECT_PATHS lists"
    );
    drop(objects);
    // A Map the fuzzer never unmapped keeps its context and resource alive for the memory lent, as the system would.
    println!(
        "FUZZ seed {seed}: mappings of the system never unmapped {}",
        wcontainers_direct3d_11_direct::foreign_lent_outstanding()
    );
    settle(&format!("fuzz seed {seed}"), before);
}

/// The calls between two looks at what the fuzz chose, and the most looks: a choice never made in all of them is not one
/// the fuzz makes.
const CHOICE_CALLS: u64 = 100_000;
const CHOICE_LOOKS: usize = 12;

/// Choices the headers' annotations and types allow, one of each form an argument takes: `CHOICES` lists each, so that a
/// form left out of the list is seen.
const ALLOWED: [(&str, &str, &str); 9] = [
    (ID3D11_DEVICE_CONTEXT_GET_DATA, "data", "none"),
    (
        ID3D11_DEVICE_CONTEXT_GET_DATA,
        "async_",
        "#direct3d_11::Query",
    ),
    (
        ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS,
        "render_target_views.len()",
        "more",
    ),
    (
        ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS,
        "render_target_views[]",
        "none",
    ),
    (
        ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS,
        "depth_stencil_view",
        "given",
    ),
    (
        ID3D11_DEVICE_CREATE_INPUT_LAYOUT,
        "input_element_descs[].semantic_name",
        "text",
    ),
    (
        ID3D11_DEVICE_CREATE_RASTERIZER_STATE,
        "rasterizer_desc.scissor_enable",
        "false",
    ),
    (
        ID3D11_DEVICE_CREATE_TEXTURE_2D,
        "initial_data[].sys_mem.len()",
        "more",
    ),
    (
        ID3D11_DEVICE_CONTEXT_UPDATE_SUBRESOURCE,
        "dst_resource",
        "#direct3d_11::Texture3D",
    ),
];

/// The same of DXGI's methods.
const ALLOWED_OF_DXGI: [(&str, &str, &str); 3] = [
    (IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE, "unknown", "none"),
    (
        IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_HWND,
        "desc.stereo",
        "true",
    ),
    (
        IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_HWND,
        "restrict_to_output",
        "given",
    ),
];

/// Asserts that `listed` holds each choice of `allowed`.
fn assert_allowed(listed: &[(String, String, String)], allowed: &[(&str, &str, &str)]) {
    for (place, part, choice) in allowed {
        assert!(
            listed.contains(&(place.to_string(), part.to_string(), choice.to_string())),
            "{place}: {part} may be {choice}, which CHOICES leaves out"
        );
    }
}

/// Gives a buffer and a texture of each dimension that the device made of a valid description, in place of any held: of two
/// slices or levels, or (`smallest`) of one byte. (A texture another method hands out has no description the glue knows.)
fn describe_resources(objects: &mut Objects, smallest: bool) {
    let (side, slices, levels, format) = if smallest {
        (1, 1, 1, Format(61))
    } else {
        (4, 2, 2, Format(28))
    };
    let sample_desc = SampleDesc {
        count: 1,
        quality: 0,
    };
    let made = objects.device().map(|device| {
        (
            device
                .create_buffer(
                    &BufferDesc {
                        byte_width: side,
                        usage: Usage(0),
                        bind_flags: 1,
                        cpu_access_flags: 0,
                        misc_flags: 0,
                        structure_byte_stride: 0,
                    },
                    None,
                )
                .ok(),
            device
                .create_texture_1d(
                    &Texture1DDesc {
                        width: side,
                        mip_levels: 1,
                        array_size: slices,
                        format,
                        usage: Usage(0),
                        bind_flags: 8,
                        cpu_access_flags: 0,
                        misc_flags: 0,
                    },
                    &[],
                )
                .ok(),
            device
                .create_texture_2d(
                    &Texture2DDesc {
                        width: side,
                        height: side,
                        mip_levels: 1,
                        array_size: slices,
                        format,
                        sample_desc,
                        usage: Usage(0),
                        bind_flags: 0x28,
                        cpu_access_flags: 0,
                        misc_flags: 0,
                    },
                    &[],
                )
                .ok(),
            device
                .create_texture_3d(
                    &Texture3DDesc {
                        width: side,
                        height: side,
                        depth: side,
                        mip_levels: levels,
                        format,
                        usage: Usage(0),
                        bind_flags: 8,
                        cpu_access_flags: 0,
                        misc_flags: 0,
                    },
                    &[],
                )
                .ok(),
        )
    });
    if let Some((Some(buffer), Some(one), Some(two), Some(three))) = made {
        objects.put_buffer(buffer);
        objects.put_texture_1d(one);
        objects.put_texture_2d(two);
        objects.put_texture_3d(three);
    }
}

/// Every choice of every part of an argument that the hostile crates' `CHOICES` list reaches the implementation through
/// both glues, and no other: an optional value given and none, a list of no, one and more elements, a reference naming
/// each kind held, a union holding each member, each text and each Boolean.
#[test]
fn a_fuzz_makes_every_choice_of_every_argument() {
    let _serial = serial();
    quiet();
    let mut objects = world();
    let held = objects.held();
    hostile::note_choices(true);
    wcontainers_directx_graphics_infrastructure_hostile::note_choices(true);
    wcontainers_direct3d_common_hostile::note_choices(true);
    let crates = || {
        [
            (
                "Direct3D 11",
                hostile::choices_reached(),
                hostile::choices_listed(&held),
            ),
            (
                "DXGI",
                wcontainers_directx_graphics_infrastructure_hostile::choices_reached(),
                wcontainers_directx_graphics_infrastructure_hostile::choices_listed(&held),
            ),
            (
                "d3dcommon",
                wcontainers_direct3d_common_hostile::choices_reached(),
                wcontainers_direct3d_common_hostile::choices_listed(&held),
            ),
        ]
    };
    assert_allowed(&hostile::choices_listed(&held), &ALLOWED);
    assert_allowed(
        &wcontainers_directx_graphics_infrastructure_hostile::choices_listed(&held),
        &ALLOWED_OF_DXGI,
    );
    let mut rng = Rng::new(1);
    let smallest = std::cell::Cell::new(false);
    let looks = (1..=CHOICE_LOOKS).find(|_| {
        let described =
            |objects: &mut Objects| describe_resources(objects, smallest.replace(!smallest.get()));
        within("a fuzz of every choice", OTHERS_WITHIN * 5, || {
            fuzz(&mut objects, &mut rng, CHOICE_CALLS, &described)
        });
        crates()
            .iter()
            .all(|(_, reached, listed)| reached == listed)
    });
    for (api, reached, listed) in crates() {
        println!(
            "FUZZ CHOICES {api}: listed {}, reached {}, after {looks:?} times {CHOICE_CALLS} calls",
            listed.len(),
            reached.len()
        );
        for choice in listed.iter().filter(|choice| !reached.contains(choice)) {
            println!("NEVER CHOSEN {api}: {choice:?}");
        }
        for choice in reached.iter().filter(|choice| !listed.contains(choice)) {
            println!("NOT LISTED {api}: {choice:?}");
        }
    }
    for (api, reached, listed) in crates() {
        assert_eq!(
            reached, listed,
            "{api}: the choices that reached the implementation are not those CHOICES lists"
        );
    }
    drop(objects);
}

/// Microsoft's GetData page: S_FALSE when the data is not yet available. The hostile implementation's data is never
/// ready (src/glue_record.rs, a not-yet exception line), though it has touched the bytes: its answer crosses the serving
/// glue as S_FALSE, never as S_OK, so that the calling glue answers not ready and leaves the caller's bytes as they were.
#[test]
fn data_not_yet_available_crosses_both_glues_as_not_ready_and_leaves_the_callers_bytes() {
    let _serial = serial();
    hostile::plan(None);
    let objects = world();
    let context = objects
        .device_context()
        .expect("the hostile world's context");
    let query = objects.query().expect("the hostile world's query");
    let mut held = [0x5a_u8; 8];
    let ready = {
        let mut bytes = wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice::new(
            &mut held[..],
            &mut MemoryWriter::new(),
        );
        context.get_data(
            wcontainers_direct3d_11::AsynchronousRef::Query(query),
            Some(
                wcontainers_component_object_model::structures::HeldBytesMut {
                    bytes: &mut bytes,
                    memory_writer: &mut MemoryWriter::new(),
                },
            ),
            0,
        )
    };
    assert_eq!(
        (ready, held),
        (Ok(false), [0x5a; 8]),
        "not ready, and the caller's bytes as they were"
    );
    drop(objects);
}
