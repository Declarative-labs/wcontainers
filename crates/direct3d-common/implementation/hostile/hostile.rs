//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The hostile implementation (src/glue_hostile.rs) of direct3d-common's traits, for tests only: every call is logged by its place, with the values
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
#[path = "../../../direct3d-12/implementation/direct/data.rs"]
mod data_direct3d_12;
#[path = "../../../directx-graphics-infrastructure/implementation/direct/data.rs"]
mod data_directx_graphics_infrastructure;

use wcontainers_component_object_model as component_object_model;
use wcontainers_direct3d_common as direct3d_common;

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

/// Counts nothing: no entry of the API's has an out-pointer the C caller's null sweep reads a count for.
fn count_asked() {}

/// A recorded object of the kind `Blob`.
pub struct HostileBlob<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> HostileBlob<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> HostileBlob<A> {
        HostileBlob {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for HostileBlob<A> {
    fn clone(&self) -> HostileBlob<A> {
        never_asked(CLONE_NAME)
    }
}

impl<A> PartialEq for HostileBlob<A> {
    fn eq(&self, other: &HostileBlob<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for HostileBlob<A> {}

impl<A> Hash for HostileBlob<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for HostileBlob<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("HostileBlob")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `DestructionNotifier`.
pub struct HostileDestructionNotifier<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> HostileDestructionNotifier<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> HostileDestructionNotifier<A> {
        HostileDestructionNotifier {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for HostileDestructionNotifier<A> {
    fn clone(&self) -> HostileDestructionNotifier<A> {
        never_asked(CLONE_NAME)
    }
}

impl<A> PartialEq for HostileDestructionNotifier<A> {
    fn eq(&self, other: &HostileDestructionNotifier<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for HostileDestructionNotifier<A> {}

impl<A> Hash for HostileDestructionNotifier<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for HostileDestructionNotifier<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("HostileDestructionNotifier")
            .field(&self.live.0)
            .finish()
    }
}

/// An API value whose objects are this hostile implementation's.
pub trait Hostile:
    direct3d_common::Direct3DCommon<
        Blob = HostileBlob<Self>,
        DestructionNotifier = HostileDestructionNotifier<Self>,
    >
{
}

impl<A: Hostile> direct3d_common::Blob for HostileBlob<A> {
    fn get_buffer_pointer(&self) -> u8 {
        record(called(direct3d_common::names::ID3D_BLOB_GET_BUFFER_POINTER));
        Default::default()
    }
    fn get_buffer_size(&self) -> usize {
        record(called(direct3d_common::names::ID3D_BLOB_GET_BUFFER_SIZE));
        if noting() {
            chose(
                direct3d_common::names::ID3D_BLOB_GET_BUFFER_SIZE,
                "",
                CALLED,
            );
        }
        Default::default()
    }
}

impl<A: Hostile> direct3d_common::DestructionNotifier for HostileDestructionNotifier<A> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let _ = &callback_fn;
        let _ = &data;
        record(called(
            direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_REGISTER_DESTRUCTION_CALLBACK,
        ));
        touch(data);
        Err(E_NOTIMPL)
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &callback_id;
        record(format!(
            "{}(callback_id={:?})",
            direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_UNREGISTER_DESTRUCTION_CALLBACK,
            callback_id
        ));
        if noting() {
            chose(
                direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_UNREGISTER_DESTRUCTION_CALLBACK,
                "",
                CALLED,
            );
            chose(
                direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_UNREGISTER_DESTRUCTION_CALLBACK,
                "callback_id",
                number(&callback_id.to_string()),
            );
        }
        Ok(())
    }
}

/// The hostile implementation's library: `Direct3DCommon` and every API it extends.
#[derive(Clone, Copy, Debug, Default)]
pub struct HostileLibrary;

impl direct3d_common::Direct3DCommon for HostileLibrary {
    type Blob = HostileBlob<Self>;
    type DestructionNotifier = HostileDestructionNotifier<Self>;
}

impl Hostile for HostileLibrary {}

/// Each list that can hold objects, taken by a method of this API the calling glue calls through to the implementation
/// (not refused by its form, not pinned), by its place, with each path an object in it is held at (`ELEMENT`, or a field
/// of the element from it down, a union's member as `field.Member.`): a fuzz shows objects reach the implementation at
/// exactly these (`object_paths_reached`).
pub const OBJECT_PATHS: [(&str, &str); 0] = [];

/// Each part of the arguments of a method the calling glue calls through, by its method's place and its path from the
/// argument's name down, with every choice it has: this API has no library to load, so no fuzz of this
/// crate's shows that they reach an implementation.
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
        direct3d_common::names::ID3D_BLOB_GET_BUFFER_SIZE,
        "",
        &[CALLED],
    ),
    (
        direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_UNREGISTER_DESTRUCTION_CALLBACK,
        "",
        &[CALLED],
    ),
    (
        direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_UNREGISTER_DESTRUCTION_CALLBACK,
        "callback_id",
        &[ZERO, ANOTHER_NUMBER],
    ),
];

/// Each choice of an argument no call through both glues hands the implementation (src/api.rs `NEVER_CROSSES`, a pin's
/// refusal): a fuzz shows it never reaches the implementation.
pub const NEVER_CROSSING: &[Choice] = &[];

/// The methods a row answers for the system, and the argument it answers with (src/api.rs).
pub const ANSWERED: &[(&str, &str)] = &[("ID3D11Multithread::SetMultithreadProtected", "true")];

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
