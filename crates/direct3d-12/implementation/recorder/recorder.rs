//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! A recording implementation of direct3d-12's traits, for tests only: every call is logged by its place, with the values
//! passed by value; an object asked for is made; a structure, a bound object or a list asked for is not (E_NOTIMPL).

#![allow(
    unused_variables,
    unused_imports,
    clippy::let_unit_value,
    clippy::unit_arg,
    clippy::new_without_default,
    reason = "generated: every method has the same shape"
)]

use wcontainers_component_object_model as component_object_model;
use wcontainers_direct3d_12 as direct3d_12;
use wcontainers_direct3d_common as direct3d_common;
use wcontainers_direct3d_common_recorder as direct3d_common_recorder;
use wcontainers_directx_graphics_infrastructure as directx_graphics_infrastructure;

use core::hash::{Hash, Hasher};
use core::marker::PhantomData;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use wcontainers_component_object_model_conformance::known::KnownValues;

use wcontainers_component_object_model::constants::{E_NOINTERFACE, E_NOTIMPL};
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;

/// Every call any object of this crate received by its place, oldest first: the place, and the values passed by value.
static LOG: Mutex<BTreeMap<String, Vec<String>>> = Mutex::new(BTreeMap::new());
/// The next object's identity.
static NEXT: AtomicU64 = AtomicU64::new(1);
/// Objects alive now.
static LIVE: AtomicI64 = AtomicI64::new(0);

/// Every call as the recorder received it, oldest first: its place and each argument of plain data (`Debug`, every field), each
/// object by its kind and identity; and then the object it was called on (none for an export).
static ARGUMENTS: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

/// What the next call of a place runs first, by the place (`Interface::Method`), and what it runs: a test's code that
/// does what another thread of the caller's could do during the call (release the caller's own object).
type During = (&'static str, Box<dyn FnOnce() + Send>);
static DURING: Mutex<Vec<During>> = Mutex::new(Vec::new());

/// Runs `run` at the start of the next call of `place` (`Interface::Method`) any object of this crate receives, outside
/// every lock of the recorder's.
pub fn during_next(place: &'static str, run: impl FnOnce() + Send + 'static) {
    DURING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push((place, Box::new(run)));
}

/// Logs one call, after running what `during_next` named for its place.
fn record(call: String) {
    let due = {
        let mut during = DURING.lock().unwrap_or_else(PoisonError::into_inner);
        let at = during
            .iter()
            .position(|(place, _)| call.starts_with(place) && call[place.len()..].starts_with('('));
        at.map(|at| during.remove(at).1)
    };
    if let Some(run) = due {
        run();
    }
    let place = call.split('(').next().unwrap_or_default().to_string();
    LOG.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(place)
        .or_default()
        .push(call);
}

/// How many elements a list the C side asks how many of first (a count by pointer) holds: two, or what a test set.
static LIST_LENGTH: AtomicU64 = AtomicU64::new(2);

/// Sets how many elements each list asked how many of first holds from now on (none: two, as before any test set it), so
/// that a test drives the glues' limit on such a list.
pub fn answer_lists_of(length: Option<u32>) {
    LIST_LENGTH.store(length.map_or(2, u64::from), Ordering::SeqCst);
}

/// Whether every method answers nothing (`answer_none`).
static ANSWER_NONE: AtomicBool = AtomicBool::new(false);

/// Sets whether every method answers nothing from now on: none where it may answer an object or none (as a system answers
/// a getter of what was never set), zero for each number, false for each Boolean and none of the caller's bytes written, so
/// that a test drives the glues' writing of a null answer and of an empty one.
pub fn answer_none(none: bool) {
    ANSWER_NONE.store(none, Ordering::SeqCst);
}

/// Whether every method that may fail fails (`answer_failures`).
static ANSWER_FAILURES: AtomicBool = AtomicBool::new(false);

/// Sets whether every method that may fail fails from now on, each with a code of its own (`failure_of`), so that a test
/// drives the glues' passing of a failure.
pub fn answer_failures(failing: bool) {
    ANSWER_FAILURES.store(failing, Ordering::SeqCst);
}

/// Whether every method that may fail fails (`answer_failures`).
fn answering_failures() -> bool {
    ANSWER_FAILURES.load(Ordering::SeqCst)
}

/// The bits of a method's own failure that its place gives; the sign bit makes it a failure.
const FAILURE_BITS: u64 = 0x7fff_ffff;

/// Returns the failure of the method `place`: a code of its own, so that a glue answering another method's, or one of its
/// own, is seen.
fn failure_of(place: &str) -> wcontainers_component_object_model::structures::HResult {
    wcontainers_component_object_model::structures::HResult(
        i32::MIN | i32::try_from(digest(place) & FAILURE_BITS).unwrap_or_default(),
    )
}

/// The value every method whose answer must be one of a list the caller passed answers when the list is empty, in place
/// of its own (`answer_one_of`); `i64::MIN` for none.
static ONE_OF: AtomicI64 = AtomicI64::new(i64::MIN);

/// Sets the value every method whose answer must be one of a list the caller passed (src/api.rs `Exception::OneOf`: a
/// feature level) answers when the list is empty, from now on; none for its own answer, the defaults' first.
pub fn answer_one_of(value: Option<i32>) {
    ONE_OF.store(value.map_or(i64::MIN, i64::from), Ordering::SeqCst);
}

/// Whether a getter of a bound object (src/api.rs `Exception::BoundObject`: a swap chain's buffer) answers one made by
/// the API value that binds it (`answer_bound`).
static ANSWER_BOUND: AtomicBool = AtomicBool::new(false);

/// Sets whether a getter of a bound object answers one made by the API value that binds it from now on (else E_NOTIMPL,
/// as before any test set it), so that a test drives the glues' serving of an object of another API's tables.
pub fn answer_bound(bound: bool) {
    ANSWER_BOUND.store(bound, Ordering::SeqCst);
}

/// Whether every list of objects asked for by a count answers one object fewer (`answer_one_short`).
static ANSWER_ONE_SHORT: AtomicBool = AtomicBool::new(false);

/// Sets whether every list of objects asked for by a count answers one object fewer than asked from now on (else as many
/// as asked, as before any test set it), so that a test drives the glues' writing of the room past a shorter list.
pub fn answer_one_short(short: bool) {
    ANSWER_ONE_SHORT.store(short, Ordering::SeqCst);
}

/// Whether every list of objects asked for by a count ends in none (`answer_last_none`).
static ANSWER_LAST_NONE: AtomicBool = AtomicBool::new(false);

/// Sets whether every list of objects asked for by a count ends in none from now on: what a list one object shorter
/// (`answer_one_short`) reads as in C, whose list has the length asked.
pub fn answer_last_none(none: bool) {
    ANSWER_LAST_NONE.store(none, Ordering::SeqCst);
}

/// Whether every list of objects asked for by a count ends in none (`answer_last_none`).
fn answering_last_none() -> bool {
    ANSWER_LAST_NONE.load(Ordering::SeqCst)
}

/// One when every list of objects answers one fewer (`answer_one_short`), else zero.
fn answered_short_by() -> u32 {
    u32::from(ANSWER_ONE_SHORT.load(Ordering::SeqCst))
}

/// Whether every method answers nothing (`answer_none`).
fn answering_none() -> bool {
    ANSWER_NONE.load(Ordering::SeqCst)
}

/// How many elements a list asked how many of first holds now (`answer_lists_of`).
fn answered_list_length() -> u32 {
    u32::try_from(LIST_LENGTH.load(Ordering::SeqCst)).unwrap_or(u32::MAX)
}

/// The most bytes of one list, or of one call's arguments with none, logged whole: one at the glues' limit is longer.
const LONGEST_LOGGED: usize = 1 << 20;
/// The bytes logged of the start of a longer one.
const LOGGED_OF_LONGER: usize = 1 << 12;

/// Returns `call` as it is logged: of each list past `LONGEST_LOGGED` bytes its start, its length and a digest of all of it, so that one
/// at the glues' limit is not held as text.
///
/// Objects are named by identities a suite numbers anew, so a list of them is logged whole.
fn shortened(call: String) -> String {
    if call.len() <= LONGEST_LOGGED {
        return call;
    }
    let mut out = String::new();
    // (Each part ends a list, whose start is the last bracket before it.)
    for part in call.split_inclusive(']') {
        let (before, list) = part.split_at(part.rfind('[').map_or(0, |at| at + 1));
        out.push_str(before);
        if list.len() <= LONGEST_LOGGED || list.contains(IDENTITY_MARK) {
            out.push_str(list);
            continue;
        }
        let (list, end) = list
            .strip_suffix(']')
            .map_or((list, ""), |list| (list, "]"));
        out.extend(list.chars().take(LOGGED_OF_LONGER));
        out.push_str(&format!(
            ", {} bytes of digest {:016x}{end}",
            list.len(),
            digest(list)
        ));
    }
    out
}

/// What the 64-bit FNV-1a digest starts from, and what it is multiplied by after each byte.
/// (https://www.rfc-editor.org/rfc/rfc9923.html)
const DIGEST_START: u64 = 0xcbf2_9ce4_8422_2325;
const DIGEST_FACTOR: u64 = 0x100_0000_01b3;

/// Returns the 64-bit FNV-1a digest of `text`.
fn digest(text: &str) -> u64 {
    text.bytes().fold(DIGEST_START, |digest, byte| {
        (digest ^ u64::from(byte)).wrapping_mul(DIGEST_FACTOR)
    })
}

/// Logs one call's arguments (`shortened`), with the object it was called on as `receiver` shows it (empty for an export).
fn record_arguments(call: String, receiver: &str) {
    ARGUMENTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push((shortened(call), receiver.to_string()));
}

/// The log line of a call passing no value by value: its place, then an empty list.
fn called(place: &str) -> String {
    format!("{place}()")
}

/// The mark an object's kind starts with in the log of arguments.
const IDENTITY_MARK: char = '#';

/// Returns how many calls' arguments were logged so far.
pub fn arguments_logged() -> usize {
    ARGUMENTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .len()
}

/// Returns the arguments of every call logged after the first `from`, oldest first.
pub fn arguments_since(from: usize) -> Vec<String> {
    ARGUMENTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .skip(from)
        .map(|(call, _)| call.clone())
        .collect()
}

/// Returns what `arguments_since` does, each call with the object it was called on after its arguments.
pub fn received_since(from: usize) -> Vec<String> {
    ARGUMENTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .skip(from)
        .map(|(call, receiver)| [call.as_str(), receiver].concat())
        .collect()
}

/// Returns every call of `place` (a method's `Interface::Method`, or an export) logged so far.
pub fn calls(place: &str) -> Vec<String> {
    LOG.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(place)
        .cloned()
        .unwrap_or_default()
}

/// Returns how many calls were logged so far.
pub fn logged() -> usize {
    LOG.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .values()
        .map(Vec::len)
        .sum()
}

/// Returns how many objects of this crate are alive.
pub fn live() -> i64 {
    LIVE.load(Ordering::SeqCst)
}

/// The known bytes the recorder writes into the caller's bytes (a recorder writing none uses none of it).
#[allow(dead_code, reason = "a recorder writing no caller's bytes writes none")]
mod known {
    /// Each known byte is one of `KNOWN_SPAN` values from 1: never zero.
    const KNOWN_SPAN: usize = 126;
    /// What a known byte moves by from one byte to the next, so that neighboring bytes differ.
    const KNOWN_STRIDE: usize = 29;
    /// The most bytes the recorder writes into the caller's bytes.
    const KNOWN_MOST: usize = 1 << 16;

    /// The known byte at `at` of an answer of salt `salt`.
    fn known_byte(salt: usize, at: usize) -> u8 {
        u8::try_from(1 + (salt + at * KNOWN_STRIDE) % KNOWN_SPAN).unwrap_or(1)
    }

    /// Writes known bytes over all of the caller's bytes (the first `KNOWN_MOST` of them), as the system writes what it
    /// is told of; the conformance suite compares what reaches the caller through both glues with the same call made
    /// directly.
    pub(super) fn known_fill(
        held: wcontainers_component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
        salt: usize,
    ) {
        let wcontainers_component_object_model::structures::HeldBytesMut {
            bytes,
            memory_writer,
        } = held;
        let length = usize::try_from(bytes.len())
            .unwrap_or(KNOWN_MOST)
            .min(KNOWN_MOST);
        let known: Vec<u8> = (0..length).map(|at| known_byte(salt, at)).collect();
        // No longer than the one length the bytes answered.
        bytes.write(memory_writer, &known);
    }
}

use known::known_fill;

/// One object alive, counted until its last clone drops.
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
    }
}

#[cfg(test)]
mod shortened_tests {
    use super::{
        IDENTITY_MARK, LONGEST_LOGGED, arguments_logged, arguments_since, digest, received_since,
        record_arguments,
    };

    /// Returns what the log holds of the call `call`, whose text starts with two `a`s as no other test's does.
    fn logged(call: String) -> Vec<String> {
        let from = arguments_logged();
        record_arguments(call, "");
        arguments_since(from)
            .into_iter()
            .filter(|logged| logged.starts_with("aa"))
            .collect()
    }

    /// The digest is the one its authors publish for these texts.
    #[test]
    fn the_digest_is_the_published_one() {
        assert_eq!(
            ["", "a", "foobar"].map(digest),
            [
                0xcbf2_9ce4_8422_2325,
                0xaf63_dc4c_8601_ec8c,
                0x8594_4171_f739_67e8
            ]
        );
    }

    #[test]
    fn a_call_is_logged_with_the_object_it_was_called_on() {
        let from = arguments_logged();
        record_arguments("aA::B(1)".to_string(), " on #Kind@7");
        assert!(received_since(from).contains(&"aA::B(1) on #Kind@7".to_string()));
        assert!(arguments_since(from).contains(&"aA::B(1)".to_string()));
    }

    /// Only a longer list, or longer arguments of none, is shortened, to its start, its length and its digest; one that names objects is not.
    #[test]
    fn long_arguments_are_logged_by_start_length_and_digest() {
        let whole = "a".repeat(LONGEST_LOGGED);
        assert_eq!(logged(whole.clone()), [whole.as_str()]);
        let start = "a".repeat(4096);
        // (The digests were computed apart from this code.)
        let [of_b, of_c] = [
            "1048577 bytes of digest 68d9aa470ef1f1a5",
            "1048577 bytes of digest 68d9a9470ef1eff2",
        ];
        assert_eq!(logged(format!("{whole}b")), [format!("{start}, {of_b}")]);
        assert_eq!(logged(format!("{whole}c")), [format!("{start}, {of_c}")]);
        assert_eq!(
            logged(format!("aa(b=[1, 2], c=[{whole}b], d=[{whole}c], e=[3])")),
            [format!(
                "aa(b=[1, 2], c=[{start}, {of_b}], d=[{start}, {of_c}], e=[3])"
            )]
        );
        let named = format!("aa(b=[{whole}{IDENTITY_MARK}Kind@7], c=[1])");
        assert_eq!(logged(named.clone()), [named]);
    }
}

std::thread_local! {
    /// The identities the next makings of objects on this thread answer, oldest first (`answer_next`).
    static ANSWER_NEXT: std::cell::RefCell<std::collections::VecDeque<u64>> = std::cell::RefCell::default();
}

/// Makes the next making of an object on this thread (a method's answer, as a real system's getter answers the object
/// that was set) answer the object of identity `identity`, which is then equal to it.
pub fn answer_next(identity: u64) {
    ANSWER_NEXT.with(|next| next.borrow_mut().push_back(identity));
}

/// The object a making answers: of the oldest identity `answer_next` named on this thread, else a new one.
fn live_for() -> Arc<Live> {
    match ANSWER_NEXT.with(|next| next.borrow_mut().pop_front()) {
        Some(identity) => {
            LIVE.fetch_add(1, Ordering::SeqCst);
            Arc::new(Live(identity))
        }
        None => Live::new(),
    }
}

/// The bytes every Map lends, and the pitches it answers.
const MAPPED_LENGTH: usize = 65536;
const MAPPED_ROW_PITCH: u32 = 4096;
const MAPPED_DEPTH_PITCH: u32 = 65536;

/// Bytes the recorder lends for a Map: shared by every clone, zero at first.
#[derive(Clone, Debug)]
pub struct RecordedBytes(Arc<Mutex<Vec<u8>>>);

thread_local! {
    /// The bytes the next Map on this thread lends, when a test chose them.
    static NEXT_LENT: core::cell::RefCell<Option<Vec<u8>>> = const { core::cell::RefCell::new(None) };
    /// The bytes the last Map on this thread lent, which a test reads after its Unmap.
    static LAST_LENT: core::cell::RefCell<Option<RecordedBytes>> = const { core::cell::RefCell::new(None) };
    /// What those bytes held when the recorder's Unmap ran, on this thread.
    static AT_UNMAP: core::cell::RefCell<Option<Vec<u8>>> = const { core::cell::RefCell::new(None) };
    /// The row and depth pitches the next Map on this thread answers, when a test chose them.
    static NEXT_PITCHES: core::cell::Cell<Option<(u32, u32)>> = const { core::cell::Cell::new(None) };
    /// What the next recorder's Unmap on this thread runs while it is under way, when a test chose it.
    static DURING_NEXT_UNMAP: core::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { core::cell::RefCell::new(None) };
}

impl RecordedBytes {
    /// New zero bytes of the length every Map lends.
    pub fn new() -> RecordedBytes {
        RecordedBytes(Arc::new(Mutex::new(vec![0; MAPPED_LENGTH])))
    }

    /// Has the next Map on this thread lend these bytes, in place of new zero bytes.
    pub fn lend_next(bytes: Vec<u8>) {
        NEXT_LENT.with(|next| *next.borrow_mut() = Some(bytes));
    }

    /// Returns what the bytes the last Map on this thread lent hold now, none before any Map.
    pub fn last_lent() -> Option<Vec<u8>> {
        LAST_LENT.with(|last| {
            last.borrow().as_ref().map(|bytes| {
                bytes
                    .0
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .clone()
            })
        })
    }

    /// Returns what the bytes the last Map on this thread lent held when the recorder's Unmap ran (none before any
    /// Unmap): the glue writes the program's bytes back before it, while the memory is still lent.
    pub fn at_last_unmap() -> Option<Vec<u8>> {
        AT_UNMAP.with(|seen| seen.borrow().clone())
    }

    /// Has the next recorder's Unmap on this thread run `during` while it is under way (another thread's calls, made and
    /// waited for there, come while the Unmap has not ended).
    pub fn during_next_unmap(during: impl FnOnce() + 'static) {
        DURING_NEXT_UNMAP.with(|next| *next.borrow_mut() = Some(Box::new(during)));
    }

    /// Notes what the bytes the last Map lent hold, at the recorder's Unmap, and runs what a test chose to run during it.
    pub fn unmapped() {
        let held = RecordedBytes::last_lent();
        AT_UNMAP.with(|seen| *seen.borrow_mut() = held);
        if let Some(during) = DURING_NEXT_UNMAP.with(|next| next.borrow_mut().take()) {
            during();
        }
    }

    /// Has the next Map on this thread answer these row and depth pitches, in place of the recorder's own.
    pub fn pitches_next(row_pitch: u32, depth_pitch: u32) {
        NEXT_PITCHES.with(|next| next.set(Some((row_pitch, depth_pitch))));
    }

    /// The pitches a Map answers where its record has them: the ones a test chose for it, else the recorder's own.
    pub fn pitches() -> (u32, u32) {
        NEXT_PITCHES
            .with(|next| next.take())
            .unwrap_or((MAPPED_ROW_PITCH, MAPPED_DEPTH_PITCH))
    }

    /// Writes at `offset` the start of `bytes` that lands inside.
    fn put(&self, offset: u64, bytes: &[u8]) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let to = usize::try_from(offset)
            .ok()
            .and_then(|offset| held.get_mut(offset..))
            .unwrap_or_default();
        let count = bytes.len().min(to.len());
        to[..count].copy_from_slice(&bytes[..count]);
    }

    /// The bytes a Map lends: the ones a test chose for it, else new zero bytes; kept as the last lent.
    fn lent() -> RecordedBytes {
        let chosen = NEXT_LENT.with(|next| next.borrow_mut().take());
        let bytes = chosen.map_or_else(RecordedBytes::new, |chosen| {
            RecordedBytes(Arc::new(Mutex::new(chosen)))
        });
        LAST_LENT.with(|last| *last.borrow_mut() = Some(bytes.clone()));
        bytes
    }
}

impl Default for RecordedBytes {
    fn default() -> RecordedBytes {
        RecordedBytes::new()
    }
}

/// A read past the end, which the owner's requirement rules out, takes only the bytes inside: a buffer read
/// leaves the rest of the buffer, an array read gives zero for each byte outside.
impl wcontainers_volatile_bytes::VolatileBytes for RecordedBytes {
    type MemoryWriter = MemoryWriter;

    fn len(&self) -> u64 {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).len() as u64
    }

    fn read_array_at<const LENGTH: usize>(
        &self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
    ) -> [u8; LENGTH] {
        let mut bytes = [u8::MIN; LENGTH];
        wcontainers_volatile_bytes::VolatileBytes::read_at(self, memory_writer, offset, &mut bytes);
        bytes
    }

    fn read_at(&self, _memory_writer: &mut MemoryWriter, offset: u64, into: &mut [u8]) {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let from = usize::try_from(offset)
            .ok()
            .and_then(|offset| held.get(offset..))
            .unwrap_or_default();
        let count = into.len().min(from.len());
        into[..count].copy_from_slice(&from[..count]);
    }
}

/// A write or a copy past the end keeps only the bytes that land inside.
impl wcontainers_volatile_bytes::VolatileBytesMut for RecordedBytes {
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    ) {
        wcontainers_volatile_bytes::VolatileBytesMut::write_at(self, memory_writer, offset, &bytes);
    }

    fn write_at(&mut self, _memory_writer: &mut MemoryWriter, offset: u64, bytes: &[u8]) {
        self.put(offset, bytes);
    }

    fn copy_from(
        &mut self,
        _memory_writer: &mut MemoryWriter,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) {
        let moved: Vec<u8> = source
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .skip(usize::try_from(source_offset).unwrap_or(usize::MAX))
            .take(length)
            .copied()
            .collect();
        self.put(offset, &moved);
    }
}

/// A recorded object of the kind `CommandAllocator`.
pub struct RecordedCommandAllocator<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedCommandAllocator<A> {
    /// A new object, of an identity of its own, or the one `answer_next` named.
    pub fn new() -> RecordedCommandAllocator<A> {
        RecordedCommandAllocator {
            live: live_for(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedCommandAllocator<A> {
    fn clone(&self) -> RecordedCommandAllocator<A> {
        RecordedCommandAllocator {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedCommandAllocator<A> {
    fn eq(&self, other: &RecordedCommandAllocator<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedCommandAllocator<A> {}

impl<A> Hash for RecordedCommandAllocator<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedCommandAllocator<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedCommandAllocator")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `CommandQueue`.
pub struct RecordedCommandQueue<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedCommandQueue<A> {
    /// A new object, of an identity of its own, or the one `answer_next` named.
    pub fn new() -> RecordedCommandQueue<A> {
        RecordedCommandQueue {
            live: live_for(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedCommandQueue<A> {
    fn clone(&self) -> RecordedCommandQueue<A> {
        RecordedCommandQueue {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedCommandQueue<A> {
    fn eq(&self, other: &RecordedCommandQueue<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedCommandQueue<A> {}

impl<A> Hash for RecordedCommandQueue<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedCommandQueue<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedCommandQueue")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `DescriptorHeap`.
pub struct RecordedDescriptorHeap<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedDescriptorHeap<A> {
    /// A new object, of an identity of its own, or the one `answer_next` named.
    pub fn new() -> RecordedDescriptorHeap<A> {
        RecordedDescriptorHeap {
            live: live_for(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedDescriptorHeap<A> {
    fn clone(&self) -> RecordedDescriptorHeap<A> {
        RecordedDescriptorHeap {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedDescriptorHeap<A> {
    fn eq(&self, other: &RecordedDescriptorHeap<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedDescriptorHeap<A> {}

impl<A> Hash for RecordedDescriptorHeap<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedDescriptorHeap<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedDescriptorHeap")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `Device`.
pub struct RecordedDevice<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedDevice<A> {
    /// A new object, of an identity of its own, or the one `answer_next` named.
    pub fn new() -> RecordedDevice<A> {
        RecordedDevice {
            live: live_for(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedDevice<A> {
    fn clone(&self) -> RecordedDevice<A> {
        RecordedDevice {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedDevice<A> {
    fn eq(&self, other: &RecordedDevice<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedDevice<A> {}

impl<A> Hash for RecordedDevice<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedDevice<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedDevice")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `Fence`.
pub struct RecordedFence<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedFence<A> {
    /// A new object, of an identity of its own, or the one `answer_next` named.
    pub fn new() -> RecordedFence<A> {
        RecordedFence {
            live: live_for(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedFence<A> {
    fn clone(&self) -> RecordedFence<A> {
        RecordedFence {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedFence<A> {
    fn eq(&self, other: &RecordedFence<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedFence<A> {}

impl<A> Hash for RecordedFence<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedFence<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedFence")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `GraphicsCommandList`.
pub struct RecordedGraphicsCommandList<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedGraphicsCommandList<A> {
    /// A new object, of an identity of its own, or the one `answer_next` named.
    pub fn new() -> RecordedGraphicsCommandList<A> {
        RecordedGraphicsCommandList {
            live: live_for(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedGraphicsCommandList<A> {
    fn clone(&self) -> RecordedGraphicsCommandList<A> {
        RecordedGraphicsCommandList {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedGraphicsCommandList<A> {
    fn eq(&self, other: &RecordedGraphicsCommandList<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedGraphicsCommandList<A> {}

impl<A> Hash for RecordedGraphicsCommandList<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedGraphicsCommandList<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedGraphicsCommandList")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `PipelineState`.
pub struct RecordedPipelineState<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedPipelineState<A> {
    /// A new object, of an identity of its own, or the one `answer_next` named.
    pub fn new() -> RecordedPipelineState<A> {
        RecordedPipelineState {
            live: live_for(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedPipelineState<A> {
    fn clone(&self) -> RecordedPipelineState<A> {
        RecordedPipelineState {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedPipelineState<A> {
    fn eq(&self, other: &RecordedPipelineState<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedPipelineState<A> {}

impl<A> Hash for RecordedPipelineState<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedPipelineState<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedPipelineState")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `QueryHeap`.
pub struct RecordedQueryHeap<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedQueryHeap<A> {
    /// A new object, of an identity of its own, or the one `answer_next` named.
    pub fn new() -> RecordedQueryHeap<A> {
        RecordedQueryHeap {
            live: live_for(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedQueryHeap<A> {
    fn clone(&self) -> RecordedQueryHeap<A> {
        RecordedQueryHeap {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedQueryHeap<A> {
    fn eq(&self, other: &RecordedQueryHeap<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedQueryHeap<A> {}

impl<A> Hash for RecordedQueryHeap<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedQueryHeap<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedQueryHeap")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `Resource`.
pub struct RecordedResource<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedResource<A> {
    /// A new object, of an identity of its own, or the one `answer_next` named.
    pub fn new() -> RecordedResource<A> {
        RecordedResource {
            live: live_for(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedResource<A> {
    fn clone(&self) -> RecordedResource<A> {
        RecordedResource {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedResource<A> {
    fn eq(&self, other: &RecordedResource<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedResource<A> {}

impl<A> Hash for RecordedResource<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedResource<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedResource")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `RootSignature`.
pub struct RecordedRootSignature<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedRootSignature<A> {
    /// A new object, of an identity of its own, or the one `answer_next` named.
    pub fn new() -> RecordedRootSignature<A> {
        RecordedRootSignature {
            live: live_for(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedRootSignature<A> {
    fn clone(&self) -> RecordedRootSignature<A> {
        RecordedRootSignature {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedRootSignature<A> {
    fn eq(&self, other: &RecordedRootSignature<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedRootSignature<A> {}

impl<A> Hash for RecordedRootSignature<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedRootSignature<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedRootSignature")
            .field(&self.live.0)
            .finish()
    }
}

/// An API value whose objects are this recorder's.
pub trait Recorded:
    direct3d_12::Direct3D12<
        CommandAllocator = RecordedCommandAllocator<Self>,
        CommandQueue = RecordedCommandQueue<Self>,
        DescriptorHeap = RecordedDescriptorHeap<Self>,
        Device = RecordedDevice<Self>,
        Fence = RecordedFence<Self>,
        GraphicsCommandList = RecordedGraphicsCommandList<Self>,
        PipelineState = RecordedPipelineState<Self>,
        QueryHeap = RecordedQueryHeap<Self>,
        Resource = RecordedResource<Self>,
        RootSignature = RecordedRootSignature<Self>,
        Mapped = RecordedBytes,
    > + direct3d_common_recorder::Recorded
{
    /// Logs a call one of this API value's objects received (`calls`).
    fn record(call: String);
    /// Logs the arguments of one (`arguments_since`).
    fn record_arguments(call: String, receiver: &str);
    /// How many elements a list one is asked how many of first holds now (`answer_lists_of`).
    fn answered_list_length() -> u32;
    /// Whether each method that may fail fails now (`answer_failures`).
    fn answering_failures() -> bool;
    /// Whether each method answers nothing now (`answer_none`).
    fn answering_none() -> bool;
    /// Whether each list of objects ends in none now (`answer_last_none`).
    fn answering_last_none() -> bool;
    /// How many objects fewer than asked each list of them holds now (`answer_one_short`).
    fn answered_short_by() -> u32;
}

impl<A: Recorded> direct3d_12::CommandAllocator for RecordedCommandAllocator<A> {
    fn reset(&self) -> Result<(), component_object_model::structures::HResult> {
        <A as Recorded>::record(called(direct3d_12::names::ID3D12_COMMAND_ALLOCATOR_RESET));
        <A as Recorded>::record_arguments(
            called(direct3d_12::names::ID3D12_COMMAND_ALLOCATOR_RESET),
            &format!(
                " on {}",
                named(direct3d_12::names::COMMAND_ALLOCATOR_KIND, self.identity())
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                direct3d_12::names::ID3D12_COMMAND_ALLOCATOR_RESET,
            ));
        }
        Ok(())
    }
}

impl<A: Recorded> direct3d_12::Pageable for RecordedCommandAllocator<A> {}

impl<A: Recorded> direct3d_12::DeviceChild for RecordedCommandAllocator<A> {}

impl<A: Recorded> direct3d_12::Object for RecordedCommandAllocator<A> {
    type Api = A;
}

impl<A: Recorded> direct3d_12::CommandQueue for RecordedCommandQueue<A> {
    fn execute_command_lists(
        &self,
        command_lists: &[Option<direct3d_12::CommandListRef<'_, Self::Api>>],
    ) {
        let _ = &command_lists;
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(command_lists={:?})",
                direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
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
            &format!(
                " on {}",
                named(direct3d_12::names::COMMAND_QUEUE_KIND, self.identity())
            ),
        );
    }
    fn signal(
        &self,
        fence: &<Self::Api as direct3d_12::Direct3D12>::Fence,
        value: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &fence;
        let _ = &value;
        <A as Recorded>::record(format!(
            "{}(value={:?})",
            direct3d_12::names::ID3D12_COMMAND_QUEUE_SIGNAL,
            value
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(fence={:?}, value={:?})",
                direct3d_12::names::ID3D12_COMMAND_QUEUE_SIGNAL,
                named(direct3d_12::names::FENCE_KIND, fence.identity()),
                value
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::COMMAND_QUEUE_KIND, self.identity())
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(direct3d_12::names::ID3D12_COMMAND_QUEUE_SIGNAL));
        }
        Ok(())
    }
}

impl<A: Recorded> direct3d_12::Pageable for RecordedCommandQueue<A> {}

impl<A: Recorded> direct3d_12::DeviceChild for RecordedCommandQueue<A> {}

impl<A: Recorded> direct3d_12::Object for RecordedCommandQueue<A> {
    type Api = A;
}

impl<A: Recorded> direct3d_12::DescriptorHeap for RecordedDescriptorHeap<A> {
    fn get_desc(&self) -> direct3d_12::structures::DescriptorHeapDesc {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(direct3d_12::names::ID3D12_DESCRIPTOR_HEAP_GET_DESC));
        <A as Recorded>::record_arguments(
            called(direct3d_12::names::ID3D12_DESCRIPTOR_HEAP_GET_DESC),
            &format!(
                " on {}",
                named(direct3d_12::names::DESCRIPTOR_HEAP_KIND, self.identity())
            ),
        );
        direct3d_12::structures::DescriptorHeapDesc {
            type_: direct3d_12::enumerations::DescriptorHeapType(drawn.draw()),
            num_descriptors: drawn.draw::<u32>(),
            flags: direct3d_12::enumerations::DescriptorHeapFlags(drawn.draw()),
            node_mask: drawn.draw::<u32>(),
        }
    }
}

impl<A: Recorded> direct3d_12::Pageable for RecordedDescriptorHeap<A> {}

impl<A: Recorded> direct3d_12::DeviceChild for RecordedDescriptorHeap<A> {}

impl<A: Recorded> direct3d_12::Object for RecordedDescriptorHeap<A> {
    type Api = A;
}

impl<A: Recorded> direct3d_12::Device for RecordedDevice<A> {
    fn create_command_queue(
        &self,
        desc: &direct3d_12::structures::CommandQueueDesc,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let _ = &desc;
        let _ = &riid;
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(desc={:?}, riid={:?})",
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
                desc,
                riid
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::DEVICE_KIND, self.identity())
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
            ));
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
                direct3d_12::UnknownObject::CommandAllocator(RecordedCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(RecordedCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(RecordedDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(RecordedDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(RecordedFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(RecordedGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(RecordedPipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(RecordedQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(RecordedResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(RecordedRootSignature::new())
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
        <A as Recorded>::record(format!(
            "{}(type_={:?})",
            direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
            type_
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(type_={:?}, riid={:?})",
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
                type_,
                riid
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::DEVICE_KIND, self.identity())
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
            ));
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
                direct3d_12::UnknownObject::CommandAllocator(RecordedCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(RecordedCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(RecordedDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(RecordedDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(RecordedFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(RecordedGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(RecordedPipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(RecordedQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(RecordedResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(RecordedRootSignature::new())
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
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(desc={:?}, riid={:?})",
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                format!(
                    "GraphicsPipelineStateDesc {{ root_signature: {}, vs: {:?}, ps: {:?}, ds: {:?}, hs: {:?}, gs: {:?}, stream_output: {:?}, blend_state: {:?}, sample_mask: {:?}, rasterizer_state: {:?}, depth_stencil_state: {:?}, input_layout: {:?}, ib_strip_cut_value: {:?}, primitive_topology_type: {:?}, num_render_targets: {:?}, rtv_formats: {:?}, dsv_format: {:?}, sample_desc: {:?}, node_mask: {:?}, cached_pso: {:?}, flags: {:?} }}",
                    desc.root_signature.as_ref().map_or_else(
                        || "none".to_string(),
                        |object| named(direct3d_12::names::ROOT_SIGNATURE_KIND, object.identity())
                    ),
                    desc.vs,
                    desc.ps,
                    desc.ds,
                    desc.hs,
                    desc.gs,
                    desc.stream_output,
                    desc.blend_state,
                    desc.sample_mask,
                    desc.rasterizer_state,
                    desc.depth_stencil_state,
                    desc.input_layout,
                    desc.ib_strip_cut_value,
                    desc.primitive_topology_type,
                    desc.num_render_targets,
                    desc.rtv_formats,
                    desc.dsv_format,
                    desc.sample_desc,
                    desc.node_mask,
                    desc.cached_pso,
                    desc.flags
                ),
                riid
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::DEVICE_KIND, self.identity())
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
            ));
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
                direct3d_12::UnknownObject::CommandAllocator(RecordedCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(RecordedCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(RecordedDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(RecordedDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(RecordedFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(RecordedGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(RecordedPipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(RecordedQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(RecordedResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(RecordedRootSignature::new())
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
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(desc={:?}, riid={:?})",
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                format!(
                    "ComputePipelineStateDesc {{ root_signature: {}, cs: {:?}, node_mask: {:?}, cached_pso: {:?}, flags: {:?} }}",
                    desc.root_signature.as_ref().map_or_else(
                        || "none".to_string(),
                        |object| named(direct3d_12::names::ROOT_SIGNATURE_KIND, object.identity())
                    ),
                    desc.cs,
                    desc.node_mask,
                    desc.cached_pso,
                    desc.flags
                ),
                riid
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::DEVICE_KIND, self.identity())
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
            ));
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
                direct3d_12::UnknownObject::CommandAllocator(RecordedCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(RecordedCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(RecordedDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(RecordedDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(RecordedFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(RecordedGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(RecordedPipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(RecordedQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(RecordedResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(RecordedRootSignature::new())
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
        <A as Recorded>::record(format!(
            "{}(node_mask={:?}, type_={:?})",
            direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
            node_mask,
            type_
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(node_mask={:?}, type_={:?}, command_allocator={:?}, initial_state={:?}, riid={:?})",
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
                node_mask,
                type_,
                named(
                    direct3d_12::names::COMMAND_ALLOCATOR_KIND,
                    command_allocator.identity()
                ),
                initial_state.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| named(direct3d_12::names::PIPELINE_STATE_KIND, object.identity())
                ),
                riid
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::DEVICE_KIND, self.identity())
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
            ));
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
                direct3d_12::UnknownObject::CommandAllocator(RecordedCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(RecordedCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(RecordedDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(RecordedDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(RecordedFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(RecordedGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(RecordedPipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(RecordedQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(RecordedResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(RecordedRootSignature::new())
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
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(descriptor_heap_desc={:?}, riid={:?})",
                direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
                descriptor_heap_desc,
                riid
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::DEVICE_KIND, self.identity())
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
            ));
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
                direct3d_12::UnknownObject::CommandAllocator(RecordedCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(RecordedCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(RecordedDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(RecordedDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(RecordedFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(RecordedGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(RecordedPipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(RecordedQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(RecordedResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(RecordedRootSignature::new())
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
        <A as Recorded>::record(format!(
            "{}(node_mask={:?})",
            direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
            node_mask
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(node_mask={:?}, blob_with_root_signature={:?}, riid={:?})",
                direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
                node_mask,
                blob_with_root_signature,
                riid
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::DEVICE_KIND, self.identity())
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
            ));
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
                direct3d_12::UnknownObject::CommandAllocator(RecordedCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(RecordedCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(RecordedDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(RecordedDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(RecordedFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(RecordedGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(RecordedPipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(RecordedQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(RecordedResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(RecordedRootSignature::new())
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
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(resource={:?}, desc={:?}, dest_descriptor={:?})",
                direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
                resource.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| named(direct3d_12::names::RESOURCE_KIND, object.identity())
                ),
                desc,
                format!(
                    "{} at {}",
                    named(
                        direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                        dest_descriptor.heap.identity()
                    ),
                    dest_descriptor.index
                )
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::DEVICE_KIND, self.identity())
            ),
        );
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
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(resource={:?}, desc={:?}, dest_descriptor={:?})",
                direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
                resource.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| named(direct3d_12::names::RESOURCE_KIND, object.identity())
                ),
                desc,
                format!(
                    "{} at {}",
                    named(
                        direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                        dest_descriptor.heap.identity()
                    ),
                    dest_descriptor.index
                )
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::DEVICE_KIND, self.identity())
            ),
        );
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
        <A as Recorded>::record(format!(
            "{}(heap_flags={:?}, initial_resource_state={:?})",
            direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
            heap_flags,
            initial_resource_state
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(heap_properties={:?}, heap_flags={:?}, desc={:?}, initial_resource_state={:?}, optimized_clear_value={:?}, riid_resource={:?})",
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                heap_properties,
                heap_flags,
                desc,
                initial_resource_state,
                optimized_clear_value,
                riid_resource
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::DEVICE_KIND, self.identity())
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
            ));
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
                direct3d_12::UnknownObject::CommandAllocator(RecordedCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::CommandQueue(RecordedCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::DescriptorHeap(RecordedDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::Device(RecordedDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::Fence(RecordedFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(RecordedGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::PipelineState(RecordedPipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::QueryHeap(RecordedQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::Resource(RecordedResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid_resource)
            {
                direct3d_12::UnknownObject::RootSignature(RecordedRootSignature::new())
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
        <A as Recorded>::record(format!(
            "{}(initial_value={:?}, flags={:?})",
            direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
            initial_value,
            flags
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(initial_value={:?}, flags={:?}, riid={:?})",
                direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
                initial_value,
                flags,
                riid
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::DEVICE_KIND, self.identity())
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE));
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
                direct3d_12::UnknownObject::CommandAllocator(RecordedCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(RecordedCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(RecordedDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(RecordedDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(RecordedFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(RecordedGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(RecordedPipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(RecordedQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(RecordedResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(RecordedRootSignature::new())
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
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &resource_desc;
        let _ = &first_subresource;
        let _ = &num_subresources;
        let _ = &base_offset;
        <A as Recorded>::record(format!(
            "{}(first_subresource={:?}, num_subresources={:?}, base_offset={:?})",
            direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
            first_subresource,
            num_subresources,
            base_offset
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(resource_desc={:?}, first_subresource={:?}, num_subresources={:?}, base_offset={:?})",
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                resource_desc,
                first_subresource,
                num_subresources,
                base_offset
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::DEVICE_KIND, self.identity())
            ),
        );
        (
            (0..num_subresources)
                .map(|_| direct3d_12::structures::PlacedSubresourceFootprint {
                    offset: drawn.draw::<u64>(),
                    footprint: direct3d_12::structures::SubresourceFootprint {
                        format: directx_graphics_infrastructure::enumerations::Format(drawn.draw()),
                        width: drawn.draw::<u32>(),
                        height: drawn.draw::<u32>(),
                        depth: drawn.draw::<u32>(),
                        row_pitch: drawn.draw::<u32>(),
                    },
                })
                .collect(),
            (0..num_subresources).map(|_| drawn.draw::<u32>()).collect(),
            (0..num_subresources).map(|_| drawn.draw::<u64>()).collect(),
            drawn.draw::<u64>(),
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
        <A as Recorded>::record(called(direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP));
        <A as Recorded>::record_arguments(
            format!(
                "{}(desc={:?}, riid={:?})",
                direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
                desc,
                riid
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::DEVICE_KIND, self.identity())
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
            ));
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
                direct3d_12::UnknownObject::CommandAllocator(RecordedCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(RecordedCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(RecordedDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(RecordedDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(RecordedFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(RecordedGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(RecordedPipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(RecordedQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(RecordedResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(RecordedRootSignature::new())
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> direct3d_12::Object for RecordedDevice<A> {
    type Api = A;
}

impl<A: Recorded> direct3d_12::Fence for RecordedFence<A> {
    fn get_completed_value(&self) -> u64 {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(direct3d_12::names::ID3D12_FENCE_GET_COMPLETED_VALUE));
        <A as Recorded>::record_arguments(
            called(direct3d_12::names::ID3D12_FENCE_GET_COMPLETED_VALUE),
            &format!(
                " on {}",
                named(direct3d_12::names::FENCE_KIND, self.identity())
            ),
        );
        drawn.draw::<u64>()
    }
    fn set_event_on_completion(
        &self,
        value: u64,
        h_event: component_object_model::structures::Handle,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &value;
        let _ = &h_event;
        <A as Recorded>::record(format!(
            "{}(value={:?}, h_event={:?})",
            direct3d_12::names::ID3D12_FENCE_SET_EVENT_ON_COMPLETION,
            value,
            h_event
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(value={:?}, h_event={:?})",
                direct3d_12::names::ID3D12_FENCE_SET_EVENT_ON_COMPLETION,
                value,
                h_event
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::FENCE_KIND, self.identity())
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                direct3d_12::names::ID3D12_FENCE_SET_EVENT_ON_COMPLETION,
            ));
        }
        Ok(())
    }
}

impl<A: Recorded> direct3d_12::Pageable for RecordedFence<A> {}

impl<A: Recorded> direct3d_12::DeviceChild for RecordedFence<A> {}

impl<A: Recorded> direct3d_12::Object for RecordedFence<A> {
    type Api = A;
}

impl<A: Recorded> direct3d_12::GraphicsCommandList for RecordedGraphicsCommandList<A> {
    fn close(&self) -> Result<(), component_object_model::structures::HResult> {
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLOSE,
        ));
        <A as Recorded>::record_arguments(
            called(direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLOSE),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLOSE,
            ));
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
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESET,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(allocator={:?}, initial_state={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESET,
                named(
                    direct3d_12::names::COMMAND_ALLOCATOR_KIND,
                    allocator.identity()
                ),
                initial_state.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| named(direct3d_12::names::PIPELINE_STATE_KIND, object.identity())
                )
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESET,
            ));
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
        <A as Recorded>::record(format!(
            "{}(vertex_count_per_instance={:?}, instance_count={:?}, start_vertex_location={:?}, start_instance_location={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED,
            vertex_count_per_instance,
            instance_count,
            start_vertex_location,
            start_instance_location
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(vertex_count_per_instance={:?}, instance_count={:?}, start_vertex_location={:?}, start_instance_location={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED,
                vertex_count_per_instance,
                instance_count,
                start_vertex_location,
                start_instance_location
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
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
        <A as Recorded>::record(format!(
            "{}(index_count_per_instance={:?}, instance_count={:?}, start_index_location={:?}, base_vertex_location={:?}, start_instance_location={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
            index_count_per_instance,
            instance_count,
            start_index_location,
            base_vertex_location,
            start_instance_location
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(index_count_per_instance={:?}, instance_count={:?}, start_index_location={:?}, base_vertex_location={:?}, start_instance_location={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
                index_count_per_instance,
                instance_count,
                start_index_location,
                base_vertex_location,
                start_instance_location
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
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
        <A as Recorded>::record(format!(
            "{}(thread_group_count_x={:?}, thread_group_count_y={:?}, thread_group_count_z={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DISPATCH,
            thread_group_count_x,
            thread_group_count_y,
            thread_group_count_z
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(thread_group_count_x={:?}, thread_group_count_y={:?}, thread_group_count_z={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DISPATCH,
                thread_group_count_x,
                thread_group_count_y,
                thread_group_count_z
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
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
        <A as Recorded>::record(format!(
            "{}(dst_offset={:?}, src_offset={:?}, num_bytes={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_BUFFER_REGION,
            dst_offset,
            src_offset,
            num_bytes
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(dst_buffer={:?}, dst_offset={:?}, src_buffer={:?}, src_offset={:?}, num_bytes={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_BUFFER_REGION,
                named(direct3d_12::names::RESOURCE_KIND, dst_buffer.identity()),
                dst_offset,
                named(direct3d_12::names::RESOURCE_KIND, src_buffer.identity()),
                src_offset,
                num_bytes
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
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
        <A as Recorded>::record(format!(
            "{}(dst_x={:?}, dst_y={:?}, dst_z={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
            dst_x,
            dst_y,
            dst_z
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(dst={:?}, dst_x={:?}, dst_y={:?}, dst_z={:?}, src={:?}, src_box={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
                format!(
                    "TextureCopyLocation {{ resource: {}, type_: {:?}, anonymous: {:?} }}",
                    dst.resource.as_ref().map_or_else(
                        || "none".to_string(),
                        |object| named(direct3d_12::names::RESOURCE_KIND, object.identity())
                    ),
                    dst.type_,
                    dst.anonymous
                ),
                dst_x,
                dst_y,
                dst_z,
                format!(
                    "TextureCopyLocation {{ resource: {}, type_: {:?}, anonymous: {:?} }}",
                    src.resource.as_ref().map_or_else(
                        || "none".to_string(),
                        |object| named(direct3d_12::names::RESOURCE_KIND, object.identity())
                    ),
                    src.type_,
                    src.anonymous
                ),
                src_box
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn ia_set_primitive_topology(
        &self,
        primitive_topology: direct3d_common::enumerations::PrimitiveTopology,
    ) {
        let _ = &primitive_topology;
        <A as Recorded>::record(format!(
            "{}(primitive_topology={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_PRIMITIVE_TOPOLOGY,
            primitive_topology
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(primitive_topology={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_PRIMITIVE_TOPOLOGY,
                primitive_topology
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn set_pipeline_state(
        &self,
        pipeline_state: &<Self::Api as direct3d_12::Direct3D12>::PipelineState,
    ) {
        let _ = &pipeline_state;
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_PIPELINE_STATE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(pipeline_state={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_PIPELINE_STATE,
                named(
                    direct3d_12::names::PIPELINE_STATE_KIND,
                    pipeline_state.identity()
                )
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn resource_barrier(
        &self,
        barriers: &[direct3d_12::structures::ResourceBarrier<'_, Self::Api>],
    ) {
        let _ = &barriers;
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        ));
        <A as Recorded>::record_arguments(format!("{}(barriers={:?})", direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER, barriers.iter().map(|object| format!("ResourceBarrier {{ flags: {:?}, anonymous: {} }}", object.flags, match &object.anonymous { direct3d_12::structures::ResourceBarrierAnonymous::Transition(member) => format!("Transition(ResourceTransitionBarrier {{ resource: {}, subresource: {:?}, state_before: {:?}, state_after: {:?} }})", member.resource.as_ref().map_or_else(|| "none".to_string(), |object| named(direct3d_12::names::RESOURCE_KIND, object.identity())), member.subresource, member.state_before, member.state_after), direct3d_12::structures::ResourceBarrierAnonymous::Aliasing(member) => format!("Aliasing(ResourceAliasingBarrier {{ resource_before: {}, resource_after: {} }})", member.resource_before.as_ref().map_or_else(|| "none".to_string(), |object| named(direct3d_12::names::RESOURCE_KIND, object.identity())), member.resource_after.as_ref().map_or_else(|| "none".to_string(), |object| named(direct3d_12::names::RESOURCE_KIND, object.identity()))), direct3d_12::structures::ResourceBarrierAnonymous::Uav(member) => format!("Uav(ResourceUavBarrier {{ resource: {} }})", member.resource.as_ref().map_or_else(|| "none".to_string(), |object| named(direct3d_12::names::RESOURCE_KIND, object.identity()))) })).collect::<Vec<_>>()), &format!(" on {}", named(direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND, self.identity())));
    }
    fn set_descriptor_heaps(
        &self,
        descriptor_heaps: &[Option<&<Self::Api as direct3d_12::Direct3D12>::DescriptorHeap>],
    ) {
        let _ = &descriptor_heaps;
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(descriptor_heaps={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
                descriptor_heaps
                    .iter()
                    .map(|item| item.as_ref().map_or_else(
                        || "none".to_string(),
                        |object| named(direct3d_12::names::DESCRIPTOR_HEAP_KIND, object.identity())
                    ))
                    .collect::<Vec<_>>()
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn set_compute_root_signature(
        &self,
        root_signature: Option<&<Self::Api as direct3d_12::Direct3D12>::RootSignature>,
    ) {
        let _ = &root_signature;
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_SIGNATURE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(root_signature={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_SIGNATURE,
                root_signature.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| named(direct3d_12::names::ROOT_SIGNATURE_KIND, object.identity())
                )
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn set_graphics_root_signature(
        &self,
        root_signature: Option<&<Self::Api as direct3d_12::Direct3D12>::RootSignature>,
    ) {
        let _ = &root_signature;
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_SIGNATURE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(root_signature={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_SIGNATURE,
                root_signature.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| named(direct3d_12::names::ROOT_SIGNATURE_KIND, object.identity())
                )
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn set_graphics_root_descriptor_table(
        &self,
        root_parameter_index: u32,
        base_descriptor: direct3d_12::Descriptor<'_, Self::Api>,
    ) {
        let _ = &root_parameter_index;
        let _ = &base_descriptor;
        <A as Recorded>::record(format!(
            "{}(root_parameter_index={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_DESCRIPTOR_TABLE,
            root_parameter_index
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(root_parameter_index={:?}, base_descriptor={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_DESCRIPTOR_TABLE,
                root_parameter_index,
                format!(
                    "{} at {}",
                    named(
                        direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                        base_descriptor.heap.identity()
                    ),
                    base_descriptor.index
                )
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn set_compute_root_constant_buffer_view(
        &self,
        root_parameter_index: u32,
        buffer_location: direct3d_12::GpuAddress<'_, Self::Api>,
    ) {
        let _ = &root_parameter_index;
        let _ = &buffer_location;
        <A as Recorded>::record(format!(
            "{}(root_parameter_index={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW,
            root_parameter_index
        ));
        <A as Recorded>::record_arguments(format!("{}(root_parameter_index={:?}, buffer_location={:?})", direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW, root_parameter_index, format!("{} at byte {}", named(direct3d_12::names::RESOURCE_KIND, buffer_location.resource.identity()), buffer_location.offset)), &format!(" on {}", named(direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND, self.identity())));
    }
    fn set_graphics_root_constant_buffer_view(
        &self,
        root_parameter_index: u32,
        buffer_location: direct3d_12::GpuAddress<'_, Self::Api>,
    ) {
        let _ = &root_parameter_index;
        let _ = &buffer_location;
        <A as Recorded>::record(format!(
            "{}(root_parameter_index={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW,
            root_parameter_index
        ));
        <A as Recorded>::record_arguments(format!("{}(root_parameter_index={:?}, buffer_location={:?})", direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW, root_parameter_index, format!("{} at byte {}", named(direct3d_12::names::RESOURCE_KIND, buffer_location.resource.identity()), buffer_location.offset)), &format!(" on {}", named(direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND, self.identity())));
    }
    fn set_compute_root_unordered_access_view(
        &self,
        root_parameter_index: u32,
        buffer_location: direct3d_12::GpuAddress<'_, Self::Api>,
    ) {
        let _ = &root_parameter_index;
        let _ = &buffer_location;
        <A as Recorded>::record(format!(
            "{}(root_parameter_index={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW,
            root_parameter_index
        ));
        <A as Recorded>::record_arguments(format!("{}(root_parameter_index={:?}, buffer_location={:?})", direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW, root_parameter_index, format!("{} at byte {}", named(direct3d_12::names::RESOURCE_KIND, buffer_location.resource.identity()), buffer_location.offset)), &format!(" on {}", named(direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND, self.identity())));
    }
    fn ia_set_index_buffer(
        &self,
        view: Option<
            &direct3d_12::structures::IndexBufferView<direct3d_12::GpuAddress<'_, Self::Api>>,
        >,
    ) {
        let _ = &view;
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(view={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
                view.map(|value| format!(
                    "{:?}",
                    direct3d_12::structures::IndexBufferView {
                        buffer_location: format!(
                            "{} at byte {}",
                            named(
                                direct3d_12::names::RESOURCE_KIND,
                                value.buffer_location.resource.identity()
                            ),
                            value.buffer_location.offset
                        ),
                        size_in_bytes: value.size_in_bytes,
                        format: value.format
                    }
                ))
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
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
        <A as Recorded>::record(format!(
            "{}(start_slot={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
            start_slot
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(start_slot={:?}, views={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
                start_slot,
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
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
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
        <A as Recorded>::record(format!(
            "{}(start_slot={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
            start_slot
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(start_slot={:?}, views={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
                start_slot,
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
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn om_set_render_targets(
        &self,
        render_target_descriptors: &[direct3d_12::Descriptor<'_, Self::Api>],
        depth_stencil_descriptor: Option<direct3d_12::Descriptor<'_, Self::Api>>,
    ) {
        let _ = &render_target_descriptors;
        let _ = &depth_stencil_descriptor;
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(render_target_descriptors={:?}, depth_stencil_descriptor={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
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
                    .collect::<Vec<_>>(),
                depth_stencil_descriptor.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| format!(
                        "{} at {}",
                        named(
                            direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                            object.heap.identity()
                        ),
                        object.index
                    )
                )
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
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
        <A as Recorded>::record(called(
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(render_target_view={:?}, color_rgba={:?}, rects={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
                format!(
                    "{} at {}",
                    named(
                        direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                        render_target_view.heap.identity()
                    ),
                    render_target_view.index
                ),
                color_rgba,
                rects
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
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
        <A as Recorded>::record(format!(
            "{}(type_={:?}, index={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_BEGIN_QUERY,
            type_,
            index
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(query_heap={:?}, type_={:?}, index={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_BEGIN_QUERY,
                named(direct3d_12::names::QUERY_HEAP_KIND, query_heap.identity()),
                type_,
                index
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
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
        <A as Recorded>::record(format!(
            "{}(type_={:?}, index={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_END_QUERY,
            type_,
            index
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(query_heap={:?}, type_={:?}, index={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_END_QUERY,
                named(direct3d_12::names::QUERY_HEAP_KIND, query_heap.identity()),
                type_,
                index
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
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
        <A as Recorded>::record(format!(
            "{}(type_={:?}, start_index={:?}, num_queries={:?}, aligned_destination_buffer_offset={:?})",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA,
            type_,
            start_index,
            num_queries,
            aligned_destination_buffer_offset
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(query_heap={:?}, type_={:?}, start_index={:?}, num_queries={:?}, destination_buffer={:?}, aligned_destination_buffer_offset={:?})",
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA,
                named(direct3d_12::names::QUERY_HEAP_KIND, query_heap.identity()),
                type_,
                start_index,
                num_queries,
                named(
                    direct3d_12::names::RESOURCE_KIND,
                    destination_buffer.identity()
                ),
                aligned_destination_buffer_offset
            ),
            &format!(
                " on {}",
                named(
                    direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                    self.identity()
                )
            ),
        );
    }
}

impl<A: Recorded> direct3d_12::CommandList for RecordedGraphicsCommandList<A> {}

impl<A: Recorded> direct3d_12::DeviceChild for RecordedGraphicsCommandList<A> {}

impl<A: Recorded> direct3d_12::Object for RecordedGraphicsCommandList<A> {
    type Api = A;
}

impl<A: Recorded> direct3d_12::PipelineState for RecordedPipelineState<A> {}

impl<A: Recorded> direct3d_12::Pageable for RecordedPipelineState<A> {}

impl<A: Recorded> direct3d_12::DeviceChild for RecordedPipelineState<A> {}

impl<A: Recorded> direct3d_12::Object for RecordedPipelineState<A> {
    type Api = A;
}

impl<A: Recorded> direct3d_12::QueryHeap for RecordedQueryHeap<A> {}

impl<A: Recorded> direct3d_12::Pageable for RecordedQueryHeap<A> {}

impl<A: Recorded> direct3d_12::DeviceChild for RecordedQueryHeap<A> {}

impl<A: Recorded> direct3d_12::Object for RecordedQueryHeap<A> {
    type Api = A;
}

impl<A: Recorded> direct3d_12::Resource for RecordedResource<A> {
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
        <A as Recorded>::record(format!(
            "{}(subresource={:?})",
            direct3d_12::names::ID3D12_RESOURCE_MAP,
            subresource
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(subresource={:?}, read_range={:?})",
                direct3d_12::names::ID3D12_RESOURCE_MAP,
                subresource,
                read_range
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::RESOURCE_KIND, self.identity())
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(direct3d_12::names::ID3D12_RESOURCE_MAP));
        }
        Ok(RecordedBytes::lent())
    }
    fn unmap(&self, subresource: u32, written_range: Option<&direct3d_12::structures::Range>) {
        let _ = &subresource;
        let _ = &written_range;
        RecordedBytes::unmapped();
        <A as Recorded>::record(format!(
            "{}(subresource={:?})",
            direct3d_12::names::ID3D12_RESOURCE_UNMAP,
            subresource
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(subresource={:?}, written_range={:?})",
                direct3d_12::names::ID3D12_RESOURCE_UNMAP,
                subresource,
                written_range
            ),
            &format!(
                " on {}",
                named(direct3d_12::names::RESOURCE_KIND, self.identity())
            ),
        );
    }
    fn get_desc(&self) -> direct3d_12::structures::ResourceDesc {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(direct3d_12::names::ID3D12_RESOURCE_GET_DESC));
        <A as Recorded>::record_arguments(
            called(direct3d_12::names::ID3D12_RESOURCE_GET_DESC),
            &format!(
                " on {}",
                named(direct3d_12::names::RESOURCE_KIND, self.identity())
            ),
        );
        direct3d_12::structures::ResourceDesc {
            dimension: direct3d_12::enumerations::ResourceDimension(drawn.draw()),
            alignment: drawn.draw::<u64>(),
            width: drawn.draw::<u64>(),
            height: drawn.draw::<u32>(),
            depth_or_array_size: drawn.draw::<u16>(),
            mip_levels: drawn.draw::<u16>(),
            format: directx_graphics_infrastructure::enumerations::Format(drawn.draw()),
            sample_desc: directx_graphics_infrastructure::structures::SampleDesc {
                count: drawn.draw::<u32>(),
                quality: drawn.draw::<u32>(),
            },
            layout: direct3d_12::enumerations::TextureLayout(drawn.draw()),
            flags: direct3d_12::enumerations::ResourceFlags(drawn.draw()),
        }
    }
}

impl<A: Recorded> direct3d_12::Pageable for RecordedResource<A> {}

impl<A: Recorded> direct3d_12::DeviceChild for RecordedResource<A> {}

impl<A: Recorded> direct3d_12::Object for RecordedResource<A> {
    type Api = A;
}

impl<A: Recorded> direct3d_12::RootSignature for RecordedRootSignature<A> {}

impl<A: Recorded> direct3d_12::DeviceChild for RecordedRootSignature<A> {}

impl<A: Recorded> direct3d_12::Object for RecordedRootSignature<A> {
    type Api = A;
}

/// The recorder's library: `Direct3D12` and every API it extends.
#[derive(Clone, Copy, Debug, Default)]
pub struct Recorder;

impl direct3d_12::Direct3D12 for Recorder {
    type CommandAllocator = RecordedCommandAllocator<Self>;
    type CommandQueue = RecordedCommandQueue<Self>;
    type DescriptorHeap = RecordedDescriptorHeap<Self>;
    type Device = RecordedDevice<Self>;
    type Fence = RecordedFence<Self>;
    type GraphicsCommandList = RecordedGraphicsCommandList<Self>;
    type PipelineState = RecordedPipelineState<Self>;
    type QueryHeap = RecordedQueryHeap<Self>;
    type Resource = RecordedResource<Self>;
    type RootSignature = RecordedRootSignature<Self>;
    type Mapped = RecordedBytes;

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
        record_arguments(
            format!(
                "{}(adapter={:?}, minimum_feature_level={:?}, riid={:?})",
                direct3d_12::names::D3D12_CREATE_DEVICE,
                adapter.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| match &object {
                        direct3d_12::UnknownRef::CommandAllocator(x) =>
                            named(direct3d_12::names::COMMAND_ALLOCATOR_KIND, x.identity()),
                        direct3d_12::UnknownRef::CommandQueue(x) =>
                            named(direct3d_12::names::COMMAND_QUEUE_KIND, x.identity()),
                        direct3d_12::UnknownRef::DescriptorHeap(x) =>
                            named(direct3d_12::names::DESCRIPTOR_HEAP_KIND, x.identity()),
                        direct3d_12::UnknownRef::Device(x) =>
                            named(direct3d_12::names::DEVICE_KIND, x.identity()),
                        direct3d_12::UnknownRef::Fence(x) =>
                            named(direct3d_12::names::FENCE_KIND, x.identity()),
                        direct3d_12::UnknownRef::GraphicsCommandList(x) =>
                            named(direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND, x.identity()),
                        direct3d_12::UnknownRef::PipelineState(x) =>
                            named(direct3d_12::names::PIPELINE_STATE_KIND, x.identity()),
                        direct3d_12::UnknownRef::QueryHeap(x) =>
                            named(direct3d_12::names::QUERY_HEAP_KIND, x.identity()),
                        direct3d_12::UnknownRef::Resource(x) =>
                            named(direct3d_12::names::RESOURCE_KIND, x.identity()),
                        direct3d_12::UnknownRef::RootSignature(x) =>
                            named(direct3d_12::names::ROOT_SIGNATURE_KIND, x.identity()),
                        direct3d_12::UnknownRef::Unknown(_) => "foreign".to_string(),
                    }
                ),
                minimum_feature_level,
                riid
            ),
            "",
        );
        if answering_failures() {
            return Err(failure_of(direct3d_12::names::D3D12_CREATE_DEVICE));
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
                direct3d_12::UnknownObject::CommandAllocator(RecordedCommandAllocator::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::CommandQueue(RecordedCommandQueue::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::DescriptorHeap(RecordedDescriptorHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Device(RecordedDevice::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_FENCE,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Fence(RecordedFence::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                direct3d_12::constants::IID_ID3D12_OBJECT,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::GraphicsCommandList(RecordedGraphicsCommandList::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::PipelineState(RecordedPipelineState::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::QueryHeap(RecordedQueryHeap::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_PAGEABLE,
                direct3d_12::constants::IID_ID3D12_RESOURCE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::Resource(RecordedResource::new())
            } else if [
                direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
                direct3d_12::constants::IID_ID3D12_OBJECT,
                direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
            ]
            .contains(riid)
            {
                direct3d_12::UnknownObject::RootSignature(RecordedRootSignature::new())
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl Recorded for Recorder {
    fn record(call: String) {
        record(call);
    }
    fn record_arguments(call: String, receiver: &str) {
        record_arguments(call, receiver);
    }
    fn answered_list_length() -> u32 {
        answered_list_length()
    }
    fn answering_failures() -> bool {
        answering_failures()
    }
    fn answering_none() -> bool {
        answering_none()
    }
    fn answering_last_none() -> bool {
        answering_last_none()
    }
    fn answered_short_by() -> u32 {
        answered_short_by()
    }
}

impl direct3d_common::Direct3DCommon for Recorder {
    type Blob = direct3d_common_recorder::RecordedBlob<Self>;
    type DestructionNotifier = direct3d_common_recorder::RecordedDestructionNotifier<Self>;
}

impl direct3d_common_recorder::Recorded for Recorder {
    fn record(call: String) {
        record(call);
    }
    fn record_arguments(call: String, receiver: &str) {
        record_arguments(call, receiver);
    }
    fn answered_list_length() -> u32 {
        answered_list_length()
    }
    fn answering_failures() -> bool {
        answering_failures()
    }
    fn answering_none() -> bool {
        answering_none()
    }
    fn answering_last_none() -> bool {
        answering_last_none()
    }
    fn answered_short_by() -> u32 {
        answered_short_by()
    }
}

/// An object's kind and identity as the log of arguments shows them: `IDENTITY_MARK`, the kind, `@`, the identity.
fn named(kind: &str, identity: u64) -> String {
    let mut name = String::from(IDENTITY_MARK);
    name.push_str(kind);
    name.push('@');
    name.push_str(&identity.to_string());
    name
}

#[cfg(test)]
#[path = "bytes_tests.rs"]
mod bytes_tests;
