//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The hostile implementation (src/glue_hostile.rs) of direct3d-12's traits, for tests only: every call is logged by its place, with the values
//! passed by value; an object asked for is made; a structure, a bound object or a list asked for is not (E_NOTIMPL).

#![allow(
    unused_variables,
    unused_imports,
    dead_code,
    unreachable_code,
    clippy::let_unit_value,
    clippy::unit_arg,
    clippy::new_without_default,
    clippy::redundant_closure_call,
    clippy::too_many_lines,
    clippy::unnecessary_lazy_evaluations,
    clippy::option_map_unit_fn,
    reason = "generated: every method and call has the same shape"
)]

#[path = "../../../direct3d-11/implementation/direct/data.rs"]
mod data_direct3d_11;
#[path = "../direct/data.rs"]
mod data_direct3d_12;
#[path = "../../../directx-graphics-infrastructure/implementation/direct/data.rs"]
mod data_directx_graphics_infrastructure;

use wcontainers_component_object_model as component_object_model;
use wcontainers_direct3d_12 as direct3d_12;
use wcontainers_direct3d_12_direct as direct3d_12_direct;
use wcontainers_direct3d_common as direct3d_common;
use wcontainers_direct3d_common_direct as direct3d_common_direct;
use wcontainers_direct3d_common_hostile as direct3d_common_hostile;
use wcontainers_directx_graphics_infrastructure as directx_graphics_infrastructure;

use core::hash::{Hash, Hasher};
use core::marker::PhantomData;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};

use wcontainers_component_object_model::constants::{E_NOINTERFACE, E_NOTIMPL};
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;

/// Where a lie of `Way` is told: a method of the API's traits, the `Drop` of a value of the implementation's (an object,
/// or the bytes a Map lends), an object's `PartialEq`, or an object's `Hash`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    Method,
    Drop,
    Equal,
    Hash,
}

/// How: a panic, a call back into the glue (the function `on_reentry` set), or a call that never returns until the
/// gate opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Panic,
    Reenter,
    Block,
}

/// When: at the nth call of the site since the plan (from 0), or at every nth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    At(u64),
    Every(u64),
}

/// One lie of the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lie {
    pub site: Site,
    pub way: Way,
    pub when: When,
}

/// How bytes lie inside a method of the buffer traits, which never unwind (`no_unwind`): a call back into the glue, or a
/// call that never returns until the gate opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BytesWay {
    Reenter,
    Block,
}

/// One lie of the bytes a Map lends, told at the calls of their methods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BytesLie {
    pub way: BytesWay,
    pub when: When,
}

/// The plan's lies, at most one per site: two tell two lies at once (a method panics while the value the glue holds
/// panics in its drop).
static PLAN: Mutex<Vec<Lie>> = Mutex::new(Vec::new());
static COUNTS: [AtomicU64; 4] = [
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
];
/// The lie of the bytes a Map lends, and the calls of their methods since the plan.
static BYTES_PLAN: Mutex<Option<BytesLie>> = Mutex::new(None);
static BYTES_COUNT: AtomicU64 = AtomicU64::new(0);
static TOLD: AtomicU64 = AtomicU64::new(0);
/// Whether a blocking lie blocks; the gate's epoch, which each release moves on.
static BLOCKING: AtomicBool = AtomicBool::new(false);
static EPOCH: Mutex<u64> = Mutex::new(0);
static RELEASED: Condvar = Condvar::new();
static BLOCKED: AtomicU64 = AtomicU64::new(0);
/// Blocks begun since the process started.
static BEGUN: AtomicU64 = AtomicU64::new(0);
/// Calls of a method the glue never asks.
static NEVER: AtomicU64 = AtomicU64::new(0);
type Reentry = Arc<dyn Fn() + Send + Sync>;
static REENTRY: Mutex<Option<Reentry>> = Mutex::new(None);
/// Objects alive now.
static LIVE: AtomicI64 = AtomicI64::new(0);
/// The next object's identity.
static NEXT: AtomicU64 = AtomicU64::new(1);

thread_local! {
    /// Whether this thread is inside a re-entry already: a re-entry does not re-enter again.
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

/// A site's place in `COUNTS`: its place in `Site`.
fn site_index(site: Site) -> usize {
    site as usize
}

/// Sets the plan (none: honest) and counts every site from 0 again; a blocking plan makes blocking lies block.
pub fn plan(lie: Option<Lie>) {
    plan_all(lie.as_slice(), None);
}

/// Sets a plan of two lies told at once, each at its own site's calls; counts every site from 0 again.
pub fn plan_both(first: Lie, second: Lie) {
    plan_all(&[first, second], None);
}

/// Sets a plan of one lie of the bytes a Map lends; counts every site from 0 again.
pub fn plan_bytes(lie: BytesLie) {
    plan_all(&[], Some(lie));
}

fn plan_all(lies: &[Lie], bytes: Option<BytesLie>) {
    COUNTS
        .iter()
        .for_each(|count| count.store(0, Ordering::SeqCst));
    BYTES_COUNT.store(0, Ordering::SeqCst);
    TOLD.store(0, Ordering::SeqCst);
    set_blocking(
        lies.iter().any(|lie| lie.way == Way::Block)
            || bytes.is_some_and(|lie| lie.way == BytesWay::Block),
    );
    *PLAN.lock().unwrap_or_else(PoisonError::into_inner) = lies.to_vec();
    *BYTES_PLAN.lock().unwrap_or_else(PoisonError::into_inner) = bytes;
}

/// Makes blocking lies (of the plan or of `LyingBytes`) block, or stops them, releasing every blocked call.
pub fn set_blocking(blocking: bool) {
    BLOCKING.store(blocking, Ordering::SeqCst);
    if !blocking {
        release();
    }
}

/// Releases every call blocked now; a later blocking lie blocks again.
pub fn release() {
    *EPOCH.lock().unwrap_or_else(PoisonError::into_inner) += 1;
    RELEASED.notify_all();
}

/// Returns how many calls of a method the glue never asks (`Clone`, `PartialEq`, `Hash`) were made.
pub fn never_asked_calls() -> u64 {
    NEVER.load(Ordering::SeqCst)
}

/// Returns how many blocks began since the process started.
pub fn blocks_begun() -> u64 {
    BEGUN.load(Ordering::SeqCst)
}

/// Returns how many calls wait at the gate now.
pub fn blocked() -> u64 {
    BLOCKED.load(Ordering::SeqCst)
}

/// Returns how many lies were told since the plan.
pub fn lies_told() -> u64 {
    TOLD.load(Ordering::SeqCst)
}

/// Returns how many calls a site had since the plan.
pub fn calls_at(site: Site) -> u64 {
    COUNTS[site_index(site)].load(Ordering::SeqCst)
}

/// Sets what a re-entering lie runs (none: nothing).
pub fn on_reentry(reentry: Option<Reentry>) {
    *REENTRY.lock().unwrap_or_else(PoisonError::into_inner) = reentry;
}

/// Returns how many objects of this crate are alive.
pub fn live() -> i64 {
    LIVE.load(Ordering::SeqCst)
}

/// Waits until the next release, when blocking lies block.
fn wait_at_gate() {
    if !BLOCKING.load(Ordering::SeqCst) {
        return;
    }
    let mut epoch = EPOCH.lock().unwrap_or_else(PoisonError::into_inner);
    let started = *epoch;
    BLOCKED.fetch_add(1, Ordering::SeqCst);
    BEGUN.fetch_add(1, Ordering::SeqCst);
    while *epoch == started && BLOCKING.load(Ordering::SeqCst) {
        epoch = RELEASED.wait(epoch).unwrap_or_else(PoisonError::into_inner);
    }
    drop(epoch);
    BLOCKED.fetch_sub(1, Ordering::SeqCst);
}

/// Runs the re-entry once on this thread, never inside another.
fn reenter() {
    if INSIDE.with(Cell::get) {
        return;
    }
    let reentry = REENTRY
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    let Some(reentry) = reentry else { return };
    struct Leave;
    impl Drop for Leave {
        fn drop(&mut self) {
            INSIDE.with(|inside| inside.set(false));
        }
    }
    INSIDE.with(|inside| inside.set(true));
    let _leave = Leave;
    reentry();
}

/// Whether the call `n` of a site (from 0) is one `when` names.
fn due(when: When, n: u64) -> bool {
    match when {
        When::At(at) => n == at,
        When::Every(every) => every > 0 && n.is_multiple_of(every),
    }
}

/// Tells the plan's lie when this call of `site` is the one it names.
fn lie(site: Site, what: &str) {
    let n = COUNTS[site_index(site)].fetch_add(1, Ordering::SeqCst);
    let hit = PLAN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .copied()
        .find(|lie| lie.site == site && due(lie.when, n));
    let Some(lie) = hit else { return };
    TOLD.fetch_add(1, Ordering::SeqCst);
    match lie.way {
        Way::Panic => panic!("the hostile implementation panics in {what} (call {n} of {site:?})"),
        Way::Reenter => reenter(),
        Way::Block => wait_at_gate(),
    }
}

/// Tells the plan's lie of the bytes a Map lends when this call of their methods is the one it names.
fn lie_in_bytes() {
    let n = BYTES_COUNT.fetch_add(1, Ordering::SeqCst);
    let planned = *BYTES_PLAN.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(lie) = planned.filter(|lie| due(lie.when, n)) else {
        return;
    };
    TOLD.fetch_add(1, Ordering::SeqCst);
    tell_in_bytes(lie.way);
}

/// Tells a lie of bytes inside a method of the buffer traits.
fn tell_in_bytes(way: BytesWay) {
    match way {
        BytesWay::Reenter => reenter(),
        BytesWay::Block => wait_at_gate(),
    }
}

/// The standard trait of an implementation's objects the glue never calls (src/trust.rs), by name.
const CLONE_NAME: &str = "Clone";

/// A method the glue never calls: a call is a defect the tests see.
fn never_asked(what: &str) -> ! {
    NEVER.fetch_add(1, Ordering::SeqCst);
    panic!("the glue asked an implementation's {what}, which it never does (src/trust.rs)")
}

/// How many calls reached the implementation, by place (`Interface::Method`).
static REACHED: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());

/// Returns how many calls of `place` reached the implementation.
pub fn reached(place: &str) -> u64 {
    REACHED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(place)
        .copied()
        .unwrap_or(0)
}

/// How many objects in lists reached the implementation, by place (`Interface::Method`).
static OBJECTS: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());

/// Returns how many objects the lists passed to `place` held when they reached the implementation: each object an element
/// or a field of an element holds, none for an element or a field left out.
pub fn objects_reached(place: &str) -> u64 {
    OBJECTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(place)
        .copied()
        .unwrap_or(0)
}

/// An object's kind and identity as a list's text shows it: `#`, the kind, `@`, the identity.
#[allow(
    dead_code,
    reason = "a hostile implementation whose methods take no list of objects names none"
)]
fn named(kind: &str, identity: u64) -> String {
    let mut name = String::from('#');
    name.push_str(kind);
    name.push('@');
    name.push_str(&identity.to_string());
    name
}

/// The path of an object that is a list's element itself, not a field of one.
pub const ELEMENT: &str = "element";

/// How many objects in lists reached the implementation, by place and by the path of the field holding each (`ELEMENT`, or
/// the fields and union members from the element down, as `OBJECT_PATHS` names them).
static OBJECTS_AT: Mutex<BTreeMap<(String, String), u64>> = Mutex::new(BTreeMap::new());

/// Returns how many objects the lists passed to `place` held at `path` (an entry of `OBJECT_PATHS`) when they reached the
/// implementation; none for a field left out.
pub fn objects_reached_at(place: &str, path: &str) -> u64 {
    OBJECTS_AT
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&(place.to_string(), path.to_string()))
        .copied()
        .unwrap_or(0)
}

/// Every place and path at which objects in lists reached the implementation (each counted at least once), in order: a fuzz
/// shows this is exactly `OBJECT_PATHS`, so no list place or path is reached that the list leaves out.
pub fn object_paths_reached() -> Vec<(String, String)> {
    OBJECTS_AT
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .keys()
        .cloned()
        .collect()
}

/// An object held by a field of a list's element, as the list's text shows it: `named`'s text, `~`, the field's path.
#[allow(
    dead_code,
    reason = "a hostile implementation whose methods take no list of structures holding objects names none"
)]
fn named_at(path: &str, kind: &str, identity: u64) -> String {
    let mut name = named(kind, identity);
    name.push('~');
    name.push_str(path);
    name
}

/// The path each object named in `shown` is held at, in order: the text after its `~` (`named_at`), or `ELEMENT`.
fn paths_named(shown: &str) -> Vec<String> {
    shown
        .split('#')
        .skip(1)
        .map(|after| {
            let token: String = after
                .chars()
                .take_while(|c| {
                    c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '@' | '.' | '~')
                })
                .collect();
            token
                .split_once('~')
                .map_or_else(|| ELEMENT.to_string(), |(_, path)| path.to_string())
        })
        .collect()
}

/// Notes the objects of a list passed to `place` that reached the implementation, from `shown`, its text: each object
/// named in it (`named` or `named_at`, which alone write `#`), by the path it is held at; `none` (an object left out)
/// counts none.
pub fn record_objects(place: &str, shown: &str) {
    let paths = paths_named(shown);
    *OBJECTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(place.to_string())
        .or_default() += u64::try_from(paths.len()).unwrap_or(u64::MAX);
    let mut at = OBJECTS_AT.lock().unwrap_or_else(PoisonError::into_inner);
    for path in paths {
        *at.entry((place.to_string(), path)).or_default() += 1;
    }
}

#[cfg(test)]
#[test]
fn a_list_counts_each_object_named_in_it_and_none_left_out() {
    let shown = format!(
        "{:?}",
        [
            "none".to_string(),
            named("api::Kind", 7),
            "none".to_string(),
            named("api::Other", 12)
        ]
    );
    record_objects("a list of four, two left out", &shown);
    record_objects(
        "a list of four, two left out",
        &format!("{:?}", ["none".to_string()]),
    );
    assert_eq!(objects_reached("a list of four, two left out"), 2);
    assert_eq!(
        objects_reached_at("a list of four, two left out", ELEMENT),
        2
    );
    assert_eq!(objects_reached("a place no list reached"), 0);
}

#[cfg(test)]
#[test]
fn a_list_of_structures_counts_each_object_by_the_field_holding_it() {
    let first = format!(
        "Barrier {{ which: Pair(Both {{ before: {}, after: none }}) }}",
        named_at("which.Pair.before", "api::Kind", 3)
    );
    let second = format!(
        "Barrier {{ which: Pair(Both {{ before: {}, after: {} }}) }}",
        named_at("which.Pair.before", "api::Kind", 4),
        named_at("which.Pair.after", "api::Kind", 5)
    );
    let third = format!(
        "Barrier {{ which: One(Single {{ object: {} }}) }}",
        named_at("which.One.object", "api::Kind", 6)
    );
    record_objects(
        "a list of three structures",
        &format!("{:?}", [first, second, third, "none".to_string()]),
    );
    assert_eq!(objects_reached("a list of three structures"), 4);
    assert_eq!(
        objects_reached_at("a list of three structures", "which.Pair.before"),
        2
    );
    assert_eq!(
        objects_reached_at("a list of three structures", "which.Pair.after"),
        1
    );
    assert_eq!(
        objects_reached_at("a list of three structures", "which.One.object"),
        1
    );
    assert_eq!(objects_reached_at("a list of three structures", ELEMENT), 0);
    assert_eq!(
        objects_reached_at("a list of three structures", "which.One"),
        0
    );
    let reached: Vec<(String, String)> = object_paths_reached()
        .into_iter()
        .filter(|(place, _)| place == "a list of three structures")
        .collect();
    let want = [
        ("a list of three structures", "which.One.object"),
        ("a list of three structures", "which.Pair.after"),
        ("a list of three structures", "which.Pair.before"),
    ];
    assert_eq!(
        reached,
        want.map(|(place, path)| (place.to_string(), path.to_string()))
    );
}

/// The last call of each place that reached the implementation, with the values passed by value.
static LAST: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

/// Returns the last call of `place` that reached the implementation, with the values it passed by value (empty: none).
pub fn last_call(place: &str) -> String {
    LAST.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(place)
        .cloned()
        .unwrap_or_default()
}

/// Calls that reached the implementation whose arguments were not those a row answers with, by place.
static REACHED_OTHERWISE: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());

/// Returns how many calls of `place` reached the implementation with arguments other than `=value`.
pub fn reached_otherwise(place: &str) -> u64 {
    REACHED_OTHERWISE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(place)
        .copied()
        .unwrap_or(0)
}

/// A call of a method of the API's traits.
fn record(call: String) {
    let place = call.split('(').next().unwrap_or("").to_string();
    if let Some((_, value)) = ANSWERED.iter().find(|(answered, _)| *answered == place)
        && !call.contains(&format!("={value}"))
    {
        *REACHED_OTHERWISE
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(place.clone())
            .or_default() += 1;
    }
    count_asked();
    *REACHED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(place.clone())
        .or_default() += 1;
    LAST.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(place, call.clone());
    lie(Site::Method, &call);
}

/// The log line of a call passing no value by value: its place, then an empty list.
#[allow(
    dead_code,
    reason = "a hostile crate whose every method passes a value by value writes none"
)]
fn called(place: &str) -> String {
    format!("{place}()")
}

/// Uses every byte lent and breaks the owner's requirement on purpose, as code nothing verifies may: writes as many as
/// the length says and one past it, reads them back, and the last word and the word past the end by value. The glue's
/// view must cut every request past the end.
fn touch(
    held: wcontainers_component_object_model::structures::HeldBytesMut<
        '_,
        impl wcontainers_volatile_bytes::VolatileBytesMut,
    >,
) {
    let wcontainers_component_object_model::structures::HeldBytesMut {
        bytes,
        memory_writer,
    } = held;
    let length = usize::try_from(bytes.len())
        .unwrap_or(usize::MAX)
        .min(1 << 24);
    let pattern = vec![0xa5_u8; length.saturating_add(1)];
    bytes.write(memory_writer, &pattern);
    let mut back = vec![u8::MIN; length.saturating_add(1)];
    bytes.read(memory_writer, &mut back);
    let end = bytes.len();
    let _ = bytes.read_array_at::<8>(memory_writer, end.saturating_sub(8));
    let _ = bytes.read_array_at::<8>(memory_writer, end);
    bytes.write_array_at(memory_writer, end.saturating_sub(8), [0x5a_u8; 8]);
    bytes.write_array_at(memory_writer, end, [0x5a_u8; 8]);
}

/// One object alive, counted until its last clone drops; its drop lies as the plan says.
#[derive(Debug)]
struct Live(u64);

impl Live {
    fn new() -> Arc<Live> {
        LIVE.fetch_add(1, Ordering::SeqCst);
        Arc::new(Live(NEXT.fetch_add(1, Ordering::SeqCst)))
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        LIVE.fetch_sub(1, Ordering::SeqCst);
        lie(Site::Drop, "Drop");
    }
}

/// The lengths a lying length answers in turn, the first being the honest one.
const LYING_LENGTHS: [u64; 8] = [u64::MAX, 0, 7, 1 << 40, 3, 1 << 20, 16, 4096];

/// Whose turn the next lying length is, over every value of the process.
static TURN: AtomicU64 = AtomicU64::new(0);

/// A length that is honest one time in nine, and else one of `LYING_LENGTHS`.
fn lying_length(honest: u64) -> u64 {
    let turn = TURN.fetch_add(1, Ordering::SeqCst);
    let lies = LYING_LENGTHS.len() as u64 + 1;
    match usize::try_from(turn % lies)
        .ok()
        .and_then(|at| at.checked_sub(1))
        .and_then(|at| LYING_LENGTHS.get(at))
    {
        Some(lie) => *lie,
        None => honest,
    }
}

/// A pitch that is honest one time in four.
fn lying_pitch(honest: u32) -> u32 {
    match TURN.fetch_add(1, Ordering::SeqCst) % 4 {
        0 => honest,
        1 => 0,
        2 => u32::MAX,
        _ => 1,
    }
}

/// Bytes the caller lends the calling glue, lying in every way a safe implementation of the buffer traits can: a length
/// that changes on every call (the `lengths` in turn), other bytes on every read, a value read past the end, and at the
/// nth call of any of its methods, a call back into the glue or a call that never returns until the gate opens.
pub struct LyingBytes {
    lengths: Vec<u64>,
    way: Option<(BytesWay, u64)>,
    asked: AtomicU64,
}

impl LyingBytes {
    /// Bytes whose length answers `lengths` in turn, honest otherwise.
    pub fn lengths(lengths: &[u64]) -> LyingBytes {
        LyingBytes {
            lengths: lengths.to_vec(),
            way: None,
            asked: AtomicU64::new(0),
        }
    }

    /// Bytes of a steady length that lie `way` at the call `at` of any of their methods.
    pub fn lying(way: BytesWay, at: u64) -> LyingBytes {
        LyingBytes {
            lengths: vec![64],
            way: Some((way, at)),
            asked: AtomicU64::new(0),
        }
    }

    /// How many calls of their methods the glue made.
    pub fn asked(&self) -> u64 {
        self.asked.load(Ordering::SeqCst)
    }

    fn call(&self) -> u64 {
        let n = self.asked.fetch_add(1, Ordering::SeqCst);
        if let Some((way, at)) = self.way
            && at == n
        {
            TOLD.fetch_add(1, Ordering::SeqCst);
            tell_in_bytes(way);
        }
        n
    }

    fn length(&self, n: u64) -> u64 {
        match self.lengths.len() {
            0 => 0,
            count => self.lengths[usize::try_from(n).unwrap_or(0) % count],
        }
    }
}

impl wcontainers_volatile_bytes::VolatileBytes for LyingBytes {
    type MemoryWriter = MemoryWriter;

    fn len(&self) -> u64 {
        let n = self.call();
        self.length(n)
    }

    fn read_array_at<const LENGTH: usize>(
        &self,
        _memory_writer: &mut MemoryWriter,
        offset: u64,
    ) -> [u8; LENGTH] {
        let _ = offset;
        let n = self.call();
        [u8::try_from(n % 251).unwrap_or(0); LENGTH]
    }

    /// Fills the whole buffer, whatever the offset and the length it answered.
    fn read_at(&self, _memory_writer: &mut MemoryWriter, offset: u64, into: &mut [u8]) {
        let _ = offset;
        let n = self.call();
        into.fill(u8::try_from(n % 251).unwrap_or(0));
    }
}

/// Keeps no write.
impl wcontainers_volatile_bytes::VolatileBytesMut for LyingBytes {
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        _memory_writer: &mut MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    ) {
        let _ = (offset, bytes);
        let _ = self.call();
    }

    fn write_at(&mut self, _memory_writer: &mut MemoryWriter, offset: u64, bytes: &[u8]) {
        let _ = (offset, bytes);
        let _ = self.call();
    }

    /// Copies nothing.
    fn copy_from(
        &mut self,
        _memory_writer: &mut MemoryWriter,
        _offset: u64,
        _source: &Self,
        _source_offset: u64,
        _length: usize,
    ) {
    }
}

/// A source of the known values of this file's calls, drawn one after another from one seed.
///
/// Each value is the one after the last, from 1 to `i8::MAX` and then from 1 again, so never zero and within every
/// integer type. Each call draws from a source of its own, so that the same call draws the same values, directly and
/// through both glues, and the values of one call differ.
#[allow(dead_code, reason = "a file of no known value draws none")]
struct KnownValues(u8);

#[allow(dead_code, reason = "a file of no known value draws none")]
impl KnownValues {
    /// A source at its seed: its first value is 1.
    fn new() -> KnownValues {
        KnownValues(u8::MIN)
    }

    /// The next value, as an integer type (every one holds 1 to `i8::MAX`, so none takes the default instead).
    fn draw<T: TryFrom<u8> + Default>(&mut self) -> T {
        self.0 = self.0 % i8::MAX.unsigned_abs() + 1;
        T::try_from(self.0).unwrap_or_default()
    }

    /// The next value and a half, as a floating-point type, so that a glue dropping a fraction is seen.
    fn draw_half<T: From<f32>>(&mut self) -> T {
        let whole = f32::from(self.draw::<u8>());
        T::from((whole * 2.0 + 1.0) / 2.0)
    }
}

#[cfg(test)]
mod known_values_tests {
    use super::KnownValues;

    /// A source's values are 1, 2 and on to `i8::MAX`, then 1 again, each as the type asked, as `KnownValues` says.
    #[test]
    fn a_source_counts_from_one_to_the_largest_i8_then_from_one_again() {
        let mut drawn = KnownValues::new();
        let first: Vec<u8> = (0..i8::MAX).map(|_| drawn.draw::<u8>()).collect();
        assert_eq!(first, (1..=127).collect::<Vec<u8>>());
        assert_eq!(drawn.draw::<i8>(), 1);
        assert_eq!(drawn.draw::<u64>(), 2);
        assert_eq!(drawn.draw_half::<f32>(), 3.5);
        assert_eq!(drawn.draw_half::<f64>(), 4.5);
        let mut again = KnownValues::new();
        assert_eq!(again.draw::<i32>(), 1, "a new source starts at its seed");
    }
}

/// Whether the choices of the calls that reach the implementation are noted (`note_choices`).
static NOTING: AtomicBool = AtomicBool::new(false);
/// One choice: the method's place, the part of its arguments chosen, and what it was.
pub type Choice = (&'static str, &'static str, &'static str);
/// That a call reached the implementation at all.
const CALLED: &str = "called";
/// An optional value that is given.
const GIVEN: &str = "given";
/// An optional value that is not given.
const NONE: &str = "none";
/// A Boolean that is false.
const FALSE: &str = "false";
/// A Boolean that is true.
const TRUE: &str = "true";
/// A text of no character.
const EMPTY: &str = "empty";
/// A text of one character or more.
const TEXT: &str = "text";
/// The number zero, or a list of no element.
const ZERO: &str = "0";
/// A number other than zero.
const ANOTHER_NUMBER: &str = "other";
/// A list of one element.
const ONE: &str = "1";
/// A list of two elements or more.
const MORE: &str = "more";
/// An element of a list unlike the first.
const UNLIKE_THE_FIRST: &str = "unlike the first";
/// A resource other than the last one named at the same place.
const UNLIKE_THE_LAST: &str = "unlike the last";
/// An object of no kind of these APIs.
const FOREIGN: &str = "foreign";
/// Each choice noted.
static CHOSEN: Mutex<std::collections::BTreeSet<Choice>> =
    Mutex::new(std::collections::BTreeSet::new());

/// Notes the choices of every call that reaches the implementation from now on.
pub fn note_choices() {
    NOTING.store(true, Ordering::SeqCst);
}

/// Returns whether choices are noted now.
fn noting() -> bool {
    NOTING.load(Ordering::SeqCst)
}

/// Notes that a call of `place` reached the implementation with `choice` at `part` of its arguments.
fn chose(place: &'static str, part: &'static str, choice: &'static str) {
    CHOSEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert((place, part, choice));
}

/// Returns every choice noted, in order.
pub fn choices_reached() -> Vec<Choice> {
    CHOSEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .copied()
        .collect()
}

/// The resource the last GPU address named, by the method's place and the part of its arguments: its identity.
static ADDRESSED: Mutex<BTreeMap<(&'static str, &'static str), u64>> = Mutex::new(BTreeMap::new());

/// Notes that a GPU address names the resource `identity`, and whether the last one at the same part named another.
fn addressed(place: &'static str, part: &'static str, identity: u64) {
    let last = ADDRESSED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert((place, part), identity);
    if last.is_some_and(|last| last != identity) {
        chose(place, part, UNLIKE_THE_LAST);
    }
}

/// How a number, written `shown`, is noted: `ZERO` or `ANOTHER_NUMBER`.
fn number(shown: &str) -> &'static str {
    if shown == ZERO { ZERO } else { ANOTHER_NUMBER }
}

/// How a list's length is noted: `ZERO`, `ONE` or `MORE`.
fn length(elements: usize) -> &'static str {
    match elements {
        0 => ZERO,
        1 => ONE,
        _ => MORE,
    }
}

/// Returns whether an element of a list, each written as `shown` gives it, is unlike the first.
fn unlike(mut shown: impl Iterator<Item = String>) -> bool {
    shown
        .next()
        .is_some_and(|first| shown.any(|one| one != first))
}

/// Returns every choice `CHOICES` lists, in order.
pub fn choices_listed() -> Vec<Choice> {
    let mut listed: Vec<Choice> = CHOICES
        .iter()
        .flat_map(|&(place, part, choices)| {
            choices.iter().map(move |&choice| (place, part, choice))
        })
        .collect();
    listed.sort_unstable();
    listed
}

#[cfg(test)]
mod choices_tests {
    use super::{Choice, addressed, choices_reached, length, number, unlike};

    /// A list's elements are unlike the first only where one is: not in an empty list, nor in one of one element or of the
    /// same element again.
    #[test]
    fn elements_are_unlike_the_first_only_where_one_is() {
        let lists: [&[&str]; 5] = [&[], &["a"], &["a", "a"], &["a", "b"], &["a", "a", "b"]];
        assert_eq!(
            lists.map(|list| unlike(list.iter().map(|one| one.to_string()))),
            [false, false, false, true, true]
        );
    }

    /// A resource is noted only where the last one named at the same part of the same method was another.
    #[test]
    fn a_resource_is_noted_only_where_the_last_one_was_another() {
        let noted = |place: &'static str, resources: &[(&'static str, u64)]| -> Vec<Choice> {
            resources
                .iter()
                .for_each(|&(part, identity)| addressed(place, part, identity));
            choices_reached()
                .into_iter()
                .filter(|(at, ..)| *at == place)
                .collect()
        };
        assert_eq!(
            noted(
                "the same resource",
                &[("a", 1), ("a", 1), ("b", 2), ("b", 2)]
            ),
            []
        );
        assert_eq!(
            noted("another resource", &[("a", 1), ("b", 1), ("a", 2)]),
            [("another resource", "a", "unlike the last")]
        );
    }

    /// A number is told from zero alone, a length up to one.
    #[test]
    fn numbers_and_lengths_are_told_apart_as_documented() {
        assert_eq!(
            ["0", "1", "-1", "0.5", "NaN"].map(number),
            ["0", "other", "other", "other", "other"]
        );
        assert_eq!([0, 1, 2, 3].map(length), ["0", "1", "more", "more"]);
    }
}

std::thread_local! {
    /// How many calls of the API's methods reached the implementation on this thread.
    static ASKED_HERE: Cell<u64> = const { Cell::new(0) };
}

/// Counts one call of the API's methods on this thread.
fn count_asked() {
    ASKED_HERE.with(|asked| asked.set(asked.get().wrapping_add(1)));
}

/// Returns how many calls of the API's methods reached this crate's implementation on this thread: a caller on one
/// thread tells by it whether one call of its own reached the implementation, whatever other threads call.
pub fn asked_here() -> u64 {
    ASKED_HERE.with(Cell::get)
}

/// The bytes every Map lends, and the pitches it answers.
const MAPPED_LENGTH: usize = 65536;
const MAPPED_ROW_PITCH: u32 = 4096;
const MAPPED_DEPTH_PITCH: u32 = 65536;

/// Bytes the hostile implementation lends for a Map.
#[derive(Debug)]
pub struct HostileBytes(Arc<Mutex<Vec<u8>>>);

impl HostileBytes {
    /// New bytes, of the length every Map lends, whose answers lie.
    pub fn new() -> HostileBytes {
        HostileBytes(Arc::new(Mutex::new(vec![0; MAPPED_LENGTH])))
    }
}

impl Default for HostileBytes {
    fn default() -> HostileBytes {
        HostileBytes::new()
    }
}

impl wcontainers_volatile_bytes::VolatileBytes for HostileBytes {
    type MemoryWriter = MemoryWriter;

    fn len(&self) -> u64 {
        lie_in_bytes();
        lying_length(MAPPED_LENGTH as u64)
    }

    fn read_array_at<const LENGTH: usize>(
        &self,
        _memory_writer: &mut MemoryWriter,
        offset: u64,
    ) -> [u8; LENGTH] {
        let _ = offset;
        lie_in_bytes();
        [u8::try_from(TURN.fetch_add(1, Ordering::SeqCst) % 251).unwrap_or(0); LENGTH]
    }

    /// Fills the whole buffer with other bytes on every read, whatever the offset and the length it answered.
    fn read_at(&self, _memory_writer: &mut MemoryWriter, offset: u64, into: &mut [u8]) {
        let _ = offset;
        lie_in_bytes();
        into.fill(u8::try_from(TURN.fetch_add(1, Ordering::SeqCst) % 251).unwrap_or(0));
    }
}

/// Keeps no write.
impl wcontainers_volatile_bytes::VolatileBytesMut for HostileBytes {
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        _memory_writer: &mut MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    ) {
        let _ = (offset, bytes);
        lie_in_bytes();
    }

    fn write_at(&mut self, _memory_writer: &mut MemoryWriter, offset: u64, bytes: &[u8]) {
        let _ = (offset, bytes);
        lie_in_bytes();
    }

    /// Copies nothing.
    fn copy_from(
        &mut self,
        _memory_writer: &mut MemoryWriter,
        _offset: u64,
        _source: &Self,
        _source_offset: u64,
        _length: usize,
    ) {
    }
}

impl Drop for HostileBytes {
    fn drop(&mut self) {
        lie(Site::Drop, "Mapped::drop");
    }
}

/// A recorded object of the kind `CommandAllocator`.
pub struct HostileCommandAllocator<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> HostileCommandAllocator<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> HostileCommandAllocator<A> {
        HostileCommandAllocator {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for HostileCommandAllocator<A> {
    fn clone(&self) -> HostileCommandAllocator<A> {
        never_asked(CLONE_NAME)
    }
}

impl<A> PartialEq for HostileCommandAllocator<A> {
    fn eq(&self, other: &HostileCommandAllocator<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for HostileCommandAllocator<A> {}

impl<A> Hash for HostileCommandAllocator<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for HostileCommandAllocator<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("HostileCommandAllocator")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `CommandQueue`.
pub struct HostileCommandQueue<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> HostileCommandQueue<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> HostileCommandQueue<A> {
        HostileCommandQueue {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for HostileCommandQueue<A> {
    fn clone(&self) -> HostileCommandQueue<A> {
        never_asked(CLONE_NAME)
    }
}

impl<A> PartialEq for HostileCommandQueue<A> {
    fn eq(&self, other: &HostileCommandQueue<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for HostileCommandQueue<A> {}

impl<A> Hash for HostileCommandQueue<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for HostileCommandQueue<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("HostileCommandQueue")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `DescriptorHeap`.
pub struct HostileDescriptorHeap<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> HostileDescriptorHeap<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> HostileDescriptorHeap<A> {
        HostileDescriptorHeap {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for HostileDescriptorHeap<A> {
    fn clone(&self) -> HostileDescriptorHeap<A> {
        never_asked(CLONE_NAME)
    }
}

impl<A> PartialEq for HostileDescriptorHeap<A> {
    fn eq(&self, other: &HostileDescriptorHeap<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for HostileDescriptorHeap<A> {}

impl<A> Hash for HostileDescriptorHeap<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for HostileDescriptorHeap<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("HostileDescriptorHeap")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `Device`.
pub struct HostileDevice<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> HostileDevice<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> HostileDevice<A> {
        HostileDevice {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for HostileDevice<A> {
    fn clone(&self) -> HostileDevice<A> {
        never_asked(CLONE_NAME)
    }
}

impl<A> PartialEq for HostileDevice<A> {
    fn eq(&self, other: &HostileDevice<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for HostileDevice<A> {}

impl<A> Hash for HostileDevice<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for HostileDevice<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("HostileDevice")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `Fence`.
pub struct HostileFence<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> HostileFence<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> HostileFence<A> {
        HostileFence {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for HostileFence<A> {
    fn clone(&self) -> HostileFence<A> {
        never_asked(CLONE_NAME)
    }
}

impl<A> PartialEq for HostileFence<A> {
    fn eq(&self, other: &HostileFence<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for HostileFence<A> {}

impl<A> Hash for HostileFence<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for HostileFence<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("HostileFence")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `GraphicsCommandList`.
pub struct HostileGraphicsCommandList<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> HostileGraphicsCommandList<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> HostileGraphicsCommandList<A> {
        HostileGraphicsCommandList {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for HostileGraphicsCommandList<A> {
    fn clone(&self) -> HostileGraphicsCommandList<A> {
        never_asked(CLONE_NAME)
    }
}

impl<A> PartialEq for HostileGraphicsCommandList<A> {
    fn eq(&self, other: &HostileGraphicsCommandList<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for HostileGraphicsCommandList<A> {}

impl<A> Hash for HostileGraphicsCommandList<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for HostileGraphicsCommandList<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("HostileGraphicsCommandList")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `PipelineState`.
pub struct HostilePipelineState<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> HostilePipelineState<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> HostilePipelineState<A> {
        HostilePipelineState {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for HostilePipelineState<A> {
    fn clone(&self) -> HostilePipelineState<A> {
        never_asked(CLONE_NAME)
    }
}

impl<A> PartialEq for HostilePipelineState<A> {
    fn eq(&self, other: &HostilePipelineState<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for HostilePipelineState<A> {}

impl<A> Hash for HostilePipelineState<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for HostilePipelineState<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("HostilePipelineState")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `QueryHeap`.
pub struct HostileQueryHeap<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> HostileQueryHeap<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> HostileQueryHeap<A> {
        HostileQueryHeap {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for HostileQueryHeap<A> {
    fn clone(&self) -> HostileQueryHeap<A> {
        never_asked(CLONE_NAME)
    }
}

impl<A> PartialEq for HostileQueryHeap<A> {
    fn eq(&self, other: &HostileQueryHeap<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for HostileQueryHeap<A> {}

impl<A> Hash for HostileQueryHeap<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for HostileQueryHeap<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("HostileQueryHeap")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `Resource`.
pub struct HostileResource<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> HostileResource<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> HostileResource<A> {
        HostileResource {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for HostileResource<A> {
    fn clone(&self) -> HostileResource<A> {
        never_asked(CLONE_NAME)
    }
}

impl<A> PartialEq for HostileResource<A> {
    fn eq(&self, other: &HostileResource<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for HostileResource<A> {}

impl<A> Hash for HostileResource<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for HostileResource<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("HostileResource")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `RootSignature`.
pub struct HostileRootSignature<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> HostileRootSignature<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> HostileRootSignature<A> {
        HostileRootSignature {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for HostileRootSignature<A> {
    fn clone(&self) -> HostileRootSignature<A> {
        never_asked(CLONE_NAME)
    }
}

impl<A> PartialEq for HostileRootSignature<A> {
    fn eq(&self, other: &HostileRootSignature<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for HostileRootSignature<A> {}

impl<A> Hash for HostileRootSignature<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for HostileRootSignature<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("HostileRootSignature")
            .field(&self.live.0)
            .finish()
    }
}

/// An API value whose objects are this hostile implementation's.
pub trait Hostile:
    direct3d_12::Direct3D12<
        CommandAllocator = HostileCommandAllocator<Self>,
        CommandQueue = HostileCommandQueue<Self>,
        DescriptorHeap = HostileDescriptorHeap<Self>,
        Device = HostileDevice<Self>,
        Fence = HostileFence<Self>,
        GraphicsCommandList = HostileGraphicsCommandList<Self>,
        PipelineState = HostilePipelineState<Self>,
        QueryHeap = HostileQueryHeap<Self>,
        Resource = HostileResource<Self>,
        RootSignature = HostileRootSignature<Self>,
        Mapped = HostileBytes,
    > + direct3d_common_hostile::Hostile
{
}

impl<A: Hostile> direct3d_12::CommandAllocator for HostileCommandAllocator<A> {
    fn reset(&self) -> Result<(), component_object_model::structures::HResult> {
        record(called(direct3d_12::names::ID3D12_COMMAND_ALLOCATOR_RESET));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_COMMAND_ALLOCATOR_RESET,
                "",
                CALLED,
            );
        }
        Ok(())
    }
}

impl<A: Hostile> direct3d_12::Pageable for HostileCommandAllocator<A> {}

impl<A: Hostile> direct3d_12::DeviceChild for HostileCommandAllocator<A> {}

impl<A: Hostile> direct3d_12::Object for HostileCommandAllocator<A> {
    type Api = A;
}

impl<A: Hostile> direct3d_12::CommandQueue for HostileCommandQueue<A> {
    fn execute_command_lists(
        &self,
        command_lists: &[Option<direct3d_12::CommandListRef<'_, Self::Api>>],
    ) {
        let _ = &command_lists;
        record(called(
            direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
        ));
        record_objects(
            direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
            &format!(
                "{:?}",
                command_lists
                    .iter()
                    .map(|item| item.as_ref().map_or_else(
                        || "none".to_string(),
                        |object| match &object {
                            direct3d_12::CommandListRef::GraphicsCommandList(x) =>
                                named(direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND, x.identity()),
                        }
                    ))
                    .collect::<Vec<_>>()
            ),
        );
        if noting() {
            chose(
                direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
                "command_lists.len()",
                length(command_lists.len()),
            );
            if unlike(command_lists.iter().map(|element| {
                element.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| match &object {
                        direct3d_12::CommandListRef::GraphicsCommandList(x) => {
                            named(direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND, x.identity())
                        }
                    },
                )
            })) {
                chose(
                    direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
                    "command_lists[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in command_lists.iter() {
                chose(
                    direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
                    "command_lists[]",
                    if element.is_some() { GIVEN } else { NONE },
                );
                if let Some(given) = &element {
                    chose(
                        direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
                        "command_lists[]",
                        match &given {
                            direct3d_12::CommandListRef::GraphicsCommandList(_) => {
                                direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
                            }
                        },
                    );
                }
            }
        }
    }
    fn signal(
        &self,
        fence: &<Self::Api as direct3d_12::Direct3D12>::Fence,
        value: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &fence;
        let _ = &value;
        record(format!(
            "{}(value={:?})",
            direct3d_12::names::ID3D12_COMMAND_QUEUE_SIGNAL,
            value
        ));
        if noting() {
            chose(direct3d_12::names::ID3D12_COMMAND_QUEUE_SIGNAL, "", CALLED);
            chose(
                direct3d_12::names::ID3D12_COMMAND_QUEUE_SIGNAL,
                "value",
                number(&value.to_string()),
            );
        }
        Ok(())
    }
}

impl<A: Hostile> direct3d_12::Pageable for HostileCommandQueue<A> {}

impl<A: Hostile> direct3d_12::DeviceChild for HostileCommandQueue<A> {}

impl<A: Hostile> direct3d_12::Object for HostileCommandQueue<A> {
    type Api = A;
}

impl<A: Hostile> direct3d_12::DescriptorHeap for HostileDescriptorHeap<A> {
    fn get_desc(&self) -> direct3d_12::structures::DescriptorHeapDesc {
        record(called(direct3d_12::names::ID3D12_DESCRIPTOR_HEAP_GET_DESC));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_DESCRIPTOR_HEAP_GET_DESC,
                "",
                CALLED,
            );
        }
        direct3d_12::structures::DescriptorHeapDesc {
            type_: direct3d_12::enumerations::DescriptorHeapType(0),
            num_descriptors: 0_u32,
            flags: direct3d_12::enumerations::DescriptorHeapFlags(0),
            node_mask: 0_u32,
        }
    }
}

impl<A: Hostile> direct3d_12::Pageable for HostileDescriptorHeap<A> {}

impl<A: Hostile> direct3d_12::DeviceChild for HostileDescriptorHeap<A> {}

impl<A: Hostile> direct3d_12::Object for HostileDescriptorHeap<A> {
    type Api = A;
}

impl<A: Hostile> direct3d_12::Device for HostileDevice<A> {
    fn create_command_queue(
        &self,
        desc: &direct3d_12::structures::CommandQueueDesc,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let _ = &desc;
        let _ = &riid;
        record(called(
            direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
                "desc.type_",
                number(&desc.type_.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
                "desc.priority",
                number(&desc.priority.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
                "desc.flags",
                number(&desc.flags.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
                "desc.node_mask",
                number(&desc.node_mask.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
                "riid.data1",
                number(&riid.data1.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
                "riid.data2",
                number(&riid.data2.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
                "riid.data3",
                number(&riid.data3.to_string()),
            );
            if unlike(riid.data4.iter().map(|element| format!("{element:?}"))) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
                    "riid.data4[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in riid.data4.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
                    "riid.data4[]",
                    number(&element.to_string()),
                );
            }
        }
        Ok(
            if [
                direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandAllocator(HostileCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(HostileCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(HostileDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(HostileDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(HostileFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(HostileGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(HostilePipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(HostileQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(HostileResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(HostileRootSignature::new())
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
    fn create_command_allocator(
        &self,
        type_: direct3d_12::enumerations::CommandListType,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let _ = &type_;
        let _ = &riid;
        record(format!(
            "{}(type_={:?})",
            direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
            type_
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
                "type_",
                number(&type_.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
                "riid.data1",
                number(&riid.data1.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
                "riid.data2",
                number(&riid.data2.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
                "riid.data3",
                number(&riid.data3.to_string()),
            );
            if unlike(riid.data4.iter().map(|element| format!("{element:?}"))) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
                    "riid.data4[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in riid.data4.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
                    "riid.data4[]",
                    number(&element.to_string()),
                );
            }
        }
        Ok(
            if [
                direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandAllocator(HostileCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(HostileCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(HostileDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(HostileDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(HostileFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(HostileGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(HostilePipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(HostileQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(HostileResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(HostileRootSignature::new())
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
    fn create_graphics_pipeline_state(
        &self,
        desc: &direct3d_12::structures::GraphicsPipelineStateDesc<'_, Self::Api>,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let _ = &desc;
        let _ = &riid;
        record(called(
            direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.root_signature",
                if desc.root_signature.is_some() {
                    GIVEN
                } else {
                    NONE
                },
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.vs.shader_bytecode.len()",
                length(desc.vs.shader_bytecode.len()),
            );
            if unlike(
                desc.vs
                    .shader_bytecode
                    .iter()
                    .map(|element| format!("{element:?}")),
            ) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.vs.shader_bytecode[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in desc.vs.shader_bytecode.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.vs.shader_bytecode[]",
                    number(&element.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.ps.shader_bytecode.len()",
                length(desc.ps.shader_bytecode.len()),
            );
            if unlike(
                desc.ps
                    .shader_bytecode
                    .iter()
                    .map(|element| format!("{element:?}")),
            ) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.ps.shader_bytecode[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in desc.ps.shader_bytecode.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.ps.shader_bytecode[]",
                    number(&element.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.ds.shader_bytecode.len()",
                length(desc.ds.shader_bytecode.len()),
            );
            if unlike(
                desc.ds
                    .shader_bytecode
                    .iter()
                    .map(|element| format!("{element:?}")),
            ) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.ds.shader_bytecode[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in desc.ds.shader_bytecode.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.ds.shader_bytecode[]",
                    number(&element.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.hs.shader_bytecode.len()",
                length(desc.hs.shader_bytecode.len()),
            );
            if unlike(
                desc.hs
                    .shader_bytecode
                    .iter()
                    .map(|element| format!("{element:?}")),
            ) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.hs.shader_bytecode[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in desc.hs.shader_bytecode.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.hs.shader_bytecode[]",
                    number(&element.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.gs.shader_bytecode.len()",
                length(desc.gs.shader_bytecode.len()),
            );
            if unlike(
                desc.gs
                    .shader_bytecode
                    .iter()
                    .map(|element| format!("{element:?}")),
            ) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.gs.shader_bytecode[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in desc.gs.shader_bytecode.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.gs.shader_bytecode[]",
                    number(&element.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.stream_output.so_declaration.len()",
                length(desc.stream_output.so_declaration.len()),
            );
            if unlike(
                desc.stream_output
                    .so_declaration
                    .iter()
                    .map(|element| format!("{element:?}")),
            ) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.stream_output.so_declaration[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in desc.stream_output.so_declaration.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.stream_output.so_declaration[].stream",
                    number(&element.stream.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.stream_output.so_declaration[].semantic_name",
                    element
                        .semantic_name
                        .as_ref()
                        .map_or(NONE, |given| if given.is_empty() { EMPTY } else { TEXT }),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.stream_output.so_declaration[].semantic_index",
                    number(&element.semantic_index.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.stream_output.so_declaration[].start_component",
                    number(&element.start_component.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.stream_output.so_declaration[].component_count",
                    number(&element.component_count.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.stream_output.so_declaration[].output_slot",
                    number(&element.output_slot.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.stream_output.buffer_strides.len()",
                length(desc.stream_output.buffer_strides.len()),
            );
            if unlike(
                desc.stream_output
                    .buffer_strides
                    .iter()
                    .map(|element| format!("{element:?}")),
            ) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.stream_output.buffer_strides[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in desc.stream_output.buffer_strides.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.stream_output.buffer_strides[]",
                    number(&element.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.stream_output.rasterized_stream",
                number(&desc.stream_output.rasterized_stream.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.blend_state.alpha_to_coverage_enable",
                if desc.blend_state.alpha_to_coverage_enable.to_string() == TRUE {
                    TRUE
                } else {
                    FALSE
                },
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.blend_state.independent_blend_enable",
                if desc.blend_state.independent_blend_enable.to_string() == TRUE {
                    TRUE
                } else {
                    FALSE
                },
            );
            if unlike(
                desc.blend_state
                    .render_target
                    .iter()
                    .map(|element| format!("{element:?}")),
            ) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.blend_state.render_target[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in desc.blend_state.render_target.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.blend_state.render_target[].blend_enable",
                    if element.blend_enable.to_string() == TRUE {
                        TRUE
                    } else {
                        FALSE
                    },
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.blend_state.render_target[].logic_op_enable",
                    if element.logic_op_enable.to_string() == TRUE {
                        TRUE
                    } else {
                        FALSE
                    },
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.blend_state.render_target[].src_blend",
                    number(&element.src_blend.0.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.blend_state.render_target[].dest_blend",
                    number(&element.dest_blend.0.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.blend_state.render_target[].blend_op",
                    number(&element.blend_op.0.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.blend_state.render_target[].src_blend_alpha",
                    number(&element.src_blend_alpha.0.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.blend_state.render_target[].dest_blend_alpha",
                    number(&element.dest_blend_alpha.0.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.blend_state.render_target[].blend_op_alpha",
                    number(&element.blend_op_alpha.0.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.blend_state.render_target[].logic_op",
                    number(&element.logic_op.0.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.blend_state.render_target[].render_target_write_mask",
                    number(&element.render_target_write_mask.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.sample_mask",
                number(&desc.sample_mask.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.rasterizer_state.fill_mode",
                number(&desc.rasterizer_state.fill_mode.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.rasterizer_state.cull_mode",
                number(&desc.rasterizer_state.cull_mode.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.rasterizer_state.front_counter_clockwise",
                if desc.rasterizer_state.front_counter_clockwise.to_string() == TRUE {
                    TRUE
                } else {
                    FALSE
                },
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.rasterizer_state.depth_bias",
                number(&desc.rasterizer_state.depth_bias.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.rasterizer_state.depth_bias_clamp",
                number(&desc.rasterizer_state.depth_bias_clamp.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.rasterizer_state.slope_scaled_depth_bias",
                number(&desc.rasterizer_state.slope_scaled_depth_bias.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.rasterizer_state.depth_clip_enable",
                if desc.rasterizer_state.depth_clip_enable.to_string() == TRUE {
                    TRUE
                } else {
                    FALSE
                },
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.rasterizer_state.multisample_enable",
                if desc.rasterizer_state.multisample_enable.to_string() == TRUE {
                    TRUE
                } else {
                    FALSE
                },
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.rasterizer_state.antialiased_line_enable",
                if desc.rasterizer_state.antialiased_line_enable.to_string() == TRUE {
                    TRUE
                } else {
                    FALSE
                },
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.rasterizer_state.forced_sample_count",
                number(&desc.rasterizer_state.forced_sample_count.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.rasterizer_state.conservative_raster",
                number(&desc.rasterizer_state.conservative_raster.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.depth_stencil_state.depth_enable",
                if desc.depth_stencil_state.depth_enable.to_string() == TRUE {
                    TRUE
                } else {
                    FALSE
                },
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.depth_stencil_state.depth_write_mask",
                number(&desc.depth_stencil_state.depth_write_mask.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.depth_stencil_state.depth_func",
                number(&desc.depth_stencil_state.depth_func.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.depth_stencil_state.stencil_enable",
                if desc.depth_stencil_state.stencil_enable.to_string() == TRUE {
                    TRUE
                } else {
                    FALSE
                },
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.depth_stencil_state.stencil_read_mask",
                number(&desc.depth_stencil_state.stencil_read_mask.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.depth_stencil_state.stencil_write_mask",
                number(&desc.depth_stencil_state.stencil_write_mask.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.depth_stencil_state.front_face.stencil_fail_op",
                number(
                    &desc
                        .depth_stencil_state
                        .front_face
                        .stencil_fail_op
                        .0
                        .to_string(),
                ),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.depth_stencil_state.front_face.stencil_depth_fail_op",
                number(
                    &desc
                        .depth_stencil_state
                        .front_face
                        .stencil_depth_fail_op
                        .0
                        .to_string(),
                ),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.depth_stencil_state.front_face.stencil_pass_op",
                number(
                    &desc
                        .depth_stencil_state
                        .front_face
                        .stencil_pass_op
                        .0
                        .to_string(),
                ),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.depth_stencil_state.front_face.stencil_func",
                number(
                    &desc
                        .depth_stencil_state
                        .front_face
                        .stencil_func
                        .0
                        .to_string(),
                ),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.depth_stencil_state.back_face.stencil_fail_op",
                number(
                    &desc
                        .depth_stencil_state
                        .back_face
                        .stencil_fail_op
                        .0
                        .to_string(),
                ),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.depth_stencil_state.back_face.stencil_depth_fail_op",
                number(
                    &desc
                        .depth_stencil_state
                        .back_face
                        .stencil_depth_fail_op
                        .0
                        .to_string(),
                ),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.depth_stencil_state.back_face.stencil_pass_op",
                number(
                    &desc
                        .depth_stencil_state
                        .back_face
                        .stencil_pass_op
                        .0
                        .to_string(),
                ),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.depth_stencil_state.back_face.stencil_func",
                number(
                    &desc
                        .depth_stencil_state
                        .back_face
                        .stencil_func
                        .0
                        .to_string(),
                ),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.input_layout.input_element_descs.len()",
                length(desc.input_layout.input_element_descs.len()),
            );
            if unlike(
                desc.input_layout
                    .input_element_descs
                    .iter()
                    .map(|element| format!("{element:?}")),
            ) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.input_layout.input_element_descs[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in desc.input_layout.input_element_descs.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.input_layout.input_element_descs[].semantic_name",
                    if element.semantic_name.is_empty() {
                        EMPTY
                    } else {
                        TEXT
                    },
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.input_layout.input_element_descs[].semantic_index",
                    number(&element.semantic_index.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.input_layout.input_element_descs[].format",
                    number(&element.format.0.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.input_layout.input_element_descs[].input_slot",
                    number(&element.input_slot.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.input_layout.input_element_descs[].aligned_byte_offset",
                    number(&element.aligned_byte_offset.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.input_layout.input_element_descs[].input_slot_class",
                    number(&element.input_slot_class.0.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.input_layout.input_element_descs[].instance_data_step_rate",
                    number(&element.instance_data_step_rate.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.ib_strip_cut_value",
                number(&desc.ib_strip_cut_value.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.primitive_topology_type",
                number(&desc.primitive_topology_type.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.num_render_targets",
                number(&desc.num_render_targets.to_string()),
            );
            if unlike(
                desc.rtv_formats
                    .iter()
                    .map(|element| format!("{element:?}")),
            ) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.rtv_formats[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in desc.rtv_formats.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.rtv_formats[]",
                    number(&element.0.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.dsv_format",
                number(&desc.dsv_format.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.sample_desc.count",
                number(&desc.sample_desc.count.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.sample_desc.quality",
                number(&desc.sample_desc.quality.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.node_mask",
                number(&desc.node_mask.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.cached_pso.cached_blob.len()",
                length(desc.cached_pso.cached_blob.len()),
            );
            if unlike(
                desc.cached_pso
                    .cached_blob
                    .iter()
                    .map(|element| format!("{element:?}")),
            ) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.cached_pso.cached_blob[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in desc.cached_pso.cached_blob.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "desc.cached_pso.cached_blob[]",
                    number(&element.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "desc.flags",
                number(&desc.flags.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "riid.data1",
                number(&riid.data1.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "riid.data2",
                number(&riid.data2.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "riid.data3",
                number(&riid.data3.to_string()),
            );
            if unlike(riid.data4.iter().map(|element| format!("{element:?}"))) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "riid.data4[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in riid.data4.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                    "riid.data4[]",
                    number(&element.to_string()),
                );
            }
        }
        Ok(
            if [
                direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandAllocator(HostileCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(HostileCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(HostileDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(HostileDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(HostileFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(HostileGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(HostilePipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(HostileQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(HostileResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(HostileRootSignature::new())
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
    fn create_compute_pipeline_state(
        &self,
        desc: &direct3d_12::structures::ComputePipelineStateDesc<'_, Self::Api>,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let _ = &desc;
        let _ = &riid;
        record(called(
            direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                "desc.root_signature",
                if desc.root_signature.is_some() {
                    GIVEN
                } else {
                    NONE
                },
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                "desc.cs.shader_bytecode.len()",
                length(desc.cs.shader_bytecode.len()),
            );
            if unlike(
                desc.cs
                    .shader_bytecode
                    .iter()
                    .map(|element| format!("{element:?}")),
            ) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                    "desc.cs.shader_bytecode[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in desc.cs.shader_bytecode.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                    "desc.cs.shader_bytecode[]",
                    number(&element.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                "desc.node_mask",
                number(&desc.node_mask.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                "desc.cached_pso.cached_blob.len()",
                length(desc.cached_pso.cached_blob.len()),
            );
            if unlike(
                desc.cached_pso
                    .cached_blob
                    .iter()
                    .map(|element| format!("{element:?}")),
            ) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                    "desc.cached_pso.cached_blob[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in desc.cached_pso.cached_blob.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                    "desc.cached_pso.cached_blob[]",
                    number(&element.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                "desc.flags",
                number(&desc.flags.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                "riid.data1",
                number(&riid.data1.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                "riid.data2",
                number(&riid.data2.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                "riid.data3",
                number(&riid.data3.to_string()),
            );
            if unlike(riid.data4.iter().map(|element| format!("{element:?}"))) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                    "riid.data4[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in riid.data4.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                    "riid.data4[]",
                    number(&element.to_string()),
                );
            }
        }
        Ok(
            if [
                direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandAllocator(HostileCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(HostileCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(HostileDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(HostileDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(HostileFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(HostileGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(HostilePipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(HostileQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(HostileResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(HostileRootSignature::new())
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
    fn create_command_list(
        &self,
        node_mask: u32,
        type_: direct3d_12::enumerations::CommandListType,
        command_allocator: &<Self::Api as direct3d_12::Direct3D12>::CommandAllocator,
        initial_state: Option<&<Self::Api as direct3d_12::Direct3D12>::PipelineState>,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let _ = &node_mask;
        let _ = &type_;
        let _ = &command_allocator;
        let _ = &initial_state;
        let _ = &riid;
        record(format!(
            "{}(node_mask={:?}, type_={:?})",
            direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
            node_mask,
            type_
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
                "node_mask",
                number(&node_mask.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
                "type_",
                number(&type_.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
                "initial_state",
                if initial_state.is_some() { GIVEN } else { NONE },
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
                "riid.data1",
                number(&riid.data1.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
                "riid.data2",
                number(&riid.data2.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
                "riid.data3",
                number(&riid.data3.to_string()),
            );
            if unlike(riid.data4.iter().map(|element| format!("{element:?}"))) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
                    "riid.data4[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in riid.data4.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
                    "riid.data4[]",
                    number(&element.to_string()),
                );
            }
        }
        Ok(
            if [
                direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandAllocator(HostileCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(HostileCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(HostileDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(HostileDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(HostileFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(HostileGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(HostilePipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(HostileQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(HostileResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(HostileRootSignature::new())
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
    fn create_descriptor_heap(
        &self,
        descriptor_heap_desc: &direct3d_12::structures::DescriptorHeapDesc,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let _ = &descriptor_heap_desc;
        let _ = &riid;
        record(called(
            direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
                "descriptor_heap_desc.type_",
                number(&descriptor_heap_desc.type_.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
                "descriptor_heap_desc.num_descriptors",
                number(&descriptor_heap_desc.num_descriptors.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
                "descriptor_heap_desc.flags",
                number(&descriptor_heap_desc.flags.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
                "descriptor_heap_desc.node_mask",
                number(&descriptor_heap_desc.node_mask.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
                "riid.data1",
                number(&riid.data1.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
                "riid.data2",
                number(&riid.data2.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
                "riid.data3",
                number(&riid.data3.to_string()),
            );
            if unlike(riid.data4.iter().map(|element| format!("{element:?}"))) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
                    "riid.data4[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in riid.data4.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
                    "riid.data4[]",
                    number(&element.to_string()),
                );
            }
        }
        Ok(
            if [
                direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandAllocator(HostileCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(HostileCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(HostileDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(HostileDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(HostileFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(HostileGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(HostilePipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(HostileQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(HostileResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(HostileRootSignature::new())
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
    fn create_root_signature(
        &self,
        node_mask: u32,
        blob_with_root_signature: &[u8],
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let _ = &node_mask;
        let _ = &blob_with_root_signature;
        let _ = &riid;
        record(format!(
            "{}(node_mask={:?})",
            direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
            node_mask
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
                "node_mask",
                number(&node_mask.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
                "blob_with_root_signature.len()",
                length(blob_with_root_signature.len()),
            );
            if unlike(
                blob_with_root_signature
                    .iter()
                    .map(|element| format!("{element:?}")),
            ) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
                    "blob_with_root_signature[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in blob_with_root_signature.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
                    "blob_with_root_signature[]",
                    number(&element.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
                "riid.data1",
                number(&riid.data1.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
                "riid.data2",
                number(&riid.data2.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
                "riid.data3",
                number(&riid.data3.to_string()),
            );
            if unlike(riid.data4.iter().map(|element| format!("{element:?}"))) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
                    "riid.data4[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in riid.data4.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
                    "riid.data4[]",
                    number(&element.to_string()),
                );
            }
        }
        Ok(
            if [
                direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandAllocator(HostileCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(HostileCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(HostileDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(HostileDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(HostileFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(HostileGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(HostilePipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(HostileQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(HostileResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(HostileRootSignature::new())
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
    fn create_shader_resource_view(
        &self,
        resource: Option<&<Self::Api as direct3d_12::Direct3D12>::Resource>,
        desc: Option<&direct3d_12::structures::ShaderResourceViewDesc>,
        dest_descriptor: direct3d_12::Descriptor<'_, Self::Api>,
    ) {
        let _ = &resource;
        let _ = &desc;
        let _ = &dest_descriptor;
        record(called(
            direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                "resource",
                if resource.is_some() { GIVEN } else { NONE },
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                "desc",
                if desc.is_some() { GIVEN } else { NONE },
            );
            if let Some(given) = &desc {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.format",
                    number(&given.format.0.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.view_dimension",
                    number(&given.view_dimension.0.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.shader4_component_mapping",
                    number(&given.shader4_component_mapping.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.buffer.first_element",
                    number(&given.anonymous.buffer.first_element.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.buffer.num_elements",
                    number(&given.anonymous.buffer.num_elements.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.buffer.structure_byte_stride",
                    number(&given.anonymous.buffer.structure_byte_stride.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.buffer.flags",
                    number(&given.anonymous.buffer.flags.0.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_1d.most_detailed_mip",
                    number(&given.anonymous.texture_1d.most_detailed_mip.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_1d.mip_levels",
                    number(&given.anonymous.texture_1d.mip_levels.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_1d.resource_min_lod_clamp",
                    number(
                        &given
                            .anonymous
                            .texture_1d
                            .resource_min_lod_clamp
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_1d_array.most_detailed_mip",
                    number(
                        &given
                            .anonymous
                            .texture_1d_array
                            .most_detailed_mip
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_1d_array.mip_levels",
                    number(&given.anonymous.texture_1d_array.mip_levels.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_1d_array.first_array_slice",
                    number(
                        &given
                            .anonymous
                            .texture_1d_array
                            .first_array_slice
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_1d_array.array_size",
                    number(&given.anonymous.texture_1d_array.array_size.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_1d_array.resource_min_lod_clamp",
                    number(
                        &given
                            .anonymous
                            .texture_1d_array
                            .resource_min_lod_clamp
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_2d.most_detailed_mip",
                    number(&given.anonymous.texture_2d.most_detailed_mip.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_2d.mip_levels",
                    number(&given.anonymous.texture_2d.mip_levels.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_2d.plane_slice",
                    number(&given.anonymous.texture_2d.plane_slice.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_2d.resource_min_lod_clamp",
                    number(
                        &given
                            .anonymous
                            .texture_2d
                            .resource_min_lod_clamp
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_2d_array.most_detailed_mip",
                    number(
                        &given
                            .anonymous
                            .texture_2d_array
                            .most_detailed_mip
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_2d_array.mip_levels",
                    number(&given.anonymous.texture_2d_array.mip_levels.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_2d_array.first_array_slice",
                    number(
                        &given
                            .anonymous
                            .texture_2d_array
                            .first_array_slice
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_2d_array.array_size",
                    number(&given.anonymous.texture_2d_array.array_size.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_2d_array.plane_slice",
                    number(&given.anonymous.texture_2d_array.plane_slice.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_2d_array.resource_min_lod_clamp",
                    number(
                        &given
                            .anonymous
                            .texture_2d_array
                            .resource_min_lod_clamp
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_2dms.unused_field_nothing_to_define",
                    number(
                        &given
                            .anonymous
                            .texture_2dms
                            .unused_field_nothing_to_define
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_2dms_array.first_array_slice",
                    number(
                        &given
                            .anonymous
                            .texture_2dms_array
                            .first_array_slice
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_2dms_array.array_size",
                    number(&given.anonymous.texture_2dms_array.array_size.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_3d.most_detailed_mip",
                    number(&given.anonymous.texture_3d.most_detailed_mip.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_3d.mip_levels",
                    number(&given.anonymous.texture_3d.mip_levels.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_3d.resource_min_lod_clamp",
                    number(
                        &given
                            .anonymous
                            .texture_3d
                            .resource_min_lod_clamp
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_cube.most_detailed_mip",
                    number(&given.anonymous.texture_cube.most_detailed_mip.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_cube.mip_levels",
                    number(&given.anonymous.texture_cube.mip_levels.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_cube.resource_min_lod_clamp",
                    number(
                        &given
                            .anonymous
                            .texture_cube
                            .resource_min_lod_clamp
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_cube_array.most_detailed_mip",
                    number(
                        &given
                            .anonymous
                            .texture_cube_array
                            .most_detailed_mip
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_cube_array.mip_levels",
                    number(&given.anonymous.texture_cube_array.mip_levels.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_cube_array.first_2d_array_face",
                    number(
                        &given
                            .anonymous
                            .texture_cube_array
                            .first_2d_array_face
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_cube_array.num_cubes",
                    number(&given.anonymous.texture_cube_array.num_cubes.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.texture_cube_array.resource_min_lod_clamp",
                    number(
                        &given
                            .anonymous
                            .texture_cube_array
                            .resource_min_lod_clamp
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                    "desc.anonymous.raytracing_acceleration_structure.location",
                    number(
                        &given
                            .anonymous
                            .raytracing_acceleration_structure
                            .location
                            .to_string(),
                    ),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                "dest_descriptor.index",
                number(&dest_descriptor.index.to_string()),
            );
        }
    }
    fn create_render_target_view(
        &self,
        resource: Option<&<Self::Api as direct3d_12::Direct3D12>::Resource>,
        desc: Option<&direct3d_12::structures::RenderTargetViewDesc>,
        dest_descriptor: direct3d_12::Descriptor<'_, Self::Api>,
    ) {
        let _ = &resource;
        let _ = &desc;
        let _ = &dest_descriptor;
        record(called(
            direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                "resource",
                if resource.is_some() { GIVEN } else { NONE },
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                "desc",
                if desc.is_some() { GIVEN } else { NONE },
            );
            if let Some(given) = &desc {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.format",
                    number(&given.format.0.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.view_dimension",
                    number(&given.view_dimension.0.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.buffer.first_element",
                    number(&given.anonymous.buffer.first_element.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.buffer.num_elements",
                    number(&given.anonymous.buffer.num_elements.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_1d.mip_slice",
                    number(&given.anonymous.texture_1d.mip_slice.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_1d_array.mip_slice",
                    number(&given.anonymous.texture_1d_array.mip_slice.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_1d_array.first_array_slice",
                    number(
                        &given
                            .anonymous
                            .texture_1d_array
                            .first_array_slice
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_1d_array.array_size",
                    number(&given.anonymous.texture_1d_array.array_size.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_2d.mip_slice",
                    number(&given.anonymous.texture_2d.mip_slice.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_2d.plane_slice",
                    number(&given.anonymous.texture_2d.plane_slice.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_2d_array.mip_slice",
                    number(&given.anonymous.texture_2d_array.mip_slice.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_2d_array.first_array_slice",
                    number(
                        &given
                            .anonymous
                            .texture_2d_array
                            .first_array_slice
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_2d_array.array_size",
                    number(&given.anonymous.texture_2d_array.array_size.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_2d_array.plane_slice",
                    number(&given.anonymous.texture_2d_array.plane_slice.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_2dms.unused_field_nothing_to_define",
                    number(
                        &given
                            .anonymous
                            .texture_2dms
                            .unused_field_nothing_to_define
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_2dms_array.first_array_slice",
                    number(
                        &given
                            .anonymous
                            .texture_2dms_array
                            .first_array_slice
                            .to_string(),
                    ),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_2dms_array.array_size",
                    number(&given.anonymous.texture_2dms_array.array_size.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_3d.mip_slice",
                    number(&given.anonymous.texture_3d.mip_slice.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_3d.first_w_slice",
                    number(&given.anonymous.texture_3d.first_w_slice.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                    "desc.anonymous.texture_3d.w_size",
                    number(&given.anonymous.texture_3d.w_size.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                "dest_descriptor.index",
                number(&dest_descriptor.index.to_string()),
            );
        }
    }
    fn create_committed_resource(
        &self,
        heap_properties: &direct3d_12::structures::HeapProperties,
        heap_flags: direct3d_12::enumerations::HeapFlags,
        desc: &direct3d_12::structures::ResourceDesc,
        initial_resource_state: direct3d_12::enumerations::ResourceStates,
        optimized_clear_value: Option<&direct3d_12::structures::ClearValue>,
        riid_resource: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let _ = &heap_properties;
        let _ = &heap_flags;
        let _ = &desc;
        let _ = &initial_resource_state;
        let _ = &optimized_clear_value;
        let _ = &riid_resource;
        record(format!(
            "{}(heap_flags={:?}, initial_resource_state={:?})",
            direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
            heap_flags,
            initial_resource_state
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "heap_properties.type_",
                number(&heap_properties.type_.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "heap_properties.cpu_page_property",
                number(&heap_properties.cpu_page_property.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "heap_properties.memory_pool_preference",
                number(&heap_properties.memory_pool_preference.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "heap_properties.creation_node_mask",
                number(&heap_properties.creation_node_mask.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "heap_properties.visible_node_mask",
                number(&heap_properties.visible_node_mask.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "heap_flags",
                number(&heap_flags.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "desc.dimension",
                number(&desc.dimension.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "desc.alignment",
                number(&desc.alignment.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "desc.width",
                number(&desc.width.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "desc.height",
                number(&desc.height.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "desc.depth_or_array_size",
                number(&desc.depth_or_array_size.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "desc.mip_levels",
                number(&desc.mip_levels.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "desc.format",
                number(&desc.format.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "desc.sample_desc.count",
                number(&desc.sample_desc.count.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "desc.sample_desc.quality",
                number(&desc.sample_desc.quality.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "desc.layout",
                number(&desc.layout.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "desc.flags",
                number(&desc.flags.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "initial_resource_state",
                number(&initial_resource_state.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "optimized_clear_value",
                if optimized_clear_value.is_some() {
                    GIVEN
                } else {
                    NONE
                },
            );
            if let Some(given) = &optimized_clear_value {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                    "optimized_clear_value.format",
                    number(&given.format.0.to_string()),
                );
                if unlike(
                    given
                        .anonymous
                        .color
                        .iter()
                        .map(|element| format!("{element:?}")),
                ) {
                    chose(
                        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                        "optimized_clear_value.anonymous.color[]",
                        UNLIKE_THE_FIRST,
                    );
                }
                for element in given.anonymous.color.iter() {
                    chose(
                        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                        "optimized_clear_value.anonymous.color[]",
                        number(&element.to_string()),
                    );
                }
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                    "optimized_clear_value.anonymous.depth_stencil.depth",
                    number(&given.anonymous.depth_stencil.depth.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                    "optimized_clear_value.anonymous.depth_stencil.stencil",
                    number(&given.anonymous.depth_stencil.stencil.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "riid_resource.data1",
                number(&riid_resource.data1.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "riid_resource.data2",
                number(&riid_resource.data2.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                "riid_resource.data3",
                number(&riid_resource.data3.to_string()),
            );
            if unlike(
                riid_resource
                    .data4
                    .iter()
                    .map(|element| format!("{element:?}")),
            ) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                    "riid_resource.data4[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in riid_resource.data4.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                    "riid_resource.data4[]",
                    number(&element.to_string()),
                );
            }
        }
        Ok(
            if [
                direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::CommandAllocator(HostileCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::CommandQueue(HostileCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::DescriptorHeap(HostileDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::Device(HostileDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::Fence(HostileFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(HostileGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::PipelineState(HostilePipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::QueryHeap(HostileQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::Resource(HostileResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::RootSignature(HostileRootSignature::new())
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
    fn create_fence(
        &self,
        initial_value: u64,
        flags: direct3d_12::enumerations::FenceFlags,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let _ = &initial_value;
        let _ = &flags;
        let _ = &riid;
        record(format!(
            "{}(initial_value={:?}, flags={:?})",
            direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
            initial_value,
            flags
        ));
        if noting() {
            chose(direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE, "", CALLED);
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
                "initial_value",
                number(&initial_value.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
                "flags",
                number(&flags.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
                "riid.data1",
                number(&riid.data1.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
                "riid.data2",
                number(&riid.data2.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
                "riid.data3",
                number(&riid.data3.to_string()),
            );
            if unlike(riid.data4.iter().map(|element| format!("{element:?}"))) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
                    "riid.data4[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in riid.data4.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
                    "riid.data4[]",
                    number(&element.to_string()),
                );
            }
        }
        Ok(
            if [
                direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandAllocator(HostileCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(HostileCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(HostileDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(HostileDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(HostileFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(HostileGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(HostilePipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(HostileQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(HostileResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(HostileRootSignature::new())
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
    fn get_copyable_footprints(
        &self,
        resource_desc: &direct3d_12::structures::ResourceDesc,
        first_subresource: u32,
        num_subresources: u32,
        base_offset: u64,
    ) -> (
        Vec<direct3d_12::structures::PlacedSubresourceFootprint>,
        Vec<u32>,
        Vec<u64>,
        u64,
    ) {
        let _ = &resource_desc;
        let _ = &first_subresource;
        let _ = &num_subresources;
        let _ = &base_offset;
        record(format!(
            "{}(first_subresource={:?}, num_subresources={:?}, base_offset={:?})",
            direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
            first_subresource,
            num_subresources,
            base_offset
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "resource_desc.dimension",
                number(&resource_desc.dimension.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "resource_desc.alignment",
                number(&resource_desc.alignment.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "resource_desc.width",
                number(&resource_desc.width.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "resource_desc.height",
                number(&resource_desc.height.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "resource_desc.depth_or_array_size",
                number(&resource_desc.depth_or_array_size.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "resource_desc.mip_levels",
                number(&resource_desc.mip_levels.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "resource_desc.format",
                number(&resource_desc.format.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "resource_desc.sample_desc.count",
                number(&resource_desc.sample_desc.count.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "resource_desc.sample_desc.quality",
                number(&resource_desc.sample_desc.quality.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "resource_desc.layout",
                number(&resource_desc.layout.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "resource_desc.flags",
                number(&resource_desc.flags.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "first_subresource",
                number(&first_subresource.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "num_subresources",
                number(&num_subresources.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "base_offset",
                number(&base_offset.to_string()),
            );
        }
        (
            (0..num_subresources.min(4))
                .map(|_| direct3d_12::structures::PlacedSubresourceFootprint {
                    offset: 0_u64,
                    footprint: direct3d_12::structures::SubresourceFootprint {
                        format: directx_graphics_infrastructure::enumerations::Format(0),
                        width: 0_u32,
                        height: 0_u32,
                        depth: 0_u32,
                        row_pitch: 0_u32,
                    },
                })
                .collect(),
            (0..num_subresources.min(4))
                .map(|_| Default::default())
                .collect(),
            (0..num_subresources.min(4))
                .map(|_| Default::default())
                .collect(),
            Default::default(),
        )
    }
    fn create_query_heap(
        &self,
        desc: &direct3d_12::structures::QueryHeapDesc,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let _ = &desc;
        let _ = &riid;
        record(called(direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
                "desc.type_",
                number(&desc.type_.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
                "desc.count",
                number(&desc.count.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
                "desc.node_mask",
                number(&desc.node_mask.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
                "riid.data1",
                number(&riid.data1.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
                "riid.data2",
                number(&riid.data2.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
                "riid.data3",
                number(&riid.data3.to_string()),
            );
            if unlike(riid.data4.iter().map(|element| format!("{element:?}"))) {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
                    "riid.data4[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in riid.data4.iter() {
                chose(
                    direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
                    "riid.data4[]",
                    number(&element.to_string()),
                );
            }
        }
        Ok(
            if [
                direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandAllocator(HostileCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(HostileCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(HostileDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(HostileDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(HostileFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(HostileGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(HostilePipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(HostileQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(HostileResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(HostileRootSignature::new())
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Hostile> direct3d_12::Object for HostileDevice<A> {
    type Api = A;
}

impl<A: Hostile> direct3d_12::Fence for HostileFence<A> {
    fn get_completed_value(&self) -> u64 {
        record(called(direct3d_12::names::ID3D12_FENCE_GET_COMPLETED_VALUE));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_FENCE_GET_COMPLETED_VALUE,
                "",
                CALLED,
            );
        }
        Default::default()
    }
    fn set_event_on_completion(
        &self,
        value: u64,
        h_event: component_object_model::structures::Handle,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &value;
        let _ = &h_event;
        record(format!(
            "{}(value={:?}, h_event={:?})",
            direct3d_12::names::ID3D12_FENCE_SET_EVENT_ON_COMPLETION,
            value,
            h_event
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_FENCE_SET_EVENT_ON_COMPLETION,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_FENCE_SET_EVENT_ON_COMPLETION,
                "value",
                number(&value.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_FENCE_SET_EVENT_ON_COMPLETION,
                "h_event",
                number(&h_event.0.to_string()),
            );
        }
        Ok(())
    }
}

impl<A: Hostile> direct3d_12::Pageable for HostileFence<A> {}

impl<A: Hostile> direct3d_12::DeviceChild for HostileFence<A> {}

impl<A: Hostile> direct3d_12::Object for HostileFence<A> {
    type Api = A;
}

impl<A: Hostile> direct3d_12::GraphicsCommandList for HostileGraphicsCommandList<A> {
    fn close(&self) -> Result<(), component_object_model::structures::HResult> {
        record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLOSE,
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLOSE,
                "",
                CALLED,
            );
        }
        Ok(())
    }
    fn reset(
        &self,
        allocator: &<Self::Api as direct3d_12::Direct3D12>::CommandAllocator,
        initial_state: Option<&<Self::Api as direct3d_12::Direct3D12>::PipelineState>,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &allocator;
        let _ = &initial_state;
        record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESET,
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESET,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESET,
                "initial_state",
                if initial_state.is_some() { GIVEN } else { NONE },
            );
        }
        Ok(())
    }
    fn draw_instanced(
        &self,
        vertex_count_per_instance: u32,
        instance_count: u32,
        start_vertex_location: u32,
        start_instance_location: u32,
    ) {
        let _ = &vertex_count_per_instance;
        let _ = &instance_count;
        let _ = &start_vertex_location;
        let _ = &start_instance_location;
        record(format!(
            "{}(vertex_count_per_instance={:?}, instance_count={:?}, start_vertex_location={:?}, start_instance_location={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED,
            vertex_count_per_instance,
            instance_count,
            start_vertex_location,
            start_instance_location
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED,
                "vertex_count_per_instance",
                number(&vertex_count_per_instance.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED,
                "instance_count",
                number(&instance_count.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED,
                "start_vertex_location",
                number(&start_vertex_location.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED,
                "start_instance_location",
                number(&start_instance_location.to_string()),
            );
        }
    }
    fn draw_indexed_instanced(
        &self,
        index_count_per_instance: u32,
        instance_count: u32,
        start_index_location: u32,
        base_vertex_location: i32,
        start_instance_location: u32,
    ) {
        let _ = &index_count_per_instance;
        let _ = &instance_count;
        let _ = &start_index_location;
        let _ = &base_vertex_location;
        let _ = &start_instance_location;
        record(format!(
            "{}(index_count_per_instance={:?}, instance_count={:?}, start_index_location={:?}, base_vertex_location={:?}, start_instance_location={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
            index_count_per_instance,
            instance_count,
            start_index_location,
            base_vertex_location,
            start_instance_location
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
                "index_count_per_instance",
                number(&index_count_per_instance.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
                "instance_count",
                number(&instance_count.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
                "start_index_location",
                number(&start_index_location.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
                "base_vertex_location",
                number(&base_vertex_location.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
                "start_instance_location",
                number(&start_instance_location.to_string()),
            );
        }
    }
    fn dispatch(
        &self,
        thread_group_count_x: u32,
        thread_group_count_y: u32,
        thread_group_count_z: u32,
    ) {
        let _ = &thread_group_count_x;
        let _ = &thread_group_count_y;
        let _ = &thread_group_count_z;
        record(format!(
            "{}(thread_group_count_x={:?}, thread_group_count_y={:?}, thread_group_count_z={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DISPATCH,
            thread_group_count_x,
            thread_group_count_y,
            thread_group_count_z
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DISPATCH,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DISPATCH,
                "thread_group_count_x",
                number(&thread_group_count_x.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DISPATCH,
                "thread_group_count_y",
                number(&thread_group_count_y.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DISPATCH,
                "thread_group_count_z",
                number(&thread_group_count_z.to_string()),
            );
        }
    }
    fn copy_buffer_region(
        &self,
        dst_buffer: &<Self::Api as direct3d_12::Direct3D12>::Resource,
        dst_offset: u64,
        src_buffer: &<Self::Api as direct3d_12::Direct3D12>::Resource,
        src_offset: u64,
        num_bytes: u64,
    ) {
        let _ = &dst_buffer;
        let _ = &dst_offset;
        let _ = &src_buffer;
        let _ = &src_offset;
        let _ = &num_bytes;
        record(format!(
            "{}(dst_offset={:?}, src_offset={:?}, num_bytes={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_BUFFER_REGION,
            dst_offset,
            src_offset,
            num_bytes
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_BUFFER_REGION,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_BUFFER_REGION,
                "dst_offset",
                number(&dst_offset.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_BUFFER_REGION,
                "src_offset",
                number(&src_offset.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_BUFFER_REGION,
                "num_bytes",
                number(&num_bytes.to_string()),
            );
        }
    }
    fn copy_texture_region(
        &self,
        dst: &direct3d_12::structures::TextureCopyLocation<'_, Self::Api>,
        dst_x: u32,
        dst_y: u32,
        dst_z: u32,
        src: &direct3d_12::structures::TextureCopyLocation<'_, Self::Api>,
        src_box: Option<&direct3d_12::structures::Box>,
    ) {
        let _ = &dst;
        let _ = &dst_x;
        let _ = &dst_y;
        let _ = &dst_z;
        let _ = &src;
        let _ = &src_box;
        record(format!(
            "{}(dst_x={:?}, dst_y={:?}, dst_z={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
            dst_x,
            dst_y,
            dst_z
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "dst.resource",
                if dst.resource.is_some() { GIVEN } else { NONE },
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "dst.type_",
                number(&dst.type_.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "dst.anonymous.placed_footprint.offset",
                number(&dst.anonymous.placed_footprint.offset.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "dst.anonymous.placed_footprint.footprint.format",
                number(
                    &dst.anonymous
                        .placed_footprint
                        .footprint
                        .format
                        .0
                        .to_string(),
                ),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "dst.anonymous.placed_footprint.footprint.width",
                number(&dst.anonymous.placed_footprint.footprint.width.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "dst.anonymous.placed_footprint.footprint.height",
                number(&dst.anonymous.placed_footprint.footprint.height.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "dst.anonymous.placed_footprint.footprint.depth",
                number(&dst.anonymous.placed_footprint.footprint.depth.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "dst.anonymous.placed_footprint.footprint.row_pitch",
                number(
                    &dst.anonymous
                        .placed_footprint
                        .footprint
                        .row_pitch
                        .to_string(),
                ),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "dst.anonymous.subresource_index",
                number(&dst.anonymous.subresource_index.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "dst_x",
                number(&dst_x.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "dst_y",
                number(&dst_y.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "dst_z",
                number(&dst_z.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "src.resource",
                if src.resource.is_some() { GIVEN } else { NONE },
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "src.type_",
                number(&src.type_.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "src.anonymous.placed_footprint.offset",
                number(&src.anonymous.placed_footprint.offset.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "src.anonymous.placed_footprint.footprint.format",
                number(
                    &src.anonymous
                        .placed_footprint
                        .footprint
                        .format
                        .0
                        .to_string(),
                ),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "src.anonymous.placed_footprint.footprint.width",
                number(&src.anonymous.placed_footprint.footprint.width.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "src.anonymous.placed_footprint.footprint.height",
                number(&src.anonymous.placed_footprint.footprint.height.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "src.anonymous.placed_footprint.footprint.depth",
                number(&src.anonymous.placed_footprint.footprint.depth.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "src.anonymous.placed_footprint.footprint.row_pitch",
                number(
                    &src.anonymous
                        .placed_footprint
                        .footprint
                        .row_pitch
                        .to_string(),
                ),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "src.anonymous.subresource_index",
                number(&src.anonymous.subresource_index.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                "src_box",
                if src_box.is_some() { GIVEN } else { NONE },
            );
            if let Some(given) = &src_box {
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                    "src_box.left",
                    number(&given.left.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                    "src_box.top",
                    number(&given.top.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                    "src_box.front",
                    number(&given.front.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                    "src_box.right",
                    number(&given.right.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                    "src_box.bottom",
                    number(&given.bottom.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                    "src_box.back",
                    number(&given.back.to_string()),
                );
            }
        }
    }
    fn ia_set_primitive_topology(
        &self,
        primitive_topology: direct3d_common::enumerations::PrimitiveTopology,
    ) {
        let _ = &primitive_topology;
        record(format!(
            "{}(primitive_topology={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_PRIMITIVE_TOPOLOGY,
            primitive_topology
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_PRIMITIVE_TOPOLOGY,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_PRIMITIVE_TOPOLOGY,
                "primitive_topology",
                number(&primitive_topology.0.to_string()),
            );
        }
    }
    fn set_pipeline_state(
        &self,
        pipeline_state: &<Self::Api as direct3d_12::Direct3D12>::PipelineState,
    ) {
        let _ = &pipeline_state;
        record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_PIPELINE_STATE,
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_PIPELINE_STATE,
                "",
                CALLED,
            );
        }
    }
    fn resource_barrier(
        &self,
        barriers: &[direct3d_12::structures::ResourceBarrier<'_, Self::Api>],
    ) {
        let _ = &barriers;
        record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        ));
        record_objects(direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER, &format!("{:?}", barriers.iter().map(|object| format!("ResourceBarrier {{ flags: {:?}, anonymous: {} }}", object.flags, match &object.anonymous { direct3d_12::structures::ResourceBarrierAnonymous::Transition(member) => format!("Transition(ResourceTransitionBarrier {{ resource: {}, subresource: {:?}, state_before: {:?}, state_after: {:?} }})", member.resource.as_ref().map_or_else(|| "none".to_string(), |object| named_at("anonymous.Transition.resource", direct3d_12::names::RESOURCE_KIND, object.identity())), member.subresource, member.state_before, member.state_after), direct3d_12::structures::ResourceBarrierAnonymous::Aliasing(member) => format!("Aliasing(ResourceAliasingBarrier {{ resource_before: {}, resource_after: {} }})", member.resource_before.as_ref().map_or_else(|| "none".to_string(), |object| named_at("anonymous.Aliasing.resource_before", direct3d_12::names::RESOURCE_KIND, object.identity())), member.resource_after.as_ref().map_or_else(|| "none".to_string(), |object| named_at("anonymous.Aliasing.resource_after", direct3d_12::names::RESOURCE_KIND, object.identity()))), direct3d_12::structures::ResourceBarrierAnonymous::Uav(member) => format!("Uav(ResourceUavBarrier {{ resource: {} }})", member.resource.as_ref().map_or_else(|| "none".to_string(), |object| named_at("anonymous.Uav.resource", direct3d_12::names::RESOURCE_KIND, object.identity()))) })).collect::<Vec<_>>()));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
                "barriers.len()",
                length(barriers.len()),
            );
            if unlike(barriers.iter().map(|element| format!("ResourceBarrier {{ flags: {:?}, anonymous: {} }}", element.flags, match &element.anonymous { direct3d_12::structures::ResourceBarrierAnonymous::Transition(member) => format!("Transition(ResourceTransitionBarrier {{ resource: {}, subresource: {:?}, state_before: {:?}, state_after: {:?} }})", member.resource.as_ref().map_or_else(|| "none".to_string(), |object| named_at("anonymous.Transition.resource", direct3d_12::names::RESOURCE_KIND, object.identity())), member.subresource, member.state_before, member.state_after), direct3d_12::structures::ResourceBarrierAnonymous::Aliasing(member) => format!("Aliasing(ResourceAliasingBarrier {{ resource_before: {}, resource_after: {} }})", member.resource_before.as_ref().map_or_else(|| "none".to_string(), |object| named_at("anonymous.Aliasing.resource_before", direct3d_12::names::RESOURCE_KIND, object.identity())), member.resource_after.as_ref().map_or_else(|| "none".to_string(), |object| named_at("anonymous.Aliasing.resource_after", direct3d_12::names::RESOURCE_KIND, object.identity()))), direct3d_12::structures::ResourceBarrierAnonymous::Uav(member) => format!("Uav(ResourceUavBarrier {{ resource: {} }})", member.resource.as_ref().map_or_else(|| "none".to_string(), |object| named_at("anonymous.Uav.resource", direct3d_12::names::RESOURCE_KIND, object.identity()))) }))) {
chose(direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER, "barriers[]", UNLIKE_THE_FIRST);
}
            for element in barriers.iter() {
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
                    "barriers[].flags",
                    number(&element.flags.0.to_string()),
                );
                match &element.anonymous {
                    direct3d_12::structures::ResourceBarrierAnonymous::Transition(member) => {
                        chose(
                            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
                            "barriers[].anonymous",
                            "Transition",
                        );
                        chose(
                            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
                            "barriers[].anonymous.Transition.resource",
                            if member.resource.is_some() {
                                GIVEN
                            } else {
                                NONE
                            },
                        );
                        chose(
                            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
                            "barriers[].anonymous.Transition.subresource",
                            number(&member.subresource.to_string()),
                        );
                        chose(
                            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
                            "barriers[].anonymous.Transition.state_before",
                            number(&member.state_before.0.to_string()),
                        );
                        chose(
                            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
                            "barriers[].anonymous.Transition.state_after",
                            number(&member.state_after.0.to_string()),
                        );
                    }
                    direct3d_12::structures::ResourceBarrierAnonymous::Aliasing(member) => {
                        chose(
                            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
                            "barriers[].anonymous",
                            "Aliasing",
                        );
                        chose(
                            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
                            "barriers[].anonymous.Aliasing.resource_before",
                            if member.resource_before.is_some() {
                                GIVEN
                            } else {
                                NONE
                            },
                        );
                        chose(
                            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
                            "barriers[].anonymous.Aliasing.resource_after",
                            if member.resource_after.is_some() {
                                GIVEN
                            } else {
                                NONE
                            },
                        );
                    }
                    direct3d_12::structures::ResourceBarrierAnonymous::Uav(member) => {
                        chose(
                            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
                            "barriers[].anonymous",
                            "Uav",
                        );
                        chose(
                            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
                            "barriers[].anonymous.Uav.resource",
                            if member.resource.is_some() {
                                GIVEN
                            } else {
                                NONE
                            },
                        );
                    }
                }
            }
        }
    }
    fn set_descriptor_heaps(
        &self,
        descriptor_heaps: &[Option<&<Self::Api as direct3d_12::Direct3D12>::DescriptorHeap>],
    ) {
        let _ = &descriptor_heaps;
        record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
        ));
        record_objects(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
            &format!(
                "{:?}",
                descriptor_heaps
                    .iter()
                    .map(|item| item.as_ref().map_or_else(
                        || "none".to_string(),
                        |object| named(direct3d_12::names::DESCRIPTOR_HEAP_KIND, object.identity())
                    ))
                    .collect::<Vec<_>>()
            ),
        );
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
                "descriptor_heaps.len()",
                length(descriptor_heaps.len()),
            );
            if unlike(descriptor_heaps.iter().map(|element| {
                element.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| named(direct3d_12::names::DESCRIPTOR_HEAP_KIND, object.identity()),
                )
            })) {
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
                    "descriptor_heaps[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in descriptor_heaps.iter() {
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
                    "descriptor_heaps[]",
                    if element.is_some() { GIVEN } else { NONE },
                );
            }
        }
    }
    fn set_compute_root_signature(
        &self,
        root_signature: Option<&<Self::Api as direct3d_12::Direct3D12>::RootSignature>,
    ) {
        let _ = &root_signature;
        record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_SIGNATURE,
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_SIGNATURE,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_SIGNATURE,
                "root_signature",
                if root_signature.is_some() {
                    GIVEN
                } else {
                    NONE
                },
            );
        }
    }
    fn set_graphics_root_signature(
        &self,
        root_signature: Option<&<Self::Api as direct3d_12::Direct3D12>::RootSignature>,
    ) {
        let _ = &root_signature;
        record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_SIGNATURE,
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_SIGNATURE,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_SIGNATURE,
                "root_signature",
                if root_signature.is_some() {
                    GIVEN
                } else {
                    NONE
                },
            );
        }
    }
    fn set_graphics_root_descriptor_table(
        &self,
        root_parameter_index: u32,
        base_descriptor: direct3d_12::Descriptor<'_, Self::Api>,
    ) {
        let _ = &root_parameter_index;
        let _ = &base_descriptor;
        record(format!(
            "{}(root_parameter_index={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_DESCRIPTOR_TABLE,
            root_parameter_index
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_DESCRIPTOR_TABLE,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_DESCRIPTOR_TABLE,
                "root_parameter_index",
                number(&root_parameter_index.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_DESCRIPTOR_TABLE,
                "base_descriptor.index",
                number(&base_descriptor.index.to_string()),
            );
        }
    }
    fn set_compute_root_constant_buffer_view(
        &self,
        root_parameter_index: u32,
        buffer_location: direct3d_12::GpuAddress<'_, Self::Api>,
    ) {
        let _ = &root_parameter_index;
        let _ = &buffer_location;
        record(format!(
            "{}(root_parameter_index={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW,
            root_parameter_index
        ));
        if noting() {
            chose(direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW, "", CALLED);
            chose(direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW, "root_parameter_index", number(&root_parameter_index.to_string()));
            addressed(direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW, "buffer_location.resource", buffer_location.resource.identity());
            chose(direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW, "buffer_location.offset", number(&buffer_location.offset.to_string()));
        }
    }
    fn set_graphics_root_constant_buffer_view(
        &self,
        root_parameter_index: u32,
        buffer_location: direct3d_12::GpuAddress<'_, Self::Api>,
    ) {
        let _ = &root_parameter_index;
        let _ = &buffer_location;
        record(format!(
            "{}(root_parameter_index={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW,
            root_parameter_index
        ));
        if noting() {
            chose(direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW, "", CALLED);
            chose(direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW, "root_parameter_index", number(&root_parameter_index.to_string()));
            addressed(direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW, "buffer_location.resource", buffer_location.resource.identity());
            chose(direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW, "buffer_location.offset", number(&buffer_location.offset.to_string()));
        }
    }
    fn set_compute_root_unordered_access_view(
        &self,
        root_parameter_index: u32,
        buffer_location: direct3d_12::GpuAddress<'_, Self::Api>,
    ) {
        let _ = &root_parameter_index;
        let _ = &buffer_location;
        record(format!(
            "{}(root_parameter_index={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW,
            root_parameter_index
        ));
        if noting() {
            chose(direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW, "", CALLED);
            chose(direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW, "root_parameter_index", number(&root_parameter_index.to_string()));
            addressed(direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW, "buffer_location.resource", buffer_location.resource.identity());
            chose(direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW, "buffer_location.offset", number(&buffer_location.offset.to_string()));
        }
    }
    fn ia_set_index_buffer(
        &self,
        view: Option<
            &direct3d_12::structures::IndexBufferView<direct3d_12::GpuAddress<'_, Self::Api>>,
        >,
    ) {
        let _ = &view;
        record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
                "view",
                if view.is_some() { GIVEN } else { NONE },
            );
            if let Some(given) = &view {
                addressed(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
                    "view.buffer_location.resource",
                    given.buffer_location.resource.identity(),
                );
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
                    "view.buffer_location.offset",
                    number(&given.buffer_location.offset.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
                    "view.size_in_bytes",
                    number(&given.size_in_bytes.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
                    "view.format",
                    number(&given.format.0.to_string()),
                );
            }
        }
    }
    fn ia_set_vertex_buffers(
        &self,
        start_slot: u32,
        views: &[direct3d_12::structures::VertexBufferView<
            direct3d_12::GpuAddress<'_, Self::Api>,
        >],
    ) {
        let _ = &start_slot;
        let _ = &views;
        record(format!(
            "{}(start_slot={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
            start_slot
        ));
        record_objects(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
            &format!(
                "{:?}",
                views
                    .iter()
                    .map(|value| format!(
                        "{:?}",
                        direct3d_12::structures::VertexBufferView {
                            buffer_location: format!(
                                "{} at byte {}",
                                named(
                                    direct3d_12::names::RESOURCE_KIND,
                                    value.buffer_location.resource.identity()
                                ),
                                value.buffer_location.offset
                            ),
                            size_in_bytes: value.size_in_bytes,
                            stride_in_bytes: value.stride_in_bytes
                        }
                    ))
                    .collect::<Vec<_>>()
            ),
        );
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
                "start_slot",
                number(&start_slot.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
                "views.len()",
                length(views.len()),
            );
            if unlike(views.iter().map(|element| {
                format!(
                    "{:?}",
                    direct3d_12::structures::VertexBufferView {
                        buffer_location: format!(
                            "{} at byte {}",
                            named(
                                direct3d_12::names::RESOURCE_KIND,
                                element.buffer_location.resource.identity()
                            ),
                            element.buffer_location.offset
                        ),
                        size_in_bytes: element.size_in_bytes,
                        stride_in_bytes: element.stride_in_bytes
                    }
                )
            })) {
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
                    "views[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in views.iter() {
                addressed(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
                    "views[].buffer_location.resource",
                    element.buffer_location.resource.identity(),
                );
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
                    "views[].buffer_location.offset",
                    number(&element.buffer_location.offset.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
                    "views[].size_in_bytes",
                    number(&element.size_in_bytes.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
                    "views[].stride_in_bytes",
                    number(&element.stride_in_bytes.to_string()),
                );
            }
        }
    }
    fn so_set_targets(
        &self,
        start_slot: u32,
        views: &[direct3d_12::structures::StreamOutputBufferView<
            Option<direct3d_12::GpuAddress<'_, Self::Api>>,
        >],
    ) {
        let _ = &start_slot;
        let _ = &views;
        record(format!(
            "{}(start_slot={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
            start_slot
        ));
        record_objects(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
            &format!(
                "{:?}",
                views
                    .iter()
                    .map(|value| format!(
                        "{:?}",
                        direct3d_12::structures::StreamOutputBufferView {
                            buffer_location: value.buffer_location.as_ref().map(|address| format!(
                                "{} at byte {}",
                                named(
                                    direct3d_12::names::RESOURCE_KIND,
                                    address.resource.identity()
                                ),
                                address.offset
                            )),
                            size_in_bytes: value.size_in_bytes,
                            buffer_filled_size_location: value
                                .buffer_filled_size_location
                                .as_ref()
                                .map(|address| format!(
                                    "{} at byte {}",
                                    named(
                                        direct3d_12::names::RESOURCE_KIND,
                                        address.resource.identity()
                                    ),
                                    address.offset
                                ))
                        }
                    ))
                    .collect::<Vec<_>>()
            ),
        );
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
                "start_slot",
                number(&start_slot.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
                "views.len()",
                length(views.len()),
            );
            if unlike(views.iter().map(|element| {
                format!(
                    "{:?}",
                    direct3d_12::structures::StreamOutputBufferView {
                        buffer_location: element.buffer_location.as_ref().map(|address| format!(
                            "{} at byte {}",
                            named(
                                direct3d_12::names::RESOURCE_KIND,
                                address.resource.identity()
                            ),
                            address.offset
                        )),
                        size_in_bytes: element.size_in_bytes,
                        buffer_filled_size_location: element
                            .buffer_filled_size_location
                            .as_ref()
                            .map(|address| format!(
                                "{} at byte {}",
                                named(
                                    direct3d_12::names::RESOURCE_KIND,
                                    address.resource.identity()
                                ),
                                address.offset
                            ))
                    }
                )
            })) {
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
                    "views[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in views.iter() {
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
                    "views[].buffer_location",
                    if element.buffer_location.is_some() {
                        GIVEN
                    } else {
                        NONE
                    },
                );
                if let Some(given) = &element.buffer_location {
                    addressed(
                        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
                        "views[].buffer_location.resource",
                        given.resource.identity(),
                    );
                    chose(
                        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
                        "views[].buffer_location.offset",
                        number(&given.offset.to_string()),
                    );
                }
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
                    "views[].size_in_bytes",
                    number(&element.size_in_bytes.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
                    "views[].buffer_filled_size_location",
                    if element.buffer_filled_size_location.is_some() {
                        GIVEN
                    } else {
                        NONE
                    },
                );
                if let Some(given) = &element.buffer_filled_size_location {
                    addressed(
                        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
                        "views[].buffer_filled_size_location.resource",
                        given.resource.identity(),
                    );
                    chose(
                        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
                        "views[].buffer_filled_size_location.offset",
                        number(&given.offset.to_string()),
                    );
                }
            }
        }
    }
    fn om_set_render_targets(
        &self,
        render_target_descriptors: &[direct3d_12::Descriptor<'_, Self::Api>],
        depth_stencil_descriptor: Option<direct3d_12::Descriptor<'_, Self::Api>>,
    ) {
        let _ = &render_target_descriptors;
        let _ = &depth_stencil_descriptor;
        record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
        ));
        record_objects(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
            &format!(
                "{:?}",
                render_target_descriptors
                    .iter()
                    .map(|object| format!(
                        "{} at {}",
                        named(
                            direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                            object.heap.identity()
                        ),
                        object.index
                    ))
                    .collect::<Vec<_>>()
            ),
        );
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
                "render_target_descriptors.len()",
                length(render_target_descriptors.len()),
            );
            if unlike(render_target_descriptors.iter().map(|element| {
                format!(
                    "{} at {}",
                    named(
                        direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                        element.heap.identity()
                    ),
                    element.index
                )
            })) {
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
                    "render_target_descriptors[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in render_target_descriptors.iter() {
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
                    "render_target_descriptors[].index",
                    number(&element.index.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
                "depth_stencil_descriptor",
                if depth_stencil_descriptor.is_some() {
                    GIVEN
                } else {
                    NONE
                },
            );
            if let Some(given) = &depth_stencil_descriptor {
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
                    "depth_stencil_descriptor.index",
                    number(&given.index.to_string()),
                );
            }
        }
    }
    fn clear_render_target_view(
        &self,
        render_target_view: direct3d_12::Descriptor<'_, Self::Api>,
        color_rgba: &[f32; direct3d_12::constants::GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW_COLOR_RGBA_LENGTH],
        rects: &[component_object_model::structures::Rect],
    ) {
        let _ = &render_target_view;
        let _ = &color_rgba;
        let _ = &rects;
        record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
                "render_target_view.index",
                number(&render_target_view.index.to_string()),
            );
            if unlike(color_rgba.iter().map(|element| format!("{element:?}"))) {
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
                    "color_rgba[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in color_rgba.iter() {
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
                    "color_rgba[]",
                    number(&element.to_string()),
                );
            }
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
                "rects.len()",
                length(rects.len()),
            );
            if unlike(rects.iter().map(|element| format!("{element:?}"))) {
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
                    "rects[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in rects.iter() {
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
                    "rects[].left",
                    number(&element.left.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
                    "rects[].top",
                    number(&element.top.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
                    "rects[].right",
                    number(&element.right.to_string()),
                );
                chose(
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
                    "rects[].bottom",
                    number(&element.bottom.to_string()),
                );
            }
        }
    }
    fn begin_query(
        &self,
        query_heap: &<Self::Api as direct3d_12::Direct3D12>::QueryHeap,
        type_: direct3d_12::enumerations::QueryType,
        index: u32,
    ) {
        let _ = &query_heap;
        let _ = &type_;
        let _ = &index;
        record(format!(
            "{}(type_={:?}, index={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_BEGIN_QUERY,
            type_,
            index
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_BEGIN_QUERY,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_BEGIN_QUERY,
                "type_",
                number(&type_.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_BEGIN_QUERY,
                "index",
                number(&index.to_string()),
            );
        }
    }
    fn end_query(
        &self,
        query_heap: &<Self::Api as direct3d_12::Direct3D12>::QueryHeap,
        type_: direct3d_12::enumerations::QueryType,
        index: u32,
    ) {
        let _ = &query_heap;
        let _ = &type_;
        let _ = &index;
        record(format!(
            "{}(type_={:?}, index={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_END_QUERY,
            type_,
            index
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_END_QUERY,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_END_QUERY,
                "type_",
                number(&type_.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_END_QUERY,
                "index",
                number(&index.to_string()),
            );
        }
    }
    fn resolve_query_data(
        &self,
        query_heap: &<Self::Api as direct3d_12::Direct3D12>::QueryHeap,
        type_: direct3d_12::enumerations::QueryType,
        start_index: u32,
        num_queries: u32,
        destination_buffer: &<Self::Api as direct3d_12::Direct3D12>::Resource,
        aligned_destination_buffer_offset: u64,
    ) {
        let _ = &query_heap;
        let _ = &type_;
        let _ = &start_index;
        let _ = &num_queries;
        let _ = &destination_buffer;
        let _ = &aligned_destination_buffer_offset;
        record(format!(
            "{}(type_={:?}, start_index={:?}, num_queries={:?}, aligned_destination_buffer_offset={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA,
            type_,
            start_index,
            num_queries,
            aligned_destination_buffer_offset
        ));
        if noting() {
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA,
                "",
                CALLED,
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA,
                "type_",
                number(&type_.0.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA,
                "start_index",
                number(&start_index.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA,
                "num_queries",
                number(&num_queries.to_string()),
            );
            chose(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA,
                "aligned_destination_buffer_offset",
                number(&aligned_destination_buffer_offset.to_string()),
            );
        }
    }
}

impl<A: Hostile> direct3d_12::CommandList for HostileGraphicsCommandList<A> {}

impl<A: Hostile> direct3d_12::DeviceChild for HostileGraphicsCommandList<A> {}

impl<A: Hostile> direct3d_12::Object for HostileGraphicsCommandList<A> {
    type Api = A;
}

impl<A: Hostile> direct3d_12::PipelineState for HostilePipelineState<A> {}

impl<A: Hostile> direct3d_12::Pageable for HostilePipelineState<A> {}

impl<A: Hostile> direct3d_12::DeviceChild for HostilePipelineState<A> {}

impl<A: Hostile> direct3d_12::Object for HostilePipelineState<A> {
    type Api = A;
}

impl<A: Hostile> direct3d_12::QueryHeap for HostileQueryHeap<A> {}

impl<A: Hostile> direct3d_12::Pageable for HostileQueryHeap<A> {}

impl<A: Hostile> direct3d_12::DeviceChild for HostileQueryHeap<A> {}

impl<A: Hostile> direct3d_12::Object for HostileQueryHeap<A> {
    type Api = A;
}

impl<A: Hostile> direct3d_12::Resource for HostileResource<A> {
    fn map(
        &self,
        subresource: u32,
        read_range: Option<&direct3d_12::structures::Range>,
    ) -> Result<
        <Self::Api as direct3d_12::Direct3D12>::Mapped,
        component_object_model::structures::HResult,
    > {
        let _ = &subresource;
        let _ = &read_range;
        record(format!(
            "{}(subresource={:?})",
            direct3d_12::names::ID3D12_RESOURCE_MAP,
            subresource
        ));
        Ok(HostileBytes::new())
    }
    fn unmap(&self, subresource: u32, written_range: Option<&direct3d_12::structures::Range>) {
        let _ = &subresource;
        let _ = &written_range;
        record(format!(
            "{}(subresource={:?})",
            direct3d_12::names::ID3D12_RESOURCE_UNMAP,
            subresource
        ));
    }
    fn get_desc(&self) -> direct3d_12::structures::ResourceDesc {
        record(called(direct3d_12::names::ID3D12_RESOURCE_GET_DESC));
        if noting() {
            chose(direct3d_12::names::ID3D12_RESOURCE_GET_DESC, "", CALLED);
        }
        direct3d_12::structures::ResourceDesc {
            dimension: direct3d_12::enumerations::ResourceDimension(0),
            alignment: 0_u64,
            width: 0_u64,
            height: 0_u32,
            depth_or_array_size: 0_u16,
            mip_levels: 0_u16,
            format: directx_graphics_infrastructure::enumerations::Format(0),
            sample_desc: directx_graphics_infrastructure::structures::SampleDesc {
                count: 0_u32,
                quality: 0_u32,
            },
            layout: direct3d_12::enumerations::TextureLayout(0),
            flags: direct3d_12::enumerations::ResourceFlags(0),
        }
    }
}

impl<A: Hostile> direct3d_12::Pageable for HostileResource<A> {}

impl<A: Hostile> direct3d_12::DeviceChild for HostileResource<A> {}

impl<A: Hostile> direct3d_12::Object for HostileResource<A> {
    type Api = A;
}

impl<A: Hostile> direct3d_12::RootSignature for HostileRootSignature<A> {}

impl<A: Hostile> direct3d_12::DeviceChild for HostileRootSignature<A> {}

impl<A: Hostile> direct3d_12::Object for HostileRootSignature<A> {
    type Api = A;
}

/// The hostile implementation's library: `Direct3D12` and every API it extends.
#[derive(Clone, Copy, Debug, Default)]
pub struct HostileLibrary;

impl direct3d_12::Direct3D12 for HostileLibrary {
    type CommandAllocator = HostileCommandAllocator<Self>;
    type CommandQueue = HostileCommandQueue<Self>;
    type DescriptorHeap = HostileDescriptorHeap<Self>;
    type Device = HostileDevice<Self>;
    type Fence = HostileFence<Self>;
    type GraphicsCommandList = HostileGraphicsCommandList<Self>;
    type PipelineState = HostilePipelineState<Self>;
    type QueryHeap = HostileQueryHeap<Self>;
    type Resource = HostileResource<Self>;
    type RootSignature = HostileRootSignature<Self>;
    type Mapped = HostileBytes;

    fn create_device(
        &self,
        adapter: Option<direct3d_12::UnknownRef<'_, Self>>,
        minimum_feature_level: direct3d_common::enumerations::FeatureLevel,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self>, component_object_model::structures::HResult> {
        let _ = &adapter;
        let _ = &minimum_feature_level;
        let _ = &riid;
        record(format!(
            "{}(minimum_feature_level={:?})",
            direct3d_12::names::D3D12_CREATE_DEVICE,
            minimum_feature_level
        ));
        if noting() {
            chose(direct3d_12::names::D3D12_CREATE_DEVICE, "", CALLED);
            chose(
                direct3d_12::names::D3D12_CREATE_DEVICE,
                "adapter",
                if adapter.is_some() { GIVEN } else { NONE },
            );
            if let Some(given) = &adapter {
                chose(
                    direct3d_12::names::D3D12_CREATE_DEVICE,
                    "adapter",
                    match &given {
                        direct3d_12::UnknownRef::CommandAllocator(_) => {
                            direct3d_12::names::COMMAND_ALLOCATOR_KIND
                        }
                        direct3d_12::UnknownRef::CommandQueue(_) => {
                            direct3d_12::names::COMMAND_QUEUE_KIND
                        }
                        direct3d_12::UnknownRef::DescriptorHeap(_) => {
                            direct3d_12::names::DESCRIPTOR_HEAP_KIND
                        }
                        direct3d_12::UnknownRef::Device(_) => direct3d_12::names::DEVICE_KIND,
                        direct3d_12::UnknownRef::Fence(_) => direct3d_12::names::FENCE_KIND,
                        direct3d_12::UnknownRef::GraphicsCommandList(_) => {
                            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
                        }
                        direct3d_12::UnknownRef::PipelineState(_) => {
                            direct3d_12::names::PIPELINE_STATE_KIND
                        }
                        direct3d_12::UnknownRef::QueryHeap(_) => {
                            direct3d_12::names::QUERY_HEAP_KIND
                        }
                        direct3d_12::UnknownRef::Resource(_) => direct3d_12::names::RESOURCE_KIND,
                        direct3d_12::UnknownRef::RootSignature(_) => {
                            direct3d_12::names::ROOT_SIGNATURE_KIND
                        }
                        direct3d_12::UnknownRef::Unknown(_) => FOREIGN,
                    },
                );
            }
            chose(
                direct3d_12::names::D3D12_CREATE_DEVICE,
                "minimum_feature_level",
                number(&minimum_feature_level.0.to_string()),
            );
            chose(
                direct3d_12::names::D3D12_CREATE_DEVICE,
                "riid.data1",
                number(&riid.data1.to_string()),
            );
            chose(
                direct3d_12::names::D3D12_CREATE_DEVICE,
                "riid.data2",
                number(&riid.data2.to_string()),
            );
            chose(
                direct3d_12::names::D3D12_CREATE_DEVICE,
                "riid.data3",
                number(&riid.data3.to_string()),
            );
            if unlike(riid.data4.iter().map(|element| format!("{element:?}"))) {
                chose(
                    direct3d_12::names::D3D12_CREATE_DEVICE,
                    "riid.data4[]",
                    UNLIKE_THE_FIRST,
                );
            }
            for element in riid.data4.iter() {
                chose(
                    direct3d_12::names::D3D12_CREATE_DEVICE,
                    "riid.data4[]",
                    number(&element.to_string()),
                );
            }
        }
        Ok(
            if [
                direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandAllocator(HostileCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(HostileCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(HostileDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(HostileDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(HostileFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(HostileGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(HostilePipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(HostileQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(HostileResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(HostileRootSignature::new())
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl Hostile for HostileLibrary {}

impl direct3d_common::Direct3DCommon for HostileLibrary {
    type Blob = direct3d_common_hostile::HostileBlob<Self>;
    type DestructionNotifier = direct3d_common_hostile::HostileDestructionNotifier<Self>;
}

impl direct3d_common_hostile::Hostile for HostileLibrary {}

/// Each list that can hold objects, taken by a method of this API the calling glue calls through to the implementation
/// (not refused by its form, not pinned), by its place, with each path an object in it is held at (`ELEMENT`, or a field
/// of the element from it down, a union's member as `field.Member.`): a fuzz shows objects reach the implementation at
/// exactly these (`object_paths_reached`).
pub const OBJECT_PATHS: [(&str, &str); 9] = [
    (
        direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
        "element",
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "anonymous.Transition.resource",
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "anonymous.Aliasing.resource_before",
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "anonymous.Aliasing.resource_after",
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "anonymous.Uav.resource",
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
        "element",
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
        "element",
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
        "element",
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
        "element",
    ),
];

/// Each part of the arguments of a method the calling glue calls through, by its method's place and its path from the
/// argument's name down, with every choice it has: a fuzz shows exactly these reach the implementation
/// (`choices_reached`).
///
/// It leaves out, each for its reason:
/// - which object of one kind an argument names: the driver holds one of each kind;
/// - an object of no kind of these APIs: the driver holds none, and the tests of the serving glue pass one from C;
/// - which heap a descriptor is of: the glue passes one of the type its method takes, and the driver holds one of each type;
/// - which number other than zero a number, an enumeration or a handle is: the glue passes each the same way, or refuses it
///   by a rule with a test of its own;
/// - which text other than the empty one: the glue copies each the same way, up to a length with a test of its own;
/// - what the bytes a caller lends hold: the glue passes a view of them, whose reads and writes have tests of their own;
/// - how many elements more than one a list has, and which of them are unlike the first;
/// - which choices of two parts are made in one call;
/// - an export of another API, which this crate implements too: that API's own crate lists it;
/// - a method no call of which hands the implementation its arguments: component-object-model's conformance crate names each
///   with its reason (`arguments::LEFT_OUT`), and a test compares.
pub const CHOICES: &[(&str, &str, &[&str])] = &[
    (
        direct3d_12::names::ID3D12_COMMAND_ALLOCATOR_RESET,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
        "command_lists.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
        "command_lists[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
        "command_lists[]",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
        "command_lists[]",
        &[direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND],
    ),
    (
        direct3d_12::names::ID3D12_COMMAND_QUEUE_SIGNAL,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_COMMAND_QUEUE_SIGNAL,
        "value",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DESCRIPTOR_HEAP_GET_DESC,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
        "desc.type_",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
        "desc.priority",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
        "desc.flags",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
        "desc.node_mask",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
        "riid.data1",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
        "riid.data2",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
        "riid.data3",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
        "riid.data4[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
        "riid.data4[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
        "type_",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
        "riid.data1",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
        "riid.data2",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
        "riid.data3",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
        "riid.data4[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
        "riid.data4[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.root_signature",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.vs.shader_bytecode.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.vs.shader_bytecode[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.vs.shader_bytecode[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.ps.shader_bytecode.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.ps.shader_bytecode[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.ps.shader_bytecode[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.ds.shader_bytecode.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.ds.shader_bytecode[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.ds.shader_bytecode[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.hs.shader_bytecode.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.hs.shader_bytecode[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.hs.shader_bytecode[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.gs.shader_bytecode.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.gs.shader_bytecode[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.gs.shader_bytecode[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.stream_output.so_declaration.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.stream_output.so_declaration[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.stream_output.so_declaration[].stream",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.stream_output.so_declaration[].semantic_name",
        &[NONE, EMPTY, TEXT],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.stream_output.so_declaration[].semantic_index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.stream_output.so_declaration[].start_component",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.stream_output.so_declaration[].component_count",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.stream_output.so_declaration[].output_slot",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.stream_output.buffer_strides.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.stream_output.buffer_strides[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.stream_output.buffer_strides[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.stream_output.rasterized_stream",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.blend_state.alpha_to_coverage_enable",
        &[FALSE, TRUE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.blend_state.independent_blend_enable",
        &[FALSE, TRUE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.blend_state.render_target[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.blend_state.render_target[].blend_enable",
        &[FALSE, TRUE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.blend_state.render_target[].logic_op_enable",
        &[FALSE, TRUE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.blend_state.render_target[].src_blend",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.blend_state.render_target[].dest_blend",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.blend_state.render_target[].blend_op",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.blend_state.render_target[].src_blend_alpha",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.blend_state.render_target[].dest_blend_alpha",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.blend_state.render_target[].blend_op_alpha",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.blend_state.render_target[].logic_op",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.blend_state.render_target[].render_target_write_mask",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.sample_mask",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.rasterizer_state.fill_mode",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.rasterizer_state.cull_mode",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.rasterizer_state.front_counter_clockwise",
        &[FALSE, TRUE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.rasterizer_state.depth_bias",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.rasterizer_state.depth_bias_clamp",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.rasterizer_state.slope_scaled_depth_bias",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.rasterizer_state.depth_clip_enable",
        &[FALSE, TRUE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.rasterizer_state.multisample_enable",
        &[FALSE, TRUE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.rasterizer_state.antialiased_line_enable",
        &[FALSE, TRUE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.rasterizer_state.forced_sample_count",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.rasterizer_state.conservative_raster",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.depth_stencil_state.depth_enable",
        &[FALSE, TRUE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.depth_stencil_state.depth_write_mask",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.depth_stencil_state.depth_func",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.depth_stencil_state.stencil_enable",
        &[FALSE, TRUE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.depth_stencil_state.stencil_read_mask",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.depth_stencil_state.stencil_write_mask",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.depth_stencil_state.front_face.stencil_fail_op",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.depth_stencil_state.front_face.stencil_depth_fail_op",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.depth_stencil_state.front_face.stencil_pass_op",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.depth_stencil_state.front_face.stencil_func",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.depth_stencil_state.back_face.stencil_fail_op",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.depth_stencil_state.back_face.stencil_depth_fail_op",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.depth_stencil_state.back_face.stencil_pass_op",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.depth_stencil_state.back_face.stencil_func",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.input_layout.input_element_descs.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.input_layout.input_element_descs[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.input_layout.input_element_descs[].semantic_name",
        &[EMPTY, TEXT],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.input_layout.input_element_descs[].semantic_index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.input_layout.input_element_descs[].format",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.input_layout.input_element_descs[].input_slot",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.input_layout.input_element_descs[].aligned_byte_offset",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.input_layout.input_element_descs[].input_slot_class",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.input_layout.input_element_descs[].instance_data_step_rate",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.ib_strip_cut_value",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.primitive_topology_type",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.num_render_targets",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.rtv_formats[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.rtv_formats[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.dsv_format",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.sample_desc.count",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.sample_desc.quality",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.node_mask",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.cached_pso.cached_blob.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.cached_pso.cached_blob[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.cached_pso.cached_blob[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.flags",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "riid.data1",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "riid.data2",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "riid.data3",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "riid.data4[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "riid.data4[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "desc.root_signature",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "desc.cs.shader_bytecode.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "desc.cs.shader_bytecode[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "desc.cs.shader_bytecode[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "desc.node_mask",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "desc.cached_pso.cached_blob.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "desc.cached_pso.cached_blob[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "desc.cached_pso.cached_blob[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "desc.flags",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "riid.data1",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "riid.data2",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "riid.data3",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "riid.data4[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "riid.data4[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
        "node_mask",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
        "type_",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
        "initial_state",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
        "riid.data1",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
        "riid.data2",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
        "riid.data3",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
        "riid.data4[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
        "riid.data4[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
        "descriptor_heap_desc.type_",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
        "descriptor_heap_desc.num_descriptors",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
        "descriptor_heap_desc.flags",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
        "descriptor_heap_desc.node_mask",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
        "riid.data1",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
        "riid.data2",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
        "riid.data3",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
        "riid.data4[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
        "riid.data4[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
        "node_mask",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
        "blob_with_root_signature.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
        "blob_with_root_signature[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
        "blob_with_root_signature[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
        "riid.data1",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
        "riid.data2",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
        "riid.data3",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
        "riid.data4[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
        "riid.data4[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "resource",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.format",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.view_dimension",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.shader4_component_mapping",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.buffer.first_element",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.buffer.num_elements",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.buffer.structure_byte_stride",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.buffer.flags",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_1d.most_detailed_mip",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_1d.mip_levels",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_1d.resource_min_lod_clamp",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_1d_array.most_detailed_mip",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_1d_array.mip_levels",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_1d_array.first_array_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_1d_array.array_size",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_1d_array.resource_min_lod_clamp",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_2d.most_detailed_mip",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_2d.mip_levels",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_2d.plane_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_2d.resource_min_lod_clamp",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_2d_array.most_detailed_mip",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_2d_array.mip_levels",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_2d_array.first_array_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_2d_array.array_size",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_2d_array.plane_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_2d_array.resource_min_lod_clamp",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_2dms.unused_field_nothing_to_define",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_2dms_array.first_array_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_2dms_array.array_size",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_3d.most_detailed_mip",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_3d.mip_levels",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_3d.resource_min_lod_clamp",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_cube.most_detailed_mip",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_cube.mip_levels",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_cube.resource_min_lod_clamp",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_cube_array.most_detailed_mip",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_cube_array.mip_levels",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_cube_array.first_2d_array_face",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_cube_array.num_cubes",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_cube_array.resource_min_lod_clamp",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.raytracing_acceleration_structure.location",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "dest_descriptor.index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "resource",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.format",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.view_dimension",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.buffer.first_element",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.buffer.num_elements",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_1d.mip_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_1d_array.mip_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_1d_array.first_array_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_1d_array.array_size",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_2d.mip_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_2d.plane_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_2d_array.mip_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_2d_array.first_array_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_2d_array.array_size",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_2d_array.plane_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_2dms.unused_field_nothing_to_define",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_2dms_array.first_array_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_2dms_array.array_size",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_3d.mip_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_3d.first_w_slice",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_3d.w_size",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "dest_descriptor.index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "heap_properties.type_",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "heap_properties.cpu_page_property",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "heap_properties.memory_pool_preference",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "heap_properties.creation_node_mask",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "heap_properties.visible_node_mask",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "heap_flags",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "desc.dimension",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "desc.alignment",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "desc.width",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "desc.height",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "desc.depth_or_array_size",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "desc.mip_levels",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "desc.format",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "desc.sample_desc.count",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "desc.sample_desc.quality",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "desc.layout",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "desc.flags",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "initial_resource_state",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "optimized_clear_value",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "optimized_clear_value.format",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "optimized_clear_value.anonymous.color[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "optimized_clear_value.anonymous.color[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "optimized_clear_value.anonymous.depth_stencil.depth",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "optimized_clear_value.anonymous.depth_stencil.stencil",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "riid_resource.data1",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "riid_resource.data2",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "riid_resource.data3",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "riid_resource.data4[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        "riid_resource.data4[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
        "initial_value",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
        "flags",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
        "riid.data1",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
        "riid.data2",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
        "riid.data3",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
        "riid.data4[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
        "riid.data4[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "resource_desc.dimension",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "resource_desc.alignment",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "resource_desc.width",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "resource_desc.height",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "resource_desc.depth_or_array_size",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "resource_desc.mip_levels",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "resource_desc.format",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "resource_desc.sample_desc.count",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "resource_desc.sample_desc.quality",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "resource_desc.layout",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "resource_desc.flags",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "first_subresource",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "num_subresources",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "base_offset",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
        "desc.type_",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
        "desc.count",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
        "desc.node_mask",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
        "riid.data1",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
        "riid.data2",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
        "riid.data3",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
        "riid.data4[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
        "riid.data4[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_FENCE_GET_COMPLETED_VALUE,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_FENCE_SET_EVENT_ON_COMPLETION,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_FENCE_SET_EVENT_ON_COMPLETION,
        "value",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_FENCE_SET_EVENT_ON_COMPLETION,
        "h_event",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLOSE,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESET,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESET,
        "initial_state",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED,
        "vertex_count_per_instance",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED,
        "instance_count",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED,
        "start_vertex_location",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED,
        "start_instance_location",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
        "index_count_per_instance",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
        "instance_count",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
        "start_index_location",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
        "base_vertex_location",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
        "start_instance_location",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DISPATCH,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DISPATCH,
        "thread_group_count_x",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DISPATCH,
        "thread_group_count_y",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DISPATCH,
        "thread_group_count_z",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_BUFFER_REGION,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_BUFFER_REGION,
        "dst_offset",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_BUFFER_REGION,
        "src_offset",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_BUFFER_REGION,
        "num_bytes",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "dst.resource",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "dst.type_",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "dst.anonymous.placed_footprint.offset",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "dst.anonymous.placed_footprint.footprint.format",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "dst.anonymous.placed_footprint.footprint.width",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "dst.anonymous.placed_footprint.footprint.height",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "dst.anonymous.placed_footprint.footprint.depth",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "dst.anonymous.placed_footprint.footprint.row_pitch",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "dst.anonymous.subresource_index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "dst_x",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "dst_y",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "dst_z",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src.resource",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src.type_",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src.anonymous.placed_footprint.offset",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src.anonymous.placed_footprint.footprint.format",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src.anonymous.placed_footprint.footprint.width",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src.anonymous.placed_footprint.footprint.height",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src.anonymous.placed_footprint.footprint.depth",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src.anonymous.placed_footprint.footprint.row_pitch",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src.anonymous.subresource_index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src_box",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src_box.left",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src_box.top",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src_box.front",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src_box.right",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src_box.bottom",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        "src_box.back",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_PRIMITIVE_TOPOLOGY,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_PRIMITIVE_TOPOLOGY,
        "primitive_topology",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_PIPELINE_STATE,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "barriers.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "barriers[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "barriers[].flags",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "barriers[].anonymous",
        &["Transition", "Aliasing", "Uav"],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "barriers[].anonymous.Transition.resource",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "barriers[].anonymous.Transition.subresource",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "barriers[].anonymous.Transition.state_before",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "barriers[].anonymous.Transition.state_after",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "barriers[].anonymous.Aliasing.resource_before",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "barriers[].anonymous.Aliasing.resource_after",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "barriers[].anonymous.Uav.resource",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
        "descriptor_heaps.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
        "descriptor_heaps[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
        "descriptor_heaps[]",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_SIGNATURE,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_SIGNATURE,
        "root_signature",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_SIGNATURE,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_SIGNATURE,
        "root_signature",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_DESCRIPTOR_TABLE,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_DESCRIPTOR_TABLE,
        "root_parameter_index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_DESCRIPTOR_TABLE,
        "base_descriptor.index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW,
        "root_parameter_index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW,
        "buffer_location.resource",
        &[UNLIKE_THE_LAST],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW,
        "buffer_location.offset",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW,
        "root_parameter_index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW,
        "buffer_location.resource",
        &[UNLIKE_THE_LAST],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW,
        "buffer_location.offset",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW,
        "root_parameter_index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW,
        "buffer_location.resource",
        &[UNLIKE_THE_LAST],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW,
        "buffer_location.offset",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
        "view",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
        "view.buffer_location.resource",
        &[UNLIKE_THE_LAST],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
        "view.buffer_location.offset",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
        "view.size_in_bytes",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
        "view.format",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
        "start_slot",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
        "views.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
        "views[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
        "views[].buffer_location.resource",
        &[UNLIKE_THE_LAST],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
        "views[].buffer_location.offset",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
        "views[].size_in_bytes",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
        "views[].stride_in_bytes",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
        "start_slot",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
        "views.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
        "views[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
        "views[].buffer_location",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
        "views[].buffer_location.resource",
        &[UNLIKE_THE_LAST],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
        "views[].buffer_location.offset",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
        "views[].size_in_bytes",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
        "views[].buffer_filled_size_location",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
        "views[].buffer_filled_size_location.resource",
        &[UNLIKE_THE_LAST],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
        "views[].buffer_filled_size_location.offset",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
        "render_target_descriptors.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
        "render_target_descriptors[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
        "render_target_descriptors[].index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
        "depth_stencil_descriptor",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
        "depth_stencil_descriptor.index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
        "render_target_view.index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
        "color_rgba[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
        "color_rgba[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
        "rects.len()",
        &[ZERO, ONE, MORE],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
        "rects[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
        "rects[].left",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
        "rects[].top",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
        "rects[].right",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
        "rects[].bottom",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_BEGIN_QUERY,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_BEGIN_QUERY,
        "type_",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_BEGIN_QUERY,
        "index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_END_QUERY,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_END_QUERY,
        "type_",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_END_QUERY,
        "index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA,
        "",
        &[CALLED],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA,
        "type_",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA,
        "start_index",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA,
        "num_queries",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA,
        "aligned_destination_buffer_offset",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (direct3d_12::names::ID3D12_RESOURCE_GET_DESC, "", &[CALLED]),
    (direct3d_12::names::D3D12_CREATE_DEVICE, "", &[CALLED]),
    (
        direct3d_12::names::D3D12_CREATE_DEVICE,
        "adapter",
        &[GIVEN, NONE],
    ),
    (
        direct3d_12::names::D3D12_CREATE_DEVICE,
        "adapter",
        &[
            direct3d_12::names::COMMAND_ALLOCATOR_KIND,
            direct3d_12::names::COMMAND_QUEUE_KIND,
            direct3d_12::names::DESCRIPTOR_HEAP_KIND,
            direct3d_12::names::DEVICE_KIND,
            direct3d_12::names::FENCE_KIND,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
            direct3d_12::names::PIPELINE_STATE_KIND,
            direct3d_12::names::QUERY_HEAP_KIND,
            direct3d_12::names::RESOURCE_KIND,
            direct3d_12::names::ROOT_SIGNATURE_KIND,
        ],
    ),
    (
        direct3d_12::names::D3D12_CREATE_DEVICE,
        "minimum_feature_level",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::D3D12_CREATE_DEVICE,
        "riid.data1",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::D3D12_CREATE_DEVICE,
        "riid.data2",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::D3D12_CREATE_DEVICE,
        "riid.data3",
        &[ZERO, ANOTHER_NUMBER],
    ),
    (
        direct3d_12::names::D3D12_CREATE_DEVICE,
        "riid.data4[]",
        &[UNLIKE_THE_FIRST],
    ),
    (
        direct3d_12::names::D3D12_CREATE_DEVICE,
        "riid.data4[]",
        &[ZERO, ANOTHER_NUMBER],
    ),
];

/// Each choice of an argument no call through both glues hands the implementation (src/api.rs `NEVER_CROSSES`, a pin's
/// refusal): a fuzz shows it never reaches the implementation.
pub const NEVER_CROSSING: &[Choice] = &[];

/// The methods a row answers for the system, and the argument it answers with (src/api.rs).
pub const ANSWERED: &[(&str, &str)] = &[("ID3D11Multithread::SetMultithreadProtected", "true")];

/// What one drive did: methods called (a panic counted too), skipped for want of an object, and calls that panicked
/// back into the driver (the caller's own bytes' panics, or a method of the calling glue that is not glued).
#[derive(Clone, Copy, Debug, Default)]
pub struct Driven {
    pub called: usize,
    pub skipped: usize,
    pub panicked: usize,
}

impl Driven {
    fn attempt(&mut self, call: impl FnOnce() -> bool) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(call)) {
            Ok(true) => self.called += 1,
            Ok(false) => self.skipped += 1,
            Err(_) => {
                self.called += 1;
                self.panicked += 1;
            }
        }
    }
}

/// Runs a maker, which may panic (a lie): its object, if any.
fn made<T>(make: impl FnOnce() -> Option<T>) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(make))
        .ok()
        .flatten()
}

/// The fuzzer's numbers: splitmix64 of a seed.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed)
    }

    pub fn step(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number below `bound` (0 for 0).
    pub fn below(&mut self, bound: usize) -> usize {
        let bound = u64::try_from(bound).unwrap_or(u64::MAX).max(1);
        usize::try_from(self.step() % bound).unwrap_or(0)
    }

    pub fn coin(&mut self) -> bool {
        self.step() & 1 == 1
    }

    /// A value of a type, mostly small, sometimes an edge.
    pub fn value<T: FromRng>(&mut self) -> T {
        T::from_rng(self)
    }

    /// `count` bytes of random 32-bit values, each mostly small, sometimes an edge.
    pub fn words(&mut self, count: usize) -> Vec<u8> {
        (0..count.div_ceil(size_of::<u32>()))
            .flat_map(|_| self.value::<u32>().to_le_bytes())
            .take(count)
            .collect()
    }

    /// A number with an edge one time in four: 0, the most, or one past a small power of two.
    fn edged(&mut self) -> u64 {
        match self.below(8) {
            0 => 0,
            1 => u64::MAX,
            2 => 1 << self.below(40),
            3 => (1 << self.below(16)) + 1,
            _ => self.step() % 64,
        }
    }
}

/// A type the fuzzer can make a value of.
pub trait FromRng {
    fn from_rng(rng: &mut Rng) -> Self;
}

macro_rules! from_rng {
    ($($type:ty),*) => {$(
        impl FromRng for $type {
            fn from_rng(rng: &mut Rng) -> $type {
                let wide = rng.edged();
                <$type>::try_from(wide).unwrap_or_else(|_| <$type>::try_from(wide % 251).unwrap_or_default())
            }
        }
    )*};
}

from_rng!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);

impl FromRng for bool {
    fn from_rng(rng: &mut Rng) -> bool {
        rng.coin()
    }
}

impl FromRng for f32 {
    fn from_rng(rng: &mut Rng) -> f32 {
        [0.0, 1.0, -1.0, f32::NAN, f32::INFINITY, 1.0e30][rng.below(6)]
    }
}

/// A fuzzed call's slices hold fewer elements than this, all of one call the same number.
const SLICE_LENGTHS: usize = 4;

/// The caller's bytes for a fuzzed call: a length that changes on every call, most often small.
pub fn random_bytes(rng: &mut Rng) -> LyingBytes {
    let lengths: Vec<u64> = (0..1 + rng.below(3))
        .map(|_| [0, 1, 4, 8, 16, 64, 256, 4096, 1 << 20, u64::MAX][rng.below(10)])
        .collect();
    LyingBytes::lengths(&lengths)
}

/// What a fuzzing run did.
#[derive(Clone, Copy, Debug, Default)]
pub struct Fuzzed {
    pub driven: Driven,
    pub remade: usize,
}

/// The calling glue's API value over this hostile implementation, served by the serving glue.
pub type Api = direct3d_12_direct::SystemDirect3D12;

/// One object of each kind the driver made, by kind.
pub struct Objects {
    pub api: Api,
    /// `Blob`.
    pub k0: Option<direct3d_common_direct::SystemBlob<Api>>,
    /// `DestructionNotifier`.
    pub k1: Option<direct3d_common_direct::SystemDestructionNotifier<Api>>,
    /// `CommandAllocator`.
    pub k51: Option<direct3d_12_direct::SystemCommandAllocator<Api>>,
    /// `CommandQueue`.
    pub k52: Option<direct3d_12_direct::SystemCommandQueue<Api>>,
    /// `DescriptorHeap`.
    pub k53: Option<direct3d_12_direct::SystemDescriptorHeap<Api>>,
    /// `Device`.
    pub k54: Option<direct3d_12_direct::SystemDevice<Api>>,
    /// `Fence`.
    pub k55: Option<direct3d_12_direct::SystemFence<Api>>,
    /// `GraphicsCommandList`.
    pub k56: Option<direct3d_12_direct::SystemGraphicsCommandList<Api>>,
    /// `PipelineState`.
    pub k57: Option<direct3d_12_direct::SystemPipelineState<Api>>,
    /// `QueryHeap`.
    pub k58: Option<direct3d_12_direct::SystemQueryHeap<Api>>,
    /// `Resource`.
    pub k59: Option<direct3d_12_direct::SystemResource<Api>>,
    /// `RootSignature`.
    pub k60: Option<direct3d_12_direct::SystemRootSignature<Api>>,
    /// A descriptor heap of type 0, for the descriptors of that type the methods take.
    pub d0: Option<direct3d_12_direct::SystemDescriptorHeap<Api>>,
    /// A descriptor heap of type 0 (shader visible: a GPU descriptor's), for the descriptors of that type the methods take.
    pub g0: Option<direct3d_12_direct::SystemDescriptorHeap<Api>>,
    /// A descriptor heap of type 2, for the descriptors of that type the methods take.
    pub d2: Option<direct3d_12_direct::SystemDescriptorHeap<Api>>,
    /// A descriptor heap of type 3, for the descriptors of that type the methods take.
    pub d3: Option<direct3d_12_direct::SystemDescriptorHeap<Api>>,
    /// A buffer (src/api.rs `SUITE_BUFFER`), whose GPU addresses the methods taking them are passed.
    pub b0: Option<direct3d_12_direct::SystemResource<Api>>,
    /// A buffer (src/api.rs `SUITE_BUFFER`), whose GPU addresses the methods taking them are passed.
    pub b1: Option<direct3d_12_direct::SystemResource<Api>>,
}

impl Objects {
    /// No object yet, and the API served by the serving glue over the hostile implementation.
    pub fn new() -> Objects {
        Objects {
            api: direct3d_12_direct::served(HostileLibrary),
            k0: None,
            k1: None,
            k51: None,
            k52: None,
            k53: None,
            k54: None,
            k55: None,
            k56: None,
            k57: None,
            k58: None,
            k59: None,
            k60: None,
            d0: None,
            g0: None,
            d2: None,
            d3: None,
            b0: None,
            b1: None,
        }
    }

    /// How many kinds have an object.
    pub fn kinds_held(&self) -> usize {
        [
            self.k0.is_some(),
            self.k1.is_some(),
            self.k51.is_some(),
            self.k52.is_some(),
            self.k53.is_some(),
            self.k54.is_some(),
            self.k55.is_some(),
            self.k56.is_some(),
            self.k57.is_some(),
            self.k58.is_some(),
            self.k59.is_some(),
            self.k60.is_some(),
        ]
        .iter()
        .filter(|held| **held)
        .count()
    }
}

impl Default for Objects {
    fn default() -> Objects {
        Objects::new()
    }
}

impl Objects {
    /// The `CommandAllocator` held, if any.
    pub fn command_allocator(&self) -> Option<&direct3d_12_direct::SystemCommandAllocator<Api>> {
        self.k51.as_ref()
    }

    /// Holds a `CommandAllocator`, in place of any held.
    pub fn put_command_allocator(
        &mut self,
        value: direct3d_12_direct::SystemCommandAllocator<Api>,
    ) {
        self.k51 = Some(value);
    }

    /// The `CommandQueue` held, if any.
    pub fn command_queue(&self) -> Option<&direct3d_12_direct::SystemCommandQueue<Api>> {
        self.k52.as_ref()
    }

    /// Holds a `CommandQueue`, in place of any held.
    pub fn put_command_queue(&mut self, value: direct3d_12_direct::SystemCommandQueue<Api>) {
        self.k52 = Some(value);
    }

    /// The `DescriptorHeap` held, if any.
    pub fn descriptor_heap(&self) -> Option<&direct3d_12_direct::SystemDescriptorHeap<Api>> {
        self.k53.as_ref()
    }

    /// Holds a `DescriptorHeap`, in place of any held.
    pub fn put_descriptor_heap(&mut self, value: direct3d_12_direct::SystemDescriptorHeap<Api>) {
        self.k53 = Some(value);
    }

    /// The `Device` held, if any.
    pub fn device(&self) -> Option<&direct3d_12_direct::SystemDevice<Api>> {
        self.k54.as_ref()
    }

    /// Holds a `Device`, in place of any held.
    pub fn put_device(&mut self, value: direct3d_12_direct::SystemDevice<Api>) {
        self.k54 = Some(value);
    }

    /// The `Fence` held, if any.
    pub fn fence(&self) -> Option<&direct3d_12_direct::SystemFence<Api>> {
        self.k55.as_ref()
    }

    /// Holds a `Fence`, in place of any held.
    pub fn put_fence(&mut self, value: direct3d_12_direct::SystemFence<Api>) {
        self.k55 = Some(value);
    }

    /// The `GraphicsCommandList` held, if any.
    pub fn graphics_command_list(
        &self,
    ) -> Option<&direct3d_12_direct::SystemGraphicsCommandList<Api>> {
        self.k56.as_ref()
    }

    /// Holds a `GraphicsCommandList`, in place of any held.
    pub fn put_graphics_command_list(
        &mut self,
        value: direct3d_12_direct::SystemGraphicsCommandList<Api>,
    ) {
        self.k56 = Some(value);
    }

    /// The `PipelineState` held, if any.
    pub fn pipeline_state(&self) -> Option<&direct3d_12_direct::SystemPipelineState<Api>> {
        self.k57.as_ref()
    }

    /// Holds a `PipelineState`, in place of any held.
    pub fn put_pipeline_state(&mut self, value: direct3d_12_direct::SystemPipelineState<Api>) {
        self.k57 = Some(value);
    }

    /// The `QueryHeap` held, if any.
    pub fn query_heap(&self) -> Option<&direct3d_12_direct::SystemQueryHeap<Api>> {
        self.k58.as_ref()
    }

    /// Holds a `QueryHeap`, in place of any held.
    pub fn put_query_heap(&mut self, value: direct3d_12_direct::SystemQueryHeap<Api>) {
        self.k58 = Some(value);
    }

    /// The `Resource` held, if any.
    pub fn resource(&self) -> Option<&direct3d_12_direct::SystemResource<Api>> {
        self.k59.as_ref()
    }

    /// Holds a `Resource`, in place of any held.
    pub fn put_resource(&mut self, value: direct3d_12_direct::SystemResource<Api>) {
        self.k59 = Some(value);
    }

    /// The `RootSignature` held, if any.
    pub fn root_signature(&self) -> Option<&direct3d_12_direct::SystemRootSignature<Api>> {
        self.k60.as_ref()
    }

    /// Holds a `RootSignature`, in place of any held.
    pub fn put_root_signature(&mut self, value: direct3d_12_direct::SystemRootSignature<Api>) {
        self.k60 = Some(value);
    }
}

/// Makes an object of every kind it can, by every method that hands one out, in rounds until none is new; returns how
/// many kinds hold one.
pub fn make_all(o: &mut Objects) -> usize {
    for _ in 0..6 {
        let before = o.kinds_held();
        // ID3D12Device::CreateCommandQueue for CommandAllocator
        if o.k51.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer
                && o.k51.is_none()
            {
                o.k51 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandQueue for CommandQueue
        if o.k52.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer
                && o.k52.is_none()
            {
                o.k52 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandQueue for DescriptorHeap
        if o.k53.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer
                && o.k53.is_none()
            {
                o.k53 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandQueue for Device
        if o.k54.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_DEVICE);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Device(p0)) = answer
                && o.k54.is_none()
            {
                o.k54 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandQueue for Fence
        if o.k55.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_FENCE);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer
                && o.k55.is_none()
            {
                o.k55 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandQueue for GraphicsCommandList
        if o.k56.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer
                && o.k56.is_none()
            {
                o.k56 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandQueue for PipelineState
        if o.k57.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer
                && o.k57.is_none()
            {
                o.k57 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandQueue for QueryHeap
        if o.k58.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_QUERY_HEAP);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer
                && o.k58.is_none()
            {
                o.k58 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandQueue for Resource
        if o.k59.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_RESOURCE);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer
                && o.k59.is_none()
            {
                o.k59 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandQueue for RootSignature
        if o.k60.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer
                && o.k60.is_none()
            {
                o.k60 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandAllocator for CommandAllocator
        if o.k51.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_allocator(
                        this,
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer
                && o.k51.is_none()
            {
                o.k51 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandAllocator for CommandQueue
        if o.k52.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_allocator(
                        this,
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer
                && o.k52.is_none()
            {
                o.k52 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandAllocator for DescriptorHeap
        if o.k53.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_allocator(
                        this,
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer
                && o.k53.is_none()
            {
                o.k53 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandAllocator for Device
        if o.k54.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_allocator(
                        this,
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        &direct3d_12::constants::IID_ID3D12_DEVICE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Device(p0)) = answer
                && o.k54.is_none()
            {
                o.k54 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandAllocator for Fence
        if o.k55.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_allocator(
                        this,
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        &direct3d_12::constants::IID_ID3D12_FENCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer
                && o.k55.is_none()
            {
                o.k55 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandAllocator for GraphicsCommandList
        if o.k56.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_allocator(
                        this,
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer
                && o.k56.is_none()
            {
                o.k56 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandAllocator for PipelineState
        if o.k57.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_allocator(
                        this,
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer
                && o.k57.is_none()
            {
                o.k57 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandAllocator for QueryHeap
        if o.k58.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_allocator(
                        this,
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer
                && o.k58.is_none()
            {
                o.k58 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandAllocator for Resource
        if o.k59.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_allocator(
                        this,
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        &direct3d_12::constants::IID_ID3D12_RESOURCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer
                && o.k59.is_none()
            {
                o.k59 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandAllocator for RootSignature
        if o.k60.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_allocator(
                        this,
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer
                && o.k60.is_none()
            {
                o.k60 = Some(p0);
            }
        }
        // ID3D12Device::CreateGraphicsPipelineState for CommandAllocator
        if o.k51.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_graphics_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer
                && o.k51.is_none()
            {
                o.k51 = Some(p0);
            }
        }
        // ID3D12Device::CreateGraphicsPipelineState for CommandQueue
        if o.k52.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_graphics_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer
                && o.k52.is_none()
            {
                o.k52 = Some(p0);
            }
        }
        // ID3D12Device::CreateGraphicsPipelineState for DescriptorHeap
        if o.k53.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_graphics_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer
                && o.k53.is_none()
            {
                o.k53 = Some(p0);
            }
        }
        // ID3D12Device::CreateGraphicsPipelineState for Device
        if o.k54.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_graphics_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_DEVICE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Device(p0)) = answer
                && o.k54.is_none()
            {
                o.k54 = Some(p0);
            }
        }
        // ID3D12Device::CreateGraphicsPipelineState for Fence
        if o.k55.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_graphics_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_FENCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer
                && o.k55.is_none()
            {
                o.k55 = Some(p0);
            }
        }
        // ID3D12Device::CreateGraphicsPipelineState for GraphicsCommandList
        if o.k56.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_graphics_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer
                && o.k56.is_none()
            {
                o.k56 = Some(p0);
            }
        }
        // ID3D12Device::CreateGraphicsPipelineState for PipelineState
        if o.k57.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_graphics_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer
                && o.k57.is_none()
            {
                o.k57 = Some(p0);
            }
        }
        // ID3D12Device::CreateGraphicsPipelineState for QueryHeap
        if o.k58.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_graphics_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer
                && o.k58.is_none()
            {
                o.k58 = Some(p0);
            }
        }
        // ID3D12Device::CreateGraphicsPipelineState for Resource
        if o.k59.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_graphics_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_RESOURCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer
                && o.k59.is_none()
            {
                o.k59 = Some(p0);
            }
        }
        // ID3D12Device::CreateGraphicsPipelineState for RootSignature
        if o.k60.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_graphics_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer
                && o.k60.is_none()
            {
                o.k60 = Some(p0);
            }
        }
        // ID3D12Device::CreateComputePipelineState for CommandAllocator
        if o.k51.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_compute_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: None,
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer
                && o.k51.is_none()
            {
                o.k51 = Some(p0);
            }
        }
        // ID3D12Device::CreateComputePipelineState for CommandQueue
        if o.k52.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_compute_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: None,
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer
                && o.k52.is_none()
            {
                o.k52 = Some(p0);
            }
        }
        // ID3D12Device::CreateComputePipelineState for DescriptorHeap
        if o.k53.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_compute_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: None,
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer
                && o.k53.is_none()
            {
                o.k53 = Some(p0);
            }
        }
        // ID3D12Device::CreateComputePipelineState for Device
        if o.k54.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_compute_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: None,
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_DEVICE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Device(p0)) = answer
                && o.k54.is_none()
            {
                o.k54 = Some(p0);
            }
        }
        // ID3D12Device::CreateComputePipelineState for Fence
        if o.k55.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_compute_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: None,
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_FENCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer
                && o.k55.is_none()
            {
                o.k55 = Some(p0);
            }
        }
        // ID3D12Device::CreateComputePipelineState for GraphicsCommandList
        if o.k56.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_compute_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: None,
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer
                && o.k56.is_none()
            {
                o.k56 = Some(p0);
            }
        }
        // ID3D12Device::CreateComputePipelineState for PipelineState
        if o.k57.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_compute_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: None,
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer
                && o.k57.is_none()
            {
                o.k57 = Some(p0);
            }
        }
        // ID3D12Device::CreateComputePipelineState for QueryHeap
        if o.k58.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_compute_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: None,
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer
                && o.k58.is_none()
            {
                o.k58 = Some(p0);
            }
        }
        // ID3D12Device::CreateComputePipelineState for Resource
        if o.k59.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_compute_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: None,
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_RESOURCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer
                && o.k59.is_none()
            {
                o.k59 = Some(p0);
            }
        }
        // ID3D12Device::CreateComputePipelineState for RootSignature
        if o.k60.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_compute_pipeline_state(
                        this,
                        &{
                            let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: None,
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            };
                            desc.root_signature = o.k60.as_ref();
                            desc
                        },
                        &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer
                && o.k60.is_none()
            {
                o.k60 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandList for CommandAllocator
        if o.k51.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let Some(v1) = o.k51.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_list(
                        this,
                        drawn.draw::<u32>(),
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        v1,
                        o.k57.as_ref(),
                        &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer
                && o.k51.is_none()
            {
                o.k51 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandList for CommandQueue
        if o.k52.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let Some(v1) = o.k51.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_list(
                        this,
                        drawn.draw::<u32>(),
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        v1,
                        o.k57.as_ref(),
                        &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer
                && o.k52.is_none()
            {
                o.k52 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandList for DescriptorHeap
        if o.k53.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let Some(v1) = o.k51.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_list(
                        this,
                        drawn.draw::<u32>(),
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        v1,
                        o.k57.as_ref(),
                        &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer
                && o.k53.is_none()
            {
                o.k53 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandList for Device
        if o.k54.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let Some(v1) = o.k51.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_list(
                        this,
                        drawn.draw::<u32>(),
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        v1,
                        o.k57.as_ref(),
                        &direct3d_12::constants::IID_ID3D12_DEVICE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Device(p0)) = answer
                && o.k54.is_none()
            {
                o.k54 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandList for Fence
        if o.k55.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let Some(v1) = o.k51.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_list(
                        this,
                        drawn.draw::<u32>(),
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        v1,
                        o.k57.as_ref(),
                        &direct3d_12::constants::IID_ID3D12_FENCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer
                && o.k55.is_none()
            {
                o.k55 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandList for GraphicsCommandList
        if o.k56.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let Some(v1) = o.k51.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_list(
                        this,
                        drawn.draw::<u32>(),
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        v1,
                        o.k57.as_ref(),
                        &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer
                && o.k56.is_none()
            {
                o.k56 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandList for PipelineState
        if o.k57.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let Some(v1) = o.k51.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_list(
                        this,
                        drawn.draw::<u32>(),
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        v1,
                        o.k57.as_ref(),
                        &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer
                && o.k57.is_none()
            {
                o.k57 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandList for QueryHeap
        if o.k58.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let Some(v1) = o.k51.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_list(
                        this,
                        drawn.draw::<u32>(),
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        v1,
                        o.k57.as_ref(),
                        &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer
                && o.k58.is_none()
            {
                o.k58 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandList for Resource
        if o.k59.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let Some(v1) = o.k51.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_list(
                        this,
                        drawn.draw::<u32>(),
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        v1,
                        o.k57.as_ref(),
                        &direct3d_12::constants::IID_ID3D12_RESOURCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer
                && o.k59.is_none()
            {
                o.k59 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommandList for RootSignature
        if o.k60.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let Some(v1) = o.k51.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_command_list(
                        this,
                        drawn.draw::<u32>(),
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        v1,
                        o.k57.as_ref(),
                        &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer
                && o.k60.is_none()
            {
                o.k60 = Some(p0);
            }
        }
        // ID3D12Device::CreateDescriptorHeap for CommandAllocator
        if o.k51.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_descriptor_heap(
                        this,
                        &direct3d_12::structures::DescriptorHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                            num_descriptors: drawn.draw::<u32>(),
                            flags:
                                direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer
                && o.k51.is_none()
            {
                o.k51 = Some(p0);
            }
        }
        // ID3D12Device::CreateDescriptorHeap for CommandQueue
        if o.k52.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_descriptor_heap(
                        this,
                        &direct3d_12::structures::DescriptorHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                            num_descriptors: drawn.draw::<u32>(),
                            flags:
                                direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer
                && o.k52.is_none()
            {
                o.k52 = Some(p0);
            }
        }
        // ID3D12Device::CreateDescriptorHeap for DescriptorHeap
        if o.k53.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_descriptor_heap(
                        this,
                        &direct3d_12::structures::DescriptorHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                            num_descriptors: drawn.draw::<u32>(),
                            flags:
                                direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer
                && o.k53.is_none()
            {
                o.k53 = Some(p0);
            }
        }
        // ID3D12Device::CreateDescriptorHeap for Device
        if o.k54.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_descriptor_heap(
                        this,
                        &direct3d_12::structures::DescriptorHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                            num_descriptors: drawn.draw::<u32>(),
                            flags:
                                direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_DEVICE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Device(p0)) = answer
                && o.k54.is_none()
            {
                o.k54 = Some(p0);
            }
        }
        // ID3D12Device::CreateDescriptorHeap for Fence
        if o.k55.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_descriptor_heap(
                        this,
                        &direct3d_12::structures::DescriptorHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                            num_descriptors: drawn.draw::<u32>(),
                            flags:
                                direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_FENCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer
                && o.k55.is_none()
            {
                o.k55 = Some(p0);
            }
        }
        // ID3D12Device::CreateDescriptorHeap for GraphicsCommandList
        if o.k56.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_descriptor_heap(
                        this,
                        &direct3d_12::structures::DescriptorHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                            num_descriptors: drawn.draw::<u32>(),
                            flags:
                                direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer
                && o.k56.is_none()
            {
                o.k56 = Some(p0);
            }
        }
        // ID3D12Device::CreateDescriptorHeap for PipelineState
        if o.k57.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_descriptor_heap(
                        this,
                        &direct3d_12::structures::DescriptorHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                            num_descriptors: drawn.draw::<u32>(),
                            flags:
                                direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer
                && o.k57.is_none()
            {
                o.k57 = Some(p0);
            }
        }
        // ID3D12Device::CreateDescriptorHeap for QueryHeap
        if o.k58.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_descriptor_heap(
                        this,
                        &direct3d_12::structures::DescriptorHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                            num_descriptors: drawn.draw::<u32>(),
                            flags:
                                direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer
                && o.k58.is_none()
            {
                o.k58 = Some(p0);
            }
        }
        // ID3D12Device::CreateDescriptorHeap for Resource
        if o.k59.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_descriptor_heap(
                        this,
                        &direct3d_12::structures::DescriptorHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                            num_descriptors: drawn.draw::<u32>(),
                            flags:
                                direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_RESOURCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer
                && o.k59.is_none()
            {
                o.k59 = Some(p0);
            }
        }
        // ID3D12Device::CreateDescriptorHeap for RootSignature
        if o.k60.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_descriptor_heap(
                        this,
                        &direct3d_12::structures::DescriptorHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                            num_descriptors: drawn.draw::<u32>(),
                            flags:
                                direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer
                && o.k60.is_none()
            {
                o.k60 = Some(p0);
            }
        }
        // ID3D12Device::CreateRootSignature for CommandAllocator
        if o.k51.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_root_signature(
                        this,
                        drawn.draw::<u32>(),
                        &[drawn.draw::<u8>()],
                        &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer
                && o.k51.is_none()
            {
                o.k51 = Some(p0);
            }
        }
        // ID3D12Device::CreateRootSignature for CommandQueue
        if o.k52.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_root_signature(
                        this,
                        drawn.draw::<u32>(),
                        &[drawn.draw::<u8>()],
                        &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer
                && o.k52.is_none()
            {
                o.k52 = Some(p0);
            }
        }
        // ID3D12Device::CreateRootSignature for DescriptorHeap
        if o.k53.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_root_signature(
                        this,
                        drawn.draw::<u32>(),
                        &[drawn.draw::<u8>()],
                        &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer
                && o.k53.is_none()
            {
                o.k53 = Some(p0);
            }
        }
        // ID3D12Device::CreateRootSignature for Device
        if o.k54.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_root_signature(
                        this,
                        drawn.draw::<u32>(),
                        &[drawn.draw::<u8>()],
                        &direct3d_12::constants::IID_ID3D12_DEVICE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Device(p0)) = answer
                && o.k54.is_none()
            {
                o.k54 = Some(p0);
            }
        }
        // ID3D12Device::CreateRootSignature for Fence
        if o.k55.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_root_signature(
                        this,
                        drawn.draw::<u32>(),
                        &[drawn.draw::<u8>()],
                        &direct3d_12::constants::IID_ID3D12_FENCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer
                && o.k55.is_none()
            {
                o.k55 = Some(p0);
            }
        }
        // ID3D12Device::CreateRootSignature for GraphicsCommandList
        if o.k56.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_root_signature(
                        this,
                        drawn.draw::<u32>(),
                        &[drawn.draw::<u8>()],
                        &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer
                && o.k56.is_none()
            {
                o.k56 = Some(p0);
            }
        }
        // ID3D12Device::CreateRootSignature for PipelineState
        if o.k57.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_root_signature(
                        this,
                        drawn.draw::<u32>(),
                        &[drawn.draw::<u8>()],
                        &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer
                && o.k57.is_none()
            {
                o.k57 = Some(p0);
            }
        }
        // ID3D12Device::CreateRootSignature for QueryHeap
        if o.k58.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_root_signature(
                        this,
                        drawn.draw::<u32>(),
                        &[drawn.draw::<u8>()],
                        &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer
                && o.k58.is_none()
            {
                o.k58 = Some(p0);
            }
        }
        // ID3D12Device::CreateRootSignature for Resource
        if o.k59.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_root_signature(
                        this,
                        drawn.draw::<u32>(),
                        &[drawn.draw::<u8>()],
                        &direct3d_12::constants::IID_ID3D12_RESOURCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer
                && o.k59.is_none()
            {
                o.k59 = Some(p0);
            }
        }
        // ID3D12Device::CreateRootSignature for RootSignature
        if o.k60.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_root_signature(
                        this,
                        drawn.draw::<u32>(),
                        &[drawn.draw::<u8>()],
                        &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer
                && o.k60.is_none()
            {
                o.k60 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommittedResource for CommandAllocator
        if o.k51.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer
                && o.k51.is_none()
            {
                o.k51 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommittedResource for CommandQueue
        if o.k52.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer
                && o.k52.is_none()
            {
                o.k52 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommittedResource for DescriptorHeap
        if o.k53.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer
                && o.k53.is_none()
            {
                o.k53 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommittedResource for Device
        if o.k54.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_DEVICE);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Device(p0)) = answer
                && o.k54.is_none()
            {
                o.k54 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommittedResource for Fence
        if o.k55.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_FENCE);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer
                && o.k55.is_none()
            {
                o.k55 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommittedResource for GraphicsCommandList
        if o.k56.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer
                && o.k56.is_none()
            {
                o.k56 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommittedResource for PipelineState
        if o.k57.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer
                && o.k57.is_none()
            {
                o.k57 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommittedResource for QueryHeap
        if o.k58.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_QUERY_HEAP);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer
                && o.k58.is_none()
            {
                o.k58 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommittedResource for Resource
        if o.k59.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_RESOURCE);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer
                && o.k59.is_none()
            {
                o.k59 = Some(p0);
            }
        }
        // ID3D12Device::CreateCommittedResource for RootSignature
        if o.k60.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE);
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer
                && o.k60.is_none()
            {
                o.k60 = Some(p0);
            }
        }
        // ID3D12Device::CreateFence for CommandAllocator
        if o.k51.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_fence(
                        this,
                        drawn.draw::<u64>(),
                        direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                        &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer
                && o.k51.is_none()
            {
                o.k51 = Some(p0);
            }
        }
        // ID3D12Device::CreateFence for CommandQueue
        if o.k52.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_fence(
                        this,
                        drawn.draw::<u64>(),
                        direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                        &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer
                && o.k52.is_none()
            {
                o.k52 = Some(p0);
            }
        }
        // ID3D12Device::CreateFence for DescriptorHeap
        if o.k53.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_fence(
                        this,
                        drawn.draw::<u64>(),
                        direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                        &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer
                && o.k53.is_none()
            {
                o.k53 = Some(p0);
            }
        }
        // ID3D12Device::CreateFence for Device
        if o.k54.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_fence(
                        this,
                        drawn.draw::<u64>(),
                        direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                        &direct3d_12::constants::IID_ID3D12_DEVICE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Device(p0)) = answer
                && o.k54.is_none()
            {
                o.k54 = Some(p0);
            }
        }
        // ID3D12Device::CreateFence for Fence
        if o.k55.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_fence(
                        this,
                        drawn.draw::<u64>(),
                        direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                        &direct3d_12::constants::IID_ID3D12_FENCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer
                && o.k55.is_none()
            {
                o.k55 = Some(p0);
            }
        }
        // ID3D12Device::CreateFence for GraphicsCommandList
        if o.k56.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_fence(
                        this,
                        drawn.draw::<u64>(),
                        direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                        &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer
                && o.k56.is_none()
            {
                o.k56 = Some(p0);
            }
        }
        // ID3D12Device::CreateFence for PipelineState
        if o.k57.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_fence(
                        this,
                        drawn.draw::<u64>(),
                        direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                        &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer
                && o.k57.is_none()
            {
                o.k57 = Some(p0);
            }
        }
        // ID3D12Device::CreateFence for QueryHeap
        if o.k58.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_fence(
                        this,
                        drawn.draw::<u64>(),
                        direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                        &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer
                && o.k58.is_none()
            {
                o.k58 = Some(p0);
            }
        }
        // ID3D12Device::CreateFence for Resource
        if o.k59.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_fence(
                        this,
                        drawn.draw::<u64>(),
                        direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                        &direct3d_12::constants::IID_ID3D12_RESOURCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer
                && o.k59.is_none()
            {
                o.k59 = Some(p0);
            }
        }
        // ID3D12Device::CreateFence for RootSignature
        if o.k60.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_fence(
                        this,
                        drawn.draw::<u64>(),
                        direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                        &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer
                && o.k60.is_none()
            {
                o.k60 = Some(p0);
            }
        }
        // ID3D12Device::CreateQueryHeap for CommandAllocator
        if o.k51.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_query_heap(
                        this,
                        &direct3d_12::structures::QueryHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                            count: drawn.draw::<u32>(),
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer
                && o.k51.is_none()
            {
                o.k51 = Some(p0);
            }
        }
        // ID3D12Device::CreateQueryHeap for CommandQueue
        if o.k52.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_query_heap(
                        this,
                        &direct3d_12::structures::QueryHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                            count: drawn.draw::<u32>(),
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer
                && o.k52.is_none()
            {
                o.k52 = Some(p0);
            }
        }
        // ID3D12Device::CreateQueryHeap for DescriptorHeap
        if o.k53.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_query_heap(
                        this,
                        &direct3d_12::structures::QueryHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                            count: drawn.draw::<u32>(),
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer
                && o.k53.is_none()
            {
                o.k53 = Some(p0);
            }
        }
        // ID3D12Device::CreateQueryHeap for Device
        if o.k54.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_query_heap(
                        this,
                        &direct3d_12::structures::QueryHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                            count: drawn.draw::<u32>(),
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_DEVICE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Device(p0)) = answer
                && o.k54.is_none()
            {
                o.k54 = Some(p0);
            }
        }
        // ID3D12Device::CreateQueryHeap for Fence
        if o.k55.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_query_heap(
                        this,
                        &direct3d_12::structures::QueryHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                            count: drawn.draw::<u32>(),
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_FENCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer
                && o.k55.is_none()
            {
                o.k55 = Some(p0);
            }
        }
        // ID3D12Device::CreateQueryHeap for GraphicsCommandList
        if o.k56.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_query_heap(
                        this,
                        &direct3d_12::structures::QueryHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                            count: drawn.draw::<u32>(),
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer
                && o.k56.is_none()
            {
                o.k56 = Some(p0);
            }
        }
        // ID3D12Device::CreateQueryHeap for PipelineState
        if o.k57.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_query_heap(
                        this,
                        &direct3d_12::structures::QueryHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                            count: drawn.draw::<u32>(),
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer
                && o.k57.is_none()
            {
                o.k57 = Some(p0);
            }
        }
        // ID3D12Device::CreateQueryHeap for QueryHeap
        if o.k58.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_query_heap(
                        this,
                        &direct3d_12::structures::QueryHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                            count: drawn.draw::<u32>(),
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer
                && o.k58.is_none()
            {
                o.k58 = Some(p0);
            }
        }
        // ID3D12Device::CreateQueryHeap for Resource
        if o.k59.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_query_heap(
                        this,
                        &direct3d_12::structures::QueryHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                            count: drawn.draw::<u32>(),
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_RESOURCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer
                && o.k59.is_none()
            {
                o.k59 = Some(p0);
            }
        }
        // ID3D12Device::CreateQueryHeap for RootSignature
        if o.k60.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let mut drawn = KnownValues::new();
                    let Some(this) = o.k54.as_ref() else {
                        return Default::default();
                    };
                    let answer = direct3d_12::Device::create_query_heap(
                        this,
                        &direct3d_12::structures::QueryHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                            count: drawn.draw::<u32>(),
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer
                && o.k60.is_none()
            {
                o.k60 = Some(p0);
            }
        }
        // D3D12CreateDevice for CommandAllocator
        if o.k51.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let v1 = if let Some(x) = o.k51.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandAllocator(x))
                    } else if let Some(x) = o.k52.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandQueue(x))
                    } else if let Some(x) = o.k53.as_ref() {
                        Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                    } else if let Some(x) = o.k54.as_ref() {
                        Some(direct3d_12::UnknownRef::Device(x))
                    } else if let Some(x) = o.k55.as_ref() {
                        Some(direct3d_12::UnknownRef::Fence(x))
                    } else if let Some(x) = o.k56.as_ref() {
                        Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                    } else if let Some(x) = o.k57.as_ref() {
                        Some(direct3d_12::UnknownRef::PipelineState(x))
                    } else if let Some(x) = o.k58.as_ref() {
                        Some(direct3d_12::UnknownRef::QueryHeap(x))
                    } else if let Some(x) = o.k59.as_ref() {
                        Some(direct3d_12::UnknownRef::Resource(x))
                    } else if let Some(x) = o.k60.as_ref() {
                        Some(direct3d_12::UnknownRef::RootSignature(x))
                    } else {
                        None
                    };
                    let answer = direct3d_12::Direct3D12::create_device(
                        &o.api,
                        v1,
                        direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                        &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer
                && o.k51.is_none()
            {
                o.k51 = Some(p0);
            }
        }
        // D3D12CreateDevice for CommandQueue
        if o.k52.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let v1 = if let Some(x) = o.k51.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandAllocator(x))
                    } else if let Some(x) = o.k52.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandQueue(x))
                    } else if let Some(x) = o.k53.as_ref() {
                        Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                    } else if let Some(x) = o.k54.as_ref() {
                        Some(direct3d_12::UnknownRef::Device(x))
                    } else if let Some(x) = o.k55.as_ref() {
                        Some(direct3d_12::UnknownRef::Fence(x))
                    } else if let Some(x) = o.k56.as_ref() {
                        Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                    } else if let Some(x) = o.k57.as_ref() {
                        Some(direct3d_12::UnknownRef::PipelineState(x))
                    } else if let Some(x) = o.k58.as_ref() {
                        Some(direct3d_12::UnknownRef::QueryHeap(x))
                    } else if let Some(x) = o.k59.as_ref() {
                        Some(direct3d_12::UnknownRef::Resource(x))
                    } else if let Some(x) = o.k60.as_ref() {
                        Some(direct3d_12::UnknownRef::RootSignature(x))
                    } else {
                        None
                    };
                    let answer = direct3d_12::Direct3D12::create_device(
                        &o.api,
                        v1,
                        direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                        &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer
                && o.k52.is_none()
            {
                o.k52 = Some(p0);
            }
        }
        // D3D12CreateDevice for DescriptorHeap
        if o.k53.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let v1 = if let Some(x) = o.k51.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandAllocator(x))
                    } else if let Some(x) = o.k52.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandQueue(x))
                    } else if let Some(x) = o.k53.as_ref() {
                        Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                    } else if let Some(x) = o.k54.as_ref() {
                        Some(direct3d_12::UnknownRef::Device(x))
                    } else if let Some(x) = o.k55.as_ref() {
                        Some(direct3d_12::UnknownRef::Fence(x))
                    } else if let Some(x) = o.k56.as_ref() {
                        Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                    } else if let Some(x) = o.k57.as_ref() {
                        Some(direct3d_12::UnknownRef::PipelineState(x))
                    } else if let Some(x) = o.k58.as_ref() {
                        Some(direct3d_12::UnknownRef::QueryHeap(x))
                    } else if let Some(x) = o.k59.as_ref() {
                        Some(direct3d_12::UnknownRef::Resource(x))
                    } else if let Some(x) = o.k60.as_ref() {
                        Some(direct3d_12::UnknownRef::RootSignature(x))
                    } else {
                        None
                    };
                    let answer = direct3d_12::Direct3D12::create_device(
                        &o.api,
                        v1,
                        direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                        &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer
                && o.k53.is_none()
            {
                o.k53 = Some(p0);
            }
        }
        // D3D12CreateDevice for Device
        if o.k54.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let v1 = if let Some(x) = o.k51.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandAllocator(x))
                    } else if let Some(x) = o.k52.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandQueue(x))
                    } else if let Some(x) = o.k53.as_ref() {
                        Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                    } else if let Some(x) = o.k54.as_ref() {
                        Some(direct3d_12::UnknownRef::Device(x))
                    } else if let Some(x) = o.k55.as_ref() {
                        Some(direct3d_12::UnknownRef::Fence(x))
                    } else if let Some(x) = o.k56.as_ref() {
                        Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                    } else if let Some(x) = o.k57.as_ref() {
                        Some(direct3d_12::UnknownRef::PipelineState(x))
                    } else if let Some(x) = o.k58.as_ref() {
                        Some(direct3d_12::UnknownRef::QueryHeap(x))
                    } else if let Some(x) = o.k59.as_ref() {
                        Some(direct3d_12::UnknownRef::Resource(x))
                    } else if let Some(x) = o.k60.as_ref() {
                        Some(direct3d_12::UnknownRef::RootSignature(x))
                    } else {
                        None
                    };
                    let answer = direct3d_12::Direct3D12::create_device(
                        &o.api,
                        v1,
                        direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                        &direct3d_12::constants::IID_ID3D12_DEVICE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Device(p0)) = answer
                && o.k54.is_none()
            {
                o.k54 = Some(p0);
            }
        }
        // D3D12CreateDevice for Fence
        if o.k55.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let v1 = if let Some(x) = o.k51.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandAllocator(x))
                    } else if let Some(x) = o.k52.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandQueue(x))
                    } else if let Some(x) = o.k53.as_ref() {
                        Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                    } else if let Some(x) = o.k54.as_ref() {
                        Some(direct3d_12::UnknownRef::Device(x))
                    } else if let Some(x) = o.k55.as_ref() {
                        Some(direct3d_12::UnknownRef::Fence(x))
                    } else if let Some(x) = o.k56.as_ref() {
                        Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                    } else if let Some(x) = o.k57.as_ref() {
                        Some(direct3d_12::UnknownRef::PipelineState(x))
                    } else if let Some(x) = o.k58.as_ref() {
                        Some(direct3d_12::UnknownRef::QueryHeap(x))
                    } else if let Some(x) = o.k59.as_ref() {
                        Some(direct3d_12::UnknownRef::Resource(x))
                    } else if let Some(x) = o.k60.as_ref() {
                        Some(direct3d_12::UnknownRef::RootSignature(x))
                    } else {
                        None
                    };
                    let answer = direct3d_12::Direct3D12::create_device(
                        &o.api,
                        v1,
                        direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                        &direct3d_12::constants::IID_ID3D12_FENCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer
                && o.k55.is_none()
            {
                o.k55 = Some(p0);
            }
        }
        // D3D12CreateDevice for GraphicsCommandList
        if o.k56.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let v1 = if let Some(x) = o.k51.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandAllocator(x))
                    } else if let Some(x) = o.k52.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandQueue(x))
                    } else if let Some(x) = o.k53.as_ref() {
                        Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                    } else if let Some(x) = o.k54.as_ref() {
                        Some(direct3d_12::UnknownRef::Device(x))
                    } else if let Some(x) = o.k55.as_ref() {
                        Some(direct3d_12::UnknownRef::Fence(x))
                    } else if let Some(x) = o.k56.as_ref() {
                        Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                    } else if let Some(x) = o.k57.as_ref() {
                        Some(direct3d_12::UnknownRef::PipelineState(x))
                    } else if let Some(x) = o.k58.as_ref() {
                        Some(direct3d_12::UnknownRef::QueryHeap(x))
                    } else if let Some(x) = o.k59.as_ref() {
                        Some(direct3d_12::UnknownRef::Resource(x))
                    } else if let Some(x) = o.k60.as_ref() {
                        Some(direct3d_12::UnknownRef::RootSignature(x))
                    } else {
                        None
                    };
                    let answer = direct3d_12::Direct3D12::create_device(
                        &o.api,
                        v1,
                        direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                        &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer
                && o.k56.is_none()
            {
                o.k56 = Some(p0);
            }
        }
        // D3D12CreateDevice for PipelineState
        if o.k57.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let v1 = if let Some(x) = o.k51.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandAllocator(x))
                    } else if let Some(x) = o.k52.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandQueue(x))
                    } else if let Some(x) = o.k53.as_ref() {
                        Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                    } else if let Some(x) = o.k54.as_ref() {
                        Some(direct3d_12::UnknownRef::Device(x))
                    } else if let Some(x) = o.k55.as_ref() {
                        Some(direct3d_12::UnknownRef::Fence(x))
                    } else if let Some(x) = o.k56.as_ref() {
                        Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                    } else if let Some(x) = o.k57.as_ref() {
                        Some(direct3d_12::UnknownRef::PipelineState(x))
                    } else if let Some(x) = o.k58.as_ref() {
                        Some(direct3d_12::UnknownRef::QueryHeap(x))
                    } else if let Some(x) = o.k59.as_ref() {
                        Some(direct3d_12::UnknownRef::Resource(x))
                    } else if let Some(x) = o.k60.as_ref() {
                        Some(direct3d_12::UnknownRef::RootSignature(x))
                    } else {
                        None
                    };
                    let answer = direct3d_12::Direct3D12::create_device(
                        &o.api,
                        v1,
                        direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                        &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer
                && o.k57.is_none()
            {
                o.k57 = Some(p0);
            }
        }
        // D3D12CreateDevice for QueryHeap
        if o.k58.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let v1 = if let Some(x) = o.k51.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandAllocator(x))
                    } else if let Some(x) = o.k52.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandQueue(x))
                    } else if let Some(x) = o.k53.as_ref() {
                        Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                    } else if let Some(x) = o.k54.as_ref() {
                        Some(direct3d_12::UnknownRef::Device(x))
                    } else if let Some(x) = o.k55.as_ref() {
                        Some(direct3d_12::UnknownRef::Fence(x))
                    } else if let Some(x) = o.k56.as_ref() {
                        Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                    } else if let Some(x) = o.k57.as_ref() {
                        Some(direct3d_12::UnknownRef::PipelineState(x))
                    } else if let Some(x) = o.k58.as_ref() {
                        Some(direct3d_12::UnknownRef::QueryHeap(x))
                    } else if let Some(x) = o.k59.as_ref() {
                        Some(direct3d_12::UnknownRef::Resource(x))
                    } else if let Some(x) = o.k60.as_ref() {
                        Some(direct3d_12::UnknownRef::RootSignature(x))
                    } else {
                        None
                    };
                    let answer = direct3d_12::Direct3D12::create_device(
                        &o.api,
                        v1,
                        direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                        &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer
                && o.k58.is_none()
            {
                o.k58 = Some(p0);
            }
        }
        // D3D12CreateDevice for Resource
        if o.k59.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let v1 = if let Some(x) = o.k51.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandAllocator(x))
                    } else if let Some(x) = o.k52.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandQueue(x))
                    } else if let Some(x) = o.k53.as_ref() {
                        Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                    } else if let Some(x) = o.k54.as_ref() {
                        Some(direct3d_12::UnknownRef::Device(x))
                    } else if let Some(x) = o.k55.as_ref() {
                        Some(direct3d_12::UnknownRef::Fence(x))
                    } else if let Some(x) = o.k56.as_ref() {
                        Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                    } else if let Some(x) = o.k57.as_ref() {
                        Some(direct3d_12::UnknownRef::PipelineState(x))
                    } else if let Some(x) = o.k58.as_ref() {
                        Some(direct3d_12::UnknownRef::QueryHeap(x))
                    } else if let Some(x) = o.k59.as_ref() {
                        Some(direct3d_12::UnknownRef::Resource(x))
                    } else if let Some(x) = o.k60.as_ref() {
                        Some(direct3d_12::UnknownRef::RootSignature(x))
                    } else {
                        None
                    };
                    let answer = direct3d_12::Direct3D12::create_device(
                        &o.api,
                        v1,
                        direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                        &direct3d_12::constants::IID_ID3D12_RESOURCE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer
                && o.k59.is_none()
            {
                o.k59 = Some(p0);
            }
        }
        // D3D12CreateDevice for RootSignature
        if o.k60.is_none() {
            let answer = {
                let o = &*o;
                made(|| {
                    let v1 = if let Some(x) = o.k51.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandAllocator(x))
                    } else if let Some(x) = o.k52.as_ref() {
                        Some(direct3d_12::UnknownRef::CommandQueue(x))
                    } else if let Some(x) = o.k53.as_ref() {
                        Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                    } else if let Some(x) = o.k54.as_ref() {
                        Some(direct3d_12::UnknownRef::Device(x))
                    } else if let Some(x) = o.k55.as_ref() {
                        Some(direct3d_12::UnknownRef::Fence(x))
                    } else if let Some(x) = o.k56.as_ref() {
                        Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                    } else if let Some(x) = o.k57.as_ref() {
                        Some(direct3d_12::UnknownRef::PipelineState(x))
                    } else if let Some(x) = o.k58.as_ref() {
                        Some(direct3d_12::UnknownRef::QueryHeap(x))
                    } else if let Some(x) = o.k59.as_ref() {
                        Some(direct3d_12::UnknownRef::Resource(x))
                    } else if let Some(x) = o.k60.as_ref() {
                        Some(direct3d_12::UnknownRef::RootSignature(x))
                    } else {
                        None
                    };
                    let answer = direct3d_12::Direct3D12::create_device(
                        &o.api,
                        v1,
                        direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                        &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                    );
                    answer.ok()
                })
            };
            if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer
                && o.k60.is_none()
            {
                o.k60 = Some(p0);
            }
        }
        if o.kinds_held() == before {
            break;
        }
    }
    // A CommandAllocator made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                            root_signature: None,
                            cs: direct3d_12::structures::ShaderBytecode {
                                shader_bytecode: vec![drawn.draw::<u8>()],
                            },
                            node_mask: drawn.draw::<u32>(),
                            cached_pso: direct3d_12::structures::CachedPipelineState {
                                cached_blob: vec![drawn.draw::<u8>()],
                            },
                            flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                        };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // A CommandQueue made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                            root_signature: None,
                            cs: direct3d_12::structures::ShaderBytecode {
                                shader_bytecode: vec![drawn.draw::<u8>()],
                            },
                            node_mask: drawn.draw::<u32>(),
                            cached_pso: direct3d_12::structures::CachedPipelineState {
                                cached_blob: vec![drawn.draw::<u8>()],
                            },
                            flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                        };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // A Fence made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                            root_signature: None,
                            cs: direct3d_12::structures::ShaderBytecode {
                                shader_bytecode: vec![drawn.draw::<u8>()],
                            },
                            node_mask: drawn.draw::<u32>(),
                            cached_pso: direct3d_12::structures::CachedPipelineState {
                                cached_blob: vec![drawn.draw::<u8>()],
                            },
                            flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                        };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_FENCE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // A GraphicsCommandList made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                            root_signature: None,
                            cs: direct3d_12::structures::ShaderBytecode {
                                shader_bytecode: vec![drawn.draw::<u8>()],
                            },
                            node_mask: drawn.draw::<u32>(),
                            cached_pso: direct3d_12::structures::CachedPipelineState {
                                cached_blob: vec![drawn.draw::<u8>()],
                            },
                            flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                        };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // A PipelineState made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                            root_signature: None,
                            cs: direct3d_12::structures::ShaderBytecode {
                                shader_bytecode: vec![drawn.draw::<u8>()],
                            },
                            node_mask: drawn.draw::<u32>(),
                            cached_pso: direct3d_12::structures::CachedPipelineState {
                                cached_blob: vec![drawn.draw::<u8>()],
                            },
                            flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                        };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // A QueryHeap made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                            root_signature: None,
                            cs: direct3d_12::structures::ShaderBytecode {
                                shader_bytecode: vec![drawn.draw::<u8>()],
                            },
                            node_mask: drawn.draw::<u32>(),
                            cached_pso: direct3d_12::structures::CachedPipelineState {
                                cached_blob: vec![drawn.draw::<u8>()],
                            },
                            flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                        };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_QUERY_HEAP);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // A Resource made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                            root_signature: None,
                            cs: direct3d_12::structures::ShaderBytecode {
                                shader_bytecode: vec![drawn.draw::<u8>()],
                            },
                            node_mask: drawn.draw::<u32>(),
                            cached_pso: direct3d_12::structures::CachedPipelineState {
                                cached_blob: vec![drawn.draw::<u8>()],
                            },
                            flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                        };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_RESOURCE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // A RootSignature made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &{
                        let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                            root_signature: None,
                            cs: direct3d_12::structures::ShaderBytecode {
                                shader_bytecode: vec![drawn.draw::<u8>()],
                            },
                            node_mask: drawn.draw::<u32>(),
                            cached_pso: direct3d_12::structures::CachedPipelineState {
                                cached_blob: vec![drawn.draw::<u8>()],
                            },
                            flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                        };
                        desc.root_signature = o.k60.as_ref();
                        desc
                    },
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // The descriptor line's heaps (src/api.rs): one of each type its methods take.
    if o.d0.is_none()
        && let Some(device) = o.k54.as_ref()
    {
        let made = made(|| {
            direct3d_12::Device::create_descriptor_heap(
                device,
                &direct3d_12::structures::DescriptorHeapDesc {
                    type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                    num_descriptors: 2_u32,
                    flags: direct3d_12::enumerations::DescriptorHeapFlags(0),
                    node_mask: 1_u32,
                },
                &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
            )
            .ok()
        });
        o.d0 = match made {
            Some(direct3d_12::UnknownObject::DescriptorHeap(heap)) => Some(heap),
            _ => None,
        };
    }
    if o.g0.is_none()
        && let Some(device) = o.k54.as_ref()
    {
        let made = made(|| {
            direct3d_12::Device::create_descriptor_heap(
                device,
                &direct3d_12::structures::DescriptorHeapDesc {
                    type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                    num_descriptors: 2_u32,
                    flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                    node_mask: 1_u32,
                },
                &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
            )
            .ok()
        });
        o.g0 = match made {
            Some(direct3d_12::UnknownObject::DescriptorHeap(heap)) => Some(heap),
            _ => None,
        };
    }
    if o.d2.is_none()
        && let Some(device) = o.k54.as_ref()
    {
        let made = made(|| {
            direct3d_12::Device::create_descriptor_heap(
                device,
                &direct3d_12::structures::DescriptorHeapDesc {
                    type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
                    num_descriptors: 2_u32,
                    flags: direct3d_12::enumerations::DescriptorHeapFlags(0),
                    node_mask: 1_u32,
                },
                &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
            )
            .ok()
        });
        o.d2 = match made {
            Some(direct3d_12::UnknownObject::DescriptorHeap(heap)) => Some(heap),
            _ => None,
        };
    }
    if o.d3.is_none()
        && let Some(device) = o.k54.as_ref()
    {
        let made = made(|| {
            direct3d_12::Device::create_descriptor_heap(
                device,
                &direct3d_12::structures::DescriptorHeapDesc {
                    type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_DSV,
                    num_descriptors: 2_u32,
                    flags: direct3d_12::enumerations::DescriptorHeapFlags(0),
                    node_mask: 1_u32,
                },
                &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
            )
            .ok()
        });
        o.d3 = match made {
            Some(direct3d_12::UnknownObject::DescriptorHeap(heap)) => Some(heap),
            _ => None,
        };
    }
    // The GPU address line's buffer (src/api.rs `SUITE_BUFFER`).
    if o.b0.is_none()
        && let Some(device) = o.k54.as_ref()
    {
        let made = made(|| {
            direct3d_12::Device::create_committed_resource(
                device,
                &direct3d_12::structures::HeapProperties {
                    type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_UPLOAD,
                    cpu_page_property: direct3d_12::enumerations::CpuPageProperty(0),
                    memory_pool_preference: direct3d_12::enumerations::MemoryPool(0),
                    creation_node_mask: 1_u32,
                    visible_node_mask: 1_u32,
                },
                direct3d_12::enumerations::HeapFlags(0),
                &direct3d_12::structures::ResourceDesc {
                    dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER,
                    alignment: 0_u64,
                    width: 256_u64,
                    height: 1_u32,
                    depth_or_array_size: 1_u16,
                    mip_levels: 1_u16,
                    format: directx_graphics_infrastructure::enumerations::Format(0),
                    sample_desc: directx_graphics_infrastructure::structures::SampleDesc {
                        count: 1_u32,
                        quality: 0_u32,
                    },
                    layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                    flags: direct3d_12::enumerations::ResourceFlags(0),
                },
                direct3d_12::enumerations::D3D12_RESOURCE_STATE_GENERIC_READ,
                None,
                &direct3d_12::constants::IID_ID3D12_RESOURCE,
            )
            .ok()
        });
        o.b0 = match made {
            Some(direct3d_12::UnknownObject::Resource(buffer)) => Some(buffer),
            _ => None,
        };
    }
    // The GPU address line's buffer (src/api.rs `SUITE_BUFFER`).
    if o.b1.is_none()
        && let Some(device) = o.k54.as_ref()
    {
        let made = made(|| {
            direct3d_12::Device::create_committed_resource(
                device,
                &direct3d_12::structures::HeapProperties {
                    type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_UPLOAD,
                    cpu_page_property: direct3d_12::enumerations::CpuPageProperty(0),
                    memory_pool_preference: direct3d_12::enumerations::MemoryPool(0),
                    creation_node_mask: 1_u32,
                    visible_node_mask: 1_u32,
                },
                direct3d_12::enumerations::HeapFlags(0),
                &direct3d_12::structures::ResourceDesc {
                    dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER,
                    alignment: 0_u64,
                    width: 256_u64,
                    height: 1_u32,
                    depth_or_array_size: 1_u16,
                    mip_levels: 1_u16,
                    format: directx_graphics_infrastructure::enumerations::Format(0),
                    sample_desc: directx_graphics_infrastructure::structures::SampleDesc {
                        count: 1_u32,
                        quality: 0_u32,
                    },
                    layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                    flags: direct3d_12::enumerations::ResourceFlags(0),
                },
                direct3d_12::enumerations::D3D12_RESOURCE_STATE_GENERIC_READ,
                None,
                &direct3d_12::constants::IID_ID3D12_RESOURCE,
            )
            .ok()
        });
        o.b1 = match made {
            Some(direct3d_12::UnknownObject::Resource(buffer)) => Some(buffer),
            _ => None,
        };
    }
    o.kinds_held()
}

/// Calls every method the calling glue carries on every object held, and the library's exports, each with arguments of
/// defaults and `bytes()` for every caller's bytes; returns what was called.
pub fn drive(o: &Objects, bytes: &dyn Fn() -> LyingBytes) -> Driven {
    drive_where(o, bytes, &|_| true)
}

/// `drive`, of the methods of the interfaces (or the exports) `wanted` names only.
pub fn drive_where(
    o: &Objects,
    bytes: &dyn Fn() -> LyingBytes,
    wanted: &dyn Fn(&str) -> bool,
) -> Driven {
    let mut driven = Driven::default();
    // ID3DBlob::GetBufferSize on Blob
    if wanted(ID_3D_BLOB) {
        driven.attempt(|| {
            let Some(this) = o.k0.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_common::Blob::get_buffer_size(this);
            true
        });
    }
    // ID3DDestructionNotifier::UnregisterDestructionCallback on DestructionNotifier
    if wanted(ID_3D_DESTRUCTION_NOTIFIER) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k1.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_common::DestructionNotifier::unregister_destruction_callback(
                this,
                drawn.draw::<u32>(),
            );
            true
        });
    }
    // ID3D12CommandAllocator::Reset on CommandAllocator
    if wanted(ID_3D12_COMMAND_ALLOCATOR) {
        driven.attempt(|| {
            let Some(this) = o.k51.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::CommandAllocator::reset(this);
            true
        });
    }
    // ID3D12CommandQueue::ExecuteCommandLists on CommandQueue
    if wanted(ID_3D12_COMMAND_QUEUE) {
        driven.attempt(|| {
            let Some(this) = o.k52.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::CommandQueue::execute_command_lists(
                this,
                &[if let Some(x) = o.k56.as_ref() {
                    Some(direct3d_12::CommandListRef::GraphicsCommandList(x))
                } else {
                    None
                }],
            );
            true
        });
    }
    // ID3D12CommandQueue::Signal on CommandQueue
    if wanted(ID_3D12_COMMAND_QUEUE) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k52.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k55.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::CommandQueue::signal(this, v1, drawn.draw::<u64>());
            true
        });
    }
    // ID3D12DescriptorHeap::GetDesc on DescriptorHeap
    if wanted(ID_3D12_DESCRIPTOR_HEAP) {
        driven.attempt(|| {
            let Some(this) = o.k53.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::DescriptorHeap::get_desc(this);
            true
        });
    }
    // ID3D12Device::CreateCommandQueue on Device
    if wanted(ID_3D12_DEVICE) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::Device::create_command_queue(
                this,
                &direct3d_12::structures::CommandQueueDesc {
                    type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    priority: drawn.draw::<i32>(),
                    flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                    node_mask: drawn.draw::<u32>(),
                },
                &component_object_model::structures::Guid {
                    data1: drawn.draw::<u32>(),
                    data2: drawn.draw::<u16>(),
                    data3: drawn.draw::<u16>(),
                    data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                },
            );
            true
        });
    }
    // ID3D12Device::CreateCommandAllocator on Device
    if wanted(ID_3D12_DEVICE) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::Device::create_command_allocator(
                this,
                direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                &component_object_model::structures::Guid {
                    data1: drawn.draw::<u32>(),
                    data2: drawn.draw::<u16>(),
                    data3: drawn.draw::<u16>(),
                    data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                },
            );
            true
        });
    }
    // ID3D12Device::CreateGraphicsPipelineState on Device
    if wanted(ID_3D12_DEVICE) {
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let _ = direct3d_12::Device::create_graphics_pipeline_state(this, &{ let mut desc = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: None, vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }; desc.root_signature = o.k60.as_ref(); desc }, &component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) });
        true
        });
    }
    // ID3D12Device::CreateComputePipelineState on Device
    if wanted(ID_3D12_DEVICE) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::Device::create_compute_pipeline_state(
                this,
                &{
                    let mut desc = direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: None,
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    };
                    desc.root_signature = o.k60.as_ref();
                    desc
                },
                &component_object_model::structures::Guid {
                    data1: drawn.draw::<u32>(),
                    data2: drawn.draw::<u16>(),
                    data3: drawn.draw::<u16>(),
                    data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                },
            );
            true
        });
    }
    // ID3D12Device::CreateCommandList on Device
    if wanted(ID_3D12_DEVICE) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k51.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::Device::create_command_list(
                this,
                drawn.draw::<u32>(),
                direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                v1,
                o.k57.as_ref(),
                &component_object_model::structures::Guid {
                    data1: drawn.draw::<u32>(),
                    data2: drawn.draw::<u16>(),
                    data3: drawn.draw::<u16>(),
                    data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                },
            );
            true
        });
    }
    // ID3D12Device::CreateDescriptorHeap on Device
    if wanted(ID_3D12_DEVICE) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::Device::create_descriptor_heap(
                this,
                &direct3d_12::structures::DescriptorHeapDesc {
                    type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                    num_descriptors: drawn.draw::<u32>(),
                    flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                    node_mask: drawn.draw::<u32>(),
                },
                &component_object_model::structures::Guid {
                    data1: drawn.draw::<u32>(),
                    data2: drawn.draw::<u16>(),
                    data3: drawn.draw::<u16>(),
                    data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                },
            );
            true
        });
    }
    // ID3D12Device::CreateRootSignature on Device
    if wanted(ID_3D12_DEVICE) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::Device::create_root_signature(
                this,
                drawn.draw::<u32>(),
                &[drawn.draw::<u8>()],
                &component_object_model::structures::Guid {
                    data1: drawn.draw::<u32>(),
                    data2: drawn.draw::<u16>(),
                    data3: drawn.draw::<u16>(),
                    data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                },
            );
            true
        });
    }
    // ID3D12Device::CreateShaderResourceView on Device
    if wanted(ID_3D12_DEVICE) {
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let Some(v1) = o.d0.as_ref() else { return Default::default(); };
        let _ = direct3d_12::Device::create_shader_resource_view(this, o.k59.as_ref(), Some(&direct3d_12::structures::ShaderResourceViewDesc { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, view_dimension: direct3d_12::enumerations::D3D12_SRV_DIMENSION_BUFFER, shader4_component_mapping: drawn.draw::<u32>(), anonymous: direct3d_12::structures::ShaderResourceViewDescAnonymous { buffer: direct3d_12::structures::BufferSrv { first_element: 0x565554535251504f_u64, num_elements: 0x5a595857_u32, structure_byte_stride: 0x5e5d5c5b_u32, flags: direct3d_12::enumerations::BufferSrvFlags(0x6261605f_i32) }, texture_1d: direct3d_12::structures::Tex1DSrv { most_detailed_mip: 0x5251504f_u32, mip_levels: 0x56555453_u32, resource_min_lod_clamp: f32::from_bits(0x5a595857) }, texture_1d_array: direct3d_12::structures::Tex1DArraySrv { most_detailed_mip: 0x5251504f_u32, mip_levels: 0x56555453_u32, first_array_slice: 0x5a595857_u32, array_size: 0x5e5d5c5b_u32, resource_min_lod_clamp: f32::from_bits(0x6261605f) }, texture_2d: direct3d_12::structures::Tex2DSrv { most_detailed_mip: 0x5251504f_u32, mip_levels: 0x56555453_u32, plane_slice: 0x5a595857_u32, resource_min_lod_clamp: f32::from_bits(0x5e5d5c5b) }, texture_2d_array: direct3d_12::structures::Tex2DArraySrv { most_detailed_mip: 0x5251504f_u32, mip_levels: 0x56555453_u32, first_array_slice: 0x5a595857_u32, array_size: 0x5e5d5c5b_u32, plane_slice: 0x6261605f_u32, resource_min_lod_clamp: f32::from_bits(0x0) }, texture_2dms: direct3d_12::structures::Tex2DmsSrv { unused_field_nothing_to_define: 0x5251504f_u32 }, texture_2dms_array: direct3d_12::structures::Tex2DmsArraySrv { first_array_slice: 0x5251504f_u32, array_size: 0x56555453_u32 }, texture_3d: direct3d_12::structures::Tex3DSrv { most_detailed_mip: 0x5251504f_u32, mip_levels: 0x56555453_u32, resource_min_lod_clamp: f32::from_bits(0x5a595857) }, texture_cube: direct3d_12::structures::TexcubeSrv { most_detailed_mip: 0x5251504f_u32, mip_levels: 0x56555453_u32, resource_min_lod_clamp: f32::from_bits(0x5a595857) }, texture_cube_array: direct3d_12::structures::TexcubeArraySrv { most_detailed_mip: 0x5251504f_u32, mip_levels: 0x56555453_u32, first_2d_array_face: 0x5a595857_u32, num_cubes: 0x5e5d5c5b_u32, resource_min_lod_clamp: f32::from_bits(0x6261605f) }, raytracing_acceleration_structure: direct3d_12::structures::RaytracingAccelerationStructureSrv { location: 0x565554535251504f_u64 } } }), direct3d_12::Descriptor { heap: v1, index: 1 });
        true
        });
    }
    // ID3D12Device::CreateRenderTargetView on Device
    if wanted(ID_3D12_DEVICE) {
        driven.attempt(|| {
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let Some(v1) = o.d2.as_ref() else { return Default::default(); };
        let _ = direct3d_12::Device::create_render_target_view(this, o.k59.as_ref(), Some(&direct3d_12::structures::RenderTargetViewDesc { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, view_dimension: direct3d_12::enumerations::D3D12_RTV_DIMENSION_BUFFER, anonymous: direct3d_12::structures::RenderTargetViewDescAnonymous { buffer: direct3d_12::structures::BufferRtv { first_element: 0x4f4e4d4c4b4a4948_u64, num_elements: 0x53525150_u32 }, texture_1d: direct3d_12::structures::Tex1DRtv { mip_slice: 0x4b4a4948_u32 }, texture_1d_array: direct3d_12::structures::Tex1DArrayRtv { mip_slice: 0x4b4a4948_u32, first_array_slice: 0x4f4e4d4c_u32, array_size: 0x53525150_u32 }, texture_2d: direct3d_12::structures::Tex2DRtv { mip_slice: 0x4b4a4948_u32, plane_slice: 0x4f4e4d4c_u32 }, texture_2d_array: direct3d_12::structures::Tex2DArrayRtv { mip_slice: 0x4b4a4948_u32, first_array_slice: 0x4f4e4d4c_u32, array_size: 0x53525150_u32, plane_slice: 0x0_u32 }, texture_2dms: direct3d_12::structures::Tex2DmsRtv { unused_field_nothing_to_define: 0x4b4a4948_u32 }, texture_2dms_array: direct3d_12::structures::Tex2DmsArrayRtv { first_array_slice: 0x4b4a4948_u32, array_size: 0x4f4e4d4c_u32 }, texture_3d: direct3d_12::structures::Tex3DRtv { mip_slice: 0x4b4a4948_u32, first_w_slice: 0x4f4e4d4c_u32, w_size: 0x53525150_u32 } } }), direct3d_12::Descriptor { heap: v1, index: 1 });
        true
        });
    }
    // ID3D12Device::CreateCommittedResource on Device
    if wanted(ID_3D12_DEVICE) {
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let _ = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) });
        true
        });
    }
    // ID3D12Device::CreateFence on Device
    if wanted(ID_3D12_DEVICE) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::Device::create_fence(
                this,
                drawn.draw::<u64>(),
                direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                &component_object_model::structures::Guid {
                    data1: drawn.draw::<u32>(),
                    data2: drawn.draw::<u16>(),
                    data3: drawn.draw::<u16>(),
                    data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                },
            );
            true
        });
    }
    // ID3D12Device::GetCopyableFootprints on Device
    if wanted(ID_3D12_DEVICE) {
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let _ = direct3d_12::Device::get_copyable_footprints(this, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, drawn.draw::<u32>(), drawn.draw::<u32>(), drawn.draw::<u64>());
        true
        });
    }
    // ID3D12Device::CreateQueryHeap on Device
    if wanted(ID_3D12_DEVICE) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::Device::create_query_heap(
                this,
                &direct3d_12::structures::QueryHeapDesc {
                    type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                    count: drawn.draw::<u32>(),
                    node_mask: drawn.draw::<u32>(),
                },
                &component_object_model::structures::Guid {
                    data1: drawn.draw::<u32>(),
                    data2: drawn.draw::<u16>(),
                    data3: drawn.draw::<u16>(),
                    data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                },
            );
            true
        });
    }
    // ID3D12Fence::GetCompletedValue on Fence
    if wanted(ID_3D12_FENCE) {
        driven.attempt(|| {
            let Some(this) = o.k55.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::Fence::get_completed_value(this);
            true
        });
    }
    // ID3D12Fence::SetEventOnCompletion on Fence
    if wanted(ID_3D12_FENCE) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k55.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::Fence::set_event_on_completion(
                this,
                drawn.draw::<u64>(),
                component_object_model::structures::Handle(drawn.draw()),
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::Close on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::close(this);
            true
        });
    }
    // ID3D12GraphicsCommandList::Reset on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k51.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::reset(this, v1, o.k57.as_ref());
            true
        });
    }
    // ID3D12GraphicsCommandList::DrawInstanced on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::draw_instanced(
                this,
                drawn.draw::<u32>(),
                drawn.draw::<u32>(),
                drawn.draw::<u32>(),
                drawn.draw::<u32>(),
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::DrawIndexedInstanced on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::draw_indexed_instanced(
                this,
                drawn.draw::<u32>(),
                drawn.draw::<u32>(),
                drawn.draw::<u32>(),
                drawn.draw::<i32>(),
                drawn.draw::<u32>(),
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::Dispatch on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::dispatch(
                this,
                drawn.draw::<u32>(),
                drawn.draw::<u32>(),
                drawn.draw::<u32>(),
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::CopyBufferRegion on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k59.as_ref() else {
                return Default::default();
            };
            let Some(v2) = o.k59.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::copy_buffer_region(
                this,
                v1,
                drawn.draw::<u64>(),
                v2,
                drawn.draw::<u64>(),
                drawn.draw::<u64>(),
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::CopyTextureRegion on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::copy_texture_region(
                this,
                &direct3d_12::structures::TextureCopyLocation {
                    resource: None,
                    type_: direct3d_12::enumerations::D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                    anonymous: direct3d_12::structures::TextureCopyLocationAnonymous {
                        placed_footprint: direct3d_12::structures::PlacedSubresourceFootprint {
                            offset: 0x41403f3e3d3c3b3a_u64,
                            footprint: direct3d_12::structures::SubresourceFootprint {
                                format: directx_graphics_infrastructure::enumerations::Format(
                                    0x45444342_i32,
                                ),
                                width: 0x49484746_u32,
                                height: 0x4d4c4b4a_u32,
                                depth: 0x51504f4e_u32,
                                row_pitch: 0x55545352_u32,
                            },
                        },
                        subresource_index: 0x3d3c3b3a_u32,
                    },
                },
                drawn.draw::<u32>(),
                drawn.draw::<u32>(),
                drawn.draw::<u32>(),
                &direct3d_12::structures::TextureCopyLocation {
                    resource: None,
                    type_: direct3d_12::enumerations::D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                    anonymous: direct3d_12::structures::TextureCopyLocationAnonymous {
                        placed_footprint: direct3d_12::structures::PlacedSubresourceFootprint {
                            offset: 0x636261605f5e5d5c_u64,
                            footprint: direct3d_12::structures::SubresourceFootprint {
                                format: directx_graphics_infrastructure::enumerations::Format(
                                    0x67666564_i32,
                                ),
                                width: 0x6b6a6968_u32,
                                height: 0x6f6e6d6c_u32,
                                depth: 0x73727170_u32,
                                row_pitch: 0x77767574_u32,
                            },
                        },
                        subresource_index: 0x5f5e5d5c_u32,
                    },
                },
                Some(&direct3d_12::structures::Box {
                    left: drawn.draw::<u32>(),
                    top: drawn.draw::<u32>(),
                    front: drawn.draw::<u32>(),
                    right: drawn.draw::<u32>(),
                    bottom: drawn.draw::<u32>(),
                    back: drawn.draw::<u32>(),
                }),
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::IASetPrimitiveTopology on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::ia_set_primitive_topology(
                this,
                direct3d_common::enumerations::D3D_PRIMITIVE_TOPOLOGY_POINTLIST,
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::SetPipelineState on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k57.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::set_pipeline_state(this, v1);
            true
        });
    }
    // ID3D12GraphicsCommandList::ResourceBarrier on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k56.as_ref() else { return Default::default(); };
        let _ = direct3d_12::GraphicsCommandList::resource_barrier(this, &[direct3d_12::structures::ResourceBarrier { flags: direct3d_12::enumerations::D3D12_RESOURCE_BARRIER_FLAG_BEGIN_ONLY, anonymous: direct3d_12::structures::ResourceBarrierAnonymous::Transition(direct3d_12::structures::ResourceTransitionBarrier { resource: o.k59.as_ref(), subresource: drawn.draw::<u32>(), state_before: direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, state_after: direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER }) }]);
        true
        });
    }
    // ID3D12GraphicsCommandList::SetDescriptorHeaps on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::set_descriptor_heaps(this, &[o.k53.as_ref()]);
            true
        });
    }
    // ID3D12GraphicsCommandList::SetComputeRootSignature on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let _ =
                direct3d_12::GraphicsCommandList::set_compute_root_signature(this, o.k60.as_ref());
            true
        });
    }
    // ID3D12GraphicsCommandList::SetGraphicsRootSignature on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let _ =
                direct3d_12::GraphicsCommandList::set_graphics_root_signature(this, o.k60.as_ref());
            true
        });
    }
    // ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.g0.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::set_graphics_root_descriptor_table(
                this,
                drawn.draw::<u32>(),
                direct3d_12::Descriptor { heap: v1, index: 1 },
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::SetComputeRootConstantBufferView on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.b0.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::set_compute_root_constant_buffer_view(
                this,
                drawn.draw::<u32>(),
                direct3d_12::GpuAddress {
                    resource: v1,
                    offset: 16_u64,
                },
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.b0.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::set_graphics_root_constant_buffer_view(
                this,
                drawn.draw::<u32>(),
                direct3d_12::GpuAddress {
                    resource: v1,
                    offset: 16_u64,
                },
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.b0.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::set_compute_root_unordered_access_view(
                this,
                drawn.draw::<u32>(),
                direct3d_12::GpuAddress {
                    resource: v1,
                    offset: 16_u64,
                },
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::IASetIndexBuffer on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
        let Some(this) = o.k56.as_ref() else { return Default::default(); };
        let Some(v1) = o.b0.as_ref() else { return Default::default(); };
        let _ = direct3d_12::GraphicsCommandList::ia_set_index_buffer(this, Some(&direct3d_12::structures::IndexBufferView { buffer_location: direct3d_12::GpuAddress { resource: v1, offset: 16_u64 }, size_in_bytes: 32, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS }));
        true
        });
    }
    // ID3D12GraphicsCommandList::IASetVertexBuffers on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.b0.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::ia_set_vertex_buffers(
                this,
                drawn.draw::<u32>(),
                &[direct3d_12::structures::VertexBufferView {
                    buffer_location: direct3d_12::GpuAddress {
                        resource: v1,
                        offset: 16_u64,
                    },
                    size_in_bytes: 32,
                    stride_in_bytes: drawn.draw::<u32>(),
                }],
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::SOSetTargets on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.b0.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::so_set_targets(
                this,
                drawn.draw::<u32>(),
                &[direct3d_12::structures::StreamOutputBufferView {
                    buffer_location: Some(direct3d_12::GpuAddress {
                        resource: v1,
                        offset: 16_u64,
                    }),
                    size_in_bytes: 32,
                    buffer_filled_size_location: Some(direct3d_12::GpuAddress {
                        resource: v1,
                        offset: 80_u64,
                    }),
                }],
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::OMSetRenderTargets on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.d2.as_ref() else {
                return Default::default();
            };
            let Some(v2) = o.d3.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::om_set_render_targets(
                this,
                &[direct3d_12::Descriptor { heap: v1, index: 1 }],
                Some(direct3d_12::Descriptor { heap: v2, index: 1 }),
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::ClearRenderTargetView on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.d2.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::clear_render_target_view(
                this,
                direct3d_12::Descriptor { heap: v1, index: 1 },
                &core::array::from_fn(|_| drawn.draw_half::<f32>()),
                &[component_object_model::structures::Rect {
                    left: drawn.draw::<i32>(),
                    top: drawn.draw::<i32>(),
                    right: drawn.draw::<i32>(),
                    bottom: drawn.draw::<i32>(),
                }],
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::BeginQuery on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k58.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::begin_query(
                this,
                v1,
                direct3d_12::enumerations::D3D12_QUERY_TYPE_BINARY_OCCLUSION,
                drawn.draw::<u32>(),
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::EndQuery on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k58.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::end_query(
                this,
                v1,
                direct3d_12::enumerations::D3D12_QUERY_TYPE_BINARY_OCCLUSION,
                drawn.draw::<u32>(),
            );
            true
        });
    }
    // ID3D12GraphicsCommandList::ResolveQueryData on GraphicsCommandList
    if wanted(ID_3D12_GRAPHICS_COMMAND_LIST) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k58.as_ref() else {
                return Default::default();
            };
            let Some(v2) = o.k59.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::GraphicsCommandList::resolve_query_data(
                this,
                v1,
                direct3d_12::enumerations::D3D12_QUERY_TYPE_BINARY_OCCLUSION,
                drawn.draw::<u32>(),
                drawn.draw::<u32>(),
                v2,
                drawn.draw::<u64>(),
            );
            true
        });
    }
    // ID3D12Resource::Map on Resource
    if wanted(ID_3D12_RESOURCE) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k59.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::Resource::map(
                this,
                drawn.draw::<u32>(),
                Some(&direct3d_12::structures::Range {
                    begin: drawn.draw::<usize>(),
                    end: drawn.draw::<usize>(),
                }),
            );
            true
        });
    }
    // ID3D12Resource::Unmap on Resource
    if wanted(ID_3D12_RESOURCE) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k59.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::Resource::unmap(
                this,
                drawn.draw::<u32>(),
                Some(&direct3d_12::structures::Range {
                    begin: drawn.draw::<usize>(),
                    end: drawn.draw::<usize>(),
                }),
            );
            true
        });
    }
    // ID3D12Resource::GetDesc on Resource
    if wanted(ID_3D12_RESOURCE) {
        driven.attempt(|| {
            let Some(this) = o.k59.as_ref() else {
                return Default::default();
            };
            let _ = direct3d_12::Resource::get_desc(this);
            true
        });
    }
    // D3D12CreateDevice
    if wanted(direct3d_12::names::D3D12_CREATE_DEVICE) {
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let v1 = if let Some(x) = o.k51.as_ref() {
                Some(direct3d_12::UnknownRef::CommandAllocator(x))
            } else if let Some(x) = o.k52.as_ref() {
                Some(direct3d_12::UnknownRef::CommandQueue(x))
            } else if let Some(x) = o.k53.as_ref() {
                Some(direct3d_12::UnknownRef::DescriptorHeap(x))
            } else if let Some(x) = o.k54.as_ref() {
                Some(direct3d_12::UnknownRef::Device(x))
            } else if let Some(x) = o.k55.as_ref() {
                Some(direct3d_12::UnknownRef::Fence(x))
            } else if let Some(x) = o.k56.as_ref() {
                Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
            } else if let Some(x) = o.k57.as_ref() {
                Some(direct3d_12::UnknownRef::PipelineState(x))
            } else if let Some(x) = o.k58.as_ref() {
                Some(direct3d_12::UnknownRef::QueryHeap(x))
            } else if let Some(x) = o.k59.as_ref() {
                Some(direct3d_12::UnknownRef::Resource(x))
            } else if let Some(x) = o.k60.as_ref() {
                Some(direct3d_12::UnknownRef::RootSignature(x))
            } else {
                None
            };
            let _ = direct3d_12::Direct3D12::create_device(
                &o.api,
                v1,
                direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                &component_object_model::structures::Guid {
                    data1: drawn.draw::<u32>(),
                    data2: drawn.draw::<u16>(),
                    data3: drawn.draw::<u16>(),
                    data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                },
            );
            true
        });
    }
    driven
}

/// The interface `ID3D12CommandAllocator`, by its name in the header.
const ID_3D12_COMMAND_ALLOCATOR: &str = "ID3D12CommandAllocator";
/// The interface `ID3D12CommandQueue`, by its name in the header.
const ID_3D12_COMMAND_QUEUE: &str = "ID3D12CommandQueue";
/// The interface `ID3D12DescriptorHeap`, by its name in the header.
const ID_3D12_DESCRIPTOR_HEAP: &str = "ID3D12DescriptorHeap";
/// The interface `ID3D12Device`, by its name in the header.
const ID_3D12_DEVICE: &str = "ID3D12Device";
/// The interface `ID3D12Fence`, by its name in the header.
const ID_3D12_FENCE: &str = "ID3D12Fence";
/// The interface `ID3D12GraphicsCommandList`, by its name in the header.
const ID_3D12_GRAPHICS_COMMAND_LIST: &str = "ID3D12GraphicsCommandList";
/// The interface `ID3D12Resource`, by its name in the header.
const ID_3D12_RESOURCE: &str = "ID3D12Resource";
/// The interface `ID3DBlob`, by its name in the header.
const ID_3D_BLOB: &str = "ID3DBlob";
/// The interface `ID3DDestructionNotifier`, by its name in the header.
const ID_3D_DESTRUCTION_NOTIFIER: &str = "ID3DDestructionNotifier";
/// Each effects judgment of the APIs in reach (src/api.rs `effects`): the interfaces (or exports) judged together, and
/// the judgment.
pub const EFFECTS: &[(&[&str], &str)] = &[
    (
        &["ID3DBlob"],
        "a block of bytes: its address (a kind lent until Release, refused) and its size",
    ),
    (
        &["ID3DDestructionNotifier"],
        "registers callbacks, whose function pointer is a kind the system trusts (refused by default), and unregisters them by a number",
    ),
    (
        &["D3D12CreateDevice"],
        "makes a device on an adapter, or answers whether it could; the adapter is an object, never a module",
    ),
    (
        &["ID3D12Device"],
        "makes objects, writes descriptors and answers questions of layout; a descriptor handle and a GPU address are the kinds the glue judges by their own rows",
    ),
    (
        &["ID3D12CommandAllocator"],
        "resets the memory of the lists it backs, which the GPU owns",
    ),
    (
        &["ID3D12CommandQueue"],
        "runs closed lists on the GPU and signals fences: work of the GPU on its own memory",
    ),
    (
        &["ID3D12DescriptorHeap"],
        "describes itself and answers its handles' starts",
    ),
    (
        &["ID3D12Fence"],
        "a fence's value and an event it signals (a handle the kernel checks)",
    ),
    (
        &["ID3D12GraphicsCommandList"],
        "records work for the GPU, run only when a queue executes the list: binds, draws, copies and barriers on the GPU's memory",
    ),
    (
        &["ID3D12Resource"],
        "describes itself and answers its GPU address; Map lends memory until Unmap, the Mapped line's (the calling glue a buffer's own memory, the serving glue refusing both)",
    ),
];

/// The methods the rows keep from the system (never called): none reaches an implementation.
pub const NEVER_REACHED: &[&str] = &[];

/// ID3DBlob::GetBufferSize on Blob, of random arguments.
fn fuzz_0(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k0.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ =
        <direct3d_common_direct::SystemBlob<Api> as direct3d_common::Blob>::get_buffer_size(this);
    true
}

/// ID3DDestructionNotifier::UnregisterDestructionCallback on DestructionNotifier, of random arguments.
fn fuzz_1(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k1.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_common_direct::SystemDestructionNotifier<Api> as direct3d_common::DestructionNotifier>::unregister_destruction_callback(this, r.value::<u32>());
    true
}

/// ID3D12CommandAllocator::Reset on CommandAllocator, of random arguments.
fn fuzz_2(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k51.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ =
        <direct3d_12_direct::SystemCommandAllocator<Api> as direct3d_12::CommandAllocator>::reset(
            this,
        );
    true
}

/// ID3D12CommandQueue::ExecuteCommandLists on CommandQueue, of random arguments.
fn fuzz_3(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k52.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let s1: Vec<_> = (0..count)
        .map(|_| match r.below(2) {
            0 => o
                .k56
                .as_ref()
                .map(direct3d_12::CommandListRef::GraphicsCommandList),
            _ => None,
        })
        .collect();
    let _ = <direct3d_12_direct::SystemCommandQueue<Api> as direct3d_12::CommandQueue>::execute_command_lists(this, s1.as_slice());
    true
}

/// ID3D12CommandQueue::Signal on CommandQueue, of random arguments.
fn fuzz_4(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k52.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let Some(v1) = o.k55.as_ref() else {
        return false;
    };
    let _ = <direct3d_12_direct::SystemCommandQueue<Api> as direct3d_12::CommandQueue>::signal(
        this,
        v1,
        r.value::<u64>(),
    );
    true
}

/// ID3D12DescriptorHeap::GetDesc on DescriptorHeap, of random arguments.
fn fuzz_5(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k53.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ =
        <direct3d_12_direct::SystemDescriptorHeap<Api> as direct3d_12::DescriptorHeap>::get_desc(
            this,
        );
    true
}

/// ID3D12Device::CreateCommandQueue on Device, of random arguments.
fn fuzz_6(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k54.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemDevice<Api> as direct3d_12::Device>::create_command_queue(
        this,
        &direct3d_12::structures::CommandQueueDesc {
            type_: direct3d_12::enumerations::CommandListType(r.value()),
            priority: r.value::<i32>(),
            flags: direct3d_12::enumerations::CommandQueueFlags(r.value()),
            node_mask: r.value::<u32>(),
        },
        &component_object_model::structures::Guid {
            data1: r.value::<u32>(),
            data2: r.value::<u16>(),
            data3: r.value::<u16>(),
            data4: core::array::from_fn(|_| r.value::<u8>()),
        },
    );
    true
}

/// ID3D12Device::CreateCommandAllocator on Device, of random arguments.
fn fuzz_7(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k54.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ =
        <direct3d_12_direct::SystemDevice<Api> as direct3d_12::Device>::create_command_allocator(
            this,
            direct3d_12::enumerations::CommandListType(r.value()),
            &component_object_model::structures::Guid {
                data1: r.value::<u32>(),
                data2: r.value::<u16>(),
                data3: r.value::<u16>(),
                data4: core::array::from_fn(|_| r.value::<u8>()),
            },
        );
    true
}

/// ID3D12Device::CreateGraphicsPipelineState on Device, of random arguments.
fn fuzz_8(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k54.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemDevice<Api> as direct3d_12::Device>::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref().filter(|_| r.coin()), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: (0..r.below(SLICE_LENGTHS)).map(|_| direct3d_12::structures::SoDeclarationEntry { stream: r.value::<u32>(), semantic_name: match r.below(3) { 0 => None, 1 => Some(std::ffi::CString::from(c"POSITION")), _ => Some(std::ffi::CString::default()) }, semantic_index: r.value::<u32>(), start_component: r.value::<u8>(), component_count: r.value::<u8>(), output_slot: r.value::<u8>() }).collect(), buffer_strides: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u32>()).collect(), rasterized_stream: r.value::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: r.value::<bool>(), independent_blend_enable: r.value::<bool>(), render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: r.value::<bool>(), logic_op_enable: r.value::<bool>(), src_blend: direct3d_12::enumerations::Blend(r.value()), dest_blend: direct3d_12::enumerations::Blend(r.value()), blend_op: direct3d_12::enumerations::BlendOp(r.value()), src_blend_alpha: direct3d_12::enumerations::Blend(r.value()), dest_blend_alpha: direct3d_12::enumerations::Blend(r.value()), blend_op_alpha: direct3d_12::enumerations::BlendOp(r.value()), logic_op: direct3d_12::enumerations::LogicOp(r.value()), render_target_write_mask: r.value::<u8>() }) }, sample_mask: r.value::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::FillMode(r.value()), cull_mode: direct3d_12::enumerations::CullMode(r.value()), front_counter_clockwise: r.value::<bool>(), depth_bias: r.value::<i32>(), depth_bias_clamp: r.value::<f32>(), slope_scaled_depth_bias: r.value::<f32>(), depth_clip_enable: r.value::<bool>(), multisample_enable: r.value::<bool>(), antialiased_line_enable: r.value::<bool>(), forced_sample_count: r.value::<u32>(), conservative_raster: direct3d_12::enumerations::ConservativeRasterizationMode(r.value()) }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: r.value::<bool>(), depth_write_mask: direct3d_12::enumerations::DepthWriteMask(r.value()), depth_func: direct3d_12::enumerations::ComparisonFunc(r.value()), stencil_enable: r.value::<bool>(), stencil_read_mask: r.value::<u8>(), stencil_write_mask: r.value::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::StencilOp(r.value()), stencil_depth_fail_op: direct3d_12::enumerations::StencilOp(r.value()), stencil_pass_op: direct3d_12::enumerations::StencilOp(r.value()), stencil_func: direct3d_12::enumerations::ComparisonFunc(r.value()) }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::StencilOp(r.value()), stencil_depth_fail_op: direct3d_12::enumerations::StencilOp(r.value()), stencil_pass_op: direct3d_12::enumerations::StencilOp(r.value()), stencil_func: direct3d_12::enumerations::ComparisonFunc(r.value()) } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: (0..r.below(SLICE_LENGTHS)).map(|_| direct3d_12::structures::InputElementDesc { semantic_name: if r.coin() { std::ffi::CString::from(c"POSITION") } else { std::ffi::CString::default() }, semantic_index: r.value::<u32>(), format: directx_graphics_infrastructure::enumerations::Format(r.value()), input_slot: r.value::<u32>(), aligned_byte_offset: r.value::<u32>(), input_slot_class: direct3d_12::enumerations::InputClassification(r.value()), instance_data_step_rate: r.value::<u32>() }).collect() }, ib_strip_cut_value: direct3d_12::enumerations::IndexBufferStripCutValue(r.value()), primitive_topology_type: direct3d_12::enumerations::PrimitiveTopologyType(r.value()), num_render_targets: r.value::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::Format(r.value())), dsv_format: directx_graphics_infrastructure::enumerations::Format(r.value()), sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: r.value::<u32>(), quality: r.value::<u32>() }, node_mask: r.value::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, flags: direct3d_12::enumerations::PipelineStateFlags(r.value()) }, &component_object_model::structures::Guid { data1: r.value::<u32>(), data2: r.value::<u16>(), data3: r.value::<u16>(), data4: core::array::from_fn(|_| r.value::<u8>()) });
    true
}

/// ID3D12Device::CreateGraphicsPipelineState on Device, those the suite passes as it passes them, of random arguments.
fn fuzz_9(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k54.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemDevice<Api> as direct3d_12::Device>::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref().filter(|_| r.coin()), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: (0..r.below(SLICE_LENGTHS)).map(|_| direct3d_12::structures::SoDeclarationEntry { stream: r.value::<u32>(), semantic_name: match r.below(3) { 0 => None, 1 => Some(std::ffi::CString::from(c"POSITION")), _ => Some(std::ffi::CString::default()) }, semantic_index: r.value::<u32>(), start_component: r.value::<u8>(), component_count: r.value::<u8>(), output_slot: r.value::<u8>() }).collect(), buffer_strides: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u32>()).collect(), rasterized_stream: r.value::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: r.value::<bool>(), independent_blend_enable: r.value::<bool>(), render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: r.value::<bool>(), logic_op_enable: r.value::<bool>(), src_blend: direct3d_12::enumerations::Blend(r.value()), dest_blend: direct3d_12::enumerations::Blend(r.value()), blend_op: direct3d_12::enumerations::BlendOp(r.value()), src_blend_alpha: direct3d_12::enumerations::Blend(r.value()), dest_blend_alpha: direct3d_12::enumerations::Blend(r.value()), blend_op_alpha: direct3d_12::enumerations::BlendOp(r.value()), logic_op: direct3d_12::enumerations::LogicOp(r.value()), render_target_write_mask: r.value::<u8>() }) }, sample_mask: r.value::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::FillMode(r.value()), cull_mode: direct3d_12::enumerations::CullMode(r.value()), front_counter_clockwise: r.value::<bool>(), depth_bias: r.value::<i32>(), depth_bias_clamp: r.value::<f32>(), slope_scaled_depth_bias: r.value::<f32>(), depth_clip_enable: r.value::<bool>(), multisample_enable: r.value::<bool>(), antialiased_line_enable: r.value::<bool>(), forced_sample_count: r.value::<u32>(), conservative_raster: direct3d_12::enumerations::ConservativeRasterizationMode(r.value()) }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: r.value::<bool>(), depth_write_mask: direct3d_12::enumerations::DepthWriteMask(r.value()), depth_func: direct3d_12::enumerations::ComparisonFunc(r.value()), stencil_enable: r.value::<bool>(), stencil_read_mask: r.value::<u8>(), stencil_write_mask: r.value::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::StencilOp(r.value()), stencil_depth_fail_op: direct3d_12::enumerations::StencilOp(r.value()), stencil_pass_op: direct3d_12::enumerations::StencilOp(r.value()), stencil_func: direct3d_12::enumerations::ComparisonFunc(r.value()) }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::StencilOp(r.value()), stencil_depth_fail_op: direct3d_12::enumerations::StencilOp(r.value()), stencil_pass_op: direct3d_12::enumerations::StencilOp(r.value()), stencil_func: direct3d_12::enumerations::ComparisonFunc(r.value()) } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: (0..r.below(SLICE_LENGTHS)).map(|_| direct3d_12::structures::InputElementDesc { semantic_name: if r.coin() { std::ffi::CString::from(c"POSITION") } else { std::ffi::CString::default() }, semantic_index: r.value::<u32>(), format: directx_graphics_infrastructure::enumerations::Format(r.value()), input_slot: r.value::<u32>(), aligned_byte_offset: r.value::<u32>(), input_slot_class: direct3d_12::enumerations::InputClassification(r.value()), instance_data_step_rate: r.value::<u32>() }).collect() }, ib_strip_cut_value: direct3d_12::enumerations::IndexBufferStripCutValue(r.value()), primitive_topology_type: direct3d_12::enumerations::PrimitiveTopologyType(r.value()), num_render_targets: r.value::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::Format(r.value())), dsv_format: directx_graphics_infrastructure::enumerations::Format(r.value()), sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: r.value::<u32>(), quality: r.value::<u32>() }, node_mask: r.value::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, flags: direct3d_12::enumerations::PipelineStateFlags(r.value()) }, &component_object_model::structures::Guid { data1: r.value::<u32>(), data2: r.value::<u16>(), data3: r.value::<u16>(), data4: core::array::from_fn(|_| r.value::<u8>()) });
    true
}

/// ID3D12Device::CreateComputePipelineState on Device, of random arguments.
fn fuzz_10(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k54.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemDevice<Api> as direct3d_12::Device>::create_compute_pipeline_state(this, &direct3d_12::structures::ComputePipelineStateDesc { root_signature: o.k60.as_ref().filter(|_| r.coin()), cs: direct3d_12::structures::ShaderBytecode { shader_bytecode: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, node_mask: r.value::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, flags: direct3d_12::enumerations::PipelineStateFlags(r.value()) }, &component_object_model::structures::Guid { data1: r.value::<u32>(), data2: r.value::<u16>(), data3: r.value::<u16>(), data4: core::array::from_fn(|_| r.value::<u8>()) });
    true
}

/// ID3D12Device::CreateComputePipelineState on Device, those the suite passes as it passes them, of random arguments.
fn fuzz_11(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k54.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemDevice<Api> as direct3d_12::Device>::create_compute_pipeline_state(this, &direct3d_12::structures::ComputePipelineStateDesc { root_signature: o.k60.as_ref().filter(|_| r.coin()), cs: direct3d_12::structures::ShaderBytecode { shader_bytecode: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, node_mask: r.value::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: (0..r.below(SLICE_LENGTHS)).map(|_| r.value::<u8>()).collect() }, flags: direct3d_12::enumerations::PipelineStateFlags(r.value()) }, &component_object_model::structures::Guid { data1: r.value::<u32>(), data2: r.value::<u16>(), data3: r.value::<u16>(), data4: core::array::from_fn(|_| r.value::<u8>()) });
    true
}

/// ID3D12Device::CreateCommandList on Device, of random arguments.
fn fuzz_12(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k54.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let Some(v1) = o.k51.as_ref() else {
        return false;
    };
    let _ = <direct3d_12_direct::SystemDevice<Api> as direct3d_12::Device>::create_command_list(
        this,
        r.value::<u32>(),
        direct3d_12::enumerations::CommandListType(r.value()),
        v1,
        o.k57.as_ref().filter(|_| r.coin()),
        &component_object_model::structures::Guid {
            data1: r.value::<u32>(),
            data2: r.value::<u16>(),
            data3: r.value::<u16>(),
            data4: core::array::from_fn(|_| r.value::<u8>()),
        },
    );
    true
}

/// ID3D12Device::CreateDescriptorHeap on Device, of random arguments.
fn fuzz_13(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k54.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemDevice<Api> as direct3d_12::Device>::create_descriptor_heap(
        this,
        &direct3d_12::structures::DescriptorHeapDesc {
            type_: direct3d_12::enumerations::DescriptorHeapType(r.value()),
            num_descriptors: r.value::<u32>(),
            flags: direct3d_12::enumerations::DescriptorHeapFlags(r.value()),
            node_mask: r.value::<u32>(),
        },
        &component_object_model::structures::Guid {
            data1: r.value::<u32>(),
            data2: r.value::<u16>(),
            data3: r.value::<u16>(),
            data4: core::array::from_fn(|_| r.value::<u8>()),
        },
    );
    true
}

/// ID3D12Device::CreateRootSignature on Device, of random arguments.
fn fuzz_14(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k54.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let s1: Vec<_> = (0..count).map(|_| r.value::<u8>()).collect();
    let _ = <direct3d_12_direct::SystemDevice<Api> as direct3d_12::Device>::create_root_signature(
        this,
        r.value::<u32>(),
        s1.as_slice(),
        &component_object_model::structures::Guid {
            data1: r.value::<u32>(),
            data2: r.value::<u16>(),
            data3: r.value::<u16>(),
            data4: core::array::from_fn(|_| r.value::<u8>()),
        },
    );
    true
}

/// ID3D12Device::CreateShaderResourceView on Device, of random arguments.
fn fuzz_15(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k54.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let v1 = if r.coin() {
        Some(&direct3d_12::structures::ShaderResourceViewDesc { format: directx_graphics_infrastructure::enumerations::Format(r.value()), view_dimension: direct3d_12::enumerations::SrvDimension(r.value()), shader4_component_mapping: r.value::<u32>(), anonymous: data_direct3d_12::decode_windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous(&r.words(24)) })
    } else {
        None
    };
    let v2 = {
        let mut choices = Vec::new();
        if let Some(x) = o.d0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.g0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.d2.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.d3.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.k53.as_ref() {
            choices.push(x);
        }
        if choices.is_empty() {
            return false;
        }
        let at = r.below(choices.len());
        choices.swap_remove(at)
    };
    let v3 = direct3d_12::Descriptor {
        heap: v2,
        index: r.value::<u32>(),
    };
    let _ =
        <direct3d_12_direct::SystemDevice<Api> as direct3d_12::Device>::create_shader_resource_view(
            this,
            o.k59.as_ref().filter(|_| r.coin()),
            v1,
            v3,
        );
    true
}

/// ID3D12Device::CreateRenderTargetView on Device, of random arguments.
fn fuzz_16(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k54.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let v1 = if r.coin() {
        Some(&direct3d_12::structures::RenderTargetViewDesc { format: directx_graphics_infrastructure::enumerations::Format(r.value()), view_dimension: direct3d_12::enumerations::RtvDimension(r.value()), anonymous: data_direct3d_12::decode_windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous(&r.words(16)) })
    } else {
        None
    };
    let v2 = {
        let mut choices = Vec::new();
        if let Some(x) = o.d0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.g0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.d2.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.d3.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.k53.as_ref() {
            choices.push(x);
        }
        if choices.is_empty() {
            return false;
        }
        let at = r.below(choices.len());
        choices.swap_remove(at)
    };
    let v3 = direct3d_12::Descriptor {
        heap: v2,
        index: r.value::<u32>(),
    };
    let _ =
        <direct3d_12_direct::SystemDevice<Api> as direct3d_12::Device>::create_render_target_view(
            this,
            o.k59.as_ref().filter(|_| r.coin()),
            v1,
            v3,
        );
    true
}

/// ID3D12Device::CreateCommittedResource on Device, of random arguments.
fn fuzz_17(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k54.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let v1 = if r.coin() {
        Some(&direct3d_12::structures::ClearValue {
            format: directx_graphics_infrastructure::enumerations::Format(r.value()),
            anonymous:
                data_direct3d_12::decode_windows_win32_graphics_direct_3d12_clear_value_anonymous(
                    &r.words(16),
                ),
        })
    } else {
        None
    };
    let _ =
        <direct3d_12_direct::SystemDevice<Api> as direct3d_12::Device>::create_committed_resource(
            this,
            &direct3d_12::structures::HeapProperties {
                type_: direct3d_12::enumerations::HeapType(r.value()),
                cpu_page_property: direct3d_12::enumerations::CpuPageProperty(r.value()),
                memory_pool_preference: direct3d_12::enumerations::MemoryPool(r.value()),
                creation_node_mask: r.value::<u32>(),
                visible_node_mask: r.value::<u32>(),
            },
            direct3d_12::enumerations::HeapFlags(r.value()),
            &direct3d_12::structures::ResourceDesc {
                dimension: direct3d_12::enumerations::ResourceDimension(r.value()),
                alignment: r.value::<u64>(),
                width: r.value::<u64>(),
                height: r.value::<u32>(),
                depth_or_array_size: r.value::<u16>(),
                mip_levels: r.value::<u16>(),
                format: directx_graphics_infrastructure::enumerations::Format(r.value()),
                sample_desc: directx_graphics_infrastructure::structures::SampleDesc {
                    count: r.value::<u32>(),
                    quality: r.value::<u32>(),
                },
                layout: direct3d_12::enumerations::TextureLayout(r.value()),
                flags: direct3d_12::enumerations::ResourceFlags(r.value()),
            },
            direct3d_12::enumerations::ResourceStates(r.value()),
            v1,
            &component_object_model::structures::Guid {
                data1: r.value::<u32>(),
                data2: r.value::<u16>(),
                data3: r.value::<u16>(),
                data4: core::array::from_fn(|_| r.value::<u8>()),
            },
        );
    true
}

/// ID3D12Device::CreateFence on Device, of random arguments.
fn fuzz_18(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k54.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemDevice<Api> as direct3d_12::Device>::create_fence(
        this,
        r.value::<u64>(),
        direct3d_12::enumerations::FenceFlags(r.value()),
        &component_object_model::structures::Guid {
            data1: r.value::<u32>(),
            data2: r.value::<u16>(),
            data3: r.value::<u16>(),
            data4: core::array::from_fn(|_| r.value::<u8>()),
        },
    );
    true
}

/// ID3D12Device::GetCopyableFootprints on Device, of random arguments.
fn fuzz_19(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k54.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemDevice<Api> as direct3d_12::Device>::get_copyable_footprints(
        this,
        &direct3d_12::structures::ResourceDesc {
            dimension: direct3d_12::enumerations::ResourceDimension(r.value()),
            alignment: r.value::<u64>(),
            width: r.value::<u64>(),
            height: r.value::<u32>(),
            depth_or_array_size: r.value::<u16>(),
            mip_levels: r.value::<u16>(),
            format: directx_graphics_infrastructure::enumerations::Format(r.value()),
            sample_desc: directx_graphics_infrastructure::structures::SampleDesc {
                count: r.value::<u32>(),
                quality: r.value::<u32>(),
            },
            layout: direct3d_12::enumerations::TextureLayout(r.value()),
            flags: direct3d_12::enumerations::ResourceFlags(r.value()),
        },
        r.value::<u32>(),
        r.value::<u32>(),
        r.value::<u64>(),
    );
    true
}

/// ID3D12Device::CreateQueryHeap on Device, of random arguments.
fn fuzz_20(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k54.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemDevice<Api> as direct3d_12::Device>::create_query_heap(
        this,
        &direct3d_12::structures::QueryHeapDesc {
            type_: direct3d_12::enumerations::QueryHeapType(r.value()),
            count: r.value::<u32>(),
            node_mask: r.value::<u32>(),
        },
        &component_object_model::structures::Guid {
            data1: r.value::<u32>(),
            data2: r.value::<u16>(),
            data3: r.value::<u16>(),
            data4: core::array::from_fn(|_| r.value::<u8>()),
        },
    );
    true
}

/// ID3D12Fence::GetCompletedValue on Fence, of random arguments.
fn fuzz_21(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k55.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemFence<Api> as direct3d_12::Fence>::get_completed_value(this);
    true
}

/// ID3D12Fence::SetEventOnCompletion on Fence, of random arguments.
fn fuzz_22(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k55.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemFence<Api> as direct3d_12::Fence>::set_event_on_completion(
        this,
        r.value::<u64>(),
        component_object_model::structures::Handle(r.value()),
    );
    true
}

/// ID3D12GraphicsCommandList::Close on GraphicsCommandList, of random arguments.
fn fuzz_23(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::close(this);
    true
}

/// ID3D12GraphicsCommandList::Reset on GraphicsCommandList, of random arguments.
fn fuzz_24(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let Some(v1) = o.k51.as_ref() else {
        return false;
    };
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::reset(this, v1, o.k57.as_ref().filter(|_| r.coin()));
    true
}

/// ID3D12GraphicsCommandList::DrawInstanced on GraphicsCommandList, of random arguments.
fn fuzz_25(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::draw_instanced(this, r.value::<u32>(), r.value::<u32>(), r.value::<u32>(), r.value::<u32>());
    true
}

/// ID3D12GraphicsCommandList::DrawIndexedInstanced on GraphicsCommandList, of random arguments.
fn fuzz_26(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::draw_indexed_instanced(this, r.value::<u32>(), r.value::<u32>(), r.value::<u32>(), r.value::<i32>(), r.value::<u32>());
    true
}

/// ID3D12GraphicsCommandList::Dispatch on GraphicsCommandList, of random arguments.
fn fuzz_27(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::dispatch(this, r.value::<u32>(), r.value::<u32>(), r.value::<u32>());
    true
}

/// ID3D12GraphicsCommandList::CopyBufferRegion on GraphicsCommandList, of random arguments.
fn fuzz_28(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let Some(v1) = o.k59.as_ref() else {
        return false;
    };
    let Some(v2) = o.k59.as_ref() else {
        return false;
    };
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::copy_buffer_region(this, v1, r.value::<u64>(), v2, r.value::<u64>(), r.value::<u64>());
    true
}

/// ID3D12GraphicsCommandList::CopyTextureRegion on GraphicsCommandList, of random arguments.
fn fuzz_29(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let v1 = if r.coin() {
        Some(&direct3d_12::structures::Box {
            left: r.value::<u32>(),
            top: r.value::<u32>(),
            front: r.value::<u32>(),
            right: r.value::<u32>(),
            bottom: r.value::<u32>(),
            back: r.value::<u32>(),
        })
    } else {
        None
    };
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::copy_texture_region(this, &direct3d_12::structures::TextureCopyLocation { resource: o.k59.as_ref().filter(|_| r.coin()), type_: direct3d_12::enumerations::TextureCopyType(r.value()), anonymous: data_direct3d_12::decode_windows_win32_graphics_direct_3d12_texture_copy_location_anonymous(&r.words(32)) }, r.value::<u32>(), r.value::<u32>(), r.value::<u32>(), &direct3d_12::structures::TextureCopyLocation { resource: o.k59.as_ref().filter(|_| r.coin()), type_: direct3d_12::enumerations::TextureCopyType(r.value()), anonymous: data_direct3d_12::decode_windows_win32_graphics_direct_3d12_texture_copy_location_anonymous(&r.words(32)) }, v1);
    true
}

/// ID3D12GraphicsCommandList::IASetPrimitiveTopology on GraphicsCommandList, of random arguments.
fn fuzz_30(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::ia_set_primitive_topology(this, direct3d_common::enumerations::PrimitiveTopology(r.value()));
    true
}

/// ID3D12GraphicsCommandList::SetPipelineState on GraphicsCommandList, of random arguments.
fn fuzz_31(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let Some(v1) = o.k57.as_ref() else {
        return false;
    };
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::set_pipeline_state(this, v1);
    true
}

/// ID3D12GraphicsCommandList::ResourceBarrier on GraphicsCommandList, of random arguments.
fn fuzz_32(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let s1: Vec<_> = (0..count)
        .map(|_| direct3d_12::structures::ResourceBarrier {
            flags: direct3d_12::enumerations::ResourceBarrierFlags(r.value()),
            anonymous: match r.below(3) {
                0 => direct3d_12::structures::ResourceBarrierAnonymous::Transition(
                    direct3d_12::structures::ResourceTransitionBarrier {
                        resource: o.k59.as_ref().filter(|_| r.coin()),
                        subresource: r.value::<u32>(),
                        state_before: direct3d_12::enumerations::ResourceStates(r.value()),
                        state_after: direct3d_12::enumerations::ResourceStates(r.value()),
                    },
                ),
                1 => direct3d_12::structures::ResourceBarrierAnonymous::Aliasing(
                    direct3d_12::structures::ResourceAliasingBarrier {
                        resource_before: o.k59.as_ref().filter(|_| r.coin()),
                        resource_after: o.k59.as_ref().filter(|_| r.coin()),
                    },
                ),
                _ => direct3d_12::structures::ResourceBarrierAnonymous::Uav(
                    direct3d_12::structures::ResourceUavBarrier {
                        resource: o.k59.as_ref().filter(|_| r.coin()),
                    },
                ),
            },
        })
        .collect();
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::resource_barrier(this, s1.as_slice());
    true
}

/// ID3D12GraphicsCommandList::SetDescriptorHeaps on GraphicsCommandList, of random arguments.
fn fuzz_33(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let s1: Vec<_> = (0..count)
        .map(|_| o.k53.as_ref().filter(|_| r.coin()))
        .collect();
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::set_descriptor_heaps(this, s1.as_slice());
    true
}

/// ID3D12GraphicsCommandList::SetComputeRootSignature on GraphicsCommandList, of random arguments.
fn fuzz_34(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::set_compute_root_signature(this, o.k60.as_ref().filter(|_| r.coin()));
    true
}

/// ID3D12GraphicsCommandList::SetGraphicsRootSignature on GraphicsCommandList, of random arguments.
fn fuzz_35(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::set_graphics_root_signature(this, o.k60.as_ref().filter(|_| r.coin()));
    true
}

/// ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable on GraphicsCommandList, of random arguments.
fn fuzz_36(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let v1 = {
        let mut choices = Vec::new();
        if let Some(x) = o.d0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.g0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.d2.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.d3.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.k53.as_ref() {
            choices.push(x);
        }
        if choices.is_empty() {
            return false;
        }
        let at = r.below(choices.len());
        choices.swap_remove(at)
    };
    let v2 = direct3d_12::Descriptor {
        heap: v1,
        index: r.value::<u32>(),
    };
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::set_graphics_root_descriptor_table(this, r.value::<u32>(), v2);
    true
}

/// ID3D12GraphicsCommandList::SetComputeRootConstantBufferView on GraphicsCommandList, of random arguments.
fn fuzz_37(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let v1 = {
        let mut choices = Vec::new();
        if let Some(x) = o.b0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.b1.as_ref() {
            choices.push(x);
        }
        if choices.is_empty() {
            return false;
        }
        let at = r.below(choices.len());
        choices.swap_remove(at)
    };
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::set_compute_root_constant_buffer_view(this, r.value::<u32>(), direct3d_12::GpuAddress { resource: v1, offset: u64::try_from(r.below(320)).unwrap_or_default() });
    true
}

/// ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView on GraphicsCommandList, of random arguments.
fn fuzz_38(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let v1 = {
        let mut choices = Vec::new();
        if let Some(x) = o.b0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.b1.as_ref() {
            choices.push(x);
        }
        if choices.is_empty() {
            return false;
        }
        let at = r.below(choices.len());
        choices.swap_remove(at)
    };
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::set_graphics_root_constant_buffer_view(this, r.value::<u32>(), direct3d_12::GpuAddress { resource: v1, offset: u64::try_from(r.below(320)).unwrap_or_default() });
    true
}

/// ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView on GraphicsCommandList, of random arguments.
fn fuzz_39(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let v1 = {
        let mut choices = Vec::new();
        if let Some(x) = o.b0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.b1.as_ref() {
            choices.push(x);
        }
        if choices.is_empty() {
            return false;
        }
        let at = r.below(choices.len());
        choices.swap_remove(at)
    };
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::set_compute_root_unordered_access_view(this, r.value::<u32>(), direct3d_12::GpuAddress { resource: v1, offset: u64::try_from(r.below(320)).unwrap_or_default() });
    true
}

/// ID3D12GraphicsCommandList::IASetIndexBuffer on GraphicsCommandList, of random arguments.
fn fuzz_40(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let v1 = {
        let mut choices = Vec::new();
        if let Some(x) = o.b0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.b1.as_ref() {
            choices.push(x);
        }
        if choices.is_empty() {
            return false;
        }
        let at = r.below(choices.len());
        choices.swap_remove(at)
    };
    let v1_given = r.coin();
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::ia_set_index_buffer(this, Some(&direct3d_12::structures::IndexBufferView { buffer_location: direct3d_12::GpuAddress { resource: v1, offset: u64::try_from(r.below(320)).unwrap_or_default() }, size_in_bytes: r.below(320).try_into().unwrap_or_default(), format: directx_graphics_infrastructure::enumerations::Format(r.value()) }).filter(|_| v1_given));
    true
}

/// ID3D12GraphicsCommandList::IASetVertexBuffers on GraphicsCommandList, of random arguments.
fn fuzz_41(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let v1 = {
        let mut choices = Vec::new();
        if let Some(x) = o.b0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.b1.as_ref() {
            choices.push(x);
        }
        if choices.is_empty() {
            return false;
        }
        let at = r.below(choices.len());
        choices.swap_remove(at)
    };
    let v1_list: Vec<_> = (0..count)
        .map(|_| direct3d_12::structures::VertexBufferView {
            buffer_location: direct3d_12::GpuAddress {
                resource: v1,
                offset: u64::try_from(r.below(320)).unwrap_or_default(),
            },
            size_in_bytes: r.below(320).try_into().unwrap_or_default(),
            stride_in_bytes: r.value::<u32>(),
        })
        .collect();
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::ia_set_vertex_buffers(this, r.value::<u32>(), v1_list.as_slice());
    true
}

/// ID3D12GraphicsCommandList::SOSetTargets on GraphicsCommandList, of random arguments.
fn fuzz_42(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let v1 = {
        let mut choices = Vec::new();
        if let Some(x) = o.b0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.b1.as_ref() {
            choices.push(x);
        }
        if choices.is_empty() {
            return false;
        }
        let at = r.below(choices.len());
        choices.swap_remove(at)
    };
    let v1_list: Vec<_> = (0..count)
        .map(|_| direct3d_12::structures::StreamOutputBufferView {
            buffer_location: Some(direct3d_12::GpuAddress {
                resource: v1,
                offset: u64::try_from(r.below(320)).unwrap_or_default(),
            }),
            size_in_bytes: r.below(320).try_into().unwrap_or_default(),
            buffer_filled_size_location: Some(direct3d_12::GpuAddress {
                resource: v1,
                offset: u64::try_from(r.below(320)).unwrap_or_default(),
            }),
        })
        .collect();
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::so_set_targets(this, r.value::<u32>(), v1_list.as_slice());
    true
}

/// ID3D12GraphicsCommandList::OMSetRenderTargets on GraphicsCommandList, of random arguments.
fn fuzz_43(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let v1 = {
        let mut choices = Vec::new();
        if let Some(x) = o.d0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.g0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.d2.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.d3.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.k53.as_ref() {
            choices.push(x);
        }
        if choices.is_empty() {
            return false;
        }
        let at = r.below(choices.len());
        choices.swap_remove(at)
    };
    let s2: Vec<_> = (0..count)
        .map(|_| direct3d_12::Descriptor {
            heap: v1,
            index: r.value::<u32>(),
        })
        .collect();
    let v3 = {
        let mut choices = Vec::new();
        if let Some(x) = o.d0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.g0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.d2.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.d3.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.k53.as_ref() {
            choices.push(x);
        }
        if choices.is_empty() {
            return false;
        }
        let at = r.below(choices.len());
        choices.swap_remove(at)
    };
    let v4 = if r.coin() {
        Some(direct3d_12::Descriptor {
            heap: v3,
            index: r.value::<u32>(),
        })
    } else {
        None
    };
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::om_set_render_targets(this, s2.as_slice(), v4);
    true
}

/// ID3D12GraphicsCommandList::ClearRenderTargetView on GraphicsCommandList, of random arguments.
fn fuzz_44(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let v1 = {
        let mut choices = Vec::new();
        if let Some(x) = o.d0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.g0.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.d2.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.d3.as_ref() {
            choices.push(x);
        }
        if let Some(x) = o.k53.as_ref() {
            choices.push(x);
        }
        if choices.is_empty() {
            return false;
        }
        let at = r.below(choices.len());
        choices.swap_remove(at)
    };
    let v2 = direct3d_12::Descriptor {
        heap: v1,
        index: r.value::<u32>(),
    };
    let s3: Vec<_> = (0..count)
        .map(|_| component_object_model::structures::Rect {
            left: r.value::<i32>(),
            top: r.value::<i32>(),
            right: r.value::<i32>(),
            bottom: r.value::<i32>(),
        })
        .collect();
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::clear_render_target_view(this, v2, &core::array::from_fn(|_| r.value::<f32>()), s3.as_slice());
    true
}

/// ID3D12GraphicsCommandList::BeginQuery on GraphicsCommandList, of random arguments.
fn fuzz_45(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let Some(v1) = o.k58.as_ref() else {
        return false;
    };
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::begin_query(this, v1, direct3d_12::enumerations::QueryType(r.value()), r.value::<u32>());
    true
}

/// ID3D12GraphicsCommandList::EndQuery on GraphicsCommandList, of random arguments.
fn fuzz_46(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let Some(v1) = o.k58.as_ref() else {
        return false;
    };
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::end_query(this, v1, direct3d_12::enumerations::QueryType(r.value()), r.value::<u32>());
    true
}

/// ID3D12GraphicsCommandList::ResolveQueryData on GraphicsCommandList, of random arguments.
fn fuzz_47(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k56.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let Some(v1) = o.k58.as_ref() else {
        return false;
    };
    let Some(v2) = o.k59.as_ref() else {
        return false;
    };
    let _ = <direct3d_12_direct::SystemGraphicsCommandList<Api> as direct3d_12::GraphicsCommandList>::resolve_query_data(this, v1, direct3d_12::enumerations::QueryType(r.value()), r.value::<u32>(), r.value::<u32>(), v2, r.value::<u64>());
    true
}

/// ID3D12Resource::Map on Resource, of random arguments.
fn fuzz_48(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k59.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let v1 = if r.coin() {
        Some(&direct3d_12::structures::Range {
            begin: r.value::<usize>(),
            end: r.value::<usize>(),
        })
    } else {
        None
    };
    let _ = <direct3d_12_direct::SystemResource<Api> as direct3d_12::Resource>::map(
        this,
        r.value::<u32>(),
        v1,
    );
    true
}

/// ID3D12Resource::Unmap on Resource, of random arguments.
fn fuzz_49(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k59.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let v1 = if r.coin() {
        Some(&direct3d_12::structures::Range {
            begin: r.value::<usize>(),
            end: r.value::<usize>(),
        })
    } else {
        None
    };
    let _ = <direct3d_12_direct::SystemResource<Api> as direct3d_12::Resource>::unmap(
        this,
        r.value::<u32>(),
        v1,
    );
    true
}

/// ID3D12Resource::GetDesc on Resource, of random arguments.
fn fuzz_50(o: &Objects, r: &mut Rng) -> bool {
    let Some(this) = o.k59.as_ref() else {
        return false;
    };
    let count = r.below(SLICE_LENGTHS);
    let _ = <direct3d_12_direct::SystemResource<Api> as direct3d_12::Resource>::get_desc(this);
    true
}

/// D3D12CreateDevice, of random arguments.
fn fuzz_51(o: &Objects, r: &mut Rng) -> bool {
    let count = r.below(SLICE_LENGTHS);
    let _ = <Api as direct3d_12::Direct3D12>::create_device(
        &o.api,
        match r.below(11) {
            0 => o
                .k51
                .as_ref()
                .map(direct3d_12::UnknownRef::CommandAllocator),
            1 => o.k52.as_ref().map(direct3d_12::UnknownRef::CommandQueue),
            2 => o.k53.as_ref().map(direct3d_12::UnknownRef::DescriptorHeap),
            3 => o.k54.as_ref().map(direct3d_12::UnknownRef::Device),
            4 => o.k55.as_ref().map(direct3d_12::UnknownRef::Fence),
            5 => o
                .k56
                .as_ref()
                .map(direct3d_12::UnknownRef::GraphicsCommandList),
            6 => o.k57.as_ref().map(direct3d_12::UnknownRef::PipelineState),
            7 => o.k58.as_ref().map(direct3d_12::UnknownRef::QueryHeap),
            8 => o.k59.as_ref().map(direct3d_12::UnknownRef::Resource),
            9 => o.k60.as_ref().map(direct3d_12::UnknownRef::RootSignature),
            _ => None,
        },
        direct3d_common::enumerations::FeatureLevel(r.value()),
        &component_object_model::structures::Guid {
            data1: r.value::<u32>(),
            data2: r.value::<u16>(),
            data3: r.value::<u16>(),
            data4: core::array::from_fn(|_| r.value::<u8>()),
        },
    );
    true
}

/// Drops each object but those the library's exports made, one time in `one_in`.
fn drop_some(o: &mut Objects, r: &mut Rng, one_in: usize) {
    if r.below(one_in) == 0 {
        o.k0 = None;
    }
    if r.below(one_in) == 0 {
        o.k1 = None;
    }
    if r.below(one_in) == 0 {
        o.d0 = None;
    }
    if r.below(one_in) == 0 {
        o.g0 = None;
    }
    if r.below(one_in) == 0 {
        o.d2 = None;
    }
    if r.below(one_in) == 0 {
        o.d3 = None;
    }
}

/// Every method's fuzzer with the method's place, picked from at random.
const FUZZERS: [(&str, fn(&Objects, &mut Rng) -> bool); 52] = [
    (direct3d_common::names::ID3D_BLOB_GET_BUFFER_SIZE, fuzz_0),
    (
        direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_UNREGISTER_DESTRUCTION_CALLBACK,
        fuzz_1,
    ),
    (direct3d_12::names::ID3D12_COMMAND_ALLOCATOR_RESET, fuzz_2),
    (
        direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
        fuzz_3,
    ),
    (direct3d_12::names::ID3D12_COMMAND_QUEUE_SIGNAL, fuzz_4),
    (direct3d_12::names::ID3D12_DESCRIPTOR_HEAP_GET_DESC, fuzz_5),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
        fuzz_6,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
        fuzz_7,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        fuzz_8,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        fuzz_9,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        fuzz_10,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        fuzz_11,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
        fuzz_12,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
        fuzz_13,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
        fuzz_14,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        fuzz_15,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        fuzz_16,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
        fuzz_17,
    ),
    (direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE, fuzz_18),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        fuzz_19,
    ),
    (direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP, fuzz_20),
    (
        direct3d_12::names::ID3D12_FENCE_GET_COMPLETED_VALUE,
        fuzz_21,
    ),
    (
        direct3d_12::names::ID3D12_FENCE_SET_EVENT_ON_COMPLETION,
        fuzz_22,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLOSE,
        fuzz_23,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESET,
        fuzz_24,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED,
        fuzz_25,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
        fuzz_26,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DISPATCH,
        fuzz_27,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_BUFFER_REGION,
        fuzz_28,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
        fuzz_29,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_PRIMITIVE_TOPOLOGY,
        fuzz_30,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_PIPELINE_STATE,
        fuzz_31,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        fuzz_32,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
        fuzz_33,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_SIGNATURE,
        fuzz_34,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_SIGNATURE,
        fuzz_35,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_DESCRIPTOR_TABLE,
        fuzz_36,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW,
        fuzz_37,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW,
        fuzz_38,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW,
        fuzz_39,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
        fuzz_40,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
        fuzz_41,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
        fuzz_42,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
        fuzz_43,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
        fuzz_44,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_BEGIN_QUERY,
        fuzz_45,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_END_QUERY,
        fuzz_46,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA,
        fuzz_47,
    ),
    (direct3d_12::names::ID3D12_RESOURCE_MAP, fuzz_48),
    (direct3d_12::names::ID3D12_RESOURCE_UNMAP, fuzz_49),
    (direct3d_12::names::ID3D12_RESOURCE_GET_DESC, fuzz_50),
    (direct3d_12::names::D3D12_CREATE_DEVICE, fuzz_51),
];

/// Calls `calls` methods picked at random, each of random arguments; every `REMAKE_EVERY` calls drops some objects and
/// makes them again (`reseed` gives those of valid descriptions the makers cannot make). A call that panics back (the caller's own lie) is counted.
pub fn fuzz(o: &mut Objects, r: &mut Rng, calls: u64, reseed: &dyn Fn(&mut Objects)) -> Fuzzed {
    fuzz_of(o, r, calls, reseed, &|_| true)
}

/// `fuzz`, of the methods `wanted` names only.
pub fn fuzz_of(
    o: &mut Objects,
    r: &mut Rng,
    calls: u64,
    reseed: &dyn Fn(&mut Objects),
    wanted: &dyn Fn(&str) -> bool,
) -> Fuzzed {
    let fuzzers: Vec<_> = FUZZERS.iter().filter(|(place, _)| wanted(place)).collect();
    let mut fuzzed = Fuzzed::default();
    for n in 1..=calls {
        if n % REMAKE_EVERY == 0 {
            drop_some(o, r, DROP_ONE_IN);
            make_all(o);
            reseed(o);
            make_all(o);
            fuzzed.remade += 1;
        }
        let objects = &*o;
        if let Some((_, fuzzer)) = fuzzers.get(r.below(fuzzers.len())) {
            fuzzed.driven.attempt(|| fuzzer(objects, r));
        }
    }
    fuzzed
}

/// How many fuzzed calls between two drops and remakes of objects.
const REMAKE_EVERY: u64 = 4096;

/// One object in this many is dropped at a remake.
const DROP_ONE_IN: usize = 4;

#[cfg(test)]
mod touch_tests {
    use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
    use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;

    use super::touch;

    /// `touch` leaves bytes lent through the glue's bounded view holding its pattern, 0xa5, in all but their last eight,
    /// which hold 0x5a: what it writes past their end the view cuts.
    #[test]
    fn touched_bytes_hold_the_pattern_then_the_last_word() {
        let mut held = [0_u8; 24];
        let mut bytes = wcontainers_component_object_model_direct::BoundedBytes::new(
            wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice::new(
                &mut held,
                &mut MemoryWriter::new(),
            ),
        );
        touch(
            wcontainers_component_object_model::structures::HeldBytesMut {
                bytes: &mut bytes,
                memory_writer: &mut MemoryWriter::new(),
            },
        );
        drop(bytes);
        let mut expected = [0xa5_u8; 24];
        expected[16..].fill(0x5a);
        assert_eq!(held, expected);
    }
}
#[cfg(test)]
mod when_tests {
    use super::{When, due};

    /// `At(n)` names the call `n` alone, `Every(n)` the calls 0, n, 2n and on, and `Every(0)` none; calls count from 0.
    #[test]
    fn a_when_names_exactly_the_calls_its_documentation_says() {
        let named = |when| (0..7).filter(|&n| due(when, n)).collect::<Vec<u64>>();
        assert_eq!(named(When::At(0)), [0]);
        assert_eq!(named(When::At(3)), [3]);
        assert_eq!(named(When::At(9)), Vec::<u64>::new());
        assert_eq!(named(When::Every(1)), [0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(named(When::Every(3)), [0, 3, 6]);
        assert_eq!(named(When::Every(0)), Vec::<u64>::new());
    }
}
