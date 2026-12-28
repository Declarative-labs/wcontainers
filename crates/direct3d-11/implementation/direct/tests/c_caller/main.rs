//! The generated hostile C caller over every table and export of the serving glue, which serves the hostile
//! implementation: a short honest run, and the fuzzing run (ignored by default) of rounds of calls, each round under a
//! lie the hostile implementation tells, picked at random (one round in three honest). Each run counts the calls of each
//! case on its own object and fails when a case or export is never reached, but for the cases `UNREACHABLE` names.
//! The hostile implementation's plan and counts are the process's: each test holds `serial()` for its whole run.

use std::sync::Arc;
use std::time::Instant;

use wcontainers_component_object_model::structures::Hmodule;
use wcontainers_component_object_model_conformance::arguments::{NEVER_CROSSING, NOT_OF_NOTHING};
use wcontainers_component_object_model_conformance::method_key;
use wcontainers_component_object_model_conformance::swept::{
    compared_differing, ids_differing, limits_differing,
};
use wcontainers_direct3d_11::Direct3D11 as _;
use wcontainers_direct3d_11::enumerations::CreateDeviceFlag;
mod caller;

use caller::{
    CALLED, CASES, CHECKED, CHECKED_BIT, COMPARED, COUNTED, EXPORT_NAMES, GLUED, LIMIT_TRIES,
    LIMITS, NULL_ANSWERED, NULL_RIID_BIT, OPTIONAL_OUTS, OUT_KINDS, RIIDS, UNREACHABLE, compare,
    hostile_exports, limits, recorder_exports, run, self_test,
};
use wcontainers_direct3d_11_hostile::{
    self as hostile, BytesLie, BytesWay, Lie, Objects, Site, Way, When,
};
use wcontainers_direct3d_common::enumerations::{DriverType, FeatureLevel};

/// The one test running: held by each test for its whole run (the generator opens every test with it, src/glue_write.rs
/// `serialized`), so that the tests run one at a time on any number of test threads.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Waits until no other test of this file runs, and holds that until the guard drops. A test that failed while holding it
/// leaves it to the next (the lock is taken back, not refused).
fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The feature levels a re-entering lie asks for.
const LEVELS: [FeatureLevel; 1] = [FeatureLevel(0xb000)];

/// The SDK version Direct3D 11's header names.
const SDK_VERSION: u32 = 7;

/// Calls per round, each round under one lie.
const ROUND: u64 = 50_000;

fn number(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn quiet() {
    std::panic::set_hook(Box::new(|_| {}));
}

fn printed(counted: &[u64]) -> String {
    COUNTED
        .iter()
        .zip(counted)
        .map(|(name, value)| format!("{name} {value}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The count named `name` of `COUNTED`.
fn count(counted: &[u64], name: &str) -> u64 {
    COUNTED
        .iter()
        .position(|counted_name| *counted_name == name)
        .map_or(0, |at| counted[at])
}

/// Checks what a run reached: every case and export but `UNREACHABLE`'s called on its own object, and none of those.
/// Returns the line to print, or what was missed.
fn reach(reached: &[u64]) -> Result<String, String> {
    let names: Vec<&str> = CASES.iter().chain(EXPORT_NAMES.iter()).copied().collect();
    assert_eq!(names.len(), reached.len(), "one count per case and export");
    let excluded: Vec<&str> = UNREACHABLE.iter().map(|(name, _)| *name).collect();
    let never: Vec<&str> = names
        .iter()
        .zip(reached)
        .filter(|(_, times)| **times == 0)
        .map(|(name, _)| *name)
        .collect();
    let missed: Vec<&str> = never
        .iter()
        .filter(|name| !excluded.contains(name))
        .copied()
        .collect();
    let reached_excluded: Vec<&str> = names
        .iter()
        .zip(reached)
        .filter(|(name, times)| **times > 0 && excluded.contains(name))
        .map(|(name, _)| *name)
        .collect();
    let cases_reached = reached[..CASES.len()]
        .iter()
        .filter(|times| **times > 0)
        .count();
    let exports_reached = reached[CASES.len()..]
        .iter()
        .filter(|times| **times > 0)
        .count();
    let line = format!(
        "C CALLER REACHED: cases {cases_reached} of {}, exports {exports_reached} of {}; never reached {} = unreachable listed {}{}",
        CASES.len(),
        EXPORT_NAMES.len(),
        never.len(),
        UNREACHABLE.len(),
        if excluded.is_empty() {
            String::new()
        } else {
            format!(" ({})", excluded.join(", "))
        }
    );
    if !missed.is_empty() {
        return Err(format!(
            "{line}\nNEVER REACHED {}: {}",
            missed.len(),
            missed.join(", ")
        ));
    }
    if !reached_excluded.is_empty() {
        return Err(format!(
            "{line}\nREACHED THOUGH LISTED UNREACHABLE {}: {}",
            reached_excluded.len(),
            reached_excluded.join(", ")
        ));
    }
    if never.len() != UNREACHABLE.len() {
        return Err(format!(
            "{line}\nthe cases never reached are not exactly the {} listed",
            UNREACHABLE.len()
        ));
    }
    Ok(line)
}

/// What the sweeps should have seen and did not, by `Case::Method` (or export) and parameter: every reachable case and
/// export with an out-pointer through which, passed null, the call goes on and hands out nothing, succeeded with it
/// null (so that a reference handed through it would be seen outliving the run); every reachable one taking a checked
/// description was called with it zeroed.
fn unanswered(answered: &[u64]) -> Vec<String> {
    let names: Vec<&str> = CASES.iter().chain(EXPORT_NAMES.iter()).copied().collect();
    let excluded: Vec<&str> = UNREACHABLE.iter().map(|(name, _)| *name).collect();
    let mut missed = Vec::new();
    for (at, name) in names.iter().enumerate() {
        if excluded.contains(name) {
            continue;
        }
        let seen = answered[at];
        for position in 0..CHECKED_BIT {
            if NULL_ANSWERED[at] >> position & 1 == 1 && seen >> position & 1 == 0 {
                missed.push(format!(
                    "{name}: no call with parameter {position} null succeeded"
                ));
            }
        }
        if CHECKED[at] && seen >> CHECKED_BIT & 1 == 0 {
            missed.push(format!(
                "{name}: never called with its checked description zeroed"
            ));
        }
        if RIIDS[at] && seen >> NULL_RIID_BIT & 1 == 0 {
            missed.push(format!(
                "{name}: never reached its answer with its interface id null"
            ));
        }
    }
    missed
}

/// The optional out-pointers of the entries the caller calls, by kind (single, array, counted, in-out), as an
/// independent reading of the header's annotations in Windows.Win32.winmd counts them (an ECMA-335 reader sharing no
/// code with the generator: `_Out_opt_` 87, `_Out_writes_opt_` of a fixed length 1, `_Out_writes_opt_` or
/// `_Out_writes_bytes_opt_` of a length another parameter holds 75, `_Inout_opt_` 13).
const OPTIONAL_OUTS_BY_KIND: [(&str, usize); 4] = [
    ("single", 87),
    ("array", 1),
    ("counted", 75),
    ("in-out", 13),
];

/// The entries at which `takes` says so, by name, of those the caller calls.
fn entries(takes: impl Fn(usize) -> bool) -> Vec<&'static str> {
    CASES
        .iter()
        .chain(EXPORT_NAMES.iter())
        .enumerate()
        .filter(|(at, _)| takes(*at))
        .map(|(_, name)| *name)
        .collect()
}

/// The C caller draws every limit, passes every interface's id and compares every out the interfaces' own text says it must.
#[test]
fn the_sweeps_reach_what_each_method_takes_and_answers() {
    let _serial = serial();
    let limits: Vec<(&str, &str)> = LIMITS
        .iter()
        .map(|(_, name, _, _, what)| (*name, *what))
        .collect();
    let optional: Vec<&str> = OPTIONAL_OUTS.iter().map(|(name, ..)| *name).collect();
    let differing = [
        (
            "the limits drawn are not those the methods' types have",
            limits_differing(&limits),
        ),
        (
            "the entries passed an interface's id are not those that answer any interface",
            ids_differing(&entries(|at| RIIDS[at])),
        ),
        (
            "the entries whose outs are compared are not those that write several",
            compared_differing(&optional, &entries(|at| COMPARED[at] != 0)),
        ),
    ];
    // (The other tests' quiet panic hook prints no assertion: what fails is printed first.)
    for (what, differing) in &differing {
        println!("C CALLER SWEEPS: {what}: {differing:?}");
    }
    assert!(differing.iter().all(|(_, differing)| differing.is_empty()));
    // (Each entry a description of nothing is refused by, and no other: `NEVER_CROSSING` names the choice.)
    let keys = |names: Vec<&str>| -> std::collections::BTreeSet<String> {
        names.into_iter().map(method_key).collect()
    };
    let judged = NEVER_CROSSING
        .iter()
        .filter(|(_, why)| *why == NOT_OF_NOTHING)
        .map(|((place, ..), _)| *place)
        .collect();
    assert_eq!(
        keys(entries(|at| CHECKED[at])),
        keys(judged),
        "the entries whose description is judged"
    );
}

#[test]
fn every_optional_out_of_the_header_is_swept_whatever_its_kind() {
    let _serial = serial();
    let counted: Vec<(&str, usize)> = OUT_KINDS
        .iter()
        .map(|kind| {
            (
                *kind,
                OPTIONAL_OUTS.iter().filter(|(_, _, of)| of == kind).count(),
            )
        })
        .collect();
    assert_eq!(
        counted, OPTIONAL_OUTS_BY_KIND,
        "the optional out-pointers by kind are not the header's"
    );
    let names: Vec<&str> = CASES.iter().chain(EXPORT_NAMES.iter()).copied().collect();
    // Every optional out-pointer of an entry the glues serve is one the sweep must see answered with it null, and the
    // sweep expects that of no other.
    let mut expected = vec![0_u32; names.len()];
    for (entry, position, _) in OPTIONAL_OUTS {
        let at = names
            .iter()
            .position(|name| *name == entry)
            .expect("an entry the caller calls");
        if GLUED[at] {
            expected[at] |= 1 << position;
        }
    }
    let differing: Vec<String> = names
        .iter()
        .zip(expected.iter().zip(NULL_ANSWERED))
        .filter(|(_, (want, have))| *want != have)
        .map(|(name, (want, have))| format!("{name}: {want:#x} by the header, {have:#x} swept"))
        .collect();
    assert_eq!(
        differing,
        Vec::<String>::new(),
        "the sweep's out-pointers are not the header's optional ones"
    );
}

/// The sweeps' judgment, over the C caller's own stand-in entries: an entry that skips its implementation or fails when an
/// out is null is not noted answered, one that asks it and succeeds is; an entry that writes another out the same when one
/// is null is noted compared, one that zeroes it is noted dropped (not compared); and noted neither are one whose call with
/// every out given asks otherwise than it asks, one with no other out, and one whose call with every out given does not
/// write the other out.
#[test]
fn the_sweeps_notice_an_entry_that_skips_fails_or_zeroes_on_a_null_out() {
    let _serial = serial();
    // Answered: honest, skipping, failing; then (compared, dropped): honest, zeroing, odd, lone, late.
    assert_eq!(self_test(), Some([1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0]));
}

/// A null optional out-pointer drops only its own answer: over the recorders (whose answers are known values, the same for
/// the same call), each case and export the comparing sweep reaches is called once with every out given and once with the
/// optional out null, with the same arguments, and every other out of a fixed size the second call wrote must be what the
/// first wrote. Every out-pointer `COMPARED` names, of a case some object the caller can hold answers, must be compared.
#[test]
fn a_null_optional_out_drops_only_its_own_answer() {
    let _serial = serial();
    quiet();
    // Four sweeps of their own seeds, each on one thread after 20,000 calls at random (which make objects of the kinds the
    // sweep's own calls seldom make, a swap chain): what one sweep's random choices never reach, another's does.
    let exports = recorder_exports();
    let runs: Vec<_> = (5..9)
        .map(|seed| compare(seed, 20_000, &exports).expect("the C caller took its arguments"))
        .collect();
    let mut result = runs[0].clone();
    for run in &runs[1..] {
        for (total, counted) in result.counts.iter_mut().zip(&run.counts) {
            *total += counted;
        }
        for (into, from) in result
            .compared
            .iter_mut()
            .zip(&run.compared)
            .chain(result.dropped.iter_mut().zip(&run.dropped))
        {
            *into |= from;
        }
    }
    let names: Vec<&str> = CASES.iter().chain(EXPORT_NAMES.iter()).copied().collect();
    let unreachable: Vec<&str> = UNREACHABLE.iter().map(|(name, _)| *name).collect();
    let missing: Vec<String> = names
        .iter()
        .zip(COMPARED.iter().zip(&result.compared))
        .filter(|(name, (want, _))| **want != 0 && !unreachable.contains(name))
        .filter_map(|(name, (want, have))| {
            let left = u64::from(*want) & !*have;
            (left != 0).then(|| format!("{name}: {left:#x}"))
        })
        .collect();
    let expected: u32 = COMPARED.iter().map(|mask| mask.count_ones()).sum();
    println!(
        "C CALLER COMPARED: {} fixed outs compared, {} different; out-pointers named {expected}, of which never compared {}",
        count(&result.counts, "outs_compared"),
        count(&result.counts, "outs_dropped"),
        missing.len()
    );
    let differing: Vec<String> = names
        .iter()
        .zip(&result.dropped)
        .filter(|(_, bits)| **bits != 0)
        .map(|(name, bits)| format!("{name}: {bits:#x}"))
        .collect();
    // (The hostile tests' quiet panic hook prints no assertion: what fails is printed first.)
    println!("C CALLER COMPARED DIFFERING: {differing:?}; NEVER COMPARED: {missing:?}");
    assert_eq!(
        differing,
        Vec::<String>::new(),
        "a call with an optional out-pointer null (bit n: parameter n) wrote another out differently from the call with it given"
    );
    assert_eq!(
        missing,
        Vec::<String>::new(),
        "out-pointers the comparing sweep never compared"
    );
}

/// The threads of the honest run.
const HONEST_THREADS: u32 = 2;

/// The objects whose place the serving glue answers itself, one of each form a method of the set takes the place of: a heap of
/// shader resource views, of render targets and of depth stencils by its CPU start (CreateShaderResourceView,
/// CreateRenderTargetView, OMSetRenderTargets), a heap by its GPU start (SetGraphicsRootDescriptorTable) and a buffer by its
/// address (IASetVertexBuffers).
const MADE_OBJECTS: u64 = 5;

#[test]
fn an_honest_short_run_calls_every_kind_of_entry() {
    let _serial = serial();
    quiet();
    hostile::plan(None);
    let exports = hostile_exports();
    let before = hostile::live();
    let served_before = wcontainers_component_object_model_direct::alive();
    let result = run(1, 20_000, HONEST_THREADS, &exports).expect("the C caller took its arguments");
    let counted = result.counts;
    println!(
        "C CALLER honest: entries and exports {CALLED}; {}",
        printed(&counted)
    );
    let reached = reach(&result.reached);
    println!("{}", reached.as_ref().unwrap_or_else(|missed| missed));
    assert!(
        count(&counted, "succeeded") > 0,
        "no call succeeded: {}",
        printed(&counted)
    );
    assert!(
        count(&counted, "adopted") > 0,
        "no object was handed out: {}",
        printed(&counted)
    );
    assert_eq!(
        count(&counted, "query_left_pointer"),
        0,
        "a failed QueryInterface left a pointer: {}",
        printed(&counted)
    );
    assert_eq!(
        count(&counted, "refused_wrong"),
        0,
        "a refusing entry answered other than E_NOTIMPL or wrote other than null and zeros: {}",
        printed(&counted)
    );
    // A failed call wrote zeros to every single out given (null for an interface pointer, as COM asks), over the 0xa5
    // the C caller put there.
    assert!(
        count(&counted, "failed_outs") > 0,
        "no failed call was given an out: {}",
        printed(&counted)
    );
    assert_eq!(
        count(&counted, "failed_out_wrong"),
        0,
        "a failed call left an out other than zeros: {}",
        printed(&counted)
    );
    // The descriptor and GPU address lines: the entries the serving glue answers itself were called, and each answer was
    // one the line promises (a heap's start or zero; 32 for a heap type of a device of ours, else zero; a buffer's address,
    // aligned above every 32-bit number, or zero); descriptors and addresses were passed.
    assert!(
        count(&counted, "answered") > 0,
        "no entry the serving glue answers was called: {}",
        printed(&counted)
    );
    assert_eq!(
        count(&counted, "answered_wrong"),
        0,
        "an entry the serving glue answers answered other than its line promises: {}",
        printed(&counted)
    );
    // Each thread was answered each of `MADE_OBJECTS`, not zero, of an object the glue made for it.
    assert_eq!(
        count(&counted, "made_answered"),
        u64::from(HONEST_THREADS) * MADE_OBJECTS,
        "a heap's start or a buffer's address was never answered but zero: {}",
        printed(&counted)
    );
    assert!(
        count(&counted, "descriptors_passed") > 0,
        "no descriptor was passed: {}",
        printed(&counted)
    );
    assert!(
        count(&counted, "addresses_passed") > 0,
        "no GPU address was passed: {}",
        printed(&counted)
    );
    // Every case was called with each of its out-pointers null: a required one answered E_POINTER, and no reference
    // went through a null one (every object the implementation made died with the run).
    assert!(
        count(&counted, "null_outs") > 0,
        "no out-pointer was passed null: {}",
        printed(&counted)
    );
    assert_eq!(
        count(&counted, "null_out_accepted"),
        0,
        "a required out-pointer passed null was answered other than E_POINTER: {}",
        printed(&counted)
    );
    // Every description a header's range judges, zeroed, was refused E_INVALIDARG before the implementation was asked.
    assert!(
        count(&counted, "checked_calls") > 0,
        "no checked description was passed zeroed: {}",
        printed(&counted)
    );
    assert_eq!(
        count(&counted, "checked_accepted"),
        0,
        "a zeroed checked description was answered other than E_INVALIDARG: {}",
        printed(&counted)
    );
    // Every interface id passed null (each case and export taking one, once) was refused E_INVALIDARG before the
    // implementation was asked, as the glue refuses GetBuffer's.
    assert!(
        count(&counted, "null_riids") > 0,
        "no interface id was passed null: {}",
        printed(&counted)
    );
    assert_eq!(
        count(&counted, "null_riid_accepted"),
        0,
        "an interface id passed null was answered other than E_INVALIDARG, or reached the implementation: {}",
        printed(&counted)
    );
    let missed = unanswered(&result.answered);
    println!(
        "C CALLER ANSWERED: {} of the sweeps' calls missed",
        missed.len()
    );
    for line in &missed {
        println!("UNANSWERED {line}");
    }
    assert_eq!(
        missed,
        Vec::<String>::new(),
        "a sweep missed a call it must make"
    );
    assert_eq!(
        hostile::live(),
        before,
        "implementation objects outlived the run: a reference was handed through a null out-pointer or leaked"
    );
    // Every API's objects (DXGI's and Direct3D's common ones too): every object the serving glues served died.
    assert_eq!(
        wcontainers_component_object_model_direct::alive(),
        served_before,
        "served objects outlived the run: a reference was handed through a null out-pointer or leaked"
    );
    if let Err(missed) = reached {
        panic!("the honest run did not reach every entry: {missed}");
    }
}

#[test]
#[ignore = "long: run by name with FUZZ_SEED and FUZZ_CALLS"]
fn fuzz_every_table() {
    let _serial = serial();
    quiet();
    let seed = number("FUZZ_SEED", 1);
    let calls = number("FUZZ_CALLS", 1_000_000);
    let threads = u32::try_from(number("FUZZ_THREADS", 4)).unwrap_or(4);
    let exports = hostile_exports();
    let mut lies = seed ^ 0x5eed_c0de;
    let mut roll = |bound: u64| {
        lies = lies
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (lies >> 33) % bound
    };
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
    let before = hostile::live();
    let started = Instant::now();
    let mut total = vec![0_u64; COUNTED.len()];
    let mut reached = vec![0_u64; CASES.len() + EXPORT_NAMES.len()];
    let mut told = 0;
    let mut done = 0;
    let mut round = 0_u64;
    while done < calls {
        let these = (calls - done).min(ROUND * u64::from(threads)) / u64::from(threads);
        if roll(3) == 0 {
            hostile::plan(None);
        } else {
            // One of the four sites, or the bytes a Map lends (which only re-enter: they never unwind).
            let when = When::Every(7 + roll(500));
            match [Site::Method, Site::Drop, Site::Equal, Site::Hash]
                .get(usize::try_from(roll(5)).unwrap_or(0))
            {
                Some(site) => hostile::plan(Some(Lie {
                    site: *site,
                    way: [Way::Panic, Way::Reenter][usize::try_from(roll(2)).unwrap_or(0)],
                    when,
                })),
                None => hostile::plan_bytes(BytesLie {
                    way: BytesWay::Reenter,
                    when,
                }),
            }
        }
        let counted = run(
            seed.wrapping_mul(1_000_003).wrapping_add(round),
            these.max(1),
            threads,
            &exports,
        )
        .expect("the C caller took its arguments");
        for (sum, value) in total.iter_mut().zip(counted.counts) {
            *sum += value;
        }
        for (sum, value) in reached.iter_mut().zip(counted.reached) {
            *sum += value;
        }
        told += hostile::lies_told();
        done += these.max(1) * u64::from(threads);
        round += 1;
    }
    hostile::plan(None);
    hostile::on_reentry(None);
    println!(
        "C CALLER FUZZ seed {seed}: {done} calls on {threads} threads in {:?}, {round} rounds; lies told {told}; implementation objects alive {} (before {before}); entries and exports {CALLED}; {}",
        started.elapsed(),
        hostile::live(),
        printed(&total)
    );
    let reach = reach(&reached);
    println!("{}", reach.as_ref().unwrap_or_else(|missed| missed));
    assert!(
        count(&total, "succeeded") > 0 && count(&total, "adopted") > 0,
        "nothing succeeded or was handed out"
    );
    assert_eq!(
        count(&total, "query_left_pointer"),
        0,
        "a failed QueryInterface left a pointer"
    );
    assert_eq!(
        count(&total, "refused_wrong"),
        0,
        "a refusing entry answered other than E_NOTIMPL or wrote other than null and zeros"
    );
    assert_eq!(
        count(&total, "failed_out_wrong"),
        0,
        "a failed call left an out other than zeros"
    );
    assert_eq!(
        count(&total, "answered_wrong"),
        0,
        "an entry the serving glue answers answered other than the descriptor line promises"
    );
    assert_eq!(
        hostile::live(),
        before,
        "implementation objects outlived the run: a reference was leaked"
    );
    if let Err(missed) = reach {
        panic!("the fuzzing run did not reach every entry: {missed}");
    }
}

/// Every limit the serving glue keeps on a count or a text the C side passes (an argument's, or a field's of a description,
/// in every table and export: `LIMITS`), each judged exactly at its value over the recorders: the call with that many
/// elements, bytes or units reaches the implementation, and the same call, every other argument the same, with one more
/// is refused before the implementation is asked. A limit whose call never reaches the implementation fails too.
#[test]
fn every_limit_of_the_serving_glue_holds_exactly_at_its_value() {
    let _serial = serial();
    quiet();
    let exports = recorder_exports();
    let results = limits(3, 20_000, &exports).expect("the C caller took its arguments");
    let wrong: Vec<String> = LIMITS
        .iter()
        .zip(&results)
        .filter(|(_, [tries, at, past])| *tries >= LIMIT_TRIES || *at == 0 || *past != 0)
        .map(|((_, name, pick, most, what), [tries, at, past])| format!("{name} pick {pick} ({what}) of at most {most}: tries {tries}, calls at the limit {at}, one past it {past}"))
        .collect();
    let tries: u64 = results.iter().map(|[tries, _, _]| tries).sum();
    println!(
        "C CALLER LIMITS: {} limits of the serving glue, each at its value and one past ({tries} extra tries); wrong {}",
        LIMITS.len(),
        wrong.len()
    );
    for line in &wrong {
        println!("LIMIT WRONG {line}");
    }
    assert_eq!(
        wrong,
        Vec::<String>::new(),
        "a limit of the serving glue does not hold exactly at its value"
    );
}
