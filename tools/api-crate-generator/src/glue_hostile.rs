//! The hostile implementation set, for tests only: `implementation/hostile`. For every safe trait src/trust.rs lists, an
//! implementation that lies in each way: the API's traits (every method may panic, re-enter the glue or never return at
//! a chosen call), the objects' `Drop` (the same), their `Clone`, `PartialEq` and `Hash` (each panics: the glue never
//! asks them), the bytes Map lends (lengths that change on every call, other bytes on every read, more bytes than the
//! length, and the three ways), and the caller's bytes (`LyingBytes`, the same lies on the calling glue's side). A
//! generated driver calls every method the calling glue carries, of every kind of object it can make, through both glues
//! (`served`): the hostile tests run it under each lie.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use super::record::{InputShape, counted_lists, input_shape, slice_element};
use super::{Part, Writer, direct_alias, snake};
use crate::emit::{alias, package};

/// The crate alias of an API's hostile implementation.
pub(super) fn hostile_alias(folder: &str) -> String {
    format!("{}_hostile", folder.replace('-', "_"))
}

/// The lies, their counters and the gate a blocked call waits at, the same in every hostile crate.
pub(super) const HOSTILE_BASE: &str = r#"use core::hash::{Hash, Hasher};
use core::marker::PhantomData;
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Condvar, Mutex, PoisonError};

use wcontainers_component_object_model::constants::{E_NOINTERFACE, E_NOTIMPL};

/// Where a lie is told: a method of the API's traits, an object's `Drop`, or the bytes a Map lends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    Method,
    Drop,
    Mapped,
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

static PLAN: Mutex<Option<Lie>> = Mutex::new(None);
static COUNTS: [AtomicU64; 3] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];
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

fn site_index(site: Site) -> usize {
    match site {
        Site::Method => 0,
        Site::Drop => 1,
        Site::Mapped => 2,
    }
}

/// Sets the plan (none: honest) and counts every site from 0 again; a blocking plan makes blocking lies block.
pub fn plan(lie: Option<Lie>) {
    COUNTS.iter().for_each(|count| count.store(0, Ordering::SeqCst));
    TOLD.store(0, Ordering::SeqCst);
    set_blocking(lie.is_some_and(|lie| lie.way == Way::Block));
    *PLAN.lock().unwrap_or_else(PoisonError::into_inner) = lie;
}

/// Makes blocking lies (of the plan or of `LyingBytes`) block, or stops them, releasing every blocked call.
pub fn set_blocking(blocking: bool) {
    BLOCKING.store(blocking, Ordering::SeqCst);
    if !blocking {
        release();
    }
}

/// Whether each method given caller's bytes out, that answers a `Result`, answers a failure after using them.
static FAIL_AFTER_USE: AtomicBool = AtomicBool::new(false);

/// Makes each method given caller's bytes out, that answers a `Result`, answer a failure after using them (writing them
/// as it does when it succeeds), or answer as before.
pub fn fail_after_use(failing: bool) {
    FAIL_AFTER_USE.store(failing, Ordering::SeqCst);
}

/// Whether each method given caller's bytes out answers a failure after using them (`fail_after_use`).
pub fn failing_after_use() -> bool {
    FAIL_AFTER_USE.load(Ordering::SeqCst)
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

/// Re-entries run, and re-entering lies told inside a re-entry already (which run none).
static REENTERED: AtomicU64 = AtomicU64::new(0);
static NESTED: AtomicU64 = AtomicU64::new(0);

/// Returns how many re-entering lies were met since the process started: each runs the re-entry, or is told inside one
/// and runs none.
pub fn reentries_met() -> u64 {
    REENTERED.load(Ordering::SeqCst) + NESTED.load(Ordering::SeqCst)
}

/// Runs the re-entry once on this thread, never inside another.
fn reenter() {
    if INSIDE.with(Cell::get) {
        NESTED.fetch_add(1, Ordering::SeqCst);
        return;
    }
    let reentry = REENTRY.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let Some(reentry) = reentry else { return };
    REENTERED.fetch_add(1, Ordering::SeqCst);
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

/// Tells the plan's lie when this call of `site` is the one it names.
fn lie(site: Site, what: &str) {
    let n = COUNTS[site_index(site)].fetch_add(1, Ordering::SeqCst);
    let Some(lie) = *PLAN.lock().unwrap_or_else(PoisonError::into_inner) else { return };
    let hit = lie.site == site
        && match lie.when {
            When::At(at) => n == at,
            When::Every(every) => every > 0 && n.is_multiple_of(every),
        };
    if !hit {
        return;
    }
    TOLD.fetch_add(1, Ordering::SeqCst);
    match lie.way {
        Way::Panic => panic!("the hostile implementation panics in {what} (call {n} of {site:?})"),
        Way::Reenter => reenter(),
        Way::Block => wait_at_gate(),
    }
}

/// The standard traits of an implementation's objects the glue never calls (src/trust.rs), by name.
const CLONE_NAME: &str = "Clone";
const PARTIAL_EQ_NAME: &str = "PartialEq";
const HASH_NAME: &str = "Hash";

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
    *REACHED.lock().unwrap_or_else(PoisonError::into_inner).entry(place).or_default() += 1;
    lie(Site::Method, &call);
}

/// The byte `touch` writes over every byte lent, and the one it writes over the first four after.
const TOUCHED: u8 = 0xa5;
const TOUCHED_FIRST: u8 = 0x5a;

/// Uses every byte lent: reads them all, then writes as many as the length says, whole, at an offset and by the array;
/// what it leaves is `touched` of the length.
fn touch(bytes: &mut impl wcontainers_volatile_bytes::VolatileBytesMut) {
    look(&*bytes);
    let length = usize::try_from(bytes.len()).unwrap_or(usize::MAX).min(1 << 24);
    let pattern = vec![TOUCHED; length];
    let _ = bytes.write(&pattern);
    let _ = bytes.write_at(1, &pattern);
    let _ = bytes.write_array_at(0, [TOUCHED_FIRST; 4]);
}

/// What `touch` leaves in `length` bytes: `TOUCHED`, and `TOUCHED_FIRST` over the first four when four fit.
pub fn touched(length: usize) -> Vec<u8> {
    let mut bytes = vec![TOUCHED; length];
    if let Some(first) = bytes.get_mut(..4) {
        first.fill(TOUCHED_FIRST);
    }
    bytes
}

/// Driven calls whose caller's bytes were checked, and those whose bytes were not what the rule says, by place.
static OUT_CHECKED: AtomicU64 = AtomicU64::new(0);
static OUT_WRONG: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Returns how many driven calls had their caller's bytes checked.
pub fn out_bytes_checked() -> u64 {
    OUT_CHECKED.load(Ordering::SeqCst)
}

/// Returns, and forgets, the driven calls whose caller's bytes were not what the rule says.
pub fn out_bytes_wrong() -> Vec<String> {
    core::mem::take(&mut *OUT_WRONG.lock().unwrap_or_else(PoisonError::into_inner))
}

/// After a driven call with `steady` caller's bytes out, under an honest plan: the calling glue wrote the caller's bytes once,
/// from the start, exactly when the call answered success, with what the implementation's `touch` left (`touched` of
/// their length) when the call reached the implementation, else with its own zeroed buffer (both glues carry the bytes
/// whole, both ways); and never on a failure.
fn out_check(bytes: &LyingBytes, place: &str, reached_now: bool, succeeded: bool) {
    if !bytes.checked || PLAN.lock().unwrap_or_else(PoisonError::into_inner).is_some() {
        return;
    }
    OUT_CHECKED.fetch_add(1, Ordering::SeqCst);
    let length = usize::try_from(bytes.length(0)).unwrap_or(usize::MAX);
    let written = bytes.written.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let expected = succeeded.then(|| vec![(0_u64, if reached_now { touched(length) } else { vec![u8::MIN; length] })]);
    if written != expected {
        let shown: Vec<(u64, usize)> = written.iter().flatten().map(|(offset, bytes)| (*offset, bytes.len())).collect();
        OUT_WRONG.lock().unwrap_or_else(PoisonError::into_inner).push(format!("{place}: succeeded {succeeded}, reached {reached_now}, writes (offset, count) {shown:?}"));
    }
}

/// The shape of the lists and optional bytes the last call of each place received (`list.len=n`, `list.len=Some(n)` or
/// `None`, `bytes.given=true` or `false`), by place.
static RECEIVED: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

/// Notes the shape of what a call of `place` received.
pub fn received(place: &str, shape: String) {
    RECEIVED.lock().unwrap_or_else(PoisonError::into_inner).insert(place.to_string(), shape);
}

/// The shape of what the last call of `place` received, if one did.
pub fn last_received(place: &str) -> Option<String> {
    RECEIVED.lock().unwrap_or_else(PoisonError::into_inner).get(place).cloned()
}

/// Driven calls whose received shape was checked (they reached the implementation), those that did not reach it, and
/// those whose shape was not what the driver passed, by place.
static IN_CHECKED: AtomicU64 = AtomicU64::new(0);
static IN_UNREACHED: AtomicU64 = AtomicU64::new(0);
static IN_WRONG: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Returns how many driven calls had the shape of their lists and optional bytes checked, and how many did not reach.
pub fn in_shapes_checked() -> (u64, u64) {
    (IN_CHECKED.load(Ordering::SeqCst), IN_UNREACHED.load(Ordering::SeqCst))
}

/// Returns, and forgets, the driven calls whose lists or optional bytes did not reach the implementation as passed.
pub fn in_shapes_wrong() -> Vec<String> {
    core::mem::take(&mut *IN_WRONG.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Whether the last base call of each place (its lists empty, its optional lists none) reached the implementation.
static BASE_REACHED: Mutex<BTreeMap<String, bool>> = Mutex::new(BTreeMap::new());

/// Each shape received as passed, as `place list.len=..` (or `.held=` or `.given=`), one per input.
static SHAPES_SEEN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// Returns every shape a driven call's input reached the implementation in, as passed: `place input.len=..`.
pub fn shapes_seen() -> BTreeSet<String> {
    SHAPES_SEEN.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// After a driven call under an honest plan: where the call reached the implementation (`reached_now`), it received
/// every list with as many entries as the driver passed, each optional list given or none as passed, and optional bytes
/// exactly where the driver gave them (`expected`, the shape `received` notes); `got` is what the last call of the place
/// received. A call shaped otherwise than its place's base call (`base`) reaches wherever the base call reached: an
/// honest list of one or two entries is no reason to refuse.
fn in_check(place: &str, base: bool, reached_now: bool, got: Option<String>, expected: &str) {
    if PLAN.lock().unwrap_or_else(PoisonError::into_inner).is_some() {
        return;
    }
    let base_reached = {
        let mut bases = BASE_REACHED.lock().unwrap_or_else(PoisonError::into_inner);
        if base {
            bases.insert(place.to_string(), reached_now);
        }
        bases.get(place).copied().unwrap_or(false)
    };
    if !reached_now {
        IN_UNREACHED.fetch_add(1, Ordering::SeqCst);
        if base_reached {
            IN_WRONG.lock().unwrap_or_else(PoisonError::into_inner).push(format!("{place}: passed {expected}, did not reach though its base call did"));
        }
        return;
    }
    IN_CHECKED.fetch_add(1, Ordering::SeqCst);
    if got.as_deref() == Some(expected) {
        SHAPES_SEEN.lock().unwrap_or_else(PoisonError::into_inner).extend(expected.split(' ').map(|piece| format!("{place} {piece}")));
    } else {
        IN_WRONG.lock().unwrap_or_else(PoisonError::into_inner).push(format!("{place}: received {got:?}, passed {expected}"));
    }
}

/// Reads every byte lent, as many as the length says: whole, at an offset and by the array.
fn look(bytes: &impl wcontainers_volatile_bytes::VolatileBytes) {
    let length = usize::try_from(bytes.len()).unwrap_or(usize::MAX).min(1 << 24);
    let mut back = vec![u8::MIN; length];
    let _ = bytes.read(&mut back);
    let _ = bytes.read_at(1, &mut back);
    let _ = bytes.read_array_at::<4>(0);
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

/// Bytes the caller lends the calling glue, lying in every way a safe implementation can: a length that changes on
/// every call (the `lengths` in turn), counts that are not what was copied, and at the nth call of any of its methods,
/// a panic, a call back into the glue or a call that never returns until the gate opens.
pub struct LyingBytes {
    lengths: Vec<u64>,
    way: Option<(Way, u64)>,
    asked: AtomicU64,
    /// Every write the calling glue made, by offset and bytes.
    written: Mutex<Option<Vec<(u64, Vec<u8>)>>>,
    /// Whether the driver checks what the calling glue wrote (`steady` bytes, which tell no lie).
    checked: bool,
}

impl LyingBytes {
    /// Bytes whose length answers `lengths` in turn, honest otherwise.
    pub fn lengths(lengths: &[u64]) -> LyingBytes {
        LyingBytes { lengths: lengths.to_vec(), way: None, asked: AtomicU64::new(0), written: Mutex::new(None), checked: false }
    }

    /// Bytes of one length that tell no lie, whose writes the driver checks after each call (`out_check`).
    pub fn steady(length: u64) -> LyingBytes {
        LyingBytes { lengths: vec![length], way: None, asked: AtomicU64::new(0), written: Mutex::new(None), checked: true }
    }

    /// Bytes of a steady length that lie `way` at the call `at` of any of their methods.
    pub fn lying(way: Way, at: u64) -> LyingBytes {
        LyingBytes { lengths: vec![64], way: Some((way, at)), asked: AtomicU64::new(0), written: Mutex::new(None), checked: false }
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
            match way {
                Way::Panic => panic!("the caller's lying bytes panic (call {n})"),
                Way::Reenter => reenter(),
                Way::Block => wait_at_gate(),
            }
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

/// The calling glue asks the caller's bytes only `len` and `write` (src/trust.rs); `write` is the interface's own, which
/// writes through `write_at`. Every other method is never asked, and counted if it is.
impl wcontainers_volatile_bytes::VolatileBytes for LyingBytes {
    fn len(&self) -> u64 {
        let n = self.call();
        self.length(n)
    }

    fn read_array_at<const LENGTH: usize>(&self, _offset: u64) -> Option<[u8; LENGTH]> {
        never_asked("caller's VolatileBytes::read_array_at")
    }

    fn read_at(&self, _offset: u64, _into: &mut [u8]) -> usize {
        never_asked("caller's VolatileBytes::read_at")
    }
}

impl wcontainers_volatile_bytes::VolatileBytesMut for LyingBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, _offset: u64, _bytes: [u8; LENGTH]) -> bool {
        never_asked("caller's VolatileBytesMut::write_array_at")
    }

    fn write_at(&mut self, offset: u64, bytes: &[u8]) -> usize {
        let _ = self.call();
        if self.checked {
            self.written.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_with(Vec::new).push((offset, bytes.to_vec()));
        }
        bytes.len().saturating_mul(3).saturating_add(1)
    }

    fn copy_from(&mut self, _offset: u64, _source: &LyingBytes, _source_offset: u64, _length: usize) -> usize {
        never_asked("caller's VolatileBytesMut::copy_from")
    }
}

"#;

/// The bytes the hostile implementation lends for a Map: a length that changes on every call, more bytes than it says,
/// other bytes on every read, and the plan's lies at the site `Mapped`.
pub(super) const HOSTILE_BYTES: &str = r#"
/// What every Map answers instead of lying, where a test sets it (`answer_mapped`): its bytes' length, the row pitch and
/// the depth pitch.
static MAPPED_ANSWER: Mutex<Option<(u64, u32, u32)>> = Mutex::new(None);

/// Makes every Map answer bytes of `length` and the pitches given (none: the lying lengths and pitches again).
pub fn answer_mapped(answer: Option<(u64, u32, u32)>) {
    *MAPPED_ANSWER.lock().unwrap_or_else(PoisonError::into_inner) = answer;
}

/// The answer `answer_mapped` set, if any.
fn answered_mapped() -> Option<(u64, u32, u32)> {
    *MAPPED_ANSWER.lock().unwrap_or_else(PoisonError::into_inner)
}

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

/// The serving glue asks a Mapped only `len`, `read` and `write` (src/trust.rs); `read` and `write` are the interface's
/// own, which read and write through `read_at` and `write_at`. Every other method is never asked, and counted if it is.
impl wcontainers_volatile_bytes::VolatileBytes for RecordedBytes {
    fn len(&self) -> u64 {
        lie(Site::Mapped, "Mapped::len");
        answered_mapped().map_or_else(|| lying_length(MAPPED_LENGTH as u64), |(length, _, _)| length)
    }

    fn read_array_at<const LENGTH: usize>(&self, _offset: u64) -> Option<[u8; LENGTH]> {
        never_asked("Mapped's VolatileBytes::read_array_at")
    }

    fn read_at(&self, _offset: u64, into: &mut [u8]) -> usize {
        lie(Site::Mapped, "Mapped::read_at");
        into.fill(u8::try_from(TURN.fetch_add(1, Ordering::SeqCst) % 251).unwrap_or(0));
        into.len().saturating_mul(2)
    }
}

impl wcontainers_volatile_bytes::VolatileBytesMut for RecordedBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, _offset: u64, _bytes: [u8; LENGTH]) -> bool {
        never_asked("Mapped's VolatileBytesMut::write_array_at")
    }

    fn write_at(&mut self, _offset: u64, bytes: &[u8]) -> usize {
        lie(Site::Mapped, "Mapped::write_at");
        bytes.len().saturating_add(9)
    }

    fn copy_from(&mut self, _offset: u64, _source: &RecordedBytes, _source_offset: u64, _length: usize) -> usize {
        never_asked("Mapped's VolatileBytesMut::copy_from")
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

    /// `count` random bytes.
    pub fn bytes(&mut self, count: usize) -> Vec<u8> {
        (0..count).map(|_| self.step().to_le_bytes()[0]).collect()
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

impl FromRng for f64 {
    fn from_rng(rng: &mut Rng) -> f64 {
        [0.0, 1.0, -1.0, f64::NAN, f64::INFINITY, 1.0e300][rng.below(6)]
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

impl Writer<'_, '_> {
    /// The kind an `<A as path::Top>::Name` names, among `scope`.
    fn kind_named(&self, top: &str, name: &str, scope: &[usize]) -> Option<usize> {
        scope.iter().copied().find(|&k| {
            let kind = &self.g.kinds[k];
            kind.name == name && self.g.apis[kind.api].top_trait.is_some_and(|t| format!("{}::{t}", alias(self.g.apis[kind.api])) == top)
        })
    }

    /// What a type of a trait signature is.
    fn shape(&self, ty: &str, scope: &[usize]) -> Shape {
        let by_ref = ty.starts_with('&');
        let bare = ty.trim_start_matches('&').trim();
        if let Some(rest) = bare.strip_prefix("<Self::Api as ").or_else(|| bare.strip_prefix("<Self as "))
            && let Some((top, name)) = rest.split_once(">::")
        {
            return self.kind_named(top, name, scope).map_or(Shape::Unmakeable, |kind| Shape::Object { kind, by_ref });
        }
        let Some((path, generics)) = bare.split_once('<') else { return Shape::Other };
        if !(generics.starts_with("'_, Self") || generics.starts_with("Self")) {
            return Shape::Other;
        }
        let api_of = |path: &str| {
            let prefix = path.rsplit_once("::").map_or("", |(prefix, _)| prefix);
            self.g.apis.iter().position(|spec| alias(spec) == prefix)
        };
        if path.ends_with("::UnknownObject") || path.ends_with("::UnknownRef") {
            let Some(api) = api_of(path) else { return Shape::Other };
            let kinds: Vec<usize> = scope.iter().copied().filter(|&k| self.g.kinds[k].api == api).collect();
            return if path.ends_with("::UnknownObject") { Shape::Unknown { path: path.to_string(), kinds } } else { Shape::Ref { path: path.to_string(), kinds } };
        }
        if path.ends_with("Ref") {
            let kinds: Vec<usize> = self.g.kinds_deriving(&self.enum_interface(path)).into_iter().filter(|k| scope.contains(k)).collect();
            return Shape::Ref { path: path.to_string(), kinds };
        }
        Shape::Other
    }

    /// The expression of one argument, with the lines that bind what it needs (each of which leaves the call with
    /// `skip` when an object is missing); none when the driver cannot make it.
    #[allow(clippy::too_many_arguments, reason = "the argument's own parts")]
    fn argument(&self, name: &str, ty: &str, scope: &[usize], codecs: &Codecs, prelude: &mut String, counter: &mut usize, skip: &str, riid: Option<&str>, shaping: Shaping) -> Option<String> {
        let t = ty.trim();
        if riid.is_some() && t.ends_with("Guid") {
            return riid.map(|iid| format!("&{iid}"));
        }
        // Optional bytes not given, where the shaping says so.
        if !shaping.bytes_given && t.starts_with("Option<") && t.contains("VolatileBytes") {
            // (Of the driver's own bytes' type, which the implementation's type parameter cannot be inferred without.)
            return Some(if t.contains("VolatileBytesMut") { "None::<&mut LyingBytes>" } else { "None::<&LyingBytes>" }.to_string());
        }
        if t.contains("VolatileBytesMut") {
            // Bytes written are each the argument's own: two of one call cannot share one value lent mutably.
            *counter += 1;
            let var = format!("lent{counter}");
            let _ = writeln!(prelude, "        let mut {var} = bytes();");
            return Some(if t.starts_with("Option<") { format!("Some(&mut {var})") } else { format!("&mut {var}") });
        }
        if t.contains("VolatileBytes") {
            if !prelude.contains("let lying = bytes();") {
                prelude.push_str("        let lying = bytes();\n");
            }
            return Some(if t.starts_with("Option<") { "Some(&lying)".to_string() } else { "&lying".to_string() });
        }
        if let Some(inner) = t.strip_prefix("Option<").and_then(|rest| rest.strip_suffix('>')) {
            // An optional list the glue counts, listed: given, of the shaping's entries.
            if shaping.listed && slice_element(inner).is_some() {
                return self.argument(name, inner, scope, codecs, prelude, counter, skip, None, shaping).map(|list| format!("Some({list})"));
            }
            return Some("None".to_string());
        }
        // A fixed array is its element's default; a slice is empty.
        if (t.starts_with("&[") || t.starts_with('[')) && t.contains(';') {
            return Some(if t.starts_with('&') { "&Default::default()" } else { "Default::default()" }.to_string());
        }
        if let Some(element) = slice_element(t) {
            if shaping.entries == 0 {
                return Some("&[]".to_string());
            }
            // `entries` entries, each the element's own argument; of optional entries, the even ones given and the odd
            // ones none (`Shaping::held`).
            let inner = element.strip_prefix("Option<").and_then(|rest| rest.strip_suffix('>'));
            let entries: Option<Vec<String>> = (0..shaping.entries)
                .map(|at| match inner {
                    Some(_) if at % 2 == 1 => Some("None".to_string()),
                    Some(given) => self.argument(name, given, scope, codecs, prelude, counter, skip, None, Shaping::BASE).map(|entry| format!("Some({entry})")),
                    None => self.argument(name, element, scope, codecs, prelude, counter, skip, None, Shaping::BASE),
                })
                .collect();
            return Some(format!("&[{}]", entries?.join(", ")));
        }
        if t == "&str" {
            return Some("\"\"".to_string());
        }
        if t == "&CStr" || t.ends_with("::CStr") && t.starts_with('&') {
            return Some("c\"\"".to_string());
        }
        match self.shape(t, scope) {
            Shape::Object { kind, by_ref } => {
                *counter += 1;
                let var = format!("v{counter}");
                if skip == "None" {
                    let _ = writeln!(prelude, "        let {var} = o.k{kind}.as_ref()?;");
                } else {
                    let _ = writeln!(prelude, "        let Some({var}) = o.k{kind}.as_ref() else {{ return {skip}; }};");
                }
                return Some(if by_ref { var } else { format!("{var}.clone()") });
            }
            Shape::Ref { path, kinds } => {
                if kinds.is_empty() {
                    return None;
                }
                *counter += 1;
                let var = format!("v{counter}");
                let arms: Vec<String> = kinds.iter().map(|&k| format!("if let Some(x) = o.k{k}.as_ref() {{ Some({path}::{}(x)) }}", self.g.kinds[k].name)).collect();
                if skip == "None" {
                    let _ = writeln!(prelude, "        let {var} = ({} else {{ None }})?;", arms.join(" else "));
                } else {
                    let _ = writeln!(prelude, "        let Some({var}) = ({} else {{ None }}) else {{ return {skip}; }};", arms.join(" else "));
                }
                return Some(var);
            }
            Shape::Unknown { .. } | Shape::Unmakeable => return None,
            Shape::Other => {}
        }
        let bare = t.trim_start_matches('&').trim();
        let reference = if t.starts_with('&') { "&" } else { "" };
        if bare.contains("::structures::") {
            if bare.ends_with("::Guid") || codecs.defaults.contains(bare) {
                return Some(format!("{reference}Default::default()"));
            }
            let (module, ident, size) = codecs.decoders.get(bare)?;
            return Some(format!("{reference}{module}::decode_{ident}(&[u8::MIN; {size}])"));
        }
        if bare.contains("Foreign") || bare.contains("impl ") || bare.contains("dyn ") {
            return None;
        }
        let _ = name;
        Some(format!("{reference}Default::default()"))
    }

    /// The expression of one random argument, with the lines that bind what it needs (each leaving the call with `false`
    /// when an object is missing); none when the fuzzer cannot make it. Slices of one call share the length `count`.
    fn argument_random(&self, ty: &str, scope: &[usize], codecs: &Codecs, prelude: &mut String, counter: &mut usize) -> Option<String> {
        let t = ty.trim();
        if t.contains("VolatileBytes") {
            *counter += 1;
            let var = format!("b{counter}");
            // Bytes written are lent mutably, bytes read shared.
            let (binding, lent) = if t.contains("VolatileBytesMut") { ("let mut", "&mut ") } else { ("let", "&") };
            let _ = writeln!(prelude, "        {binding} {var} = random_bytes(r);");
            return Some(if t.starts_with("Option<") { format!("if r.coin() {{ Some({lent}{var}) }} else {{ None }}") } else { format!("{lent}{var}") });
        }
        if let Some(inner) = t.strip_prefix("Option<").and_then(|rest| rest.strip_suffix('>')) {
            let inner = inner.trim();
            if let Shape::Object { kind, by_ref: true } = self.shape(inner, scope) {
                return Some(format!("o.k{kind}.as_ref().filter(|_| r.coin())"));
            }
            let mut inner_prelude = String::new();
            let expr = self.argument_random(inner, scope, codecs, &mut inner_prelude, counter)?;
            if inner_prelude.contains("return false") {
                return Some("None".to_string());
            }
            prelude.push_str(&inner_prelude);
            *counter += 1;
            let var = format!("v{counter}");
            let _ = writeln!(prelude, "        let {var} = if r.coin() {{ Some({expr}) }} else {{ None }};");
            return Some(var);
        }
        if t.contains(';') && (t.starts_with("&[") || t.starts_with('[')) {
            return Some(if t.starts_with('&') { "&Default::default()" } else { "Default::default()" }.to_string());
        }
        if let Some(element) = t.strip_prefix("&[").or_else(|| t.strip_prefix("&'_ [")).and_then(|rest| rest.strip_suffix(']')) {
            let element = element.trim();
            let value = if let Some(object) = element.strip_prefix("Option<").and_then(|rest| rest.strip_suffix('>')) {
                match self.shape(object.trim(), scope) {
                    Shape::Object { kind, by_ref: true } => format!("o.k{kind}.as_ref().filter(|_| r.coin())"),
                    _ => return Some("&[]".to_string()),
                }
            } else {
                let mut element_prelude = String::new();
                let expr = self.argument_random(element, scope, codecs, &mut element_prelude, counter)?;
                if !element_prelude.is_empty() || expr.starts_with('&') {
                    return Some("&[]".to_string());
                }
                expr
            };
            *counter += 1;
            let var = format!("s{counter}");
            let _ = writeln!(prelude, "        let {var}: Vec<_> = (0..count).map(|_| {value}).collect();");
            return Some(format!("{var}.as_slice()"));
        }
        if t == "&str" {
            return Some("\"\"".to_string());
        }
        if t == "&CStr" || t.ends_with("::CStr") && t.starts_with('&') {
            return Some("c\"\"".to_string());
        }
        match self.shape(t, scope) {
            Shape::Object { kind, by_ref } => {
                *counter += 1;
                let var = format!("v{counter}");
                let _ = writeln!(prelude, "        let Some({var}) = o.k{kind}.as_ref() else {{ return false; }};");
                return Some(if by_ref { var } else { format!("{var}.clone()") });
            }
            Shape::Ref { path, kinds } => {
                if kinds.is_empty() {
                    return None;
                }
                *counter += 1;
                let var = format!("v{counter}");
                let pushes: String = kinds.iter().map(|&k| format!(" if let Some(x) = o.k{k}.as_ref() {{ choices.push({path}::{}(x)); }}", self.g.kinds[k].name)).collect();
                let _ = writeln!(prelude, "        let {var} = {{ let mut choices = Vec::new();{pushes} if choices.is_empty() {{ return false; }} let at = r.below(choices.len()); choices.swap_remove(at) }};");
                return Some(var);
            }
            Shape::Unknown { .. } | Shape::Unmakeable => return None,
            Shape::Other => {}
        }
        let bare = t.trim_start_matches('&').trim();
        let reference = if t.starts_with('&') { "&" } else { "" };
        if bare.contains("::structures::") {
            if bare.ends_with("::Guid") || codecs.defaults.contains(bare) {
                return Some(format!("{reference}Default::default()"));
            }
            let (module, ident, size) = codecs.decoders.get(bare)?;
            return Some(format!("{reference}{module}::decode_{ident}(&r.bytes({size}))"));
        }
        if bare.contains("::enumerations::") {
            return Some(format!("{reference}{bare}(r.value())"));
        }
        if ["u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize", "bool", "f32", "f64"].contains(&bare) {
            return Some(format!("{reference}r.value::<{bare}>()"));
        }
        if bare.contains("Foreign") || bare.contains("impl ") || bare.contains("dyn ") {
            return None;
        }
        Some(format!("{reference}Default::default()"))
    }

    /// The kinds in the driver's reach from API `api`: its own and those of the APIs it extends.
    fn driver_scope(&self, api: usize) -> Vec<usize> {
        let spec = self.g.apis[api];
        let apis: BTreeSet<usize> = std::iter::once(api).chain(spec.supertraits.iter().filter_map(|folder| self.g.apis.iter().position(|a| a.folder == *folder))).collect();
        (0..self.g.kinds.len()).filter(|k| apis.contains(&self.g.kinds[*k].api)).collect()
    }

    /// Every method the calling glue carries on a kind's objects: the interface it is of, its trait path, its slot and
    /// the API its signature is rendered for.
    fn kind_methods(&self, kind: usize) -> Vec<(crate::emit::Key, String, usize, &crate::metadata::Method, Option<super::Glued>)> {
        let g = self.g;
        let k = &g.kinds[kind];
        let spec = g.apis[k.api];
        let mut out = Vec::new();
        let mut traits: Vec<crate::emit::Key> = Vec::new();
        for newest in &k.newest {
            for base in g.bases_of(newest) {
                if g.interface_api.contains_key(&base) && !traits.contains(&base) {
                    traits.push(base);
                }
            }
        }
        let saved = self.current.replace(k.api);
        for interface_key in &traits {
            for slot in self.slots(interface_key).into_iter().filter(|slot| slot.interface == *interface_key && g.read.interfaces[interface_key].methods.iter().any(|m| m.name == slot.method.name)) {
                out.push((interface_key.clone(), self.trait_path(interface_key), k.api, slot.method, slot.glued));
            }
        }
        let faces: Vec<crate::emit::Key> = spec
            .faces_of(&k.root.1)
            .into_iter()
            .filter_map(|face| g.interface_api.keys().find(|key| key.1 == *face).cloned())
            .collect();
        for face in &faces {
            let face_api = g.interface_api[face];
            for interface_key in self.chain(face) {
                if traits.contains(&interface_key) {
                    continue;
                }
                traits.push(interface_key.clone());
                self.current.set(face_api);
                for slot in self.slots(face).into_iter().filter(|slot| slot.interface == interface_key && g.read.interfaces[&interface_key].methods.iter().any(|m| m.name == slot.method.name)) {
                    out.push((interface_key.clone(), self.trait_path(&interface_key), face_api, slot.method, slot.glued));
                }
            }
        }
        self.current.set(saved);
        out
    }

    /// One call of the driver or a maker: the lines that bind its receiver (`this`, of kind `bind`) and arguments, and
    /// the call; none when an argument cannot be made.
    #[allow(clippy::too_many_arguments, reason = "the call's own parts")]
    fn driven_call(&self, bind: Option<usize>, receiver_type: &str, trait_path: &str, rust_name: &str, inputs: &[(String, String)], scope: &[usize], codecs: &Codecs, skip: &str, riid: Option<(&str, &str)>) -> Option<(String, String)> {
        self.driven_call_shaped(bind, receiver_type, trait_path, rust_name, inputs, scope, codecs, skip, riid, Shaping::BASE, &[])
    }

    /// `driven_call`, with every list of `shaping.entries` entries and optional bytes given or not as it says.
    #[allow(clippy::too_many_arguments, reason = "the call's own parts")]
    fn driven_call_shaped(&self, bind: Option<usize>, receiver_type: &str, trait_path: &str, rust_name: &str, inputs: &[(String, String)], scope: &[usize], codecs: &Codecs, skip: &str, riid: Option<(&str, &str)>, shaping: Shaping, counted: &[String]) -> Option<(String, String)> {
        let mut prelude = String::new();
        let receiver = match bind {
            Some(kind) => {
                if skip == "None" {
                    let _ = writeln!(prelude, "        let this = o.k{kind}.as_ref()?;");
                } else {
                    let _ = writeln!(prelude, "        let Some(this) = o.k{kind}.as_ref() else {{ return {skip}; }};");
                }
                "this"
            }
            None => "&o.api",
        };
        let mut counter = 0;
        let mut args = Vec::new();
        for (name, ty) in inputs {
            let iid = riid.filter(|(riid_name, _)| riid_name == name).map(|(_, iid)| iid);
            args.push(self.argument(name, ty, scope, codecs, &mut prelude, &mut counter, skip, iid, shaping.for_input(name, ty, counted))?);
        }
        // By the trait's path, the receiver's type inferred: the linter's conformance_untested_method reads a call of
        // `Trait::method(value)`, not one through a qualified self type (`<T as Trait>::method`).
        let _ = receiver_type;
        let call = format!("{trait_path}::{rust_name}({receiver}{})", args.iter().map(|a| format!(", {a}")).collect::<String>());
        Some((prelude, call))
    }

    /// One fuzzed call: the receiver bound as `driven_call` binds it, every argument random.
    #[allow(clippy::too_many_arguments, reason = "the call's own parts")]
    fn fuzzed_call(&self, bind: Option<usize>, receiver_type: &str, trait_path: &str, rust_name: &str, inputs: &[(String, String)], scope: &[usize], codecs: &Codecs) -> Option<(String, String)> {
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
        for (_, ty) in inputs {
            args.push(self.argument_random(ty, scope, codecs, &mut prelude, &mut counter)?);
        }
        let call = format!("<{receiver_type} as {trait_path}>::{rust_name}({receiver}{})", args.iter().map(|a| format!(", {a}")).collect::<String>());
        Some((prelude, call))
    }

    /// The makers of one method: what it hands out (an object, objects of a tuple, or an interface by id, one maker per
    /// kind it can name).
    #[allow(clippy::too_many_arguments, reason = "the method's own parts")]
    fn makers_of(&self, place: &str, bind: Option<usize>, receiver_type: &str, trait_path: &str, rust_name: &str, inputs: &[(String, String)], result: &str, glued: &super::Glued, scope: &[usize], codecs: &Codecs) -> Vec<Maker> {
        let g = self.g;
        let fallible = result.starts_with("Result<");
        let inner = if fallible { result["Result<".len()..].rsplit_once(',').map_or(result, |(value, _)| value).trim() } else { result.trim() };
        let parts: Vec<String> = if inner.starts_with('(') && inner.ends_with(')') { split_top(&inner[1..inner.len() - 1]) } else { vec![inner.to_string()] };
        let mut makers = Vec::new();
        let mut stores: Vec<(usize, String)> = Vec::new();
        let mut unknown: Option<(String, Vec<usize>)> = None;
        for (position, part) in parts.iter().enumerate() {
            match self.shape(part, scope) {
                Shape::Object { kind, .. } => stores.push((kind, format!("p{position}"))),
                Shape::Unknown { path, kinds } if parts.len() == 1 => unknown = Some((path, kinds)),
                _ => {}
            }
        }
        let pattern = if parts.len() > 1 { format!("({})", (0..parts.len()).map(|p| format!("p{p}")).collect::<Vec<_>>().join(", ")) } else { "p0".to_string() };
        if !stores.is_empty()
            && let Some((prelude, call)) = self.driven_call(bind, receiver_type, trait_path, rust_name, inputs, scope, codecs, "None", None)
        {
            makers.push(Maker { place: place.to_string(), prelude, call, fallible, pattern, stores });
        }
        let riid = glued.parts.iter().find_map(|(_, part)| match part {
            Part::InterfaceOut { riid } => Some(glued.parts[*riid].0.clone()),
            _ => None,
        });
        if let (Some((path, kinds)), Some(riid)) = (unknown, riid) {
            for kind in kinds {
                let Some(iid) = g.kinds[kind].newest.first().map(|newest| self.iid(newest)) else { continue };
                if let Some((prelude, call)) = self.driven_call(bind, receiver_type, trait_path, rust_name, inputs, scope, codecs, "None", Some((&riid, &iid))) {
                    let pattern = format!("{path}::{}(p0)", g.kinds[kind].name);
                    makers.push(Maker { place: format!("{place} for {}", g.kinds[kind].name), prelude, call, fallible, pattern, stores: vec![(kind, "p0".to_string())] });
                }
            }
        }
        makers
    }

    /// The driver of API `api`'s hostile crate: the objects it can make, the makers, and a call of every method.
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
        let _ = writeln!(text, "}}\n\nimpl Objects {{\n    /// No object yet, and the API served by the serving glue over the hostile implementation.\n    pub fn new() -> Objects {{\n        Objects {{\n            api: {}::served(HostileLibrary),", direct_alias(spec.folder));
        for &k in &scope {
            let _ = writeln!(text, "            k{k}: None,");
        }
        let held: Vec<String> = scope.iter().map(|k| format!("self.k{k}.is_some()")).collect();
        let _ = writeln!(text, "        }}\n    }}\n\n    /// How many kinds have an object.\n    pub fn kinds_held(&self) -> usize {{\n        [{}].iter().filter(|held| **held).count()\n    }}\n}}\n", held.join(", "));
        let _ = writeln!(text, "impl Default for Objects {{\n    fn default() -> Objects {{\n        Objects::new()\n    }}\n}}\n");
        // The API's own kinds by name, so that a test can take one and give one it made with a valid description.
        let _ = writeln!(text, "impl Objects {{");
        for &k in scope.iter().filter(|&&k| g.kinds[k].api == api) {
            let name = snake(&g.kinds[k].name);
            let _ = writeln!(text, "    /// The `{}` held, if any.\n    pub fn {name}(&self) -> Option<&{}> {{\n        self.k{k}.as_ref()\n    }}\n", g.kinds[k].name, system(k));
            let _ = writeln!(text, "    /// Holds a `{}`, in place of any held.\n    pub fn put_{name}(&mut self, value: {}) {{\n        self.k{k} = Some(value);\n    }}\n", g.kinds[k].name, system(k));
        }
        let _ = writeln!(text, "}}\n");
        // Each call: its place, the lines binding its arguments, the call, whether it answers a `Result`, and the `reached`
        // of the hostile crate whose implementation it reaches (the crate of its object's kind).
        let mut calls: Vec<(String, String, String, bool, String, Option<(String, bool)>)> = Vec::new();
        let reached_of = |k: Option<usize>| match k.map(|k| g.kinds[k].api).filter(|&of| of != api) {
            Some(other) => format!("{}::reached", hostile_alias(g.apis[other].folder)),
            None => "reached".to_string(),
        };
        let mut fuzzed: Vec<(String, String, String)> = Vec::new();
        let mut makers: Vec<Maker> = Vec::new();
        // Every optional list the glue counts, as `place input`: each must reach the implementation none and given.
        let mut optional_lists: BTreeSet<String> = BTreeSet::new();
        let optional_of = |place: &str, inputs: &[(String, String)], counted: &[String]| -> Vec<String> {
            inputs.iter().filter(|(name, ty)| matches!(input_shape(name, ty, counted), Some(InputShape::OptionalList { .. }))).map(|(name, _)| format!("{place} {name}")).collect()
        };
        for &k in &scope {
            for (interface_key, trait_path, sig_api, method, glued) in self.kind_methods(k) {
                let place = format!("{}::{}", interface_key.1, method.name);
                let Some(glued) = glued else { continue };
                if matches!(g.treatment(&place), Some(crate::emit::kinds::Treatment::Refused(_))) {
                    continue;
                }
                let saved = self.current.replace(sig_api);
                let (inputs, result) = self.trait_signature(method, sig_api, "Self::Api", &place);
                self.current.set(saved);
                let rust_name = Self::method_name(method);
                let counted = counted_lists(Some(&glued));
                optional_lists.extend(optional_of(&place, &inputs, &counted));
                for shaping in Shaping::of(&inputs, &counted) {
                    if let Some((prelude, call)) = self.driven_call_shaped(Some(k), &system(k), &trait_path, &rust_name, &inputs, &scope, codecs, "false", None, shaping, &counted) {
                        calls.push((format!("{place} on {}", g.kinds[k].name), prelude, call, result.starts_with("Result<"), reached_of(Some(k)), shaping.expected(&inputs, &counted).map(|expected| (expected, shaping.is_base()))));
                    }
                }
                if let Some((prelude, call)) = self.fuzzed_call(Some(k), &system(k), &trait_path, &rust_name, &inputs, &scope, codecs) {
                    fuzzed.push((format!("{place} on {}", g.kinds[k].name), prelude, call));
                }
                makers.extend(self.makers_of(&place, Some(k), &system(k), &trait_path, &rust_name, &inputs, &result, &glued, &scope, codecs));
            }
        }
        for function in self.exported(api) {
            let rust_name = crate::names::escaped(snake(crate::names::strip_first(&function.name, spec.function_prefixes)));
            let mut renamed = function.clone();
            renamed.name = crate::names::strip_first(&function.name, spec.function_prefixes).to_string();
            let Ok(glued) = self.glue_of(function, &function.name) else { continue };
            if matches!(g.treatment(&function.name), Some(crate::emit::kinds::Treatment::Refused(_))) {
                continue;
            }
            let (inputs, result) = self.trait_signature(&renamed, api, "Self", &function.name);
            let counted = counted_lists(Some(&glued));
            optional_lists.extend(optional_of(&function.name, &inputs, &counted));
            for shaping in Shaping::of(&inputs, &counted) {
                if let Some((prelude, call)) = self.driven_call_shaped(None, "Api", &top_trait, &rust_name, &inputs, &scope, codecs, "false", None, shaping, &counted) {
                    calls.push((function.name.clone(), prelude, call, result.starts_with("Result<"), reached_of(None), shaping.expected(&inputs, &counted).map(|expected| (expected, shaping.is_base()))));
                }
            }
            if let Some((prelude, call)) = self.fuzzed_call(None, "Api", &top_trait, &rust_name, &inputs, &scope, codecs) {
                fuzzed.push((function.name.clone(), prelude, call));
            }
            makers.extend(self.makers_of(&function.name, None, "Api", &top_trait, &rust_name, &inputs, &result, &glued, &scope, codecs));
        }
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
        let _ = writeln!(text, "        if o.kinds_held() == before {{\n            break;\n        }}\n    }}\n    o.kinds_held()\n}}\n");
        let _ = writeln!(text, "/// Calls every method the calling glue carries on every object held, and the library's exports, each with arguments of\n/// defaults and `bytes()` for every caller's bytes; returns what was called.\npub fn drive(o: &Objects, bytes: &dyn Fn() -> LyingBytes) -> Driven {{\n    drive_where(o, bytes, &|_| true)\n}}\n");
        let _ = writeln!(text, "/// `drive`, of the methods of the interfaces (or the exports) `wanted` names only.\npub fn drive_where(o: &Objects, bytes: &dyn Fn() -> LyingBytes, wanted: &dyn Fn(&str) -> bool) -> Driven {{\n    let mut driven = Driven::default();");
        let mut interface_names: BTreeSet<String> = BTreeSet::new();
        for (place, prelude, call, answers_result, reached_fn, expected) in &calls {
            let interface = place.split("::").next().unwrap_or(place).split(' ').next().unwrap_or(place);
            interface_names.insert(interface.to_string());
            // The caller's bytes out of the call (`argument` binds each as `lent<n>`), each checked after it.
            let method_place = place.split(' ').next().unwrap_or(place);
            let lent: Vec<String> = prelude.lines().filter_map(|line| line.trim().strip_prefix("let mut ")?.split(' ').next().filter(|var| var.starts_with("lent")).map(str::to_string)).collect();
            let (mut before, mut after) = if lent.is_empty() {
                (String::new(), String::new())
            } else {
                // A method answering no `Result` succeeds always.
                let succeeded = if *answers_result { "answer.is_ok()" } else { "true" };
                let checks: String = lent.iter().map(|var| format!("        out_check(&{var}, \"{method_place}\", {reached_fn}(\"{method_place}\") > reached_before, {succeeded});\n")).collect();
                (format!("        let reached_before = {reached_fn}(\"{method_place}\");\n"), checks)
            };
            // The lists and optional bytes the implementation received, as passed (the crate that reached notes them).
            if let Some((expected, base)) = expected {
                if before.is_empty() {
                    before = format!("        let reached_before = {reached_fn}(\"{method_place}\");\n");
                }
                let received_fn = reached_fn.replace("reached", "last_received");
                let _ = writeln!(after, "        in_check(\"{method_place}\", {base}, {reached_fn}(\"{method_place}\") > reached_before, {received_fn}(\"{method_place}\"), {expected:?});");
            }
            let answered = if lent.is_empty() { "let _" } else { "let answer" };
            let _ = writeln!(text, "    // {place}\n    if wanted({}) {{\n        driven.attempt(|| {{\n{prelude}{before}        {answered} = {call};\n{after}        true\n        }});\n    }}", crate::names::snake_case(interface).to_ascii_uppercase());
        }
        let _ = writeln!(text, "    driven\n}}\n");
        for interface in &interface_names {
            let _ = writeln!(text, "/// The interface (or export) `{interface}`, by its name in the header.\nconst {}: &str = \"{interface}\";", crate::names::snake_case(interface).to_ascii_uppercase());
        }
        // The effects judgments of the APIs in reach (src/api.rs), and the methods the rows keep from the system.
        let in_reach: BTreeSet<usize> = scope.iter().map(|&k| g.kinds[k].api).chain(std::iter::once(api)).collect();
        let mut groups: Vec<String> = Vec::new();
        for &a in &in_reach {
            for effects in g.apis[a].effects {
                let listed: Vec<String> = effects.interfaces.iter().map(|name| format!("\"{name}\"")).collect();
                groups.push(format!("    (&[{}], \"{}\"),", listed.join(", "), effects.why.replace('"', "'")));
            }
        }
        let _ = writeln!(text, "/// Each effects judgment of the APIs in reach (src/api.rs `effects`): the interfaces (or exports) judged together, and\n/// the judgment.\npub const EFFECTS: &[(&[&str], &str)] = &[\n{}\n];\n", groups.join("\n"));
        let mut never: Vec<String> = Vec::new();
        for &a in &in_reach {
            for pin in g.apis[a].pins {
                if matches!(pin.hold, crate::api::Hold::NotCalled { .. }) && !never.contains(&pin.method.to_string()) {
                    never.push(pin.method.to_string());
                }
            }
        }
        let optional_listed: Vec<String> = optional_lists.iter().map(|list| format!("    \"{list}\",")).collect();
        let _ = writeln!(text, "/// Every optional list the glue counts (`Option<&[T]>`), as `place input`: the honest drive passes each none, and given\n/// with none, one and two entries.\npub const OPTIONAL_LISTS: &[&str] = &[\n{}\n];\n", optional_listed.join("\n"));
        let never_listed: Vec<String> = never.iter().map(|place| format!("    \"{place}\",")).collect();
        let _ = writeln!(text, "/// The methods the rows keep from the system (never called): none reaches an implementation.\npub const NEVER_REACHED: &[&str] = &[\n{}\n];\n", never_listed.join("\n"));
        // The fuzzer: each method a function of random arguments, picked at random; objects dropped and made again.
        for (index, (place, prelude, call)) in fuzzed.iter().enumerate() {
            let _ = writeln!(text, "/// {place}, of random arguments.\nfn fuzz_{index}(o: &Objects, r: &mut Rng) -> bool {{\n{prelude}        let _ = {call};\n        true\n}}\n");
        }
        // Kinds a maker of the library's exports makes are kept: zeros make none of them again.
        let kept: BTreeSet<usize> = makers.iter().filter(|maker| !maker.prelude.contains("let this")).flat_map(|maker| maker.stores.iter().map(|(k, _)| *k)).collect();
        let _ = writeln!(text, "/// Drops each object but those the library's exports made, one time in `one_in`.\nfn drop_some(o: &mut Objects, r: &mut Rng, one_in: usize) {{");
        for &k in scope.iter().filter(|k| !kept.contains(k)) {
            let _ = writeln!(text, "    if r.below(one_in) == 0 {{\n        o.k{k} = None;\n    }}");
        }
        let _ = writeln!(text, "}}\n");
        let listed: Vec<String> = (0..fuzzed.len()).map(|index| format!("fuzz_{index}")).collect();
        let _ = writeln!(text, "/// Every method's fuzzer, picked from at random.\nconst FUZZERS: [fn(&Objects, &mut Rng) -> bool; {}] = [{}];\n", fuzzed.len(), listed.join(", "));
        let _ = writeln!(text, "/// Calls `calls` methods picked at random, each of random arguments; every `REMAKE_EVERY` calls drops some objects and\n/// makes them again (`reseed` gives those of valid descriptions the makers cannot make). A call that panics back (the caller's own lie) is counted.\npub fn fuzz(o: &mut Objects, r: &mut Rng, calls: u64, reseed: &dyn Fn(&mut Objects)) -> Fuzzed {{\n    let mut fuzzed = Fuzzed::default();\n    for n in 1..=calls {{\n        if n % REMAKE_EVERY == 0 {{\n            drop_some(o, r, DROP_ONE_IN);\n            make_all(o);\n            reseed(o);\n            make_all(o);\n            fuzzed.remade += 1;\n        }}\n        let objects = &*o;\n        if let Some(fuzzer) = FUZZERS.get(r.below(FUZZERS.len())) {{\n            fuzzed.driven.attempt(|| fuzzer(objects, r));\n        }}\n    }}\n    fuzzed\n}}");
        let _ = writeln!(text, "\n/// How many fuzzed calls between two drops and remakes of objects.\nconst REMAKE_EVERY: u64 = 4096;\n\n/// One object in this many is dropped at a remake.\nconst DROP_ONE_IN: usize = 4;");
        (text, calls.len(), makers.len())
    }
}

/// How a driven call shapes its lists and optional bytes: every list (`&[T]`) of `entries` entries, every optional list
/// the glue counts (`Option<&[T]>`) none or, where `listed`, of `entries` entries too, and optional bytes given or not.
/// A list of optional entries (objects) gives its even entries and leaves its odd ones none (`o-`). The driver's base
/// call passes empty lists, no optional lists, and gives every optional bytes.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Shaping {
    entries: usize,
    listed: bool,
    bytes_given: bool,
}

impl Shaping {
    const BASE: Shaping = Shaping { entries: 0, listed: false, bytes_given: true };

    /// The shapes a method of `inputs` is driven with: the base; every optional list given with no entry; lists of one
    /// and of two entries where it takes a list the glue counts (`counted`), optional ones given; no optional bytes
    /// where it takes some.
    fn of(inputs: &[(String, String)], counted: &[String]) -> Vec<Shaping> {
        let shapes: Vec<InputShape> = inputs.iter().filter_map(|(name, ty)| input_shape(name, ty, counted)).collect();
        let optional = shapes.iter().any(|shape| matches!(shape, InputShape::OptionalList { .. }));
        let any_list = optional || shapes.iter().any(|shape| matches!(shape, InputShape::List { .. }));
        let mut shapings = vec![Shaping::BASE];
        if optional {
            shapings.push(Shaping { entries: 0, listed: true, bytes_given: true });
        }
        if any_list {
            shapings.extend([1, 2].map(|entries| Shaping { entries, listed: true, bytes_given: true }));
        }
        if shapes.contains(&InputShape::OptionalBytes) {
            shapings.push(Shaping { entries: 0, listed: false, bytes_given: false });
        }
        shapings
    }

    /// Whether this is the base shaping.
    fn is_base(self) -> bool {
        self == Shaping::BASE
    }

    /// The entries of a list of optional entries shaped so: `o` for each given (the even ones), `-` for each none.
    fn held(self) -> String {
        (0..self.entries).map(|at| if at % 2 == 0 { 'o' } else { '-' }).collect()
    }

    /// The shape the hostile implementation must note (`received`) for a call of `inputs` shaped so (`counted` as `of`
    /// takes it); none when no input has a shape.
    fn expected(self, inputs: &[(String, String)], counted: &[String]) -> Option<String> {
        let shown: Vec<String> = inputs
            .iter()
            .filter_map(|(name, ty)| {
                input_shape(name, ty, counted).map(|shape| match shape {
                    InputShape::List { held: false } => format!("{name}.len={}", self.entries),
                    InputShape::List { held: true } => format!("{name}.held={}", self.held()),
                    InputShape::OptionalList { held: false } if !self.listed => format!("{name}.len=None"),
                    InputShape::OptionalList { held: true } if !self.listed => format!("{name}.held=None"),
                    InputShape::OptionalList { held: false } => format!("{name}.len=Some({})", self.entries),
                    InputShape::OptionalList { held: true } => format!("{name}.held=Some({:?})", self.held()),
                    InputShape::OptionalBytes => format!("{name}.given={}", self.bytes_given),
                })
            })
            .collect();
        (!shown.is_empty()).then(|| shown.join(" "))
    }

    /// This shaping for input `name` of type `ty`: an optional input the glue does not count as a list is never listed.
    fn for_input(self, name: &str, ty: &str, counted: &[String]) -> Shaping {
        let listed = self.listed && matches!(input_shape(name, ty, counted), Some(InputShape::OptionalList { .. }));
        Shaping { listed, ..self }
    }
}

/// One maker: the method, the lines binding its arguments, the call, whether it answers a `Result`, the pattern its
/// answer is matched with, and where each object goes.
struct Maker {
    place: String,
    prelude: String,
    call: String,
    fallible: bool,
    pattern: String,
    stores: Vec<(usize, String)>,
}

/// Splits a tuple's types at their top-level commas.
fn split_top(list: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0_i32, 0);
    for (at, ch) in list.char_indices() {
        match ch {
            '(' | '<' | '[' => depth += 1,
            ')' | '>' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(list[start..at].trim().to_string());
                start = at + 1;
            }
            _ => {}
        }
    }
    if !list[start..].trim().is_empty() {
        parts.push(list[start..].trim().to_string());
    }
    parts
}

/// The decoders of the structures each direct crate of the set writes, by the structure's path, and the structures
/// that derive `Default`.
pub(super) struct Codecs {
    decoders: BTreeMap<String, (String, String, u64)>,
    defaults: BTreeSet<String>,
    /// The data modules the hostile crate includes: module name and path from the crate.
    modules: Vec<(String, String)>,
}

/// Sets the writer's structure values from the set's crates (a decoder of zero bytes, or `Default`), and returns the
/// data modules they name: module name and path from an implementation's crate.
pub(super) fn struct_values(writer: &Writer<'_, '_>, crates: &Path, api: usize) -> Vec<(String, String)> {
    let codecs = codecs(writer, crates, api);
    let mut values = writer.struct_values.borrow_mut();
    values.clear();
    for path in &codecs.defaults {
        values.insert(path.clone(), "Default::default()".to_string());
    }
    for (path, (module, ident, size)) in &codecs.decoders {
        values.entry(path.clone()).or_insert_with(|| format!("{module}::decode_{ident}(&[u8::MIN; {size}])"));
    }
    codecs.modules
}

/// Reads the decoders and `Default` structures the set's crates were written with.
fn codecs(writer: &Writer<'_, '_>, crates: &Path, api: usize) -> Codecs {
    let g = writer.g;
    let mut decoders = BTreeMap::new();
    let mut defaults = BTreeSet::new();
    let mut modules = Vec::new();
    for spec in g.apis.iter() {
        if let Ok(text) = std::fs::read_to_string(crates.join(spec.folder).join("structures.rs")) {
            let mut derives_default = false;
            for line in text.lines() {
                if line.starts_with("#[derive(") {
                    derives_default = line.contains("Default");
                } else if let Some(rest) = line.strip_prefix("pub struct ") {
                    let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                    if derives_default {
                        defaults.insert(format!("{}::structures::{name}", alias(spec)));
                    }
                    derives_default = false;
                }
            }
        }
        let data = crates.join(spec.folder).join("implementation").join("direct").join("data.rs");
        let Ok(text) = std::fs::read_to_string(&data) else { continue };
        let module = format!("data_{}", spec.folder.replace('-', "_"));
        let from = if spec.folder == g.apis[api].folder { "../direct/data.rs".to_string() } else { format!("../../../{}/implementation/direct/data.rs", spec.folder) };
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
                let path = after.trim_end_matches('{').trim().to_string();
                if size > 0 && !path.contains('<') {
                    decoders.entry(path).or_insert_with(|| (module.clone(), ident.to_string(), size));
                    used = true;
                }
            }
        }
        if used {
            modules.push((module, from));
        }
    }
    Codecs { decoders, defaults, modules }
}

/// Writes API `api`'s hostile crate under its folder, and returns the report's line.
pub(in crate::emit) fn write_hostile(writer: &Writer<'_, '_>, api: usize, crate_folder: &Path) -> Result<String, String> {
    let g = writer.g;
    writer.current.set(api);
    let spec = g.apis[api];
    let crates = crate_folder.parent().ok_or("no crates folder")?;
    let codecs = codecs(writer, crates, api);
    let _ = struct_values(writer, crates, api);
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
    let answered = format!("/// The methods a row answers for the system, and the argument it answers with (src/api.rs).\npub const ANSWERED: &[(&str, &str)] = &[\n{}\n];\n", answered.join("\n"));
    let mut text = format!("{recorder}\n{answered}\n{driver}");
    // The recorder's names become the hostile implementation's.
    text = text.replace("Recorder", "HostileLibrary").replace("Recorded", "Hostile").replace("_recorder", "_hostile").replace("recorder", "hostile implementation");
    text = text.replacen("//! A recording implementation of", "//! The hostile implementation (src/glue_hostile.rs) of", 1);
    let mut modules = String::new();
    for (module, from) in &codecs.modules {
        let _ = writeln!(modules, "#[path = \"{from}\"]\nmod {module};");
    }
    // After the inner attributes: the data modules, and the imports of every crate named.
    let mut imports: Vec<String> = Vec::new();
    for other in g.apis.iter() {
        let named = |needle: &str| text.lines().any(|line| !line.starts_with("use ") && !line.starts_with("//") && line.contains(needle));
        if named(&format!("{}::", alias(other))) {
            imports.push(format!("use {} as {};", package(other).replace('-', "_"), alias(other)));
        }
        if named(&format!("{}::", hostile_alias(other.folder))) {
            imports.push(format!("use {}_hostile as {};", package(other).replace('-', "_"), hostile_alias(other.folder)));
        }
        if named(&format!("{}::", direct_alias(other.folder))) {
            imports.push(format!("use {}_direct as {};", package(other).replace('-', "_"), direct_alias(other.folder)));
        }
    }
    let lines: Vec<&str> = text.lines().collect();
    let at = lines.iter().position(|line| !(line.starts_with("//!") || line.starts_with("#![") || line.is_empty())).unwrap_or(lines.len());
    let mut out = lines[..at].join("\n");
    out = out.replace("#![allow(unused_variables, unused_imports, clippy::let_unit_value, clippy::unit_arg, clippy::new_without_default, reason = \"generated: every method has the same shape\")]", "#![allow(unused_variables, unused_imports, dead_code, unreachable_code, clippy::let_unit_value, clippy::unit_arg, clippy::new_without_default, clippy::redundant_closure_call, clippy::too_many_lines, clippy::unnecessary_lazy_evaluations, clippy::option_map_unit_fn, reason = \"generated: every method and call has the same shape\")]");
    let _ = write!(out, "\n{modules}\n{}\n\n{}\n", imports.join("\n"), lines[at..].join("\n"));
    let folder = crate_folder.join("implementation").join("hostile");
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
        if other.folder != spec.folder && out.contains(&format!("{}::", hostile_alias(other.folder))) {
            let _ = writeln!(manifest, "{}-hostile = {{ path = \"../../../{}/implementation/hostile\" }}", package(other), other.folder);
        }
    }
    let _ = writeln!(manifest, "wcontainers-volatile-bytes = {{ path = \"../../../volatile-bytes\" }}");
    manifest.push_str("\n[lints]\nworkspace = true\n");
    std::fs::write(folder.join("Cargo.toml"), manifest).map_err(|error| error.to_string())?;
    if spec.folder == "direct3d-11" {
        let tests = folder.join("tests");
        std::fs::create_dir_all(&tests).map_err(|error| error.to_string())?;
        std::fs::write(tests.join("lies.rs"), include_str!("../harness/hostile/lies.rs")).map_err(|error| error.to_string())?;
        std::fs::write(tests.join("effects.rs"), include_str!("../harness/hostile/effects.rs")).map_err(|error| error.to_string())?;
    }
    Ok(format!("HOSTILE {}: driver calls {calls}, makers {makers}\n", spec.folder))
}

/// The conformance suite's fixed part: what a drive counted, makers that may panic, and honest bytes for the caller's.
/// The suite's own bytes (`SuiteBytes`) under the owner's tests of every implementation of his volatile bytes.
const SUITE_BYTES_CONFORMANCE: &str = r#"
/// The caller's bytes the suite lends keep the owner's rules for every implementation of his volatile bytes.
#[cfg(test)]
mod bytes_conformance {
    wcontainers_volatile_bytes_conformance::tests!(super::bytes());
}
"#;

const SUITE_BASE: &str = r#"
/// What one drive did: methods called, skipped for want of an object or an argument, and calls that panicked.
#[derive(Clone, Copy, Debug, Default)]
struct Driven {
    called: usize,
    skipped: usize,
    panicked: usize,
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

/// Runs a maker: its object, if any (a panic is counted by the drive, not here).
fn made<T>(make: impl FnOnce() -> Option<T>) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(make)).ok().flatten()
}

/// The caller's bytes: a buffer of ours, read and written in full.
#[derive(Debug, Default)]
struct SuiteBytes(Vec<u8>);

/// How many bytes the suite lends where a method writes bytes of the caller's.
const LENT_BYTES: usize = 256;

fn bytes() -> SuiteBytes {
    SuiteBytes(vec![0; LENT_BYTES])
}


impl wcontainers_volatile_bytes::VolatileBytes for SuiteBytes {
    fn len(&self) -> u64 {
        self.0.len() as u64
    }

    /// None when any byte would lie past the end, even for no bytes past it.
    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        let fits = usize::try_from(offset).ok().and_then(|start| start.checked_add(LENGTH)).is_some_and(|end| end as u64 <= wcontainers_volatile_bytes::VolatileBytes::len(self));
        let mut bytes = [u8::MIN; LENGTH];
        (fits && self.read_at(offset, &mut bytes) == LENGTH).then_some(bytes)
    }

    fn read_at(&self, offset: u64, into: &mut [u8]) -> usize {
        let held = &self.0;
        let Some(rest) = usize::try_from(offset).ok().and_then(|start| held.get(start..)) else { return usize::MIN };
        let count = into.len().min(rest.len());
        into[..count].copy_from_slice(&rest[..count]);
        count
    }
}

impl wcontainers_volatile_bytes::VolatileBytesMut for SuiteBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> bool {
        let fits = usize::try_from(offset).ok().and_then(|start| start.checked_add(LENGTH)).is_some_and(|end| end as u64 <= wcontainers_volatile_bytes::VolatileBytes::len(self));
        fits && self.write_at(offset, &bytes) == LENGTH
    }

    fn write_at(&mut self, offset: u64, bytes: &[u8]) -> usize {
        let held = &mut self.0;
        let Some(rest) = usize::try_from(offset).ok().and_then(|start| held.get_mut(start..)) else { return usize::MIN };
        let count = bytes.len().min(rest.len());
        rest[..count].copy_from_slice(&bytes[..count]);
        count
    }

    /// Through a buffer of ours, so that a source sharing these bytes is not borrowed while they are written.
    fn copy_from(&mut self, offset: u64, source: &SuiteBytes, source_offset: u64, length: usize) -> usize {
        let room = usize::try_from(offset).ok().and_then(|start| usize::try_from(wcontainers_volatile_bytes::VolatileBytes::len(self)).ok()?.checked_sub(start)).map_or(usize::MIN, |left| left.min(length));
        let mut bytes = vec![u8::MIN; room];
        let read = wcontainers_volatile_bytes::VolatileBytes::read_at(source, source_offset, &mut bytes);
        self.write_at(offset, &bytes[..read])
    }
}

/// A method's failure is negative, as every HRESULT failure is.
fn failure_is_negative<T>(answer: Result<T, component_object_model::structures::HResult>) -> bool {
    if let Err(failure) = answer {
        assert!(failure.0 < 0, "a failure answered as {:#x}, which reads as success", failure.0);
    }
    true
}

/// An object handed out equals its clone, as COM's identity is the object's.
fn equals_its_clone<T: Clone + Eq>(object: T) -> bool {
    assert!(object.clone() == object, "an object differs from its clone");
    true
}

/// An answer the interface promises nothing more of than its type.
fn answered<T>(answer: T) -> bool {
    drop(answer);
    true
}
"#;

impl Writer<'_, '_> {
    /// The conformance suite of API `api`: generic over any implementation of its top trait, it makes an object of
    /// every kind it can and calls every method of every kind and every export on them, checking each answer as the
    /// interface promises (a failure negative, an object equal to its clone).
    fn suite(&self, api: usize, codecs: &Codecs) -> Option<String> {
        let g = self.g;
        let spec = g.apis[api];
        let top_name = spec.top_trait?;
        let top = format!("{}::{top_name}", alias(spec));
        let scope = self.driver_scope(api);
        let generic = |k: usize| {
            let kind_api = g.apis[g.kinds[k].api];
            format!("<A as {}::{}>::{}", alias(kind_api), kind_api.top_trait.unwrap_or(""), g.kinds[k].name)
        };
        let mut text = String::new();
        let _ = writeln!(text, "//! {}\n//!\n//! The conformance suite of {}, written against the traits alone (src/glue_hostile.rs): an object of every kind\n//! the implementation makes, every method of every kind and every export called on them, each answer checked as the\n//! interface promises.\n", crate::emit::HEADER, spec.folder);
        text.push_str("#![allow(unused_variables, unused_imports, dead_code, unreachable_code, clippy::let_unit_value, clippy::unit_arg, clippy::redundant_closure_call, clippy::too_many_lines, clippy::unnecessary_lazy_evaluations, clippy::option_map_unit_fn, clippy::bool_assert_comparison, clippy::eq_op, reason = \"generated: every call has the same shape\")]\n\n");
        text.push_str("@IMPORTS@\n");
        text.push_str(SUITE_BASE);
        let _ = writeln!(text, "\n/// One object of each kind the suite made, by kind.\nstruct Objects<A: {top}> {{\n    api: A,");
        for &k in &scope {
            let _ = writeln!(text, "    k{k}: Option<{}>,", generic(k));
        }
        let _ = writeln!(text, "}}\n\nimpl<A: {top}> Objects<A> {{\n    fn new(api: A) -> Objects<A> {{\n        Objects {{\n            api,");
        for &k in &scope {
            let _ = writeln!(text, "            k{k}: None,");
        }
        let held: Vec<String> = scope.iter().map(|k| format!("self.k{k}.is_some()")).collect();
        let _ = writeln!(text, "        }}\n    }}\n\n    fn kinds_held(&self) -> usize {{\n        [{}].iter().filter(|held| **held).count()\n    }}\n}}\n", if held.is_empty() { "false".to_string() } else { held.join(", ") });
        let mut calls: Vec<(String, String, String)> = Vec::new();
        let mut makers: Vec<Maker> = Vec::new();
        let check = |result: &str, call: &str, scope: &[usize]| -> String {
            if result.starts_with("Result<") {
                format!("failure_is_negative({call})")
            } else if matches!(self.shape(result, scope), Shape::Object { by_ref: false, .. }) {
                format!("equals_its_clone({call})")
            } else {
                format!("answered({call})")
            }
        };
        for &k in &scope {
            for (interface_key, trait_path, sig_api, method, glued) in self.kind_methods(k) {
                let place = format!("{}::{}", interface_key.1, method.name);
                let saved = self.current.replace(sig_api);
                let (inputs, result) = self.trait_signature(method, sig_api, "Self::Api", &place);
                self.current.set(saved);
                let rust_name = Self::method_name(method);
                if let Some((prelude, call)) = self.driven_call(Some(k), &generic(k), &trait_path, &rust_name, &inputs, &scope, codecs, "false", None) {
                    calls.push((format!("{place} on {}", g.kinds[k].name), prelude, check(&result, &call, &scope)));
                }
                if let Some(glued) = glued {
                    makers.extend(self.makers_of(&place, Some(k), &generic(k), &trait_path, &rust_name, &inputs, &result, &glued, &scope, codecs));
                }
            }
        }
        for function in self.exported(api) {
            let rust_name = crate::names::escaped(snake(crate::names::strip_first(&function.name, spec.function_prefixes)));
            let mut renamed = function.clone();
            renamed.name = crate::names::strip_first(&function.name, spec.function_prefixes).to_string();
            let (inputs, result) = self.trait_signature(&renamed, api, "Self", &function.name);
            if let Some((prelude, call)) = self.driven_call(None, "A", &top, &rust_name, &inputs, &scope, codecs, "false", None) {
                calls.push((function.name.clone(), prelude, check(&result, &call, &scope)));
            }
            if let Ok(glued) = self.glue_of(function, &function.name) {
                makers.extend(self.makers_of(&function.name, None, "A", &top, &rust_name, &inputs, &result, &glued, &scope, codecs));
            }
        }
        let _ = writeln!(text, "/// Makes an object of every kind it can, by every method that hands one out, in rounds until none is new.\nfn make_all<A: {top}>(o: &mut Objects<A>) -> usize {{\n    for _ in 0..6 {{\n        let before = o.kinds_held();");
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
        let _ = writeln!(text, "        if o.kinds_held() == before {{\n            break;\n        }}\n    }}\n    o.kinds_held()\n}}\n");
        let _ = writeln!(text, "/// Calls every method on every object held, and the exports, each answer checked.\nfn drive<A: {top}>(o: &Objects<A>) -> Driven {{\n    let mut driven = Driven::default();");
        for (place, prelude, call) in &calls {
            let _ = writeln!(text, "    // {place}\n    driven.attempt(|| {{\n{prelude}        {call}\n    }});");
        }
        let _ = writeln!(text, "    driven\n}}\n");
        let _ = writeln!(text, "/// The number of methods and exports the suite calls where it holds the objects and can make the arguments.\nconst CALLS: usize = {};\n", calls.len());
        let _ = writeln!(text, "/// Makes an object of every kind the implementation makes and calls every method of every kind and every export on\n/// them: no method panics, a failure is negative, an object handed out equals its clone.\npub fn every_method_answers<A: {top}>(api: A) {{\n    let mut o = Objects::new(api);\n    let kinds = make_all(&mut o);\n    let driven = drive(&o);\n    println!(\"SUITE {}: kinds made {{kinds}}, calls {{CALLS}}: called {{}}, skipped {{}}, panicked {{}}\", driven.called, driven.skipped, driven.panicked);\n    assert_eq!(driven.panicked, 0, \"a method panicked\");\n    assert_eq!(driven.called + driven.skipped, CALLS, \"a call was neither made nor skipped\");\n}}\n", spec.folder);
        let _ = writeln!(text, "/// Runs each suite function above as its own test on the value an implementation gives.\n#[macro_export]\nmacro_rules! tests {{\n    ($value:expr) => {{\n        #[test]\n        fn every_method_answers() {{\n            $crate::every_method_answers($value);\n        }}\n    }};\n}}");
        let mut imports: Vec<String> = Vec::new();
        for other in g.apis.iter() {
            let named = text.lines().any(|line| !line.starts_with("//") && line.contains(&format!("{}::", alias(other))));
            if named || other.folder == "component-object-model" {
                imports.push(format!("use {} as {};", package(other).replace('-', "_"), alias(other)));
            }
        }
        Some(text.replace("@IMPORTS@", &imports.join("\n")))
    }
}

/// Writes API `api`'s conformance crate, and has each of its implementations written in this set run it.
pub(in crate::emit) fn write_suite(writer: &Writer<'_, '_>, api: usize, crate_folder: &Path) -> Result<String, String> {
    let g = writer.g;
    writer.current.set(api);
    let spec = g.apis[api];
    let crates = crate_folder.parent().ok_or("no crates folder")?;
    let mut codecs = codecs(writer, crates, api);
    // The suite names no implementation: structures it cannot default are not made, and their calls skipped.
    codecs.decoders.clear();
    codecs.modules.clear();
    let Some(mut text) = writer.suite(api, &codecs) else { return Ok(String::new()) };
    writer.current.set(api);
    let folder = crate_folder.join("conformance");
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    // Last, after every item: the suite's own bytes under the owner's conformance tests.
    text.push_str(SUITE_BYTES_CONFORMANCE);
    std::fs::write(folder.join("suite.rs"), &text).map_err(|error| error.to_string())?;
    let mut manifest = format!("[package]\nname = \"{}-conformance\"\ndescription = \"The conformance suite of {}'s traits.\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"suite.rs\"\n\n[dependencies]\n", package(spec), spec.folder);
    for other in g.apis.iter() {
        if text.contains(&format!("use {} as", package(other).replace('-', "_"))) {
            let path = if other.folder == spec.folder { "..".to_string() } else { format!("../../{}", other.folder) };
            let _ = writeln!(manifest, "{} = {{ path = \"{path}\" }}", package(other));
        }
    }
    let _ = writeln!(manifest, "wcontainers-volatile-bytes = {{ path = \"../../volatile-bytes\" }}\n\n[dev-dependencies]\nwcontainers-volatile-bytes-conformance = {{ path = \"../../volatile-bytes/conformance\" }}\n\n[lints]\nworkspace = true");
    std::fs::write(folder.join("Cargo.toml"), manifest).map_err(|error| error.to_string())?;
    // Each implementation of this set runs the suite once.
    let suite_crate = format!("{}_conformance", package(spec).replace('-', "_"));
    let mut runs = Vec::new();
    for (implementation, value) in [("hostile", format!("{}_hostile::HostileLibrary", package(spec).replace('-', "_"))), ("recorder", format!("{}_recorder::Recorder", package(spec).replace('-', "_")))] {
        let place = crate_folder.join("implementation").join(implementation);
        let manifest_path = place.join("Cargo.toml");
        let Ok(mut manifest) = std::fs::read_to_string(&manifest_path) else { continue };
        if !manifest.contains("[lib]") {
            continue;
        }
        std::fs::write(place.join("conformance_run.rs"), format!("//! {}\n//!\n//! The conformance suite of {}, run on this implementation.\n\n{suite_crate}::tests!({value});\n", crate::emit::HEADER, spec.folder)).map_err(|error| error.to_string())?;
        let mut test = "\n[[test]]\nname = \"conformance_run\"\npath = \"conformance_run.rs\"\n".to_string();
        // The same suite through both glues: the calling glue over the serving glue's own exports of this implementation,
        // as if it were the system's library (every method's C form crossed twice).
        let direct_crate = format!("{}_direct", package(spec).replace('-', "_"));
        let serve_text = std::fs::read_to_string(crate_folder.join("implementation").join("direct").join("serve.rs")).unwrap_or_default();
        if serve_text.contains("pub fn served") {
            std::fs::write(place.join("conformance_through_glues.rs"), format!("//! {}\n//!\n//! The conformance suite of {}, run on this implementation through both glues (`served`).\n\n{suite_crate}::tests!({direct_crate}::served({value}));\n", crate::emit::HEADER, spec.folder)).map_err(|error| error.to_string())?;
            test.push_str("\n[[test]]\nname = \"conformance_through_glues\"\npath = \"conformance_through_glues.rs\"\n");
            if !manifest.contains(&format!("{}-direct = ", package(spec))) {
                runs.push("(no direct dependency)");
            }
            runs.push(match implementation {
                "hostile" => "hostile through both glues",
                _ => "recorder through both glues",
            });
        }
        let test = test.as_str();
        let at = manifest.find("\n[dependencies]").unwrap_or(manifest.len());
        manifest.insert_str(at, test);
        let dev = format!("{}-conformance = {{ path = \"../../conformance\" }}\n", package(spec));
        if let Some(at) = manifest.find("[dev-dependencies]\n") {
            manifest.insert_str(at + "[dev-dependencies]\n".len(), &dev);
        } else {
            let at = manifest.find("\n[lints]").unwrap_or(manifest.len());
            manifest.insert_str(at, &format!("\n[dev-dependencies]\n{dev}"));
        }
        std::fs::write(&manifest_path, manifest).map_err(|error| error.to_string())?;
        runs.push(implementation);
    }
    Ok(format!("SUITE {}: written; run by {}\n", spec.folder, if runs.is_empty() { "none".to_string() } else { runs.join(", ") }))
}
