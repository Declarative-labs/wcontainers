//! The hostile implementation set, for tests only: `implementation/hostile`.
//!
//! For every safe trait src/trust.rs lists, an implementation that lies in each way: the API's traits (every method may
//! panic, re-enter the glue or never return at a chosen call), the objects' `Drop` (the same), their `Clone` (it
//! panics: the glue never asks it), their `PartialEq` and `Hash` (answered by the object's identity; in the crate
//! carrying the lies tests, also the three ways, equal always and one hash for all), the bytes Map lends (lengths that
//! change on every call, other bytes on every read, more bytes than the length, and the two ways that do not unwind),
//! and the caller's bytes (`LyingBytes`, the same lies on the calling glue's side). A generated driver calls every
//! method the calling glue carries, of every kind of object it can make, through both glues (`served`): the hostile
//! tests run it under each lie.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use super::{ATOMIC_INVARIANT_DEPENDENCY, GLUED, MEMORY_WRITE_LOGS_DEPENDENCY, Part, Writer, direct_alias, snake};
use crate::api::Exception;
use crate::emit::{DEV_DEPENDENCIES, HELD_BYTES_TYPE, alias, package};
use crate::names::{self, LINE_BREAK, NAME_LIST_SEPARATOR, PATH_SEPARATOR, REFERENCE_OF_EVERY_KIND, REFERENCE_SUFFIX, WORD_SEPARATOR};
use crate::rust_types::{self, API_ITSELF, API_OF_AN_OBJECT, BLOCK_CLOSE, BLOCK_OPEN, DEFAULT_VALUE, GENERIC_CLOSE, GENERIC_OPEN, GROUP_CLOSE, GROUP_OPEN, INDENT, LENGTH_SEPARATOR, LIST_CLOSE, LIST_OPEN, LIST_START, NONE_TEXT, OPTION_START, PUBLIC_STRUCT, REFERENCE, RESULT_START, SLICE_START, STATEMENT_END, STRUCTURES_MODULE, TYPE_SEPARATOR, UNIT, VOLATILE_BYTES};
use crate::tree::{DIRECT_FOLDER, HOSTILE_FOLDER, IMPLEMENTATIONS_FOLDER, MANIFEST_FILE, RECORDER_FOLDER, TESTS_FOLDER};

/// A call of the conformance suite's limit drive.
///
/// Its label, the method's place, the lines it needs, the call, the limit's number (src/glue.rs `MOST_ELEMENTS` or
/// `MOST_BYTES`, or a header's range, src/api.rs `CountRange`), the answer a glue's refusal gives, and whether the
/// implementation is asked how many first.
type LimitCall = (String, String, String, String, u64, Option<String>, bool);

/// A structure of structures.rs being read: its path, its fields (name and type), and whether it is a C union.
type ListBeingRead = (String, Vec<(String, String)>, bool);

/// Returns the crate alias of an API's hostile implementation.
fn hostile_alias(folder: &str) -> String {
    format!("{}_hostile", names::crate_name(folder))
}

/// The lies, their counters and the gate a blocked call waits at, the same in every hostile crate.
pub(super) const HOSTILE_BASE: &str = r#"use core::hash::{Hash, Hasher};
use core::marker::PhantomData;
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::collections::BTreeMap;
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
static COUNTS: [AtomicU64; 4] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];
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
    COUNTS.iter().for_each(|count| count.store(0, Ordering::SeqCst));
    BYTES_COUNT.store(0, Ordering::SeqCst);
    TOLD.store(0, Ordering::SeqCst);
    set_blocking(lies.iter().any(|lie| lie.way == Way::Block) || bytes.is_some_and(|lie| lie.way == BytesWay::Block));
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
    let reentry = REENTRY.lock().unwrap_or_else(PoisonError::into_inner).clone();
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
    let hit = PLAN.lock().unwrap_or_else(PoisonError::into_inner).iter().copied().find(|lie| lie.site == site && due(lie.when, n));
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
    let Some(lie) = planned.filter(|lie| due(lie.when, n)) else { return };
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
    REACHED.lock().unwrap_or_else(PoisonError::into_inner).get(place).copied().unwrap_or(0)
}

/// How many objects in lists reached the implementation, by place (`Interface::Method`).
static OBJECTS: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());

/// Returns how many objects the lists passed to `place` held when they reached the implementation: each object an element
/// or a field of an element holds, none for an element or a field left out.
pub fn objects_reached(place: &str) -> u64 {
    OBJECTS.lock().unwrap_or_else(PoisonError::into_inner).get(place).copied().unwrap_or(0)
}

/// An object's kind and identity as a list's text shows it: `#`, the kind, `@`, the identity.
#[allow(dead_code, reason = "a hostile implementation whose methods take no list of objects names none")]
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
    OBJECTS_AT.lock().unwrap_or_else(PoisonError::into_inner).get(&(place.to_string(), path.to_string())).copied().unwrap_or(0)
}

/// Every place and path at which objects in lists reached the implementation (each counted at least once), in order: a fuzz
/// shows this is exactly `OBJECT_PATHS`, so no list place or path is reached that the list leaves out.
pub fn object_paths_reached() -> Vec<(String, String)> {
    OBJECTS_AT.lock().unwrap_or_else(PoisonError::into_inner).keys().cloned().collect()
}

/// An object held by a field of a list's element, as the list's text shows it: `named`'s text, `~`, the field's path.
#[allow(dead_code, reason = "a hostile implementation whose methods take no list of structures holding objects names none")]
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
            let token: String = after.chars().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '@' | '.' | '~')).collect();
            token.split_once('~').map_or_else(|| ELEMENT.to_string(), |(_, path)| path.to_string())
        })
        .collect()
}

/// Notes the objects of a list passed to `place` that reached the implementation, from `shown`, its text: each object
/// named in it (`named` or `named_at`, which alone write `#`), by the path it is held at; `none` (an object left out)
/// counts none.
pub fn record_objects(place: &str, shown: &str) {
    let paths = paths_named(shown);
    *OBJECTS.lock().unwrap_or_else(PoisonError::into_inner).entry(place.to_string()).or_default() += u64::try_from(paths.len()).unwrap_or(u64::MAX);
    let mut at = OBJECTS_AT.lock().unwrap_or_else(PoisonError::into_inner);
    for path in paths {
        *at.entry((place.to_string(), path)).or_default() += 1;
    }
}

#[cfg(test)]
#[test]
fn a_list_counts_each_object_named_in_it_and_none_left_out() {
    let shown = format!("{:?}", ["none".to_string(), named("api::Kind", 7), "none".to_string(), named("api::Other", 12)]);
    record_objects("a list of four, two left out", &shown);
    record_objects("a list of four, two left out", &format!("{:?}", ["none".to_string()]));
    assert_eq!(objects_reached("a list of four, two left out"), 2);
    assert_eq!(objects_reached_at("a list of four, two left out", ELEMENT), 2);
    assert_eq!(objects_reached("a place no list reached"), 0);
}

#[cfg(test)]
#[test]
fn a_list_of_structures_counts_each_object_by_the_field_holding_it() {
    let first = format!("Barrier {{ which: Pair(Both {{ before: {}, after: none }}) }}", named_at("which.Pair.before", "api::Kind", 3));
    let second = format!("Barrier {{ which: Pair(Both {{ before: {}, after: {} }}) }}", named_at("which.Pair.before", "api::Kind", 4), named_at("which.Pair.after", "api::Kind", 5));
    let third = format!("Barrier {{ which: One(Single {{ object: {} }}) }}", named_at("which.One.object", "api::Kind", 6));
    record_objects("a list of three structures", &format!("{:?}", [first, second, third, "none".to_string()]));
    assert_eq!(objects_reached("a list of three structures"), 4);
    assert_eq!(objects_reached_at("a list of three structures", "which.Pair.before"), 2);
    assert_eq!(objects_reached_at("a list of three structures", "which.Pair.after"), 1);
    assert_eq!(objects_reached_at("a list of three structures", "which.One.object"), 1);
    assert_eq!(objects_reached_at("a list of three structures", ELEMENT), 0);
    assert_eq!(objects_reached_at("a list of three structures", "which.One"), 0);
    let reached: Vec<(String, String)> = object_paths_reached().into_iter().filter(|(place, _)| place == "a list of three structures").collect();
    let want = [("a list of three structures", "which.One.object"), ("a list of three structures", "which.Pair.after"), ("a list of three structures", "which.Pair.before")];
    assert_eq!(reached, want.map(|(place, path)| (place.to_string(), path.to_string())));
}

/// The last call of each place that reached the implementation, with the values passed by value.
static LAST: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

/// Returns the last call of `place` that reached the implementation, with the values it passed by value (empty: none).
pub fn last_call(place: &str) -> String {
    LAST.lock().unwrap_or_else(PoisonError::into_inner).get(place).cloned().unwrap_or_default()
}

/// Calls that reached the implementation whose arguments were not those a row answers with, by place.
static REACHED_OTHERWISE: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());

/// Returns how many calls of `place` reached the implementation with arguments other than `=value`.
pub fn reached_otherwise(place: &str) -> u64 {
    REACHED_OTHERWISE.lock().unwrap_or_else(PoisonError::into_inner).get(place).copied().unwrap_or(0)
}

/// A call of a method of the API's traits.
fn record(call: String) {
    let place = call.split('(').next().unwrap_or("").to_string();
    if let Some((_, value)) = ANSWERED.iter().find(|(answered, _)| *answered == place)
        && !call.contains(&format!("={value}"))
    {
        *REACHED_OTHERWISE.lock().unwrap_or_else(PoisonError::into_inner).entry(place.clone()).or_default() += 1;
    }
    count_asked();
    *REACHED.lock().unwrap_or_else(PoisonError::into_inner).entry(place.clone()).or_default() += 1;
    LAST.lock().unwrap_or_else(PoisonError::into_inner).insert(place, call.clone());
    lie(Site::Method, &call);
}

/// The log line of a call passing no value by value: its place, then an empty list.
#[allow(dead_code, reason = "a hostile crate whose every method passes a value by value writes none")]
fn called(place: &str) -> String {
    format!("{place}()")
}

/// Uses every byte lent and breaks the owner's requirement on purpose, as code nothing verifies may: writes as many as
/// the length says and one past it, reads them back, and the last word and the word past the end by value. The glue's
/// view must cut every request past the end.
fn touch(held: wcontainers_component_object_model::structures::HeldBytesMut<'_, impl wcontainers_volatile_bytes::VolatileBytesMut>) {
    let wcontainers_component_object_model::structures::HeldBytesMut { bytes, memory_writer } = held;
    let length = usize::try_from(bytes.len()).unwrap_or(usize::MAX).min(1 << 24);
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
    match usize::try_from(turn % lies).ok().and_then(|at| at.checked_sub(1)).and_then(|at| LYING_LENGTHS.get(at)) {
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
        LyingBytes { lengths: lengths.to_vec(), way: None, asked: AtomicU64::new(0) }
    }

    /// Bytes of a steady length that lie `way` at the call `at` of any of their methods.
    pub fn lying(way: BytesWay, at: u64) -> LyingBytes {
        LyingBytes { lengths: vec![64], way: Some((way, at)), asked: AtomicU64::new(0) }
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

    fn read_array_at<const LENGTH: usize>(&self, _memory_writer: &mut MemoryWriter, offset: u64) -> [u8; LENGTH] {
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
    fn write_array_at<const LENGTH: usize>(&mut self, _memory_writer: &mut MemoryWriter, offset: u64, bytes: [u8; LENGTH]) {
        let _ = (offset, bytes);
        let _ = self.call();
    }

    fn write_at(&mut self, _memory_writer: &mut MemoryWriter, offset: u64, bytes: &[u8]) {
        let _ = (offset, bytes);
        let _ = self.call();
    }

    /// Copies nothing.
    fn copy_from(&mut self, _memory_writer: &mut MemoryWriter, _offset: u64, _source: &Self, _source_offset: u64, _length: usize) {}
}
"#;

/// The tests of when a lie is told, last in every hostile crate (a test module goes after every item).
const HOSTILE_WHEN_TESTS: &str = r#"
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
        let mut bytes = wcontainers_component_object_model_direct::BoundedBytes::new(wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice::new(&mut held, &mut MemoryWriter::new()));
        touch(wcontainers_component_object_model::structures::HeldBytesMut { bytes: &mut bytes, memory_writer: &mut MemoryWriter::new() });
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
"#;

/// The bytes the hostile implementation lends for a Map.
///
/// A length that changes on every call, other bytes on every read, the plan's lie of bytes (`plan_bytes`), and the
/// plan's lie at `Drop` when they drop. The count of calls of the API's methods asked of the implementation on each
/// thread, in a crate whose API has an entry the C caller's null sweep reads it for (src/glue_c_caller.rs
/// `asked_apis`).
pub(super) const HOSTILE_ASKED: &str = r#"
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
"#;

/// The same, in a crate whose count nobody reads: none kept.
pub(super) const HOSTILE_NOT_ASKED: &str = r#"
/// Counts nothing: no entry of the API's has an out-pointer the C caller's null sweep reads a count for.
fn count_asked() {}
"#;

/// Returns whether the hostile crate of the API in `folder` carries the lies tests (tests/lies.rs).
///
/// Only that crate's objects lie in their `PartialEq` and `Hash` (HOSTILE_IDENTITY), whose every branch those tests
/// reach; every other hostile crate's objects answer the truth.
pub(super) fn lies_tested(folder: &str) -> bool {
    folder == crate::api::DIRECT3D_11.folder
}

/// The lies of the objects' `PartialEq` and `Hash`, in the crate whose tests tell them (`lies_tested`).
pub(super) const HOSTILE_IDENTITY: &str = r#"
/// Whether an object's `PartialEq` answers equal always (else the truth), and whether its `Hash` hashes every object
/// alike.
static EQUAL_ALWAYS: AtomicBool = AtomicBool::new(false);
static HASH_ALIKE: AtomicBool = AtomicBool::new(false);

/// Sets whether an object's `PartialEq` answers equal always (else the truth) and whether its `Hash` hashes every object
/// alike.
pub fn identity_lies(equal_always: bool, hash_alike: bool) {
    EQUAL_ALWAYS.store(equal_always, Ordering::SeqCst);
    HASH_ALIKE.store(hash_alike, Ordering::SeqCst);
}

/// An object's `PartialEq`, as the plan and `identity_lies` say: `same` is the truth.
fn identity_eq(same: bool) -> bool {
    lie(Site::Equal, "PartialEq::eq");
    EQUAL_ALWAYS.load(Ordering::SeqCst) || same
}

/// An object's `Hash`, as the plan and `identity_lies` say: `identity` is the object's own.
fn identity_hash<H: Hasher>(identity: u64, state: &mut H) {
    lie(Site::Hash, "Hash::hash");
    if !HASH_ALIKE.load(Ordering::SeqCst) {
        identity.hash(state);
    }
}
"#;

pub(super) const HOSTILE_BYTES: &str = r#"
/// Bytes the hostile implementation lends for a Map.
#[derive(Debug)]
pub struct RecordedBytes(Arc<Mutex<Vec<u8>>>);

impl RecordedBytes {
    /// New bytes, of the length every Map lends, whose answers lie.
    pub fn new() -> RecordedBytes {
        RecordedBytes(Arc::new(Mutex::new(vec![0; MAPPED_LENGTH])))
    }
}

impl Default for RecordedBytes {
    fn default() -> RecordedBytes {
        RecordedBytes::new()
    }
}

impl wcontainers_volatile_bytes::VolatileBytes for RecordedBytes {
    type MemoryWriter = MemoryWriter;

    fn len(&self) -> u64 {
        lie_in_bytes();
        lying_length(MAPPED_LENGTH as u64)
    }

    fn read_array_at<const LENGTH: usize>(&self, _memory_writer: &mut MemoryWriter, offset: u64) -> [u8; LENGTH] {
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
impl wcontainers_volatile_bytes::VolatileBytesMut for RecordedBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, _memory_writer: &mut MemoryWriter, offset: u64, bytes: [u8; LENGTH]) {
        let _ = (offset, bytes);
        lie_in_bytes();
    }

    fn write_at(&mut self, _memory_writer: &mut MemoryWriter, offset: u64, bytes: &[u8]) {
        let _ = (offset, bytes);
        lie_in_bytes();
    }

    /// Copies nothing.
    fn copy_from(&mut self, _memory_writer: &mut MemoryWriter, _offset: u64, _source: &Self, _source_offset: u64, _length: usize) {}
}

impl Drop for RecordedBytes {
    fn drop(&mut self) {
        lie(Site::Drop, "Mapped::drop");
    }
}
"#;

/// The driver's bookkeeping, the same in every hostile crate that drives.
const DRIVER_BASE: &str = r#"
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
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(make)).ok().flatten()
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
        (0..count.div_ceil(size_of::<u32>())).flat_map(|_| self.value::<u32>().to_le_bytes()).take(count).collect()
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
    let lengths: Vec<u64> = (0..1 + rng.below(3)).map(|_| [0, 1, 4, 8, 16, 64, 256, 4096, 1 << 20, u64::MAX][rng.below(10)]).collect();
    LyingBytes::lengths(&lengths)
}

/// What a fuzzing run did.
#[derive(Clone, Copy, Debug, Default)]
pub struct Fuzzed {
    pub driven: Driven,
    pub remade: usize,
}
"#;

/// What a type of a trait signature is, for the driver.
enum Shape {
    /// An object of a kind, by its index; `by_ref` when the type is a reference.
    Object { kind: usize, by_ref: bool },
    /// A `<Interface>Ref` enum: its path and the kinds of its variants.
    Ref { path: String, kinds: Vec<usize> },
    /// An `UnknownObject` of an API: its path and its kinds.
    Unknown { path: String, kinds: Vec<usize> },
    /// An associated type of the API value that is no kind (a bound object): the driver makes none.
    Unmakeable,
    Other,
}

/// Returns the field of the suite's and the driver's objects holding a heap of type `heap_type`: `d{type}`, or `g{type}` shader visible.
fn heap_field(heap_type: i32, visible: bool) -> String {
    format!("{}{heap_type}", if visible { "g" } else { "d" })
}

impl Writer<'_, '_> {
    /// Returns the heaps the descriptor line's methods of API `api` take (src/api.rs `DescriptorOf`), each once, in order, as (type, shader visible).
    ///
    /// The suite and the driver hold a heap of each (`heap_field`).
    fn descriptor_heap_types(&self, api: usize) -> Vec<(i32, bool)> {
        if self.descriptor_kinds(api).is_none() {
            return Vec::new();
        }
        let types: BTreeSet<(i32, bool)> = self.g.exceptions().filter_map(|e| match e {
            Exception::DescriptorOf { heap_type, gpu, .. } => Some((*heap_type, *gpu)),
            _ => None,
        }).collect();
        types.into_iter().collect()
    }

    /// Returns the heap (type, shader visible) argument `name` of `place` takes, if it is a descriptor (the descriptor line).
    ///
    /// A GPU descriptor's is shader visible.
    fn descriptor_argument_type(&self, place: &str, name: &str) -> Option<(i32, bool)> {
        self.g.exceptions().find_map(|e| match e {
            Exception::DescriptorOf { method, param, heap_type, gpu, .. } if *method == place && crate::names::value_name(param) == name => Some((*heap_type, *gpu)),
            _ => None,
        })
    }

    /// Returns the fields of an `Objects` that hold a heap of each type the methods of API `api` take.
    ///
    /// They are the descriptor line's methods, and `heap_type` names the heap kind's type.
    fn descriptor_heap_fields(&self, api: usize, heap_type: &dyn Fn(usize) -> String) -> (String, String) {
        let Some((_, heap_kind)) = self.descriptor_kinds(api) else { return (String::new(), String::new()) };
        let mut fields = String::new();
        let mut empty = String::new();
        for (t, visible) in self.descriptor_heap_types(api) {
            let (field, what) = (heap_field(t, visible), if visible { " (shader visible: a GPU descriptor's)" } else { "" });
            let _ = writeln!(fields, "    /// A descriptor heap of type {t}{what}, for the descriptors of that type the methods take.\n    pub {field}: Option<{}>,", heap_type(heap_kind));
            let _ = writeln!(empty, "            {field}: None,");
        }
        (fields, empty)
    }

    /// Returns the lines of a `make_all` that make a heap of each type the descriptor line's methods of API `api` take.
    ///
    /// By the line's making method on the device held, a description of two descriptors of that type (src/api.rs
    /// `SUITE_HEAP`).
    fn descriptor_heaps_made(&self, api: usize) -> String {
        let Some((device_kind, heap_kind)) = self.descriptor_kinds(api) else { return String::new() };
        let Some(Exception::Descriptors { made_by, device, .. }) = self.g.descriptors_line() else { return String::new() };
        let Some(device_key) = self.g.interface_api.keys().find(|k| k.1 == *device).cloned() else { return String::new() };
        let method = crate::names::escaped(snake(made_by.split(PATH_SEPARATOR).nth(1).unwrap_or_default()));
        let heap_iid = self.iid(&self.g.kinds[heap_kind].newest);
        let made = format!("{}::UnknownObject::{}(heap)", alias(self.g.apis[api]), self.g.kinds[heap_kind].name);
        let mut text = String::from("    // The descriptor line's heaps (src/api.rs): one of each type its methods take.\n");
        for (t, visible) in self.descriptor_heap_types(api) {
            let field = heap_field(t, visible);
            let form = if visible { crate::api::SUITE_VISIBLE_HEAP } else { crate::api::SUITE_HEAP };
            let desc = form.replace("{}", &self.g.heap_type_constant(t).unwrap_or_else(|| format!("direct3d_12::enumerations::DescriptorHeapType({t})")));
            let _ = writeln!(text, "    if o.{field}.is_none()\n        && let Some(device) = o.k{device_kind}.as_ref()\n    {{\n        let made = made(|| {}::{method}(device, {desc}, &{heap_iid}).ok());\n        o.{field} = match made {{ Some({made}) => Some(heap), _ => None }};\n    }}", self.trait_path(&device_key));
        }
        text
    }

    /// Returns the lines of a `make_all` that make again an object of each kind whose methods take descriptors.
    ///
    /// A method of the device held makes each (but the device): only the device that made such an object is the one its
    /// descriptors' heaps must be of, and an object another way made (an export asked for its interface) has none.
    ///
    /// The first of the device's makers of the kind that answers one; the object held is kept when none does.
    fn descriptor_users_made(&self, api: usize, makers: &[Maker]) -> String {
        let Some((device_kind, _)) = self.descriptor_kinds(api) else { return String::new() };
        let Some(Exception::Descriptors { device, .. }) = self.g.descriptors_line() else { return String::new() };
        let heap_kind = self.descriptor_kinds(api).map(|(_, heap)| heap);
        let users: BTreeSet<usize> = self.descriptor_device_kinds(api).into_iter().filter(|&kind| kind != device_kind && Some(kind) != heap_kind).collect();
        let mut text = String::new();
        for kind in users {
            let of_device: Vec<&Maker> = makers.iter().filter(|maker| maker.place.starts_with(&format!("{device}::")) && matches!(maker.stores.as_slice(), [(k, _)] if *k == kind)).collect();
            if of_device.is_empty() {
                continue;
            }
            let _ = writeln!(text, "    // A {} made by the device (the descriptor line): the first of the device's makers that answers one.\n    let mut remade = false;", self.g.kinds[kind].name);
            for maker in of_device {
                let [(_, var)] = maker.stores.as_slice() else { continue };
                let answer = if maker.fallible { "answer.ok()" } else { "Some(answer)" };
                let _ = writeln!(text, "    // {}\n    if !remade {{\n        let answer = {{\n            let o = &*o;\n            made(|| {{\n{}        let answer = {};\n        {answer}\n            }})\n        }};\n        if let Some({}) = answer {{\n            o.k{kind} = Some({var});\n            remade = true;\n        }}\n    }}", maker.place, maker.prelude, maker.call, maker.pattern);
            }
            let _ = writeln!(text, "    let _ = remade;");
        }
        text
    }

    /// Returns the fields `buffers` of an `Objects`, which hold the buffers whose GPU addresses the calls pass.
    ///
    /// Each is of the type `resource_type` names for the resource kind (the GPU address line); their empty values come
    /// with them.
    fn address_buffer_fields(&self, api: usize, buffers: &[&str], resource_type: &dyn Fn(usize) -> String) -> (String, String) {
        let Some((_, resource_kind)) = self.address_kinds(api) else { return (String::new(), String::new()) };
        let ty = resource_type(resource_kind);
        let fields = buffers.iter().map(|buffer| format!("    /// A buffer (src/api.rs `SUITE_BUFFER`), whose GPU addresses the methods taking them are passed.\n    pub {buffer}: Option<{ty}>,\n")).collect();
        (fields, buffers.iter().map(|buffer| format!("            {buffer}: None,\n")).collect())
    }

    /// Returns the lines of a `make_all` that make the buffers `buffers` whose GPU addresses the calls pass.
    ///
    /// Each by the line's making method on the device held, with src/api.rs `SUITE_BUFFER` and no clear value (a buffer
    /// has none).
    fn address_buffers_made(&self, api: usize, buffers: &[&str]) -> String {
        let Some((device_kind, resource_kind)) = self.address_kinds(api) else { return String::new() };
        let Some(Exception::Addresses { made_by, .. }) = self.g.addresses_line() else { return String::new() };
        let Some(Exception::Descriptors { device, .. }) = self.g.descriptors_line() else { return String::new() };
        let Some(device_key) = self.g.interface_api.keys().find(|k| k.1 == *device).cloned() else { return String::new() };
        let method = crate::names::escaped(snake(made_by.split(PATH_SEPARATOR).nth(1).unwrap_or_default()));
        let iid = self.iid(&self.g.kinds[resource_kind].newest);
        let made = format!("{}::UnknownObject::{}(buffer)", alias(self.g.apis[api]), self.g.kinds[resource_kind].name);
        let one = |buffer: &&str| format!(
            "    // The GPU address line's buffer (src/api.rs `SUITE_BUFFER`).\n    if o.{buffer}.is_none()\n        && let Some(device) = o.k{device_kind}.as_ref()\n    {{\n        let made = made(|| {}::{method}(device, {}, {}, &{iid}).ok());\n        o.{buffer} = match made {{ Some({made}) => Some(buffer), _ => None }};\n    }}\n",
            self.trait_path(&device_key),
            crate::api::SUITE_BUFFER,
            rust_types::NONE_TEXT
        );
        buffers.iter().map(one).collect()
    }

    /// Returns the structure holding GPU addresses whose trait form is the type `path` (without its generic), as the glue codes it.
    fn address_coded(&self, path: &str) -> Option<super::Coded> {
        self.coded.borrow().values().flatten().find(|coded| !coded.addresses.is_empty() && coded.path.trim_end_matches("<u64>") == path).cloned()
    }

    /// Returns an argument holding GPU addresses (the GPU address line) of type `ty`.
    ///
    /// One, a structure holding them (an optional one, or a list of one), each address of `buffer` at the offset
    /// `offset` gives; the size a field states for an address `size`, and every other field what `other` gives for its
    /// type and name.
    ///
    /// None for a type holding no address, or a field `other` cannot make.
    fn address_value(&self, ty: &str, buffer: &str, offset: &mut dyn FnMut(usize) -> String, size: &mut dyn FnMut() -> String, other: &mut dyn FnMut(&str, &str) -> Option<String>) -> Option<String> {
        let api = self.g.address_api()?;
        let address = format!("{}::GpuAddress", alias(self.g.apis[api]));
        let t = ty.trim();
        if !t.contains(&format!("{address}<")) {
            return None;
        }
        if t.starts_with(&format!("{address}<")) {
            return Some(format!("{address} {{ resource: {buffer}, offset: {} }}", offset(0)));
        }
        let (inner, wrap): (&str, &dyn Fn(String) -> String) = if let Some(inner) = t.strip_prefix(OPTION_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
            (inner, &|value| format!("Some(&{value})"))
        } else if let Some(element) = t.strip_prefix(SLICE_START).and_then(|rest| rest.strip_suffix(LIST_CLOSE)) {
            (element, &|value| format!("&[{value}]"))
        } else if t.starts_with(REFERENCE) {
            (t, &|value| format!("&{value}"))
        } else {
            (t, &|value| value)
        };
        let path = inner.trim().trim_start_matches(REFERENCE).split_once(GENERIC_OPEN)?.0.to_string();
        let coded = self.address_coded(&path)?;
        let sized: Vec<String> = coded.addresses.iter().filter_map(|(_, need, ..)| match need {
            crate::api::Need::Field(field) => Some(crate::names::value_name(field)),
            _ => None,
        }).collect();
        let mut fields = Vec::new();
        for field in &coded.fields {
            let value = match coded.addresses.iter().position(|(named, ..)| named == field) {
                Some(at) => {
                    let one = format!("{address} {{ resource: {buffer}, offset: {} }}", offset(at));
                    if coded.addresses[at].2.is_some() { format!("Some({one})") } else { one }
                }
                None if sized.contains(field) => size(),
                None => other(&path, field)?,
            };
            fields.push(format!("{field}: {value}"));
        }
        Some(wrap(format!("{path} {{ {} }}", fields.join(NAME_LIST_SEPARATOR))))
    }

    /// Returns a descriptor argument the suite or the driver passes: index 1 of the heap of the type the method takes, bound in `prelude` (`bind_held`).
    ///
    /// One, an optional one or a list of one, by `ty`.
    fn descriptor_argument(&self, place: &str, name: &str, ty: &str, prelude: &mut String, counter: &mut usize) -> Option<String> {
        let (heap_type, visible) = self.descriptor_argument_type(place, name)?;
        let field = heap_field(heap_type, visible);
        let path = format!("{}::Descriptor", alias(self.g.apis[self.g.descriptor_api()?]));
        *counter += 1;
        let var = format!("v{counter}");
        bind_held(prelude, &var, &format!("o.{field}.as_ref()"));
        let one = format!("{path} {{ heap: {var}, index: 1 }}");
        Some(if ty.starts_with(SLICE_START) { format!("&[{one}]") } else if ty.starts_with(OPTION_START) { format!("Some({one})") } else { one })
    }

    /// Returns a random descriptor argument of the fuzzer, of type `ty` (one, an optional one, or a list of `count`).
    ///
    /// A heap of any type held and a random index; none for a type that is no descriptor.
    fn descriptor_random(&self, ty: &str, scope: &[usize], prelude: &mut String, counter: &mut usize) -> Option<String> {
        let api = self.g.descriptor_api()?;
        let path = format!("{}::Descriptor", alias(self.g.apis[api]));
        if !ty.contains(&format!("{path}<")) {
            return None;
        }
        let types = self.descriptor_heap_types(api);
        let heap_kind = self.descriptor_kinds(api).map(|(_, heap)| heap)?;
        *counter += 1;
        let var = format!("v{counter}");
        let mut pushes: String = types.iter().map(|&(t, visible)| format!(" if let Some(x) = o.{}.as_ref() {{ choices.push(x); }}", heap_field(t, visible))).collect();
        if scope.contains(&heap_kind) {
            pushes.push_str(&format!(" if let Some(x) = o.k{heap_kind}.as_ref() {{ choices.push(x); }}"));
        }
        let _ = writeln!(prelude, "        let {var} = {{ let mut choices = Vec::new();{pushes} if choices.is_empty() {{ return false; }} let at = r.below(choices.len()); choices.swap_remove(at) }};");
        let one = format!("{path} {{ heap: {var}, index: r.value::<u32>() }}");
        if ty.starts_with(SLICE_START) {
            *counter += 1;
            let list = format!("s{counter}");
            let _ = writeln!(prelude, "        let {list}: Vec<_> = (0..count).map(|_| {one}).collect();");
            return Some(format!("{list}.as_slice()"));
        }
        if ty.starts_with(OPTION_START) {
            *counter += 1;
            let optional = format!("v{counter}");
            let _ = writeln!(prelude, "        let {optional} = if r.coin() {{ Some({one}) }} else {{ None }};");
            return Some(optional);
        }
        *counter += 1;
        let single = format!("v{counter}");
        let _ = writeln!(prelude, "        let {single} = {one};");
        Some(single)
    }

    /// Returns the kind an `<A as path::Top>::Name` names, among `scope`.
    fn kind_named(&self, top: &str, name: &str, scope: &[usize]) -> Option<usize> {
        scope.iter().copied().find(|&k| {
            let kind = &self.g.kinds[k];
            kind.name == name && self.g.apis[kind.api].top_trait.is_some_and(|t| format!("{}::{t}", alias(self.g.apis[kind.api])) == top)
        })
    }

    /// Returns what a type of a trait signature is.
    fn shape(&self, ty: &str, scope: &[usize]) -> Shape {
        let by_ref = ty.starts_with(REFERENCE);
        let bare = ty.trim_start_matches(REFERENCE).trim();
        if let Some(rest) = bare.strip_prefix("<Self::Api as ").or_else(|| bare.strip_prefix("<Self as "))
            && let Some((top, name)) = rest.split_once(">::")
        {
            return self.kind_named(top, name, scope).map_or(Shape::Unmakeable, |kind| Shape::Object { kind, by_ref });
        }
        let Some((path, generics)) = bare.split_once(GENERIC_OPEN) else { return Shape::Other };
        if !(generics.starts_with("'_, Self") || generics.starts_with(API_ITSELF)) {
            return Shape::Other;
        }
        let api_of = |path: &str| {
            let prefix = path.rsplit_once(PATH_SEPARATOR).map_or("", |(prefix, _)| prefix);
            self.g.apis.iter().position(|spec| alias(spec) == prefix)
        };
        if path.ends_with("::UnknownObject") || path.ends_with(REFERENCE_OF_EVERY_KIND) {
            let Some(api) = api_of(path) else { return Shape::Other };
            let kinds: Vec<usize> = scope.iter().copied().filter(|&k| self.g.kinds[k].api == api).collect();
            return if path.ends_with("::UnknownObject") { Shape::Unknown { path: path.to_string(), kinds } } else { Shape::Ref { path: path.to_string(), kinds } };
        }
        if path.ends_with(REFERENCE_SUFFIX) {
            let kinds: Vec<usize> = self.g.kinds_deriving(&self.enum_interface(path)).into_iter().filter(|k| scope.contains(k)).collect();
            return Shape::Ref { path: path.to_string(), kinds };
        }
        Shape::Other
    }

    /// Returns the object of kind `kind` a call names.
    ///
    /// The suite's first of that kind, or (the kind named before in the call the suite writes) its second where it has
    /// one.
    fn object_of(&self, kind: usize) -> String {
        let mut seconds = self.seconds.borrow_mut();
        match seconds.as_mut() {
            Some(named) if named.contains(&kind) => format!("o.s{kind}.as_ref().or(o.k{kind}.as_ref())"),
            Some(named) => {
                named.push(kind);
                format!("o.k{kind}.as_ref()")
            }
            None => format!("o.k{kind}.as_ref()"),
        }
    }

    /// Returns the expressions naming the object held of each of `kinds`, if any, as a reference of several kinds (`path`).
    fn held_references(&self, path: &str, kinds: &[usize]) -> Vec<String> {
        kinds.iter().map(|&k| format!("o.k{k}.as_ref().map({path}::{})", self.g.kinds[k].name)).collect()
    }

    /// Returns the arms choosing an object of one of `kinds` for a reference of several kinds (`path`): the first held, in order.
    ///
    /// In a call the suite writes whose earlier arguments named every one of the kinds, a second object of any of them
    /// first, then an object of another kind than the first such reference took (the kinds turned by one).
    fn ref_arms(&self, path: &str, kinds: &[usize]) -> Vec<String> {
        let arm = |object: &str, k: usize| format!("if let Some(x) = {object} {{ Some({path}::{}(x)) }}", self.g.kinds[k].name);
        let mut seconds = self.seconds.borrow_mut();
        match seconds.as_mut() {
            Some(named) if kinds.iter().all(|k| named.contains(k)) => {
                let firsts = kinds.iter().map(|&k| arm(&format!("o.s{k}.as_ref()"), k));
                let turned = kinds.iter().cycle().skip(1).take(kinds.len()).map(|&k| arm(&format!("o.k{k}.as_ref()"), k));
                firsts.chain(turned).collect()
            }
            Some(named) => {
                let new: Vec<usize> = kinds.iter().filter(|&&k| !named.contains(&k)).copied().collect();
                named.extend(new);
                kinds.iter().map(|&k| arm(&format!("o.k{k}.as_ref()"), k)).collect()
            }
            None => kinds.iter().map(|&k| arm(&format!("o.k{k}.as_ref()"), k)).collect(),
        }
    }

    /// Fails generation where a suite argument `name` of `place` holds a C union no salt reaches (`why`): `argument_union_failure`'s message.
    fn fail_argument(&self, place: &str, name: &str, why: &str) -> Option<String> {
        self.failures.borrow_mut().push(argument_union_failure(place, name, why));
        None
    }

    /// Returns a fixed array's (`&[T; N]`) or a list's (`&[T]`) argument (`Some`); none where `t` is neither.
    ///
    /// C passes an array only through a pointer, so a fixed array only by reference.
    ///
    /// A list is one element, as every array the suite passes. Neither binds anything in the call's prelude.
    fn slice_argument(&self, place: &str, name: &str, t: &str, scope: &[usize], codecs: &Codecs) -> Option<Option<String>> {
        // Plain data is a known value (src/glue_hostile.rs `Shapes`): never its type's default where it has another, and
        // of an enumeration a value the glue passes, so that a glue dropping or mixing up an argument is seen.
        if let Some(array) = t.strip_prefix(REFERENCE).filter(|rest| rest.contains(LENGTH_SEPARATOR)) {
            let known = codecs.shapes.known_argument_without_union(array.trim()).unwrap_or_else(|why| self.fail_argument(place, name, &why));
            // (Every fixed array the suite passes has a known value: none is the driver's not making it.)
            return Some(known.map(|value| format!("&{value}")));
        }
        let element = t.strip_prefix(SLICE_START).and_then(|rest| rest.strip_suffix(LIST_CLOSE))?;
        // One element, as every array the suite passes (arrays of one count must have one length): an object the
        // suite holds (or none), or a known value.
        if let Some(object) = element.trim().strip_prefix(OPTION_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
            // The null-element drive: the element none, which C passes as a null pointer ("unbind this slot").
            if self.suite_none.get() {
                return Some(Some("&[None]".to_string()));
            }
            // An element of any other shape is not made: nor is the call.
            return Some(match self.shape(object.trim(), scope) {
                Shape::Object { kind, by_ref: true } => Some(format!("&[{}]", self.object_of(kind))),
                // A reference of several kinds: the first object held of any of them, or none (an expression, so that the
                // limit drive makes each element anew).
                Shape::Ref { path, kinds } => Some(format!("&[{}]", first_held(&self.ref_arms(&path, &kinds)).unwrap_or_else(|| NONE_TEXT.to_string()))),
                _ => None,
            });
        }
        // (An optional element is the case above: no known value here is "None".)
        if let Some(value) = codecs.shapes.known_argument_without_union(element).unwrap_or_else(|why| self.fail_argument(place, name, &why)) {
            return Some(Some(format!("&[{value}]")));
        }
        // (Every other list the suite passes is of structures of objects: none made is the driver's not making it.)
        Some(self.held_value(element, scope, codecs).map(|value| format!("&[{value}]")))
    }

    /// Returns the expression of one argument and the lines that bind what it needs; none when the driver cannot make it.
    ///
    /// Each object it needs is bound by `bind_held`.
    #[allow(clippy::too_many_arguments, reason = "the argument's own parts")]
    fn argument(&self, place: &str, name: &str, ty: &str, scope: &[usize], codecs: &Codecs, prelude: &mut String, counter: &mut usize) -> Option<String> {
        // The limit drive (`suite`): an argument at a glue's limit. A count is `at_u32`; an array is the one element the
        // suite passes, `at` times (none when the suite passes no element); a structure's field pointing at elements is the
        // elements the suite puts there, repeated to `at`.
        // The null drive: an optional list of bytes or values none (C's null: SetPrivateData's "NULL removes the data").
        if self.suite_none.get() && ty.trim().starts_with("Option<&[") && !ty.contains("[Option<") {
            return Some(NONE_TEXT.to_string());
        }
        let limited = self.suite_limit.borrow().iter().find(|(limited, _)| limited == name).map(|(_, how)| how.clone());
        if let Some(super::Limited::Count) = limited {
            return Some("at_u32".to_string());
        }
        if let Some(super::Limited::Value(value)) = limited {
            return Some(value);
        }
        let value = self.plain_argument(place, name, ty, scope, codecs, prelude, counter)?;
        if let Some(how) = limited {
            let (before, after) = if value.starts_with("Some(") { ("Some(", ")") } else { ("", "") };
            if let super::Limited::Field(path) = how {
                let structure = value.strip_prefix(before)?.strip_suffix(after)?.strip_prefix(REFERENCE)?;
                return Some(format!("{before}&{{ let mut limited = {structure}; limited.{path} = limited.{path}.iter().cycle().take(at).cloned().collect(); limited }}{after}"));
            }
            let element = value.strip_prefix(before)?.strip_suffix(after)?.strip_prefix(SLICE_START)?.strip_suffix(LIST_CLOSE)?;
            if !one_element(element) {
                return None;
            }
            return Some(format!("{before}&(0..at).map(|_| {element}).collect::<Vec<_>>()[..]{after}"));
        }
        Some(value)
    }

    /// Returns the expression of one argument as the suite passes it with no limit, and the lines that bind what it needs.
    #[allow(clippy::too_many_arguments, reason = "the argument's own parts")]
    fn plain_argument(&self, place: &str, name: &str, ty: &str, scope: &[usize], codecs: &Codecs, prelude: &mut String, counter: &mut usize) -> Option<String> {
        // A value src/api.rs `SUITE_ARGUMENTS` gives for this argument of this method: valid by the method's documented
        // rules, so that the call reaches the implementation through both glues and is compared.
        if let Some((_, _, value)) = crate::api::SUITE_ARGUMENTS.iter().find(|(at, argument, _)| *at == place && *argument == name) {
            // `@KNOWN@` stands for the type's known value (a structure whose other fields the value sets).
            if value.contains("@KNOWN@") {
                let bare = ty.trim().trim_start_matches(REFERENCE).trim();
                let known = codecs.shapes.known_argument_without_union(bare).unwrap_or_else(|why| self.fail_argument(place, name, &why))?;
                return Some(value.replace("@KNOWN@", &known));
            }
            return Some((*value).to_string());
        }
        let t = ty.trim();
        if let Some(descriptor) = self.descriptor_argument(place, name, t, prelude, counter) {
            return Some(descriptor);
        }
        // GPU addresses (the GPU address line): of the buffer held, each address of a structure 64 bytes past the one before
        // (from 16), each size a structure states 32 bytes, all within the buffer's 256 (src/api.rs `SUITE_BUFFER`); every
        // other field of bytes 7, never its default.
        if self.g.address_api().is_some_and(|api| t.contains(&format!("{}::GpuAddress<", alias(self.g.apis[api])))) {
            *counter += 1;
            let var = format!("v{counter}");
            let mut other = |path: &str, field: &str| codecs.shapes.field_type(path, field).and_then(|ty| codecs.shapes.known_argument_without_union(&ty).unwrap_or_else(|why| self.fail_argument(place, name, &why)));
            let value = self.address_value(t, &var, &mut |at| format!("{}_u64", 16 + 64 * at), &mut || "32".to_string(), &mut other)?;
            bind_held(prelude, &var, "o.b0.as_ref()");
            return Some(value);
        }
        if t.contains(VOLATILE_BYTES) {
            // The first of a call's caller's bytes is the one compared; any other is its own, written and not compared.
            let var = if prelude.contains("let mut lying = bytes();") {
                *counter += 1;
                let var = format!("lying{counter}");
                let _ = writeln!(prelude, "        let mut {var} = bytes();");
                var
            } else {
                prelude.push_str("        let mut lying = bytes();\n");
                "lying".to_string()
            };
            let _ = writeln!(prelude, "        let mut {var}_writer = MemoryWriter::new();");
            let held = format!("{HELD_BYTES_TYPE} {{ bytes: &mut {var}, memory_writer: &mut {var}_writer }}");
            return Some(if t.starts_with(OPTION_START) { format!("Some({held})") } else { held });
        }
        if let Some(inner) = t.strip_prefix(OPTION_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
            // An object the suite holds, or a known value of plain data, so that dropping it on the way is seen.
            let inner = inner.trim();
            match self.shape(inner, scope) {
                Shape::Object { kind, by_ref: true } => return Some(self.object_of(kind)),
                // One of the objects a reference of several kinds may name: the first held, or none.
                Shape::Ref { path, kinds } => {
                    let Some(first) = first_held(&self.ref_arms(&path, &kinds)) else { return Some(NONE_TEXT.to_string()) };
                    *counter += 1;
                    let var = format!("v{counter}");
                    let _ = writeln!(prelude, "        let {var} = {first};");
                    return Some(var);
                }
                _ => {}
            }
            if let Some(data) = inner.strip_prefix(REFERENCE)
                && let Some(value) = codecs.shapes.known_argument(data, super::record::salt_of(name))
            {
                return Some(format!("Some(&{value})"));
            }
            // An array given or not: one element, as every array the suite passes.
            if let Some(value) = self.slice_argument(place, name, inner, scope, codecs).flatten() {
                return Some(format!("Some({value})"));
            }
            return Some(NONE_TEXT.to_string());
        }
        if let Some(value) = self.slice_argument(place, name, t, scope, codecs) {
            return value;
        }
        if t == "&str" {
            return Some("\"known\"".to_string());
        }
        if t == "&CStr" || t.ends_with("::CStr") && t.starts_with(REFERENCE) {
            return Some("c\"known\"".to_string());
        }
        match self.shape(t, scope) {
            Shape::Object { kind, by_ref } => {
                *counter += 1;
                let var = format!("v{counter}");
                let object = self.object_of(kind);
                bind_held(prelude, &var, &object);
                return Some(if by_ref { var } else { format!("{var}.clone()") });
            }
            Shape::Ref { path, kinds } => {
                let first = first_held(&self.ref_arms(&path, &kinds))?;
                *counter += 1;
                let var = format!("v{counter}");
                bind_held(prelude, &var, &format!("({first})"));
                return Some(var);
            }
            Shape::Unknown { .. } | Shape::Unmakeable => return None,
            Shape::Other => {}
        }
        let bare = t.trim_start_matches(REFERENCE).trim();
        let reference = &t[..t.len() - t.trim_start_matches(REFERENCE).len()];
        // (A foreign object has no known value: `Shapes` holds no structure of its private fields.)
        if let Some(value) = codecs.shapes.known_argument(bare, super::record::salt_of(name)) {
            return Some(format!("{reference}{value}"));
        }
        if bare.contains(STRUCTURES_MODULE) {
            if bare.ends_with("::Guid") || codecs.defaults.contains(bare) {
                return Some(format!("{reference}Default::default()"));
            }
            let (module, ident, size) = codecs.decoders.get(bare)?;
            return Some(format!("{reference}{module}::decode_{ident}(&[u8::MIN; {size}])"));
        }
        if bare.contains("Foreign") || bare.contains("impl ") || bare.contains("dyn ") {
            return None;
        }
        Some(format!("{reference}Default::default()"))
    }

    /// Returns a known value of the structure or selected-union enum `ty` that holds objects (src/api.rs `Selected`), made of the objects the suite holds.
    ///
    /// Each object field the held object of its kind (none where the suite holds none), each enum its first variant,
    /// every other field a known value; none for any other type.
    ///
    /// It takes no salt: a field holding a C union (whose known bytes are folded from a salt) fails generation
    /// (`held_union_failure`).
    fn held_value(&self, ty: &str, scope: &[usize], codecs: &Codecs) -> Option<String> {
        let ty = ty.trim();
        let path = ty.split_once(GENERIC_OPEN).map_or(ty, |(path, _)| path).trim();
        if let Some(variants) = codecs.shapes.variants_of(ty) {
            let (variant, member) = variants.first()?;
            return Some(format!("{path}::{variant}({})", self.held_value(member, scope, codecs)?));
        }
        let fields = codecs.shapes.fields_of(ty)?;
        let mut parts = Vec::new();
        for (field, field_type) in &fields {
            let value = if let Some(kind) = self.field_kind(field_type, scope) {
                self.object_of(kind)
            } else if codecs.shapes.variants_of(field_type).is_some() {
                self.held_value(field_type, scope, codecs)?
            } else {
                match codecs.shapes.known_argument_without_union(field_type) {
                    Ok(known) => known?,
                    Err(why) => {
                        self.failures.borrow_mut().push(held_union_failure(ty, &why));
                        return None;
                    }
                }
            };
            parts.push(format!("{field}: {value}"));
        }
        Some(format!("{path} {{ {} }}", parts.join(NAME_LIST_SEPARATOR)))
    }

    /// Returns the kind of an object field of a structure over the API (`Option<&'a <A as path::Top>::Name>`), among `scope`.
    fn field_kind(&self, field_type: &str, scope: &[usize]) -> Option<usize> {
        let object = field_type.trim().strip_prefix(OPTION_START)?.strip_suffix(GENERIC_CLOSE)?;
        let (top, name) = object.strip_prefix("&'a <A as ")?.split_once(">::")?;
        self.kind_named(top, name, scope)
    }

    /// Returns the expression of one random argument, with the lines that bind what it needs (each leaving the call with `false` when an object is missing).
    ///
    /// None when the fuzzer cannot make it.
    ///
    /// Slices of one call share the length `count`.
    fn argument_random(&self, t: &str, scope: &[usize], codecs: &Codecs, prelude: &mut String, counter: &mut usize) -> Option<String> {
        if let Some(descriptor) = self.descriptor_random(t, scope, prelude, counter) {
            return Some(descriptor);
        }
        // GPU addresses (the GPU address line): of one of the buffers held, at random offsets up to past
        // its end, each size a structure states random up to past it, every other field random.
        if let Some(api) = self.g.address_api()
            && t.contains(&format!("{}::GpuAddress<", alias(self.g.apis[api])))
        {
            *counter += 1;
            let var = format!("v{counter}");
            let _ = writeln!(prelude, "        let {var} = {};", chosen_held(&DRIVER_BUFFERS.map(|buffer| format!("o.{buffer}.as_ref()")))?);
            let beyond = crate::api::SUITE_BUFFER_WIDTH + 64;
            let optional = t.strip_prefix(OPTION_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE));
            let element = t.strip_prefix(SLICE_START).and_then(|rest| rest.strip_suffix(LIST_CLOSE));
            let one = optional.or(element).unwrap_or(t);
            let mut fields_prelude = String::new();
            let mut other = |path: &str, field: &str| codecs.shapes.field_type(path, field).and_then(|ty| self.argument_random(&ty, scope, codecs, &mut fields_prelude, counter));
            let value = self.address_value(one, &var, &mut |_| format!("u64::try_from(r.below({beyond})).unwrap_or_default()"), &mut || format!("r.below({beyond}).try_into().unwrap_or_default()"), &mut other);
            prelude.push_str(&fields_prelude);
            let value = value?;
            if optional.is_some() {
                let _ = writeln!(prelude, "        let {var}_given = r.coin();");
                return Some(format!("Some({value}).filter(|_| {var}_given)"));
            }
            if element.is_some() {
                let _ = writeln!(prelude, "        let {var}_list: Vec<_> = (0..count).map(|_| {value}).collect();");
                return Some(format!("{var}_list.as_slice()"));
            }
            return Some(value);
        }
        if t.contains(VOLATILE_BYTES) {
            *counter += 1;
            let var = format!("b{counter}");
            let _ = writeln!(prelude, "        let mut {var} = random_bytes(r);\n        let mut {var}_writer = MemoryWriter::new();");
            let held = format!("{HELD_BYTES_TYPE} {{ bytes: &mut {var}, memory_writer: &mut {var}_writer }}");
            return Some(if t.starts_with(OPTION_START) { format!("if r.coin() {{ Some({held}) }} else {{ None }}") } else { held });
        }
        if let Some(inner) = t.strip_prefix(OPTION_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
            if let Shape::Object { kind, by_ref: true } = self.shape(inner, scope) {
                return Some(format!("o.k{kind}.as_ref().filter(|_| r.coin())"));
            }
            if let Shape::Ref { path, kinds } = self.shape(inner, scope) {
                return random_held(&self.held_references(&path, &kinds));
            }
            let expr = self.argument_random(inner, scope, codecs, prelude, counter)?;
            *counter += 1;
            let var = format!("v{counter}");
            let _ = writeln!(prelude, "        let {var} = if r.coin() {{ Some({expr}) }} else {{ None }};");
            return Some(var);
        }
        // A fixed array: C passes one only through a pointer, so it is only ever by reference here.
        if let Some(element) = t.strip_prefix(REFERENCE).and_then(rust_types::array_element) {
            return self.argument_random(element, scope, codecs, prelude, counter).map(|value| format!("&core::array::from_fn(|_| {value})"));
        }
        if let Some(element) = t.strip_prefix(SLICE_START).and_then(|rest| rest.strip_suffix(LIST_CLOSE)) {
            let value = if let Some(object) = element.strip_prefix(OPTION_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
                match self.shape(object, scope) {
                    Shape::Object { kind, by_ref: true } => format!("o.k{kind}.as_ref().filter(|_| r.coin())"),
                    // A reference of several kinds: an object held of one of them at random, or none.
                    Shape::Ref { path, kinds } => random_held(&self.held_references(&path, &kinds))?,
                    _ => return None,
                }
            } else {
                let mut element_prelude = String::new();
                let expr = self.argument_random(element, scope, codecs, &mut element_prelude, counter)?;
                if !element_prelude.is_empty() || expr.starts_with(REFERENCE) {
                    return None;
                }
                expr
            };
            *counter += 1;
            let var = format!("s{counter}");
            let _ = writeln!(prelude, "        let {var}: Vec<_> = (0..count).map(|_| {value}).collect();");
            return Some(format!("{var}.as_slice()"));
        }
        if t.ends_with("::CStr") {
            return Some("if r.coin() { c\"POSITION\" } else { c\"\" }".to_string());
        }
        match self.shape(t, scope) {
            Shape::Object { kind, by_ref } => {
                *counter += 1;
                let var = format!("v{counter}");
                let _ = writeln!(prelude, "        let Some({var}) = o.k{kind}.as_ref() else {{ return false; }};");
                return Some(if by_ref { var } else { format!("{var}.clone()") });
            }
            Shape::Ref { path, kinds } => {
                let chosen = chosen_held(&self.held_references(&path, &kinds))?;
                *counter += 1;
                let var = format!("v{counter}");
                let _ = writeln!(prelude, "        let {var} = {chosen};");
                return Some(var);
            }
            Shape::Unknown { .. } | Shape::Unmakeable => return None,
            Shape::Other => {}
        }
        let bare = t.trim_start_matches(REFERENCE);
        let reference = &t[..t.len() - t.trim_start_matches(REFERENCE).len()];
        // A structure pointing at memory of its own or holding an object (src/glue.rs `Indirect`): field by field, each list a
        // few random elements, each text one of two, each object the one held or none.
        // The enum of a union whose member a field picks (src/api.rs `Selected`): one variant at random, its member random.
        if let Some(variants) = codecs.shapes.variants_of(bare) {
            let path = bare.split_once(GENERIC_OPEN).map_or(bare, |(path, _)| path);
            let mut arms = Vec::new();
            for (at, (variant, member)) in variants.iter().enumerate() {
                let member = self.argument_random(member, scope, codecs, prelude, counter)?;
                let pattern = if at + 1 == variants.len() { "_".to_string() } else { at.to_string() };
                arms.push(format!("{pattern} => {path}::{variant}({member})"));
            }
            return Some(format!("{reference}match r.below({}) {{ {} }}", variants.len(), arms.join(NAME_LIST_SEPARATOR)));
        }
        // An enumeration, or a handle: one number.
        if codecs.shapes.newtypes.contains(bare) {
            return Some(format!("{reference}{bare}(r.value())"));
        }
        if let Some(fields) = codecs.shapes.fields_of(bare) {
            return self.structure_random(bare, &fields, scope, codecs, counter).map(|made| format!("{reference}{made}"));
        }
        if rust_types::INTEGERS.contains(&bare) || rust_types::FLOATS.contains(&bare) || bare == rust_types::BOOL {
            return Some(format!("{reference}r.value::<{bare}>()"));
        }
        // A C union, read from random bytes; any other type is not made.
        let (module, ident, size) = codecs.decoders.get(bare)?;
        Some(format!("{reference}{module}::decode_{ident}(&r.words({size}))"))
    }

    /// Returns the structure `bare`, of the fields `fields`, made field by field at random.
    ///
    /// Each list a few random elements, each text one of two, each object the one held or none; none where a field
    /// cannot be made in place.
    fn structure_random(&self, bare: &str, fields: &[(String, String)], scope: &[usize], codecs: &Codecs, counter: &mut usize) -> Option<String> {
        // One value made in place: none where it needs a line bound before the call.
        let mut in_place = |ty: &str| {
            let mut prelude = String::new();
            self.argument_random(ty, scope, codecs, &mut prelude, counter).filter(|_| prelude.is_empty())
        };
        let mut parts = Vec::new();
        for (field, field_type) in fields {
            let value = if let Some(element) = field_type.strip_prefix(LIST_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
                format!("(0..r.below(SLICE_LENGTHS)).map(|_| {}).collect()", in_place(element)?)
            } else if let Some(element) = rust_types::array_element(field_type) {
                format!("core::array::from_fn(|_| {})", in_place(element)?)
            } else if field_type == "Option<std::ffi::CString>" {
                // A text that may be null (src/api.rs `Exception::TextOrNull`): one of two, or none.
                "match r.below(3) { 0 => None, 1 => Some(std::ffi::CString::from(c\"POSITION\")), _ => Some(std::ffi::CString::default()) }".to_string()
            } else if field_type.ends_with("CString") {
                "if r.coin() { std::ffi::CString::from(c\"POSITION\") } else { std::ffi::CString::default() }".to_string()
            } else if field_type.starts_with(OPTION_START) {
                format!("o.k{}.as_ref().filter(|_| r.coin())", self.field_kind(field_type, scope)?)
            } else {
                in_place(field_type)?
            };
            parts.push(format!("{field}: {value}"));
        }
        let path = bare.split_once(GENERIC_OPEN).map_or(bare, |(path, _)| path);
        Some(format!("{path} {{ {} }}", parts.join(NAME_LIST_SEPARATOR)))
    }

    /// Returns the kinds in the driver's reach from API `api`: its own and those of the APIs it extends.
    fn driver_scope(&self, api: usize) -> Vec<usize> {
        let apis: BTreeSet<usize> = std::iter::once(api).chain(self.g.supertraits[api].iter().copied()).collect();
        (0..self.g.kinds.len()).filter(|k| apis.contains(&self.g.kinds[*k].api)).collect()
    }

    /// Returns every method the calling glue carries on a kind's objects.
    ///
    /// The interface it is of, its trait path, its slot and the API its signature is rendered for.
    fn kind_methods(&self, kind: usize) -> Vec<(crate::emit::Key, String, usize, &crate::metadata::Method, Option<super::Glued>)> {
        let g = self.g;
        let k = &g.kinds[kind];
        let mut out = Vec::new();
        let mut traits = g.kind_traits(k);
        let saved = self.current.replace(k.api);
        for interface_key in &traits {
            for slot in self.slots(interface_key).into_iter().filter(|slot| self.own_method(slot, interface_key)) {
                out.push((interface_key.clone(), self.trait_path(interface_key), k.api, slot.method, slot.glued));
            }
        }
        let faces = g.face_keys(k);
        for face in &faces {
            let face_api = g.interface_api[face];
            for interface_key in self.chain(face) {
                if traits.contains(&interface_key) {
                    continue;
                }
                traits.push(interface_key.clone());
                self.current.set(face_api);
                for slot in self.slots(face).into_iter().filter(|slot| self.own_method(slot, &interface_key)) {
                    out.push((interface_key.clone(), self.trait_path(&interface_key), face_api, slot.method, slot.glued));
                }
            }
        }
        self.current.set(saved);
        out
    }

    /// Returns the lines of one call of the driver, a maker or the suite that bind its receiver and arguments, and the call.
    ///
    /// The receiver is `this`, of kind `bind`, bound as every object the call needs is (`bind_held`). None when an
    /// argument cannot be made.
    fn driven_call(&self, call: &DrivenCall<'_>, codecs: &Codecs) -> Option<(String, String)> {
        let DrivenCall { place, bind, trait_path, rust_name, inputs, scope, riid } = *call;
        // An interface id names one of the call's arguments: one that names none is the generator's mistake.
        if let Some((riid_name, _)) = riid
            && !inputs.iter().any(|(name, _)| name == riid_name)
        {
            self.failures.borrow_mut().push(format!("DRIVEN CALL {place}: the interface id {riid_name} names no argument"));
            return None;
        }
        let mut prelude = String::new();
        let receiver = match bind {
            Some(kind) => {
                let this = self.object_of(kind);
                bind_held(&mut prelude, "this", &this);
                "this"
            }
            None => "&o.api",
        };
        let mut counter = 0;
        let mut args = Vec::new();
        for (name, ty) in inputs {
            // The argument the interface id names is that id.
            match riid {
                Some((riid_name, iid)) if riid_name == name => args.push(format!("&{iid}")),
                _ => args.push(self.argument(place, name, ty, scope, codecs, &mut prelude, &mut counter)?),
            }
        }
        // By the trait's path, the receiver's type inferred: the linter's conformance_untested_method reads a call of
        // `Trait::method(value)`, not one through a qualified self type (`<T as Trait>::method`).
        let call = format!("{trait_path}::{rust_name}({receiver}{})", args.iter().map(|a| format!(", {a}")).collect::<String>());
        Some((with_known(prelude, &call), call))
    }

    /// Returns one fuzzed call: the receiver bound as `driven_call` binds it, every argument random.
    ///
    /// Or (`suited`) each of src/api.rs `SUITE_ARGUMENTS` at times one of its valid values (`suited_argument`).
    fn fuzzed_call(&self, call: &DrivenCall<'_>, receiver_type: &str, suited: bool, codecs: &Codecs) -> Option<(String, String)> {
        let DrivenCall { place, bind, trait_path, rust_name, inputs, scope, .. } = *call;
        let mut prelude = String::new();
        let receiver = match bind {
            Some(kind) => {
                let _ = writeln!(prelude, "        let Some(this) = o.k{kind}.as_ref() else {{ return false; }};");
                "this"
            }
            None => "&o.api",
        };
        // Every slice of one call has this length, so that the arrays a count covers agree.
        prelude.push_str("        let count = r.below(SLICE_LENGTHS);\n");
        let mut counter = 0;
        let mut args = Vec::new();
        for (name, ty) in inputs {
            let valid = if suited { valid_arguments(place, name) } else { Vec::new() };
            // (A value that makes an object of its own for the call cannot outlive a choice: it is the argument.)
            if let [made] = valid.as_slice()
                && made.contains("match ")
            {
                args.push((*made).to_string());
                continue;
            }
            let random = self.argument_random(ty, scope, codecs, &mut prelude, &mut counter)?;
            args.push(if valid.is_empty() { random } else { suited_argument(&valid, &random, &mut prelude, &mut counter) });
        }
        let call = format!("<{receiver_type} as {trait_path}>::{rust_name}({receiver}{})", args.iter().map(|a| format!(", {a}")).collect::<String>());
        Some((with_known(prelude, &call), call))
    }

    /// Returns the interface the suite's compared call of a method handing one out by id (`riid`) asks for.
    ///
    /// It is the id's parameter and the id of the first kind the result can hold, so that the call asks for an
    /// interface the implementation has.
    ///
    /// A call of no device (an export, or a method of another kind) asks for a kind the device line does not judge by its
    /// device where the result can hold one: an object of a judged kind is refused there, having no device to record.
    fn asked_interface(&self, glued: &super::Glued, result: &str, scope: &[usize], receiver: Option<usize>) -> Option<(String, String)> {
        let riid = glued.parts.iter().find_map(|(_, part)| match part {
            Part::InterfaceOut { riid } => Some(glued.parts[*riid].0.clone()),
            _ => None,
        })?;
        let inner = match result.strip_prefix(RESULT_START) { Some(rest) => rest.rsplit_once(TYPE_SEPARATOR).map_or(result, |(value, _)| value).trim(), None => result.trim() };
        let Shape::Unknown { kinds, .. } = self.shape(inner, scope) else { return None };
        let api = self.g.kinds[*kinds.first()?].api;
        let of_device = super::same_present(receiver, self.descriptor_kinds(api).map(|(device, _)| device));
        let judged = self.descriptor_device_kinds(api);
        let kind = *kinds.iter().find(|kind| of_device || !judged.contains(kind)).or(kinds.first())?;
        let iid = self.iid(&self.g.kinds[kind].newest);
        Some((riid, iid))
    }

    /// Returns the makers of one method: what it hands out (an object, objects of a tuple, or an interface by id, one maker per kind it can name).
    ///
    /// `call` is the method's call asking no interface by id, and `driven` its driven call (`driven_call`), none where an
    /// argument cannot be made: an object it hands out is made by that call, or by no maker.
    fn makers_of(&self, call: &DrivenCall<'_>, driven: Option<&(String, String)>, result: &str, glued: &super::Glued, codecs: &Codecs) -> Vec<Maker> {
        let g = self.g;
        let place = call.place;
        let (fallible, parts) = answer_parts(result);
        let mut makers = Vec::new();
        let mut stores: Vec<(usize, String)> = Vec::new();
        let mut unknown: Option<(String, Vec<usize>)> = None;
        for (position, part) in parts.iter().enumerate() {
            match self.shape(part, call.scope) {
                Shape::Object { kind, .. } => stores.push((kind, format!("p{position}"))),
                Shape::Unknown { path, kinds } if parts.len() == 1 => unknown = Some((path, kinds)),
                _ => {}
            }
        }
        let pattern = if parts.len() > 1 { format!("({})", (0..parts.len()).map(|p| format!("p{p}")).collect::<Vec<_>>().join(NAME_LIST_SEPARATOR)) } else { "p0".to_string() };
        if !stores.is_empty()
            && let Some((prelude, made)) = driven
        {
            makers.push(Maker { place: place.to_string(), prelude: prelude.clone(), call: made.clone(), fallible, pattern, stores });
        }
        let riid = glued.parts.iter().find_map(|(_, part)| match part {
            Part::InterfaceOut { riid } => Some(glued.parts[*riid].0.clone()),
            _ => None,
        });
        if let (Some((path, kinds)), Some(riid)) = (unknown, riid) {
            for kind in kinds {
                let iid = self.iid(&g.kinds[kind].newest);
                if let Some((prelude, call)) = self.driven_call(&DrivenCall { riid: Some((&riid, &iid)), ..*call }, codecs) {
                    let pattern = format!("{path}::{}(p0)", g.kinds[kind].name);
                    makers.push(Maker { place: format!("{place} for {}", g.kinds[kind].name), prelude, call, fallible, pattern, stores: vec![(kind, "p0".to_string())] });
                }
            }
        }
        makers
    }

    /// Returns the methods the rows of the APIs `in_reach` keep from the system (src/api.rs `not_called`), each once, in the rows' order.
    ///
    /// Those the set carries only, a row of a method a slice cut keeping nothing from this set's system.
    fn never_reached(&self, in_reach: &BTreeSet<usize>) -> Vec<&'static str> {
        let mut never: Vec<&'static str> = Vec::new();
        for &a in in_reach {
            for pin in self.g.apis[a].pins.iter().filter(|pin| self.g.text_path(pin.method).is_some()) {
                if matches!(pin.hold, crate::api::Hold::NotCalled { .. }) && !never.contains(&pin.method) {
                    never.push(pin.method);
                }
            }
        }
        never
    }

    /// Adds one method of a kind, or one export, to the driver.
    ///
    /// Its driven call and its fuzzed call where every argument can be made, and the makers of what it hands out over
    /// that same driven call (`makers_of`).
    #[allow(clippy::too_many_arguments, reason = "the call's own parts and where they go")]
    fn drive_one(&self, label: String, call: &DrivenCall<'_>, receiver_type: &str, result: &str, glued: &super::Glued, codecs: &Codecs, driving: &mut Driving) {
        let driven = self.driven_call(call, codecs);
        if let Some((prelude, made)) = &driven {
            driving.calls.push((label.clone(), prelude.clone(), made.clone()));
        }
        if let Some((prelude, made)) = self.fuzzed_call(call, receiver_type, false, codecs) {
            driving.fuzzed.push((call.place.to_string(), label.clone(), prelude, made));
        }
        if crate::api::SUITE_ARGUMENTS.iter().any(|(place, ..)| *place == call.place)
            && let Some((prelude, made)) = self.fuzzed_call(call, receiver_type, true, codecs)
        {
            driving.fuzzed.push((call.place.to_string(), format!("{label}, those the suite passes as it passes them"), prelude, made));
        }
        driving.makers.extend(self.makers_of(call, driven.as_ref(), result, glued, codecs));
    }

    /// Returns the driver of API `api`'s hostile crate: the objects it can make, the makers, and a call of every method.
    fn driver(&self, api: usize, codecs: &Codecs) -> (String, usize, usize) {
        let g = self.g;
        let spec = g.apis[api];
        let Some(top_name) = spec.top_trait else { return (String::new(), 0, 0) };
        // The driver reaches the implementation through `served`, which an API with no exports does not have.
        if self.exported(api).is_empty() {
            return (String::new(), 0, 0);
        }
        let scope = self.driver_scope(api);
        let top_system = format!("{}::System{top_name}", direct_alias(spec.folder));
        let top_trait = format!("{}::{top_name}", alias(spec));
        let system = |k: usize| format!("{}::System{}<Api>", direct_alias(g.apis[g.kinds[k].api].folder), g.kinds[k].name);
        let mut text = String::new();
        text.push_str(DRIVER_BASE);
        let _ = writeln!(text, "\n/// The calling glue's API value over this hostile implementation, served by the serving glue.\npub type Api = {top_system};\n");
        let _ = writeln!(text, "/// One object of each kind the driver made, by kind.\npub struct Objects {{\n    pub api: Api,");
        for &k in &scope {
            let _ = writeln!(text, "    /// `{}`.\n    pub k{k}: Option<{}>,", g.kinds[k].name, system(k));
        }
        let (heap_fields, heap_empty) = self.descriptor_heap_fields(api, &system);
        text.push_str(&heap_fields);
        let (buffer_fields, buffer_empty) = self.address_buffer_fields(api, &DRIVER_BUFFERS, &system);
        text.push_str(&buffer_fields);
        let _ = writeln!(text, "}}\n\nimpl Objects {{\n    /// No object yet, and the API served by the serving glue over the hostile implementation.\n    pub fn new() -> Objects {{\n        Objects {{\n            api: {}::served(HostileLibrary),", direct_alias(spec.folder));
        for &k in &scope {
            let _ = writeln!(text, "            k{k}: None,");
        }
        text.push_str(&heap_empty);
        text.push_str(&buffer_empty);
        let held: Vec<String> = scope.iter().map(|k| format!("self.k{k}.is_some()")).collect();
        let _ = writeln!(text, "        }}\n    }}\n\n    /// How many kinds have an object.\n    pub fn kinds_held(&self) -> usize {{\n        [{}].iter().filter(|held| **held).count()\n    }}\n}}\n", held.join(NAME_LIST_SEPARATOR));
        let _ = writeln!(text, "impl Default for Objects {{\n    fn default() -> Objects {{\n        Objects::new()\n    }}\n}}\n");
        // The API's own kinds by name, so that a test can take one and give one it made with a valid description.
        let _ = writeln!(text, "impl Objects {{");
        for &k in scope.iter().filter(|&&k| g.kinds[k].api == api) {
            let name = snake(&g.kinds[k].name);
            let _ = writeln!(text, "    /// The `{}` held, if any.\n    pub fn {name}(&self) -> Option<&{}> {{\n        self.k{k}.as_ref()\n    }}\n", g.kinds[k].name, system(k));
            let _ = writeln!(text, "    /// Holds a `{}`, in place of any held.\n    pub fn put_{name}(&mut self, value: {}) {{\n        self.k{k} = Some(value);\n    }}\n", g.kinds[k].name, system(k));
        }
        let _ = writeln!(text, "}}\n");
        let mut driving = Driving::default();
        for &k in &scope {
            for (interface_key, trait_path, sig_api, method, glued) in self.kind_methods(k) {
                let place = names::path(&interface_key.1, &method.name);
                let Some(glued) = glued else { continue };
                if matches!(g.treatment(&place), Some(crate::emit::kinds::Treatment::Refused(_))) {
                    continue;
                }
                let saved = self.current.replace(sig_api);
                let (inputs, result) = self.trait_signature(method, sig_api, API_OF_AN_OBJECT, &place);
                self.current.set(saved);
                let rust_name = Self::method_name(method);
                let call = DrivenCall { place: &place, bind: Some(k), trait_path: &trait_path, rust_name: &rust_name, inputs: &inputs, scope: &scope, riid: None };
                self.drive_one(format!("{place} on {}", g.kinds[k].name), &call, &system(k), &result, &glued, codecs, &mut driving);
            }
        }
        for function in self.exported(api) {
            let Ok(glued) = self.glue_of(function, &function.name) else { continue };
            if matches!(g.treatment(&function.name), Some(crate::emit::kinds::Treatment::Refused(_))) {
                continue;
            }
            let (rust_name, inputs, result) = self.export_signature(function, api);
            let call = DrivenCall { place: &function.name, bind: None, trait_path: &top_trait, rust_name: &rust_name, inputs: &inputs, scope: &scope, riid: None };
            self.drive_one(function.name.clone(), &call, "Api", &result, &glued, codecs, &mut driving);
        }
        let Driving { calls, fuzzed, makers } = driving;
        let _ = writeln!(text, "/// Makes an object of every kind it can, by every method that hands one out, in rounds until none is new; returns how\n/// many kinds hold one.\npub fn make_all(o: &mut Objects) -> usize {{\n    for _ in 0..6 {{\n        let before = o.kinds_held();");
        for maker in &makers {
            let wanted: Vec<String> = maker.stores.iter().map(|(k, _)| format!("o.k{k}.is_none()")).collect();
            let answer = if maker.fallible { "answer.ok()" } else { "Some(answer)" };
            let _ = writeln!(text, "        // {}\n        if {} {{\n            let answer = {{\n                let o = &*o;\n                made(|| {{\n{}        let answer = {};\n        {answer}\n                }})\n            }};", maker.place, wanted.join(" || "), maker.prelude, maker.call);
            if let [(kind, var)] = maker.stores.as_slice() {
                let _ = writeln!(text, "            if let Some({}) = answer\n                && o.k{kind}.is_none()\n            {{\n                o.k{kind} = Some({var});\n            }}\n        }}", maker.pattern);
            } else {
                let _ = writeln!(text, "            if let Some({}) = answer {{", maker.pattern);
                for (kind, var) in &maker.stores {
                    let _ = writeln!(text, "                if o.k{kind}.is_none() {{\n                    o.k{kind} = Some({var});\n                }}");
                }
                let _ = writeln!(text, "            }}\n        }}");
            }
        }
        let _ = writeln!(text, "        if o.kinds_held() == before {{\n            break;\n        }}\n    }}\n{}{}    o.kinds_held()\n}}\n", self.descriptor_users_made(api, &makers), self.descriptor_heaps_made(api) + &self.address_buffers_made(api, &DRIVER_BUFFERS));
        let _ = writeln!(text, "/// Calls every method the calling glue carries on every object held, and the library's exports, each with arguments of\n/// defaults and `bytes()` for every caller's bytes; returns what was called.\npub fn drive(o: &Objects, bytes: &dyn Fn() -> LyingBytes) -> Driven {{\n    drive_where(o, bytes, &|_| true)\n}}\n");
        let _ = writeln!(text, "/// `drive`, of the methods of the interfaces (or the exports) `wanted` names only.\npub fn drive_where(o: &Objects, bytes: &dyn Fn() -> LyingBytes, wanted: &dyn Fn(&str) -> bool) -> Driven {{\n    let mut driven = Driven::default();");
        let mut interface_names: BTreeSet<String> = BTreeSet::new();
        for (place, prelude, call) in &calls {
            let interface = place.split(PATH_SEPARATOR).next().unwrap_or(place).split(' ').next().unwrap_or(place);
            // An export by its constant in its API's `names` module; an interface by a constant of this file's.
            let named = match self.g.text_path(interface) {
                Some(path) => path,
                None => {
                    interface_names.insert(interface.to_string());
                    crate::names::snake_case(interface).to_ascii_uppercase()
                }
            };
            let _ = writeln!(text, "    // {place}\n    if wanted({named}) {{\n        driven.attempt(|| {{\n{prelude}        let _ = {call};\n        true\n        }});\n    }}");
        }
        let _ = writeln!(text, "    driven\n}}\n");
        for interface in &interface_names {
            let _ = writeln!(text, "/// The interface `{interface}`, by its name in the header.\nconst {}: &str = \"{interface}\";", crate::names::snake_case(interface).to_ascii_uppercase());
        }
        // The effects judgments of the APIs in reach (src/api.rs), and the methods the rows keep from the system.
        let in_reach: BTreeSet<usize> = scope.iter().map(|&k| g.kinds[k].api).chain(std::iter::once(api)).collect();
        let mut groups: Vec<String> = Vec::new();
        for &a in &in_reach {
            for effects in g.apis[a].effects {
                let listed: Vec<String> = effects.interfaces.iter().map(|name| format!("\"{name}\"")).collect();
                groups.push(format!("    (&[{}], \"{}\"),", listed.join(NAME_LIST_SEPARATOR), effects.why.replace('"', "'")));
            }
        }
        let _ = writeln!(text, "/// Each effects judgment of the APIs in reach (src/api.rs `effects`): the interfaces (or exports) judged together, and\n/// the judgment.\npub const EFFECTS: &[(&[&str], &str)] = &[\n{}\n];\n", groups.join(LINE_BREAK));
        let never_listed: Vec<String> = self.never_reached(&in_reach).iter().map(|place| format!("    {},", self.text_constant(place))).collect();
        let _ = writeln!(text, "/// The methods the rows keep from the system (never called): none reaches an implementation.\npub const NEVER_REACHED: &[&str] = &[\n{}\n];\n", never_listed.join(LINE_BREAK));
        // The fuzzer: each method a function of random arguments, picked at random; objects dropped and made again.
        for (index, (_, label, prelude, call)) in fuzzed.iter().enumerate() {
            let _ = writeln!(text, "/// {label}, of random arguments.\nfn fuzz_{index}(o: &Objects, r: &mut Rng) -> bool {{\n{prelude}        let _ = {call};\n        true\n}}\n");
        }
        // Kinds a maker of the library's exports makes are kept: zeros make none of them again.
        let kept: BTreeSet<usize> = makers.iter().filter(|maker| !maker.prelude.contains("let this")).flat_map(|maker| maker.stores.iter().map(|(k, _)| *k)).collect();
        let _ = writeln!(text, "/// Drops each object but those the library's exports made, one time in `one_in`.\nfn drop_some(o: &mut Objects, r: &mut Rng, one_in: usize) {{");
        for &k in scope.iter().filter(|k| !kept.contains(k)) {
            let _ = writeln!(text, "    if r.below(one_in) == 0 {{\n        o.k{k} = None;\n    }}");
        }
        for (t, visible) in self.descriptor_heap_types(api) {
            let _ = writeln!(text, "    if r.below(one_in) == 0 {{\n        o.{} = None;\n    }}", heap_field(t, visible));
        }
        let _ = writeln!(text, "}}\n");
        let listed: Vec<String> = fuzzed.iter().enumerate().map(|(index, (place, ..))| format!("({}, fuzz_{index})", self.text_constant(place))).collect();
        let _ = writeln!(text, "/// Every method's fuzzer with the method's place, picked from at random.\nconst FUZZERS: [(&str, fn(&Objects, &mut Rng) -> bool); {}] = [{}];\n", fuzzed.len(), listed.join(NAME_LIST_SEPARATOR));
        let _ = writeln!(text, "/// Calls `calls` methods picked at random, each of random arguments; every `REMAKE_EVERY` calls drops some objects and\n/// makes them again (`reseed` gives those of valid descriptions the makers cannot make). A call that panics back (the caller's own lie) is counted.\npub fn fuzz(o: &mut Objects, r: &mut Rng, calls: u64, reseed: &dyn Fn(&mut Objects)) -> Fuzzed {{\n    fuzz_of(o, r, calls, reseed, &|_| true)\n}}\n\n/// `fuzz`, of the methods `wanted` names only.\npub fn fuzz_of(o: &mut Objects, r: &mut Rng, calls: u64, reseed: &dyn Fn(&mut Objects), wanted: &dyn Fn(&str) -> bool) -> Fuzzed {{\n    let fuzzers: Vec<_> = FUZZERS.iter().filter(|(place, _)| wanted(place)).collect();\n    let mut fuzzed = Fuzzed::default();\n    for n in 1..=calls {{\n        if n % REMAKE_EVERY == 0 {{\n            drop_some(o, r, DROP_ONE_IN);\n            make_all(o);\n            reseed(o);\n            make_all(o);\n            fuzzed.remade += 1;\n        }}\n        let objects = &*o;\n        if let Some((_, fuzzer)) = fuzzers.get(r.below(fuzzers.len())) {{\n            fuzzed.driven.attempt(|| fuzzer(objects, r));\n        }}\n    }}\n    fuzzed\n}}");
        let _ = writeln!(text, "\n/// How many fuzzed calls between two drops and remakes of objects.\nconst REMAKE_EVERY: u64 = 4096;\n\n/// One object in this many is dropped at a remake.\nconst DROP_ONE_IN: usize = 4;");
        (text, calls.len(), makers.len())
    }
}

/// The fields of the driver's and the suite's `Objects` holding the buffers whose GPU addresses their calls pass (the GPU address line).
///
/// The driver's two, so that a fuzz passes an address of another buffer than the last.
const DRIVER_BUFFERS: [&str; 2] = ["b0", "b1"];
const SUITE_BUFFERS: [&str; 1] = ["b0"];

/// What the driver calls (src/glue_hostile.rs `drive_one`).
///
/// Each driven call and each fuzzed call (its label, the lines it needs, the call; a fuzzed one's method first), and
/// the makers.
#[derive(Default)]
struct Driving {
    calls: Vec<(String, String, String)>,
    fuzzed: Vec<(String, String, String, String)>,
    makers: Vec<Maker>,
}

/// One maker of an object: the method and how it is called.
///
/// It holds the lines binding the arguments, the call, whether it answers a `Result`, the pattern its answer is matched
/// with, and where each object goes.
struct Maker {
    place: String,
    prelude: String,
    call: String,
    fallible: bool,
    pattern: String,
    stores: Vec<(usize, String)>,
}

/// Returns the values src/api.rs lists as valid for the argument `name` of `place`: the suite's, and the fuzz's own.
fn valid_arguments(place: &str, name: &str) -> Vec<&'static str> {
    let suite = crate::api::SUITE_ARGUMENTS.iter().filter(|(at, argument, value)| *at == place && *argument == name && !value.contains("@KNOWN@")).map(|(_, _, value)| *value);
    suite.chain(crate::api::FUZZED_ARGUMENTS.iter().filter(|(at, argument, _)| *at == place && *argument == name).map(|(_, _, value)| *value)).collect()
}

/// Binds in `prelude` an argument that is one of `valid`, each as likely, half the time, and else `random`; returns its variable.
fn suited_argument(valid: &[&str], random: &str, prelude: &mut String, counter: &mut usize) -> String {
    *counter += 1;
    let var = format!("v{counter}");
    // (A list of its own length is passed as any list is, so that each choice is of one type.)
    let whole = |value: &str| if value.starts_with(SLICE_START) { format!("{value}[..]") } else { value.to_string() };
    let arms: String = valid.iter().enumerate().map(|(at, value)| format!("{at} => {}, ", whole(value))).collect();
    let _ = writeln!(prelude, "        let {var} = match r.below({}) {{ {arms}_ => {random} }};", 2 * valid.len());
    var
}

/// Returns whether a method of the result type `result` answers a `Result`, and the types of the values it answers: a tuple's parts, or the one value.
fn answer_parts(result: &str) -> (bool, Vec<String>) {
    let value = result.strip_prefix(RESULT_START).map(|rest| rest.rsplit_once(TYPE_SEPARATOR).map_or(result, |(value, _)| value));
    let inner = value.unwrap_or(result).trim();
    let parts = rust_types::tuple_parts(inner).unwrap_or_else(|| vec![inner.to_string()]);
    (value.is_some(), parts)
}

/// Returns whether a list's text (an array's, between its brackets) is one element: not empty, and no comma outside every bracket, parenthesis and brace.
fn one_element(list: &str) -> bool {
    let mut depth = 0_i32;
    for ch in list.chars() {
        match ch {
            GROUP_OPEN | LIST_OPEN | BLOCK_OPEN => depth += 1,
            GROUP_CLOSE | LIST_CLOSE | BLOCK_CLOSE => depth -= 1,
            TYPE_SEPARATOR if depth == 0 => return false,
            _ => {}
        }
    }
    !list.trim().is_empty()
}

/// Binds `var` in `prelude` to the object `held` names, leaving the call where none is held.
///
/// The call leaves with its return type's default: a drive's `false` (skipped), a maker's `None` (nothing made).
fn bind_held(prelude: &mut String, var: &str, held: &str) {
    let _ = writeln!(prelude, "        let Some({var}) = {held} else {{ return Default::default(); }};");
}

/// One call the driver, a maker or the suite writes.
///
/// Its method's place, the kind it is called on (none for an export), its trait's path and the method's name, its
/// arguments (name, type), the kinds in reach, and the interface id it asks for (the argument's name and the id), if
/// any.
#[derive(Clone, Copy)]
struct DrivenCall<'c> {
    place: &'c str,
    bind: Option<usize>,
    trait_path: &'c str,
    rust_name: &'c str,
    inputs: &'c [(String, String)],
    scope: &'c [usize],
    riid: Option<(&'c str, &'c str)>,
}

/// What the set's direct crates decode: each structure's decoder by its path, and the structures that derive `Default`.
pub(super) struct Codecs {
    decoders: BTreeMap<String, (String, String, u64)>,
    defaults: BTreeSet<String>,
    /// The data modules the hostile crate includes: module name and the folder of its API's crate.
    modules: Vec<(String, String)>,
    /// Every structure and enumeration of the set as the interface crates write them, for known values made without any code of the glue.
    pub(super) shapes: Shapes,
}

/// The structures (their fields, and whether each is a C union) and the enumerations (their values) of the set, read from the interface crates' text.
///
/// What known values are made of, so that neither the recorder's known answers nor the suite's known arguments share
/// any code with the glue they check.
#[derive(Clone, Debug, Default)]
pub(super) struct Shapes {
    /// Each structure's fields (name, type), by path; and whether it is a C union.
    structs: BTreeMap<String, (Vec<(String, String)>, bool)>,
    /// Each enumeration's values that pass the glue, as (constant path, value), by the enumeration's path.
    ///
    /// They are declared, and none is a special value src/api.rs refuses or clears.
    values: BTreeMap<String, Vec<(String, i64)>>,
    /// The structures and enumerations of one public integer field.
    pub(super) newtypes: BTreeSet<String>,
    /// The integer type of each structure or enumeration of one public integer field, by path.
    inner: BTreeMap<String, String>,
    /// The value of each `usize` constant (an array's length), by path.
    lengths: BTreeMap<String, usize>,
    /// Each union whose member a field picks (src/api.rs `Selected`), an enum: its variants (name, the member's type), by path.
    enums: BTreeMap<String, Vec<(String, String)>>,
}

/// Returns the generator's failure where a suite's argument `name` of `place` holds a C union that takes no salt.
///
/// `why` (`Shapes::known_argument_without_union`) is its form: an element of a list or array, a value a line of
/// src/api.rs completes, a field beside a GPU address.
fn argument_union_failure(place: &str, name: &str, why: &str) -> String {
    format!("SUITE ARGUMENT {place}({name}): {why}, and this form of argument takes no salt")
}

/// Returns the generator's failure where a suite's structure of objects `ty` holds a C union (`why`, `Shapes::known_without_union`).
///
/// Its known bytes are folded from a salt, and such a structure's fields take none.
fn held_union_failure(ty: &str, why: &str) -> String {
    format!("HELD VALUE {ty}: {why}, and a structure of objects takes no salt")
}

/// The variable a call's (or a recorded method's) source of known values is bound to (`KNOWN_VALUES`, `with_known`).
pub(super) const KNOWN_SOURCE: &str = "drawn";

/// The source of known values each file that passes or answers them holds once.
///
/// It is one seeded sequence, drawn in order by each call from a source of its own, so that the same call draws the same
/// values (directly and through both glues) and no number is written at a call.
pub(super) const KNOWN_VALUES: &str = r#"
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
"#;

/// Returns `lines` with the line that binds a fresh source of known values first, when they or the call `then` draw any.
///
/// The lines are those before a call, or a recorded method's body after its first line (`KNOWN_SOURCE`).
pub(super) fn with_known(lines: String, then: &str) -> String {
    let draw = format!("{KNOWN_SOURCE}.draw");
    if lines.contains(&draw) || then.contains(&draw) {
        format!("        let mut {KNOWN_SOURCE} = KnownValues::new();\n{lines}")
    } else {
        lines
    }
}

/// A known integer is one of `KNOWN_SPAN` values from 1: never zero, and within every integer type.
const KNOWN_SPAN: usize = 126;
/// What a known value's salt moves by from one field to the next.
const KNOWN_STEP: usize = 7;

/// A made-up structure of a test: its path, its fields (name, type), and whether it is a C union.
#[cfg(test)]
type MadeUpStructure<'a> = (&'a str, &'a [(&'a str, &'a str)], bool);

#[cfg(test)]
impl Shapes {
    /// Shapes of made-up structures only.
    pub(super) fn of_structures(structures: &[MadeUpStructure<'_>]) -> Shapes {
        let mut shapes = Shapes::default();
        for (path, fields, union) in structures {
            let fields = fields.iter().map(|(name, ty)| (name.to_string(), ty.to_string())).collect();
            shapes.structs.insert(path.to_string(), (fields, *union));
        }
        shapes
    }

    /// Returns these shapes with the enum `path` of a union whose member a field picks, by its `variants` (name, type).
    pub(super) fn with_variants(mut self, path: &str, variants: &[(&str, &str)]) -> Shapes {
        self.enums.insert(path.to_string(), variants.iter().map(|(name, ty)| (name.to_string(), ty.to_string())).collect());
        self
    }
}

impl Shapes {
    /// Returns the type of the field `field` of the structure `path`, as its crate names it.
    pub(super) fn field_type(&self, path: &str, field: &str) -> Option<String> {
        self.structs.get(path)?.0.iter().find(|(name, _)| name == field).map(|(_, ty)| ty.clone())
    }

    /// Returns the variants (name, the member's type) of the enum of a union whose member a field picks, `path` (its generic parameters left out).
    pub(super) fn variants_of(&self, path: &str) -> Option<Vec<(String, String)>> {
        let path = path.split_once(GENERIC_OPEN).map_or(path, |(bare, _)| bare).trim();
        self.enums.get(path).cloned()
    }

    /// Returns the fields (name, type) of the structure or C union `path` (its generic parameters left out).
    ///
    /// A union's Rust form is a structure of every member.
    pub(super) fn members_of(&self, path: &str) -> Option<Vec<(String, String)>> {
        let path = path.split_once(GENERIC_OPEN).map_or(path, |(bare, _)| bare).trim();
        self.structs.get(path).map(|(fields, _)| fields.clone())
    }

    /// Returns the fields (name, type) of the structure `path` (its generic parameters left out), when it is no C union.
    pub(super) fn fields_of(&self, path: &str) -> Option<Vec<(String, String)>> {
        let path = path.split_once(GENERIC_OPEN).map_or(path, |(bare, _)| bare).trim();
        let (fields, union) = self.structs.get(path)?;
        (!union).then(|| fields.clone())
    }

    /// Returns a Rust expression of a known value of type `ty`, never the type's default where it has another value.
    ///
    /// It is made only of draws of the file's source of known values (`KNOWN_VALUES`), literals and the interface crates'
    /// constants (each integer the source's next, 1 to 127; a union's bytes `salt` folded into 1 to 126), so that a glue
    /// dropping, zeroing or mixing up a value is seen. `valid`: an enumeration takes a value the glue passes
    /// (its first declared nonzero value no special line refuses), as the suite's arguments must; otherwise any. A C
    /// union is all zero bytes (its members read the same bytes, so no other value is the same in every member). None
    /// for a type of no known value (an object, a structure generic over the API).
    fn known(&self, ty: &str, salt: usize, valid: bool) -> Option<String> {
        self.known_in(ty, Some(salt), valid).unwrap_or_default()
    }

    /// Returns `known`'s value of an argument the suite passes (`valid`), a C union it holds folded from `salt`.
    pub(super) fn known_argument(&self, ty: &str, salt: usize) -> Option<String> {
        self.known(ty, salt, true)
    }

    /// Returns `known`'s value of a recorder's answer (any value), a C union it holds folded from `salt`.
    pub(super) fn known_answer(&self, ty: &str, salt: usize) -> Option<String> {
        self.known(ty, salt, false)
    }

    /// Returns `known_argument`'s value where `ty` holds no C union, which takes no salt.
    ///
    /// An error naming the union where it holds one (its known bytes are folded from a salt this form has none of).
    pub(super) fn known_argument_without_union(&self, ty: &str) -> Result<Option<String>, String> {
        self.known_in(ty, None, true)
    }

    /// Returns `known_answer`'s value where `ty` holds no C union, which takes no salt (a recorder's list: each element the same expression).
    ///
    /// An error naming the union where it holds one.
    pub(super) fn known_answer_without_union(&self, ty: &str) -> Result<Option<String>, String> {
        self.known_in(ty, None, false)
    }

    /// Returns `known`'s value, `salt` none where no C union may be met (an error naming the union met, where every other part is known).
    fn known_in(&self, ty: &str, salt: Option<usize>, valid: bool) -> Result<Option<String>, String> {
        let ty = ty.trim();
        // Each number is the file's next known value (`KNOWN_VALUES`): the call's own source draws them in order.
        if rust_types::INTEGERS.contains(&ty) {
            return Ok(Some(format!("{KNOWN_SOURCE}.draw::<{ty}>()")));
        }
        if rust_types::FLOATS.contains(&ty) {
            return Ok(Some(format!("{KNOWN_SOURCE}.draw_half::<{ty}>()")));
        }
        if ty == rust_types::BOOL {
            return Ok(Some("true".to_string()));
        }
        if ty.ends_with("CString") {
            return Ok(Some(format!("std::ffi::CString::from(c{KNOWN_TEXT:?})")));
        }
        if let Some(element) = ty.strip_prefix(LIST_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
            return Ok(self.known_in(element, salt, valid)?.map(|value| format!("vec![{value}]")));
        }
        if ty == "Option<std::ffi::CString>" {
            return Ok(Some(format!("Some(std::ffi::CString::from(c{KNOWN_TEXT:?}))")));
        }
        if ty.starts_with(OPTION_START) {
            return Ok(Some(NONE_TEXT.to_string()));
        }
        if let Some((element, _)) = ty.strip_prefix(LIST_OPEN).and_then(|rest| rest.strip_suffix(LIST_CLOSE)).and_then(|inner| inner.rsplit_once(LENGTH_SEPARATOR)) {
            return Ok(self.known_in(element, salt, valid)?.map(|value| format!("core::array::from_fn(|_| {value})")));
        }
        if let Some(choices) = self.values.get(ty) {
            if valid {
                return Ok(Some(choices.iter().find(|(_, value)| *value != 0).or(choices.first()).map_or(format!("{ty}(0)"), |(name, _)| name.clone())));
            }
            return Ok(Some(format!("{ty}({KNOWN_SOURCE}.draw())")));
        }
        if self.newtypes.contains(ty) {
            // A module handle names code the system would load: an argument passes none.
            if valid && ty.ends_with("::Hmodule") {
                return Ok(Some(format!("{ty}(0)")));
            }
            return Ok(Some(format!("{ty}({KNOWN_SOURCE}.draw())")));
        }
        // A structure generic over the API (it holds an object) by its bare path: each object none.
        let ty = match ty.split_once(GENERIC_OPEN) {
            Some((bare, "'_, Self::Api>" | "'_, Self>" | "'a, A>")) => bare,
            _ => ty,
        };
        let Some((fields, union)) = self.structs.get(ty) else { return Ok(None) };
        if *union {
            let Some(salt) = salt else { return Err(format!("{ty} is a C union, whose known bytes are folded from a salt")) };
            return Ok(self.union_known(ty, salt));
        }
        let mut parts = Vec::new();
        let mut union_met = None;
        for (at, (name, field)) in fields.iter().enumerate() {
            match self.known_in(field, salt.map(|salt| salt.saturating_add(KNOWN_STEP.saturating_mul(at + 1))), valid) {
                Ok(Some(value)) => parts.push(format!("{name}: {value}")),
                Ok(None) => return Ok(None),
                Err(union) => union_met = union_met.or(Some(union)),
            }
        }
        match union_met {
            Some(union) => Err(union),
            None => Ok(Some(format!("{ty} {{ {} }}", parts.join(NAME_LIST_SEPARATOR)))),
        }
    }

    /// Returns a known value of the C union `ty` the same in every member.
    ///
    /// Bytes of 1 to 126 (salted; no `f32` or `f64` of them is a NaN or an infinity), the widest member read from them,
    /// the bytes it does not read (its padding) made zero, and every member read from those bytes as C lays it out.
    ///
    /// None where a member's layout is not known here (a `bool`, whose C type the Rust form does not say).
    fn union_known(&self, ty: &str, salt: usize) -> Option<String> {
        let (fields, _) = self.structs.get(ty)?;
        let (size, _) = self.layout(ty)?;
        let mut bytes: Vec<u8> = (0..size).map(|at| u8::try_from(1 + (salt + at) % KNOWN_SPAN).unwrap_or(1)).collect();
        let mut widest: Option<(usize, &str)> = None;
        for (_, field) in fields {
            let (field_size, _) = self.layout(field)?;
            if widest.is_none_or(|(most, _)| field_size > most) {
                widest = Some((field_size, field));
            }
        }
        let (_, widest) = widest?;
        let mut read = vec![false; size];
        self.read_value(widest, &bytes, 0, &mut read)?;
        for (byte, was_read) in bytes.iter_mut().zip(&read) {
            if !was_read {
                *byte = 0;
            }
        }
        let mut ignored = vec![false; size];
        let parts: Option<Vec<String>> = fields.iter().map(|(name, field)| self.read_value(field, &bytes, 0, &mut ignored).map(|value| format!("{name}: {value}"))).collect();
        parts.map(|parts| format!("{ty} {{ {} }}", parts.join(NAME_LIST_SEPARATOR)))
    }

    /// Returns the C size and alignment of `ty` as the Rust form names it (x86-64 and ARM64 Windows); none where not known here.
    fn layout(&self, ty: &str) -> Option<(usize, usize)> {
        let ty = ty.trim();
        if let Some(layout) = rust_types::number_layout(ty) {
            return Some(layout);
        }
        if let Some((element, length)) = self.array_of(ty) {
            let (size, align) = self.layout(element)?;
            return Some((size.checked_mul(length)?, align));
        }
        if let Some(inner) = self.inner.get(ty) {
            return self.layout(inner);
        }
        let (fields, union) = self.structs.get(ty)?;
        let (mut size, mut align) = (0_usize, 1_usize);
        for (_, field) in fields {
            let (field_size, field_align) = self.layout(field)?;
            align = align.max(field_align);
            size = if *union { size.max(field_size) } else { size.next_multiple_of(field_align) + field_size };
        }
        Some((size.next_multiple_of(align), align))
    }

    /// Returns the element type and length of an array type `[T; N]` (N a literal or a constant of the set).
    pub(super) fn array_of<'t>(&self, ty: &'t str) -> Option<(&'t str, usize)> {
        let (element, length) = ty.strip_prefix(LIST_OPEN)?.strip_suffix(LIST_CLOSE)?.rsplit_once(LENGTH_SEPARATOR)?;
        let length = length.trim();
        let length = length.parse().ok().or_else(|| self.lengths.get(length).copied())?;
        Some((element.trim(), length))
    }

    /// Returns a Rust expression of the value of type `ty` that C reads from `bytes` at `at` (little-endian), marking each byte read in `read`.
    ///
    /// None where the layout is not known here.
    fn read_value(&self, ty: &str, bytes: &[u8], at: usize, read: &mut [bool]) -> Option<String> {
        let ty = ty.trim();
        let integer = |size: usize, read: &mut [bool]| -> Option<u64> {
            let mut value = 0_u64;
            for index in (0..size).rev() {
                value = (value << 8) + u64::from(*bytes.get(at + index)?);
                *read.get_mut(at + index)? = true;
            }
            Some(value)
        };
        match ty {
            integer_type if rust_types::INTEGERS.contains(&integer_type) => {
                let (size, _) = self.layout(ty)?;
                return integer(size, read).map(|value| format!("{value:#x}_{ty}"));
            }
            float_type if rust_types::FLOATS.contains(&float_type) => {
                let (size, _) = self.layout(ty)?;
                return integer(size, read).map(|value| format!("{ty}::from_bits({value:#x})"));
            }
            _ => {}
        }
        if let Some((element, length)) = self.array_of(ty) {
            let (size, _) = self.layout(element)?;
            let items: Option<Vec<String>> = (0..length).map(|index| self.read_value(element, bytes, at + index * size, read)).collect();
            return items.map(|items| format!("[{}]", items.join(NAME_LIST_SEPARATOR)));
        }
        if let Some(inner) = self.inner.get(ty) {
            return self.read_value(inner, bytes, at, read).map(|value| format!("{ty}({value})"));
        }
        let (fields, union) = self.structs.get(ty)?;
        let mut offset = 0_usize;
        let mut parts = Vec::new();
        for (name, field) in fields {
            let (field_size, field_align) = self.layout(field)?;
            let field_at = if *union { 0 } else { offset.next_multiple_of(field_align) };
            parts.push(format!("{name}: {}", self.read_value(field, bytes, at + field_at, read)?));
            offset = field_at + field_size;
        }
        Some(format!("{ty} {{ {} }}", parts.join(NAME_LIST_SEPARATOR)))
    }

    /// Returns a Rust expression of type `ty` that is all zero bytes, made only of literals.
    ///
    /// A structure's fields are each zero; a union has none, since its Rust form is no structure.
    pub(super) fn zero(&self, ty: &str) -> Option<String> {
        let ty = ty.trim();
        if rust_types::INTEGERS.contains(&ty) {
            return Some(format!("0_{ty}"));
        }
        if rust_types::FLOATS.contains(&ty) {
            return Some(format!("0.0_{ty}"));
        }
        if ty == rust_types::BOOL {
            return Some("false".to_string());
        }
        if let Some((element, _)) = ty.strip_prefix(LIST_OPEN).and_then(|rest| rest.strip_suffix(LIST_CLOSE)).and_then(|inner| inner.rsplit_once(LENGTH_SEPARATOR)) {
            return self.zero(element).map(|value| format!("core::array::from_fn(|_| {value})"));
        }
        // (An enumeration is a newtype of its integer too.)
        if self.newtypes.contains(ty) {
            return Some(format!("{ty}(0)"));
        }
        let (fields, union) = self.structs.get(ty)?;
        if *union {
            return None;
        }
        let parts: Option<Vec<String>> = fields.iter().map(|(name, field)| self.zero(field).map(|value| format!("{name}: {value}"))).collect();
        parts.map(|parts| format!("{ty} {{ {} }}", parts.join(NAME_LIST_SEPARATOR)))
    }

    /// Returns the text an answer's line shows (`answer_summary`) of `known`'s value of type `ty`.
    ///
    /// Any enumeration value, as the recorder answers; `drawn`: the values its source drew before it, moved past those it
    /// draws. None where it is not known here (a C union).
    pub(super) fn known_text(&self, ty: &str, drawn: &mut usize) -> Option<String> {
        let ty = ty.trim();
        if rust_types::INTEGERS.contains(&ty) {
            return Some(next_drawn(drawn).to_string());
        }
        if rust_types::FLOATS.contains(&ty) {
            return Some(format!("{}.5", next_drawn(drawn)));
        }
        if ty == rust_types::BOOL {
            return Some("true".to_string());
        }
        if ty.ends_with("CString") {
            return Some(format!("{KNOWN_TEXT:?}"));
        }
        if let Some(element) = ty.strip_prefix(LIST_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
            return self.known_text(element, drawn).map(|value| format!("[{value}]"));
        }
        if ty == "Option<std::ffi::CString>" {
            return Some(format!("Some({KNOWN_TEXT:?})"));
        }
        if ty.starts_with(OPTION_START) {
            return Some(rust_types::NONE_TEXT.to_string());
        }
        if let Some((element, length)) = self.array_of(ty) {
            let items: Option<Vec<String>> = (0..length).map(|_| self.known_text(element, drawn)).collect();
            return items.map(|items| format!("[{}]", items.join(NAME_LIST_SEPARATOR)));
        }
        if self.values.contains_key(ty) || self.newtypes.contains(ty) {
            return Some(format!("{}({})", debug_name(ty), next_drawn(drawn)));
        }
        let bare = match ty.split_once(GENERIC_OPEN) {
            Some((bare, "'_, Self::Api>" | "'_, Self>" | "'a, A>")) => bare,
            _ => ty,
        };
        let (fields, union) = self.structs.get(bare)?;
        if *union {
            return None;
        }
        let parts: Option<Vec<String>> = fields.iter().map(|(name, field)| self.known_text(field, drawn).map(|value| format!("{name}: {value}"))).collect();
        let shown = struct_text(bare, &parts?);
        // A structure that holds an object is summarized as one (its values drawn all the same).
        Some(if ty.contains(API_ITSELF) { AN_OBJECT_TEXT.to_string() } else { shown })
    }

    /// Returns the text an answer's line shows of `zero`'s value of type `ty`.
    ///
    /// A type's default, `Default` of a structure that derives it (an optional value none, a list empty); none where it is
    /// not known here (a C union).
    pub(super) fn zero_text(&self, ty: &str) -> Option<String> {
        let ty = ty.trim();
        if rust_types::INTEGERS.contains(&ty) {
            return Some("0".to_string());
        }
        if rust_types::FLOATS.contains(&ty) {
            return Some("0.0".to_string());
        }
        if ty == rust_types::BOOL {
            return Some("false".to_string());
        }
        if ty.starts_with(OPTION_START) {
            return Some(rust_types::NONE_TEXT.to_string());
        }
        if ty.starts_with(LIST_START) {
            return Some("[]".to_string());
        }
        if let Some((element, length)) = self.array_of(ty) {
            let items: Option<Vec<String>> = (0..length).map(|_| self.zero_text(element)).collect();
            return items.map(|items| format!("[{}]", items.join(NAME_LIST_SEPARATOR)));
        }
        if self.newtypes.contains(ty) {
            return Some(format!("{}(0)", debug_name(ty)));
        }
        let (fields, union) = self.structs.get(ty)?;
        if *union {
            return None;
        }
        let parts: Option<Vec<String>> = fields.iter().map(|(name, field)| self.zero_text(field).map(|value| format!("{name}: {value}"))).collect();
        Some(struct_text(ty, &parts?))
    }
}

/// The text of every known C string the recorder answers (`known`); `known_text` shows its `Debug`, the text quoted.
const KNOWN_TEXT: &str = "known";

/// What an answer's line shows of an object (`AN_OBJECT` of the suite): its identity is no value to compare.
pub(super) const AN_OBJECT_TEXT: &str = "an object";

/// Draws the next value of a source that drew `drawn` before (`KNOWN_VALUES`): 1, 2 and on to `i8::MAX`, then 1 again.
fn next_drawn(drawn: &mut usize) -> usize {
    let value = *drawn % usize::from(i8::MAX.unsigned_abs()) + 1;
    *drawn += 1;
    value
}

/// Returns the name `Debug` shows of the structure or newtype at `path`: its last segment.
fn debug_name(path: &str) -> &str {
    path.rsplit(PATH_SEPARATOR).next().unwrap_or(path)
}

/// Returns the `Debug` text of the structure at `path` whose fields show as `parts` (`name: value`).
fn struct_text(path: &str, parts: &[String]) -> String {
    if parts.is_empty() {
        return debug_name(path).to_string();
    }
    format!("{} {{ {} }}", debug_name(path), parts.join(NAME_LIST_SEPARATOR))
}

/// Sets the writer's shapes of the set's plain data once, after the interface crates are written and before any glue.
///
/// The shapes are the structures' fields, the enumerations and the newtypes, read from the interface crates
/// (`shapes_of`), which no glue writes.
pub(in crate::emit) fn read_shapes(writer: &Writer<'_, '_>, crates: &Path) {
    *writer.shapes.borrow_mut() = codecs(writer, crates).shapes;
}

/// Sets the writer's structure values from the set's crates (zero bytes as literals, a decoder of zero bytes, or `Default`).
pub(super) fn struct_values(writer: &Writer<'_, '_>, crates: &Path) {
    let codecs = codecs(writer, crates);
    let mut values = writer.struct_values.borrow_mut();
    values.clear();
    for path in &codecs.defaults {
        values.insert(path.clone(), DEFAULT_VALUE.to_string());
    }
    // A structure of zero bytes as literals, which needs no decoder; a decoder of zero bytes only where none can be
    // written (a union).
    for path in codecs.shapes.structs.keys() {
        if let Some(zero) = codecs.shapes.zero(path) {
            values.entry(path.clone()).or_insert(zero);
        }
    }
    for (path, (module, ident, size)) in &codecs.decoders {
        values.entry(path.clone()).or_insert_with(|| format!("{module}::decode_{ident}(&[u8::MIN; {size}])"));
    }
}

/// Returns the path of the data module of the API crate in `folder` from an implementation crate of the API crate in `from`.
fn data_module_path(folder: &str, from: &str) -> String {
    if folder == from { "../direct/data.rs".to_string() } else { format!("../../../{folder}/implementation/direct/data.rs") }
}

/// Reads the decoders and `Default` structures the set's crates were written with.
fn codecs(writer: &Writer<'_, '_>, crates: &Path) -> Codecs {
    let g = writer.g;
    let mut decoders = BTreeMap::new();
    let mut defaults = BTreeSet::new();
    let mut newtypes = BTreeSet::new();
    let mut modules = Vec::new();
    for spec in g.apis.iter() {
        for (file, module) in [("structures.rs", "structures"), ("enumerations.rs", "enumerations")] {
            let Ok(text) = std::fs::read_to_string(crates.join(spec.folder).join(file)) else { continue };
            for rest in text.lines().filter_map(|line| line.strip_prefix(PUBLIC_STRUCT)) {
                let name: String = rest.chars().take_while(|c| names::in_a_word(*c)).collect();
                let field = rest[name.len()..].trim_start_matches("(pub ").trim_end_matches(");");
                // (Only a tuple structure's one field, `(pub u32);`, trims to an integer's name.)
                if rust_types::INTEGERS.contains(&field) {
                    newtypes.insert(format!("{}::{module}::{name}", alias(spec)));
                }
            }
        }
        if let Ok(text) = std::fs::read_to_string(crates.join(spec.folder).join("structures.rs")) {
            let mut derives_default = false;
            for line in text.lines() {
                if line.starts_with("#[derive(") {
                    derives_default = line.contains("Default");
                } else if let Some(rest) = line.strip_prefix(PUBLIC_STRUCT) {
                    let name: String = rest.chars().take_while(|c| names::in_a_word(*c)).collect();
                    if derives_default {
                        defaults.insert(format!("{}::structures::{name}", alias(spec)));
                    }
                    derives_default = false;
                }
            }
        }
        let data = crates.join(spec.folder).join(IMPLEMENTATIONS_FOLDER).join(DIRECT_FOLDER).join("data.rs");
        let Ok(text) = std::fs::read_to_string(&data) else { continue };
        let module = format!("data_{}", names::crate_name(spec.folder));
        let mut size = 0;
        let mut used = false;
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("/// Reads `")
                && let Some((_, after)) = rest.split_once("` from the ")
            {
                size = after.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0);
            } else if let Some(rest) = line.strip_prefix("pub fn decode_")
                && let Some((ident, after)) = rest.split_once("(bytes: &[u8]) -> ")
            {
                let path = after.trim_end_matches(BLOCK_OPEN).trim().to_string();
                if size > 0 && !path.contains(GENERIC_OPEN) {
                    decoders.entry(path).or_insert_with(|| (module.clone(), ident.to_string(), size));
                    used = true;
                }
            }
        }
        if used {
            modules.push((module, spec.folder.to_string()));
        }
    }
    let shapes = shapes_of(g, crates, &newtypes);
    Codecs { decoders, defaults, modules, shapes }
}

/// The test of the choices a driver's fuzz makes, by its API's folder.
const CHOICE_TESTS: [(&str, &str); 2] = [
    (crate::api::DIRECTX_GRAPHICS_INFRASTRUCTURE.folder, include_str!("../harness/hostile/dxgi_choices.rs")),
    (crate::api::DIRECT3D_11.folder, include_str!("../harness/hostile/direct3d_11_choices.rs")),
];

/// The test that the driver's notes of known arguments are what each argument is, by its API's folder.
const NOTED_TESTS: [(&str, &str); 3] = [
    (crate::api::DIRECTX_GRAPHICS_INFRASTRUCTURE.folder, include_str!("../harness/hostile/dxgi_noted.rs")),
    (crate::api::DIRECT3D_11.folder, include_str!("../harness/hostile/direct3d_11_noted.rs")),
    (crate::api::DIRECT3D_12.folder, include_str!("../harness/hostile/direct3d_12_noted.rs")),
];

/// The test that every method and argument is listed, or left out by name, of every hostile crate.
const LISTED_TEST: &str = include_str!("../harness/hostile/listed.rs");

/// Writes API `api`'s hostile crate under its folder, and returns the report's line.
pub(in crate::emit) fn write_hostile(writer: &Writer<'_, '_>, api: usize, crate_folder: &Path) -> Result<String, String> {
    let g = writer.g;
    writer.current.set(api);
    let spec = g.apis[api];
    let crates = crate_folder.parent().ok_or("no crates folder")?;
    let codecs = codecs(writer, crates);
    struct_values(writer, crates);
    writer.hostile.set(true);
    let recorder = writer.recorder(api);
    writer.hostile.set(false);
    writer.struct_values.borrow_mut().clear();
    writer.current.set(api);
    let (driver, calls, makers) = writer.driver(api, &codecs);
    // The rows that answer for the system (src/api.rs): a call reaching the implementation with other arguments is one
    // the glue let through.
    let mut answered: Vec<String> = Vec::new();
    for other in g.apis.iter() {
        for pin in other.pins {
            if let crate::api::Hold::Answers { value, .. } = pin.hold {
                let line = format!("    (\"{}\", \"{value}\"),", pin.method);
                if !answered.contains(&line) {
                    answered.push(line);
                }
            }
        }
    }
    let answered = format!("/// The methods a row answers for the system, and the argument it answers with (src/api.rs).\npub const ANSWERED: &[(&str, &str)] = &[\n{}\n];\n", answered.join(LINE_BREAK));
    let mut text = format!("{recorder}\n{answered}\n{driver}");
    // The recorder's names become the hostile implementation's.
    text = text.replace("Recorder", "HostileLibrary").replace("Recorded", "Hostile").replace("_recorder", "_hostile").replace("recorder", "hostile implementation");
    text = text.replacen("//! A recording implementation of", "//! The hostile implementation (src/glue_hostile.rs) of", 1);
    let mut modules = String::new();
    for (module, folder) in &codecs.modules {
        let _ = writeln!(modules, "#[path = \"{}\"]\nmod {module};", data_module_path(folder, spec.folder));
    }
    // After the inner attributes: the data modules, and the imports of every crate named.
    let mut imports: Vec<String> = Vec::new();
    for other in g.apis.iter() {
        let named = |needle: &str| text.lines().any(|line| !line.starts_with("use ") && !line.starts_with("//") && line.contains(needle));
        if named(&format!("{}::", alias(other))) {
            imports.push(format!("use {} as {};", names::crate_name(&package(other)), alias(other)));
        }
        if named(&format!("{}::", hostile_alias(other.folder))) {
            imports.push(format!("use {}_hostile as {};", names::crate_name(&package(other)), hostile_alias(other.folder)));
        }
        if named(&format!("{}::", direct_alias(other.folder))) {
            imports.push(format!("use {}_direct as {};", names::crate_name(&package(other)), direct_alias(other.folder)));
        }
    }
    let lines: Vec<&str> = text.lines().collect();
    let at = lines.iter().position(|line| !(line.starts_with("//!") || line.starts_with("#![") || line.is_empty())).unwrap_or(lines.len());
    let mut out = lines[..at].join(LINE_BREAK);
    out = out.replace("#![allow(unused_variables, unused_imports, clippy::let_unit_value, clippy::unit_arg, clippy::new_without_default, reason = \"generated: every method has the same shape\")]", "#![allow(unused_variables, unused_imports, dead_code, unreachable_code, clippy::let_unit_value, clippy::unit_arg, clippy::new_without_default, clippy::redundant_closure_call, clippy::too_many_lines, clippy::unnecessary_lazy_evaluations, clippy::option_map_unit_fn, reason = \"generated: every method and call has the same shape\")]");
    let _ = write!(out, "\n{modules}\n{}\n\n{}\n", imports.join(LINE_BREAK), lines[at..].join(LINE_BREAK));
    out.push_str(HOSTILE_WHEN_TESTS);
    let folder = crate_folder.join(IMPLEMENTATIONS_FOLDER).join(HOSTILE_FOLDER);
    std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    std::fs::write(folder.join("hostile.rs"), &out).map_err(|error| error.to_string())?;
    let mut manifest = format!(
        "[package]\nname = \"{}-hostile\"\ndescription = \"A hostile implementation of {}'s traits and a driver of every method through both glues, for tests only.\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"hostile.rs\"\n\n[dependencies]\n",
        package(spec),
        spec.folder
    );
    for other in g.apis.iter() {
        let _ = writeln!(manifest, "{} = {{ path = \"../../../{}\" }}", package(other), other.folder);
        let _ = writeln!(manifest, "{}-direct = {{ path = \"../../../{}/implementation/direct\" }}", package(other), other.folder);
        // Every other API's hostile crate; the ones this crate's code does not name are dropped with the other unused
        // dependencies (src/emit.rs `drop_unused_dependencies`).
        if other.folder != spec.folder {
            let _ = writeln!(manifest, "{}-hostile = {{ path = \"../../../{}/implementation/hostile\" }}", package(other), other.folder);
        }
    }
    let _ = writeln!(manifest, "wcontainers-volatile-bytes = {{ path = \"../../../volatile-bytes\" }}");
    // (Only the crate's own tests make a slice.)
    let _ = writeln!(manifest, "{MEMORY_WRITE_LOGS_DEPENDENCY}\n{ATOMIC_INVARIANT_DEPENDENCY}\n\n[dev-dependencies]\n{SUITE_CHECKS_PACKAGE} = {{ path = \"../../../{SUITE_CHECKS_FOLDER}\" }}\n{EXCLUSIVE_SLICE_DEPENDENCY}");
    manifest.push_str("\n[lints]\nworkspace = true\n");
    std::fs::write(folder.join(MANIFEST_FILE), manifest).map_err(|error| error.to_string())?;
    if lies_tested(spec.folder) {
        let tests = folder.join(TESTS_FOLDER);
        std::fs::create_dir_all(&tests).map_err(|error| error.to_string())?;
        std::fs::write(tests.join("lies.rs"), super::write::serialized(include_str!("../harness/hostile/lies.rs"))).map_err(|error| error.to_string())?;
        std::fs::write(tests.join("effects.rs"), super::write::serialized(include_str!("../harness/hostile/effects.rs"))).map_err(|error| error.to_string())?;
        std::fs::write(tests.join("planned.rs"), super::write::serialized(include_str!("../harness/hostile/planned.rs"))).map_err(|error| error.to_string())?;
    }
    // What the crate lists and notes, each in a test binary of its own: the notes are the whole program's. (Direct3D 12's
    // choices are in its fuzz, below.)
    let of_this = |tests: &[(&'static str, &'static str)]| tests.iter().find(|(folder, _)| *folder == spec.folder).map(|(_, text)| (*text).to_string());
    let listed = LISTED_TEST.replace("HOSTILE_CRATE", &format!("{}_hostile", names::crate_name(&package(spec)))).replace("API_ALIAS", &alias(spec));
    for (file, text) in [("listed.rs", Some(listed)), ("choices.rs", of_this(&CHOICE_TESTS)), ("noted.rs", of_this(&NOTED_TESTS))] {
        let Some(text) = text else { continue };
        let tests = folder.join(TESTS_FOLDER);
        std::fs::create_dir_all(&tests).map_err(|error| error.to_string())?;
        std::fs::write(tests.join(file), format!("//! {}\n//!\n{text}", crate::emit::HEADER)).map_err(|error| error.to_string())?;
    }
    // The descriptor line's API: its driver fuzzed through both glues, descriptors of every heap held at random indices.
    if writer.descriptor_kinds(api).is_some() {
        let tests = folder.join(TESTS_FOLDER);
        std::fs::create_dir_all(&tests).map_err(|error| error.to_string())?;
        std::fs::write(tests.join("fuzz.rs"), format!("//! {}\n//!\n{}", crate::emit::HEADER, super::write::serialized(include_str!("../templates/direct3d-12-direct/fuzz.rs")))).map_err(|error| error.to_string())?;
    }
    Ok(format!("HOSTILE {}: driver calls {calls}, makers {makers}\n", spec.folder))
}

/// The conformance suite's fixed part: what a drive counted, makers that may panic, and honest bytes for the caller's.
///
/// The rest of `every_limit_holds_through_both_glues` after its report: what it found, then each finding asserted none.
///
/// `@FOLDER@` is the API's folder.
const LIMIT_ASSERTIONS: &str = r#"    println!("LIMITS @FOLDER@: {} counts a glue limits driven through both glues ({} lines), {} not driven; differing at the limit {}, never reaching the implementation at it {}, wrong one past it {}", LIMITS.len(), report.lengths.0, LIMITS_NOT_DRIVEN.len(), report.differing.len(), report.unreached.len(), report.wrong_past.len());
    for line in report.differing.iter().chain(&report.wrong_past) {
        println!("LIMIT DIFFERS {line}");
    }
    for label in &report.unreached {
        println!("LIMIT UNREACHED {label}");
    }
    assert_limits_hold(&report);
    // (An API whose suite drives no limit has no comparison to check.)
    if !LIMITS.is_empty() {
        a_changed_argument_at_the_limit_is_reported(&api, &reference, logged, since, lists);
        a_changed_line_of_the_limit_drive_is_reported(&wanted, &got, &past);
    }
}
"#;

/// The limit drive's comparison, its assertion, and the checks that the comparison sees each change of the drive's lines.
///
/// `@TOP@` is the API's top-level trait.
const LIMIT_REPORT: &str = r#"/// Asserts that the limit drive's comparison found nothing (`compare_limits`).
fn assert_limits_hold(report: &checks::LimitReport) {
    assert_eq!(report.lengths.0, report.lengths.1, "through both glues, a different number of lines");
    assert_eq!(report.differing, Vec::<String>::new(), "at the limit, an answer or an argument differs through both glues");
    assert_eq!(report.unreached, Vec::<String>::new(), "at the limit, a call never reached the implementation");
    assert_eq!(report.wrong_past, Vec::<String>::new(), "one past the limit, a call reached the implementation or answered otherwise");
}

/// Checks that `assert_limits_hold` fails on `report`, which a change made: `what` names the change.
fn assert_limits_fail(report: &checks::LimitReport, what: &str) {
    let held = std::panic::catch_unwind(|| assert_limits_hold(report)).is_ok();
    assert!(!held, "with {what}, the limit drive's assertion passes");
}

/// Returns the label of every call of the limit drive, in its order (`LIMITS`).
fn limit_labels() -> Vec<String> {
    LIMITS.iter().map(|(place, what, _, _)| limit_label(place, what)).collect()
}

/// Runs the limit drive on `reference` directly, then through both glues (`api`) at each limit and one past it: the
/// lines of each, in that order, for `compare_limits`.
fn limit_lines<A: @TOP@, R: @TOP@>(api: impl Fn() -> A, reference: R, logged: fn() -> usize, since: fn(usize) -> Vec<String>, lists: fn(Option<u32>)) -> (Vec<String>, Vec<String>, Vec<String>) {
    let wanted = limits_received_of(reference, false, logged, since, lists);
    let got = limits_received_of(api(), false, logged, since, lists);
    let past = limits_received_of(api(), true, logged, since, lists);
    (wanted, got, past)
}

/// How `changed_since` changes the lines it reads now.
static CHANGE: std::sync::Mutex<Change> = std::sync::Mutex::new(Change::Unchanged);

/// Sets how `changed_since` changes the lines it reads from now on.
fn change_to(change: Change) {
    *CHANGE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = change;
}

/// The implementation's own log of arguments, which `changed_since` reads.
static UNCHANGED_SINCE: std::sync::Mutex<Option<fn(usize) -> Vec<String>>> = std::sync::Mutex::new(None);

/// Returns the implementation's log of arguments after the first `from`, changed as `CHANGE` says (`changed`).
///
/// It is what the implementation would have received from a glue that passed an argument otherwise.
fn changed_since(from: usize) -> Vec<String> {
    let since = *UNCHANGED_SINCE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let change = *CHANGE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    changed(change, since.map(|since| since(from)).unwrap_or_default())
}

/// Checks that the limit comparison reports each change of what the implementation received through both glues.
///
/// Every line changed at the limit (a digit, then a character added) makes every call differ and nothing else; every
/// line under no method's place, or under a longer method's name, also leaves every call unreached; a line added one
/// past the limit makes every call not asked how many first reach the implementation. Each change fails the assertion.
fn a_changed_argument_at_the_limit_is_reported<A: @TOP@, R: @TOP@>(api: impl Fn() -> A, reference: impl Fn() -> R, logged: fn() -> usize, since: fn(usize) -> Vec<String>, lists: fn(Option<u32>)) {
    *UNCHANGED_SINCE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(since);
    let every = limit_labels();
    let unasked: Vec<String> = LIMITS.iter().filter(|(_, _, _, asked_first)| !asked_first).map(|(place, what, _, _)| format!("{}: the implementation received something", limit_label(place, what))).collect();
    let none = Vec::<String>::new();
    // Each case: the change at the limit, the change one past it, and the labels differing, unreached and wrong past it.
    let cases = [
        (Change::DigitChanged, Change::Unchanged, &every, &none, &none),
        (Change::CharacterAdded, Change::Unchanged, &every, &none, &none),
        (Change::PlaceRenamed, Change::Unchanged, &every, &every, &none),
        (Change::PlaceLengthened, Change::Unchanged, &every, &every, &none),
        (Change::Unchanged, Change::LineAdded, &none, &none, &unasked),
    ];
    for (at_limit, one_past, differing, unreached, wrong_past) in cases {
        change_to(Change::Unchanged);
        let runs = std::sync::atomic::AtomicBool::new(false);
        let (wanted, got, past) = limit_lines(
            || {
                let past = runs.swap(true, std::sync::atomic::Ordering::SeqCst);
                change_to(if past { one_past } else { at_limit });
                api()
            },
            reference(),
            logged,
            changed_since,
            lists,
        );
        change_to(Change::Unchanged);
        let report = compare_limits(&wanted, &got, &past, &LIMITS);
        println!("LIMIT CHANGE {at_limit:?} then {one_past:?}: {} calls, {} differing, {} unreached, {} wrong past the limit", every.len(), report.differing_labels.len(), report.unreached.len(), report.wrong_past.len());
        assert!(!every.is_empty(), "the limit drive makes no call");
        assert_eq!(&report.differing_labels, differing, "changed {at_limit:?} at the limit, the calls reported differing");
        assert_eq!(&report.unreached, unreached, "changed {at_limit:?} at the limit, the calls reported unreached");
        assert_eq!(&report.wrong_past, wrong_past, "changed {one_past:?} past the limit, the calls reported wrong");
        assert_limits_fail(&report, &format!("{at_limit:?} at the limit and {one_past:?} past it"));
    }
    *UNCHANGED_SINCE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

/// Checks that the limit comparison reports each change of the drive's own lines, made to the lines `wanted`, `got`
/// and `past` that the glues held: a line through both glues dropped at the end, or one added, changes only the counts
/// of lines; the first line each call's implementation received named under no method's place in both drives makes only
/// every call unreached; each refused answer one past the limit changed makes each call of one reported wrong. Each
/// fails the assertion.
fn a_changed_line_of_the_limit_drive_is_reported(wanted: &[String], got: &[String], past: &[String]) {
    let dropped = compare_limits(wanted, &got[..got.len().saturating_sub(1)], past, &LIMITS);
    assert_eq!(dropped.lengths, (got.len().saturating_sub(1), wanted.len()), "a line dropped, the counts of lines");
    assert_limits_fail(&dropped, "a line dropped at the limit");
    let mut longer = got.to_vec();
    longer.push(NO_PLACE.to_string());
    let added = compare_limits(wanted, &longer, past, &LIMITS);
    assert_eq!(added, checks::LimitReport { lengths: (got.len() + 1, wanted.len()), ..checks::LimitReport::default() }, "a line added, the report");
    assert_limits_fail(&added, "a line added at the limit");
    // The first line each call's implementation received named under no method's place, alike in both drives.
    let elsewhere = |lines: &[String]| -> Vec<String> { lines.iter().map(|line| line.replacen(&format!("{}[\"", checks::RECEIVED), &format!("{}[\"{NO_PLACE}", checks::RECEIVED), 1)).collect() };
    let unreached = compare_limits(&elsewhere(wanted), &elsewhere(got), past, &LIMITS);
    assert_eq!(unreached, checks::LimitReport { lengths: (got.len(), wanted.len()), unreached: limit_labels(), ..checks::LimitReport::default() }, "every call reaching another method alike in both drives, the report");
    assert_limits_fail(&unreached, "every call reaching another method at the limit");
    let answered: Vec<String> = LIMITS.iter().filter_map(|(place, what, answer, _)| answer.map(|answer| format!("{}: answered {place} -> {answer}{NO_PLACE}, not {answer}", limit_label(place, what)))).collect();
    let changed_answers = compare_limits(wanted, got, &answers_changed(past, &LIMITS), &LIMITS);
    println!("LIMIT LINES CHANGED: {} lines dropped to {}, added to {}; {} answers changed past the limit, {} reported", got.len(), dropped.lengths.0, added.lengths.0, answered.len(), changed_answers.wrong_past.len());
    assert!(!answered.is_empty(), "no call of the limit drive has a refused answer");
    assert_eq!(changed_answers.wrong_past, answered, "the answers changed past the limit, the calls reported wrong");
    assert_limits_fail(&changed_answers, "every refused answer changed past the limit");
}
"#;

/// The recorder's own tests of its answers, after the suite's run on it.
///
/// `@SUITE@` is the suite's crate, `@VALUE@` the recorder's value, `@CHECKS@` the crate of the suites' checks.
const RECORDER_KNOWN_ANSWERS: &str = r#"
/// Checks that every answer of the recorder's that both glues carry holds known values: no number in it is zero
/// (`holds_a_zero`), an answer of one number is the method's first known value (`not_first_known_values`), and the
/// caller's bytes it wrote are the known bytes of the first salt (`not_known_bytes`).
///
/// Every such answer holds known values, never a type's default (recorder.rs `KnownValues`), so that a glue zeroing one
/// is seen, and a method draws them from a new source, so that one that drew another value first is seen; a method the
/// suite compares no answer of is held by `every_answer_not_compared_holds_the_recorders_values`.
#[test]
fn every_answer_holds_known_values() {
    let answers = @SUITE@::answers_of(@VALUE@);
    let zeros: Vec<&String> = answers.iter().filter(|line| @CHECKS@::holds_a_zero(line)).collect();
    let (numbers, other) = @CHECKS@::not_first_known_values(&answers);
    let (written, other_bytes) = @CHECKS@::not_known_bytes(&answers);
    println!("ANSWERS OF KNOWN VALUES: {} answers, {} of one number, {} holding a zero, {} of one number not the first known value, {} of written bytes, {} not the known bytes", answers.len(), numbers, zeros.len(), other.len(), written, other_bytes.len());
    assert!(!answers.is_empty(), "the recorder answered nothing");
    assert_eq!(zeros, Vec::<&String>::new(), "an answer of the recorder's holds a zero");
    assert_eq!(other, Vec::<String>::new(), "an answer of one number is not the first known value");
    assert_eq!(other_bytes, Vec::<String>::new(), "the caller's bytes written are not the known bytes of the first salt");
}
"#;

/// The recorder's test of its answers to the methods the suite compares no answer of (src/glue_hostile.rs `compared`).
///
/// `@SUITE@`, `@VALUE@` and `@CHECKS@` as for `RECORDER_KNOWN_ANSWERS`.
///
/// `@CHECKS_OF_LISTS@`: a `RECORDER_HELD_LIST` of the places the suite reaches that have an answer, a `RECORDER_LOGGED_LIST`
/// of those of no result, and a `RECORDER_NONE_MAKES` of those it reaches by nothing, each where it holds a place.
const RECORDER_HELD_ANSWERS: &str = r#"
/// Checks the recorder's answers to the methods the suite compares no answer of.
///
/// Every answer is the text of the recorder's answer (recorder.rs: E_NOTIMPL, a type's made value, or values drawn in
/// order from a new source); every call of such a method of no result is in the recorder's log; every such method is
/// reached; and each method called only on kinds the suite has no maker of is reached by nothing, so that none is left
/// unheld.
///
/// No comparison through both glues sees these answers, so that the recorder answering another value of any shape, or
/// not taking a call, is seen only here.
#[test]
fn every_answer_not_compared_holds_the_recorders_values() {
    let every = @SUITE@::every_answer_of(@VALUE@);
@CHECKS_OF_LISTS@}
"#;

/// The check of `RECORDER_HELD_ANSWERS` that each answer of a place of `@PLACES@` is its text.
///
/// `@PLACES@`: the places, each with the text an answer's line shows of the recorder's answer to it (src/glue_record.rs
/// `Answer::Shown`).
const RECORDER_HELD_LIST: &str = r#"    let places: &[(&str, &str)] = &[@PLACES@];
    let report = @CHECKS@::held_answers(&every, places);
    println!("ANSWERS NOT COMPARED: {} methods, {} answers held, {} unreached, {} other", places.len(), report.answered, report.unreached.len(), report.other.len());
    assert_eq!(report.unreached, Vec::<String>::new(), "a method the suite compares no answer of is reached by nothing");
    assert_eq!(report.other, Vec::<String>::new(), "an answer not compared is not the recorder's answer");
"#;

/// The check of `RECORDER_HELD_ANSWERS` that each call of a place of `@LOGGED@` is one entry of the recorder's log.
///
/// `@LOGGED@`: the places of no result (src/glue_record.rs `Answer::Logged`); `@RECORDER@`: the recorder's crate.
const RECORDER_LOGGED_LIST: &str = r#"    let logged: &[&'static str] = &[@LOGGED@];
    // Each call of a place logged runs while its drive holds the process alone (`alone`), so that no other test's call
    // reaches the log it reads.
    let alone = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    for &place in logged {
        let seen = std::sync::Arc::clone(&alone);
        @RECORDER@::during_next(place, move || {
            seen.fetch_add(usize::from(@CHECKS@::driving()), std::sync::atomic::Ordering::SeqCst);
        });
    }
    // The log is kept for the whole process, so that a later drive is held as the first is: each call of either drive
    // gains its place's log exactly one call, during the call (`placement`).
    for drive in ["first", "second"] {
        let (lines, held, misplaced) = @SUITE@::every_answer_and_call_of(@VALUE@, @RECORDER@::arguments_logged, @RECORDER@::arguments_since, @RECORDER@::calls);
        let not_logged = @CHECKS@::not_logged(&lines, logged, &held, &misplaced);
        println!("CALLS OF NO RESULT NOT COMPARED, {drive} drive: {} methods, {} not logged", logged.len(), not_logged.len());
        assert_eq!(not_logged, Vec::<String>::new(), "a call of a method of no result the suite compares no answer of is not its own entry of the recorder's log, exactly once");
    }
    assert_eq!(alone.load(std::sync::atomic::Ordering::SeqCst), logged.len(), "a call of a place logged ran while no drive held the process alone");
    // The check reports every call of a place logged where the log of calls gains no call of it during the call, or two.
    let never: fn(&str) -> Vec<String> = |place| vec![format!("{place}()")];
    let twice: fn(&str) -> Vec<String> = |place| {
        static READS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        vec![format!("{place}()"); READS.fetch_add(2, std::sync::atomic::Ordering::SeqCst)]
    };
    for (gained, calls) in [("none", never), ("two", twice)] {
        let (lines, held, misplaced) = @SUITE@::every_answer_and_call_of(@VALUE@, @RECORDER@::arguments_logged, @RECORDER@::arguments_since, calls);
        let answered: Vec<String> = lines.iter().filter(|line| line.contains(" -> ") && logged.iter().any(|place| line.starts_with(&format!("{place} on ")))).cloned().collect();
        assert!(!answered.is_empty(), "no call of a place logged answered");
        assert_eq!(@CHECKS@::not_logged(&lines, logged, &held, &misplaced), answered, "a log of calls gaining {gained} during each call: the calls the check reports");
    }
"#;

/// The check of `RECORDER_HELD_ANSWERS` that the places of `@NONE_MAKES@` are reached by nothing.
///
/// `@NONE_MAKES@`: the places the suite reaches by nothing (called only on kinds it has no maker of), by their constants.
const RECORDER_NONE_MAKES: &str = r#"    let none_makes: &[&str] = &[@NONE_MAKES@];
    println!("ANSWERS NOT COMPARED, reached by nothing: {} methods", none_makes.len());
    assert_eq!(@CHECKS@::unreached(&every, none_makes), none_makes.iter().map(|place| place.to_string()).collect::<Vec<String>>(), "a method of a kind the suite makes none of is reached");
"#;

/// The check that a call the implementation logs as another method's is reported misplaced.
///
/// `@TOP@` is the API's top-level trait.
const MISPLACED_CHECK: &str = r#"
/// Asserts that the drive through both glues noted what the drive made directly did (`compare_received`): no line differs
/// and as many lines were noted (`got` and `wanted` of them).
fn assert_answers_hold(differing: &[String], got: usize, wanted: usize) {
    assert_eq!(differing, &[] as &[String], "answers or arguments differ through both glues");
    assert_eq!(got, wanted, "through both glues, a different number of answers");
}

/// Checks that the comparison of every answer and argument reports each change of the lines `got` that the glues held:
/// every answer line changed (`NO_PLACE` added) makes each such line differ, and nothing else; the last line dropped
/// changes only the count of lines. Each fails the assertion.
fn an_answer_changed_through_both_glues_is_reported(got: &[String], wanted: &[String], refused: &[&str], extra: &[(&str, &str)]) {
    let changed: Vec<String> = got.iter().map(|line| if line.contains(" -> ") { format!("{line}{NO_PLACE}") } else { line.clone() }).collect();
    let expected: Vec<String> = changed.iter().zip(wanted).enumerate().filter(|(_, (line, _))| line.contains(" -> ")).map(|(at, (line, wanted_line))| format!("{at}: through both glues {line}, directly {wanted_line}")).collect();
    let (differing, _) = compare_received(&changed, wanted, refused, extra);
    println!("ANSWER CHANGE: {} answer lines changed, {} reported differing", expected.len(), differing.len());
    assert!(!expected.is_empty(), "the drive noted no answer");
    assert_eq!(differing, expected, "every answer changed, the lines reported differing");
    assert!(std::panic::catch_unwind(|| assert_answers_hold(&differing, changed.len(), wanted.len())).is_err(), "every answer changed, the assertion passes");
    let dropped = &got[..got.len().saturating_sub(1)];
    let (differing, _) = compare_received(dropped, wanted, refused, extra);
    assert_eq!(differing, Vec::<String>::new(), "the last line dropped, the lines reported differing");
    assert!(std::panic::catch_unwind(|| assert_answers_hold(&differing, dropped.len(), wanted.len())).is_err(), "the last line dropped, the assertion passes");
}
/// Asserts that no call is misplaced: each was logged under its own method (`Answers::misplaced_since`).
fn assert_placed(misplaced: &[(String, String)]) {
    assert_eq!(misplaced, &[] as &[(String, String)], "directly, a call was logged under another method than its own");
}

/// Returns one call of a place, whatever was called: a log of calls in which no call is ever new.
fn the_same_calls(place: &str) -> Vec<String> {
    vec![format!("{place}()")]
}

/// Checks that the drive reports misplaced every call the implementation logs as another method's.
///
/// With every line of the log of arguments under no method's place, then under a longer method's name that starts with
/// the call's own, and then with no call ever new in the log of calls, every call the check holds is reported, the
/// check holds at least one, and the assertion fails.
fn a_misplaced_call_is_reported<R: @TOP@>(reference: impl Fn() -> R, logged: fn() -> usize, since: fn(usize) -> Vec<String>, calls: fn(&str) -> Vec<String>) {
    *UNCHANGED_SINCE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(since);
    let cases: [(&str, Change, fn(&str) -> Vec<String>); 3] = [
        ("arguments logged as another's", Change::PlaceRenamed, calls),
        ("arguments logged under a longer method's name", Change::PlaceLengthened, calls),
        ("no new call logged", Change::Unchanged, the_same_calls),
    ];
    for (what, change, calls) in cases {
        change_to(change);
        let (_, misplaced, held) = drive_received(reference(), (logged, changed_since, Some(calls)));
        change_to(Change::Unchanged);
        let reported: Vec<String> = misplaced.iter().map(|(label, _)| label.clone()).collect();
        println!("MISPLACED CHECK, {what}: {} calls held, {} reported", held.len(), reported.len());
        assert!(!held.is_empty(), "the check held no call");
        assert_eq!(reported, held, "with {what}, the calls reported misplaced are not every call held");
        assert!(std::panic::catch_unwind(|| assert_placed(&misplaced)).is_err(), "with {what}, no call is refused as misplaced");
    }
    *UNCHANGED_SINCE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}
"#;

const SUITE_BASE: &str = r#"
// The checks every suite makes on its own results, one source for every suite (component-object-model's conformance
// crate).
use wcontainers_component_object_model_conformance as checks;

use checks::{Change, Driven, NO_PLACE, Placement, answers_changed, changed, compare_limits, compare_received, equals_its_clone, every_not_called_line, failure_is_negative, limit_label, made, place_of, placement, received_line};

use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;

/// The caller's bytes: a buffer of ours, read and written in full.
#[derive(Debug, Default)]
struct SuiteBytes(std::sync::Mutex<Vec<u8>>);

/// How many bytes the suite lends where a method writes bytes of the caller's.
const LENT_BYTES: usize = 256;

fn bytes() -> SuiteBytes {
    SuiteBytes(std::sync::Mutex::new(vec![0; LENT_BYTES]))
}

impl wcontainers_volatile_bytes::VolatileBytes for SuiteBytes {
    type MemoryWriter = MemoryWriter;

    fn len(&self) -> u64 {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).len() as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, memory_writer: &mut MemoryWriter, offset: u64) -> [u8; LENGTH] {
        let mut bytes = [u8::MIN; LENGTH];
        wcontainers_volatile_bytes::VolatileBytes::read_at(self, memory_writer, offset, &mut bytes);
        bytes
    }

    /// A read past the end, which the owner's requirement rules out, takes only the bytes inside.
    fn read_at(&self, _memory_writer: &mut MemoryWriter, offset: u64, into: &mut [u8]) {
        let held = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let from = usize::try_from(offset).ok().and_then(|offset| held.get(offset..)).unwrap_or_default();
        let count = into.len().min(from.len());
        into[..count].copy_from_slice(&from[..count]);
    }
}

/// A write or a copy past the end keeps only the bytes that land inside.
impl wcontainers_volatile_bytes::VolatileBytesMut for SuiteBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, memory_writer: &mut MemoryWriter, offset: u64, bytes: [u8; LENGTH]) {
        wcontainers_volatile_bytes::VolatileBytesMut::write_at(self, memory_writer, offset, &bytes);
    }

    fn write_at(&mut self, _memory_writer: &mut MemoryWriter, offset: u64, bytes: &[u8]) {
        let mut held = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let to = usize::try_from(offset).ok().and_then(|offset| held.get_mut(offset..)).unwrap_or_default();
        let count = bytes.len().min(to.len());
        to[..count].copy_from_slice(&bytes[..count]);
    }

    fn copy_from(&mut self, memory_writer: &mut MemoryWriter, offset: u64, source: &Self, source_offset: u64, length: usize) {
        let moved: Vec<u8> = source.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().skip(usize::try_from(source_offset).unwrap_or(usize::MAX)).take(length).copied().collect();
        wcontainers_volatile_bytes::VolatileBytesMut::write_at(self, memory_writer, offset, &moved);
    }
}

/// An answer the interface promises nothing more of than its type.
fn answered<T>(answer: T) -> bool {
    drop(answer);
    true
}

/// What an answer's summary writes for an object: its identity is no value to compare.
const AN_OBJECT: &str = "an object";

/// What an answer's summary writes for no value.
const NONE: &str = "None";

/// The summary of a success holding `value`'s summary.
fn ok(value: String) -> String {
    format!("Ok({value})")
}

/// The summary of a failure: its code in hexadecimal.
fn err(code: impl core::fmt::LowerHex) -> String {
    format!("Err({code:#x})")
}

/// The summary of a value given.
fn some(value: String) -> String {
    format!("Some({value})")
}

/// The summary of a list, each element's summary in order.
fn list(each: Vec<String>) -> String {
    format!("[{}]", each.join(", "))
}

/// The summary of a tuple, each part's summary in order.
fn tuple(parts: Vec<String>) -> String {
    format!("({})", parts.join(", "))
}

/// The summary of a mapping: its pitches (its memory is compared by what the caller reads and writes).
fn mapped(row_pitch: impl core::fmt::Display, depth_pitch: impl core::fmt::Display) -> String {
    format!("MappedSubresource {{ row_pitch: {row_pitch}, depth_pitch: {depth_pitch} }}")
}

/// What each method both glues carry to the implementation answered, in the order called: the place and the answer's
/// every field (`Debug`), an object in it named only as one (its identity is no value); and the caller's bytes after a
/// method that writes them. The same drive made on an implementation directly and through both glues must give the same.
/// Apart, every call's answer, compared or not, under its place and kind (`every_answer_of`).
//
// The last three fields: every call the implementation logged as another method's (`Answers::misplaced_since`), how many
// calls of the method its log of calls held before the call, and every call that check held.
#[derive(Debug, Default)]
struct Answers(std::sync::Mutex<Vec<String>>, Option<Received>, std::sync::atomic::AtomicUsize, std::sync::Mutex<Vec<(String, u64)>>, std::sync::Mutex<Vec<String>>, std::sync::Mutex<Vec<(String, String)>>, std::sync::atomic::AtomicUsize, std::sync::Mutex<Vec<String>>);

/// The implementation's own logs, read by the drive: of the arguments it received, and of its calls by place.
///
/// How many arguments' lines so far, and those after the first n; and, where the implementation keeps one, its log of
/// calls of a place (`Interface::Method`, or an export).
type Received = (fn() -> usize, fn(usize) -> Vec<String>, Option<fn(&str) -> Vec<String>>);

impl Answers {
    fn with_received(received: Received) -> Answers {
        Answers(std::sync::Mutex::default(), Some(received), std::sync::atomic::AtomicUsize::new(0), std::sync::Mutex::default(), std::sync::Mutex::default(), std::sync::Mutex::default(), std::sync::atomic::AtomicUsize::new(0), std::sync::Mutex::default())
    }

    /// Marks where the implementation's logs stand before the drive's call labeled `label`.
    ///
    /// A label is `Interface::Method on Kind`, or the export.
    fn start_call(&self, label: &str) {
        self.start();
        if let Some((_, _, Some(calls))) = self.1 {
            self.6.store(calls(place_of(label)).len(), std::sync::atomic::Ordering::SeqCst);
        }
    }

    /// Notes the call labeled `label` as misplaced when the implementation logged it as another method's.
    ///
    /// A call is misplaced when the implementation logged arguments during it, but no line of the method's own place
    /// among them, or no new call of it in its log of calls.
    fn misplaced_since(&self, label: &str) {
        let Some((_, since, Some(calls))) = self.1 else {
            return;
        };
        let received = since(self.2.load(std::sync::atomic::Ordering::SeqCst));
        let place = place_of(label);
        let before = self.6.load(std::sync::atomic::Ordering::SeqCst);
        let found = placement(place, &received, before, calls(place).len());
        if found != Placement::NotHeld {
            self.7.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(label.to_string());
        }
        if let Placement::Misplaced(logged) = found {
            self.5.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push((label.to_string(), logged));
        }
    }

    fn misplaced(&self) -> Vec<(String, String)> {
        self.5.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }

    /// Returns the label of every call `misplaced_since` held.
    fn held(&self) -> Vec<String> {
        self.7.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }

    /// Notes a call's answer among every call's (`every_answer_of`).
    fn every(&self, line: String) {
        self.4.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(line);
    }

    /// How many of every call's answers are noted.
    fn every_len(&self) -> usize {
        self.4.lock().unwrap_or_else(std::sync::PoisonError::into_inner).len()
    }

    /// Notes among every call's answers a call that panicked, or that noted none since `noted` (skipped for want of an
    /// object: the implementation makes none of an argument's kind).
    fn every_not_called_since(&self, noted: usize, place: &str, panicked: bool) {
        if let Some(line) = every_not_called_line(place, panicked, noted, self.every_len()) {
            self.every(line);
        }
        self.misplaced_since(place);
    }

    fn every_lines(self) -> Vec<String> {
        self.4.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Marks where the implementation's log of arguments stands before a compared call.
    fn start(&self) {
        if let Some((logged, _, _)) = self.1 {
            self.2.store(logged(), std::sync::atomic::Ordering::SeqCst);
        }
    }

    fn push(&self, line: String) {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(line);
    }

    /// The caller's bytes after the method.
    fn bytes(&self, place: &str, bytes: &SuiteBytes) {
        let held = bytes.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        self.push(format!("{place} wrote {held:?}"));
    }

    fn len(&self) -> usize {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).len()
    }

    /// Notes what the implementation received during the call of `place`, when the drive reads its log of arguments.
    fn not_called_since(&self, noted: usize, place: &str) {
        // What the implementation received during the call, every argument (`received_line`).
        if let Some((_, since, _)) = self.1 {
            let logged = since(self.2.load(std::sync::atomic::Ordering::SeqCst));
            let line = received_line(place, &mut self.3.lock().unwrap_or_else(std::sync::PoisonError::into_inner), &logged);
            self.push(line);
        }
    }

    fn lines(self) -> Vec<String> {
        self.0.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
"#;

impl Writer<'_, '_> {
    /// Returns the conformance suite of API `api`.
    ///
    /// Generic over any implementation of its top trait, it makes an object of every kind it can and calls every method
    /// of every kind and every export on them, checking each answer as the interface promises (a failure negative, an
    /// object equal to its clone).
    fn suite(&self, api: usize, codecs: &Codecs) -> Option<(String, String)> {
        let g = self.g;
        let spec = g.apis[api];
        let top_name = spec.top_trait?;
        let top = format!("{}::{top_name}", alias(spec));
        let scope = self.driver_scope(api);
        self.not_compared.borrow_mut().clear();
        let generic = |k: usize| {
            let kind_api = g.apis[g.kinds[k].api];
            format!("<A as {}::{}>::{}", alias(kind_api), kind_api.top_trait.unwrap_or(""), g.kinds[k].name)
        };
        let mut text = String::new();
        let _ = writeln!(text, "//! {}\n//!\n//! The conformance suite of {}, written against the traits alone (src/glue_hostile.rs): an object of every kind\n//! the implementation makes, every method of every kind and every export called on them, each answer checked as the\n//! interface promises.\n", crate::emit::HEADER, spec.folder);
        text.push_str("#![allow(unused_variables, unused_imports, dead_code, unreachable_code, clippy::let_unit_value, clippy::unit_arg, clippy::redundant_closure_call, clippy::too_many_lines, clippy::unnecessary_lazy_evaluations, clippy::option_map_unit_fn, clippy::bool_assert_comparison, clippy::eq_op, clippy::format_in_format_args, clippy::to_string_in_format_args, reason = \"generated: every call has the same shape\")]\n\n");
        text.push_str("@IMPORTS@\n");
        text.push_str(SUITE_BASE);
        text.push_str(KNOWN_VALUES);
        let _ = writeln!(text, "\n/// One object of each kind the suite made, by kind (`k`), and a second of each kind a creation makes (`s`), so that a\n/// glue passing one object of a kind for another is seen.\nstruct Objects<A: {top}> {{\n    api: A,");
        for &k in &scope {
            let _ = writeln!(text, "    k{k}: Option<{}>,\n    s{k}: Option<{}>,", generic(k), generic(k));
        }
        let (heap_fields, heap_empty) = self.descriptor_heap_fields(api, &generic);
        text.push_str(&heap_fields.replace("    pub d", "    d"));
        let (buffer_fields, buffer_empty) = self.address_buffer_fields(api, &SUITE_BUFFERS, &generic);
        text.push_str(&buffer_fields.replace("    pub b", "    b"));
        // Last, so that it is dropped after every object: the implementation's logs are the drive's alone while any lives.
        text.push_str("    /// No other drive runs in the process while these objects live (`checks::alone`).\n    alone: std::sync::MutexGuard<'static, ()>,\n");
        let _ = writeln!(text, "}}\n\nimpl<A: {top}> Objects<A> {{\n    fn new(api: A) -> Objects<A> {{\n        Objects {{\n            api,");
        for &k in &scope {
            let _ = writeln!(text, "            k{k}: None,\n            s{k}: None,");
        }
        text.push_str(&heap_empty);
        text.push_str(&buffer_empty);
        text.push_str("            alone: checks::alone(),\n");
        let held: Vec<String> = scope.iter().map(|k| format!("self.k{k}.is_some()")).collect();
        let _ = writeln!(text, "        }}\n    }}\n\n    fn kinds_held(&self) -> usize {{\n        [{}].iter().filter(|held| **held).count()\n    }}\n}}\n", if held.is_empty() { "false".to_string() } else { held.join(NAME_LIST_SEPARATOR) });
        let mut calls: Vec<(String, String, String, String)> = Vec::new();
        let mut makers: Vec<Maker> = Vec::new();
        // The limit drive's calls (label, place, prelude, call, the limit, the answer a refused call gives) and the limits
        // it cannot reach, each with why.
        let mut limit_calls: Vec<LimitCall> = Vec::new();
        let mut limits_skipped: Vec<String> = Vec::new();
        let check = |result: &str, call: &str, scope: &[usize]| -> String {
            if result.starts_with(RESULT_START) {
                format!("failure_is_negative({call})")
            } else if matches!(self.shape(result, scope), Shape::Object { by_ref: false, .. }) {
                format!("equals_its_clone({call})")
            } else {
                format!("answered({call})")
            }
        };
        // Which answers the suite compares (`Answers`): those of a method both glues carry to the implementation, never
        // one a glue answers from its own record; by what each answer holds.
        let tally: RefCell<BTreeMap<&'static str, BTreeSet<String>>> = RefCell::new(BTreeMap::new());
        let count = |what: &'static str, place: &str| {
            tally.borrow_mut().entry(what).or_default().insert(place.to_string());
        };
        let compared = |place: &str, glued: bool, result: &str, prelude: &str, call: &str| -> String {
            let carried = self.outcomes.borrow().get(place).is_some_and(|outcome| outcome.serving.iter().any(|what| what.starts_with(GLUED)) && outcome.calling.iter().any(|what| what.starts_with(GLUED)));
            let rowed = self.g.exceptions().any(|exception| matches!(exception, Exception::Recorded { getter, .. } | Exception::Derived { getter, .. } if *getter == place));
            if !glued {
                count("not glued: refused by both glues, nothing asked of the implementation", place);
                self.not_compared.borrow_mut().push((place.to_string(), self.suite_kind.get()));
                return call.to_string();
            }
            if !carried || rowed {
                count("answered by a glue from its own record or row, never asking the implementation", place);
                self.not_compared.borrow_mut().push((place.to_string(), self.suite_kind.get()));
                return call.to_string();
            }
            let bytes = prelude.contains("let mut lying = bytes();");
            let mut lines = String::new();
            // The place by its constant in its API's `names` module.
            let named = self.text_constant(place);
            if result != UNIT {
                let (summary, what) = answer_summary(result, "&answer", "v");
                count(what, place);
                let _ = write!(lines, "answers.push(format!(\"{{}} -> {{}}\", {named}, {summary})); ");
            } else if bytes {
                count("returns nothing: compared, the caller's bytes it writes", place);
            } else {
                // Nothing comes back, but what the implementation received is still compared (`Answers`).
                count("returns nothing and writes nothing: compared, what the implementation received", place);
                let _ = write!(lines, "answers.push(format!(\"{{}} -> nothing\", {named})); ");
            }
            if bytes {
                let _ = write!(lines, "answers.bytes({named}, &lying); ");
                count("of all compared, also the caller's bytes they write", place);
            }
            if lines.is_empty() { call.to_string() } else { format!("{{ let answer = {call}; {lines}answer }}") }
        };
        for &k in &scope {
            self.suite_kind.set(Some(k));
            for (interface_key, trait_path, sig_api, method, glued) in self.kind_methods(k) {
                let place = names::path(&interface_key.1, &method.name);
                let saved = self.current.replace(sig_api);
                let (inputs, result) = self.trait_signature(method, sig_api, API_OF_AN_OBJECT, &place);
                self.current.set(saved);
                let rust_name = Self::method_name(method);
                let asked = glued.as_ref().and_then(|glued| self.asked_interface(glued, &result, &scope, Some(k)));
                // The method's call, the same in every drive of it below.
                let drive = DrivenCall { place: &place, bind: Some(k), trait_path: &trait_path, rust_name: &rust_name, inputs: &inputs, scope: &scope, riid: asked.as_ref().map(|(riid, iid)| (riid.as_str(), iid.as_str())) };
                *self.seconds.borrow_mut() = Some(Vec::new());
                let driven = self.driven_call(&drive, codecs);
                *self.seconds.borrow_mut() = None;
                if let Some((prelude, call)) = driven {
                    // The kind by its API's alias and its name (two APIs may name a kind alike: DXGI's `Device` and Direct3D
                    // 11's), each part by its constant in its API's `names` module.
                    let kind_text = names::path(&alias(g.apis[g.kinds[k].api]), &g.kinds[k].name);
                    let label = format!("{place} on {kind_text}");
                    let (named_place, named_kind) = (self.text_constant(&place), g.kind_path(k));
                    let label_value = format!("format!(\"{{}} on {{}}\", {named_place}, {named_kind})");
                    let logged = compared(&place, glued.is_some(), &result, &prelude, &every_noted(&result, &call));
                    // The null-element drive: the same call with every element of each array of objects that may each be
                    // none passed none (C's null, "unbind this slot"), which both glues must carry to the implementation as
                    // none, the call going on.
                    if glued.is_some() && inputs.iter().any(|(_, ty)| ty.contains("[Option<") || ty.trim().starts_with("Option<&[")) {
                        self.suite_none.set(true);
                        *self.seconds.borrow_mut() = Some(Vec::new());
                        let nulled = self.driven_call(&drive, codecs);
                        *self.seconds.borrow_mut() = None;
                        self.suite_none.set(false);
                        // (A nulled call always differs from the call: every case driven here has an object element or an
                        // optional list, which the nulled call passes as none.)
                        if let Some((nulled_prelude, nulled_call)) = nulled {
                            let nulled_label = format!("{label} {NULLED}");
                            let nulled_value = format!("format!(\"{{}} on {{}} {NULLED}\", {named_place}, {named_kind})");
                            let nulled_logged = compared(&place, true, &result, &nulled_prelude, &every_noted(&result, &nulled_call));
                            calls.push((label.clone(), label_value, prelude, check(&result, &logged, &scope)));
                            calls.push((nulled_label, nulled_value, nulled_prelude, check(&result, &nulled_logged, &scope)));
                        } else {
                            calls.push((label, label_value, prelude, check(&result, &logged, &scope)));
                        }
                    } else {
                        calls.push((label, label_value, prelude, check(&result, &logged, &scope)));
                    }
                }
                // The limit drive: the same method with the arrays of each count a glue limits (src/glue.rs
                // `count_limit`) at that limit, or one past it; only a method both glues carry to the implementation.
                for (count, most) in glued.iter().flat_map(|glued| (0..glued.parts.len()).filter_map(move |count| Some((count, super::count_limit(glued, count)?)))) {
                    let Some(glued) = glued.as_ref() else { continue };
                    let count_name = &method.params[count].name;
                    let label = format!("{place} count {count_name}");
                    // An object of another API's implementation logs what it receives in that implementation's log: that
                    // API's own suite drives it.
                    if g.kinds[k].api != api {
                        limits_skipped.push(format!("{label}: an object of {}'s, whose suite drives it", g.apis[g.kinds[k].api].folder));
                        continue;
                    }
                    // The trait's arguments the count is in: the arrays in it counts (each `at` elements), or the count
                    // itself when it counts arrays out (the trait takes the count).
                    let limited: Vec<(String, super::Limited)> = glued.parts.iter().filter_map(|(name, part)| match part {
                        Part::ValuesIn { count: c, .. } | Part::ObjectsIn { count: c, .. } if *c == count => Some((name.clone(), super::Limited::Array)),
                        _ => None,
                    }).chain(glued.parts.iter().enumerate().filter(|(at, _)| *at == count).filter(|_| glued.parts.iter().any(|(_, part)| matches!(part, Part::ValuesOut { count: c, by_pointer: false, .. } | Part::ObjectsOut { count: c, .. } if *c == count))).map(|(_, (name, _))| (name.clone(), super::Limited::Count))).collect();
                    // A count by pointer (a list asked how many of first): no argument carries it; the implementation's list
                    // is that long (the recorder's `answer_lists_of`, the drive's `lists`).
                    let asked_first = matches!(glued.parts[count].1, Part::CountByPointer);
                    if (limited.is_empty() && !asked_first) || !limited.iter().all(|(name, _)| inputs.iter().any(|(input, _)| input == name)) {
                        limits_skipped.push(format!("{label}: no argument of the trait carries it"));
                        continue;
                    }
                    *self.suite_limit.borrow_mut() = limited;
                    *self.seconds.borrow_mut() = Some(Vec::new());
                    let driven = self.driven_call(&drive, codecs);
                    *self.seconds.borrow_mut() = None;
                    self.suite_limit.borrow_mut().clear();
                    let Some((prelude, call)) = driven else {
                        limits_skipped.push(format!("{label}: the suite makes no element of its array"));
                        continue;
                    };
                    let logged = compared(&place, true, &result, &prelude, &call);
                    if logged == call {
                        limits_skipped.push(format!("{label}: answered by a glue, not compared"));
                        continue;
                    }
                    limit_calls.push((label, place.clone(), prelude, logged, super::limit_number(most), refused_answer(&result), asked_first));
                }
                // The same for each count a header's range bounds (src/api.rs `CountRange`): its arrays at the range's end,
                // the range's start (if any) zero, or one past the end, which both glues refuse.
                for (count, most, start, ..) in glued.iter().flat_map(|glued| glued.ranges.iter()) {
                    let Some(glued) = glued.as_ref() else { continue };
                    let label = format!("{place} range {}", method.params[*count].name);
                    if g.kinds[k].api != api {
                        limits_skipped.push(format!("{label}: an object of {}'s, whose suite drives it", g.apis[g.kinds[k].api].folder));
                        continue;
                    }
                    let mut limited: Vec<(String, super::Limited)> = glued.parts.iter().filter_map(|(name, part)| match part {
                        Part::ValuesIn { count: c, .. } | Part::ObjectsIn { count: c, .. } if *c == *count => Some((name.clone(), super::Limited::Array)),
                        _ => None,
                    }).collect();
                    // (Every array a range counts is an argument of the trait: the count is the arrays' length.)
                    limited.extend(start.map(|start| (glued.parts[start].0.clone(), super::Limited::Value("u32::MIN".to_string()))));
                    *self.suite_limit.borrow_mut() = limited;
                    *self.seconds.borrow_mut() = Some(Vec::new());
                    let driven = self.driven_call(&drive, codecs);
                    *self.seconds.borrow_mut() = None;
                    self.suite_limit.borrow_mut().clear();
                    let Some((prelude, call)) = driven else {
                        limits_skipped.push(format!("{label}: the suite makes no element of its array"));
                        continue;
                    };
                    let logged = compared(&place, true, &result, &prelude, &call);
                    if logged == call {
                        limits_skipped.push(format!("{label}: answered by a glue, not compared"));
                        continue;
                    }
                    limit_calls.push((label, place.clone(), prelude, logged, u64::from(*most), refused_answer(&result), false));
                }
                // The same for each field of a structure in that points at elements of its own counted by another field
                // (src/glue.rs `Indirect`): its elements at the glue's limit on them (`most_of`), or one past it.
                let fields: Vec<(String, String, &str)> = glued.iter().flat_map(|glued| glued.parts.iter()).flat_map(|(name, part)| match part {
                    Part::StructIn { coded, .. } => coded.indirect.iter().filter(|item| item.count.is_some()).map(|item| (name.clone(), item.rust.clone(), super::most_of(&item.what))).collect::<Vec<_>>(),
                    _ => Vec::new(),
                }).collect();
                for (name, path, most) in fields {
                    let label = format!("{place} field {name}.{path}");
                    if g.kinds[k].api != api {
                        limits_skipped.push(format!("{label}: an object of {}'s, whose suite drives it", g.apis[g.kinds[k].api].folder));
                        continue;
                    }
                    // (A structure in is always an argument of the trait.)
                    *self.suite_limit.borrow_mut() = vec![(name.clone(), super::Limited::Field(path.clone()))];
                    *self.seconds.borrow_mut() = Some(Vec::new());
                    let driven = self.driven_call(&drive, codecs);
                    *self.seconds.borrow_mut() = None;
                    self.suite_limit.borrow_mut().clear();
                    let Some((prelude, call)) = driven.filter(|(_, call)| call.contains(&format!("limited.{path} = "))) else {
                        limits_skipped.push(format!("{label}: the suite makes no element of its field"));
                        continue;
                    };
                    let logged = compared(&place, true, &result, &prelude, &call);
                    if logged == call {
                        limits_skipped.push(format!("{label}: answered by a glue, not compared"));
                        continue;
                    }
                    limit_calls.push((label, place.clone(), prelude, logged, super::limit_number(most), refused_answer(&result), false));
                }
                if let Some(glued) = glued {
                    let call = DrivenCall { place: &place, bind: Some(k), trait_path: &trait_path, rust_name: &rust_name, inputs: &inputs, scope: &scope, riid: None };
                    makers.extend(self.makers_of(&call, self.driven_call(&call, codecs).as_ref(), &result, &glued, codecs));
                }
            }
        }
        self.suite_kind.set(None);
        for function in self.exported(api) {
            let (rust_name, inputs, result) = self.export_signature(function, api);
            let asked = self.glue_of(function, &function.name).ok().and_then(|glued| self.asked_interface(&glued, &result, &scope, None));
            *self.seconds.borrow_mut() = Some(Vec::new());
            let driven = self.driven_call(&DrivenCall { place: &function.name, bind: None, trait_path: &top, rust_name: &rust_name, inputs: &inputs, scope: &scope, riid: asked.as_ref().map(|(riid, iid)| (riid.as_str(), iid.as_str())) }, codecs);
            *self.seconds.borrow_mut() = None;
            if let Some((prelude, call)) = driven {
                let logged = compared(&function.name, self.glue_of(function, &function.name).is_ok(), &result, &prelude, &every_noted(&result, &call));
                calls.push((function.name.clone(), format!("{}.to_string()", self.text_constant(&function.name)), prelude, check(&result, &logged, &scope)));
            }
            if let Ok(glued) = self.glue_of(function, &function.name) {
                let call = DrivenCall { place: &function.name, bind: None, trait_path: &top, rust_name: &rust_name, inputs: &inputs, scope: &scope, riid: None };
                makers.extend(self.makers_of(&call, self.driven_call(&call, codecs).as_ref(), &result, &glued, codecs));
            }
        }
        // The methods that create an object first, then the others that hand out an object of their own kind; only when
        // none of those makes a new one, those that hand out an interface by id: an object a creation made carries the
        // description the serving glue recorded, which the length rules read.
        makers.sort_by_key(|maker| (maker.place.contains(" for "), !maker.place.contains("::Create")));
        *self.suite_made.borrow_mut() = makers.iter().flat_map(|maker| maker.stores.iter().map(|(kind, _)| *kind)).collect();
        let _ = writeln!(text, "/// Makes an object of every kind it can, by every method that hands one out, in rounds until none is new: first by\n/// the methods that hand out an object of their own kind, then by those too that hand out an interface by id.\nfn make_all<A: {top}>(o: &mut Objects<A>) -> usize {{\n    for by_id in [false, true] {{\n    for _ in 0..6 {{\n        let before = o.kinds_held();");
        for maker in &makers {
            let mut wanted: Vec<String> = maker.stores.iter().map(|(k, _)| format!("o.k{k}.is_none()")).collect();
            if maker.place.contains(" for ") {
                wanted = vec![format!("by_id && ({})", wanted.join(" || "))];
            }
            let answer = if maker.fallible { "answer.ok()" } else { "Some(answer)" };
            let _ = writeln!(text, "        // {}\n        if {} {{\n            let answer = {{\n                let o = &*o;\n                made(|| {{\n{}        let answer = {};\n        {answer}\n                }})\n            }};", maker.place, wanted.join(" || "), maker.prelude, maker.call);
            if let [(kind, var)] = maker.stores.as_slice() {
                let _ = writeln!(text, "            if let Some({}) = answer\n                && o.k{kind}.is_none()\n            {{\n                o.k{kind} = Some({var});\n            }}\n        }}", maker.pattern);
            } else {
                let _ = writeln!(text, "            if let Some({}) = answer {{", maker.pattern);
                for (kind, var) in &maker.stores {
                    let _ = writeln!(text, "                if o.k{kind}.is_none() {{\n                    o.k{kind} = Some({var});\n                }}");
                }
                let _ = writeln!(text, "            }}\n        }}");
            }
        }
        let _ = writeln!(text, "        if o.kinds_held() == before {{\n            break;\n        }}\n    }}\n    }}");
        // A second object of each kind a creation both glues carry to the implementation makes, by the same creation (one a
        // glue refuses would make a second object directly and none through both glues).
        let carried = |place: &str| self.outcomes.borrow().get(place).is_some_and(|outcome| outcome.serving.iter().any(|what| what.starts_with(GLUED)) && outcome.calling.iter().any(|what| what.starts_with(GLUED)));
        // (A creation that hands out its object by an interface id, `... for ID`, makes a second one the same way.) A
        // creation is a method named Create or Enum (an adapter, an output: asked again, a second object of the same one,
        // which the glue must hand out as the implementation does) or an export named Create (a factory).
        let creates = |place: &str| place.contains("::Create") || place.contains("::Enum") || place.starts_with("Create");
        for maker in makers.iter().filter(|maker| creates(&maker.place) && carried(maker.place.split(" for ").next().unwrap_or_default())) {
            let [(kind, var)] = maker.stores.as_slice() else { continue };
            let answer = if maker.fallible { "answer.ok()" } else { "Some(answer)" };
            let _ = writeln!(text, "    // {}, a second time\n    if o.s{kind}.is_none() {{\n        let answer = {{\n            let o = &*o;\n            made(|| {{\n{}        let answer = {};\n        {answer}\n            }})\n        }};\n        if let Some({}) = answer {{\n            o.s{kind} = Some({var});\n        }}\n    }}", maker.place, maker.prelude, maker.call, maker.pattern);
        }
        text.push_str(&self.descriptor_users_made(api, &makers));
        text.push_str(&self.descriptor_heaps_made(api));
        text.push_str(&self.address_buffers_made(api, &SUITE_BUFFERS));
        let _ = writeln!(text, "    o.kinds_held()\n}}\n");
        let _ = writeln!(text, "/// Calls every method on every object held, and the exports, each answer checked, and notes in `answers` what each\n/// method both glues carry to the implementation answered.\nfn drive<A: {top}>(o: &Objects<A>, answers: &Answers) -> Driven {{\n    let mut driven = Driven::default();");
        for (place, value, prelude, call) in &calls {
            // Every call that was skipped or panicked is noted among every call's answers; a compared one among the compared
            // too, so that both drives line up. Each call is a block of its own, so that the bindings of one call open no
            // scope the next is nested in (a function of thousands of nested scopes overflows the compiler's stack as it
            // writes their debug information). The block binds the call's label first (`CALL_LABEL`).
            if call.contains("answers.push") || call.contains("answers.bytes") {
                let _ = writeln!(text, "    // {place}\n    {{\n    let {CALL_LABEL} = {value};\n    let noted = answers.len();\n    let every = answers.every_len();\n    let panics = driven.panicked;\n    answers.start_call(&{CALL_LABEL});\n    driven.attempt(|| {{\n{prelude}        {call}\n    }});\n    answers.not_called_since(noted, &{CALL_LABEL});\n    answers.every_not_called_since(every, &{CALL_LABEL}, driven.panicked > panics);\n    }}");
            } else {
                let _ = writeln!(text, "    // {place}\n    {{\n    let {CALL_LABEL} = {value};\n    let every = answers.every_len();\n    let panics = driven.panicked;\n    answers.start_call(&{CALL_LABEL});\n    driven.attempt(|| {{\n{prelude}        {call}\n    }});\n    answers.every_not_called_since(every, &{CALL_LABEL}, driven.panicked > panics);\n    }}");
            }
        }
        let _ = writeln!(text, "    driven\n}}\n");
        // The limit drive: each call as the drive makes it, the count's arrays (or the count) at the glue's limit or one
        // past it.
        let _ = writeln!(text, "/// The limit drive: every method both glues carry whose arrays a glue limits by a count (src/glue.rs `count_limit`), on\n/// the objects held, each such count's arrays (or the count itself, of arrays out) at the limit, or one past it (`past`);\n/// notes in `answers` what each call answered and what the implementation received.\nfn drive_limits<A: {top}>(o: &Objects<A>, answers: &Answers, past: bool, lists: fn(Option<u32>)) -> Driven {{");
        // (An API whose suite drives no limit answers that nothing was driven.)
        if limit_calls.is_empty() {
            let _ = writeln!(text, "    Driven::default()\n}}\n");
        } else {
            let _ = writeln!(text, "    let mut driven = Driven::default();");
        }
        for (label, place, prelude, call, most, _, asked_first) in &limit_calls {
            // The suite depends on no direct crate: the limit as the shift its number is (`1 << n`), or the number of a
            // range's end that is no power of two.
            let most = if most.is_power_of_two() { format!("1 << {}", most.trailing_zeros()) } else { most.to_string() };
            let (set, reset) = if *asked_first { ("        lists(Some(at_u32));\n", "        lists(None);\n") } else { ("", "") };
            // The label by the method's constant and what is limited (`limit_label`).
            let what = label.strip_prefix(&format!("{place} ")).unwrap_or(label);
            let named_place = self.text_constant(place);
            let _ = writeln!(text, "    // {label}\n    {{\n        let at: usize = ({most}) + usize::from(past);\n        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);\n{set}        let noted = answers.len();\n        answers.start();\n        driven.attempt(|| {{\n{prelude}        let _ = {call};\n        true\n        }});\n{reset}        answers.not_called_since(noted, &limit_label({named_place}, \"{what}\"));\n    }}");
        }
        if !limit_calls.is_empty() {
            let _ = writeln!(text, "    driven\n}}\n");
        }
        let rows: Vec<String> = limit_calls.iter().map(|(label, place, _, call, _, refused, asked_first)| {
            // A call of no result notes `nothing` only when it writes no caller's bytes (`compared`).
            let refused = if refused.as_deref() == Some("nothing") && !call.contains("-> nothing") { None } else { refused.clone() };
            let what = label.strip_prefix(&format!("{place} ")).unwrap_or(label);
            format!("    ({}, \"{what}\", {}, {asked_first}),", self.text_constant(place), refused.map_or(NONE_TEXT.to_string(), |text| format!("Some(\"{text}\")")))
        }).collect();
        let _ = writeln!(text, "/// The limit drive's calls, in its order: the method and what is limited (its label is the two, `limit_label`), and\n/// the answer the call gives when a glue refuses it (none where the suite notes no answer), and whether the implementation\n/// is asked how many first (a count by pointer: one past the limit it is asked that, and no more).\nconst LIMITS: [checks::Limit<'static>; {}] = [\n{}\n];\n", rows.len(), rows.join(LINE_BREAK));
        // Each by its method's constant, then what is limited and why (a line `{place} {what}: {why}`).
        let skipped: Vec<String> = limits_skipped.iter().map(|line| {
            let (place, rest) = line.split_once(' ').unwrap_or((line, ""));
            format!("    ({}, \"{rest}\"),", self.text_constant(place))
        }).collect();
        let _ = writeln!(text, "/// The counts a glue limits that the limit drive does not reach: each by its method, then what is limited and why (the C\n/// caller's limit sweep reaches the serving glue's).\npub const LIMITS_NOT_DRIVEN: [(&str, &str); {}] = [\n{}\n];\n", skipped.len(), skipped.join(LINE_BREAK));
        let _ = writeln!(text, "/// The calling glue's limit drive (`drive_limits`) on `api`, each count at its limit or one past it (`past`): what each call\n/// answered and what the implementation received, in the order called.\npub fn limits_received_of<A: {top}>(api: A, past: bool, logged: fn() -> usize, since: fn(usize) -> Vec<String>, lists: fn(Option<u32>)) -> Vec<String> {{\n    let mut o = Objects::new(api);\n    make_all(&mut o);\n    let answers = Answers::with_received((logged, since, None));\n    let driven = drive_limits(&o, &answers, past, lists);\n    assert_eq!(driven.panicked, 0, \"a call of the limit drive panicked\");\n    answers.lines()\n}}\n");
        let _ = writeln!(text, "/// Every array a glue limits by a count, through both glues (`api` gives `reference` served and called through both glues):\n/// at the limit each call reaches the implementation, and every answer and every element the implementation received is\n/// what the same call made directly gives (no method src/api.rs `SUITE_DIFFERENT` names has a count a glue limits); one\n/// past the limit the implementation receives nothing and the call answers as a glue's refusal does.\npub fn every_limit_holds_through_both_glues<A: {top}, R: {top}>(api: impl Fn() -> A, reference: impl Fn() -> R, logged: fn() -> usize, since: fn(usize) -> Vec<String>, lists: fn(Option<u32>)) {{\n    let (wanted, got, past) = limit_lines(&api, reference(), logged, since, lists);\n    let report = compare_limits(&wanted, &got, &past, &LIMITS);");
        let _ = writeln!(text, "{}", LIMIT_ASSERTIONS.replace("@FOLDER@", spec.folder));
        text.push_str(&LIMIT_REPORT.replace("@TOP@", &top));
        text.push_str(&MISPLACED_CHECK.replace("@TOP@", &top));
        let _ = writeln!(text, "/// The number of counts a glue limits, of methods the suite calls, that its limit drive drives.\npub const LIMITS_DRIVEN: usize = {};\n", limit_calls.len());
        let _ = writeln!(text, "/// The number of methods and exports the suite calls where it holds the objects and can make the arguments.\nconst CALLS: usize = {};\n", calls.len());
        let _ = writeln!(text, "/// Makes an object of every kind the implementation makes and calls every method of every kind and every export on\n/// them: no method panics, a failure is negative, an object handed out equals its clone.\npub fn every_method_answers<A: {top}>(api: A) {{\n    let mut o = Objects::new(api);\n    let kinds = make_all(&mut o);\n    let driven = drive(&o, &Answers::default());\n    println!(\"SUITE {}: kinds made {{kinds}}, calls {{CALLS}}: called {{}}, skipped {{}}, panicked {{}}\", driven.called, driven.skipped, driven.panicked);\n    assert_eq!(driven.panicked, 0, \"a method panicked\");\n    assert_eq!(driven.called + driven.skipped, CALLS, \"a call was neither made nor skipped\");\n}}\n", spec.folder);
        let _ = writeln!(text, "/// Makes an object of every kind and drives every method as `every_method_answers` does, and returns what each\n/// method both glues carry to the implementation answered, in the order called.\npub fn answers_of<A: {top}>(api: A) -> Vec<String> {{\n    let mut o = Objects::new(api);\n    make_all(&mut o);\n    let answers = Answers::default();\n    drive(&o, &answers);\n    answers.lines()\n}}\n");
        let _ = writeln!(text, "/// Makes an object of every kind and drives every method as `every_method_answers` does, and returns every call's\n/// answer, compared or not, each under its method and the kind of object it was called on (`Interface::Method on Kind`, or\n/// the export's name), in the order called; a call that panicked, or was skipped for want of an object, is noted as such.\npub fn every_answer_of<A: {top}>(api: A) -> Vec<String> {{\n    let mut o = Objects::new(api);\n    make_all(&mut o);\n    let answers = Answers::default();\n    drive(&o, &answers);\n    answers.every_lines()\n}}\n");
        let _ = writeln!(text, "/// As `every_answer_of`, with each call checked against the implementation's own logs (`Answers::misplaced_since`).\n///\n/// `logged`, `since` and `calls` read its logs of arguments and of calls. Returns every call's answer, the label of each\n/// call the check held, and each call it found misplaced.\npub fn every_answer_and_call_of<A: {top}>(api: A, logged: fn() -> usize, since: fn(usize) -> Vec<String>, calls: fn(&str) -> Vec<String>) -> (Vec<String>, Vec<String>, Vec<(String, String)>) {{\n    let mut o = Objects::new(api);\n    make_all(&mut o);\n    let answers = Answers::with_received((logged, since, Some(calls)));\n    drive(&o, &answers);\n    let held = answers.held();\n    let misplaced = answers.misplaced();\n    (answers.every_lines(), held, misplaced)\n}}\n");
        let _ = writeln!(text, "/// As `answers_of`, with what the implementation received during each compared call after its answer (`logged` and\n/// `since`: the implementation's own log of the arguments it received).\npub fn answers_received_of<A: {top}>(api: A, logged: fn() -> usize, since: fn(usize) -> Vec<String>) -> Vec<String> {{\n    drive_received(api, (logged, since, None)).0\n}}\n\n/// Returns the drive's lines made with `received`, every call logged as another method's, and every call held.\n///\n/// The lines are what each compared call answered and what the implementation received; a call is held and found\n/// misplaced as `Answers::misplaced_since` says.\nfn drive_received<A: {top}>(api: A, received: Received) -> (Vec<String>, Vec<(String, String)>, Vec<String>) {{\n    let mut o = Objects::new(api);\n    make_all(&mut o);\n    let answers = Answers::with_received(received);\n    drive(&o, &answers);\n    let misplaced = answers.misplaced();\n    let held = answers.held();\n    (answers.lines(), misplaced, held)\n}}\n\n/// Drives `api` and `reference` alike and compares, in the order called, every answer noted (field by field: `api` is\n/// `reference` served and called through both glues, so each answer must be what the implementation gave) and every\n/// argument the implementation received through both glues with what it received from the same call made directly: nothing the caller passed is dropped, zeroed or mixed up on the\n/// way. A method whose call through both glues differs by design (a check of the glue's on an argument the suite\n/// passes, an answer the glue gives from its own record, a bit a row clears) must be one of `refused` (src/api.rs\n/// `SUITE_DIFFERENT`, each with the reason). A call the calling glue makes of its own for a method (`extra`: the method and\n/// the line, src/api.rs `SUITE_EXTRA_CALLS`) is taken out of what the implementation received before the comparison.\n//\n// Made directly, every call is logged under its own method in both of the implementation's logs (`calls`: of calls).\npub fn every_answer_and_argument_equals_the_reference<A: {top}, R: {top}>(api: A, reference: impl Fn() -> R, logged: fn() -> usize, since: fn(usize) -> Vec<String>, calls: fn(&str) -> Vec<String>, refused: &[&str], extra: &[(&str, &str)]) {{\n    let (wanted, misplaced, _) = drive_received(reference(), (logged, since, Some(calls)));\n    let got = answers_received_of(api, logged, since);\n    let (differing, accepted) = compare_received(&got, &wanted, refused, extra);\n    println!(\"ANSWERS AND ARGUMENTS {}: {{}} lines directly, {{}} through both glues; {{}} methods differing as src/api.rs SUITE_DIFFERENT states: {{accepted:?}}\", wanted.len(), got.len(), accepted.len());\n    for line in &differing {{\n        println!(\"DIFFERS {{line}}\");\n    }}\n    for (label, logged) in &misplaced {{\n        println!(\"MISPLACED {{label}}: {{logged}}\");\n    }}\n    assert_answers_hold(&differing, got.len(), wanted.len());\n    an_answer_changed_through_both_glues_is_reported(&got, &wanted, refused, extra);\n    assert_placed(&misplaced);\n    a_misplaced_call_is_reported(reference, logged, since, calls);\n}}\n", spec.folder);
        let _ = writeln!(text, "/// Runs each suite function above as its own test on the value an implementation gives; given a reference and the\n/// implementation's logs, also compares every answer and argument of the value with the reference's.\n#[macro_export]\nmacro_rules! tests {{\n    ($value:expr) => {{\n        #[test]\n        fn every_method_answers() {{\n            $crate::every_method_answers($value);\n        }}\n    }};\n    ($value:expr, $reference:expr, $logged:expr, $since:expr, $calls:expr, $refused:expr, $extra:expr, $lists:expr) => {{\n        // One test, so that no other drive adds to the implementation's log of arguments while it is read.\n        #[test]\n        fn every_method_answers_and_every_answer_and_argument_equals_the_reference() {{\n            $crate::every_method_answers($value);\n            $crate::every_answer_and_argument_equals_the_reference($value, || $reference, $logged, $since, $calls, $refused, $extra);\n            $crate::every_limit_holds_through_both_glues(|| $value, || $reference, $logged, $since, $lists);\n        }}\n    }};\n}}");
        let mut imports: Vec<String> = Vec::new();
        for other in g.apis.iter() {
            let named = text.lines().any(|line| !line.starts_with("//") && line.contains(&format!("{}::", alias(other))));
            if named || other.folder == "component-object-model" {
                imports.push(format!("use {} as {};", names::crate_name(&package(other)), alias(other)));
            }
        }
        let summary: Vec<String> = tally.borrow().iter().map(|(what, places)| format!("{} {what}", places.len())).collect();
        Some((text.replace("@IMPORTS@", &imports.join(LINE_BREAK)), format!("ANSWERS {}: {}\n", spec.folder, summary.join("; "))))
    }
}

/// Writes API `api`'s conformance crate, and has each of its implementations written in this set run it.
///
/// Writes the tests of every method of the bytes a crate lends (templates/bytes_tests.rs) into `folder`: `bytes` names
/// their type, `make` the expression that makes them from `bytes: &[u8]`. Returns the lines that make it a test module
/// of the library.
pub(super) fn write_bytes_tests(folder: &Path, bytes: &str, make: &str) -> Result<&'static str, String> {
    let text = include_str!("../templates/bytes_tests.rs").replace("BYTES", bytes).replace("MAKE", make);
    std::fs::write(folder.join("bytes_tests.rs"), format!("//! {}\n//!\n{text}", crate::emit::HEADER)).map_err(|error| error.to_string())?;
    Ok("\n#[cfg(test)]\n#[path = \"bytes_tests.rs\"]\nmod bytes_tests;\n")
}

/// The manifest line of the owner's bytes of a slice held alone, which the hostile tests lend as the caller's bytes.
const EXCLUSIVE_SLICE_DEPENDENCY: &str = "wcontainers-volatile-bytes-exclusive-slice = { path = \"../../../volatile-bytes/implementation/exclusive-slice\" }";

/// The package of the checks every suite makes on its own results (templates/suite_checks.rs).
const SUITE_CHECKS_PACKAGE: &str = "wcontainers-component-object-model-conformance";

/// Its folder under crates/.
const SUITE_CHECKS_FOLDER: &str = "component-object-model/conformance";
/// The manifest line of the crate of the memory writer's trait, for a suite (under `conformance/`).
const SUITE_MEMORY_WRITE_LOGS_DEPENDENCY: &str = "wcontainers-memory-write-logs = { path = \"../../memory-write-logs\" }";
/// The manifest line of the crate of the memory writer the suite's bytes take, for a suite.
const SUITE_ATOMIC_INVARIANT_DEPENDENCY: &str = "wcontainers-memory-write-logs-atomic-invariant = { path = \"../../memory-write-logs/implementation/atomic-invariant\" }";

/// Writes the checks every suite makes on its own results, and their tests, as component-object-model's conformance crate under `crates`.
///
/// One source for every COM API's suite.
fn write_suite_checks(crates: &Path) -> Result<(), String> {
    let folder = crates.join(SUITE_CHECKS_FOLDER);
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    for (file, template) in [
        ("suite.rs", include_str!("../templates/suite_checks.rs")),
        ("checks_tests.rs", include_str!("../templates/suite_checks_tests.rs")),
        ("arguments.rs", include_str!("../templates/suite_arguments.rs")),
        ("arguments_tests.rs", include_str!("../templates/suite_arguments_tests.rs")),
    ] {
        std::fs::write(folder.join(file), format!("//! {}\n//!\n{template}", crate::emit::HEADER)).map_err(|error| error.to_string())?;
    }
    let manifest = format!("[package]\nname = \"{SUITE_CHECKS_PACKAGE}\"\ndescription = \"The checks every conformance suite of a COM API makes on its own results.\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"suite.rs\"\n\n[dependencies]\nwcontainers-component-object-model = {{ path = \"..\" }}\n\n[lints]\nworkspace = true\n");
    std::fs::write(folder.join(MANIFEST_FILE), manifest).map_err(|error| error.to_string())
}

pub(in crate::emit) fn write_suite(writer: &Writer<'_, '_>, api: usize, crate_folder: &Path) -> Result<String, String> {
    let g = writer.g;
    writer.current.set(api);
    let spec = g.apis[api];
    let crates = crate_folder.parent().ok_or("no crates folder")?;
    let mut codecs = codecs(writer, crates);
    // The suite names no implementation: structures it cannot default are not made, and their calls skipped.
    codecs.decoders.clear();
    codecs.modules.clear();
    let Some((text, answers)) = writer.suite(api, &codecs) else { return Ok(String::new()) };
    writer.current.set(api);
    // The checks every suite makes on its own results (`SUITE_BASE`), one source for every suite: component-object-model's
    // conformance crate, which every COM API's suite depends on.
    write_suite_checks(crates)?;
    // A suite that makes no object (`made(` in none of its makers: the API exports no maker of its kinds) calls no method,
    // so that its run would check nothing: it is not written, and no implementation runs it.
    let runs_suite = text.contains("made(||");
    let mut runs = Vec::new();
    if !runs_suite {
        for implementation in [HOSTILE_FOLDER, RECORDER_FOLDER] {
            write_runs(writer, api, crate_folder, implementation, None, &mut runs)?;
        }
        return Ok(format!("SUITE {}: makes no object, not written\n{answers}", spec.folder));
    }
    let folder = crate_folder.join("conformance");
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let tests = write_bytes_tests(&folder, "SuiteBytes", "SuiteBytes(std::sync::Mutex::new(bytes.to_vec()))")?;
    std::fs::write(folder.join("suite.rs"), format!("{text}{tests}")).map_err(|error| error.to_string())?;
    let mut manifest = format!("[package]\nname = \"{}-conformance\"\ndescription = \"The conformance suite of {}'s traits.\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"suite.rs\"\n\n[dependencies]\n", package(spec), spec.folder);
    for other in g.apis.iter() {
        if text.contains(&format!("use {} as", names::crate_name(&package(other)))) {
            let path = if other.folder == spec.folder { "..".to_string() } else { format!("../../{}", other.folder) };
            let _ = writeln!(manifest, "{} = {{ path = \"{path}\" }}", package(other));
        }
    }
    let _ = writeln!(manifest, "{SUITE_CHECKS_PACKAGE} = {{ path = \"../../{SUITE_CHECKS_FOLDER}\" }}\nwcontainers-volatile-bytes = {{ path = \"../../volatile-bytes\" }}\n{SUITE_MEMORY_WRITE_LOGS_DEPENDENCY}\n{SUITE_ATOMIC_INVARIANT_DEPENDENCY}\n\n[lints]\nworkspace = true");
    std::fs::write(folder.join(MANIFEST_FILE), manifest).map_err(|error| error.to_string())?;
    // Each implementation of this set runs the suite once.
    for implementation in [HOSTILE_FOLDER, RECORDER_FOLDER] {
        write_runs(writer, api, crate_folder, implementation, Some(&text), &mut runs)?;
    }
    Ok(format!("SUITE {}: written; run by {}\n{answers}", spec.folder, if runs.is_empty() { "none".to_string() } else { runs.join(NAME_LIST_SEPARATOR) }))
}

/// The places of the methods a suite compares no answer of, split as a recorder's test holds them.
///
/// The methods the suite compares no answer of, split by whether the suite reaches them.
///
/// From `Writer::not_compared` (each with the kind it is called on, none for an export): reached by a call on an export or
/// on a kind of `made_kinds` (those it has a maker of).
#[derive(Debug, Default, PartialEq, Eq)]
struct NotCompared {
    reached: Vec<String>,
    none_makes: Vec<String>,
}

impl NotCompared {
    fn of(not_compared: &[(String, Option<usize>)], made_kinds: &BTreeSet<usize>) -> NotCompared {
        let mut reached: BTreeMap<&str, bool> = BTreeMap::new();
        for (place, kind) in not_compared {
            *reached.entry(place.as_str()).or_default() |= kind.is_none_or(|kind| made_kinds.contains(&kind));
        }
        let mut split = NotCompared::default();
        for (place, reached) in reached {
            if reached { &mut split.reached } else { &mut split.none_makes }.push(place.to_string());
        }
        split
    }
}

/// The lists of `RECORDER_HELD_ANSWERS` of the places the suite reaches, by what their recorder answers.
///
/// Each place with the text of its answer, and each of no result (src/glue_record.rs `Answer`); with the generator's
/// failure for each place of no one text, or none noted.
struct HeldPlaces;

impl HeldPlaces {
    /// Returns the lists' text, each place by `constant` (its constant's path), and the failures.
    fn of(places: &[String], answers: &BTreeMap<String, super::record::Answer>, constant: impl Fn(&str) -> String) -> (String, String, Vec<String>) {
        let (mut held, mut logged, mut failures) = (String::new(), String::new(), Vec::new());
        for place in places {
            match answers.get(place) {
                Some(super::record::Answer::Shown(text)) => {
                    let _ = write!(held, "\n        ({}, {text:?}),", constant(place));
                }
                Some(super::record::Answer::Logged) => {
                    let _ = write!(logged, "\n        {},", constant(place));
                }
                other => failures.push(format!("HELD ANSWER {place}: the recorder's answer has no one text ({other:?})")),
            }
        }
        (held, logged, failures)
    }
}

/// Writes into implementation `implementation` of API `api` (under `crate_folder`) its tests, and names each run in `runs`.
///
/// They are its runs of `suite` (the suite's text; none when the API has no suite) directly and through both glues, the
/// recorder's tests of its answers, and the recorder's answers to QueryInterface.
fn write_runs(writer: &Writer<'_, '_>, api: usize, crate_folder: &Path, implementation: &'static str, suite: Option<&str>, runs: &mut Vec<&'static str>) -> Result<(), String> {
    let spec = writer.g.apis[api];
    let suite_crate = format!("{}_conformance", names::crate_name(&package(spec)));
    let value = match implementation {
        HOSTILE_FOLDER => format!("{}_hostile::HostileLibrary", names::crate_name(&package(spec))),
        _ => format!("{}_recorder::Recorder", names::crate_name(&package(spec))),
    };
    let place = crate_folder.join(IMPLEMENTATIONS_FOLDER).join(implementation);
    let manifest_path = place.join(MANIFEST_FILE);
    let Ok(mut manifest) = std::fs::read_to_string(&manifest_path) else { return Ok(()) };
    if !manifest.contains("[lib]") {
        return Ok(());
    }
    let mut test = String::new();
    let mut known = String::new();
    // Every kind's answers to QueryInterface, on the recorder's types (src/glue_write.rs `interface_answers`).
    if implementation == RECORDER_FOLDER
        && let Some(answers) = super::write::interface_answers(writer, api)
    {
        std::fs::write(place.join("interface_answers.rs"), answers).map_err(|error| error.to_string())?;
        test.push_str("\n[[test]]\nname = \"interface_answers\"\npath = \"interface_answers.rs\"\n");
    }
    if let Some(text) = suite {
        let checks_crate = names::crate_name(SUITE_CHECKS_PACKAGE);
        let filled = |template: &str| template.replace("@SUITE@", &suite_crate).replace("@VALUE@", &value).replace("@CHECKS@", &checks_crate);
        // The recorder's answers hold its known values (src/glue_record.rs `KnownValues`), checked over every answer the
        // suite compares (a suite that compares none, `answers.push` in none of its calls, has none to hold), and over
        // every answer of each method it compares no answer of.
        if implementation == RECORDER_FOLDER && text.contains("answers.push(") {
            known = filled(RECORDER_KNOWN_ANSWERS);
        }
        let split = NotCompared::of(&writer.not_compared.borrow(), &writer.suite_made.borrow());
        if implementation == RECORDER_FOLDER {
            let (held, logged, failures) = HeldPlaces::of(&split.reached, &writer.recorders_answers.borrow(), |place| package_path(&writer.text_constant(place)));
            writer.failures.borrow_mut().extend(failures);
            // A check of each list that holds a place: a list of none would check nothing.
            let mut checks = String::new();
            if !held.is_empty() {
                checks.push_str(&filled(RECORDER_HELD_LIST).replace("@PLACES@", &held));
            }
            if !logged.is_empty() {
                let recorder_crate = format!("{}_recorder", names::crate_name(&package(spec)));
                checks.push_str(&filled(RECORDER_LOGGED_LIST).replace("@LOGGED@", &logged).replace("@RECORDER@", &recorder_crate));
            }
            if !split.none_makes.is_empty() {
                let none_makes: String = split.none_makes.iter().map(|place| format!("\n        {},", package_path(&writer.text_constant(place)))).collect();
                checks.push_str(&filled(RECORDER_NONE_MAKES).replace("@NONE_MAKES@", &none_makes));
            }
            if !checks.is_empty() {
                known.push_str(&filled(RECORDER_HELD_ANSWERS).replace("@CHECKS_OF_LISTS@", &checks));
            }
        }
        std::fs::write(place.join("conformance_run.rs"), format!("//! {}\n//!\n//! The conformance suite of {}, run on this implementation.\n\n{suite_crate}::tests!({value});\n{known}", crate::emit::HEADER, spec.folder)).map_err(|error| error.to_string())?;
        test.push_str("\n[[test]]\nname = \"conformance_run\"\npath = \"conformance_run.rs\"\n");
        // The same suite through both glues: the calling glue over the serving glue's own exports of this implementation,
        // as if it were the system's library (every method's C form crossed twice).
        let direct_crate = format!("{}_direct", names::crate_name(&package(spec)));
        let serve_text = std::fs::read_to_string(crate_folder.join(IMPLEMENTATIONS_FOLDER).join(DIRECT_FOLDER).join("serve.rs")).unwrap_or_default();
        if serve_text.contains("pub fn served") {
            // The recorder's every answer through both glues is compared with the recorder's own (its answers are known
            // values, never a type's default); the hostile implementation's answers are its lies, so only checked.
            let run = if implementation == RECORDER_FOLDER {
                let recorder_crate = format!("{}_recorder", names::crate_name(&package(spec)));
                format!("//! The conformance suite of {}, run on this implementation through both glues (`served`), every answer and every\n//! argument the implementation received compared with the same call made on the implementation directly.\n\n{suite_crate}::tests!(\n    {direct_crate}::served({value}),\n    {value},\n    {recorder_crate}::arguments_logged,\n    {recorder_crate}::arguments_since,\n    {recorder_crate}::calls,\n    &[{refused}],\n    &[{extra}],\n    {recorder_crate}::answer_lists_of\n);\n", spec.folder, refused = crate::api::SUITE_DIFFERENT.iter().map(|(place, _)| package_path(&writer.text_constant(place))).collect::<Vec<_>>().join(NAME_LIST_SEPARATOR), extra = crate::api::SUITE_EXTRA_CALLS.iter().map(|(place, line, _)| format!("({}, \"{line}\")", package_path(&writer.text_constant(place)))).collect::<Vec<_>>().join(NAME_LIST_SEPARATOR))
            } else {
                format!("//! The conformance suite of {}, run on this implementation through both glues (`served`).\n\n{suite_crate}::tests!({direct_crate}::served({value}));\n", spec.folder)
            };
            std::fs::write(place.join("conformance_through_glues.rs"), format!("//! {}\n//!\n{run}", crate::emit::HEADER)).map_err(|error| error.to_string())?;
            test.push_str("\n[[test]]\nname = \"conformance_through_glues\"\npath = \"conformance_through_glues.rs\"\n");
            if implementation == RECORDER_FOLDER && serve_text.contains("pub fn refusals_reached") {
                // Its own process: the count is the whole program's.
                let refusals = format!("//! {}\n//!\n//! Every method the serving glue of {} refuses by its form is refused by the calling glue first, on its own: the\n//! conformance suite's whole drive through both glues reaches no refusal entry of the serving glue.\n\n#[test]\nfn no_call_reaches_a_refusal_of_the_serving_glue() {{\n    let answers = {suite_crate}::answers_of({direct_crate}::served({value}));\n    assert!(!answers.is_empty());\n    assert_eq!({direct_crate}::refusals_reached(), 0);\n}}\n", crate::emit::HEADER, spec.folder);
                std::fs::write(place.join("refusals_through_glues.rs"), refusals).map_err(|error| error.to_string())?;
                test.push_str("\n[[test]]\nname = \"refusals_through_glues\"\npath = \"refusals_through_glues.rs\"\n");
            }
            if !manifest.contains(&format!("{}-direct = ", package(spec))) {
                runs.push("(no direct dependency)");
            }
            runs.push(match implementation {
                HOSTILE_FOLDER => "hostile through both glues",
                _ => "recorder through both glues",
            });
        }
    }
    let test = test.as_str();
    let at = manifest.find("\n[dependencies]").unwrap_or(manifest.len());
    manifest.insert_str(at, test);
    if suite.is_some() {
        let mut dev = format!("{}-conformance = {{ path = \"../../conformance\" }}\n", package(spec));
        if !known.is_empty() {
            let _ = writeln!(dev, "{SUITE_CHECKS_PACKAGE} = {{ path = \"../../../{SUITE_CHECKS_FOLDER}\" }}");
        }
        if let Some(at) = manifest.find(DEV_DEPENDENCIES) {
            manifest.insert_str(at + DEV_DEPENDENCIES.len(), &dev);
        } else {
            let at = manifest.find("\n[lints]").unwrap_or(manifest.len());
            manifest.insert_str(at, &format!("\n[dev-dependencies]\n{dev}"));
        }
        runs.push(implementation);
    }
    std::fs::write(&manifest_path, manifest).map_err(|error| error.to_string())
}

/// Returns a Rust expression of a `String` that shows every value in an answer of type `ty` held by reference at `expr`.
///
/// Plain data by `Debug`, every field; an object (or a structure holding one) as `an object`, its identity being no
/// value; a result, option, list or tuple by its parts.
///
/// With what the answer holds, for the report. The answer line's text (`answer_summary`'s form) of a call a glue
/// refuses for its arguments: the calling glue's refusal (E_INVALIDARG, no result, or a value that holds nothing),
/// which a refusal of the serving glue's reaches it as. None for a type it has no such text of.
fn refused_answer(ty: &str) -> Option<String> {
    let ty = ty.trim();
    if ty == UNIT {
        return Some("nothing".to_string());
    }
    let summarized = ty.contains(API_ITSELF);
    if let Some(parts) = rust_types::tuple_parts(ty) {
        let parts: Option<Vec<String>> = parts.iter().map(|part| if summarized { refused_answer(part) } else { refused_debug(part) }).collect();
        return Some(format!("({})", parts?.join(NAME_LIST_SEPARATOR)));
    }
    if !summarized {
        return refused_debug(ty);
    }
    if ty.starts_with(RESULT_START) {
        return Some("Err(0x80070057)".to_string());
    }
    if ty.starts_with(LIST_START) {
        return Some("[]".to_string());
    }
    if ty.starts_with(OPTION_START) {
        return Some(rust_types::NONE_TEXT.to_string());
    }
    None
}

/// Returns `refused_answer` of a type the answer line shows by its `Debug` form.
fn refused_debug(ty: &str) -> Option<String> {
    let ty = ty.trim();
    if ty.starts_with(RESULT_START) {
        return Some("Err(HResult(-2147024809))".to_string());
    }
    if ty.starts_with(LIST_START) {
        return Some("[]".to_string());
    }
    if ty.starts_with(OPTION_START) {
        return Some(rust_types::NONE_TEXT.to_string());
    }
    if let Some(parts) = rust_types::tuple_parts(ty) {
        let parts: Option<Vec<String>> = parts.iter().map(|part| refused_debug(part)).collect();
        return Some(format!("({})", parts?.join(NAME_LIST_SEPARATOR)));
    }
    match ty {
        integer_type if rust_types::INTEGERS.contains(&integer_type) => Some("0".to_string()),
        _ => None,
    }
}

/// Returns the path from its package of a path from a crate's alias, for a file that names its crates by package.
///
/// `direct3d_11::names::X` becomes `wcontainers_direct3d_11::names::X`.
fn package_path(path: &str) -> String {
    format!("{}{path}", PACKAGE_PREFIX)
}

/// What a crate's package name adds to its alias, written as a path.
const PACKAGE_PREFIX: &str = "wcontainers_";

/// Returns the call, its answer noted among every call's under the label the drive's block binds (`CALL_LABEL`).
fn every_noted(result: &str, call: &str) -> String {
    if result.trim() == UNIT {
        return format!("{{ let answer = {call}; answers.every(format!(\"{{{CALL_LABEL}}} -> nothing\")); answer }}");
    }
    let (summary, _) = answer_summary(result, "&answer", "v");
    format!("{{ let answer = {call}; answers.every(format!(\"{{{CALL_LABEL}}} -> {{}}\", {summary})); answer }}")
}

/// The variable each block of the suite's drive binds its call's label to.
///
/// A label is `Interface::Method on api::Kind`, or the export's name, made of the constants of the APIs' `names` modules.
const CALL_LABEL: &str = "call_label";

/// What a label of the null-element drive adds to its call's label.
const NULLED: &str = "with every object element and optional list none";

fn answer_summary(ty: &str, expr: &str, name: &str) -> (String, &'static str) {
    let ty = ty.trim();
    if !ty.contains(API_ITSELF) {
        let what = if ty.starts_with("Result<()") { "a status only: compared" } else { "plain data: compared, every field" };
        return (format!("format!(\"{{:?}}\", {expr})"), what);
    }
    // Each level its own variable, named after the one it is inside of.
    let v = format!("{name}0");
    let holding = "holds objects: compared, every value but an object's identity";
    if let Some(inner) = ty.strip_prefix(RESULT_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
        let parts = rust_types::split_types(inner);
        let (ok, what) = answer_summary(parts.first().map_or("", String::as_str), &v, &v);
        let what = if what.starts_with("an object only") { "an object, or a failure: compared, its success and the failure's code" } else { what };
        return (format!("match {expr} {{ Ok({v}) => ok({ok}), Err({v}) => err({v}.0) }}"), what);
    }
    if let Some(inner) = ty.strip_prefix(OPTION_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
        let (some, what) = answer_summary(inner, &v, &v);
        let what = if what.starts_with("an object only") { "an object or none: compared, whether there is one" } else { what };
        return (format!("match {expr} {{ Some({v}) => some({some}), None => NONE.to_string() }}"), what);
    }
    if let Some(inner) = ty.strip_prefix(LIST_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
        let (each, what) = answer_summary(inner, &v, &v);
        let what = if what.starts_with("an object") { "a list of objects: compared, its length and which are none" } else { holding };
        // (A borrowed answer's method and field are reached through the answer itself, which auto-borrows.)
        let owner = expr.strip_prefix(REFERENCE).unwrap_or(expr);
        return (format!("list({owner}.iter().map(|{v}| {each}).collect())"), what);
    }
    if let Some(parts) = rust_types::tuple_parts(ty) {
        let names: Vec<String> = (0..parts.len()).map(|at| format!("{name}t{at}")).collect();
        let shown: Vec<String> = parts.iter().zip(&names).map(|(part, part_name)| answer_summary(part, part_name, part_name).0).collect();
        return (format!("{{ let ({}) = {expr}; tuple(vec![{}]) }}", names.join(NAME_LIST_SEPARATOR), shown.join(NAME_LIST_SEPARATOR)), holding);
    }
    // A mapping: its pitches are values; its memory is the lent bytes, compared by what the caller reads and writes.
    if ty.contains("::MappedSubresource<") {
        let owner = expr.strip_prefix(REFERENCE).unwrap_or(expr);
        return (format!("mapped({owner}.row_pitch, {owner}.depth_pitch)"), holding);
    }
    ("AN_OBJECT.to_string()".to_string(), "an object only: its identity is no value to compare")
}

/// Reads the set's structures and enumerations from the interface crates' text (src/glue_hostile.rs `Shapes`).
fn shapes_of(g: &crate::emit::Generator<'_>, crates: &Path, newtypes: &BTreeSet<String>) -> Shapes {
    let specials: BTreeSet<&str> = g.apis.iter().flat_map(|api| api.specials.iter()).map(|special| special.value).collect();
    let mut shapes = Shapes { newtypes: newtypes.clone(), ..Shapes::default() };
    for spec in g.apis.iter() {
        let own = alias(spec);
        for (file, module) in [("structures.rs", "structures"), ("enumerations.rs", "enumerations")] {
            let Ok(text) = std::fs::read_to_string(crates.join(spec.folder).join(file)) else { continue };
            for rest in text.lines().filter_map(|line| line.strip_prefix(PUBLIC_STRUCT)) {
                let name: String = rest.chars().take_while(|c| names::in_a_word(*c)).collect();
                if let Some(inner) = rest[name.len()..].strip_prefix("(pub ").and_then(|inner| inner.strip_suffix(");")) {
                    shapes.inner.insert(format!("{own}::{module}::{name}"), inner.to_string());
                }
            }
        }
        if let Ok(text) = std::fs::read_to_string(crates.join(spec.folder).join("constants.rs")) {
            for rest in text.lines().filter_map(|line| line.strip_prefix("pub const ")) {
                if let Some((name, value)) = rest.split_once(": usize = ")
                    && let Ok(length) = value.trim_end_matches(STATEMENT_END).replace(WORD_SEPARATOR, "").parse()
                {
                    shapes.lengths.insert(format!("{own}::constants::{name}"), length);
                }
            }
        }
        if let Ok(text) = std::fs::read_to_string(crates.join(spec.folder).join("structures.rs")) {
            let mut union = false;
            let mut current: Option<ListBeingRead> = None;
            let mut variants: Option<(String, Vec<(String, String)>)> = None;
            for line in text.lines() {
                // A union whose member a field picks: an enum, one variant per member (`    Name(type),`).
                if let Some(rest) = line.strip_prefix("pub enum ") {
                    let name: String = rest.chars().take_while(|c| names::in_a_word(*c)).collect();
                    variants = Some((format!("{own}::structures::{name}"), Vec::new()));
                    continue;
                }
                if let Some((path, list)) = variants.as_mut() {
                    if let Some((name, ty)) = line.strip_prefix(INDENT).and_then(|rest| rest.strip_suffix("),")).and_then(|rest| rest.split_once(GROUP_OPEN)) {
                        list.push((name.to_string(), ty.replace("crate::", &format!("{own}::"))));
                    } else if line == "}" {
                        shapes.enums.insert(path.clone(), list.clone());
                        variants = None;
                    }
                    continue;
                }
                if line.starts_with("/// A C union of") {
                    union = true;
                } else if let Some(rest) = line.strip_prefix(PUBLIC_STRUCT) {
                    let name: String = rest.chars().take_while(|c| names::in_a_word(*c)).collect();
                    // (A structure holding GPU addresses is generic over them: `<Address>`; one holding an object, over the
                    // API: `<A: ...>`.)
                    if rest[name.len()..].starts_with(" {") || rest[name.len()..].starts_with("<Address> {") || rest[name.len()..].starts_with("<'a, A: ") {
                        current = Some((format!("{own}::structures::{name}"), Vec::new(), union));
                    }
                    union = false;
                } else if let Some((_, fields, _)) = current.as_mut()
                    && let Some(rest) = line.strip_prefix("    pub ")
                    && let Some((name, ty)) = rest.split_once(": ")
                {
                    fields.push((name.to_string(), ty.trim_end_matches(',').replace("crate::", &format!("{own}::"))));
                } else if line == "}"
                    && let Some((path, fields, is_union)) = current.take()
                {
                    shapes.structs.insert(path, (fields, is_union));
                } else if line.starts_with("#[") || line.starts_with("///") {
                } else {
                    union = false;
                }
            }
        }
        if let Ok(text) = std::fs::read_to_string(crates.join(spec.folder).join("enumerations.rs")) {
            for rest in text.lines().filter_map(|line| line.strip_prefix("pub const ")) {
                let Some((name, rest)) = rest.split_once(": ") else { continue };
                let Some((ty, value)) = rest.split_once(" = ") else { continue };
                let inner = value.trim_end_matches(STATEMENT_END).trim_start_matches(ty).trim_start_matches(GROUP_OPEN).trim_end_matches(GROUP_CLOSE).replace(WORD_SEPARATOR, "");
                let parsed = match inner.strip_prefix("0x") {
                    Some(hex) => i64::from_str_radix(hex, 16),
                    None => inner.parse::<i64>(),
                };
                let Ok(number) = parsed else { continue };
                let path = format!("{own}::enumerations::{ty}");
                let entry = shapes.values.entry(path).or_default();
                if !specials.contains(name) {
                    entry.push((format!("{own}::enumerations::{name}"), number));
                }
            }
        }
    }
    shapes
}

/// Returns the expression naming the first object held of `arms`, or none; none when there is no arm.
///
/// Each arm is `if let Some(x) = .. { Some(..) }`, one per kind of a reference of several kinds; a reference to no kind
/// the driver makes has none.
fn first_held(arms: &[String]) -> Option<String> {
    (!arms.is_empty()).then(|| format!("{} else {{ None }}", arms.join(" else ")))
}

/// Returns the expression naming one of `held` at random, or none, each as likely; none when there is no kind.
///
/// Each is an `Option` of one kind's object, as a reference of several kinds.
fn random_held(held: &[String]) -> Option<String> {
    let arms: Vec<String> = held.iter().enumerate().map(|(at, one)| format!("{at} => {one}")).collect();
    (!arms.is_empty()).then(|| format!("match r.below({}) {{ {}, _ => None }}", held.len() + 1, arms.join(NAME_LIST_SEPARATOR)))
}

/// Returns the block choosing one held of `held` (each an `Option` of one kind's object) at random, leaving the call (`false`) when none is held.
///
/// None when there is no kind.
fn chosen_held(held: &[String]) -> Option<String> {
    let pushes: String = held.iter().map(|one| format!(" if let Some(x) = {one} {{ choices.push(x); }}")).collect();
    (!held.is_empty()).then(|| format!("{{ let mut choices = Vec::new();{pushes} if choices.is_empty() {{ return false; }} let at = r.below(choices.len()); choices.swap_remove(at) }}"))
}

#[cfg(test)]
mod held_tests {
    use super::{chosen_held, first_held, random_held};

    #[test]
    fn a_reference_of_no_kind_names_nothing_and_of_kinds_each_in_order() {
        assert_eq!(first_held(&[]), None);
        assert_eq!(first_held(&["A".to_string(), "B".to_string()]).as_deref(), Some("A else B else { None }"));
        assert_eq!(random_held(&[]), None);
        assert_eq!(random_held(&["a".to_string(), "b".to_string()]).as_deref(), Some("match r.below(3) { 0 => a, 1 => b, _ => None }"));
        assert_eq!(chosen_held(&[]), None);
        assert_eq!(
            chosen_held(&["a".to_string()]).as_deref(),
            Some("{ let mut choices = Vec::new(); if let Some(x) = a { choices.push(x); } if choices.is_empty() { return false; } let at = r.below(choices.len()); choices.swap_remove(at) }")
        );
    }
}

#[cfg(test)]
mod answer_parts_tests {
    use super::answer_parts;

    /// Checks that a tuple's parts are its own, each whole, with or without a `Result` around it; any other value is one part.
    #[test]
    fn an_answers_parts_are_a_tuples_own_or_the_one_value() {
        let parts = |parts: &[&str]| parts.iter().map(|part| (*part).to_string()).collect::<Vec<String>>();
        assert_eq!(answer_parts("Result<(Option<Pair<A, B>>, u32), HResult>"), (true, parts(&["Option<Pair<A, B>>", "u32"])));
        assert_eq!(answer_parts("(A, B)"), (false, parts(&["A", "B"])));
        assert_eq!(answer_parts("Result<A, HResult>"), (true, parts(&["A"])));
        assert_eq!(answer_parts(" Pair<A, B> "), (false, parts(&["Pair<A, B>"])));
    }
}

#[cfg(test)]
mod answer_summary_tests {
    use super::answer_summary;

    /// Checks that a tuple holding objects shows each part of its own, whole: a comma inside a part's brackets parts nothing.
    #[test]
    fn a_tuples_parts_are_shown_each_whole() {
        let (shown, _) = answer_summary("(Option<<Self::Api as T<A, B>>::K>, u32)", "&answer", "v");
        assert_eq!(shown, "{ let (vt0, vt1) = &answer; tuple(vec![match vt0 { Some(vt00) => some(AN_OBJECT.to_string()), None => NONE.to_string() }, format!(\"{:?}\", vt1)]) }");
    }
}

#[cfg(test)]
mod limit_drive_tests {
    use super::{one_element, refused_answer};

    #[test]
    fn one_element_is_one_value_whatever_brackets_it_holds() {
        assert!(one_element("o.k4.as_ref()"));
        assert!(one_element("Rect { left: 1, top: 2 }"));
        assert!(one_element("f(a, b)"));
        assert!(one_element("[a, b]"));
        assert!(!one_element("a, b"));
        assert!(!one_element("Rect { left: 1 }, Rect { left: 2 }"));
        assert!(!one_element(""));
        assert!(!one_element("  "));
    }

    #[test]
    fn a_refused_call_answers_as_the_answer_line_shows_a_refusal() {
        assert_eq!(refused_answer("()").as_deref(), Some("nothing"));
        assert_eq!(refused_answer("Vec<Option<<Self::Api as A>::Buffer>>").as_deref(), Some("[]"));
        assert_eq!(refused_answer("Result<<Self::Api as A>::Surface, HResult>").as_deref(), Some("Err(0x80070057)"));
        assert_eq!(refused_answer("Option<<Self::Api as A>::Buffer>").as_deref(), Some("None"));
        assert_eq!(refused_answer("Result<Vec<u32>, HResult>").as_deref(), Some("Err(HResult(-2147024809))"));
        assert_eq!(refused_answer("(Vec<Footprint>, Vec<u32>, Vec<u64>, u64)").as_deref(), Some("([], [], [], 0)"));
        assert_eq!(refused_answer("(Vec<<Self::Api as A>::Buffer>, u32)").as_deref(), Some("([], 0)"));
        assert_eq!(refused_answer("Option<u32>").as_deref(), Some("None"));
        assert_eq!(refused_answer("Vec<u32>").as_deref(), Some("[]"));
        assert_eq!(refused_answer("Footprint"), None);
        assert_eq!(refused_answer("(<Self::Api as A>::Buffer, u32)"), None);
        // A comma inside a part's own brackets parts nothing.
        assert_eq!(refused_answer("(Vec<Pair<Self, u8>>, u32)").as_deref(), Some("([], 0)"));
        assert_eq!(refused_answer("((u32, Vec<Pair<u8, u16>>), u32)").as_deref(), Some("((0, []), 0)"));
    }

    #[test]
    fn a_method_not_compared_is_held_where_the_suite_reaches_it() {
        // Kind 0 has a maker in the suite, kind 1 none; an export is called on no kind.
        let made_kinds = std::collections::BTreeSet::from([0]);
        let not_compared: Vec<(String, Option<usize>)> = [("A::Made", Some(0)), ("A::Unmade", Some(1)), ("A::Export", None), ("A::Twice", Some(1)), ("A::Twice", Some(0))]
            .into_iter()
            .map(|(place, kind)| (place.to_string(), kind))
            .collect();
        let names = |places: &[&str]| places.iter().map(|place| place.to_string()).collect::<Vec<String>>();
        assert_eq!(super::NotCompared::of(&not_compared, &made_kinds), super::NotCompared { reached: names(&["A::Export", "A::Made", "A::Twice"]), none_makes: names(&["A::Unmade"]) });
    }

    /// Checks that a place of no one text, or of none noted, is the generator's failure, never a place of a list.
    #[test]
    fn a_held_place_is_listed_with_its_text_or_logged_or_fails_generation() {
        use super::super::record::Answer;
        let places: Vec<String> = ["A::Shown", "A::Logged", "A::Unknown", "A::Unnoted"].map(String::from).to_vec();
        let answers = std::collections::BTreeMap::from([
            ("A::Shown".to_string(), Answer::Shown("Ok(\"x\")".to_string())),
            ("A::Logged".to_string(), Answer::Logged),
            ("A::Unknown".to_string(), Answer::Unknown),
        ]);
        let (held, logged, failures) = super::HeldPlaces::of(&places, &answers, |place| format!("names::{}", place.replace("::", "_")));
        assert_eq!(held, "\n        (names::A_Shown, \"Ok(\\\"x\\\")\"),");
        assert_eq!(logged, "\n        names::A_Logged,");
        assert_eq!(
            failures,
            vec![
                "HELD ANSWER A::Unknown: the recorder's answer has no one text (Some(Unknown))".to_string(),
                "HELD ANSWER A::Unnoted: the recorder's answer has no one text (None)".to_string(),
            ]
        );
    }
}

#[cfg(test)]
mod slice_argument_tests {
    use std::collections::{BTreeMap, BTreeSet};

    /// Checks that a list of an optional element that is no object makes no call; a list of numbers is one known number.
    ///
    /// The element's other shapes are the suite's objects (`Shape::Object`, `Shape::Ref`), which a writer of no API has
    /// none of; a number is the call's next known value (`KNOWN_SOURCE`).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_optional_element_of_no_object_makes_no_call() {
        super::super::with_writer_of_no_api(|writer| {
            let codecs = super::Codecs { decoders: BTreeMap::new(), defaults: BTreeSet::new(), modules: Vec::new(), shapes: super::Shapes::default() };
            assert_eq!(writer.slice_argument("A::Set", "values", "&[Option<u32>]", &[], &codecs), Some(None));
            assert_eq!(writer.slice_argument("A::Set", "values", "&[u32]", &[], &codecs), Some(Some("&[drawn.draw::<u32>()]".to_string())));
            assert!(writer.failures.borrow().is_empty());
        });
    }

    /// Returns made-up shapes: two structures, an enum of each, and a structure holding each enum.
    ///
    /// `Plain` holds one `u32`, `Unmade` a field of no known value. The enums `Picks` and `PicksUnmade` (src/api.rs
    /// `Selected`) have one variant each, of `Plain` and of `Unmade`.
    fn picked_shapes() -> super::Shapes {
        let mut shapes = super::Shapes::default();
        let field = |name: &str, ty: &str| vec![(name.to_string(), ty.to_string())];
        shapes.structs.insert("a::structures::Plain".to_string(), (field("x", crate::rust_types::U32), false));
        shapes.structs.insert("a::structures::Unmade".to_string(), (field("y", "a::structures::Unknown"), false));
        shapes.enums.insert("a::structures::Picks".to_string(), field("Plain", "a::structures::Plain"));
        shapes.enums.insert("a::structures::PicksUnmade".to_string(), field("Unmade", "a::structures::Unmade"));
        shapes.structs.insert("a::structures::Holder".to_string(), (field("pick", "a::structures::Picks"), false));
        shapes.structs.insert("a::structures::HolderUnmade".to_string(), (field("pick", "a::structures::PicksUnmade"), false));
        shapes
    }

    /// Checks that a held value is made of its parts, or not at all.
    ///
    /// An enum is made of its first variant's member, a structure of each field's. Where any part cannot be made, none
    /// is, and no failure is pushed: a value of no known form is the driver's not making it.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_held_value_is_made_of_its_parts_or_not_at_all() {
        super::super::with_writer_of_no_api(|writer| {
            let codecs = super::Codecs { decoders: BTreeMap::new(), defaults: BTreeSet::new(), modules: Vec::new(), shapes: picked_shapes() };
            let plain = "a::structures::Plain { x: drawn.draw::<u32>() }";
            assert_eq!(writer.held_value("a::structures::Picks", &[], &codecs), Some(format!("a::structures::Picks::Plain({plain})")));
            assert_eq!(writer.held_value("a::structures::Holder", &[], &codecs), Some(format!("a::structures::Holder {{ pick: a::structures::Picks::Plain({plain}) }}")));
            assert_eq!(writer.held_value("a::structures::PicksUnmade", &[], &codecs), None);
            assert_eq!(writer.held_value("a::structures::HolderUnmade", &[], &codecs), None);
            assert!(writer.failures.borrow().is_empty());
        });
    }

    /// Checks that a driven call is made only when every argument is: one that cannot be made (here a sink, `impl`) makes none.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_driven_call_of_an_argument_not_made_is_not_made() {
        super::super::with_writer_of_no_api(|writer| {
            let codecs = super::Codecs { decoders: BTreeMap::new(), defaults: BTreeSet::new(), modules: Vec::new(), shapes: super::Shapes::default() };
            let made = [("count".to_string(), crate::rust_types::U32.to_string())];
            let unmade = [("count".to_string(), crate::rust_types::U32.to_string()), ("sink".to_string(), "impl FnMut(&[u8])".to_string())];
            let call = |inputs| super::DrivenCall { place: "A::Get", bind: None, trait_path: "a::A", rust_name: "get", inputs, scope: &[], riid: None };
            assert_eq!(writer.driven_call(&call(&made), &codecs).map(|(_, call)| call), Some("a::A::get(&o.api, drawn.draw::<u32>())".to_string()));
            assert_eq!(writer.driven_call(&call(&unmade), &codecs), None);
            assert!(writer.failures.borrow().is_empty());
        });
    }

    /// Checks that a method is driven by its driven call only where that call is made: one of an argument not made (a sink) is left out of the calls driven.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_method_whose_driven_call_is_not_made_is_left_out_of_the_calls() {
        super::super::with_writer_of_no_api(|writer| {
            let codecs = super::Codecs { decoders: BTreeMap::new(), defaults: BTreeSet::new(), modules: Vec::new(), shapes: super::Shapes::default() };
            let glued = super::super::Glued { parts: Vec::new(), ranges: Vec::new(), status: false, returned: None, not_yet: None, returns_pointer: false };
            let made = [("count".to_string(), crate::rust_types::U32.to_string())];
            let unmade = [("count".to_string(), crate::rust_types::U32.to_string()), ("sink".to_string(), "impl FnMut(&[u8])".to_string())];
            let call = |inputs| super::DrivenCall { place: "A::Get", bind: None, trait_path: "a::A", rust_name: "get", inputs, scope: &[], riid: None };
            let mut driving = super::Driving::default();
            writer.drive_one("A::Get made".to_string(), &call(&made), "Api", crate::rust_types::U32, &glued, &codecs, &mut driving);
            writer.drive_one("A::Get unmade".to_string(), &call(&unmade), "Api", crate::rust_types::U32, &glued, &codecs, &mut driving);
            let driven: Vec<(&str, &str)> = driving.calls.iter().map(|(label, _, call)| (label.as_str(), call.as_str())).collect();
            assert_eq!(driven, [("A::Get made", "a::A::get(&o.api, drawn.draw::<u32>())")]);
            assert!(writer.failures.borrow().is_empty());
        });
    }
}

#[cfg(test)]
mod maker_tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::super::{Glued, Part, with_writer_of};
    use super::DrivenCall;
    use crate::api::{COMPONENT_OBJECT_MODEL, DIRECT3D_COMMON, DIRECTX_GRAPHICS_INFRASTRUCTURE};

    /// Returns the parts of a made-up method: each name and part, nothing else glued.
    fn glued(parts: Vec<(&str, Part)>) -> Glued {
        Glued { parts: parts.into_iter().map(|(name, part)| (name.to_string(), part)).collect(), ranges: Vec::new(), status: true, returned: None, not_yet: None, returns_pointer: false }
    }

    /// Checks that a method handing out an object is a maker only through its driven call: none where no driven call is made.
    ///
    /// The object is of DXGI's first kind; the maker is that call, storing its answer `p0` in that kind, fallible where the
    /// result is a `Result` only.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_object_handed_out_is_made_by_the_driven_call_or_by_no_maker() {
        with_writer_of(&[&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE], |writer| {
            let g = writer.g;
            let scope: Vec<usize> = (0..g.kinds.len()).collect();
            let kind = scope.iter().copied().find(|&k| g.apis[g.kinds[k].api].folder == DIRECTX_GRAPHICS_INFRASTRUCTURE.folder).expect("a kind of DXGI");
            let top = format!("directx_graphics_infrastructure::{}", DIRECTX_GRAPHICS_INFRASTRUCTURE.top_trait.unwrap_or_default());
            let result = format!("Result<<Self::Api as {top}>::{}, HResult>", g.kinds[kind].name);
            let codecs = super::Codecs { decoders: BTreeMap::new(), defaults: BTreeSet::new(), modules: Vec::new(), shapes: super::Shapes::default() };
            let call = DrivenCall { place: "A::Make", bind: None, trait_path: "a::A", rust_name: "make", inputs: &[], scope: &scope, riid: None };
            let none = writer.makers_of(&call, None, &result, &glued(Vec::new()), &codecs);
            assert!(none.is_empty(), "no driven call: no maker");
            let driven = ("let x = 1;\n".to_string(), "a::A::make(&o.api)".to_string());
            let made = writer.makers_of(&call, Some(&driven), &result, &glued(Vec::new()), &codecs);
            let [maker] = made.as_slice() else { panic!("one maker, not {}", made.len()) };
            assert_eq!((maker.place.as_str(), maker.prelude.as_str(), maker.call.as_str(), maker.fallible, maker.pattern.as_str()), ("A::Make", "let x = 1;\n", "a::A::make(&o.api)", true, "p0"));
            assert_eq!(maker.stores, [(kind, "p0".to_string())]);
            let infallible = format!("<Self::Api as {top}>::{}", g.kinds[kind].name);
            let made = writer.makers_of(&call, Some(&driven), &infallible, &glued(Vec::new()), &codecs);
            assert_eq!(made.iter().map(|maker| maker.fallible).collect::<Vec<bool>>(), [false], "a result of no status: not fallible");
            assert!(writer.failures.borrow().is_empty());
        });
    }

    /// Checks that a method handing out an interface by id is a maker of each kind of the API only where its call by that id is made.
    ///
    /// Here an argument no driven call makes (a sink, `impl`) makes none; without it, one maker per kind of DXGI, each
    /// asking that kind's id and storing `p0` of that kind.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_interface_by_id_is_made_for_each_kind_only_where_its_call_is() {
        with_writer_of(&[&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE], |writer| {
            let g = writer.g;
            let scope: Vec<usize> = (0..g.kinds.len()).collect();
            let kinds: Vec<usize> = scope.iter().copied().filter(|&k| g.apis[g.kinds[k].api].folder == DIRECTX_GRAPHICS_INFRASTRUCTURE.folder).collect();
            let result = "Result<directx_graphics_infrastructure::UnknownObject<Self::Api>, HResult>";
            let parts = || glued(vec![("riid", Part::Riid), ("object", Part::InterfaceOut { riid: 0 })]);
            let codecs = super::Codecs { decoders: BTreeMap::new(), defaults: BTreeSet::new(), modules: Vec::new(), shapes: super::Shapes::default() };
            let made_inputs = [("riid".to_string(), "&Guid".to_string())];
            let unmade_inputs = [("riid".to_string(), "&Guid".to_string()), ("sink".to_string(), "impl FnMut(&[u8])".to_string())];
            let call = |inputs| DrivenCall { place: "A::Query", bind: None, trait_path: "a::A", rust_name: "query", inputs, scope: &scope, riid: None };
            assert!(writer.makers_of(&call(&unmade_inputs), None, result, &parts(), &codecs).is_empty(), "an argument not made: no maker");
            let made = writer.makers_of(&call(&made_inputs), None, result, &parts(), &codecs);
            let places: Vec<String> = made.iter().map(|m| m.place.clone()).collect();
            let wanted: Vec<String> = kinds.iter().map(|&k| format!("A::Query for {}", g.kinds[k].name)).collect();
            assert_eq!(places, wanted, "one maker per kind of DXGI");
            for (maker, &k) in made.iter().zip(&kinds) {
                let iid = writer.iid(&g.kinds[k].newest);
                assert_eq!((maker.call.as_str(), maker.pattern.as_str(), maker.stores.as_slice()), (format!("a::A::query(&o.api, &{iid})").as_str(), format!("directx_graphics_infrastructure::UnknownObject::{}(p0)", g.kinds[k].name).as_str(), [(k, "p0".to_string())].as_slice()));
            }
            assert!(!kinds.is_empty() && writer.failures.borrow().is_empty());
        });
    }

    /// Checks that a row keeps from the system only a method the set carries, each once.
    ///
    /// The whole set's DXGI and Direct3D 11 rows are all listed, and with Direct3D 11 cut to one method, its rows are
    /// left out while DXGI's stay.
    ///
    /// Made up: Direct3D 11 cut to `ID3D11Buffer::GetDesc` (src/api.rs `only`); DXGI with one row twice.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_row_keeps_from_the_system_only_a_method_the_set_carries() {
        use crate::api::{Api, DIRECT3D_11};
        const CUT: Api = Api { only: &["ID3D11Buffer::GetDesc"], ..DIRECT3D_11 };
        let never = |apis: &[&Api]| {
            let mut found = Vec::new();
            with_writer_of(apis, |writer| {
                let in_reach: std::collections::BTreeSet<usize> = (0..apis.len()).collect();
                found = writer.never_reached(&in_reach);
            });
            found
        };
        let whole = never(&[&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE, &DIRECT3D_11]);
        let cut = never(&[&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE, &CUT]);
        let not_called = |api: &Api| -> Vec<&'static str> { api.pins.iter().filter(|pin| matches!(pin.hold, crate::api::Hold::NotCalled { .. })).map(|pin| pin.method).collect() };
        let dxgi = not_called(&DIRECTX_GRAPHICS_INFRASTRUCTURE);
        assert!(dxgi.contains(&"IDXGIDevice2::OfferResources") && not_called(&DIRECT3D_11).contains(&"ID3D11Device1::CreateDeferredContext1"));
        assert_eq!(whole, [dxgi.clone(), not_called(&DIRECT3D_11)].concat());
        assert_eq!(cut, dxgi);
        // A method two rows keep is listed once.
        const OFFERED: crate::api::Pin = crate::api::Pin { method: "IDXGIDevice2::OfferResources", relies: &[], hold: crate::api::Hold::NotCalled { why: "made up" }, test: "made_up" };
        const DOUBLED: Api = Api { pins: &[OFFERED, OFFERED], ..DIRECTX_GRAPHICS_INFRASTRUCTURE };
        assert_eq!(never(&[&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DOUBLED, &CUT]), ["IDXGIDevice2::OfferResources"]);
    }
}

#[cfg(test)]
mod write_failure_tests {
    /// Checks that a hostile crate's test file that cannot be written fails the writer, after the files before it were written.
    ///
    /// Made up: Direct3D 11's hostile crate written where its `tests/planned.rs` is a folder.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_test_file_that_cannot_be_written_fails_the_writer() {
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        let out = std::env::temp_dir().join(format!("gac-hostile-write-{}", std::process::id()));
        let crate_folder = out.join(crate::tree::CRATES_FOLDER).join("direct3d-11");
        let tests = crate_folder.join("implementation").join("hostile").join("tests");
        std::fs::create_dir_all(tests.join("planned.rs")).expect("a folder in the way");
        let mut answer = Ok(String::new());
        super::super::with_writer_of(apis, |writer| answer = super::write_hostile(writer, 3, &crate_folder));
        let written = ["lies.rs", "effects.rs"].map(|name| tests.join(name).is_file());
        let _ = std::fs::remove_dir_all(&out);
        assert!(answer.is_err(), "the writer fails");
        assert_eq!(written, [true, true], "lies.rs and effects.rs written first");
    }
}

#[cfg(test)]
mod answer_text_tests {
    use super::Shapes;

    /// Returns a shape of `fields` (name, type), C union or not.
    fn shape(fields: &[(&str, &str)], union: bool) -> (Vec<(String, String)>, bool) {
        (fields.iter().map(|(name, ty)| (name.to_string(), ty.to_string())).collect(), union)
    }

    /// Plain data of the test's own: Rust's `Debug` of it is the reference each text is held to.
    #[derive(Debug)]
    #[allow(dead_code, reason = "shown by Debug only")]
    struct Format(i32);

    #[derive(Debug)]
    #[allow(dead_code, reason = "shown by Debug only")]
    struct Desc {
        width: u32,
        format: Format,
        wide: bool,
        scale: f32,
        pair: [u16; 2],
        name: Option<u32>,
        list: Vec<u8>,
    }

    #[derive(Debug)]
    struct Empty {}

    fn shapes() -> Shapes {
        let mut shapes = Shapes::default();
        shapes.newtypes.insert("a::enumerations::Format".to_string());
        shapes.values.insert("a::enumerations::Mode".to_string(), vec![("a::enumerations::MODE_NONE".to_string(), 0), ("a::enumerations::MODE_ONE".to_string(), 1)]);
        let desc = [("width", crate::rust_types::U32), ("format", "a::enumerations::Format"), ("wide", crate::rust_types::BOOL), ("scale", crate::rust_types::F32), ("pair", "[u16; 2]"), ("name", "Option<u32>"), ("list", "Vec<u8>")];
        shapes.structs.insert("a::structures::Desc".to_string(), shape(&desc, false));
        shapes.structs.insert("a::structures::Empty".to_string(), shape(&[], false));
        shapes.structs.insert("a::structures::Held".to_string(), shape(&[("object", "Option<<Self::Api as A>::Buffer>"), ("count", crate::rust_types::U32)], false));
        shapes.structs.insert("a::structures::Either".to_string(), shape(&[("x", crate::rust_types::U32), ("y", crate::rust_types::F32)], true));
        shapes.structs.insert("a::structures::UnionThenUnknown".to_string(), shape(&[("either", "a::structures::Either"), ("other", "a::structures::Unknown")], false));
        shapes.structs.insert("a::structures::UnionThenDesc".to_string(), shape(&[("either", "a::structures::Either"), ("desc", "a::structures::Desc")], false));
        shapes
    }

    /// Checks that each number is the next of 1, 2 and on to `i8::MAX`, then 1 again, as recorder.rs `KnownValues` documents.
    ///
    /// A floating-point one is the value and a half; the text is Rust's `Debug` of the same values built by hand.
    #[test]
    fn a_known_value_shows_as_rusts_debug_of_the_values_drawn_in_order() {
        let shapes = shapes();
        let mut drawn = 0;
        let wanted = Desc { width: 1, format: Format(2), wide: true, scale: 3.5, pair: [4, 5], name: None, list: vec![6] };
        assert_eq!(shapes.known_text("a::structures::Desc", &mut drawn), Some(format!("{wanted:?}")));
        assert_eq!(drawn, 6);
        let mut drawn = 126;
        assert_eq!(shapes.known_text(crate::rust_types::U8, &mut drawn).as_deref(), Some("127"));
        assert_eq!(shapes.known_text(crate::rust_types::I64, &mut drawn).as_deref(), Some("1"));
        assert_eq!(shapes.known_text(crate::rust_types::F64, &mut drawn).as_deref(), Some("2.5"));
        assert_eq!(drawn, 129);
        assert_eq!(shapes.known_text("std::ffi::CString", &mut drawn), Some(format!("{:?}", c"known".to_owned())));
        assert_eq!(shapes.known_text("Option<std::ffi::CString>", &mut drawn), Some(format!("{:?}", Some(c"known".to_owned()))));
        assert_eq!(shapes.known_text("a::structures::Empty", &mut drawn), Some(format!("{:?}", Empty {})));
        assert_eq!(drawn, 129);
        // A structure holding an object shows as one, its values drawn all the same.
        let mut drawn = 0;
        assert_eq!(shapes.known_text("a::structures::Held<'_, Self::Api>", &mut drawn).as_deref(), Some("an object"));
        assert_eq!(drawn, 1);
        assert_eq!(shapes.known_text("a::structures::Either", &mut 0), None);
        assert_eq!(shapes.known_text("a::structures::Unknown", &mut 0), None);
    }

    /// Checks that a recorder's known value takes no salt.
    ///
    /// Where no C union is held it is the source's draws and literals (the same as `known`'s at any salt), and a union
    /// held anywhere (itself, a list's element, an array's) is an error naming it.
    #[test]
    fn a_known_value_without_a_salt_is_the_salted_one_or_names_the_union_held() {
        let shapes = shapes();
        let union = Err("a::structures::Either is a C union, whose known bytes are folded from a salt".to_string());
        assert_eq!(shapes.known_answer_without_union("a::structures::Either"), union);
        assert_eq!(shapes.known_answer_without_union("Vec<a::structures::Either>"), union);
        assert_eq!(shapes.known_answer_without_union("[a::structures::Either; 2]"), union);
        assert_eq!(shapes.known_argument_without_union("a::structures::Either"), union);
        assert_eq!(shapes.known_argument_without_union("Vec<a::structures::UnionThenDesc>"), union);
        let desc = "a::structures::Desc { width: drawn.draw::<u32>(), format: a::enumerations::Format(drawn.draw()), wide: true, \
                    scale: drawn.draw_half::<f32>(), pair: core::array::from_fn(|_| drawn.draw::<u16>()), name: None, list: vec![drawn.draw::<u8>()] }";
        assert_eq!(shapes.known_answer_without_union("a::structures::Desc"), Ok(Some(desc.to_string())));
        assert_eq!(shapes.known("a::structures::Desc", 1_000, false).as_deref(), Some(desc));
        assert_eq!(shapes.known_answer_without_union(crate::rust_types::U16), Ok(Some("drawn.draw::<u16>()".to_string())));
        assert_eq!(shapes.known_answer_without_union("a::structures::Unknown"), Ok(None));
        // A structure holding a union and a field of no known value has none, whatever the order of its fields.
        assert_eq!(shapes.known_answer_without_union("a::structures::UnionThenUnknown"), Ok(None));
        assert_eq!(shapes.known_answer_without_union("a::structures::UnionThenDesc"), union);
        // `valid`: an enumeration's first declared nonzero value by its constant, else a draw.
        assert_eq!(shapes.known_argument_without_union("a::enumerations::Mode"), Ok(Some("a::enumerations::MODE_ONE".to_string())));
        assert_eq!(shapes.known_answer_without_union("a::enumerations::Mode"), Ok(Some("a::enumerations::Mode(drawn.draw())".to_string())));
    }

    /// Checks that a suite's argument holding a C union in a form that takes no salt fails generation naming the argument and the union.
    #[test]
    fn an_argument_holding_a_union_unsalted_fails_generation_naming_it() {
        assert_eq!(
            super::argument_union_failure("A::Set", "desc", "a::structures::Either is a C union, whose known bytes are folded from a salt"),
            "SUITE ARGUMENT A::Set(desc): a::structures::Either is a C union, whose known bytes are folded from a salt, and this form of argument takes no salt"
        );
    }

    /// Checks that a salted known value folds a union's bytes from the salt: 1 to 126 from salt + offset, read little-endian by each member.
    ///
    /// A list's or an array's element takes the list's salt, a structure's field the salt 7 further per field.
    #[test]
    fn a_salted_union_is_its_salts_bytes_read_by_each_member() {
        let shapes = shapes();
        // Salt 3: bytes 4, 5, 6, 7.
        let either = "a::structures::Either { x: 0x7060504_u32, y: f32::from_bits(0x7060504) }";
        assert_eq!(shapes.known_answer("a::structures::Either", 3).as_deref(), Some(either));
        assert_eq!(shapes.known_answer("Vec<a::structures::Either>", 3), Some(format!("vec![{either}]")));
        assert_eq!(shapes.known_argument("[a::structures::Either; 2]", 3), Some(format!("core::array::from_fn(|_| {either})")));
        // The first field: salt 3 + 7 = 10, bytes 11 to 14.
        let field = "a::structures::Either { x: 0xe0d0c0b_u32, y: f32::from_bits(0xe0d0c0b) }";
        assert_eq!(shapes.known_answer("a::structures::UnionThenUnknown", 3), None);
        assert!(shapes.known_answer("a::structures::UnionThenDesc", 3).is_some_and(|value| value.starts_with(&format!("a::structures::UnionThenDesc {{ either: {field}, desc: "))));
        // A salt past 126 folds back: salt 126 is bytes 1 to 4.
        assert_eq!(shapes.known_argument("a::structures::Either", 126).as_deref(), Some("a::structures::Either { x: 0x4030201_u32, y: f32::from_bits(0x4030201) }"));
    }

    /// Checks that a suite's structure of objects whose field holds a C union fails generation with a message naming both.
    #[test]
    fn a_structure_of_objects_holding_a_union_fails_generation_naming_it() {
        assert_eq!(
            super::held_union_failure("a::structures::Bound", "a::structures::Either is a C union, whose known bytes are folded from a salt"),
            "HELD VALUE a::structures::Bound: a::structures::Either is a C union, whose known bytes are folded from a salt, and a structure of objects takes no salt"
        );
    }

    #[test]
    fn a_zero_value_shows_as_rusts_debug_of_the_types_default() {
        let shapes = shapes();
        let wanted = Desc { width: 0, format: Format(0), wide: false, scale: 0.0, pair: [0, 0], name: None, list: Vec::new() };
        assert_eq!(shapes.zero_text("a::structures::Desc"), Some(format!("{wanted:?}")));
        assert_eq!(shapes.zero_text("a::structures::Either"), None);
        assert_eq!(shapes.zero_text("a::structures::Unknown"), None);
    }
}

#[cfg(test)]
mod number_tests {
    use std::any::type_name;
    use std::collections::{BTreeMap, BTreeSet};

    use super::Shapes;

    /// Returns Rust's integer types, as Rust names them.
    fn integers() -> [&'static str; 10] {
        [type_name::<u8>(), type_name::<u16>(), type_name::<u32>(), type_name::<u64>(), type_name::<usize>(), type_name::<i8>(), type_name::<i16>(), type_name::<i32>(), type_name::<i64>(), type_name::<isize>()]
    }

    /// Returns Rust's floating-point number types, as Rust names them.
    fn floats() -> [&'static str; 2] {
        [type_name::<f32>(), type_name::<f64>()]
    }

    /// Checks that a known value of every number type is the source's next draw of it.
    ///
    /// It is a whole draw for an integer, a half for a float.
    #[test]
    fn a_known_value_of_every_number_type_is_a_draw_of_that_type() {
        let shapes = Shapes::default();
        for ty in integers() {
            assert_eq!(shapes.known_answer_without_union(ty), Ok(Some(format!("drawn.draw::<{ty}>()"))), "{ty}");
            assert_eq!(shapes.known_argument(ty, 0), Some(format!("drawn.draw::<{ty}>()")), "{ty}");
        }
        for ty in floats() {
            assert_eq!(shapes.known_answer_without_union(ty), Ok(Some(format!("drawn.draw_half::<{ty}>()"))), "{ty}");
            assert_eq!(shapes.known_argument(ty, 0), Some(format!("drawn.draw_half::<{ty}>()")), "{ty}");
        }
    }

    /// Checks that the zero of every number type is a literal of that type, and that its text is Rust's `Debug` of zero.
    #[test]
    fn the_zero_of_every_number_type_is_a_literal_of_it_shown_as_rust_shows_zero() {
        let shapes = Shapes::default();
        let integer_zeros = [format!("{:?}", 0_u8), format!("{:?}", 0_u16), format!("{:?}", 0_u32), format!("{:?}", 0_u64), format!("{:?}", 0_usize), format!("{:?}", 0_i8), format!("{:?}", 0_i16), format!("{:?}", 0_i32), format!("{:?}", 0_i64), format!("{:?}", 0_isize)];
        for (ty, shown) in integers().into_iter().zip(integer_zeros) {
            assert_eq!(shapes.zero(ty), Some(format!("0_{ty}")), "{ty}");
            assert_eq!(shapes.zero_text(ty), Some(shown), "{ty}");
        }
        for (ty, shown) in floats().into_iter().zip([format!("{:?}", 0.0_f32), format!("{:?}", 0.0_f64)]) {
            assert_eq!(shapes.zero(ty), Some(format!("0.0_{ty}")), "{ty}");
            assert_eq!(shapes.zero_text(ty), Some(shown), "{ty}");
        }
    }

    /// Checks that a known value's text of every number type is the source's next draw.
    ///
    /// It is the value for an integer, the value and a half for a float.
    #[test]
    fn a_known_text_of_every_number_type_is_the_next_draw() {
        let shapes = Shapes::default();
        for ty in integers() {
            assert_eq!(shapes.known_text(ty, &mut 0).as_deref(), Some("1"), "{ty}");
        }
        for ty in floats() {
            assert_eq!(shapes.known_text(ty, &mut 0).as_deref(), Some("1.5"), "{ty}");
        }
    }

    /// Checks that a refused answer of every integer type shows Rust's `Debug` of zero, and of a float or a `bool` has no text.
    #[test]
    fn a_refused_integer_shows_zero_and_a_float_or_bool_no_text() {
        let integer_zeros = [format!("{:?}", 0_u8), format!("{:?}", 0_u16), format!("{:?}", 0_u32), format!("{:?}", 0_u64), format!("{:?}", 0_usize), format!("{:?}", 0_i8), format!("{:?}", 0_i16), format!("{:?}", 0_i32), format!("{:?}", 0_i64), format!("{:?}", 0_isize)];
        for (ty, shown) in integers().into_iter().zip(integer_zeros) {
            assert_eq!(super::refused_debug(ty), Some(shown), "{ty}");
        }
        for ty in floats().into_iter().chain([type_name::<bool>()]) {
            assert_eq!(super::refused_debug(ty), None, "{ty}");
        }
    }

    /// Checks that every number type has Rust's own layout and is read from its own little-endian bytes.
    ///
    /// An integer is read as its value, a float as its bits, marking exactly its own bytes read. The bytes are 1 to 8;
    /// each wanted value is Rust's own `from_le_bytes` of the type's first bytes.
    #[test]
    fn every_number_type_is_read_from_its_own_little_endian_bytes() {
        let shapes = Shapes::default();
        let bytes = [1_u8, 2, 3, 4, 5, 6, 7, 8];
        let wanted = [
            (size_of::<u8>(), align_of::<u8>(), format!("{:#x}_u8", u8::from_le_bytes([1]))),
            (size_of::<u16>(), align_of::<u16>(), format!("{:#x}_u16", u16::from_le_bytes([1, 2]))),
            (size_of::<u32>(), align_of::<u32>(), format!("{:#x}_u32", u32::from_le_bytes([1, 2, 3, 4]))),
            (size_of::<u64>(), align_of::<u64>(), format!("{:#x}_u64", u64::from_le_bytes(bytes))),
            (size_of::<usize>(), align_of::<usize>(), format!("{:#x}_usize", usize::from_le_bytes(bytes))),
            (size_of::<i8>(), align_of::<i8>(), format!("{:#x}_i8", i8::from_le_bytes([1]))),
            (size_of::<i16>(), align_of::<i16>(), format!("{:#x}_i16", i16::from_le_bytes([1, 2]))),
            (size_of::<i32>(), align_of::<i32>(), format!("{:#x}_i32", i32::from_le_bytes([1, 2, 3, 4]))),
            (size_of::<i64>(), align_of::<i64>(), format!("{:#x}_i64", i64::from_le_bytes(bytes))),
            (size_of::<isize>(), align_of::<isize>(), format!("{:#x}_isize", isize::from_le_bytes(bytes))),
            (size_of::<f32>(), align_of::<f32>(), format!("f32::from_bits({:#x})", f32::from_le_bytes([1, 2, 3, 4]).to_bits())),
            (size_of::<f64>(), align_of::<f64>(), format!("f64::from_bits({:#x})", f64::from_le_bytes(bytes).to_bits())),
        ];
        for (ty, (size, align, value)) in integers().into_iter().chain(floats()).zip(wanted) {
            assert_eq!(shapes.layout(ty), Some((size, align)), "{ty}");
            let mut read = [false; 8];
            assert_eq!(shapes.read_value(ty, &bytes, 0, &mut read), Some(value), "{ty}");
            assert_eq!(read, core::array::from_fn(|at| at < size), "{ty}");
        }
        // An array's elements lie one after another.
        let mut read = [false; 8];
        assert_eq!(shapes.read_value("[u16; 3]", &bytes, 0, &mut read), Some("[0x201_u16, 0x403_u16, 0x605_u16]".to_string()));
        assert_eq!(read, core::array::from_fn(|at| at < 6));
    }

    /// Checks that the hostile driver's random value of every number type and of a `bool` is one random value of it.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_random_value_of_every_number_type_is_one_of_it() {
        super::super::with_writer_of_no_api(|writer| {
            let codecs = super::Codecs { decoders: BTreeMap::new(), defaults: BTreeSet::new(), modules: Vec::new(), shapes: Shapes::default() };
            for ty in integers().into_iter().chain(floats()).chain([type_name::<bool>()]) {
                let (mut prelude, mut counter) = (String::new(), 0);
                assert_eq!(writer.argument_random(ty, &[], &codecs, &mut prelude, &mut counter), Some(format!("r.value::<{ty}>()")), "{ty}");
                assert_eq!((prelude.as_str(), counter), ("", 0), "{ty}");
            }
        });
    }

    /// Checks that a structure of one public integer field is a newtype the hostile suite knows, and of a float not.
    ///
    /// A structure of one `bool` field is no such newtype either.
    ///
    /// Made up: COM's structures.rs holding `N<type>(pub <type>)` for every number type and `bool`.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_structure_of_one_integer_field_is_a_newtype_and_of_a_float_or_bool_not() {
        let out = std::env::temp_dir().join(format!("gac-newtypes-{}", std::process::id()));
        let folder = out.join("component-object-model");
        std::fs::create_dir_all(&folder).expect("a made-up crate");
        let all: Vec<&str> = integers().into_iter().chain(floats()).chain([type_name::<bool>()]).collect();
        let structures: String = all.iter().map(|ty| format!("pub struct N{ty}(pub {ty});\n")).collect();
        std::fs::write(folder.join("structures.rs"), structures).expect("a made-up structures.rs");
        super::super::with_writer_of(&[&crate::api::COMPONENT_OBJECT_MODEL], |writer| {
            let codecs = super::codecs(writer, &out);
            let known: Vec<bool> = all.iter().map(|ty| codecs.shapes.newtypes.contains(&format!("component_object_model::structures::N{ty}"))).collect();
            assert_eq!(known, all.iter().map(|ty| integers().contains(ty)).collect::<Vec<bool>>());
        });
        let _ = std::fs::remove_dir_all(&out);
    }
}

#[cfg(test)]
mod union_failure_tests {
    use super::{Codecs, Shapes, argument_union_failure, held_union_failure};
    use crate::emit::glue::{generation_with, with_writer_of_no_api};

    /// Why a known value takes no C union where no salt reaches it (`Shapes::known_in`'s error).
    const WHY: &str = "a::structures::Either is a C union, whose known bytes are folded from a salt";

    /// Returns a made-up union, a structure of objects holding it, and one holding a field of no known value.
    fn codecs() -> Codecs {
        let either: &[(&str, &str)] = &[("x", crate::rust_types::U32), ("y", crate::rust_types::F32)];
        let shapes = Shapes::of_structures(&[
            ("a::structures::Either", either, true),
            ("a::structures::Bound", &[("count", crate::rust_types::U32), ("either", "a::structures::Either")], false),
            ("a::structures::Unknowing", &[("other", "a::structures::Unknown")], false),
        ]);
        Codecs { decoders: Default::default(), defaults: Default::default(), modules: Vec::new(), shapes }
    }

    /// Checks that a suite argument that takes no salt and holds a C union fails generation.
    ///
    /// It pushes `argument_union_failure`'s message, once per argument: a fixed array, a list's element, an optional
    /// list's element, and a value a line of src/api.rs completes (`@KNOWN@`, here CreateGraphicsPipelineState's `desc`).
    /// It makes no argument, but the optional list, which it passes as none.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_suite_argument_holding_a_union_unsalted_fails_generation() {
        let completed = "ID3D12Device::CreateGraphicsPipelineState";
        let cases = [
            ("A::Fixed", "pair", "&[a::structures::Either; 2]", None),
            ("A::Listed", "list", "&[a::structures::Either]", None),
            ("A::Optional", "maybe", "Option<&[a::structures::Either]>", Some("None".to_string())),
            (completed, "desc", "&a::structures::Either", None),
        ];
        for (place, name, ty, made) in cases {
            with_writer_of_no_api(|writer| {
                let (mut prelude, mut counter) = (String::new(), 0);
                assert_eq!(writer.argument(place, name, ty, &[], &codecs(), &mut prelude, &mut counter), made, "{place}");
                let message = argument_union_failure(place, name, WHY);
                assert_eq!(*writer.failures.borrow(), vec![message.clone()], "{place}");
                assert_eq!(generation_with(&writer.failures.borrow()), Err(format!("COMPLETE FAILED: 1 findings\n{message}\n")));
            });
        }
    }

    /// Checks that a suite's structure of objects holding a C union is made of nothing and fails generation.
    ///
    /// The failure is `held_union_failure`'s message; one whose field has no known value is made of nothing and fails
    /// nothing here.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_structure_of_objects_holding_a_union_fails_generation() {
        with_writer_of_no_api(|writer| {
            assert_eq!(writer.held_value("a::structures::Bound", &[], &codecs()), None);
            let message = held_union_failure("a::structures::Bound", WHY);
            assert_eq!(*writer.failures.borrow(), vec![message.clone()]);
            assert_eq!(generation_with(&writer.failures.borrow()), Err(format!("COMPLETE FAILED: 1 findings\n{message}\n")));
        });
        with_writer_of_no_api(|writer| {
            assert_eq!(writer.held_value("a::structures::Unknowing", &[], &codecs()), None);
            assert!(writer.failures.borrow().is_empty());
        });
    }
}

#[cfg(test)]
mod argument_guard_tests {
    use super::{Codecs, Shapes};
    use crate::emit::glue::with_writer_of_no_api;

    /// Returns no decoder, and only the made-up structures `defaults` deriving `Default`.
    fn codecs(defaults: &[&str]) -> Codecs {
        Codecs { decoders: Default::default(), defaults: defaults.iter().map(|path| path.to_string()).collect(), modules: Vec::new(), shapes: Shapes::default() }
    }

    /// Checks that a call's caller's bytes are `lying`, then `lying<n>`, each bound once with a memory writer of its own.
    ///
    /// Each is passed with that writer; an optional one is passed as some.
    ///
    /// `n` is the call's next number.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_further_bytes_argument_is_bound_to_its_own_name() {
        with_writer_of_no_api(|writer| {
            let (mut prelude, mut counter, codecs) = (String::new(), 0, codecs(&[]));
            let mut bytes = |name: &str, ty: &str| writer.argument("A::Copy", name, ty, &[], &codecs, &mut prelude, &mut counter);
            let (into, from) = (bytes("into", "&mut dyn VolatileBytesMut"), bytes("from", "Option<&mut dyn VolatileBytesMut>"));
            let held = |var: &str| format!("component_object_model::structures::HeldBytesMut {{ bytes: &mut {var}, memory_writer: &mut {var}_writer }}");
            assert_eq!((into, from), (Some(held("lying")), Some(format!("Some({})", held("lying1")))));
            assert_eq!(prelude, "        let mut lying = bytes();\n        let mut lying_writer = MemoryWriter::new();\n        let mut lying1 = bytes();\n        let mut lying1_writer = MemoryWriter::new();\n");
        });
    }

    /// Checks that a held object is bound, and a missing one leaves the call with its return type's default.
    #[test]
    fn a_missing_object_leaves_the_call_with_its_default() {
        let mut prelude = String::new();
        super::bind_held(&mut prelude, "v1", "o.k3.as_ref()");
        assert_eq!(prelude, "        let Some(v1) = o.k3.as_ref() else { return Default::default(); };\n");
    }

    /// Checks that a driven call given an interface id that names none of its arguments makes no call and fails generation.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_interface_id_naming_no_argument_fails_generation() {
        with_writer_of_no_api(|writer| {
            let inputs = [("desc".to_string(), crate::rust_types::U32.to_string())];
            assert_eq!(writer.driven_call(&super::DrivenCall { place: "A::Query", bind: None, trait_path: "A", rust_name: "query", inputs: &inputs, scope: &[], riid: Some(("riid", "IID_A")) }, &codecs(&[])), None);
            assert_eq!(*writer.failures.borrow(), vec!["DRIVEN CALL A::Query: the interface id riid names no argument".to_string()]);
        });
    }

    /// Checks that a suite's structure argument is its default, or none where it cannot be made.
    ///
    /// It is its default where it is a GUID or derives `Default`, and none where no decoder of it was read; an object
    /// of another implementation, an `impl` and a `dyn` type are never made; any other is its default.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_suite_argument_is_its_default_none_or_never_made_by_its_type() {
        with_writer_of_no_api(|writer| {
            let codecs = codecs(&["a::structures::Plain"]);
            let (mut prelude, mut counter) = (String::new(), 0);
            let mut argument = |ty: &str| writer.argument("A::Set", "value", ty, &[], &codecs, &mut prelude, &mut counter);
            assert_eq!(argument("&a::structures::Guid").as_deref(), Some("&Default::default()"));
            assert_eq!(argument("&a::structures::Plain").as_deref(), Some("&Default::default()"));
            assert_eq!(argument("&a::structures::Undecoded"), None);
            assert_eq!(argument("a::Foreign"), None);
            assert_eq!(argument("impl Sized"), None);
            assert_eq!(argument("&dyn Sized"), None);
            assert_eq!(argument("a::Other").as_deref(), Some("Default::default()"));
            assert!(writer.failures.borrow().is_empty());
        });
    }

    /// Checks that the fuzzer makes no foreign, `impl` or `dyn` argument, and none it knows nothing of: never a value that does not vary.
    ///
    /// A list is of `count` elements bound in the prelude (`s<n>`); one of references is not made (no element outlives the
    /// expression that makes it).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_random_argument_of_another_implementation_impl_or_dyn_is_never_made() {
        with_writer_of_no_api(|writer| {
            let structures = Shapes::of_structures(&[("a::structures::Listing", &[("list", "&[u32]")], false), ("a::structures::Counting", &[("count", "u32")], false)]);
            let (mut prelude, mut counter, codecs) = (String::new(), 0, Codecs { shapes: structures, ..codecs(&[]) });
            let mut random = |ty: &str| writer.argument_random(ty, &[], &codecs, &mut prelude, &mut counter);
            assert_eq!(random("a::Foreign"), None);
            assert_eq!(random("impl Sized"), None);
            assert_eq!(random("&dyn Sized"), None);
            assert_eq!(random("a::Other"), None);
            assert_eq!(random("&[&u32]"), None);
            assert_eq!(random("&[&[u8]]"), None, "an element bound in lines of its own");
            assert_eq!(random("a::structures::Listing"), None, "a field bound in lines of its own");
            assert_eq!(random("a::structures::Counting").as_deref(), Some("a::structures::Counting { count: r.value::<u32>() }"));
            let list = random("&[u32]").expect("a list");
            let name = list.trim_end_matches(".as_slice()");
            assert_eq!(prelude, format!("        let {name}: Vec<_> = (0..count).map(|_| r.value::<u32>()).collect();\n"));
        });
    }
}

#[cfg(test)]
mod codecs_tests {
    use crate::emit::glue::with_writer_of;

    /// Checks that a decoder is read from data.rs with the size its `Reads .. from the <size> bytes` line states.
    ///
    /// None is read before any size is stated, and none of a generic structure (its decoder needs the API's type).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_decoder_is_read_only_with_a_stated_size_and_of_no_generic_structure() {
        let out = std::env::temp_dir().join(format!("gac-codecs-{}", std::process::id()));
        let direct = out.join("component-object-model").join("implementation").join("direct");
        std::fs::create_dir_all(&direct).expect("a made-up crate");
        let data = "pub fn decode_first(bytes: &[u8]) -> a::structures::First {\n\
                    /// Reads `Generic` from the 8 bytes C lays out.\n\
                    pub fn decode_generic(bytes: &[u8]) -> a::structures::Generic<A> {\n\
                    /// Reads `Plain` from the 4 bytes C lays out.\n\
                    pub fn decode_plain(bytes: &[u8]) -> a::structures::Plain {\n";
        std::fs::write(direct.join("data.rs"), data).expect("a made-up data.rs");
        with_writer_of(&[&crate::api::COMPONENT_OBJECT_MODEL], |writer| {
            let codecs = super::codecs(writer, &out);
            let plain = ("a::structures::Plain".to_string(), ("data_component_object_model".to_string(), "plain".to_string(), 4));
            assert_eq!(codecs.decoders, std::collections::BTreeMap::from([plain]));
        });
        let _ = std::fs::remove_dir_all(&out);
    }
}
