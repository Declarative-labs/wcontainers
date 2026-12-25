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

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use super::{ATOMIC_INVARIANT_DEPENDENCY, GLUED, MEMORY_WRITE_LOGS_DEPENDENCY, Part, Writer, direct_alias, snake};
use crate::api::Exception;
use crate::emit::{DEV_DEPENDENCIES, HELD_BYTES_TYPE, OBJECT_OF_KINDS, alias, package};
use crate::names::{self, LINE_BREAK, NAME_LIST_SEPARATOR, PATH_SEPARATOR, REFERENCE_OF_EVERY_KIND, REFERENCE_SUFFIX, WORD_SEPARATOR};
use crate::rust_types::{self, API_ITSELF, API_OF_AN_OBJECT, BLOCK_OPEN, DEFAULT_VALUE, GENERIC_CLOSE, GENERIC_OPEN, GROUP_CLOSE, GROUP_OPEN, INDENT, LENGTH_SEPARATOR, LIST_CLOSE, LIST_OPEN, LIST_START, NONE_TEXT, OPTION_START, PUBLIC_STRUCT, REFERENCE, RESULT_START, SLICE_START, STATEMENT_END, STRUCTURES_MODULE, TYPE_SEPARATOR, UNIT, VOLATILE_BYTES};
use crate::tree::{DIRECT_FOLDER, HOSTILE_FOLDER, IMPLEMENTATIONS_FOLDER, MANIFEST_FILE, RECORDER_FOLDER, TESTS_FOLDER};

/// A call of the conformance suite's limit drive.
struct LimitCall {
    /// What is limited, as its label says it after the method's place: a count or a field.
    what: String,
    place: String,
    prelude: String,
    call: String,
    /// The limit: an expression of a `usize`.
    most: String,
    /// The answer a glue's refusal gives.
    refused: Option<String>,
    /// Whether the implementation is asked how many first (a count by pointer).
    asked_first: bool,
}

/// A count or a field of one method whose arrays a glue limits.
struct LimitedPart {
    /// What it is, by the header's name of it.
    what: String,
    /// The trait's arguments it is in, each with how it is at the limit; none of a count by pointer.
    limited: Vec<(String, super::Limited)>,
    most: String,
    asked_first: bool,
}

/// Returns the limit `most` as an expression of a `usize`: a shift where it is a power of two, as the glues write theirs.
fn limit_expression(most: u64) -> String {
    if most.is_power_of_two() { format!("1 << {}", most.trailing_zeros()) } else { most.to_string() }
}

/// Returns every count and field of a method whose arrays a glue limits, with the arguments the trait carries each by.
///
/// A count the glue limits (src/glue.rs `count_limit`), a count a header's range bounds (src/api.rs `CountRange`, its
/// start zero, so that the count alone reaches the range's end), a count of descriptors, and a field that points at
/// elements of its own (src/glue.rs `Indirect`).
fn limited_parts(method: &crate::metadata::Method, glued: &super::Glued) -> Vec<LimitedPart> {
    let counted = |count: usize| -> Vec<(String, super::Limited)> {
        let of_it = |part: &Part| matches!(part, Part::ValuesIn { count: c, .. } | Part::ObjectsIn { count: c, .. } | Part::Descriptors { count: c, .. } if *c == count);
        glued.parts.iter().filter(|(_, part)| of_it(part)).map(|(name, _)| (name.clone(), super::Limited::Array)).collect()
    };
    let named = |count: usize| &method.params[count].name;
    let mut parts = Vec::new();
    for (at, (name, part)) in glued.parts.iter().enumerate() {
        if let Some(most) = super::count_limit(glued, at) {
            let mut limited = counted(at);
            // (Where it counts arrays out, the trait takes the count itself.)
            if glued.parts.iter().any(|(_, part)| matches!(part, Part::ValuesOut { count, by_pointer: false, .. } | Part::ObjectsOut { count, .. } if *count == at)) {
                limited.push((name.clone(), super::Limited::Count));
            }
            parts.push(LimitedPart { what: format!("count {}", named(at)), limited, most: limit_expression(super::limit_number(most)), asked_first: matches!(part, Part::CountByPointer) });
        }
        if let Part::Descriptors { count, most, .. } = part {
            parts.push(LimitedPart { what: format!("count {}", named(*count)), limited: counted(*count), most: format!("usize::try_from({most}).unwrap_or(usize::MAX)"), asked_first: false });
        }
        if let Part::StructIn { coded, .. } = part {
            let fields = coded.indirect.iter().filter(|item| item.count.is_some());
            parts.extend(fields.map(|item| LimitedPart { what: format!("field {name}.{}", item.rust), limited: vec![(name.clone(), super::Limited::Field(item.rust.clone()))], most: limit_expression(super::limit_number(super::most_of(&item.what))), asked_first: false }));
        }
    }
    for (count, most, start, ..) in &glued.ranges {
        let mut limited = counted(*count);
        limited.extend(start.map(|start| (glued.parts[start].0.clone(), super::Limited::Value("u32::MIN".to_string()))));
        parts.push(LimitedPart { what: format!("range {}", named(*count)), limited, most: limit_expression(u64::from(*most)), asked_first: false });
    }
    parts
}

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

/// An object's kind and identity as a list's text shows it: `#`, the kind, `@`, the identity.
fn named(kind: &str, identity: u64) -> String {
    let mut name = String::from('#');
    name.push_str(kind);
    name.push('@');
    name.push_str(&identity.to_string());
    name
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
    use vstd::prelude::Ghost;
    use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;

    use super::touch;

    /// `touch` leaves bytes lent through the glue's bounded view holding its pattern, 0xa5, in all but their last eight,
    /// which hold 0x5a: what it writes past their end the view cuts.
    #[test]
    fn touched_bytes_hold_the_pattern_then_the_last_word() {
        let mut held = [0_u8; 24];
        let mut bytes = wcontainers_component_object_model_direct::BoundedBytes::new(wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice::new(&mut held, Ghost::assume_new(), &mut MemoryWriter::new()));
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

/// What the arguments of the call the suite writes now named and listed so far, so that no two are one object or one length.
#[derive(Default)]
pub(super) struct Passed {
    /// How many objects each field of the suite's `Objects` gave (`Held`).
    named: BTreeMap<String, usize>,
    /// The parameter that counts each list, by the list's name, and how many elements the lists of each count hold.
    counts: BTreeMap<String, usize>,
    lengths: BTreeMap<usize, usize>,
    /// While one element of a list at a limit is written: how many objects of each field it named, each time one of its own.
    each: Option<BTreeMap<String, usize>>,
}

/// Writes the next element of a list argument, or the list of the elements it is given.
type Element<'e> = &'e mut dyn FnMut() -> Option<String>;
type ListOf<'e> = &'e dyn Fn(Element<'_>) -> Option<String>;

/// Returns a call of the suite with what it notes, by its place, whether both glues carry it, its result, its lines, itself, and
/// whether it is at a limit.
type Compared<'c> = &'c dyn Fn(&str, bool, &str, &str, &str, bool) -> String;

/// The name an element of a list at a limit has of its place in it, and the count of those before the limit.
const EACH: &str = "each";

/// The objects the suite needs of one field of its `Objects`: how many its calls name at once, and for each limit its lists reach how
/// many each element names.
#[derive(Default)]
pub(super) struct Wanted {
    most: usize,
    limits: BTreeMap<String, usize>,
}

/// Returns the field of the suite's and the driver's objects holding an object of kind `kind`.
fn kind_field(kind: usize) -> String {
    format!("k{kind}")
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

    /// Returns the makers of a heap of each type the descriptor line's methods of API `api` take, each with the field that holds it.
    ///
    /// By the line's making method on the device held, a description of descriptors of that type (src/api.rs `SUITE_HEAP`).
    fn descriptor_heap_makers(&self, api: usize) -> Vec<FieldMaker> {
        let Some((device_kind, heap_kind)) = self.descriptor_kinds(api) else { return Vec::new() };
        let Some(Exception::Descriptors { made_by, device, .. }) = self.g.descriptors_line() else { return Vec::new() };
        let Some(device_key) = self.g.interface_api.keys().find(|k| k.1 == *device).cloned() else { return Vec::new() };
        let method = crate::names::escaped(snake(made_by.split(PATH_SEPARATOR).nth(1).unwrap_or_default()));
        let heap_iid = self.iid(&self.g.kinds[heap_kind].newest);
        let maker = |(t, visible): (i32, bool)| {
            let form = if visible { crate::api::SUITE_VISIBLE_HEAP } else { crate::api::SUITE_HEAP };
            let desc = form.replace("{}", &self.g.heap_type_constant(t).unwrap_or_else(|| format!("direct3d_12::enumerations::DescriptorHeapType({t})")));
            FieldMaker {
                field: heap_field(t, visible),
                what: "The descriptor line's heap (src/api.rs), of a type its methods take.",
                device: kind_field(device_kind),
                call: format!("{}::{method}(device, {desc}, &{heap_iid})", self.trait_path(&device_key)),
                pattern: format!("{}::UnknownObject::{}(made)", alias(self.g.apis[api]), self.g.kinds[heap_kind].name),
            }
        };
        self.descriptor_heap_types(api).into_iter().map(maker).collect()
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

    /// Returns the makers of the buffers `buffers` whose GPU addresses the calls pass.
    ///
    /// Each by the line's making method on the device held, with src/api.rs `SUITE_BUFFER` of `width` bytes and no clear value (a
    /// buffer has none).
    fn address_buffer_makers(&self, api: usize, buffers: &[&str], width: u64) -> Vec<FieldMaker> {
        let Some((device_kind, resource_kind)) = self.address_kinds(api) else { return Vec::new() };
        let Some(Exception::Addresses { made_by, .. }) = self.g.addresses_line() else { return Vec::new() };
        let Some(Exception::Descriptors { device, .. }) = self.g.descriptors_line() else { return Vec::new() };
        let Some(device_key) = self.g.interface_api.keys().find(|k| k.1 == *device).cloned() else { return Vec::new() };
        let method = crate::names::escaped(snake(made_by.split(PATH_SEPARATOR).nth(1).unwrap_or_default()));
        let iid = self.iid(&self.g.kinds[resource_kind].newest);
        let maker = |buffer: &&str| FieldMaker {
            field: (*buffer).to_string(),
            what: "The GPU address line's buffer (src/api.rs `SUITE_BUFFER`).",
            device: kind_field(device_kind),
            call: format!("{}::{method}(device, {}, {}, &{iid})", self.trait_path(&device_key), crate::api::SUITE_BUFFER.replace("{}", &width.to_string()), rust_types::NONE_TEXT),
            pattern: format!("{}::UnknownObject::{}(made)", alias(self.g.apis[api]), self.g.kinds[resource_kind].name),
        };
        buffers.iter().map(maker).collect()
    }

    /// Returns the structure holding GPU addresses whose trait form is the type `path` (without its generic), as the glue codes it.
    fn address_coded(&self, path: &str) -> Option<super::Coded> {
        self.coded.borrow().values().flatten().find(|coded| !coded.addresses.is_empty() && coded.path.trim_end_matches("<u64>") == path).cloned()
    }

    /// Returns an argument holding GPU addresses (the GPU address line) of type `ty`.
    ///
    /// One, a structure holding them (an optional one, or a list of them as `list` writes one), each address as `address` gives
    /// it, and every other field what `other` gives for its type and name.
    ///
    /// None for a type holding no address, or a field `other` cannot make.
    fn address_value(&self, ty: &str, address: &mut dyn FnMut() -> String, other: &mut dyn FnMut(&str, &str) -> Option<String>, list: ListOf<'_>) -> Option<String> {
        let api = self.g.address_api()?;
        let path = format!("{}::GpuAddress<", alias(self.g.apis[api]));
        let t = ty.trim();
        if !t.contains(&path) {
            return None;
        }
        if t.starts_with(&path) {
            return Some(address());
        }
        let mut structure = |inner: &str| -> Option<String> {
            let path = inner.trim().trim_start_matches(REFERENCE).split_once(GENERIC_OPEN)?.0.to_string();
            let coded = self.address_coded(&path)?;
            let mut fields = Vec::new();
            for field in &coded.fields {
                let value = match coded.addresses.iter().find(|(named, ..)| named == field) {
                    Some((_, _, Some(_), ..)) => format!("Some({})", address()),
                    Some(_) => address(),
                    None => other(&path, field)?,
                };
                fields.push(format!("{field}: {value}"));
            }
            Some(format!("{path} {{ {} }}", fields.join(NAME_LIST_SEPARATOR)))
        };
        if let Some(inner) = t.strip_prefix(OPTION_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
            return structure(inner).map(|value| format!("Some(&{value})"));
        }
        if let Some(element) = t.strip_prefix(SLICE_START).and_then(|rest| rest.strip_suffix(LIST_CLOSE)) {
            return list(&mut || structure(element));
        }
        structure(t).map(|value| if t.starts_with(REFERENCE) { format!("&{value}") } else { value })
    }

    /// Returns the object the next element or argument names of the field `field`, bound in `prelude` (`bind_held`).
    ///
    /// In a list at a limit (`Passed::each`) every element's object is bound first, and the element names its own.
    fn field_object(&self, field: &str, prelude: &mut String, numbers: &mut Numbers) -> String {
        let var = numbers.draw(VALUE_VARIABLE);
        let mut passed = self.passed.borrow_mut();
        let Some(passed) = passed.as_mut() else {
            bind_held(prelude, &var, &format!("o.{field}.as_ref()"));
            return var;
        };
        if let Some(place) = self.place_at_limit(passed, field) {
            let _ = writeln!(prelude, "        let {var}: Vec<_> = (0..at).filter_map(|{EACH}| o.{field}.get({place})).collect();\n        if {var}.len() < at {{\n            return Default::default();\n        }}");
            return format!("{var}[{EACH}]");
        }
        let at = passed.named.entry(field.to_string()).or_default();
        bind_held(prelude, &var, &held_at(field, *at));
        *at += 1;
        self.want(field, *at);
        var
    }

    /// Notes that a call of the suite names `count` objects of the field `field`.
    fn want(&self, field: &str, count: usize) {
        let mut wanted = self.wanted.borrow_mut();
        let wanted = wanted.entry(field.to_string()).or_default();
        wanted.most = wanted.most.max(count);
    }

    /// Returns the place in the field `field` of the object an element of a list at a limit names next, if one is written: past
    /// those the arguments before the list name, and past those every element named before.
    fn place_at_limit(&self, passed: &mut Passed, field: &str) -> Option<String> {
        let named = passed.each.as_mut()?.entry(field.to_string()).or_default();
        let before = passed.named.get(field).copied().unwrap_or_default();
        let place = [(before > 0).then(|| before.to_string()), Some(EACH.to_string()), (*named > 0).then(|| format!("{named} * at"))];
        *named += 1;
        let mut wanted = self.wanted.borrow_mut();
        let most = wanted.entry(field.to_string()).or_default().limits.entry(self.suite_most.borrow().clone()).or_default();
        *most = (*most).max(*named);
        Some(place.into_iter().flatten().collect::<Vec<_>>().join(" + "))
    }

    /// Returns the list argument `name`: as many elements as the lists of its count hold, each as `element` writes it.
    ///
    /// Where the argument is at a glue's limit (`suite_limit`), `at` of them.
    fn list_of(&self, name: &str, element: Element<'_>) -> Option<String> {
        if self.limit_of(name) == Some(super::Limited::Array) {
            if let Some(passed) = self.passed.borrow_mut().as_mut() {
                passed.each = Some(BTreeMap::new());
            }
            let one = element();
            let named = self.passed.borrow_mut().as_mut().and_then(|passed| passed.each.take());
            let each = if named.is_some_and(|named| !named.is_empty()) { EACH } else { "_" };
            return one.map(|one| format!("&(0..at).map(|{each}| {one}).collect::<Vec<_>>()[..]"));
        }
        let elements: Option<Vec<String>> = (0..self.length_of(name)).map(|_| element()).collect();
        elements.map(|elements| format!("&[{}]", elements.join(NAME_LIST_SEPARATOR)))
    }

    /// Returns how many elements the list argument `name` holds: as many as the others its parameter counts, and unlike every other list of the call.
    fn length_of(&self, name: &str) -> usize {
        let mut passed = self.passed.borrow_mut();
        let Some(passed) = passed.as_mut() else { return FEWEST_ELEMENTS };
        let Some(count) = passed.counts.get(name) else { return self.lists.borrow().next() };
        *passed.lengths.entry(*count).or_insert_with(|| self.lists.borrow().next())
    }

    /// Returns how the argument `name` is at a glue's limit in the call written now, if it is.
    fn limit_of(&self, name: &str) -> Option<super::Limited> {
        self.suite_limit.borrow().iter().find(|(limited, _)| limited == name).map(|(_, how)| how.clone())
    }

    /// Returns a descriptor argument the suite or the driver passes: of a heap of the type the method takes, each its own, bound in `prelude` (`field_object`).
    ///
    /// One, an optional one or a list, by `ty`. Its index is a number of its own from 1, and 1 in a list at a limit.
    fn descriptor_argument(&self, place: &str, name: &str, ty: &str, prelude: &mut String, numbers: &mut Numbers) -> Option<String> {
        let (heap_type, visible) = self.descriptor_argument_type(place, name)?;
        let field = heap_field(heap_type, visible);
        let path = format!("{}::Descriptor", alias(self.g.apis[self.g.descriptor_api()?]));
        let mut one = || {
            let heap = self.field_object(&field, prelude, numbers);
            let index = self.passed.borrow_mut().as_mut().filter(|passed| passed.each.is_none()).map_or(1, |passed| {
                let index = passed.named.entry(path.clone()).or_default();
                *index += 1;
                *index
            });
            format!("{path} {{ heap: {heap}, index: {index} }}")
        };
        if ty.starts_with(SLICE_START) {
            return self.list_of(name, &mut || Some(one()));
        }
        Some(if ty.starts_with(OPTION_START) { format!("Some({})", one()) } else { one() })
    }

    /// Returns a random descriptor argument of the fuzzer, of type `ty` (one, an optional one, or a list of `count`).
    ///
    /// A heap of any type held and a random index; none for a type that is no descriptor.
    fn descriptor_random(&self, ty: &str, scope: &[usize], prelude: &mut String, numbers: &mut Numbers) -> Option<String> {
        let api = self.g.descriptor_api()?;
        let path = format!("{}::Descriptor", alias(self.g.apis[api]));
        if !ty.contains(&format!("{path}<")) {
            return None;
        }
        let types = self.descriptor_heap_types(api);
        let heap_kind = self.descriptor_kinds(api).map(|(_, heap)| heap)?;
        let var = numbers.draw(VALUE_VARIABLE);
        let mut pushes: String = types.iter().map(|&(t, visible)| format!(" if let Some(x) = o.{}.as_ref() {{ choices.push(x); }}", heap_field(t, visible))).collect();
        if scope.contains(&heap_kind) {
            pushes.push_str(&format!(" if let Some(x) = o.k{heap_kind}.as_ref() {{ choices.push(x); }}"));
        }
        let _ = writeln!(prelude, "        let {var} = {{ let mut choices = Vec::new();{pushes} if choices.is_empty() {{ return false; }} let at = r.below(choices.len()); choices.swap_remove(at) }};");
        let one = format!("{path} {{ heap: {var}, index: r.value::<u32>() }}");
        if ty.starts_with(SLICE_START) {
            let list = numbers.draw("s");
            let _ = writeln!(prelude, "        let {list}: Vec<_> = (0..count).map(|_| {one}).collect();");
            return Some(format!("{list}.as_slice()"));
        }
        if ty.starts_with(OPTION_START) {
            let optional = numbers.draw(VALUE_VARIABLE);
            let _ = writeln!(prelude, "        let {optional} = if r.coin() {{ Some({one}) }} else {{ None }};");
            return Some(optional);
        }
        let single = numbers.draw(VALUE_VARIABLE);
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
        if path.ends_with(UNKNOWN_OBJECT) || path.ends_with(REFERENCE_OF_EVERY_KIND) {
            let Some(api) = api_of(path) else { return Shape::Other };
            let kinds: Vec<usize> = scope.iter().copied().filter(|&k| self.g.kinds[k].api == api).collect();
            return if path.ends_with(UNKNOWN_OBJECT) { Shape::Unknown { path: path.to_string(), kinds } } else { Shape::Ref { path: path.to_string(), kinds } };
        }
        if path.ends_with(REFERENCE_SUFFIX) {
            let kinds: Vec<usize> = self.g.kinds_deriving(&self.enum_interface(path)).into_iter().filter(|k| scope.contains(k)).collect();
            return Shape::Ref { path: path.to_string(), kinds };
        }
        Shape::Other
    }

    /// Returns the object of kind `kind` a call names, an `Option` of it.
    ///
    /// The one the driver holds, or in a call the suite writes one no part of the call before it names.
    fn object_of(&self, kind: usize) -> String {
        let field = kind_field(kind);
        let mut passed = self.passed.borrow_mut();
        let Some(passed) = passed.as_mut() else { return format!("o.{field}.as_ref()") };
        if let Some(place) = self.place_at_limit(passed, &field) {
            return format!("o.{field}.at({place})");
        }
        let before = passed.named.entry(field.clone()).or_default();
        let at = *before;
        *before += 1;
        self.want(&field, *before);
        held_at(&field, at)
    }

    /// Returns the expressions naming the object held of each of `kinds`, if any, as a reference of several kinds (`path`).
    fn held_references(&self, path: &str, kinds: &[usize]) -> Vec<String> {
        kinds.iter().map(|&k| format!("o.k{k}.as_ref().map({path}::{})", self.g.kinds[k].name)).collect()
    }

    /// Returns the arms choosing an object of one of `kinds` for a reference of several kinds (`path`): the first held, in order.
    ///
    /// Of the first kind, the object the call names of it next (`object_of`).
    fn ref_arms(&self, path: &str, kinds: &[usize]) -> Vec<String> {
        let arm = |object: String, k: usize| format!("if let Some(x) = {object} {{ Some({path}::{}(x)) }}", self.g.kinds[k].name);
        let others = kinds.iter().skip(1).map(|&k| arm(format!("o.{}.as_ref()", kind_field(k)), k));
        kinds.first().map(|&k| arm(self.object_of(k), k)).into_iter().chain(others).collect()
    }

    /// Returns a fixed array's (`&[T; N]`) or a list's (`&[T]`) argument (`Some`); none where `t` is neither.
    ///
    /// C passes an array only through a pointer, so a fixed array only by reference. A list is as `list_of` writes it.
    fn slice_argument(&self, name: &str, t: &str, scope: &[usize], codecs: &Codecs) -> Option<Option<String>> {
        // Plain data is a known value (src/glue_hostile.rs `Shapes`): never its type's default where it has another, and
        // of an enumeration a value the glue passes, so that a glue dropping or mixing up an argument is seen.
        if let Some(array) = t.strip_prefix(REFERENCE).filter(|rest| rest.contains(LENGTH_SEPARATOR)) {
            // (Every fixed array the suite passes has a known value: none is the driver's not making it.)
            return Some(codecs.shapes.known_argument(array.trim(), &self.lists.borrow()).map(|value| format!("&{value}")));
        }
        let element = t.strip_prefix(SLICE_START).and_then(|rest| rest.strip_suffix(LIST_CLOSE))?.trim();
        let Some(object) = element.strip_prefix(OPTION_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) else {
            // (A list of structures over the API holds objects; none made is the driver's not making it.)
            let value = || if element.contains(API_ITSELF) { self.held_value(element, scope, codecs) } else { codecs.shapes.known_argument(element, &self.lists.borrow()) };
            return Some(self.list_of(name, &mut || value()));
        };
        // Objects the suite holds. An element of any other shape is not made: nor is the call.
        let object = match self.shape(object.trim(), scope) {
            Shape::Object { kind, by_ref: true } => Box::new(move || Some(self.object_of(kind))) as Box<dyn Fn() -> Option<String>>,
            // A reference of several kinds: the first object held of any of them, or none.
            Shape::Ref { path, kinds } => Box::new(move || first_held(&self.ref_arms(&path, &kinds))),
            _ => return Some(None),
        };
        // The null-element drive: every element none, which C passes as a null pointer ("unbind this slot"); then in a later
        // round the first alone, an object in each place after it.
        let mut before = 0;
        Some(self.list_of(name, &mut || {
            before += 1;
            let given = object()?;
            Some(if !self.suite_none.get() { given } else if before == 1 { NONE_TEXT.to_string() } else { format!("{KNOWN_SOURCE}.later({given})") })
        }))
    }

    /// Returns the expression of one argument and the lines that bind what it needs; none when the driver cannot make it.
    ///
    /// Each object it needs is bound by `bind_held`.
    #[allow(clippy::too_many_arguments, reason = "the argument's own parts")]
    fn argument(&self, place: &str, name: &str, ty: &str, scope: &[usize], codecs: &Codecs, prelude: &mut String, numbers: &mut Numbers) -> Option<String> {
        // The null drive: an optional list of bytes or values none (C's null: SetPrivateData's "NULL removes the data").
        if self.suite_none.get() && ty.trim().starts_with("Option<&[") && !ty.contains("[Option<") {
            return Some(NONE_TEXT.to_string());
        }
        // The limit drive (`suite`): an argument at a glue's limit. A count is `at_u32`; an array is `at` elements (`list_of`); a
        // structure's field pointing at elements is `at` of its type's known values.
        match self.limit_of(name) {
            Some(super::Limited::Count) => Some("at_u32".to_string()),
            Some(super::Limited::Value(value)) => Some(value),
            Some(super::Limited::Field(path)) => {
                let element = codecs.shapes.element_at(ty, &path)?;
                let value = self.plain_argument(place, name, ty, scope, codecs, prelude, numbers)?;
                let (before, after) = if value.starts_with("Some(") { ("Some(", ")") } else { ("", "") };
                let structure = value.strip_prefix(before)?.strip_suffix(after)?.strip_prefix(REFERENCE)?;
                let one = codecs.shapes.known_argument(&element, &self.lists.borrow())?;
                Some(format!("{before}&{{ let mut limited = {structure}; limited.{path} = (0..at).map(|_| {one}).collect(); limited }}{after}"))
            }
            Some(super::Limited::Array) | None => self.plain_argument(place, name, ty, scope, codecs, prelude, numbers),
        }
    }

    /// Returns the expression of one argument as the suite passes it with no limit, and the lines that bind what it needs.
    #[allow(clippy::too_many_arguments, reason = "the argument's own parts")]
    fn plain_argument(&self, place: &str, name: &str, ty: &str, scope: &[usize], codecs: &Codecs, prelude: &mut String, numbers: &mut Numbers) -> Option<String> {
        // A value src/api.rs `SUITE_ARGUMENTS` gives for this argument of this method: valid by the method's documented
        // rules, so that the call reaches the implementation through both glues and is compared.
        let of_it = |at: &str, argument: &str| at == place && argument == name;
        let made = crate::api::MAKER_ARGUMENTS.iter().filter(|(at, argument, _)| self.making.get() && of_it(at, argument)).map(|(_, _, value)| std::slice::from_ref(value));
        if let Some(values) = made.chain(crate::api::SUITE_ARGUMENTS.iter().filter(|(at, argument, _)| of_it(at, argument)).map(|(_, _, values)| *values)).next() {
            return Some(self.given_argument(name, values));
        }
        let t = ty.trim();
        if let Some(descriptor) = self.descriptor_argument(place, name, t, prelude, numbers) {
            return Some(descriptor);
        }
        // GPU addresses (the GPU address line): each of a buffer of its own, 16 bytes past the one before it, within the buffer's
        // first bytes (src/api.rs `SUITE_BUFFER_WIDTH`); every other field a known value.
        if let Some(address) = self.g.address_api().map(|api| format!("{}::GpuAddress", alias(self.g.apis[api]))).filter(|address| t.contains(&format!("{address}<"))) {
            let mut other = |path: &str, field: &str| codecs.shapes.field_type(path, field).and_then(|ty| codecs.shapes.known_argument(&ty, &self.lists.borrow()));
            let mut before = 0;
            let mut one = || {
                before += 1;
                format!("{address} {{ resource: {}, offset: {}_u64 }}", self.field_object(SUITE_BUFFERS[0], prelude, numbers), ADDRESS_STEP * before)
            };
            return self.address_value(t, &mut one, &mut other, &|element| self.list_of(name, element));
        }
        if t.contains(VOLATILE_BYTES) {
            let var = numbers.draw(LENT);
            let _ = writeln!(prelude, "        let mut {var} = bytes();\n        let mut {var}_writer = MemoryWriter::new();");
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
                    let var = numbers.draw(VALUE_VARIABLE);
                    let _ = writeln!(prelude, "        let {var} = {first};");
                    return Some(var);
                }
                _ => {}
            }
            if let Some(data) = inner.strip_prefix(REFERENCE)
                && let Some(value) = codecs.shapes.known_argument(data, &self.lists.borrow())
            {
                return Some(format!("Some(&{value})"));
            }
            // An array given or not.
            if let Some(value) = self.slice_argument(name, inner, scope, codecs).flatten() {
                return Some(format!("Some({value})"));
            }
            return Some(NONE_TEXT.to_string());
        }
        if let Some(value) = self.slice_argument(name, t, scope, codecs) {
            return value;
        }
        if t == "&str" {
            return Some(format!("&{KNOWN_SOURCE}.text().to_string_lossy()"));
        }
        if t == "&CStr" || t.ends_with("::CStr") && t.starts_with(REFERENCE) {
            return Some(format!("&{KNOWN_SOURCE}.text()"));
        }
        match self.shape(t, scope) {
            Shape::Object { kind, by_ref } => {
                let var = numbers.draw(VALUE_VARIABLE);
                let object = self.object_of(kind);
                bind_held(prelude, &var, &object);
                return Some(if by_ref { var } else { format!("{var}.clone()") });
            }
            Shape::Ref { path, kinds } => {
                let first = first_held(&self.ref_arms(&path, &kinds))?;
                let var = numbers.draw(VALUE_VARIABLE);
                bind_held(prelude, &var, &format!("({first})"));
                return Some(var);
            }
            Shape::Unknown { .. } | Shape::Unmakeable => return None,
            Shape::Other => {}
        }
        let bare = t.trim_start_matches(REFERENCE).trim();
        let reference = &t[..t.len() - t.trim_start_matches(REFERENCE).len()];
        // A structure over the API holds objects: those the suite holds.
        if bare.contains(API_ITSELF)
            && let Some(value) = self.held_value(bare, scope, codecs)
        {
            return Some(format!("{reference}{value}"));
        }
        // (A foreign object has no known value: `Shapes` holds no structure of its private fields.)
        if let Some(value) = codecs.shapes.known_argument(bare, &self.lists.borrow()) {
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

    /// Returns the argument `name` as src/api.rs gives it (`values`, one for each round): at a glue's limit its elements come again and again.
    ///
    /// Each object it names of the suite's (`o.k36.as_ref()`) is one the call's other arguments then do not name.
    fn given_argument(&self, name: &str, values: &[&str]) -> String {
        let value = &in_turn(values);
        if let Some(passed) = self.passed.borrow_mut().as_mut() {
            for named in value.split("o.k").skip(1) {
                let kind: String = named.chars().take_while(char::is_ascii_digit).collect();
                *passed.named.entry(format!("k{kind}")).or_default() += 1;
            }
        }
        if self.limit_of(name) == Some(super::Limited::Array)
            && let Some(elements) = value.strip_prefix(REFERENCE)
        {
            return format!("&{elements}.into_iter().cycle().take(at).collect::<Vec<_>>()[..]");
        }
        value.to_string()
    }

    /// Returns a known value of the structure or selected-union enum `ty` that holds objects (src/api.rs `Selected`), made of the objects the suite holds.
    ///
    /// Each object field the next object of its kind (none where the suite holds none), each enum its first variant,
    /// every other field a known value; none for any other type.
    fn held_value(&self, ty: &str, scope: &[usize], codecs: &Codecs) -> Option<String> {
        let ty = ty.trim();
        let path = ty.split_once(GENERIC_OPEN).map_or(ty, |(path, _)| path).trim();
        if let Some(variants) = codecs.shapes.variants_of(ty) {
            let (variant, member) = variants.first()?;
            return Some(format!("{path}::{variant}({})", self.held_value(member, scope, codecs)?));
        }
        let mut parts = Vec::new();
        for (field, field_type) in &codecs.shapes.fields_of(ty)? {
            let value = if let Some(kind) = self.field_kind(field_type, scope) {
                self.object_of(kind)
            } else if codecs.shapes.variants_of(field_type).is_some() {
                self.held_value(field_type, scope, codecs)?
            } else {
                codecs.shapes.known_argument(field_type, &self.lists.borrow())?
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
    fn argument_random(&self, t: &str, scope: &[usize], codecs: &Codecs, prelude: &mut String, numbers: &mut Numbers) -> Option<String> {
        if let Some(descriptor) = self.descriptor_random(t, scope, prelude, numbers) {
            return Some(descriptor);
        }
        // GPU addresses (the GPU address line): of one of the buffers held, at random offsets up to past
        // its end, every other field random.
        if let Some(api) = self.g.address_api()
            && t.contains(&format!("{}::GpuAddress<", alias(self.g.apis[api])))
        {
            let var = numbers.draw(VALUE_VARIABLE);
            let _ = writeln!(prelude, "        let {var} = {};", chosen_held(&DRIVER_BUFFERS.map(|buffer| format!("o.{buffer}.as_ref()")))?);
            let beyond = crate::api::DRIVER_BUFFER_WIDTH + 64;
            let optional = t.strip_prefix(OPTION_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE));
            let element = t.strip_prefix(SLICE_START).and_then(|rest| rest.strip_suffix(LIST_CLOSE));
            let one = optional.or(element).unwrap_or(t);
            let mut fields_prelude = String::new();
            let mut other = |path: &str, field: &str| codecs.shapes.field_type(path, field).and_then(|ty| self.argument_random(&ty, scope, codecs, &mut fields_prelude, numbers));
            let address = format!("{}::GpuAddress {{ resource: {var}, offset: u64::try_from(r.below({beyond})).unwrap_or_default() }}", alias(self.g.apis[api]));
            let value = self.address_value(one, &mut || address.clone(), &mut other, &|_| None);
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
            let var = numbers.draw("b");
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
            let expr = self.argument_random(inner, scope, codecs, prelude, numbers)?;
            let var = numbers.draw(VALUE_VARIABLE);
            let _ = writeln!(prelude, "        let {var} = if r.coin() {{ Some({expr}) }} else {{ None }};");
            return Some(var);
        }
        // A fixed array: C passes one only through a pointer, so it is only ever by reference here.
        if let Some(element) = t.strip_prefix(REFERENCE).and_then(rust_types::array_element) {
            return self.argument_random(element, scope, codecs, prelude, numbers).map(|value| format!("&core::array::from_fn(|_| {value})"));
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
                let expr = self.argument_random(element, scope, codecs, &mut element_prelude, numbers)?;
                if !element_prelude.is_empty() || expr.starts_with(REFERENCE) {
                    return None;
                }
                expr
            };
            let var = numbers.draw("s");
            let _ = writeln!(prelude, "        let {var}: Vec<_> = (0..count).map(|_| {value}).collect();");
            return Some(format!("{var}.as_slice()"));
        }
        if t.ends_with("::CStr") {
            return Some("if r.coin() { c\"POSITION\" } else { c\"\" }".to_string());
        }
        match self.shape(t, scope) {
            Shape::Object { kind, by_ref } => {
                let var = numbers.draw(VALUE_VARIABLE);
                let _ = writeln!(prelude, "        let Some({var}) = o.k{kind}.as_ref() else {{ return false; }};");
                return Some(if by_ref { var } else { format!("{var}.clone()") });
            }
            Shape::Ref { path, kinds } => {
                let chosen = chosen_held(&self.held_references(&path, &kinds))?;
                let var = numbers.draw(VALUE_VARIABLE);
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
                let member = self.argument_random(member, scope, codecs, prelude, numbers)?;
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
            return self.structure_random(bare, &fields, scope, codecs, numbers).map(|made| format!("{reference}{made}"));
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
    fn structure_random(&self, bare: &str, fields: &[(String, String)], scope: &[usize], codecs: &Codecs, numbers: &mut Numbers) -> Option<String> {
        // One value made in place: none where it needs a line bound before the call.
        let mut in_place = |ty: &str| {
            let mut prelude = String::new();
            self.argument_random(ty, scope, codecs, &mut prelude, numbers).filter(|_| prelude.is_empty())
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
        *self.lists.borrow_mut() = Lists::default();
        let mut numbers = Numbers::default();
        let mut args = Vec::new();
        for (name, ty) in inputs {
            // The argument the interface id names is that id.
            match riid {
                Some((riid_name, iid)) if riid_name == name => args.push(format!("&{iid}")),
                _ => args.push(self.argument(place, name, ty, scope, codecs, &mut prelude, &mut numbers)?),
            }
        }
        // By the trait's path, the receiver's type inferred: the linter's conformance_untested_method reads a call of
        // `Trait::method(value)`, not one through a qualified self type (`<T as Trait>::method`).
        let call = format!("{trait_path}::{rust_name}({receiver}{})", args.iter().map(|a| format!(", {a}")).collect::<String>());
        Some((with_known(prelude, &call, KNOWN_SOURCE_NEW), call))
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
        let mut numbers = Numbers::default();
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
            let random = self.argument_random(ty, scope, codecs, &mut prelude, &mut numbers)?;
            args.push(if valid.is_empty() { random } else { suited_argument(&valid, &random, &mut prelude, &mut numbers) });
        }
        let call = format!("<{receiver_type} as {trait_path}>::{rust_name}({receiver}{})", args.iter().map(|a| format!(", {a}")).collect::<String>());
        Some((with_known(prelude, &call, KNOWN_SOURCE_NEW), call))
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
        let kinds = answer_parts(result).1.iter().find_map(|part| if let Shape::Unknown { kinds, .. } = self.shape(part, scope) { Some(kinds) } else { None })?;
        let api = self.g.kinds[*kinds.first()?].api;
        let of_device = super::same_present(receiver, self.descriptor_kinds(api).map(|(device, _)| device));
        let judged = self.descriptor_device_kinds(api);
        let kind = *kinds.iter().find(|kind| of_device || !judged.contains(kind)).or(kinds.first())?;
        let iid = self.iid(&self.g.kinds[kind].newest);
        Some((riid, iid))
    }

    /// Returns the makers of one method: what it hands out (an object, objects of a tuple, or an interface by id, one maker per kind it can name).
    ///
    /// `call` is the method's call, whatever interface it asks for by id, and `driven` its driven call (`driven_call`), none where an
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
        self.making.set(true);
        let driven = self.driven_call(call, codecs);
        self.making.set(false);
        if let Some((prelude, made)) = &driven {
            driving.calls.push((label.clone(), prelude.clone(), made.clone()));
        }
        // Of random arguments, and where src/api.rs gives the suite's for some, those as the suite passes them.
        let random = self.fuzzed_call(call, receiver_type, false, codecs);
        let suited = self.fuzzed_call(call, receiver_type, true, codecs).filter(|suited| random.as_ref() != Some(suited));
        for (label, fuzzed) in [(label.clone(), random), (format!("{label}, those the suite passes as it passes them"), suited)] {
            driving.fuzzed.extend(fuzzed.map(|(prelude, made)| (call.place.to_string(), label, prelude, made)));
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
        let _ = writeln!(text, "/// Makes an object of every kind it can, by every method that hands one out, in rounds until none is new; returns how many\n/// kinds hold one.\n///\n/// Most are handed out by an interface id, so that the serving glue recorded no description of them.\npub fn make_all(o: &mut Objects) -> usize {{\n    make_in(o, &[true])\n}}\n\n/// `make_all`, by an interface id only what no other method makes: each object a creation makes is of the description it was\n/// given.\npub fn make_created(o: &mut Objects) -> usize {{\n    make_in(o, &[false, true])\n}}\n\n/// Makes the objects in rounds until none is new, once for each of `by_ids`: whether an interface id may be asked for.\nfn make_in(o: &mut Objects, by_ids: &[bool]) -> usize {{\n{}{}    o.kinds_held()\n}}\n", made_in_rounds(&makers, "&by_id in by_ids", false), self.descriptor_heap_makers(api).iter().chain(&self.address_buffer_makers(api, &DRIVER_BUFFERS, crate::api::DRIVER_BUFFER_WIDTH)).map(FieldMaker::once).collect::<String>());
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

/// Returns the expression of the object at `at` of those the field `field` of the suite's `Objects` holds.
fn held_at(field: &str, at: usize) -> String {
    match at {
        0 => format!("o.{field}.as_ref()"),
        1 => format!("o.{field}.second()"),
        at => format!("o.{field}.at({at})"),
    }
}

/// The end of the path of an object of whichever kind an interface id names, as a method hands one out.
const UNKNOWN_OBJECT: &str = "::UnknownObject";
/// The answer a call's lines hold, and what a variable that holds a value is named.
const ANSWER: &str = "&answer";
const VALUE_VARIABLE: &str = "v";

/// The maker of an object a field of its own holds: a heap or a buffer the calls' descriptors and addresses are of.
struct FieldMaker {
    field: String,
    what: &'static str,
    /// The field that holds the device it is made on.
    device: String,
    call: String,
    pattern: String,
}

impl FieldMaker {
    /// Returns the lines of the driver's `make_all` that make the object where none is held.
    fn once(&self) -> String {
        let FieldMaker { field, what, device, call, pattern } = self;
        format!("    // {what}\n    if o.{field}.is_none()\n        && let Some(device) = o.{device}.as_ref()\n    {{\n        let answer = made(|| {call}.ok());\n        o.{field} = match answer {{ Some({pattern}) => Some(made), _ => None }};\n    }}\n")
    }

    /// Returns the lines of the suite's `make_more` that make such objects until as many as wanted are held, or none is made.
    fn more(&self) -> String {
        let FieldMaker { field, what, device, call, pattern } = self;
        format!("    // {what}\n    while o.{field}.len() < wanted.{field} {{\n        let Some(device) = o.{device}.as_ref() else {{ break }};\n        let Some({pattern}) = made(|| {call}.ok()) else {{ break }};\n        o.{field}.hold(made);\n    }}\n")
    }
}

/// The fields of the driver's and the suite's `Objects` holding the buffers whose GPU addresses their calls pass (the GPU address line).
///
/// The driver's two, so that a fuzz passes an address of another buffer than the last; the suite's one holds many.
const DRIVER_BUFFERS: [&str; 2] = ["b0", "b1"];
const SUITE_BUFFERS: [&str; 1] = ["b0"];
/// How far an address the suite passes is past the one before it in a call, and the first past its buffer's start.
const ADDRESS_STEP: usize = 16;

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

impl Maker {
    /// Returns the expression of what the maker makes of the objects `o` holds: its answer, none where it fails.
    fn made(&self) -> String {
        let answer = if self.fallible { "answer.ok()" } else { "Some(answer)" };
        format!("made(|| {{\n{}        let answer = {};\n        {answer}\n                }})", self.prelude, self.call)
    }

    /// Returns the maker's method, and whether it hands its object out by an interface id (`.. for Kind`).
    fn method(&self) -> (&str, bool) {
        self.place.split_once(" for ").map_or((self.place.as_str(), false), |(method, _)| (method, true))
    }
}

/// Returns the lines of the suite's `make_more` that make objects of kind `kind` (`named`: its text's constant) by its creations `makers`.
///
/// They are made until as many as wanted are held, or no creation makes any.
fn more_of_a_kind(kind: usize, named: &str, makers: &[&Maker]) -> String {
    let field = kind_field(kind);
    let mut text = format!("    while o.{field}.len() < wanted.{field} {{\n        let held = o.{field}.len();\n");
    for maker in makers {
        let var = maker.stores.first().map_or("p0", |(_, var)| var.as_str());
        let _ = writeln!(text, "        // {}, again\n        if o.{field}.len() == held {{\n            let answer = {{\n                let o = &*o;\n                {}\n            }};\n            if let Some({}) = answer {{\n                o.{field}.hold({var});\n                if held == 1 {{\n                    o.seconds.push(({named}, \"{}\"));\n                }}\n            }}\n        }}", maker.place, maker.made(), maker.pattern, maker.place);
    }
    let _ = writeln!(text, "        if o.{field}.len() == held {{\n            break;\n        }}\n    }}");
    text
}

/// Returns the lines of a `make_all` that call each of `makers` whose object is not held, in rounds until none is new.
///
/// The rounds are made once for each `by_id` of `stages`: those asked by an interface id (`.. for Kind`) only where it is true.
/// `many`: each object is held by a field of many (the suite's `Held`).
fn made_in_rounds(makers: &[Maker], stages: &str, many: bool) -> String {
    let mut text = format!("    for {stages} {{\n    for _ in 0..6 {{\n        let before = o.kinds_held();\n");
    for maker in makers {
        let missing: Vec<String> = maker.stores.iter().map(|(k, _)| format!("o.k{k}.is_none()")).collect();
        let missing = missing.join(" || ");
        let wanted = if maker.method().1 { format!("by_id && ({missing})") } else { missing };
        let holds = |kind: usize, var: &str| if many { format!("o.k{kind}.hold({var})") } else { format!("o.k{kind} = Some({var})") };
        let kept: String = maker.stores.iter().map(|(kind, var)| format!("                if o.k{kind}.is_none() {{\n                    {};\n                }}\n", holds(*kind, var))).collect();
        let _ = writeln!(text, "        // {}\n        if {wanted} {{\n            let answer = {{\n                let o = &*o;\n                {}\n            }};\n            if let Some({}) = answer {{\n{kept}            }}\n        }}", maker.place, maker.made(), maker.pattern);
    }
    text.push_str("        if o.kinds_held() == before {\n            break;\n        }\n    }\n    }\n");
    text
}

/// Returns the expression of an argument that is one of `values` in each round of its call (templates/suite_known.rs `KnownValues::in_turn`).
///
/// A reference is to the value of the round, and a list's elements are the round's own.
fn in_turn(values: &[&str]) -> String {
    let [first, _, ..] = values else { return values.concat() };
    let (before, after) = if first.starts_with("Some(&") { ("Some(&", ")") } else if first.starts_with(REFERENCE) { ("&", "") } else { ("", "") };
    let list = first[before.len()..].starts_with(LIST_OPEN);
    let each: Vec<String> = values.iter().map(|value| format!("{}{}", if list { "vec!" } else { "" }, value.strip_prefix(before).and_then(|value| value.strip_suffix(after)).unwrap_or(value))).collect();
    format!("{before}{KNOWN_SOURCE}.in_turn([{}]){}{after}", each.join(NAME_LIST_SEPARATOR), if list { "[..]" } else { "" })
}

/// Returns the values src/api.rs lists as valid for the argument `name` of `place`: the suite's, and the fuzz's own.
fn valid_arguments(place: &str, name: &str) -> Vec<&'static str> {
    let suite = crate::api::SUITE_ARGUMENTS.iter().filter(|(at, argument, _)| *at == place && *argument == name).flat_map(|(_, _, values)| values.iter().copied());
    suite.chain(crate::api::MAKER_ARGUMENTS.iter().chain(crate::api::FUZZED_ARGUMENTS).filter(|(at, argument, _)| *at == place && *argument == name).map(|(_, _, value)| *value)).collect()
}

/// The numbers of the variables a call's lines bind, each drawn once.
#[derive(Default)]
struct Numbers(Vec<String>);

impl Numbers {
    /// Returns a variable no line of the call binds yet, its name `kind` and a number.
    fn draw(&mut self, kind: &str) -> String {
        self.0.push(kind.to_string());
        format!("{kind}{}", self.0.len())
    }
}

/// Binds in `prelude` an argument that is one of `valid`, each as likely, half the time, and else `random`; returns its variable.
fn suited_argument(valid: &[&str], random: &str, prelude: &mut String, numbers: &mut Numbers) -> String {
    let var = numbers.draw(VALUE_VARIABLE);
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

/// The start of the name of the caller's bytes a call lends, before the call's number of it.
const LENT: &str = "lent";

/// Returns the names of the caller's bytes a call's lines `prelude` bind, in the order of its arguments.
fn lent_by(prelude: &str) -> Vec<&str> {
    prelude.lines().filter_map(|line| line.trim_start().strip_prefix("let mut ")?.split_once(" = bytes(").map(|(var, _)| var)).collect()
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

/// The variable a call's (or a recorded method's) source of known values is bound to (`with_known`).
pub(super) const KNOWN_SOURCE: &str = "drawn";
/// A new source of known values (templates/suite_known.rs `KnownValues`), and what asks one whether its values are known.
pub(super) const KNOWN_SOURCE_NEW: &str = "KnownValues::new()";
pub(super) const IS_KNOWN: &str = ".is_known()";
/// The line that names the source in a file that draws from one, by the crate of the suites' checks.
const KNOWN_IMPORT: &str = "use wcontainers_component_object_model_conformance::known::KnownValues;\n";

/// Returns the line that names the source of known values where `text` draws from one.
pub(super) fn known_import(text: &str) -> &'static str {
    if text.contains("KnownValues::") { KNOWN_IMPORT } else { "" }
}

/// Returns `lines` with the line that binds a source of known values first, where they or the call `then` use one.
///
/// The lines are those before a call, or a recorded method's body after its first line; `source` makes the source.
pub(super) fn with_known(lines: String, then: &str, source: &str) -> String {
    let uses = |what: &str| [lines.as_str(), then].iter().map(|text| text.matches(&format!("{KNOWN_SOURCE}{what}")).count()).sum::<usize>();
    let (asked, used) = (uses(IS_KNOWN), uses("."));
    match used {
        0 => lines,
        _ if used == asked => format!("        let {KNOWN_SOURCE} = {source};\n{lines}"),
        _ => format!("        let mut {KNOWN_SOURCE} = {source};\n{lines}"),
    }
}

/// The most values of an enumeration a suite passes: the first declared.
const MOST_CHOICES: usize = 8;

/// The fewest elements a list the suite passes or the recorder answers holds, so that one passed for another is seen.
pub(super) const FEWEST_ELEMENTS: usize = 2;

/// What a list's own count is, as the known values of one call or answer are written: how many lists were before it.
///
/// Each list holds one element more than the one before it, so that the count of one passed for another's is seen.
#[derive(Default)]
pub(super) struct Lists(Cell<usize>);

impl Lists {
    /// Returns how many elements the next list holds.
    pub(super) fn next(&self) -> usize {
        self.0.replace(self.0.get() + 1) + FEWEST_ELEMENTS
    }
}

/// What was drawn before a value of a recorder's answer, as `known_text` works out what the next draws show.
#[derive(Default)]
pub(super) struct Drawn {
    numbers: usize,
    truths: usize,
    lists: Lists,
}

impl Drawn {
    /// Returns the next number of the integer type `ty` in the first round (templates/suite_known.rs `KnownValues::draw`).
    ///
    /// It counts from 2, and where a type of one byte has no more, from 2 again with every turn one further.
    fn number(&mut self, ty: &str) -> usize {
        let span = if rust_types::number_layout(ty).is_some_and(|(size, _)| size == 1) { usize::from(i8::MAX.unsigned_abs()) - 1 } else { usize::MAX };
        let at = self.numbers;
        self.numbers += 1;
        FEWEST_ELEMENTS + (at + at / span) % span
    }

    /// Returns the next Boolean in the first round: every other one is true, the first among them.
    fn truth(&mut self) -> bool {
        self.truths += 1;
        !self.truths.is_multiple_of(2)
    }
}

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

    /// Returns the type of the elements of the list at the field path `path` (`vs.shader_bytecode`) of the structure `ty`, given or not.
    fn element_at(&self, ty: &str, path: &str) -> Option<String> {
        let ty = ty.trim().trim_start_matches(OPTION_START).trim_start_matches(REFERENCE);
        let of = ty.split_once(GENERIC_OPEN).map_or(ty, |(bare, _)| bare).trim().to_string();
        let list = path.split('.').try_fold(of, |of, field| self.field_type(&of, field))?;
        list.strip_prefix(LIST_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)).map(str::to_string)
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

    /// Returns a Rust expression of a known value of type `ty`, drawn from the call's source (templates/suite_known.rs).
    ///
    /// It is made only of the source's draws and the interface crates' constants, so that a glue that drops, zeroes or mixes up
    /// a value is seen. `valid`: an enumeration takes a value the glue passes, as the suite's arguments must (one declared that no
    /// special line refuses, zero only where fewer than two others are); otherwise any. A C union is read from drawn bytes, the
    /// same in every member. None for a type of no known value (an object, a structure of several forms).
    fn known(&self, ty: &str, lists: &Lists, valid: bool) -> Option<String> {
        let ty = ty.trim();
        if rust_types::INTEGERS.contains(&ty) {
            return Some(format!("{KNOWN_SOURCE}.draw::<{ty}>()"));
        }
        if rust_types::FLOATS.contains(&ty) {
            return Some(format!("{KNOWN_SOURCE}.draw_half::<{ty}>()"));
        }
        if ty == rust_types::BOOL {
            return Some(format!("{KNOWN_SOURCE}.truth()"));
        }
        if ty.ends_with("CString") {
            return Some(format!("{KNOWN_SOURCE}.text()"));
        }
        if let Some(element) = ty.strip_prefix(LIST_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
            let count = lists.next();
            let elements: Option<Vec<String>> = (0..count).map(|_| self.known(element, lists, valid)).collect();
            return elements.map(|elements| format!("vec![{}]", elements.join(NAME_LIST_SEPARATOR)));
        }
        if ty == "Option<std::ffi::CString>" {
            return Some(format!("Some({KNOWN_SOURCE}.text())"));
        }
        if ty.starts_with(OPTION_START) {
            return Some(NONE_TEXT.to_string());
        }
        if let Some((element, _)) = ty.strip_prefix(LIST_OPEN).and_then(|rest| rest.strip_suffix(LIST_CLOSE)).and_then(|inner| inner.rsplit_once(LENGTH_SEPARATOR)) {
            return self.known(element, lists, valid).map(|value| format!("core::array::from_fn(|_| {value})"));
        }
        if let Some(choices) = self.values.get(ty) {
            return Some(if valid { chosen(ty, choices) } else { format!("{ty}({KNOWN_SOURCE}.draw())") });
        }
        if self.newtypes.contains(ty) {
            // A module handle names code the system would load: an argument passes none.
            if valid && ty.ends_with("::Hmodule") {
                return Some(format!("{ty}(0)"));
            }
            return Some(format!("{ty}({KNOWN_SOURCE}.draw())"));
        }
        // A structure generic over the API (it holds an object) by its bare path: each object none.
        let ty = match ty.split_once(GENERIC_OPEN) {
            Some((bare, "'_, Self::Api>" | "'_, Self>" | "'a, A>")) => bare,
            _ => ty,
        };
        let (fields, union) = self.structs.get(ty)?;
        if *union {
            return self.union_known(ty);
        }
        let parts: Option<Vec<String>> = fields.iter().map(|(name, field)| self.known(field, lists, valid).map(|value| format!("{name}: {value}"))).collect();
        parts.map(|parts| format!("{ty} {{ {} }}", parts.join(NAME_LIST_SEPARATOR)))
    }

    /// Returns `known`'s value of an argument the suite passes (`valid`).
    pub(super) fn known_argument(&self, ty: &str, lists: &Lists) -> Option<String> {
        self.known(ty, lists, true)
    }

    /// Returns `known`'s value of a recorder's answer (any value).
    pub(super) fn known_answer(&self, ty: &str, lists: &Lists) -> Option<String> {
        self.known(ty, lists, false)
    }

    /// Returns a known value of the C union `ty`, the same in every member: each read from the same drawn bytes as C lays it out.
    ///
    /// The bytes the member that reads the most of them does not read (its padding) are zero.
    ///
    /// None where a member's layout is not known here (a `bool`, whose C type the Rust form does not say).
    fn union_known(&self, ty: &str) -> Option<String> {
        let (fields, _) = self.structs.get(ty)?;
        let (size, _) = self.layout(ty)?;
        let mut most = vec![false; size];
        // (The first of those that read the most.)
        for (_, field) in fields {
            let mut read = vec![false; size];
            self.read_value(field, 0, &mut 0, &mut read)?;
            let count = |read: &[bool]| read.iter().filter(|read| **read).count();
            if count(&read) > count(&most) {
                most = read;
            }
        }
        let read = if most.iter().all(|read| *read) { format!("[true; {size}]") } else { format!("{most:?}") };
        let value = self.read_value(ty, 0, &mut 0, &mut vec![false; size])?;
        Some(format!("{{ let mut laid = {KNOWN_SOURCE}.laid({read}); {value} }}"))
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

    /// Returns a Rust expression of the value of type `ty` that C reads at `at`, of the numbers `laid` gives one after another.
    ///
    /// Each byte read is marked in `read`, and `next` is where `laid` stands (templates/suite_known.rs `Laid`). None where the layout is not
    /// known here, or where C lays a number elsewhere than at the next place aligned for it.
    fn read_value(&self, ty: &str, at: usize, next: &mut usize, read: &mut [bool]) -> Option<String> {
        let ty = ty.trim();
        if rust_types::INTEGERS.contains(&ty) || rust_types::FLOATS.contains(&ty) {
            let (size, align) = self.layout(ty)?;
            read.get_mut(at..at + size)?.fill(true);
            let given = next.next_multiple_of(align);
            *next = given + size;
            return (given == at).then(|| "laid.number()".to_string());
        }
        if let Some((element, length)) = self.array_of(ty) {
            let (size, _) = self.layout(element)?;
            let items: Option<Vec<String>> = (0..length).map(|index| self.read_value(element, at + index * size, next, read)).collect();
            // (Each element is read alike, one after another.)
            return items?.first().map(|item| format!("core::array::from_fn(|_| {item})"));
        }
        if let Some(inner) = self.inner.get(ty) {
            return self.read_value(inner, at, next, read).map(|value| format!("{ty}({value})"));
        }
        let (fields, union) = self.structs.get(ty)?;
        let (size, _) = self.layout(ty)?;
        let mut offset = 0_usize;
        let mut parts = Vec::new();
        // Each member of a union is read from the union's own start: the first as long as the union last, so that what follows is read after it.
        let longest = fields.iter().position(|(_, field)| *union && self.layout(field).is_some_and(|(of, _)| of == size));
        for (name, field) in fields.iter().enumerate().filter(|(at, _)| Some(*at) != longest).map(|(_, field)| field) {
            let (field_size, field_align) = self.layout(field)?;
            if *union {
                parts.push(format!("{name}: {{ let mut laid = laid.clone(); {} }}", self.read_value(field, at, &mut next.clone(), read)?));
            } else {
                let field_at = offset.next_multiple_of(field_align);
                parts.push(format!("{name}: {}", self.read_value(field, at + field_at, next, read)?));
                offset = field_at + field_size;
            }
        }
        if let Some((name, field)) = longest.and_then(|longest| fields.get(longest)) {
            parts.push(format!("{name}: {}", self.read_value(field, at, next, read)?));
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
    /// Any enumeration value, as the recorder answers in the first round; `drawn`: what its source drew before it, moved past
    /// what it draws. None where it is not known here (a C union).
    pub(super) fn known_text(&self, ty: &str, drawn: &mut Drawn) -> Option<String> {
        let ty = ty.trim();
        if rust_types::INTEGERS.contains(&ty) {
            return Some(drawn.number(ty).to_string());
        }
        if rust_types::FLOATS.contains(&ty) {
            return Some(format!("{}.5", drawn.number(ty)));
        }
        if ty == rust_types::BOOL {
            return Some(drawn.truth().to_string());
        }
        if ty.ends_with("CString") {
            return Some(format!("{:?}", known_c_text(drawn)));
        }
        if let Some(element) = ty.strip_prefix(LIST_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
            let count = drawn.lists.next();
            let items: Option<Vec<String>> = (0..count).map(|_| self.known_text(element, drawn)).collect();
            return items.map(|items| format!("[{}]", items.join(NAME_LIST_SEPARATOR)));
        }
        if ty == "Option<std::ffi::CString>" {
            return Some(format!("Some({:?})", known_c_text(drawn)));
        }
        if ty.starts_with(OPTION_START) {
            return Some(rust_types::NONE_TEXT.to_string());
        }
        if let Some((element, length)) = self.array_of(ty) {
            let items: Option<Vec<String>> = (0..length).map(|_| self.known_text(element, drawn)).collect();
            return items.map(|items| format!("[{}]", items.join(NAME_LIST_SEPARATOR)));
        }
        if self.values.contains_key(ty) || self.newtypes.contains(ty) {
            let inner = self.inner.get(ty).map_or(rust_types::I32, String::as_str);
            return Some(format!("{}({})", debug_name(ty), drawn.number(inner)));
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

/// Returns the next text of a recorder's answer (templates/suite_known.rs `KnownValues::text`).
fn known_c_text(drawn: &mut Drawn) -> String {
    format!("known{}", drawn.number(rust_types::USIZE))
}

/// Returns the expression of the next value of the enumeration `ty` the suite passes, of those it declares (`choices`: each constant and its value).
///
/// It is one of the first `MOST_CHOICES` that are not zero; zero too where only one other is there.
fn chosen(ty: &str, choices: &[(String, i64)]) -> String {
    let (others, zeros): (Vec<_>, Vec<_>) = choices.iter().partition(|(_, value)| *value != 0);
    let mut seen = BTreeSet::new();
    let of: Vec<&str> = if others.len() < 2 { others.into_iter().chain(zeros).collect() } else { others }.into_iter().filter(|(_, value)| seen.insert(*value)).map(|(name, _)| name.as_str()).take(MOST_CHOICES).collect();
    match of.as_slice() {
        [] => format!("{ty}(0)"),
        [one] => (*one).to_string(),
        [first, second] => format!("{KNOWN_SOURCE}.either([{first}, {second}])"),
        _ => format!("{KNOWN_SOURCE}.one_of(&[{}])", of.join(NAME_LIST_SEPARATOR)),
    }
}

/// What an answer's line shows of an object (`AN_OBJECT` of the suite): its identity is no value to compare.
pub(super) const AN_OBJECT_TEXT: &str = "an object";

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

/// The test that every method and interface is driven and judged, of every hostile crate with a driver.
const DRIVEN_TEST: &str = include_str!("../harness/hostile/driven.rs");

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
    let answered: Vec<String> = g.apis.iter().flat_map(|other| other.pins).filter_map(|pin| if let crate::api::Hold::Answers { value, .. } = pin.hold { Some(format!("    (\"{}\", \"{value}\"),", pin.method)) } else { None }).collect();
    let answered = format!("/// The methods a row answers for the system, and the argument it answers with (src/api.rs).\npub const ANSWERED: &[(&str, &str)] = &[\n{}\n];\n", answered.join(LINE_BREAK));
    let mut text = format!("{recorder}\n{answered}\n{driver}");
    let known = known_import(&text);
    // The recorder's names become the hostile implementation's.
    text = text.replace("Recorder", "HostileLibrary").replace("Recorded", "Hostile").replace("_recorder", "_hostile").replace("recorder", "hostile implementation");
    text = text.replacen("//! A recording implementation of", "//! The hostile implementation (src/glue_hostile.rs) of", 1);
    let mut modules = String::new();
    for (module, _) in codecs.modules.iter().filter(|(_, folder)| folder == spec.folder) {
        let _ = writeln!(modules, "#[path = \"../direct/data.rs\"]\nmod {module};");
    }
    // After the inner attributes: the module of its API's data, and the imports of every crate named.
    let mut imports: Vec<String> = Vec::new();
    for other in g.apis.iter() {
        let named = |needle: &str| text.lines().any(|line| !line.starts_with(super::write::IMPORT_START) && !line.starts_with("//") && line.contains(needle));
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
    let _ = write!(out, "\n{modules}\n{}\n{known}\n{}\n", imports.join(LINE_BREAK), lines[at..].join(LINE_BREAK));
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
    let checks = format!("{SUITE_CHECKS_PACKAGE} = {{ path = \"../../../{SUITE_CHECKS_FOLDER}\" }}");
    // (Where it draws no known value, its tests alone need the checks.)
    let (library, tests) = if known.is_empty() { ("", checks.as_str()) } else { (checks.as_str(), "") };
    let _ = writeln!(manifest, "{MEMORY_WRITE_LOGS_DEPENDENCY}\n{ATOMIC_INVARIANT_DEPENDENCY}\n{library}\n\n[dev-dependencies]\n{tests}\n{EXCLUSIVE_SLICE_DEPENDENCY}");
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
    let of_the_crate = |test: &str| test.replace("HOSTILE_CRATE", &format!("{}_hostile", names::crate_name(&package(spec)))).replace("API_ALIAS", &alias(spec));
    let driven = (!writer.exported(api).is_empty()).then(|| of_the_crate(DRIVEN_TEST));
    for (file, text) in [("listed.rs", Some(of_the_crate(LISTED_TEST))), ("driven.rs", driven), ("choices.rs", of_this(&CHOICE_TESTS)), ("noted.rs", of_this(&NOTED_TESTS))] {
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
const LIMIT_ASSERTIONS: &str = r#"    ran(checks::EVERY_LIMIT);
    println!("LIMITS @FOLDER@: {} counts a glue limits driven through both glues ({} lines); differing at the limit {}, never reaching the implementation at it {}, wrong one past it {}", LIMITS.len(), report.lengths.0, report.differing.len(), report.unreached.len(), report.wrong_past.len());
    for line in report.differing.iter().chain(&report.wrong_past) {
        println!("LIMIT DIFFERS {line}");
    }
    for label in &report.unreached {
        println!("LIMIT UNREACHED {label}");
    }
    assert_limits_hold(&report);
    // (An API whose suite drives no limit has no comparison to check.)
    if !LIMITS.is_empty() {
        a_changed_argument_at_the_limit_is_reported([&wanted, &got, &past]);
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

/// Returns the lines of the limit drive on the objects `o`, of `api` through both glues, at each limit or one past it (`past`), less
/// the calls the calling glue makes of its own (`extra`).
fn limits_through<A: @TOP@>(o: &Objects<A>, past: bool, (logged, since): (fn() -> usize, fn(usize) -> Vec<String>), lists: fn(Option<u32>), extra: &[(&str, &str)]) -> Vec<String> {
    limits_received(o, past, (logged, since), lists).iter().map(|line| without_extra(line, limit_line_place(line), extra)).collect()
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
/// `wanted`, `got` and `past` are the lines the glues held: made directly, through both glues at each limit and one past it.
/// Every line changed at the limit (a digit, then a character added) makes every call differ and nothing else; every
/// line under no method's place, or under a longer method's name, also leaves every call unreached; a line added one
/// past the limit makes every call not asked how many first reach the implementation. Each change fails the assertion.
fn a_changed_argument_at_the_limit_is_reported([wanted, got, past]: [&[String]; 3]) {
    let every = limit_labels();
    let unasked: Vec<String> = LIMITS.iter().filter(|(_, _, _, asked_first)| !asked_first).map(|(place, what, _, _)| format!("{}: the implementation received something", limit_label(place, what))).collect();
    let none = Vec::<String>::new();
    assert!(!every.is_empty(), "the limit drive makes no call");
    // Each case: the change, whether it is made one past the limit, and the labels differing, unreached and wrong past it.
    let cases = [
        (Change::DigitChanged, false, &every, &none, &none),
        (Change::CharacterAdded, false, &every, &none, &none),
        (Change::PlaceRenamed, false, &every, &every, &none),
        (Change::PlaceLengthened, false, &every, &every, &none),
        (Change::LineAdded, true, &none, &none, &unasked),
    ];
    for (change, one_past, differing, unreached, wrong_past) in cases {
        let lines = checks::received_changed(change, if one_past { past } else { got });
        let report = if one_past { compare_limits(wanted, got, &lines, &LIMITS) } else { compare_limits(wanted, &lines, past, &LIMITS) };
        println!("LIMIT CHANGE {change:?}, one past the limit {one_past}: {} calls, {} differing, {} unreached, {} wrong past the limit", every.len(), report.differing_labels.len(), report.unreached.len(), report.wrong_past.len());
        assert_eq!(&report.differing_labels, differing, "changed {change:?}, the calls reported differing");
        assert_eq!(&report.unreached, unreached, "changed {change:?}, the calls reported unreached");
        assert_eq!(&report.wrong_past, wrong_past, "changed {change:?}, the calls reported wrong past the limit");
        assert_limits_fail(&report, &format!("{change:?}, one past the limit {one_past}"));
    }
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
/// caller's bytes it wrote are the known bytes of the first number drawn (`not_known_bytes`).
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
    assert_eq!(other_bytes, Vec::<String>::new(), "the caller's bytes written are not the known bytes of the first number drawn");
}
"#;

/// The recorder a suite is run on whose API binds another's object, by its crate `@RECORDER@`: its getters answer one.
const RECORDER_TAKEN: &str = "\n/// Returns the recorder, whose getters of a bound object answer one from now on.\nfn recorder() -> @RECORDER@::Recorder {\n    @RECORDER@::answer_bound(true);\n    @RECORDER@::Recorder\n}\n";

/// The recorder's test that every call of the suite's drives is whole (component-object-model's conformance crate, whole.rs).
///
/// `@SUITE@`, `@VALUE@` and `@CHECKS@` as for `RECORDER_KNOWN_ANSWERS`, `@RECORDER@` the recorder's crate, `@ALIAS@` the name
/// its API's code gives the interface's.
const RECORDER_WHOLE_CALLS: &str = r#"
/// Checks that each limit the suite drives a list to is one its method has, with the answer its type gives a refusal.
#[test]
fn every_limit_is_one_its_method_has() {
    assert_eq!(@CHECKS@::limits::differences("@ALIAS@", &@SUITE@::LIMITS), Vec::<String>::new());
}

/// Checks that each call of the suite's drives is compared, passed and logged whole, but for what is named with its reason.
#[test]
fn every_call_is_whole_or_says_why_not() {
    use @RECORDER@::{answer_lists_of, arguments_logged, received_since};
    let lines = @SUITE@::answers_received_of(@VALUE@, arguments_logged, received_since);
    let limits = @SUITE@::limits_received_of(@VALUE@, false, arguments_logged, received_since, answer_lists_of);
    assert_eq!(@CHECKS@::whole::differences("@ALIAS@", &lines, &limits, &@SUITE@::objects_made_of(@VALUE@)), Vec::<String>::new());
}
"#;

/// The recorder's test that each other way it answers (`answer_failures` and the like) is what it says, by the interfaces' text.
const RECORDER_OTHER_ANSWERS: &str = r#"
/// Checks that the recorder asked to fail, to answer nothing or to end each list in none does so for every method, but for
/// what is named with its reason.
#[test]
fn every_method_answers_otherwise_where_asked_to() {
    use @RECORDER@::{answer_failures, answer_last_none, answer_none, arguments_logged, received_since};
    let answers = [answer_failures, answer_none, answer_last_none].map(|set| @SUITE@::answers_received_while(@VALUE@, set, arguments_logged, received_since));
    assert_eq!(@CHECKS@::otherwise::differences("@ALIAS@", &answers), Vec::<String>::new());
}
"#;

/// The recorder's test that it logs every argument it receives (component-object-model's conformance crate, logged.rs).
const RECORDER_LOGGED: &str = "//! Whether the recorder of @FOLDER@ logs everything its methods are given, held to the interfaces' own text.\n\n/// Checks that each parameter of each method a call reaches is logged as it was received.\n#[test]\nfn every_argument_is_logged() {\n    assert_eq!(@CHECKS@::logged::unlogged(\"@ALIAS@\", include_str!(\"recorder.rs\")), Vec::<String>::new());\n}\n";

/// The recorder's test that the suite shows each part of an answer as itself (component-object-model's conformance crate, shown.rs).
const SUITE_SHOWN: &str = "\n/// Checks that the suite shows each part of each answer by that part alone.\n#[test]\nfn every_part_of_an_answer_is_shown_as_itself() {\n    assert_eq!(@CHECKS@::shown::misshown(\"@ALIAS@\", include_str!(\"../../conformance/suite.rs\")), Vec::<String>::new());\n}\n";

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
@CHECKS_OF_LISTS@    let held: Vec<&str> = places.iter().map(|(place, _)| *place).chain(logged.iter().copied()).chain(none_makes.iter().copied()).collect();
    let held: std::collections::BTreeSet<String> = held.into_iter().map(@CHECKS@::method_key).collect();
    assert_eq!(held, @CHECKS@::whole::not_compared("@ALIAS@"), "the methods held here are not those no answer is compared of");
}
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
        let (lines, held, misplaced) = @SUITE@::every_answer_and_call_of(@VALUE@, @RECORDER@::arguments_logged, @RECORDER@::received_since, @RECORDER@::calls);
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
        let (lines, held, misplaced) = @SUITE@::every_answer_and_call_of(@VALUE@, @RECORDER@::arguments_logged, @RECORDER@::received_since, calls);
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

/// The suite's run of the drive while the implementation answers otherwise than known values.
///
/// `@TOP@` is the API's top-level trait, `@FOLDER@` its crate.
const OTHER_ANSWERS: &str = r#"
/// As `answers_received_of`, the implementation answering otherwise during the drive: `set` sets that, and unsets it.
pub fn answers_received_while<A: @TOP@>(api: A, set: fn(bool), logged: fn() -> usize, since: fn(usize) -> Vec<String>) -> Vec<String> {
    let mut o = Objects::new(api);
    o.make_all();
    let answers = Answers::with_received((logged, since, None));
    answers.meet(|| o.ask_all());
    set(true);
    drive(&o, &answers);
    set(false);
    answers.lines()
}

/// Drives `api` and `reference` alike while the implementation answers otherwise than known values, in each way of `others`,
/// and compares every answer and argument as `every_answer_and_argument_equals_the_reference` does.
///
/// The methods `others` names differ there by design: src/api.rs `SUITE_ANSWERS`, each with the reason.
pub fn every_other_answer_equals_the_reference<A: @TOP@, R: @TOP@>(api: impl Fn() -> A, reference: impl Fn() -> R, logged: fn() -> usize, since: fn(usize) -> Vec<String>, others: &[checks::OtherAnswers<'_>], extra: &[(&str, &str)]) {
    for (what, through, directly, refused) in others {
        let wanted = answers_received_while(reference(), *directly, logged, since);
        let got = answers_received_while(api(), *through, logged, since);
        let (differing, accepted) = checks::compare_otherwise(&got, &wanted, refused, extra);
        println!("ANSWERS AND ARGUMENTS @FOLDER@, {what}: {} lines directly, {} through both glues; {} methods differing as src/api.rs SUITE_ANSWERS states: {accepted:?}", wanted.len(), got.len(), accepted.len());
        for line in &differing {
            println!("DIFFERS {line}");
        }
        assert_answers_hold(&differing, got.len(), wanted.len());
        assert_eq!(checks::needless(&got, &wanted, &accepted, refused, &[]), Vec::<String>::new(), "src/api.rs names a difference there is not");
        ran(what);
    }
}

/// Checks that the run through both glues made every step it is to make, in order, and no other (`checks::STEPS`).
pub fn every_step_ran() {
    assert_eq!(checks::steps_run(), checks::STEPS, "the steps of the run through both glues");
}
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

use checks::known::{KnownValues, in_rounds, round};
use checks::{Change, Driven, Held, Met, NO_PLACE, Placement, answers_changed, changed, compare_limits, compare_received, equals_its_clone, every_not_called_line, failure_is_negative, limit_label, limit_line_place, made, needless, place_of, placement, ran, received_line, without_extra};

use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;

/// The caller's bytes: a buffer of ours, read and written in full.
#[derive(Debug, Default)]
struct SuiteBytes(std::sync::Mutex<Vec<u8>>);

/// How many bytes the suite lends where a method writes bytes of the caller's: no method takes two of them.
const LENT_BYTES: usize = 256;

fn bytes() -> SuiteBytes {
    SuiteBytes(std::sync::Mutex::new(vec![u8::MIN; LENT_BYTES]))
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
struct Answers(std::sync::Mutex<Vec<String>>, Option<Received>, std::sync::atomic::AtomicUsize, std::sync::Mutex<Met>, std::sync::Mutex<Vec<String>>, std::sync::Mutex<Vec<(String, String)>>, std::sync::atomic::AtomicUsize, std::sync::Mutex<Vec<String>>);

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

    /// Notes a call's answer among every call's (`every_answer_of`), of its first round: an implementation's own answer, the same in each.
    fn every(&self, line: String) {
        if round() > 0 {
            return;
        }
        self.4.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(line);
    }

    /// How many of every call's answers are noted.
    fn every_len(&self) -> usize {
        self.4.lock().unwrap_or_else(std::sync::PoisonError::into_inner).len()
    }

    /// Notes among every call's answers a call that panicked, or that noted none since `noted` (skipped for want of an
    /// object: the implementation makes none of an argument's kind).
    fn every_not_called_since(&self, noted: usize, place: &str, panicked: bool) {
        if round() == 0
            && let Some(line) = every_not_called_line(place, panicked, noted, self.every_len())
        {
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

    /// Whether the drive reads the implementation's logs, so that each object answered is asked which it is.
    fn asks(&self) -> bool {
        self.1.is_some()
    }

    /// Asks each object held which it is (`ask`), so that a line names it by its place among those of its kind.
    fn meet(&self, ask: impl FnOnce()) {
        let Some((logged, since, _)) = self.1 else { return };
        let from = logged();
        ask();
        self.3.lock().unwrap_or_else(std::sync::PoisonError::into_inner).meet(&since(from));
    }

    /// Notes what the implementation received during the call of `place` (`received_line`), when the drive reads its log of arguments.
    fn received_since(&self, place: &str) {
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

/// Makes the call labeled `label` in each round its values need (`in_rounds`), and notes what each answered and what the
/// implementation received, where the suite compares the method's answer (`compared`).
///
/// A call skipped or panicked is noted too, so that the lines of two drives stand side by side.
fn one_call(driven: &mut Driven, answers: &Answers, label: &str, compared: bool, call: impl Fn(&str) -> bool) {
    in_rounds(|| {
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(label);
        driven.attempt(|| call(label));
        if compared {
            answers.received_since(label);
        }
        answers.every_not_called_since(every, label, driven.panicked > panics);
    });
}

/// Makes a call of the limit drive, and notes what the implementation received under `label`.
fn one_limit(driven: &mut Driven, answers: &Answers, label: &str, call: impl FnOnce()) {
    answers.start();
    driven.attempt(|| {
        call();
        true
    });
    answers.received_since(label);
}
"#;

impl Writer<'_, '_> {
    /// Returns the lines and the call the suite makes of `drive`, whose lists `glued`'s parameters count: no two parts of it name one object.
    fn call_of_its_own(&self, drive: &DrivenCall<'_>, glued: Option<&super::Glued>, codecs: &Codecs) -> Option<(String, String)> {
        let counted = |part: &Part| match part {
            Part::ValuesIn { count, .. } | Part::ObjectsIn { count, .. } | Part::Descriptors { count, .. } => Some(*count),
            _ => None,
        };
        let counts = glued.iter().flat_map(|glued| &glued.parts).filter_map(|(name, part)| Some((name.clone(), counted(part)?))).collect();
        *self.passed.borrow_mut() = Some(Passed { counts, ..Passed::default() });
        let driven = self.driven_call(drive, codecs);
        *self.passed.borrow_mut() = None;
        driven
    }

    /// Returns whether both glues carry the method at `place` to the implementation, and neither answers it from its own record.
    fn crosses(&self, place: &str) -> bool {
        let carried = self.outcomes.borrow().get(place).is_some_and(|outcome| outcome.serving.iter().any(|what| what.starts_with(GLUED)) && outcome.calling.iter().any(|what| what.starts_with(GLUED)));
        carried && !self.g.exceptions().any(|exception| matches!(exception, Exception::Recorded { getter, .. } | Exception::Derived { getter, .. } if *getter == place))
    }

    /// Returns the lines that ask `object`, one of kind `kind`, which it is: the implementation logs the object it is called on.
    ///
    /// It calls the kind's first method that both glues carry to the implementation, whose answer and arguments hold no object and whose
    /// arguments are the same in every round; none where the kind has no such method.
    fn asker(&self, kind: usize, scope: &[usize], codecs: &Codecs) -> Option<String> {
        for (interface_key, trait_path, sig_api, method, glued) in self.kind_methods(kind) {
            let place = names::path(&interface_key.1, &method.name);
            if glued.is_none() || !self.crosses(&place) {
                continue;
            }
            let saved = self.current.replace(sig_api);
            let (inputs, result) = self.trait_signature(method, sig_api, API_OF_AN_OBJECT, &place);
            self.current.set(saved);
            let of_more = |ty: &str| ty == rust_types::BOOL || ty.contains(VOLATILE_BYTES) || codecs.shapes.values.contains_key(ty.trim_start_matches(REFERENCE));
            if [&result].into_iter().chain(inputs.iter().map(|(_, ty)| ty)).any(|ty| ty.contains(API_ITSELF)) || inputs.iter().any(|(_, ty)| of_more(ty.trim())) {
                continue;
            }
            let drive = DrivenCall { place: &place, bind: None, trait_path: &trait_path, rust_name: &Self::method_name(method), inputs: &inputs, scope, riid: None };
            self.suite_none.set(true);
            let driven = self.driven_call(&drive, codecs);
            self.suite_none.set(false);
            let Some((prelude, call)) = driven else { continue };
            let call = call.replacen("(&o.api", "(object", 1);
            return Some(format!("{prelude}        let _ = {call};\n"));
        }
        None
    }

    /// Returns the lines that ask each object of the answer `expr` of type `ty`, held by reference, which it is, in order; none where it holds none.
    ///
    /// By the lines of `askers` for its kind. `ends`: of a list only the first and the last, as at a limit.
    fn asks_of(&self, ty: &str, expr: &str, name: &str, ends: bool, scope: &[usize], askers: &BTreeMap<usize, String>) -> Option<String> {
        let ty = ty.trim();
        let ask = |kind: usize, object: &str| askers.get(&kind).map(|asker| format!("{{ let object = {object};\n{asker} }}"));
        match self.shape(ty, scope) {
            Shape::Object { kind, by_ref: false } => return ask(kind, expr),
            Shape::Unknown { path, kinds } => {
                let arms: Vec<String> = kinds.iter().map(|&kind| format!("{path}::{}({name}) => {{ {} }}", self.g.kinds[kind].name, ask(kind, name).unwrap_or_default())).collect();
                // (An object of no kind of the API's has no method of these to be asked by.)
                return Some(format!("match {expr} {{ {}, {path}::Unknown(_) => {{}} }}", arms.join(NAME_LIST_SEPARATOR)));
            }
            _ => {}
        }
        // (An object of one of several kinds the method may answer: `<Interface>Object`.)
        if let Some(path) = ty.split_once(GENERIC_OPEN).filter(|_| !ty.starts_with(GROUP_OPEN)).and_then(|(path, _)| Some((path, path.strip_suffix(OBJECT_OF_KINDS)?))) {
            let kinds = self.g.kinds_deriving(&self.enum_interface(path.1));
            let arms: Vec<String> = kinds.iter().map(|&kind| format!("{}::{}({name}) => {{ {} }}", path.0, self.g.kinds[kind].name, ask(kind, name).unwrap_or_default())).collect();
            return Some(format!("match {expr} {{ {} }}", arms.join(NAME_LIST_SEPARATOR)));
        }
        let inner = format!("{name}0");
        if let Some(value) = ty.strip_prefix(RESULT_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
            let value = rust_types::split_types(value).into_iter().next()?;
            return self.asks_of(&value, &inner, &inner, ends, scope, askers).map(|asks| format!("if let Ok({inner}) = {expr} {{ {asks} }}"));
        }
        if let Some(value) = ty.strip_prefix(OPTION_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
            return self.asks_of(value, &inner, &inner, ends, scope, askers).map(|asks| format!("if let Some({inner}) = {expr} {{ {asks} }}"));
        }
        if let Some(element) = ty.strip_prefix(LIST_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
            let owner = expr.strip_prefix(REFERENCE).unwrap_or(expr);
            let each = if ends { format!("[{owner}.first(), {owner}.last()].into_iter().flatten()") } else { format!("{owner}.iter()") };
            return self.asks_of(element, &inner, &inner, ends, scope, askers).map(|asks| format!("for {inner} in {each} {{ {asks} }}"));
        }
        let parts = rust_types::tuple_parts(ty)?;
        let asks: Vec<Option<String>> = parts.iter().enumerate().map(|(at, part)| self.asks_of(part, &format!("{name}t{at}"), &format!("{name}t{at}"), ends, scope, askers)).collect();
        if asks.iter().all(Option::is_none) {
            return None;
        }
        let names: Vec<String> = asks.iter().enumerate().map(|(at, asks)| if asks.is_some() { format!("{name}t{at}") } else { "_".to_string() }).collect();
        Some(format!("{{ let ({}) = {expr}; {} }}", names.join(NAME_LIST_SEPARATOR), asks.into_iter().flatten().collect::<Vec<_>>().join(" ")))
    }

    /// Returns the makers of one method (`makers_of`), called with the arguments src/api.rs `MAKER_ARGUMENTS` gives.
    fn makers_with_arguments(&self, call: &DrivenCall<'_>, result: &str, glued: &super::Glued, codecs: &Codecs) -> Vec<Maker> {
        self.making.set(true);
        let makers = self.makers_of(call, self.driven_call(call, codecs).as_ref(), result, glued, codecs);
        self.making.set(false);
        makers
    }

    /// Returns the limit drive's calls of one method: each of its limited parts at a glue's limit, or one past it.
    ///
    /// None of a method no glue carries to the implementation (`compared` leaves its call as it is), nor where the suite makes
    /// no element of the part: component-object-model's conformance crate names each list never driven (whole.rs `SHORT`).
    fn limit_calls(&self, drive: &DrivenCall<'_>, method: &crate::metadata::Method, glued: &super::Glued, result: &str, codecs: &Codecs, compared: Compared<'_>) -> Vec<LimitCall> {
        let mut calls = Vec::new();
        for LimitedPart { what, limited, most, asked_first } in limited_parts(method, glued) {
            *self.suite_limit.borrow_mut() = limited;
            *self.suite_most.borrow_mut() = most.clone();
            let driven = self.call_of_its_own(drive, Some(glued), codecs);
            let limited = std::mem::take(&mut *self.suite_limit.borrow_mut());
            let Some((prelude, call)) = driven else { continue };
            // (A field the structure's value gives no element is not repeated.)
            if limited.iter().any(|(_, how)| matches!(how, super::Limited::Field(path) if !call.contains(&format!("limited.{path} = ")))) {
                continue;
            }
            let logged = compared(drive.place, true, result, &prelude, &call, true);
            if logged != call {
                calls.push(LimitCall { what, place: drive.place.to_string(), prelude, call: logged, most, refused: refused_answer(result), asked_first });
            }
        }
        calls
    }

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
        let _ = writeln!(text, "\n/// The objects of each kind the suite made, by kind (`k`): as many as a call names, each its own, so that a glue\n/// passing one for another is seen.\nstruct Objects<A: {top}> {{\n    api: A,");
        let heap_makers = self.descriptor_heap_makers(api);
        let buffer_makers = self.address_buffer_makers(api, &SUITE_BUFFERS, crate::api::SUITE_BUFFER_WIDTH);
        let field_makers: Vec<&FieldMaker> = heap_makers.iter().chain(&buffer_makers).collect();
        let held_kind = |kinds: Option<(usize, usize)>| kinds.map(|(_, kind)| generic(kind)).unwrap_or_default();
        let kinds_of_fields = heap_makers.iter().map(|_| held_kind(self.descriptor_kinds(api))).chain(buffer_makers.iter().map(|_| held_kind(self.address_kinds(api))));
        let fields: Vec<(String, String)> = scope.iter().map(|&k| (kind_field(k), generic(k))).chain(field_makers.iter().map(|maker| maker.field.clone()).zip(kinds_of_fields)).collect();
        for (field, held) in &fields {
            let _ = writeln!(text, "    {field}: Held<{held}>,");
        }
        text.push_str("    /// The method each second object was made by, by its kind's name.\n    seconds: Vec<(&'static str, &'static str)>,\n");
        // Last, so that it is dropped after every object: the implementation's logs are the drive's alone while any lives.
        text.push_str("    /// No other drive runs in the process while these objects live (`checks::alone`).\n    alone: std::sync::MutexGuard<'static, ()>,\n");
        let _ = writeln!(text, "}}\n\nimpl<A: {top}> Objects<A> {{\n    fn new(api: A) -> Objects<A> {{\n        Objects {{\n            api,");
        for (field, _) in &fields {
            let _ = writeln!(text, "            {field}: Held::none(),");
        }
        text.push_str("            seconds: Vec::new(),\n            alone: checks::alone(),\n");
        let held: Vec<String> = scope.iter().map(|k| format!("!self.k{k}.is_none()")).collect();
        let _ = writeln!(text, "        }}\n    }}\n\n    fn kinds_held(&self) -> usize {{\n        [{}].iter().filter(|held| **held).count()\n    }}\n}}\n", if held.is_empty() { "false".to_string() } else { held.join(NAME_LIST_SEPARATOR) });
        // What asks an object of each kind which it is, where a method can.
        self.wanted.borrow_mut().clear();
        let askers: BTreeMap<usize, String> = scope.iter().filter_map(|&k| Some((k, self.asker(k, &scope, codecs)?))).collect();
        let mut calls: Vec<(String, String, String, String)> = Vec::new();
        let mut makers: Vec<Maker> = Vec::new();
        let mut limit_calls: Vec<LimitCall> = Vec::new();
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
        let compared = |place: &str, glued: bool, result: &str, prelude: &str, call: &str, ends: bool| -> String {
            if !glued {
                count("not glued: refused by both glues, nothing asked of the implementation", place);
                self.not_compared.borrow_mut().push((place.to_string(), self.suite_kind.get()));
                return call.to_string();
            }
            if !self.crosses(place) {
                count("answered by a glue from its own record or row, never asking the implementation", place);
                self.not_compared.borrow_mut().push((place.to_string(), self.suite_kind.get()));
                return call.to_string();
            }
            let lent = lent_by(prelude);
            let mut lines = String::new();
            // The place by its constant in its API's `names` module.
            let named = self.text_constant(place);
            if result != UNIT {
                let (summary, what) = answer_summary(result, ANSWER, VALUE_VARIABLE);
                count(what, place);
                let _ = write!(lines, "answers.push(format!(\"{{}} -> {{}}\", {named}, {summary})); ");
            } else {
                // Nothing comes back, but what the implementation received is still compared (`Answers`).
                count(if lent.is_empty() { "returns nothing and writes nothing: compared, what the implementation received" } else { "returns nothing: compared, the caller's bytes it writes" }, place);
                let _ = write!(lines, "answers.push(format!(\"{{}} -> nothing\", {named})); ");
            }
            for bytes in lent {
                let _ = write!(lines, "answers.bytes({named}, &{bytes}); ");
                count("of all compared, also the caller's bytes they write", place);
            }
            // (An object's own answer says only that it is one: asked, the implementation logs which.)
            if let Some(asks) = self.asks_of(result, ANSWER, VALUE_VARIABLE, ends, &scope, &askers) {
                let _ = write!(lines, "if answers.asks() {{ {asks} }} ");
                count("of all compared, also which objects they answer", place);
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
                if let Some((prelude, call)) = self.call_of_its_own(&drive, glued.as_ref(), codecs) {
                    // The kind by its API's alias and its name (two APIs may name a kind alike: DXGI's `Device` and Direct3D
                    // 11's), each part by its constant in its API's `names` module.
                    let kind_text = names::path(&alias(g.apis[g.kinds[k].api]), &g.kinds[k].name);
                    let label = format!("{place} on {kind_text}");
                    let (named_place, named_kind) = (self.text_constant(&place), g.kind_path(k));
                    let label_value = format!("format!(\"{{}} on {{}}\", {named_place}, {named_kind})");
                    let logged = compared(&place, glued.is_some(), &result, &prelude, &every_noted(&result, &call), false);
                    // The null-element drive: the same call with every element of each array of objects that may each be
                    // none passed none (C's null, "unbind this slot"), which both glues must carry to the implementation as
                    // none, the call going on.
                    if glued.is_some() && inputs.iter().any(|(_, ty)| ty.contains("[Option<") || ty.trim().starts_with("Option<&[")) {
                        self.suite_none.set(true);
                        let nulled = self.call_of_its_own(&drive, glued.as_ref(), codecs);
                        self.suite_none.set(false);
                        // (A nulled call always differs from the call: every case driven here has an object element or an
                        // optional list, which the nulled call passes as none.)
                        if let Some((nulled_prelude, nulled_call)) = nulled {
                            let nulled_label = format!("{label} {NULLED}");
                            let nulled_value = format!("format!(\"{{}} on {{}} {NULLED}\", {named_place}, {named_kind})");
                            let nulled_logged = compared(&place, true, &result, &nulled_prelude, &every_noted(&result, &nulled_call), false);
                            calls.push((label.clone(), label_value, prelude, check(&result, &logged, &scope)));
                            calls.push((nulled_label, nulled_value, nulled_prelude, check(&result, &nulled_logged, &scope)));
                        } else {
                            calls.push((label, label_value, prelude, check(&result, &logged, &scope)));
                        }
                    } else {
                        calls.push((label, label_value, prelude, check(&result, &logged, &scope)));
                    }
                }
                if let Some(glued) = &glued {
                    limit_calls.extend(self.limit_calls(&drive, method, glued, &result, codecs, &compared));
                }
                if let Some(glued) = glued {
                    makers.extend(self.makers_with_arguments(&drive, &result, &glued, codecs));
                }
            }
        }
        self.suite_kind.set(None);
        for function in self.exported(api) {
            let (rust_name, inputs, result) = self.export_signature(function, api);
            let glued = self.glue_of(function, &function.name).ok();
            let asked = glued.as_ref().and_then(|glued| self.asked_interface(glued, &result, &scope, None));
            let drive = DrivenCall { place: &function.name, bind: None, trait_path: &top, rust_name: &rust_name, inputs: &inputs, scope: &scope, riid: asked.as_ref().map(|(riid, iid)| (riid.as_str(), iid.as_str())) };
            if let Some((prelude, call)) = self.call_of_its_own(&drive, glued.as_ref(), codecs) {
                let logged = compared(&function.name, glued.is_some(), &result, &prelude, &every_noted(&result, &call), false);
                calls.push((function.name.clone(), format!("{}.to_string()", self.text_constant(&function.name)), prelude, check(&result, &logged, &scope)));
            }
            if let Some(glued) = &glued {
                limit_calls.extend(self.limit_calls(&drive, function, glued, &result, codecs, &compared));
                makers.extend(self.makers_with_arguments(&drive, &result, glued, codecs));
            }
        }
        // The methods that hand out an object of their own kind first; only when none of those makes a new one, those that hand
        // out an interface by id: an object its own method made carries the description the serving glue recorded, which the
        // length rules read.
        *self.suite_made.borrow_mut() = makers.iter().flat_map(|maker| maker.stores.iter().map(|(kind, _)| *kind)).collect();
        // Further objects of each kind a creation both glues carry to the implementation makes, by the same creation (one a
        // glue refuses would make a second object directly and none through both glues).
        // (One that hands out its object by an interface id makes another the same way, of a kind no other makes.) A
        // creation is a method named Create or Enum (an adapter, an output: asked again, a second object of the same one,
        // which the glue must hand out as the implementation does) or an export named Create (a factory).
        let creates = |place: &str| place.contains("::Create") || place.contains("::Enum") || place.starts_with("Create");
        let creations: Vec<(&Maker, usize)> = makers.iter().filter(|maker| creates(&maker.place) && self.crosses(maker.method().0)).filter_map(|maker| if let [(kind, _)] = maker.stores.as_slice() { Some((maker, *kind)) } else { None }).collect();
        let own: BTreeSet<usize> = creations.iter().filter(|(maker, _)| !maker.method().1).map(|(_, kind)| *kind).collect();
        let mut again: BTreeMap<usize, Vec<&Maker>> = BTreeMap::new();
        for (maker, kind) in creations.into_iter().filter(|(maker, kind)| !maker.method().1 || !own.contains(kind)) {
            again.entry(kind).or_default().push(maker);
        }
        let _ = writeln!(text, "impl<A: {top}> Objects<A> {{\n/// Makes an object of every kind it can, by every method that hands one out, in rounds until none is new: first by\n/// the methods that hand out an object of their own kind, then by those too that hand out an interface by id; then as many\n/// more of each as a call names.\nfn make_all(&mut self) -> usize {{\n    let o = self;\n{}", made_in_rounds(&makers, "by_id in [false, true]", true));
        let wanted = self.wanted.take();
        let most = |field: &str| wanted.get(field).map_or(0, |wanted| wanted.most).max(FEWEST_ELEMENTS);
        let made_again: Vec<String> = again.keys().map(|&kind| kind_field(kind)).chain(field_makers.iter().map(|maker| maker.field.clone())).collect();
        let more: String = made_again.iter().filter(|field| most(field) > FEWEST_ELEMENTS).map(|field| format!("{field}: {}, ", most(field))).collect();
        let _ = writeln!(text, "    o.make_more(&Wanted {{ {more}..Wanted::default() }});\n    o.kinds_held()\n}}\n");
        // (One past the limit too, each element's own, past those the call's other arguments name.)
        let past = |field: &String| {
            let of_the_limits: Vec<String> = wanted.get(field)?.limits.iter().map(|(limit, each)| format!("({each} * (({limit}) + 1) + {})", most(field))).collect();
            (!of_the_limits.is_empty()).then(|| format!("{field}: {}, ", of_the_limits.join(".max(").replace(".max((", ".max(")))
        };
        let limited: String = made_again.iter().filter_map(past).collect();
        let _ = writeln!(text, "/// Makes as many objects of each kind as the lists of the limit drive name, one past their limit.\nfn make_many(&mut self) {{\n    self.make_more(&Wanted {{ {limited}..Wanted::default() }});\n}}\n");
        let _ = writeln!(text, "/// Makes objects until as many of each kind are held as `wanted` says, or no creation of one makes any.\nfn make_more(&mut self, wanted: &Wanted) {{\n    let o = self;");
        for (&kind, makers) in &again {
            text.push_str(&more_of_a_kind(kind, &g.kind_path(kind), makers));
        }
        field_makers.iter().for_each(|maker| text.push_str(&maker.more()));
        let _ = writeln!(text, "}}\n");
        // Each field with the kind of its objects: a kind's own, then the heaps and the buffers.
        let field_kinds = heap_makers.iter().zip(std::iter::repeat(self.descriptor_kinds(api))).chain(buffer_makers.iter().zip(std::iter::repeat(self.address_kinds(api))));
        let kinds = scope.iter().map(|&k| (kind_field(k), k)).chain(field_kinds.filter_map(|(maker, kinds)| Some((maker.field.clone(), kinds?.1))));
        let asked: String = kinds.filter_map(|(field, kind)| Some(format!("    for object in self.{field}.iter() {{\n{}    }}\n", askers.get(&kind)?))).collect();
        let _ = writeln!(text, "/// Asks each object held which it is, those of a kind in the order the drive holds them.\nfn ask_all(&self) {{\n{asked}}}\n}}\n");
        let [counts, fewest] = ["usize", "checks::whole::FEWEST"].map(|of| made_again.iter().map(|field| format!("    {field}: {of},\n")).collect::<String>());
        let _ = writeln!(text, "/// How many objects of each kind the drives want held, by the field that holds them.\nstruct Wanted {{\n{counts}}}\n\nimpl Default for Wanted {{\n    fn default() -> Wanted {{\n        Wanted {{\n{fewest}}}\n    }}\n}}\n");
        let _ = writeln!(text, "/// Calls every method on every object held, and the exports, each answer checked, and notes in `answers` what each\n/// method both glues carry to the implementation answered.\nfn drive<A: {top}>(o: &Objects<A>, answers: &Answers) -> Driven {{\n    let mut driven = Driven::default();");
        for (place, value, prelude, call) in &calls {
            let compared = call.contains("answers.push") || call.contains("answers.bytes");
            let _ = writeln!(text, "    // {place}\n    one_call(&mut driven, answers, &{value}, {compared}, |{CALL_LABEL}| {{\n{prelude}        {call}\n    }});");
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
        for LimitCall { what, place, prelude, call, most, asked_first, .. } in &limit_calls {
            let (set, reset) = if *asked_first { ("        lists(Some(at_u32));\n", "        lists(None);\n") } else { ("", "") };
            // The label by the method's constant and what is limited (`limit_label`).
            let named_place = self.text_constant(place);
            let _ = writeln!(text, "    // {place} {what}\n    {{\n        let at: usize = ({most}) + usize::from(past);\n        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);\n{set}        one_limit(&mut driven, answers, &limit_label({named_place}, \"{what}\"), || {{\n{prelude}        let _ = {call};\n        }});\n{reset}    }}");
        }
        if !limit_calls.is_empty() {
            let _ = writeln!(text, "    driven\n}}\n");
        }
        let rows: Vec<String> = limit_calls.iter().map(|LimitCall { what, place, refused, asked_first, .. }| {
            format!("    ({}, \"{what}\", {}, {asked_first}),", self.text_constant(place), refused.as_ref().map_or(NONE_TEXT.to_string(), |text| format!("Some(\"{text}\")")))
        }).collect();
        let _ = writeln!(text, "/// The limit drive's calls, in its order: the method and what is limited (its label is the two, `limit_label`), and\n/// the answer the call gives when a glue refuses it (none where the suite notes no answer), and whether the implementation\n/// is asked how many first (a count by pointer: one past the limit it is asked that, and no more).\npub const LIMITS: [checks::Limit<'static>; {}] = [\n{}\n];\n", rows.len(), rows.join(LINE_BREAK));
        let _ = writeln!(text, "/// The calling glue's limit drive (`drive_limits`) on `api`, each count at its limit or one past it (`past`): what each call\n/// answered and what the implementation received, in the order called.\npub fn limits_received_of<A: {top}>(api: A, past: bool, logged: fn() -> usize, since: fn(usize) -> Vec<String>, lists: fn(Option<u32>)) -> Vec<String> {{\n    limits_received(&many_of(api), past, (logged, since), lists)\n}}\n\n/// Returns the objects of `api` the limit drive needs: as many of each kind as its lists hold.\nfn many_of<A: {top}>(api: A) -> Objects<A> {{\n    let mut o = Objects::new(api);\n    o.make_all();\n    o.make_many();\n    o\n}}\n\n/// Returns the lines of the limit drive on the objects `o` (`limits_received_of`).\nfn limits_received<A: {top}>(o: &Objects<A>, past: bool, (logged, since): (fn() -> usize, fn(usize) -> Vec<String>), lists: fn(Option<u32>)) -> Vec<String> {{\n    let answers = Answers::with_received((logged, since, None));\n    let driven = drive_limits(o, &answers, past, lists);\n    assert_eq!(driven.panicked, 0, \"a call of the limit drive panicked\");\n    answers.lines()\n}}\n");
        let _ = writeln!(text, "/// Every array a glue limits by a count, through both glues (`api` gives `reference` served and called through both glues):\n/// at the limit each call reaches the implementation, and every answer and every element the implementation received is\n/// what the same call made directly gives (no method src/api.rs `SUITE_DIFFERENT` names has a count a glue limits); one\n/// past the limit the implementation receives nothing and the call answers as a glue's refusal does.\npub fn every_limit_holds_through_both_glues<A: {top}, R: {top}>(api: impl Fn() -> A, reference: impl Fn() -> R, logged: fn() -> usize, since: fn(usize) -> Vec<String>, lists: fn(Option<u32>), extra: &[(&str, &str)]) {{\n    let wanted = limits_received_of(reference(), false, logged, since, lists);\n    let o = many_of(api());\n    let [got, past] = [false, true].map(|past| limits_through(&o, past, (logged, since), lists, extra));\n    let report = compare_limits(&wanted, &got, &past, &LIMITS);");
        let _ = writeln!(text, "{}", LIMIT_ASSERTIONS.replace("@FOLDER@", spec.folder));
        text.push_str(&LIMIT_REPORT.replace("@TOP@", &top));
        text.push_str(&MISPLACED_CHECK.replace("@TOP@", &top));
        let _ = writeln!(text, "/// The number of counts a glue limits, of methods the suite calls, that its limit drive drives.\npub const LIMITS_DRIVEN: usize = {};\n", limit_calls.len());
        let _ = writeln!(text, "/// The number of methods and exports the suite calls where it holds the objects and can make the arguments.\nconst CALLS: usize = {};\n", calls.len());
        let _ = writeln!(text, "/// Makes an object of every kind the implementation makes and calls every method of every kind and every export on\n/// them: no method panics, a failure is negative, an object handed out equals its clone.\npub fn every_method_answers<A: {top}>(api: A) {{\n    let mut o = Objects::new(api);\n    let kinds = o.make_all();\n    let driven = drive(&o, &Answers::default());\n    println!(\"SUITE {}: kinds made {{kinds}}, calls {{CALLS}}: called {{}}, skipped {{}}, panicked {{}}\", driven.called, driven.skipped, driven.panicked);\n    assert_eq!(driven.panicked, 0, \"a method panicked\");\n    assert_eq!(driven.called + driven.skipped, CALLS + driven.again, \"a call was neither made nor skipped\");\n    ran(checks::EVERY_METHOD);\n}}\n", spec.folder);
        let _ = writeln!(text, "/// Makes an object of every kind and drives every method as `every_method_answers` does, and returns what each\n/// method both glues carry to the implementation answered, in the order called.\npub fn answers_of<A: {top}>(api: A) -> Vec<String> {{\n    let mut o = Objects::new(api);\n    o.make_all();\n    let answers = Answers::default();\n    drive(&o, &answers);\n    answers.lines()\n}}\n");
        let _ = writeln!(text, "/// Makes an object of every kind and drives every method as `every_method_answers` does, and returns every call's\n/// answer, compared or not, each under its method and the kind of object it was called on (`Interface::Method on Kind`, or\n/// the export's name), in the order called; a call that panicked, or was skipped for want of an object, is noted as such.\npub fn every_answer_of<A: {top}>(api: A) -> Vec<String> {{\n    let mut o = Objects::new(api);\n    o.make_all();\n    let answers = Answers::default();\n    drive(&o, &answers);\n    answers.every_lines()\n}}\n");
        let made: Vec<String> = scope.iter().map(|&k| format!("        ({0}, o.k{k}.len(), made_by({0})),", g.kind_path(k))).collect();
        let _ = writeln!(text, "/// Returns how many objects of each kind the drives above hold of `api`'s, by the kind's name, and the method that made the\n/// second (empty where there is none), which is passed where a call names two of one kind.\npub fn objects_made_of<A: {top}>(api: A) -> Vec<(&'static str, usize, &'static str)> {{\n    let mut o = Objects::new(api);\n    o.make_all();\n    let made_by = |kind: &str| o.seconds.iter().find(|(of, _)| *of == kind).map_or(\"\", |(_, method)| *method);\n    vec![\n{}\n    ]\n}}\n", made.join(LINE_BREAK));
        let _ = writeln!(text, "/// As `every_answer_of`, with each call checked against the implementation's own logs (`Answers::misplaced_since`).\n///\n/// `logged`, `since` and `calls` read its logs of arguments and of calls. Returns every call's answer, the label of each\n/// call the check held, and each call it found misplaced.\npub fn every_answer_and_call_of<A: {top}>(api: A, logged: fn() -> usize, since: fn(usize) -> Vec<String>, calls: fn(&str) -> Vec<String>) -> (Vec<String>, Vec<String>, Vec<(String, String)>) {{\n    let mut o = Objects::new(api);\n    o.make_all();\n    let answers = Answers::with_received((logged, since, Some(calls)));\n    drive(&o, &answers);\n    let held = answers.held();\n    let misplaced = answers.misplaced();\n    (answers.every_lines(), held, misplaced)\n}}\n");
        let _ = writeln!(text, "/// As `answers_of`, with what the implementation received during each compared call after its answer (`logged` and\n/// `since`: the implementation's own log of the arguments it received).\npub fn answers_received_of<A: {top}>(api: A, logged: fn() -> usize, since: fn(usize) -> Vec<String>) -> Vec<String> {{\n    drive_received(api, (logged, since, None)).0\n}}\n\n/// Returns the drive's lines made with `received`, every call logged as another method's, and every call held.\n///\n/// The lines are what each compared call answered and what the implementation received; a call is held and found\n/// misplaced as `Answers::misplaced_since` says.\nfn drive_received<A: {top}>(api: A, received: Received) -> (Vec<String>, Vec<(String, String)>, Vec<String>) {{\n    let mut o = Objects::new(api);\n    o.make_all();\n    let answers = Answers::with_received(received);\n    answers.meet(|| o.ask_all());\n    drive(&o, &answers);\n    let misplaced = answers.misplaced();\n    let held = answers.held();\n    (answers.lines(), misplaced, held)\n}}\n\n/// Drives `api` and `reference` alike and compares, in the order called, every answer noted (field by field: `api` is\n/// `reference` served and called through both glues, so each answer must be what the implementation gave) and every\n/// argument the implementation received through both glues with what it received from the same call made directly: nothing the caller passed is dropped, zeroed or mixed up on the\n/// way. A method whose call through both glues differs by design (a check of the glue's on an argument the suite\n/// passes, an answer the glue gives from its own record, a bit a row clears) must be one of `refused` (src/api.rs\n/// `SUITE_DIFFERENT`, each with the reason). A call the calling glue makes of its own for a method (`extra`: the method and\n/// the line, src/api.rs `SUITE_EXTRA_CALLS`) is taken out of what the implementation received before the comparison.\n//\n// Made directly, every call is logged under its own method in both of the implementation's logs (`calls`: of calls).\npub fn every_answer_and_argument_equals_the_reference<A: {top}, R: {top}>(api: A, reference: impl Fn() -> R, logged: fn() -> usize, since: fn(usize) -> Vec<String>, calls: fn(&str) -> Vec<String>, refused: &[&str], extra: &[(&str, &str)]) {{\n    let (wanted, misplaced, _) = drive_received(reference(), (logged, since, Some(calls)));\n    let got = answers_received_of(api, logged, since);\n    let (differing, accepted) = compare_received(&got, &wanted, refused, extra);\n    println!(\"ANSWERS AND ARGUMENTS {}: {{}} lines directly, {{}} through both glues; {{}} methods differing as src/api.rs SUITE_DIFFERENT states: {{accepted:?}}\", wanted.len(), got.len(), accepted.len());\n    for line in &differing {{\n        println!(\"DIFFERS {{line}}\");\n    }}\n    for (label, logged) in &misplaced {{\n        println!(\"MISPLACED {{label}}: {{logged}}\");\n    }}\n    assert_answers_hold(&differing, got.len(), wanted.len());\n    assert_eq!(needless(&got, &wanted, &accepted, refused, extra), Vec::<String>::new(), \"src/api.rs names a difference there is not\");\n    an_answer_changed_through_both_glues_is_reported(&got, &wanted, refused, extra);\n    assert_placed(&misplaced);\n    a_misplaced_call_is_reported(reference, logged, since, calls);\n    ran(checks::EVERY_ANSWER);\n}}\n", spec.folder);
        text.push_str(&OTHER_ANSWERS.replace("@TOP@", &top).replace("@FOLDER@", spec.folder));
        let _ = writeln!(text, "/// Runs each suite function above as its own test on the value an implementation gives; given a reference and the\n/// implementation's logs, also compares every answer and argument of the value with the reference's.\n#[macro_export]\nmacro_rules! tests {{\n    ($value:expr) => {{\n        #[test]\n        fn every_method_answers() {{\n            $crate::every_method_answers($value);\n        }}\n    }};\n    ($value:expr, $reference:expr, $logged:expr, $since:expr, $calls:expr, $refused:expr, $extra:expr, $lists:expr, $others:expr) => {{\n        // One test, so that no other drive adds to the implementation's log of arguments while it is read.\n        #[test]\n        fn every_method_answers_and_every_answer_and_argument_equals_the_reference() {{\n            $crate::every_method_answers($value);\n            $crate::every_answer_and_argument_equals_the_reference($value, || $reference, $logged, $since, $calls, $refused, $extra);\n            $crate::every_other_answer_equals_the_reference(|| $value, || $reference, $logged, $since, $others, $extra);\n            $crate::every_limit_holds_through_both_glues(|| $value, || $reference, $logged, $since, $lists, $extra);\n            $crate::every_step_ran();\n        }}\n    }};\n}}");
        let mut imports: Vec<String> = Vec::new();
        for other in g.apis.iter() {
            if text.lines().any(|line| !line.starts_with("//") && line.contains(&format!("{}::", alias(other)))) {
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
const EXCLUSIVE_SLICE_DEPENDENCY: &str = "wcontainers-volatile-bytes-exclusive-slice = { path = \"../../../volatile-bytes/implementation/exclusive-slice\" }\n# The proof-only wrapper that an access turn is handed over in.\nvstd = { version = \"=0.0.0-2026-11-22-0344\", default-features = false, features = [\"alloc\"] }";

/// The package of the checks every suite makes on its own results (templates/suite_checks.rs).
pub(super) const SUITE_CHECKS_PACKAGE: &str = "wcontainers-component-object-model-conformance";

/// Its folder under crates/.
pub(super) const SUITE_CHECKS_FOLDER: &str = "component-object-model/conformance";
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
        ("interfaces.rs", include_str!("../templates/suite_interfaces.rs")),
        ("interfaces_tests.rs", include_str!("../templates/suite_interfaces_tests.rs")),
        ("arguments.rs", include_str!("../templates/suite_arguments.rs")),
        ("arguments_tests.rs", include_str!("../templates/suite_arguments_tests.rs")),
        ("otherwise.rs", include_str!("../templates/suite_otherwise.rs")),
        ("otherwise_tests.rs", include_str!("../templates/suite_otherwise_tests.rs")),
        ("whole.rs", include_str!("../templates/suite_whole.rs")),
        ("whole_tests.rs", include_str!("../templates/suite_whole_tests.rs")),
        ("logged.rs", include_str!("../templates/suite_logged.rs")),
        ("logged_tests.rs", include_str!("../templates/suite_logged_tests.rs")),
        ("known.rs", include_str!("../templates/suite_known.rs")),
        ("known_tests.rs", include_str!("../templates/suite_known_tests.rs")),
        ("limits.rs", include_str!("../templates/suite_limits.rs")),
        ("limits_tests.rs", include_str!("../templates/suite_limits_tests.rs")),
        ("shown.rs", include_str!("../templates/suite_shown.rs")),
        ("shown_tests.rs", include_str!("../templates/suite_shown_tests.rs")),
        ("swept.rs", include_str!("../templates/suite_swept.rs")),
        ("swept_tests.rs", include_str!("../templates/suite_swept_tests.rs")),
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

/// Returns each other way the recorder of `recorder_crate` answers, as the suite's run through both glues takes it.
///
/// They are what is said of it, what sets it through both glues and directly, and the methods src/api.rs names as differing
/// by design, always (`SUITE_DIFFERENT`) and there, each by `constant` (its constant's path).
fn other_answers(recorder_crate: &str, constant: impl Fn(&str) -> String) -> String {
    crate::api::SUITE_ANSWERS
        .iter()
        .map(|crate::api::SuiteAnswers { what, through, directly, different }| {
            let different: Vec<String> = crate::api::SUITE_DIFFERENT.iter().chain(*different).map(|(place, _)| constant(place)).collect();
            format!("        ({what:?}, {recorder_crate}::{through}, {recorder_crate}::{directly}, &[{}]),\n", different.join(NAME_LIST_SEPARATOR))
        })
        .collect()
}

/// Writes into implementation `implementation` of API `api` (under `crate_folder`) its tests, and names each run in `runs`.
///
/// They are its runs of `suite` (the suite's text; none when the API has no suite) directly and through both glues, the
/// recorder's tests of its answers, and the recorder's answers to QueryInterface.
fn write_runs(writer: &Writer<'_, '_>, api: usize, crate_folder: &Path, implementation: &'static str, suite: Option<&str>, runs: &mut Vec<&'static str>) -> Result<(), String> {
    let spec = writer.g.apis[api];
    let suite_crate = format!("{}_conformance", names::crate_name(&package(spec)));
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
    let recorder_crate = format!("{}_recorder", names::crate_name(&package(spec)));
    // The recorder of an API that binds another's object (src/api.rs `Exception::Binds`) answers one.
    let binds = implementation == RECORDER_FOLDER && spec.exceptions.iter().any(|exception| matches!(exception, Exception::Binds { .. }));
    let taken = if binds { RECORDER_TAKEN.replace("@RECORDER@", &recorder_crate) } else { String::new() };
    let value = match implementation {
        HOSTILE_FOLDER => format!("{}_hostile::HostileLibrary", names::crate_name(&package(spec))),
        _ if binds => "recorder()".to_string(),
        _ => format!("{recorder_crate}::Recorder"),
    };
    let checks_crate = names::crate_name(SUITE_CHECKS_PACKAGE);
    let filled = |template: &str| template.replace("@SUITE@", &suite_crate).replace("@VALUE@", &value).replace("@CHECKS@", &checks_crate).replace("@RECORDER@", &recorder_crate).replace("@ALIAS@", &alias(spec)).replace("@FOLDER@", spec.folder);
    if implementation == RECORDER_FOLDER {
        std::fs::write(place.join("logged.rs"), format!("//! {}\n//!\n{}{}", crate::emit::HEADER, filled(RECORDER_LOGGED), suite.map_or(String::new(), |_| filled(SUITE_SHOWN)))).map_err(|error| error.to_string())?;
        test.push_str("\n[[test]]\nname = \"logged\"\npath = \"logged.rs\"\n");
    }
    if let Some(text) = suite {
        // The recorder's answers hold its known values (src/glue_record.rs `KnownValues`), checked over every answer the
        // suite compares (a suite that compares none, `answers.push` in none of its calls, has none to hold), and over
        // every answer of each method it compares no answer of.
        if implementation == RECORDER_FOLDER && text.contains("answers.push(") {
            known = filled(RECORDER_KNOWN_ANSWERS);
        }
        if implementation == RECORDER_FOLDER {
            known.push_str(&filled(RECORDER_WHOLE_CALLS));
            known.push_str(&filled(RECORDER_OTHER_ANSWERS));
        }
        let split = NotCompared::of(&writer.not_compared.borrow(), &writer.suite_made.borrow());
        if implementation == RECORDER_FOLDER {
            let (held, logged, failures) = HeldPlaces::of(&split.reached, &writer.recorders_answers.borrow(), |place| package_path(&writer.text_constant(place)));
            writer.failures.borrow_mut().extend(failures);
            // A check of each list that holds a place: a list of none would check nothing.
            let mut checks = String::new();
            for (list, ty, _) in [("places", "&[(&str, &str)]", &held), ("logged", "&[&str]", &logged)].into_iter().filter(|(.., places)| places.is_empty()) {
                let _ = writeln!(checks, "    let {list}: {ty} = &[];");
            }
            if split.none_makes.is_empty() {
                checks.push_str("    let none_makes: &[&str] = &[];\n");
            }
            if !held.is_empty() {
                checks.push_str(&filled(RECORDER_HELD_LIST).replace("@PLACES@", &held));
            }
            if !logged.is_empty() {
                checks.push_str(&filled(RECORDER_LOGGED_LIST).replace("@LOGGED@", &logged));
            }
            if !split.none_makes.is_empty() {
                let none_makes: String = split.none_makes.iter().map(|place| format!("\n        {},", package_path(&writer.text_constant(place)))).collect();
                checks.push_str(&filled(RECORDER_NONE_MAKES).replace("@NONE_MAKES@", &none_makes));
            }
            known.push_str(&filled(RECORDER_HELD_ANSWERS).replace("@CHECKS_OF_LISTS@", &checks));
        }
        std::fs::write(place.join("conformance_run.rs"), format!("//! {}\n//!\n//! The conformance suite of {}, run on this implementation.\n\n{suite_crate}::tests!({value});\n{taken}{known}", crate::emit::HEADER, spec.folder)).map_err(|error| error.to_string())?;
        test.push_str("\n[[test]]\nname = \"conformance_run\"\npath = \"conformance_run.rs\"\n");
        // The same suite through both glues: the calling glue over the serving glue's own exports of this implementation,
        // as if it were the system's library (every method's C form crossed twice).
        let direct_crate = format!("{}_direct", names::crate_name(&package(spec)));
        let serve_text = std::fs::read_to_string(crate_folder.join(IMPLEMENTATIONS_FOLDER).join(DIRECT_FOLDER).join("serve.rs")).unwrap_or_default();
        if serve_text.contains("pub fn served") {
            // The recorder's every answer through both glues is compared with the recorder's own (its answers are known
            // values, never a type's default); the hostile implementation's answers are its lies, so only checked.
            let run = if implementation == RECORDER_FOLDER {
                format!("//! The conformance suite of {}, run on this implementation through both glues (`served`), every answer and every\n//! argument the implementation received compared with the same call made on the implementation directly.\n\n{suite_crate}::tests!(\n    {direct_crate}::served({value}),\n    {value},\n    {recorder_crate}::arguments_logged,\n    {recorder_crate}::received_since,\n    {recorder_crate}::calls,\n    &[{refused}],\n    &[{extra}],\n    {recorder_crate}::answer_lists_of,\n    &[\n{others}    ]\n);\n", spec.folder, others = other_answers(&recorder_crate, |place| package_path(&writer.text_constant(place))), refused = crate::api::SUITE_DIFFERENT.iter().map(|(place, _)| package_path(&writer.text_constant(place))).collect::<Vec<_>>().join(NAME_LIST_SEPARATOR), extra = crate::api::SUITE_EXTRA_CALLS.iter().map(|(place, line, _)| format!("({}, \"{line}\")", package_path(&writer.text_constant(place)))).collect::<Vec<_>>().join(NAME_LIST_SEPARATOR))
            } else {
                format!("//! The conformance suite of {}, run on this implementation through both glues (`served`).\n\n{suite_crate}::tests!({direct_crate}::served({value}));\n", spec.folder)
            };
            std::fs::write(place.join("conformance_through_glues.rs"), format!("//! {}\n//!\n{run}{taken}", crate::emit::HEADER)).map_err(|error| error.to_string())?;
            test.push_str("\n[[test]]\nname = \"conformance_through_glues\"\npath = \"conformance_through_glues.rs\"\n");
            if implementation == RECORDER_FOLDER && serve_text.contains("pub fn refusals_reached") {
                // Its own process: the count is the whole program's.
                let refusals = format!("//! {}\n//!\n//! Every method the serving glue of {} refuses by its form is refused by the calling glue first, on its own: the\n//! conformance suite's whole drive through both glues reaches no refusal entry of the serving glue.\n\n#[test]\nfn no_call_reaches_a_refusal_of_the_serving_glue() {{\n    let answers = {suite_crate}::answers_of({direct_crate}::served({value}));\n    assert!(!answers.is_empty());\n    assert_eq!({direct_crate}::refusals_reached(), 0);\n}}\n{taken}", crate::emit::HEADER, spec.folder);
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
    let mut dev = if suite.is_some() { format!("{}-conformance = {{ path = \"../../conformance\" }}\n", package(spec)) } else { String::new() };
    if implementation == RECORDER_FOLDER && !manifest.contains(&format!("\n{SUITE_CHECKS_PACKAGE} = ")) {
        let _ = writeln!(dev, "{SUITE_CHECKS_PACKAGE} = {{ path = \"../../../{SUITE_CHECKS_FOLDER}\" }}");
    }
    if !dev.is_empty() {
        if let Some(at) = manifest.find(DEV_DEPENDENCIES) {
            manifest.insert_str(at + DEV_DEPENDENCIES.len(), &dev);
        } else {
            let at = manifest.find("\n[lints]").unwrap_or(manifest.len());
            manifest.insert_str(at, &format!("\n[dev-dependencies]\n{dev}"));
        }
    }
    if suite.is_some() {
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

    #[test]
    fn an_answers_parts_are_a_tuples_own_or_the_one_value() {
        let parts = |parts: &[&str]| parts.iter().map(|part| (*part).to_string()).collect::<Vec<String>>();
        assert_eq!(answer_parts("Result<(Option<Pair<A, B>>, u32), HResult>"), (true, parts(&["Option<Pair<A, B>>", crate::rust_types::U32])));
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
    use super::refused_answer;

    #[test]
    fn a_refused_call_answers_as_the_answer_line_shows_a_refusal() {
        assert_eq!(refused_answer(crate::rust_types::UNIT).as_deref(), Some(crate::cheader::ROW_NOTHING));
        assert_eq!(refused_answer("Vec<Option<<Self::Api as A>::Buffer>>").as_deref(), Some("[]"));
        assert_eq!(refused_answer("Result<<Self::Api as A>::Surface, HResult>").as_deref(), Some("Err(0x80070057)"));
        assert_eq!(refused_answer("Option<<Self::Api as A>::Buffer>").as_deref(), Some(crate::rust_types::NONE_TEXT));
        assert_eq!(refused_answer("Result<Vec<u32>, HResult>").as_deref(), Some("Err(HResult(-2147024809))"));
        assert_eq!(refused_answer("(Vec<Footprint>, Vec<u32>, Vec<u64>, u64)").as_deref(), Some("([], [], [], 0)"));
        assert_eq!(refused_answer("(Vec<<Self::Api as A>::Buffer>, u32)").as_deref(), Some("([], 0)"));
        assert_eq!(refused_answer("Option<u32>").as_deref(), Some(crate::rust_types::NONE_TEXT));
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

    /// Checks that a list of an optional element that is no object makes no call; a list of numbers is two known numbers.
    ///
    /// The element's other shapes are the suite's objects (`Shape::Object`, `Shape::Ref`), which a writer of no API has
    /// none of; a number is the call's next known value (`KNOWN_SOURCE`).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_optional_element_of_no_object_makes_no_call() {
        super::super::with_writer_of_no_api(|writer| {
            let codecs = super::Codecs { decoders: BTreeMap::new(), defaults: BTreeSet::new(), modules: Vec::new(), shapes: super::Shapes::default() };
            assert_eq!(writer.slice_argument("values", "&[Option<u32>]", &[], &codecs), Some(None));
            assert_eq!(writer.slice_argument("values", "&[u32]", &[], &codecs), Some(Some("&[drawn.draw::<u32>(), drawn.draw::<u32>()]".to_string())));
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
        let tests = crate_folder.join(crate::tree::IMPLEMENTATIONS_FOLDER).join(crate::tree::HOSTILE_FOLDER).join(crate::tree::TESTS_FOLDER);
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
    use super::{Drawn, Lists, Shapes};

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
        tall: bool,
        longer: Vec<u16>,
    }

    #[derive(Debug)]
    struct Empty {}

    fn shapes() -> Shapes {
        let mut shapes = Shapes::default();
        shapes.newtypes.insert("a::enumerations::Format".to_string());
        shapes.values.insert("a::enumerations::Mode".to_string(), vec![("a::enumerations::MODE_NONE".to_string(), 0), ("a::enumerations::MODE_ONE".to_string(), 1)]);
        let desc = [("width", crate::rust_types::U32), ("format", "a::enumerations::Format"), ("wide", crate::rust_types::BOOL), ("scale", crate::rust_types::F32), ("pair", "[u16; 2]"), ("name", "Option<u32>"), ("list", crate::rust_types::OWNED_BYTES), ("tall", crate::rust_types::BOOL), ("longer", "Vec<u16>")];
        shapes.structs.insert("a::structures::Desc".to_string(), shape(&desc, false));
        shapes.structs.insert("a::structures::Empty".to_string(), shape(&[], false));
        shapes.structs.insert("a::structures::Held".to_string(), shape(&[("object", "Option<<Self::Api as A>::Buffer>"), ("count", crate::rust_types::U32)], false));
        shapes.structs.insert("a::structures::Either".to_string(), shape(&[("x", crate::rust_types::U32), ("y", crate::rust_types::F32)], true));
        shapes.structs.insert("a::structures::UnionThenUnknown".to_string(), shape(&[("either", "a::structures::Either"), ("other", "a::structures::Unknown")], false));
        shapes.structs.insert("a::structures::UnionThenDesc".to_string(), shape(&[("either", "a::structures::Either"), ("desc", "a::structures::Desc")], false));
        shapes
    }

    /// Checks that each number is the next from 2, every other Boolean true and each list longer by one, as known.rs documents of the first round.
    ///
    /// A floating-point one is the value and a half; the text is Rust's `Debug` of the same values built by hand.
    #[test]
    fn a_known_value_shows_as_rusts_debug_of_the_values_drawn_in_order() {
        let shapes = shapes();
        let mut drawn = Drawn::default();
        let wanted = Desc { width: 2, format: Format(3), wide: true, scale: 4.5, pair: [5, 6], name: None, list: vec![7, 8], tall: false, longer: vec![9, 10, 11] };
        assert_eq!(shapes.known_text("a::structures::Desc", &mut drawn), Some(format!("{wanted:?}")));
        // A type of one byte holds 2 to 127, and then starts one further with each turn; every other type counts on.
        let last = |ty: &str, count: usize| {
            let mut drawn = Drawn::default();
            (0..count).filter_map(|_| shapes.known_text(ty, &mut drawn)).last()
        };
        assert_eq!([126, 127, 252, 253].map(|count| last(crate::rust_types::U8, count)), ["127", "3", "2", "4"].map(|text| Some(text.to_string())));
        assert_eq!(last(crate::rust_types::I8, 127).as_deref(), Some("3"));
        assert_eq!(last(crate::rust_types::I64, 127).as_deref(), Some("128"));
        assert_eq!(last(crate::rust_types::F64, 127).as_deref(), Some("128.5"));
        let mut drawn = Drawn::default();
        assert_eq!(shapes.known_text("std::ffi::CString", &mut drawn), Some(format!("{:?}", c"known2".to_owned())));
        assert_eq!(shapes.known_text("Option<std::ffi::CString>", &mut drawn), Some(format!("{:?}", Some(c"known3".to_owned()))));
        assert_eq!(shapes.known_text("a::structures::Empty", &mut drawn), Some(format!("{:?}", Empty {})));
        // A structure holding an object shows as one, its values drawn all the same.
        assert_eq!(shapes.known_text("a::structures::Held<'_, Self::Api>", &mut drawn).as_deref(), Some("an object"));
        assert_eq!(shapes.known_text(crate::rust_types::U32, &mut drawn).as_deref(), Some("5"));
        assert_eq!(shapes.known_text("a::structures::Either", &mut Drawn::default()), None);
        assert_eq!(shapes.known_text("a::structures::Unknown", &mut Drawn::default()), None);
    }

    #[test]
    fn a_known_value_is_made_of_draws() {
        let shapes = shapes();
        let answer = |ty: &str| shapes.known_answer(ty, &Lists::default());
        let desc = "a::structures::Desc { width: drawn.draw::<u32>(), format: a::enumerations::Format(drawn.draw()), wide: drawn.truth(), \
                    scale: drawn.draw_half::<f32>(), pair: core::array::from_fn(|_| drawn.draw::<u16>()), name: None, list: vec![drawn.draw::<u8>(), drawn.draw::<u8>()], \
                    tall: drawn.truth(), longer: vec![drawn.draw::<u16>(), drawn.draw::<u16>(), drawn.draw::<u16>()] }";
        assert_eq!(answer("a::structures::Desc").as_deref(), Some(desc));
        assert_eq!([answer("std::ffi::CString"), answer("Option<std::ffi::CString>")], ["drawn.text()", "Some(drawn.text())"].map(|text| Some(text.to_string())));
        assert_eq!([answer("a::structures::Unknown"), answer("Vec<a::structures::Unknown>"), answer("a::structures::UnionThenUnknown")], [None, None, None]);
        assert_eq!(answer("a::enumerations::Mode").as_deref(), Some("a::enumerations::Mode(drawn.draw())"));
    }

    /// Checks that an argument of an enumeration is one of its first eight values that are not zero, each value once, and zero where only one other is there.
    #[test]
    fn an_argument_of_an_enumeration_is_one_of_its_declared_values() {
        let argument = |values: &[(&str, i64)]| {
            let mut shapes = Shapes::default();
            shapes.values.insert("a::Mode".to_string(), values.iter().map(|(name, value)| (name.to_string(), *value)).collect());
            shapes.known_argument("a::Mode", &Lists::default()).unwrap_or_default()
        };
        assert_eq!(argument(&[]), "a::Mode(0)");
        assert_eq!(argument(&[("NONE", 0)]), "NONE");
        assert_eq!(argument(&[("NONE", 0), ("ONE", 1)]), "drawn.either([ONE, NONE])");
        assert_eq!(argument(&[("NONE", 0), ("ONE", 1), ("TWO", 2)]), "drawn.either([ONE, TWO])");
        assert_eq!(argument(&[("ONE", 1), ("ALSO_ONE", 1), ("NONE", 0), ("TWO", 2), ("MINUS", -1)]), "drawn.one_of(&[ONE, TWO, MINUS])");
        let ten: Vec<(String, i64)> = (1..=10).map(|value| (format!("N{value}"), value)).collect();
        let ten: Vec<(&str, i64)> = ten.iter().map(|(name, value)| (name.as_str(), *value)).collect();
        assert_eq!(argument(&ten), "drawn.one_of(&[N1, N2, N3, N4, N5, N6, N7, N8])");
        // A module handle is none, and any other handle a number.
        let mut shapes = Shapes::default();
        shapes.newtypes.extend(["a::Hmodule".to_string(), "a::Hwnd".to_string()]);
        assert_eq!(["a::Hmodule", "a::Hwnd"].map(|ty| shapes.known_argument(ty, &Lists::default())), ["a::Hmodule(0)", "a::Hwnd(drawn.draw())"].map(|text| Some(text.to_string())));
    }

    #[test]
    fn each_list_is_longer_than_the_one_before_it() {
        let lists = Lists::default();
        assert_eq!([lists.next(), lists.next(), lists.next()], [2, 3, 4]);
    }

    #[test]
    fn a_union_is_drawn_bytes_read_by_each_member() {
        let shapes = shapes();
        let either = "{ let mut laid = drawn.laid([true; 4]); a::structures::Either { y: { let mut laid = laid.clone(); laid.number() }, x: laid.number() } }";
        assert_eq!(shapes.known_argument("a::structures::Either", &Lists::default()).as_deref(), Some(either));
        assert_eq!(shapes.known_answer("[a::structures::Either; 2]", &Lists::default()), Some(format!("core::array::from_fn(|_| {either})")));
        let desc = shapes.known_answer("a::structures::Desc", &Lists::default()).unwrap_or_default();
        assert_eq!(shapes.known_answer("a::structures::UnionThenDesc", &Lists::default()), Some(format!("a::structures::UnionThenDesc {{ either: {either}, desc: {desc} }}")));
        // A byte, then a word at the word's own place: the three bytes between them are the padding of the member that reads the most.
        let mut padded = Shapes::of_structures(&[("a::Padded", &[("byte", crate::rust_types::U8), ("word", crate::rust_types::U32)], false), ("a::Of", &[("tiny", crate::rust_types::U16), ("padded", "a::Padded")], true)]);
        let of = "{ let mut laid = drawn.laid([true, false, false, false, true, true, true, true]); a::Of { tiny: { let mut laid = laid.clone(); laid.number() }, \
                  padded: a::Padded { byte: laid.number(), word: laid.number() } } }";
        assert_eq!(padded.known_argument("a::Of", &Lists::default()).as_deref(), Some(of));
        // What follows a union in a member is read after the longest of the union's own.
        let nested = Shapes::of_structures(&[("a::Both", &[("inner", "a::Inner"), ("after", crate::rust_types::U16)], false), ("a::Inner", &[("long", crate::rust_types::U32), ("short", crate::rust_types::U16)], true), ("a::Whole", &[("all", "[u16; 4]"), ("both", "a::Both")], true)]);
        let whole = "{ let mut laid = drawn.laid([true; 8]); a::Whole { both: { let mut laid = laid.clone(); a::Both { inner: a::Inner { short: { let mut laid = laid.clone(); laid.number() }, long: laid.number() }, after: laid.number() } }, \
                     all: core::array::from_fn(|_| laid.number()) } }";
        assert_eq!(nested.known_argument("a::Whole", &Lists::default()).as_deref(), Some(whole));
        // A structure's own padding at its end is passed over by no number, so what C lays after it is not the next one.
        let ended = Shapes::of_structures(&[("a::Ended", &[("padded", "a::Tail"), ("after", crate::rust_types::U8)], false), ("a::Tail", &[("word", crate::rust_types::U32), ("byte", crate::rust_types::U8)], false), ("a::Union", &[("ended", "a::Ended")], true)]);
        assert_eq!(ended.known_argument("a::Union", &Lists::default()), None);
        padded.structs.insert("a::Unlaid".to_string(), shape(&[("flag", crate::rust_types::BOOL)], true));
        assert_eq!(padded.known_argument("a::Unlaid", &Lists::default()), None, "a member whose C layout is not known");
    }

    /// Checks that a list at a field path of a structure is found by its element's type, through the structures between.
    #[test]
    fn the_elements_of_a_field_are_found_by_its_path() {
        let shapes = Shapes::of_structures(&[("a::Whole", &[("part", "a::Part")], false), ("a::Part", &[("words", "Vec<u32>"), ("count", crate::rust_types::U32)], false)]);
        for ty in ["a::Whole", "&a::Whole", "Option<&a::Whole<'_, Self::Api>>"] {
            assert_eq!(shapes.element_at(ty, "part.words").as_deref(), Some(crate::rust_types::U32), "{ty}");
        }
        assert_eq!([shapes.element_at("a::Whole", "part.count"), shapes.element_at("a::Whole", "part.none"), shapes.element_at("a::Other", "part")], [None, None, None]);
    }

    /// Checks that the lines that draw a known value, or ask whether the source's are known, bind it first, and no other do.
    #[test]
    fn lines_that_use_the_source_bind_it_first() {
        let bound = |lines: &str, then: &str| super::with_known(lines.to_string(), then, "Made::so()");
        assert_eq!(bound("a(drawn.draw());", ""), "        let mut drawn = Made::so();\na(drawn.draw());");
        assert_eq!(bound("a();", "b(drawn.draw_half::<f32>())"), "        let mut drawn = Made::so();\na();");
        assert_eq!(bound("a(drawn.is_known(), drawn.truth());", ""), "        let mut drawn = Made::so();\na(drawn.is_known(), drawn.truth());");
        assert_eq!(bound("a(drawn.is_known());", ""), "        let drawn = Made::so();\na(drawn.is_known());");
        assert_eq!(bound("a(drawn.is_known());", "b(drawn.is_known())"), "        let drawn = Made::so();\na(drawn.is_known());");
        assert_eq!(bound("a(1);", "b()"), "a(1);");
    }

    #[test]
    fn each_other_way_of_answering_names_what_sets_it_and_what_differs() {
        let written = super::other_answers("made_up_recorder", |place| format!("<{place}>"));
        let lines: Vec<&str> = written.lines().map(str::trim).collect();
        let always: Vec<String> = crate::api::SUITE_DIFFERENT.iter().map(|(place, _)| format!("<{place}>")).collect();
        let always = always.join(", ");
        assert_eq!(lines, [
            format!("(\"each method failing\", made_up_recorder::answer_failures, made_up_recorder::answer_failures, &[{always}, <ID3D11DeviceContext::Unmap>]),"),
            format!("(\"each method answering nothing\", made_up_recorder::answer_none, made_up_recorder::answer_none, &[{always}]),"),
            format!("(\"each list of objects one short\", made_up_recorder::answer_one_short, made_up_recorder::answer_last_none, &[{always}]),"),
        ]);
    }

    #[test]
    fn a_zero_value_shows_as_rusts_debug_of_the_types_default() {
        let shapes = shapes();
        let wanted = Desc { width: 0, format: Format(0), wide: false, scale: 0.0, pair: [0, 0], name: None, list: Vec::new(), tall: false, longer: Vec::new() };
        assert_eq!(shapes.zero_text("a::structures::Desc"), Some(format!("{wanted:?}")));
        assert_eq!(shapes.zero_text("a::structures::Either"), None);
        assert_eq!(shapes.zero_text("a::structures::Unknown"), None);
    }
}

#[cfg(test)]
mod number_tests {
    use std::any::type_name;
    use std::collections::{BTreeMap, BTreeSet};

    use super::{Drawn, Lists, Shapes};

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
            assert_eq!(shapes.known_answer(ty, &Lists::default()), Some(format!("drawn.draw::<{ty}>()")), "{ty}");
            assert_eq!(shapes.known_argument(ty, &Lists::default()), Some(format!("drawn.draw::<{ty}>()")), "{ty}");
        }
        for ty in floats() {
            assert_eq!(shapes.known_answer(ty, &Lists::default()), Some(format!("drawn.draw_half::<{ty}>()")), "{ty}");
            assert_eq!(shapes.known_argument(ty, &Lists::default()), Some(format!("drawn.draw_half::<{ty}>()")), "{ty}");
        }
    }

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
            assert_eq!(shapes.known_text(ty, &mut Drawn::default()).as_deref(), Some("2"), "{ty}");
        }
        for ty in floats() {
            assert_eq!(shapes.known_text(ty, &mut Drawn::default()).as_deref(), Some("2.5"), "{ty}");
        }
    }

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

    /// Checks that every number type has Rust's own layout and is read from its own bytes, marking exactly those read.
    #[test]
    fn every_number_type_is_read_from_its_own_little_endian_bytes() {
        let shapes = Shapes::default();
        let layouts = [
            (size_of::<u8>(), align_of::<u8>()),
            (size_of::<u16>(), align_of::<u16>()),
            (size_of::<u32>(), align_of::<u32>()),
            (size_of::<u64>(), align_of::<u64>()),
            (size_of::<usize>(), align_of::<usize>()),
            (size_of::<i8>(), align_of::<i8>()),
            (size_of::<i16>(), align_of::<i16>()),
            (size_of::<i32>(), align_of::<i32>()),
            (size_of::<i64>(), align_of::<i64>()),
            (size_of::<isize>(), align_of::<isize>()),
            (size_of::<f32>(), align_of::<f32>()),
            (size_of::<f64>(), align_of::<f64>()),
        ];
        for (ty, (size, align)) in integers().into_iter().chain(floats()).zip(layouts) {
            assert_eq!(shapes.layout(ty), Some((size, align)), "{ty}");
            let mut read = [false; 8];
            let mut next = 0;
            assert_eq!(shapes.read_value(ty, 0, &mut next, &mut read).as_deref(), Some("laid.number()"), "{ty}");
            assert_eq!((read, next), (core::array::from_fn(|at| at < size), size), "{ty}");
        }
        // An array's elements lie one after another.
        let mut read = [false; 8];
        // (From where the last byte read is, to the next place aligned for one.)
        let mut next = 1;
        assert_eq!(shapes.read_value("[u16; 2]", 2, &mut next, &mut read).as_deref(), Some("core::array::from_fn(|_| laid.number())"));
        assert_eq!((read, next), (core::array::from_fn(|at| (2..6).contains(&at)), 6));
        assert_eq!(shapes.read_value("[u16; 2]", 4, &mut 1, &mut read), None, "C lays it elsewhere");
    }

    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_random_value_of_every_number_type_is_one_of_it() {
        super::super::with_writer_of_no_api(|writer| {
            let codecs = super::Codecs { decoders: BTreeMap::new(), defaults: BTreeSet::new(), modules: Vec::new(), shapes: Shapes::default() };
            for ty in integers().into_iter().chain(floats()).chain([type_name::<bool>()]) {
                let (mut prelude, mut numbers) = (String::new(), super::Numbers::default());
                assert_eq!(writer.argument_random(ty, &[], &codecs, &mut prelude, &mut numbers), Some(format!("r.value::<{ty}>()")), "{ty}");
                assert_eq!((prelude.as_str(), numbers.draw("v").as_str()), ("", "v1"), "{ty}");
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
mod argument_guard_tests {
    use super::{Codecs, Shapes};
    use crate::emit::glue::with_writer_of_no_api;

    /// Returns no decoder, and only the made-up structures `defaults` deriving `Default`.
    fn codecs(defaults: &[&str]) -> Codecs {
        Codecs { decoders: Default::default(), defaults: defaults.iter().map(|path| path.to_string()).collect(), modules: Vec::new(), shapes: Shapes::default() }
    }

    /// Checks that each of a call's caller's bytes is bound once, `lent<n>`, with a memory writer of its own, and that all are compared.
    ///
    /// Each is passed with that writer; an optional one is passed as some.
    ///
    /// `n` is the call's next number.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_further_bytes_argument_is_bound_to_its_own_name() {
        with_writer_of_no_api(|writer| {
            let (mut prelude, mut numbers, codecs) = (String::new(), super::Numbers::default(), codecs(&[]));
            let mut bytes = |name: &str, ty: &str| writer.argument("A::Copy", name, ty, &[], &codecs, &mut prelude, &mut numbers);
            let (into, from) = (bytes("into", "&mut dyn VolatileBytesMut"), bytes("from", "Option<&mut dyn VolatileBytesMut>"));
            let held = |var: &str| format!("component_object_model::structures::HeldBytesMut {{ bytes: &mut {var}, memory_writer: &mut {var}_writer }}");
            assert_eq!((into, from), (Some(held("lent1")), Some(format!("Some({})", held("lent2")))));
            assert_eq!(prelude, "        let mut lent1 = bytes();\n        let mut lent1_writer = MemoryWriter::new();\n        let mut lent2 = bytes();\n        let mut lent2_writer = MemoryWriter::new();\n");
            assert_eq!(super::lent_by(&prelude), ["lent1", "lent2"]);
        });
    }

    #[test]
    fn a_missing_object_leaves_the_call_with_its_default() {
        let mut prelude = String::new();
        super::bind_held(&mut prelude, "v1", "o.k3.as_ref()");
        assert_eq!(prelude, "        let Some(v1) = o.k3.as_ref() else { return Default::default(); };\n");
    }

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
            let (mut prelude, mut numbers) = (String::new(), super::Numbers::default());
            let mut argument = |ty: &str| writer.argument("A::Set", "value", ty, &[], &codecs, &mut prelude, &mut numbers);
            assert_eq!(argument("&a::structures::Guid").as_deref(), Some("&Default::default()"));
            assert_eq!(argument("&a::structures::Plain").as_deref(), Some("&Default::default()"));
            assert_eq!(argument("&a::structures::Undecoded"), None);
            assert_eq!(argument("a::Foreign"), None);
            assert_eq!(argument("impl Sized"), None);
            assert_eq!(argument("&dyn Sized"), None);
            assert_eq!(argument("a::Other").as_deref(), Some(crate::rust_types::DEFAULT_VALUE));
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
            let structures = Shapes::of_structures(&[("a::structures::Listing", &[("list", "&[u32]")], false), ("a::structures::Counting", &[("count", crate::rust_types::U32)], false)]);
            let (mut prelude, mut numbers, codecs) = (String::new(), super::Numbers::default(), Codecs { shapes: structures, ..codecs(&[]) });
            let mut random = |ty: &str| writer.argument_random(ty, &[], &codecs, &mut prelude, &mut numbers);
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
        let direct = out.join("component-object-model").join(crate::tree::IMPLEMENTATIONS_FOLDER).join(crate::tree::DIRECT_FOLDER);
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
