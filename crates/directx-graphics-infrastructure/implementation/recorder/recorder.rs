//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! A recording implementation of directx-graphics-infrastructure's traits, for tests only: every call is logged by its place, with the values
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

/// A recorded object of the kind `Adapter`.
pub struct RecordedAdapter<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedAdapter<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedAdapter<A> {
        RecordedAdapter {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedAdapter<A> {
    fn clone(&self) -> RecordedAdapter<A> {
        RecordedAdapter {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedAdapter<A> {
    fn eq(&self, other: &RecordedAdapter<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedAdapter<A> {}

impl<A> Hash for RecordedAdapter<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedAdapter<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedAdapter")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `Debug`.
pub struct RecordedDebug<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedDebug<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedDebug<A> {
        RecordedDebug {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedDebug<A> {
    fn clone(&self) -> RecordedDebug<A> {
        RecordedDebug {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedDebug<A> {
    fn eq(&self, other: &RecordedDebug<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedDebug<A> {}

impl<A> Hash for RecordedDebug<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedDebug<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedDebug")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `DecodeSwapChain`.
pub struct RecordedDecodeSwapChain<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedDecodeSwapChain<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedDecodeSwapChain<A> {
        RecordedDecodeSwapChain {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedDecodeSwapChain<A> {
    fn clone(&self) -> RecordedDecodeSwapChain<A> {
        RecordedDecodeSwapChain {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedDecodeSwapChain<A> {
    fn eq(&self, other: &RecordedDecodeSwapChain<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedDecodeSwapChain<A> {}

impl<A> Hash for RecordedDecodeSwapChain<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedDecodeSwapChain<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedDecodeSwapChain")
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
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedDevice<A> {
        RecordedDevice {
            live: Live::new(),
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

/// A recorded object of the kind `DisplayControl`.
pub struct RecordedDisplayControl<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedDisplayControl<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedDisplayControl<A> {
        RecordedDisplayControl {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedDisplayControl<A> {
    fn clone(&self) -> RecordedDisplayControl<A> {
        RecordedDisplayControl {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedDisplayControl<A> {
    fn eq(&self, other: &RecordedDisplayControl<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedDisplayControl<A> {}

impl<A> Hash for RecordedDisplayControl<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedDisplayControl<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedDisplayControl")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `Factory`.
pub struct RecordedFactory<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedFactory<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedFactory<A> {
        RecordedFactory {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedFactory<A> {
    fn clone(&self) -> RecordedFactory<A> {
        RecordedFactory {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedFactory<A> {
    fn eq(&self, other: &RecordedFactory<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedFactory<A> {}

impl<A> Hash for RecordedFactory<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedFactory<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedFactory")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `FactoryMedia`.
pub struct RecordedFactoryMedia<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedFactoryMedia<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedFactoryMedia<A> {
        RecordedFactoryMedia {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedFactoryMedia<A> {
    fn clone(&self) -> RecordedFactoryMedia<A> {
        RecordedFactoryMedia {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedFactoryMedia<A> {
    fn eq(&self, other: &RecordedFactoryMedia<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedFactoryMedia<A> {}

impl<A> Hash for RecordedFactoryMedia<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedFactoryMedia<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedFactoryMedia")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `InfoQueue`.
pub struct RecordedInfoQueue<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedInfoQueue<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedInfoQueue<A> {
        RecordedInfoQueue {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedInfoQueue<A> {
    fn clone(&self) -> RecordedInfoQueue<A> {
        RecordedInfoQueue {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedInfoQueue<A> {
    fn eq(&self, other: &RecordedInfoQueue<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedInfoQueue<A> {}

impl<A> Hash for RecordedInfoQueue<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedInfoQueue<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedInfoQueue")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `KeyedMutex`.
pub struct RecordedKeyedMutex<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedKeyedMutex<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedKeyedMutex<A> {
        RecordedKeyedMutex {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedKeyedMutex<A> {
    fn clone(&self) -> RecordedKeyedMutex<A> {
        RecordedKeyedMutex {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedKeyedMutex<A> {
    fn eq(&self, other: &RecordedKeyedMutex<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedKeyedMutex<A> {}

impl<A> Hash for RecordedKeyedMutex<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedKeyedMutex<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedKeyedMutex")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `Output`.
pub struct RecordedOutput<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedOutput<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedOutput<A> {
        RecordedOutput {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedOutput<A> {
    fn clone(&self) -> RecordedOutput<A> {
        RecordedOutput {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedOutput<A> {
    fn eq(&self, other: &RecordedOutput<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedOutput<A> {}

impl<A> Hash for RecordedOutput<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedOutput<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedOutput")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `OutputDuplication`.
pub struct RecordedOutputDuplication<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedOutputDuplication<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedOutputDuplication<A> {
        RecordedOutputDuplication {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedOutputDuplication<A> {
    fn clone(&self) -> RecordedOutputDuplication<A> {
        RecordedOutputDuplication {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedOutputDuplication<A> {
    fn eq(&self, other: &RecordedOutputDuplication<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedOutputDuplication<A> {}

impl<A> Hash for RecordedOutputDuplication<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedOutputDuplication<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedOutputDuplication")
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
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedResource<A> {
        RecordedResource {
            live: Live::new(),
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

/// A recorded object of the kind `Surface`.
pub struct RecordedSurface<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedSurface<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedSurface<A> {
        RecordedSurface {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedSurface<A> {
    fn clone(&self) -> RecordedSurface<A> {
        RecordedSurface {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedSurface<A> {
    fn eq(&self, other: &RecordedSurface<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedSurface<A> {}

impl<A> Hash for RecordedSurface<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedSurface<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedSurface")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `SwapChain`.
pub struct RecordedSwapChain<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedSwapChain<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedSwapChain<A> {
        RecordedSwapChain {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedSwapChain<A> {
    fn clone(&self) -> RecordedSwapChain<A> {
        RecordedSwapChain {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedSwapChain<A> {
    fn eq(&self, other: &RecordedSwapChain<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedSwapChain<A> {}

impl<A> Hash for RecordedSwapChain<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedSwapChain<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedSwapChain")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `SwapChainMedia`.
pub struct RecordedSwapChainMedia<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedSwapChainMedia<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedSwapChainMedia<A> {
        RecordedSwapChainMedia {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedSwapChainMedia<A> {
    fn clone(&self) -> RecordedSwapChainMedia<A> {
        RecordedSwapChainMedia {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedSwapChainMedia<A> {
    fn eq(&self, other: &RecordedSwapChainMedia<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedSwapChainMedia<A> {}

impl<A> Hash for RecordedSwapChainMedia<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedSwapChainMedia<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedSwapChainMedia")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `GraphicsAnalysis`.
pub struct RecordedGraphicsAnalysis<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedGraphicsAnalysis<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedGraphicsAnalysis<A> {
        RecordedGraphicsAnalysis {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedGraphicsAnalysis<A> {
    fn clone(&self) -> RecordedGraphicsAnalysis<A> {
        RecordedGraphicsAnalysis {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedGraphicsAnalysis<A> {
    fn eq(&self, other: &RecordedGraphicsAnalysis<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedGraphicsAnalysis<A> {}

impl<A> Hash for RecordedGraphicsAnalysis<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedGraphicsAnalysis<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedGraphicsAnalysis")
            .field(&self.live.0)
            .finish()
    }
}

/// An API value whose objects are this recorder's.
pub trait Recorded:
    directx_graphics_infrastructure::DirectXGraphicsInfrastructure<
        Adapter = RecordedAdapter<Self>,
        Debug = RecordedDebug<Self>,
        DecodeSwapChain = RecordedDecodeSwapChain<Self>,
        Device = RecordedDevice<Self>,
        DisplayControl = RecordedDisplayControl<Self>,
        Factory = RecordedFactory<Self>,
        FactoryMedia = RecordedFactoryMedia<Self>,
        InfoQueue = RecordedInfoQueue<Self>,
        KeyedMutex = RecordedKeyedMutex<Self>,
        Output = RecordedOutput<Self>,
        OutputDuplication = RecordedOutputDuplication<Self>,
        Resource = RecordedResource<Self>,
        Surface = RecordedSurface<Self>,
        SwapChain = RecordedSwapChain<Self>,
        SwapChainMedia = RecordedSwapChainMedia<Self>,
        GraphicsAnalysis = RecordedGraphicsAnalysis<Self>,
    >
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
    /// The `Buffer` a getter of one answers when a test asked for one (`answer_bound`), else none.
    fn made_buffer()
    -> Option<<Self as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Buffer>;
}

impl<A: Recorded> directx_graphics_infrastructure::Adapter4 for RecordedAdapter<A> {
    fn get_desc3(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc3,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_ADAPTER4_GET_DESC3,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_ADAPTER4_GET_DESC3),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::ADAPTER_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_ADAPTER4_GET_DESC3,
            ));
        }
        Ok(directx_graphics_infrastructure::structures::AdapterDesc3 {
            description: core::array::from_fn(|_| drawn.draw::<u16>()),
            vendor_id: drawn.draw::<u32>(),
            device_id: drawn.draw::<u32>(),
            sub_sys_id: drawn.draw::<u32>(),
            revision: drawn.draw::<u32>(),
            dedicated_video_memory: drawn.draw::<usize>(),
            dedicated_system_memory: drawn.draw::<usize>(),
            shared_system_memory: drawn.draw::<usize>(),
            adapter_luid: component_object_model::structures::Luid {
                low_part: drawn.draw::<u32>(),
                high_part: drawn.draw::<i32>(),
            },
            flags: directx_graphics_infrastructure::enumerations::AdapterFlag3(drawn.draw()),
            graphics_preemption_granularity:
                directx_graphics_infrastructure::enumerations::GraphicsPreemptionGranularity(
                    drawn.draw(),
                ),
            compute_preemption_granularity:
                directx_graphics_infrastructure::enumerations::ComputePreemptionGranularity(
                    drawn.draw(),
                ),
        })
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Adapter3 for RecordedAdapter<A> {
    fn register_hardware_content_protection_teardown_status_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &h_event;
        <A as Recorded>::record(format!("{}(h_event={:?})", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_REGISTER_HARDWARE_CONTENT_PROTECTION_TEARDOWN_STATUS_EVENT, h_event));
        <A as Recorded>::record_arguments(format!("{}(h_event={:?})", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_REGISTER_HARDWARE_CONTENT_PROTECTION_TEARDOWN_STATUS_EVENT, h_event), &format!(" on {}", named(directx_graphics_infrastructure::names::ADAPTER_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_ADAPTER3_REGISTER_HARDWARE_CONTENT_PROTECTION_TEARDOWN_STATUS_EVENT));
        }
        Ok(drawn.draw::<u32>())
    }
    fn unregister_hardware_content_protection_teardown_status(&self, dw_cookie: u32) {
        let _ = &dw_cookie;
        <A as Recorded>::record(format!("{}(dw_cookie={:?})", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_UNREGISTER_HARDWARE_CONTENT_PROTECTION_TEARDOWN_STATUS, dw_cookie));
        <A as Recorded>::record_arguments(format!("{}(dw_cookie={:?})", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_UNREGISTER_HARDWARE_CONTENT_PROTECTION_TEARDOWN_STATUS, dw_cookie), &format!(" on {}", named(directx_graphics_infrastructure::names::ADAPTER_KIND, self.identity())));
    }
    fn query_video_memory_info(
        &self,
        node_index: u32,
        memory_segment_group: directx_graphics_infrastructure::enumerations::MemorySegmentGroup,
    ) -> Result<
        directx_graphics_infrastructure::structures::QueryVideoMemoryInfo,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &node_index;
        let _ = &memory_segment_group;
        <A as Recorded>::record(format!(
            "{}(node_index={:?}, memory_segment_group={:?})",
            directx_graphics_infrastructure::names::IDXGI_ADAPTER3_QUERY_VIDEO_MEMORY_INFO,
            node_index,
            memory_segment_group
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(node_index={:?}, memory_segment_group={:?})",
                directx_graphics_infrastructure::names::IDXGI_ADAPTER3_QUERY_VIDEO_MEMORY_INFO,
                node_index,
                memory_segment_group
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::ADAPTER_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_ADAPTER3_QUERY_VIDEO_MEMORY_INFO,
            ));
        }
        Ok(
            directx_graphics_infrastructure::structures::QueryVideoMemoryInfo {
                budget: drawn.draw::<u64>(),
                current_usage: drawn.draw::<u64>(),
                available_for_reservation: drawn.draw::<u64>(),
                current_reservation: drawn.draw::<u64>(),
            },
        )
    }
    fn set_video_memory_reservation(
        &self,
        node_index: u32,
        memory_segment_group: directx_graphics_infrastructure::enumerations::MemorySegmentGroup,
        reservation: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &node_index;
        let _ = &memory_segment_group;
        let _ = &reservation;
        <A as Recorded>::record(format!(
            "{}(node_index={:?}, memory_segment_group={:?}, reservation={:?})",
            directx_graphics_infrastructure::names::IDXGI_ADAPTER3_SET_VIDEO_MEMORY_RESERVATION,
            node_index,
            memory_segment_group,
            reservation
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(node_index={:?}, memory_segment_group={:?}, reservation={:?})",
                directx_graphics_infrastructure::names::IDXGI_ADAPTER3_SET_VIDEO_MEMORY_RESERVATION,
                node_index,
                memory_segment_group,
                reservation
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::ADAPTER_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_ADAPTER3_SET_VIDEO_MEMORY_RESERVATION,
            ));
        }
        Ok(())
    }
    fn register_video_memory_budget_change_notification_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &h_event;
        <A as Recorded>::record(format!("{}(h_event={:?})", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_REGISTER_VIDEO_MEMORY_BUDGET_CHANGE_NOTIFICATION_EVENT, h_event));
        <A as Recorded>::record_arguments(format!("{}(h_event={:?})", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_REGISTER_VIDEO_MEMORY_BUDGET_CHANGE_NOTIFICATION_EVENT, h_event), &format!(" on {}", named(directx_graphics_infrastructure::names::ADAPTER_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_ADAPTER3_REGISTER_VIDEO_MEMORY_BUDGET_CHANGE_NOTIFICATION_EVENT));
        }
        Ok(drawn.draw::<u32>())
    }
    fn unregister_video_memory_budget_change_notification(&self, dw_cookie: u32) {
        let _ = &dw_cookie;
        <A as Recorded>::record(format!("{}(dw_cookie={:?})", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_UNREGISTER_VIDEO_MEMORY_BUDGET_CHANGE_NOTIFICATION, dw_cookie));
        <A as Recorded>::record_arguments(format!("{}(dw_cookie={:?})", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_UNREGISTER_VIDEO_MEMORY_BUDGET_CHANGE_NOTIFICATION, dw_cookie), &format!(" on {}", named(directx_graphics_infrastructure::names::ADAPTER_KIND, self.identity())));
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Adapter2 for RecordedAdapter<A> {
    fn get_desc2(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc2,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_ADAPTER2_GET_DESC2,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_ADAPTER2_GET_DESC2),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::ADAPTER_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_ADAPTER2_GET_DESC2,
            ));
        }
        Ok(directx_graphics_infrastructure::structures::AdapterDesc2 {
            description: core::array::from_fn(|_| drawn.draw::<u16>()),
            vendor_id: drawn.draw::<u32>(),
            device_id: drawn.draw::<u32>(),
            sub_sys_id: drawn.draw::<u32>(),
            revision: drawn.draw::<u32>(),
            dedicated_video_memory: drawn.draw::<usize>(),
            dedicated_system_memory: drawn.draw::<usize>(),
            shared_system_memory: drawn.draw::<usize>(),
            adapter_luid: component_object_model::structures::Luid {
                low_part: drawn.draw::<u32>(),
                high_part: drawn.draw::<i32>(),
            },
            flags: drawn.draw::<u32>(),
            graphics_preemption_granularity:
                directx_graphics_infrastructure::enumerations::GraphicsPreemptionGranularity(
                    drawn.draw(),
                ),
            compute_preemption_granularity:
                directx_graphics_infrastructure::enumerations::ComputePreemptionGranularity(
                    drawn.draw(),
                ),
        })
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Adapter1 for RecordedAdapter<A> {
    fn get_desc1(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc1,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_ADAPTER1_GET_DESC1,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_ADAPTER1_GET_DESC1),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::ADAPTER_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_ADAPTER1_GET_DESC1,
            ));
        }
        Ok(directx_graphics_infrastructure::structures::AdapterDesc1 {
            description: core::array::from_fn(|_| drawn.draw::<u16>()),
            vendor_id: drawn.draw::<u32>(),
            device_id: drawn.draw::<u32>(),
            sub_sys_id: drawn.draw::<u32>(),
            revision: drawn.draw::<u32>(),
            dedicated_video_memory: drawn.draw::<usize>(),
            dedicated_system_memory: drawn.draw::<usize>(),
            shared_system_memory: drawn.draw::<usize>(),
            adapter_luid: component_object_model::structures::Luid {
                low_part: drawn.draw::<u32>(),
                high_part: drawn.draw::<i32>(),
            },
            flags: drawn.draw::<u32>(),
        })
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Adapter for RecordedAdapter<A> {
    fn enum_outputs(
        &self,
        output: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        component_object_model::structures::HResult,
    > {
        let _ = &output;
        <A as Recorded>::record(format!(
            "{}(output={:?})",
            directx_graphics_infrastructure::names::IDXGI_ADAPTER_ENUM_OUTPUTS,
            output
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(output={:?})",
                directx_graphics_infrastructure::names::IDXGI_ADAPTER_ENUM_OUTPUTS,
                output
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::ADAPTER_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_ADAPTER_ENUM_OUTPUTS,
            ));
        }
        Ok(RecordedOutput::new())
    }
    fn get_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_ADAPTER_GET_DESC,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_ADAPTER_GET_DESC),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::ADAPTER_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_ADAPTER_GET_DESC,
            ));
        }
        Ok(directx_graphics_infrastructure::structures::AdapterDesc {
            description: core::array::from_fn(|_| drawn.draw::<u16>()),
            vendor_id: drawn.draw::<u32>(),
            device_id: drawn.draw::<u32>(),
            sub_sys_id: drawn.draw::<u32>(),
            revision: drawn.draw::<u32>(),
            dedicated_video_memory: drawn.draw::<usize>(),
            dedicated_system_memory: drawn.draw::<usize>(),
            shared_system_memory: drawn.draw::<usize>(),
            adapter_luid: component_object_model::structures::Luid {
                low_part: drawn.draw::<u32>(),
                high_part: drawn.draw::<i32>(),
            },
        })
    }
    fn check_interface_support(
        &self,
        interface_name: &component_object_model::structures::Guid,
    ) -> Result<i64, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &interface_name;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_ADAPTER_CHECK_INTERFACE_SUPPORT,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(interface_name={:?})",
                directx_graphics_infrastructure::names::IDXGI_ADAPTER_CHECK_INTERFACE_SUPPORT,
                interface_name
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::ADAPTER_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_ADAPTER_CHECK_INTERFACE_SUPPORT,
            ));
        }
        Ok(drawn.draw::<i64>())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Object for RecordedAdapter<A> {
    type Api = A;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                name,
                data
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::ADAPTER_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            ));
        }
        Ok(())
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &unknown;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, unknown={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                name,
                unknown.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| match &object {
                        directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                            directx_graphics_infrastructure::names::ADAPTER_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                            directx_graphics_infrastructure::names::DEBUG_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                            directx_graphics_infrastructure::names::DEVICE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                            directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                            directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                            directx_graphics_infrastructure::names::RESOURCE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                            directx_graphics_infrastructure::names::SURFACE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                            directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                            "foreign".to_string(),
                    }
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::ADAPTER_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            ));
        }
        Ok(())
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
                name,
                data.as_ref().map(|held| byte_count(held))
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::ADAPTER_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::ADAPTER_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Debug1 for RecordedDebug<A> {
    fn enable_leak_tracking_for_thread(&self) {
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DEBUG1_ENABLE_LEAK_TRACKING_FOR_THREAD,
        ));
        <A as Recorded>::record_arguments(called(directx_graphics_infrastructure::names::IDXGI_DEBUG1_ENABLE_LEAK_TRACKING_FOR_THREAD), &format!(" on {}", named(directx_graphics_infrastructure::names::DEBUG_KIND, self.identity())));
    }
    fn disable_leak_tracking_for_thread(&self) {
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DEBUG1_DISABLE_LEAK_TRACKING_FOR_THREAD,
        ));
        <A as Recorded>::record_arguments(called(directx_graphics_infrastructure::names::IDXGI_DEBUG1_DISABLE_LEAK_TRACKING_FOR_THREAD), &format!(" on {}", named(directx_graphics_infrastructure::names::DEBUG_KIND, self.identity())));
    }
    fn is_leak_tracking_enabled_for_thread(&self) -> bool {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(directx_graphics_infrastructure::names::IDXGI_DEBUG1_IS_LEAK_TRACKING_ENABLED_FOR_THREAD));
        <A as Recorded>::record_arguments(called(directx_graphics_infrastructure::names::IDXGI_DEBUG1_IS_LEAK_TRACKING_ENABLED_FOR_THREAD), &format!(" on {}", named(directx_graphics_infrastructure::names::DEBUG_KIND, self.identity())));
        drawn.truth()
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Debug for RecordedDebug<A> {
    fn report_live_objects(
        &self,
        apiid: component_object_model::structures::Guid,
        flags: directx_graphics_infrastructure::enumerations::DebugRloFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &apiid;
        let _ = &flags;
        <A as Recorded>::record(format!(
            "{}(apiid={:?}, flags={:?})",
            directx_graphics_infrastructure::names::IDXGI_DEBUG_REPORT_LIVE_OBJECTS,
            apiid,
            flags
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(apiid={:?}, flags={:?})",
                directx_graphics_infrastructure::names::IDXGI_DEBUG_REPORT_LIVE_OBJECTS,
                apiid,
                flags
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEBUG_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEBUG_REPORT_LIVE_OBJECTS,
            ));
        }
        Ok(())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::DecodeSwapChain for RecordedDecodeSwapChain<A> {
    fn present_buffer(
        &self,
        buffer_to_present: u32,
        sync_interval: u32,
        flags: directx_graphics_infrastructure::enumerations::Present,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &buffer_to_present;
        let _ = &sync_interval;
        let _ = &flags;
        <A as Recorded>::record(format!(
            "{}(buffer_to_present={:?}, sync_interval={:?}, flags={:?})",
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_PRESENT_BUFFER,
            buffer_to_present,
            sync_interval,
            flags
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(buffer_to_present={:?}, sync_interval={:?}, flags={:?})",
                directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_PRESENT_BUFFER,
                buffer_to_present,
                sync_interval,
                flags
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_PRESENT_BUFFER,
            ));
        }
        Ok(())
    }
    fn set_source_rect(
        &self,
        rect: &component_object_model::structures::Rect,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &rect;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_SOURCE_RECT,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(rect={:?})",
                directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_SOURCE_RECT,
                rect
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_SOURCE_RECT,
            ));
        }
        Ok(())
    }
    fn set_target_rect(
        &self,
        rect: &component_object_model::structures::Rect,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &rect;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_TARGET_RECT,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(rect={:?})",
                directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_TARGET_RECT,
                rect
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_TARGET_RECT,
            ));
        }
        Ok(())
    }
    fn set_dest_size(
        &self,
        width: u32,
        height: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &width;
        let _ = &height;
        <A as Recorded>::record(format!(
            "{}(width={:?}, height={:?})",
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_DEST_SIZE,
            width,
            height
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(width={:?}, height={:?})",
                directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_DEST_SIZE,
                width,
                height
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_DEST_SIZE,
            ));
        }
        Ok(())
    }
    fn get_source_rect(
        &self,
    ) -> Result<component_object_model::structures::Rect, component_object_model::structures::HResult>
    {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_SOURCE_RECT,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_SOURCE_RECT),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_SOURCE_RECT,
            ));
        }
        Ok(component_object_model::structures::Rect {
            left: drawn.draw::<i32>(),
            top: drawn.draw::<i32>(),
            right: drawn.draw::<i32>(),
            bottom: drawn.draw::<i32>(),
        })
    }
    fn get_target_rect(
        &self,
    ) -> Result<component_object_model::structures::Rect, component_object_model::structures::HResult>
    {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_TARGET_RECT,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_TARGET_RECT),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_TARGET_RECT,
            ));
        }
        Ok(component_object_model::structures::Rect {
            left: drawn.draw::<i32>(),
            top: drawn.draw::<i32>(),
            right: drawn.draw::<i32>(),
            bottom: drawn.draw::<i32>(),
        })
    }
    fn get_dest_size(&self) -> Result<(u32, u32), component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_DEST_SIZE,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_DEST_SIZE),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_DEST_SIZE,
            ));
        }
        Ok((drawn.draw::<u32>(), drawn.draw::<u32>()))
    }
    fn set_color_space(
        &self,
        color_space: directx_graphics_infrastructure::enumerations::MultiplaneOverlayYcbcrFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &color_space;
        <A as Recorded>::record(format!(
            "{}(color_space={:?})",
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_COLOR_SPACE,
            color_space
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(color_space={:?})",
                directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_COLOR_SPACE,
                color_space
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_COLOR_SPACE,
            ));
        }
        Ok(())
    }
    fn get_color_space(
        &self,
    ) -> directx_graphics_infrastructure::enumerations::MultiplaneOverlayYcbcrFlags {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_COLOR_SPACE,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_COLOR_SPACE),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        directx_graphics_infrastructure::enumerations::MultiplaneOverlayYcbcrFlags(drawn.draw())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Device4 for RecordedDevice<A> {
    fn offer_resources1(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
        priority: directx_graphics_infrastructure::enumerations::OfferResourcePriority,
        flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &resources;
        let _ = &priority;
        let _ = &flags;
        <A as Recorded>::record(format!(
            "{}(priority={:?}, flags={:?})",
            directx_graphics_infrastructure::names::IDXGI_DEVICE4_OFFER_RESOURCES1,
            priority,
            flags
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(resources={:?}, priority={:?}, flags={:?})",
                directx_graphics_infrastructure::names::IDXGI_DEVICE4_OFFER_RESOURCES1,
                resources
                    .iter()
                    .map(|item| item.as_ref().map_or_else(
                        || "none".to_string(),
                        |object| named(
                            directx_graphics_infrastructure::names::RESOURCE_KIND,
                            object.identity()
                        )
                    ))
                    .collect::<Vec<_>>(),
                priority,
                flags
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE4_OFFER_RESOURCES1,
            ));
        }
        Ok(())
    }
    fn reclaim_resources1(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
    ) -> Result<
        Vec<directx_graphics_infrastructure::enumerations::ReclaimResourceResults>,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &resources;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DEVICE4_RECLAIM_RESOURCES1,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(resources={:?})",
                directx_graphics_infrastructure::names::IDXGI_DEVICE4_RECLAIM_RESOURCES1,
                resources
                    .iter()
                    .map(|item| item.as_ref().map_or_else(
                        || "none".to_string(),
                        |object| named(
                            directx_graphics_infrastructure::names::RESOURCE_KIND,
                            object.identity()
                        )
                    ))
                    .collect::<Vec<_>>()
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE4_RECLAIM_RESOURCES1,
            ));
        }
        Ok((0..2_u32)
            .map(|_| {
                directx_graphics_infrastructure::enumerations::ReclaimResourceResults(drawn.draw())
            })
            .collect())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Device3 for RecordedDevice<A> {
    fn trim(&self) {
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DEVICE3_TRIM,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_DEVICE3_TRIM),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Device2 for RecordedDevice<A> {
    fn offer_resources(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
        priority: directx_graphics_infrastructure::enumerations::OfferResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &resources;
        let _ = &priority;
        <A as Recorded>::record(format!(
            "{}(priority={:?})",
            directx_graphics_infrastructure::names::IDXGI_DEVICE2_OFFER_RESOURCES,
            priority
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(resources={:?}, priority={:?})",
                directx_graphics_infrastructure::names::IDXGI_DEVICE2_OFFER_RESOURCES,
                resources
                    .iter()
                    .map(|item| item.as_ref().map_or_else(
                        || "none".to_string(),
                        |object| named(
                            directx_graphics_infrastructure::names::RESOURCE_KIND,
                            object.identity()
                        )
                    ))
                    .collect::<Vec<_>>(),
                priority
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE2_OFFER_RESOURCES,
            ));
        }
        Ok(())
    }
    fn reclaim_resources(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
    ) -> Result<Vec<bool>, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &resources;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DEVICE2_RECLAIM_RESOURCES,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(resources={:?})",
                directx_graphics_infrastructure::names::IDXGI_DEVICE2_RECLAIM_RESOURCES,
                resources
                    .iter()
                    .map(|item| item.as_ref().map_or_else(
                        || "none".to_string(),
                        |object| named(
                            directx_graphics_infrastructure::names::RESOURCE_KIND,
                            object.identity()
                        )
                    ))
                    .collect::<Vec<_>>()
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE2_RECLAIM_RESOURCES,
            ));
        }
        Ok((0..2_u32).map(|_| drawn.truth()).collect())
    }
    fn enqueue_set_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &h_event;
        <A as Recorded>::record(format!(
            "{}(h_event={:?})",
            directx_graphics_infrastructure::names::IDXGI_DEVICE2_ENQUEUE_SET_EVENT,
            h_event
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(h_event={:?})",
                directx_graphics_infrastructure::names::IDXGI_DEVICE2_ENQUEUE_SET_EVENT,
                h_event
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE2_ENQUEUE_SET_EVENT,
            ));
        }
        Ok(())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Device1 for RecordedDevice<A> {
    fn set_maximum_frame_latency(
        &self,
        max_latency: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &max_latency;
        <A as Recorded>::record(format!(
            "{}(max_latency={:?})",
            directx_graphics_infrastructure::names::IDXGI_DEVICE1_SET_MAXIMUM_FRAME_LATENCY,
            max_latency
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(max_latency={:?})",
                directx_graphics_infrastructure::names::IDXGI_DEVICE1_SET_MAXIMUM_FRAME_LATENCY,
                max_latency
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE1_SET_MAXIMUM_FRAME_LATENCY,
            ));
        }
        Ok(())
    }
    fn get_maximum_frame_latency(
        &self,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DEVICE1_GET_MAXIMUM_FRAME_LATENCY,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_DEVICE1_GET_MAXIMUM_FRAME_LATENCY),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE1_GET_MAXIMUM_FRAME_LATENCY,
            ));
        }
        Ok(drawn.draw::<u32>())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Device for RecordedDevice<A> {
    fn get_adapter(
        &self,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter,
        component_object_model::structures::HResult,
    > {
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DEVICE_GET_ADAPTER,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_DEVICE_GET_ADAPTER),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE_GET_ADAPTER,
            ));
        }
        Ok(RecordedAdapter::new())
    }
    fn create_surface(&self, desc: &directx_graphics_infrastructure::structures::SurfaceDesc, num_surfaces: u32, usage: directx_graphics_infrastructure::enumerations::Usage, shared_resource: Option<&directx_graphics_infrastructure::structures::SharedResource>) -> Result<Vec<Option<<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface>>, component_object_model::structures::HResult>{
        let _ = &desc;
        let _ = &num_surfaces;
        let _ = &usage;
        let _ = &shared_resource;
        <A as Recorded>::record(format!(
            "{}(num_surfaces={:?}, usage={:?})",
            directx_graphics_infrastructure::names::IDXGI_DEVICE_CREATE_SURFACE,
            num_surfaces,
            usage
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(desc={:?}, num_surfaces={:?}, usage={:?}, shared_resource={:?})",
                directx_graphics_infrastructure::names::IDXGI_DEVICE_CREATE_SURFACE,
                desc,
                num_surfaces,
                usage,
                shared_resource
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE_CREATE_SURFACE,
            ));
        }
        Ok(
            (1..=(num_surfaces).saturating_sub(<A as Recorded>::answered_short_by()))
                .map(|at| {
                    if <A as Recorded>::answering_none()
                        || <A as Recorded>::answering_last_none() && at == num_surfaces
                    {
                        None
                    } else {
                        Some(RecordedSurface::new())
                    }
                })
                .collect(),
        )
    }
    fn query_resource_residency(
        &self,
        resources: &[Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>],
    ) -> Result<
        Vec<directx_graphics_infrastructure::enumerations::Residency>,
        component_object_model::structures::HResult,
    > {
        let _ = &resources;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DEVICE_QUERY_RESOURCE_RESIDENCY,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(resources={:?})",
                directx_graphics_infrastructure::names::IDXGI_DEVICE_QUERY_RESOURCE_RESIDENCY,
                resources
                    .iter()
                    .map(|item| item.as_ref().map_or_else(
                        || "none".to_string(),
                        |object| match &object {
                            directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                                directx_graphics_infrastructure::names::ADAPTER_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                                directx_graphics_infrastructure::names::DEBUG_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) =>
                                named(
                                    directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                                    x.identity()
                                ),
                            directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                                directx_graphics_infrastructure::names::DEVICE_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::DisplayControl(x) =>
                                named(
                                    directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                                    x.identity()
                                ),
                            directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                                directx_graphics_infrastructure::names::FACTORY_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                                directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                                directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                                directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                                directx_graphics_infrastructure::names::OUTPUT_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) =>
                                named(
                                    directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                                    x.identity()
                                ),
                            directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                                directx_graphics_infrastructure::names::RESOURCE_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                                directx_graphics_infrastructure::names::SURFACE_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                                directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) =>
                                named(
                                    directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                                    x.identity()
                                ),
                            directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) =>
                                named(
                                    directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                                    x.identity()
                                ),
                            directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                                "foreign".to_string(),
                        }
                    ))
                    .collect::<Vec<_>>()
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE_QUERY_RESOURCE_RESIDENCY,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn set_gpu_thread_priority(
        &self,
        priority: i32,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &priority;
        <A as Recorded>::record(format!(
            "{}(priority={:?})",
            directx_graphics_infrastructure::names::IDXGI_DEVICE_SET_GPU_THREAD_PRIORITY,
            priority
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(priority={:?})",
                directx_graphics_infrastructure::names::IDXGI_DEVICE_SET_GPU_THREAD_PRIORITY,
                priority
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE_SET_GPU_THREAD_PRIORITY,
            ));
        }
        Ok(())
    }
    fn get_gpu_thread_priority(&self) -> Result<i32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DEVICE_GET_GPU_THREAD_PRIORITY,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_DEVICE_GET_GPU_THREAD_PRIORITY),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE_GET_GPU_THREAD_PRIORITY,
            ));
        }
        Ok(drawn.draw::<i32>())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Object for RecordedDevice<A> {
    type Api = A;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                name,
                data
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            ));
        }
        Ok(())
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &unknown;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, unknown={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                name,
                unknown.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| match &object {
                        directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                            directx_graphics_infrastructure::names::ADAPTER_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                            directx_graphics_infrastructure::names::DEBUG_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                            directx_graphics_infrastructure::names::DEVICE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                            directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                            directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                            directx_graphics_infrastructure::names::RESOURCE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                            directx_graphics_infrastructure::names::SURFACE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                            directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                            "foreign".to_string(),
                    }
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            ));
        }
        Ok(())
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
                name,
                data.as_ref().map(|held| byte_count(held))
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DEVICE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::DisplayControl for RecordedDisplayControl<A> {
    fn is_stereo_enabled(&self) -> bool {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DISPLAY_CONTROL_IS_STEREO_ENABLED,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_DISPLAY_CONTROL_IS_STEREO_ENABLED),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                    self.identity()
                )
            ),
        );
        drawn.truth()
    }
    fn set_stereo_enabled(&self, enabled: bool) {
        let _ = &enabled;
        <A as Recorded>::record(format!(
            "{}(enabled={:?})",
            directx_graphics_infrastructure::names::IDXGI_DISPLAY_CONTROL_SET_STEREO_ENABLED,
            enabled
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(enabled={:?})",
                directx_graphics_infrastructure::names::IDXGI_DISPLAY_CONTROL_SET_STEREO_ENABLED,
                enabled
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                    self.identity()
                )
            ),
        );
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Factory7 for RecordedFactory<A> {
    fn register_adapters_changed_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &h_event;
        <A as Recorded>::record(format!(
            "{}(h_event={:?})",
            directx_graphics_infrastructure::names::IDXGI_FACTORY7_REGISTER_ADAPTERS_CHANGED_EVENT,
            h_event
        ));
        <A as Recorded>::record_arguments(format!("{}(h_event={:?})", directx_graphics_infrastructure::names::IDXGI_FACTORY7_REGISTER_ADAPTERS_CHANGED_EVENT, h_event), &format!(" on {}", named(directx_graphics_infrastructure::names::FACTORY_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_FACTORY7_REGISTER_ADAPTERS_CHANGED_EVENT));
        }
        Ok(drawn.draw::<u32>())
    }
    fn unregister_adapters_changed_event(
        &self,
        dw_cookie: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &dw_cookie;
        <A as Recorded>::record(format!("{}(dw_cookie={:?})", directx_graphics_infrastructure::names::IDXGI_FACTORY7_UNREGISTER_ADAPTERS_CHANGED_EVENT, dw_cookie));
        <A as Recorded>::record_arguments(format!("{}(dw_cookie={:?})", directx_graphics_infrastructure::names::IDXGI_FACTORY7_UNREGISTER_ADAPTERS_CHANGED_EVENT, dw_cookie), &format!(" on {}", named(directx_graphics_infrastructure::names::FACTORY_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_FACTORY7_UNREGISTER_ADAPTERS_CHANGED_EVENT));
        }
        Ok(())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Factory6 for RecordedFactory<A> {
    fn enum_adapter_by_gpu_preference(
        &self,
        adapter: u32,
        gpu_preference: directx_graphics_infrastructure::enumerations::GpuPreference,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &adapter;
        let _ = &gpu_preference;
        let _ = &riid;
        <A as Recorded>::record(format!(
            "{}(adapter={:?}, gpu_preference={:?})",
            directx_graphics_infrastructure::names::IDXGI_FACTORY6_ENUM_ADAPTER_BY_GPU_PREFERENCE,
            adapter,
            gpu_preference
        ));
        <A as Recorded>::record_arguments(format!("{}(adapter={:?}, gpu_preference={:?}, riid={:?})", directx_graphics_infrastructure::names::IDXGI_FACTORY6_ENUM_ADAPTER_BY_GPU_PREFERENCE, adapter, gpu_preference, riid), &format!(" on {}", named(directx_graphics_infrastructure::names::FACTORY_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_FACTORY6_ENUM_ADAPTER_BY_GPU_PREFERENCE));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Factory5 for RecordedFactory<A> {
    fn check_feature_support(
        &self,
        feature: directx_graphics_infrastructure::enumerations::Feature,
        feature_support_data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        let drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &feature;
        let _ = &feature_support_data;
        <A as Recorded>::record(format!(
            "{}(feature={:?})",
            directx_graphics_infrastructure::names::IDXGI_FACTORY5_CHECK_FEATURE_SUPPORT,
            feature
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(feature={:?}, feature_support_data={:?})",
                directx_graphics_infrastructure::names::IDXGI_FACTORY5_CHECK_FEATURE_SUPPORT,
                feature,
                byte_count(&feature_support_data)
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_FACTORY5_CHECK_FEATURE_SUPPORT,
            ));
        }
        if drawn.is_known() {
            let mut filled = KnownValues::new();
            known_fill(feature_support_data, filled.draw::<usize>());
        }
        Ok(())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Factory4 for RecordedFactory<A> {
    fn enum_adapter_by_luid(
        &self,
        adapter_luid: component_object_model::structures::Luid,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &adapter_luid;
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_FACTORY4_ENUM_ADAPTER_BY_LUID,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(adapter_luid={:?}, riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_FACTORY4_ENUM_ADAPTER_BY_LUID,
                adapter_luid,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_FACTORY4_ENUM_ADAPTER_BY_LUID,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn enum_warp_adapter(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_FACTORY4_ENUM_WARP_ADAPTER,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_FACTORY4_ENUM_WARP_ADAPTER,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_FACTORY4_ENUM_WARP_ADAPTER,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Factory3 for RecordedFactory<A> {
    fn get_creation_flags(
        &self,
    ) -> directx_graphics_infrastructure::enumerations::CreateFactoryFlags {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_FACTORY3_GET_CREATION_FLAGS,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_FACTORY3_GET_CREATION_FLAGS),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        directx_graphics_infrastructure::enumerations::CreateFactoryFlags(drawn.draw())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Factory2 for RecordedFactory<A> {
    fn is_windowed_stereo_enabled(&self) -> bool {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_IS_WINDOWED_STEREO_ENABLED,
        ));
        <A as Recorded>::record_arguments(
            called(
                directx_graphics_infrastructure::names::IDXGI_FACTORY2_IS_WINDOWED_STEREO_ENABLED,
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        drawn.truth()
    }
    fn create_swap_chain_for_hwnd(
        &self,
        device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        h_wnd: component_object_model::structures::Hwnd,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        fullscreen_desc: Option<
            &directx_graphics_infrastructure::structures::SwapChainFullscreenDesc,
        >,
        restrict_to_output: Option<
            &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        >,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain,
        component_object_model::structures::HResult,
    > {
        let _ = &device;
        let _ = &h_wnd;
        let _ = &desc;
        let _ = &fullscreen_desc;
        let _ = &restrict_to_output;
        <A as Recorded>::record(format!(
            "{}(h_wnd={:?})",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_HWND,
            h_wnd
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(device={:?}, h_wnd={:?}, desc={:?}, fullscreen_desc={:?}, restrict_to_output={:?})",
                directx_graphics_infrastructure::names::IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_HWND,
                match &device {
                    directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                        directx_graphics_infrastructure::names::ADAPTER_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                        directx_graphics_infrastructure::names::DEBUG_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                        directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                        directx_graphics_infrastructure::names::DEVICE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                        directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                        directx_graphics_infrastructure::names::FACTORY_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                        directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                        directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                        directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                        directx_graphics_infrastructure::names::OUTPUT_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                        directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                        directx_graphics_infrastructure::names::RESOURCE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                        directx_graphics_infrastructure::names::SURFACE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                        directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                        directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                        directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                        "foreign".to_string(),
                },
                h_wnd,
                desc,
                fullscreen_desc,
                restrict_to_output.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| named(
                        directx_graphics_infrastructure::names::OUTPUT_KIND,
                        object.identity()
                    )
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_HWND,
            ));
        }
        Ok(RecordedSwapChain::new())
    }
    fn create_swap_chain_for_core_window(
        &self,
        device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        window: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        restrict_to_output: Option<
            &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        >,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain,
        component_object_model::structures::HResult,
    > {
        let _ = &device;
        let _ = &window;
        let _ = &desc;
        let _ = &restrict_to_output;
        <A as Recorded>::record(called(directx_graphics_infrastructure::names::IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_CORE_WINDOW));
        <A as Recorded>::record_arguments(format!("{}(device={:?}, window={:?}, desc={:?}, restrict_to_output={:?})", directx_graphics_infrastructure::names::IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_CORE_WINDOW, match &device { directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(directx_graphics_infrastructure::names::ADAPTER_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Debug(x) => named(directx_graphics_infrastructure::names::DEBUG_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Device(x) => named(directx_graphics_infrastructure::names::DEVICE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Factory(x) => named(directx_graphics_infrastructure::names::FACTORY_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(directx_graphics_infrastructure::names::KEYED_MUTEX_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Output(x) => named(directx_graphics_infrastructure::names::OUTPUT_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Resource(x) => named(directx_graphics_infrastructure::names::RESOURCE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Surface(x) => named(directx_graphics_infrastructure::names::SURFACE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(directx_graphics_infrastructure::names::SWAP_CHAIN_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Unknown(_) => "foreign".to_string() }, match &window { directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(directx_graphics_infrastructure::names::ADAPTER_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Debug(x) => named(directx_graphics_infrastructure::names::DEBUG_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Device(x) => named(directx_graphics_infrastructure::names::DEVICE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Factory(x) => named(directx_graphics_infrastructure::names::FACTORY_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(directx_graphics_infrastructure::names::KEYED_MUTEX_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Output(x) => named(directx_graphics_infrastructure::names::OUTPUT_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Resource(x) => named(directx_graphics_infrastructure::names::RESOURCE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Surface(x) => named(directx_graphics_infrastructure::names::SURFACE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(directx_graphics_infrastructure::names::SWAP_CHAIN_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Unknown(_) => "foreign".to_string() }, desc, restrict_to_output.as_ref().map_or_else(|| "none".to_string(), |object| named(directx_graphics_infrastructure::names::OUTPUT_KIND, object.identity()))), &format!(" on {}", named(directx_graphics_infrastructure::names::FACTORY_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_CORE_WINDOW));
        }
        Ok(RecordedSwapChain::new())
    }
    fn get_shared_resource_adapter_luid(
        &self,
        h_resource: component_object_model::structures::Handle,
    ) -> Result<component_object_model::structures::Luid, component_object_model::structures::HResult>
    {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &h_resource;
        <A as Recorded>::record(format!(
            "{}(h_resource={:?})",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_GET_SHARED_RESOURCE_ADAPTER_LUID,
            h_resource
        ));
        <A as Recorded>::record_arguments(format!("{}(h_resource={:?})", directx_graphics_infrastructure::names::IDXGI_FACTORY2_GET_SHARED_RESOURCE_ADAPTER_LUID, h_resource), &format!(" on {}", named(directx_graphics_infrastructure::names::FACTORY_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_FACTORY2_GET_SHARED_RESOURCE_ADAPTER_LUID));
        }
        Ok(component_object_model::structures::Luid {
            low_part: drawn.draw::<u32>(),
            high_part: drawn.draw::<i32>(),
        })
    }
    fn register_stereo_status_window(
        &self,
        window_handle: component_object_model::structures::Hwnd,
        w_msg: u32,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &window_handle;
        let _ = &w_msg;
        <A as Recorded>::record(format!(
            "{}(window_handle={:?}, w_msg={:?})",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_STEREO_STATUS_WINDOW,
            window_handle,
            w_msg
        ));
        <A as Recorded>::record_arguments(format!("{}(window_handle={:?}, w_msg={:?})", directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_STEREO_STATUS_WINDOW, window_handle, w_msg), &format!(" on {}", named(directx_graphics_infrastructure::names::FACTORY_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_STEREO_STATUS_WINDOW));
        }
        Ok(drawn.draw::<u32>())
    }
    fn register_stereo_status_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &h_event;
        <A as Recorded>::record(format!(
            "{}(h_event={:?})",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_STEREO_STATUS_EVENT,
            h_event
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(h_event={:?})",
                directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_STEREO_STATUS_EVENT,
                h_event
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_STEREO_STATUS_EVENT,
            ));
        }
        Ok(drawn.draw::<u32>())
    }
    fn unregister_stereo_status(&self, dw_cookie: u32) {
        let _ = &dw_cookie;
        <A as Recorded>::record(format!(
            "{}(dw_cookie={:?})",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_UNREGISTER_STEREO_STATUS,
            dw_cookie
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(dw_cookie={:?})",
                directx_graphics_infrastructure::names::IDXGI_FACTORY2_UNREGISTER_STEREO_STATUS,
                dw_cookie
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn register_occlusion_status_window(
        &self,
        window_handle: component_object_model::structures::Hwnd,
        w_msg: u32,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &window_handle;
        let _ = &w_msg;
        <A as Recorded>::record(format!(
            "{}(window_handle={:?}, w_msg={:?})",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_OCCLUSION_STATUS_WINDOW,
            window_handle,
            w_msg
        ));
        <A as Recorded>::record_arguments(format!("{}(window_handle={:?}, w_msg={:?})", directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_OCCLUSION_STATUS_WINDOW, window_handle, w_msg), &format!(" on {}", named(directx_graphics_infrastructure::names::FACTORY_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_OCCLUSION_STATUS_WINDOW));
        }
        Ok(drawn.draw::<u32>())
    }
    fn register_occlusion_status_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &h_event;
        <A as Recorded>::record(format!(
            "{}(h_event={:?})",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_OCCLUSION_STATUS_EVENT,
            h_event
        ));
        <A as Recorded>::record_arguments(format!("{}(h_event={:?})", directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_OCCLUSION_STATUS_EVENT, h_event), &format!(" on {}", named(directx_graphics_infrastructure::names::FACTORY_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_OCCLUSION_STATUS_EVENT));
        }
        Ok(drawn.draw::<u32>())
    }
    fn unregister_occlusion_status(&self, dw_cookie: u32) {
        let _ = &dw_cookie;
        <A as Recorded>::record(format!(
            "{}(dw_cookie={:?})",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_UNREGISTER_OCCLUSION_STATUS,
            dw_cookie
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(dw_cookie={:?})",
                directx_graphics_infrastructure::names::IDXGI_FACTORY2_UNREGISTER_OCCLUSION_STATUS,
                dw_cookie
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn create_swap_chain_for_composition(
        &self,
        device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        restrict_to_output: Option<
            &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        >,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain,
        component_object_model::structures::HResult,
    > {
        let _ = &device;
        let _ = &desc;
        let _ = &restrict_to_output;
        <A as Recorded>::record(called(directx_graphics_infrastructure::names::IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_COMPOSITION));
        <A as Recorded>::record_arguments(format!("{}(device={:?}, desc={:?}, restrict_to_output={:?})", directx_graphics_infrastructure::names::IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_COMPOSITION, match &device { directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(directx_graphics_infrastructure::names::ADAPTER_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Debug(x) => named(directx_graphics_infrastructure::names::DEBUG_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Device(x) => named(directx_graphics_infrastructure::names::DEVICE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Factory(x) => named(directx_graphics_infrastructure::names::FACTORY_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(directx_graphics_infrastructure::names::KEYED_MUTEX_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Output(x) => named(directx_graphics_infrastructure::names::OUTPUT_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Resource(x) => named(directx_graphics_infrastructure::names::RESOURCE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Surface(x) => named(directx_graphics_infrastructure::names::SURFACE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(directx_graphics_infrastructure::names::SWAP_CHAIN_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Unknown(_) => "foreign".to_string() }, desc, restrict_to_output.as_ref().map_or_else(|| "none".to_string(), |object| named(directx_graphics_infrastructure::names::OUTPUT_KIND, object.identity()))), &format!(" on {}", named(directx_graphics_infrastructure::names::FACTORY_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_COMPOSITION));
        }
        Ok(RecordedSwapChain::new())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Factory1 for RecordedFactory<A> {
    fn enum_adapters1(
        &self,
        adapter: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter,
        component_object_model::structures::HResult,
    > {
        let _ = &adapter;
        <A as Recorded>::record(format!(
            "{}(adapter={:?})",
            directx_graphics_infrastructure::names::IDXGI_FACTORY1_ENUM_ADAPTERS1,
            adapter
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(adapter={:?})",
                directx_graphics_infrastructure::names::IDXGI_FACTORY1_ENUM_ADAPTERS1,
                adapter
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_FACTORY1_ENUM_ADAPTERS1,
            ));
        }
        Ok(RecordedAdapter::new())
    }
    fn is_current(&self) -> bool {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_FACTORY1_IS_CURRENT,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_FACTORY1_IS_CURRENT),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        drawn.truth()
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Factory for RecordedFactory<A> {
    fn enum_adapters(
        &self,
        adapter: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter,
        component_object_model::structures::HResult,
    > {
        let _ = &adapter;
        <A as Recorded>::record(format!(
            "{}(adapter={:?})",
            directx_graphics_infrastructure::names::IDXGI_FACTORY_ENUM_ADAPTERS,
            adapter
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(adapter={:?})",
                directx_graphics_infrastructure::names::IDXGI_FACTORY_ENUM_ADAPTERS,
                adapter
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_FACTORY_ENUM_ADAPTERS,
            ));
        }
        Ok(RecordedAdapter::new())
    }
    fn make_window_association(
        &self,
        window_handle: component_object_model::structures::Hwnd,
        flags: directx_graphics_infrastructure::enumerations::MwaFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &window_handle;
        let _ = &flags;
        <A as Recorded>::record(format!(
            "{}(window_handle={:?}, flags={:?})",
            directx_graphics_infrastructure::names::IDXGI_FACTORY_MAKE_WINDOW_ASSOCIATION,
            window_handle,
            flags
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(window_handle={:?}, flags={:?})",
                directx_graphics_infrastructure::names::IDXGI_FACTORY_MAKE_WINDOW_ASSOCIATION,
                window_handle,
                flags
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_FACTORY_MAKE_WINDOW_ASSOCIATION,
            ));
        }
        Ok(())
    }
    fn get_window_association(
        &self,
    ) -> Result<component_object_model::structures::Hwnd, component_object_model::structures::HResult>
    {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_FACTORY_GET_WINDOW_ASSOCIATION,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_FACTORY_GET_WINDOW_ASSOCIATION),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_FACTORY_GET_WINDOW_ASSOCIATION,
            ));
        }
        Ok(component_object_model::structures::Hwnd(drawn.draw()))
    }
    fn create_swap_chain(
        &self,
        device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain,
        component_object_model::structures::HResult,
    > {
        let _ = &device;
        let _ = &desc;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_FACTORY_CREATE_SWAP_CHAIN,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(device={:?}, desc={:?})",
                directx_graphics_infrastructure::names::IDXGI_FACTORY_CREATE_SWAP_CHAIN,
                match &device {
                    directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                        directx_graphics_infrastructure::names::ADAPTER_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                        directx_graphics_infrastructure::names::DEBUG_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                        directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                        directx_graphics_infrastructure::names::DEVICE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                        directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                        directx_graphics_infrastructure::names::FACTORY_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                        directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                        directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                        directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                        directx_graphics_infrastructure::names::OUTPUT_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                        directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                        directx_graphics_infrastructure::names::RESOURCE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                        directx_graphics_infrastructure::names::SURFACE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                        directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                        directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                        directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                        "foreign".to_string(),
                },
                desc
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_FACTORY_CREATE_SWAP_CHAIN,
            ));
        }
        Ok(RecordedSwapChain::new())
    }
    fn create_software_adapter(
        &self,
        module: component_object_model::structures::Hmodule,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter,
        component_object_model::structures::HResult,
    > {
        let _ = &module;
        <A as Recorded>::record(format!(
            "{}(module={:?})",
            directx_graphics_infrastructure::names::IDXGI_FACTORY_CREATE_SOFTWARE_ADAPTER,
            module
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(module={:?})",
                directx_graphics_infrastructure::names::IDXGI_FACTORY_CREATE_SOFTWARE_ADAPTER,
                module
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_FACTORY_CREATE_SOFTWARE_ADAPTER,
            ));
        }
        Ok(RecordedAdapter::new())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Object for RecordedFactory<A> {
    type Api = A;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                name,
                data
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            ));
        }
        Ok(())
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &unknown;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, unknown={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                name,
                unknown.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| match &object {
                        directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                            directx_graphics_infrastructure::names::ADAPTER_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                            directx_graphics_infrastructure::names::DEBUG_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                            directx_graphics_infrastructure::names::DEVICE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                            directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                            directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                            directx_graphics_infrastructure::names::RESOURCE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                            directx_graphics_infrastructure::names::SURFACE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                            directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                            "foreign".to_string(),
                    }
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            ));
        }
        Ok(())
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
                name,
                data.as_ref().map(|held| byte_count(held))
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::FACTORY_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::FactoryMedia for RecordedFactoryMedia<A> {
    type Api = A;

    fn create_swap_chain_for_composition_surface_handle(
        &self,
        device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        h_surface: component_object_model::structures::Handle,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        restrict_to_output: Option<
            &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        >,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain,
        component_object_model::structures::HResult,
    > {
        let _ = &device;
        let _ = &h_surface;
        let _ = &desc;
        let _ = &restrict_to_output;
        <A as Recorded>::record(format!("{}(h_surface={:?})", directx_graphics_infrastructure::names::IDXGI_FACTORY_MEDIA_CREATE_SWAP_CHAIN_FOR_COMPOSITION_SURFACE_HANDLE, h_surface));
        <A as Recorded>::record_arguments(format!("{}(device={:?}, h_surface={:?}, desc={:?}, restrict_to_output={:?})", directx_graphics_infrastructure::names::IDXGI_FACTORY_MEDIA_CREATE_SWAP_CHAIN_FOR_COMPOSITION_SURFACE_HANDLE, match &device { directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(directx_graphics_infrastructure::names::ADAPTER_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Debug(x) => named(directx_graphics_infrastructure::names::DEBUG_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Device(x) => named(directx_graphics_infrastructure::names::DEVICE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Factory(x) => named(directx_graphics_infrastructure::names::FACTORY_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(directx_graphics_infrastructure::names::KEYED_MUTEX_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Output(x) => named(directx_graphics_infrastructure::names::OUTPUT_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Resource(x) => named(directx_graphics_infrastructure::names::RESOURCE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Surface(x) => named(directx_graphics_infrastructure::names::SURFACE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(directx_graphics_infrastructure::names::SWAP_CHAIN_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Unknown(_) => "foreign".to_string() }, h_surface, desc, restrict_to_output.as_ref().map_or_else(|| "none".to_string(), |object| named(directx_graphics_infrastructure::names::OUTPUT_KIND, object.identity()))), &format!(" on {}", named(directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_FACTORY_MEDIA_CREATE_SWAP_CHAIN_FOR_COMPOSITION_SURFACE_HANDLE));
        }
        Ok(RecordedSwapChain::new())
    }
    fn create_decode_swap_chain_for_composition_surface_handle(&self, device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>, h_surface: component_object_model::structures::Handle, desc: &directx_graphics_infrastructure::structures::DecodeSwapChainDesc, yuv_decode_buffers: &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource, restrict_to_output: Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output>) -> Result<<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::DecodeSwapChain, component_object_model::structures::HResult>{
        let _ = &device;
        let _ = &h_surface;
        let _ = &desc;
        let _ = &yuv_decode_buffers;
        let _ = &restrict_to_output;
        <A as Recorded>::record(format!("{}(h_surface={:?})", directx_graphics_infrastructure::names::IDXGI_FACTORY_MEDIA_CREATE_DECODE_SWAP_CHAIN_FOR_COMPOSITION_SURFACE_HANDLE, h_surface));
        <A as Recorded>::record_arguments(format!("{}(device={:?}, h_surface={:?}, desc={:?}, yuv_decode_buffers={:?}, restrict_to_output={:?})", directx_graphics_infrastructure::names::IDXGI_FACTORY_MEDIA_CREATE_DECODE_SWAP_CHAIN_FOR_COMPOSITION_SURFACE_HANDLE, match &device { directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(directx_graphics_infrastructure::names::ADAPTER_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Debug(x) => named(directx_graphics_infrastructure::names::DEBUG_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Device(x) => named(directx_graphics_infrastructure::names::DEVICE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Factory(x) => named(directx_graphics_infrastructure::names::FACTORY_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(directx_graphics_infrastructure::names::KEYED_MUTEX_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Output(x) => named(directx_graphics_infrastructure::names::OUTPUT_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Resource(x) => named(directx_graphics_infrastructure::names::RESOURCE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Surface(x) => named(directx_graphics_infrastructure::names::SURFACE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(directx_graphics_infrastructure::names::SWAP_CHAIN_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Unknown(_) => "foreign".to_string() }, h_surface, desc, named(directx_graphics_infrastructure::names::RESOURCE_KIND, yuv_decode_buffers.identity()), restrict_to_output.as_ref().map_or_else(|| "none".to_string(), |object| named(directx_graphics_infrastructure::names::OUTPUT_KIND, object.identity()))), &format!(" on {}", named(directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_FACTORY_MEDIA_CREATE_DECODE_SWAP_CHAIN_FOR_COMPOSITION_SURFACE_HANDLE));
        }
        Ok(RecordedDecodeSwapChain::new())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::InfoQueue for RecordedInfoQueue<A> {
    fn set_message_count_limit(
        &self,
        producer: component_object_model::structures::Guid,
        message_count_limit: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &producer;
        let _ = &message_count_limit;
        <A as Recorded>::record(format!(
            "{}(producer={:?}, message_count_limit={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_MESSAGE_COUNT_LIMIT,
            producer,
            message_count_limit
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?}, message_count_limit={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_MESSAGE_COUNT_LIMIT,
                producer,
                message_count_limit
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_MESSAGE_COUNT_LIMIT,
            ));
        }
        Ok(())
    }
    fn clear_stored_messages(&self, producer: component_object_model::structures::Guid) {
        let _ = &producer;
        <A as Recorded>::record(format!(
            "{}(producer={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_CLEAR_STORED_MESSAGES,
            producer
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_CLEAR_STORED_MESSAGES,
                producer
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn get_message(
        &self,
        producer: component_object_model::structures::Guid,
        message_index: u64,
        message: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let _ = &producer;
        let _ = &message_index;
        let _ = &message;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_MESSAGE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?}, message_index={:?}, message={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_MESSAGE,
                producer,
                message_index,
                message.as_ref().map(|held| byte_count(held))
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_MESSAGE,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn get_num_stored_messages_allowed_by_retrieval_filters(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &producer;
        <A as Recorded>::record(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_STORED_MESSAGES_ALLOWED_BY_RETRIEVAL_FILTERS, producer));
        <A as Recorded>::record_arguments(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_STORED_MESSAGES_ALLOWED_BY_RETRIEVAL_FILTERS, producer), &format!(" on {}", named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, self.identity())));
        drawn.draw::<u64>()
    }
    fn get_num_stored_messages(&self, producer: component_object_model::structures::Guid) -> u64 {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &producer;
        <A as Recorded>::record(format!(
            "{}(producer={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_STORED_MESSAGES,
            producer
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_STORED_MESSAGES,
                producer
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        drawn.draw::<u64>()
    }
    fn get_num_messages_discarded_by_message_count_limit(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &producer;
        <A as Recorded>::record(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_MESSAGES_DISCARDED_BY_MESSAGE_COUNT_LIMIT, producer));
        <A as Recorded>::record_arguments(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_MESSAGES_DISCARDED_BY_MESSAGE_COUNT_LIMIT, producer), &format!(" on {}", named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, self.identity())));
        drawn.draw::<u64>()
    }
    fn get_message_count_limit(&self, producer: component_object_model::structures::Guid) -> u64 {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &producer;
        <A as Recorded>::record(format!(
            "{}(producer={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_MESSAGE_COUNT_LIMIT,
            producer
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_MESSAGE_COUNT_LIMIT,
                producer
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        drawn.draw::<u64>()
    }
    fn get_num_messages_allowed_by_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &producer;
        <A as Recorded>::record(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_MESSAGES_ALLOWED_BY_STORAGE_FILTER, producer));
        <A as Recorded>::record_arguments(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_MESSAGES_ALLOWED_BY_STORAGE_FILTER, producer), &format!(" on {}", named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, self.identity())));
        drawn.draw::<u64>()
    }
    fn get_num_messages_denied_by_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &producer;
        <A as Recorded>::record(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_MESSAGES_DENIED_BY_STORAGE_FILTER, producer));
        <A as Recorded>::record_arguments(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_MESSAGES_DENIED_BY_STORAGE_FILTER, producer), &format!(" on {}", named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, self.identity())));
        drawn.draw::<u64>()
    }
    fn add_storage_filter_entries(
        &self,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &producer;
        let _ = &filter;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_STORAGE_FILTER_ENTRIES,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?}, filter={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_STORAGE_FILTER_ENTRIES,
                producer,
                filter
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_STORAGE_FILTER_ENTRIES,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn get_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
        filter: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let _ = &producer;
        let _ = &filter;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_STORAGE_FILTER,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?}, filter={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_STORAGE_FILTER,
                producer,
                filter.as_ref().map(|held| byte_count(held))
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_STORAGE_FILTER,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn clear_storage_filter(&self, producer: component_object_model::structures::Guid) {
        let _ = &producer;
        <A as Recorded>::record(format!(
            "{}(producer={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_CLEAR_STORAGE_FILTER,
            producer
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_CLEAR_STORAGE_FILTER,
                producer
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn push_empty_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &producer;
        <A as Recorded>::record(format!(
            "{}(producer={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_EMPTY_STORAGE_FILTER,
            producer
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_EMPTY_STORAGE_FILTER,
                producer
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_EMPTY_STORAGE_FILTER,
            ));
        }
        Ok(())
    }
    fn push_deny_all_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &producer;
        <A as Recorded>::record(format!(
            "{}(producer={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_DENY_ALL_STORAGE_FILTER,
            producer
        ));
        <A as Recorded>::record_arguments(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_DENY_ALL_STORAGE_FILTER, producer), &format!(" on {}", named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_DENY_ALL_STORAGE_FILTER));
        }
        Ok(())
    }
    fn push_copy_of_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &producer;
        <A as Recorded>::record(format!(
            "{}(producer={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_COPY_OF_STORAGE_FILTER,
            producer
        ));
        <A as Recorded>::record_arguments(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_COPY_OF_STORAGE_FILTER, producer), &format!(" on {}", named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_COPY_OF_STORAGE_FILTER));
        }
        Ok(())
    }
    fn push_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &producer;
        let _ = &filter;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_STORAGE_FILTER,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?}, filter={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_STORAGE_FILTER,
                producer,
                filter
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_STORAGE_FILTER,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn pop_storage_filter(&self, producer: component_object_model::structures::Guid) {
        let _ = &producer;
        <A as Recorded>::record(format!(
            "{}(producer={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_POP_STORAGE_FILTER,
            producer
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_POP_STORAGE_FILTER,
                producer
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn get_storage_filter_stack_size(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u32 {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &producer;
        <A as Recorded>::record(format!(
            "{}(producer={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_STORAGE_FILTER_STACK_SIZE,
            producer
        ));
        <A as Recorded>::record_arguments(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_STORAGE_FILTER_STACK_SIZE, producer), &format!(" on {}", named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, self.identity())));
        drawn.draw::<u32>()
    }
    fn add_retrieval_filter_entries(
        &self,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &producer;
        let _ = &filter;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_RETRIEVAL_FILTER_ENTRIES,
        ));
        <A as Recorded>::record_arguments(format!("{}(producer={:?}, filter={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_RETRIEVAL_FILTER_ENTRIES, producer, filter), &format!(" on {}", named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_RETRIEVAL_FILTER_ENTRIES));
        }
        Err(E_NOTIMPL)
    }
    fn get_retrieval_filter(
        &self,
        producer: component_object_model::structures::Guid,
        filter: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let _ = &producer;
        let _ = &filter;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_RETRIEVAL_FILTER,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?}, filter={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_RETRIEVAL_FILTER,
                producer,
                filter.as_ref().map(|held| byte_count(held))
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_RETRIEVAL_FILTER,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn clear_retrieval_filter(&self, producer: component_object_model::structures::Guid) {
        let _ = &producer;
        <A as Recorded>::record(format!(
            "{}(producer={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_CLEAR_RETRIEVAL_FILTER,
            producer
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_CLEAR_RETRIEVAL_FILTER,
                producer
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn push_empty_retrieval_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &producer;
        <A as Recorded>::record(format!(
            "{}(producer={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_EMPTY_RETRIEVAL_FILTER,
            producer
        ));
        <A as Recorded>::record_arguments(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_EMPTY_RETRIEVAL_FILTER, producer), &format!(" on {}", named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_EMPTY_RETRIEVAL_FILTER));
        }
        Ok(())
    }
    fn push_deny_all_retrieval_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &producer;
        <A as Recorded>::record(format!(
            "{}(producer={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_DENY_ALL_RETRIEVAL_FILTER,
            producer
        ));
        <A as Recorded>::record_arguments(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_DENY_ALL_RETRIEVAL_FILTER, producer), &format!(" on {}", named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_DENY_ALL_RETRIEVAL_FILTER));
        }
        Ok(())
    }
    fn push_copy_of_retrieval_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &producer;
        <A as Recorded>::record(format!(
            "{}(producer={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_COPY_OF_RETRIEVAL_FILTER,
            producer
        ));
        <A as Recorded>::record_arguments(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_COPY_OF_RETRIEVAL_FILTER, producer), &format!(" on {}", named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_COPY_OF_RETRIEVAL_FILTER));
        }
        Ok(())
    }
    fn push_retrieval_filter(
        &self,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &producer;
        let _ = &filter;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_RETRIEVAL_FILTER,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?}, filter={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_RETRIEVAL_FILTER,
                producer,
                filter
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_RETRIEVAL_FILTER,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn pop_retrieval_filter(&self, producer: component_object_model::structures::Guid) {
        let _ = &producer;
        <A as Recorded>::record(format!(
            "{}(producer={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_POP_RETRIEVAL_FILTER,
            producer
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_POP_RETRIEVAL_FILTER,
                producer
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn get_retrieval_filter_stack_size(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u32 {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &producer;
        <A as Recorded>::record(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_RETRIEVAL_FILTER_STACK_SIZE, producer));
        <A as Recorded>::record_arguments(format!("{}(producer={:?})", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_RETRIEVAL_FILTER_STACK_SIZE, producer), &format!(" on {}", named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, self.identity())));
        drawn.draw::<u32>()
    }
    fn add_message(
        &self,
        producer: component_object_model::structures::Guid,
        category: directx_graphics_infrastructure::enumerations::InfoQueueMessageCategory,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
        id: i32,
        description: &std::ffi::CStr,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &producer;
        let _ = &category;
        let _ = &severity;
        let _ = &id;
        let _ = &description;
        <A as Recorded>::record(format!(
            "{}(producer={:?}, category={:?}, severity={:?}, id={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_MESSAGE,
            producer,
            category,
            severity,
            id
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?}, category={:?}, severity={:?}, id={:?}, description={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_MESSAGE,
                producer,
                category,
                severity,
                id,
                description
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_MESSAGE,
            ));
        }
        Ok(())
    }
    fn add_application_message(
        &self,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
        description: &std::ffi::CStr,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &severity;
        let _ = &description;
        <A as Recorded>::record(format!(
            "{}(severity={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_APPLICATION_MESSAGE,
            severity
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(severity={:?}, description={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_APPLICATION_MESSAGE,
                severity,
                description
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_APPLICATION_MESSAGE,
            ));
        }
        Ok(())
    }
    fn set_break_on_category(
        &self,
        producer: component_object_model::structures::Guid,
        category: directx_graphics_infrastructure::enumerations::InfoQueueMessageCategory,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &producer;
        let _ = &category;
        let _ = &b_enable;
        <A as Recorded>::record(format!(
            "{}(producer={:?}, category={:?}, b_enable={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_BREAK_ON_CATEGORY,
            producer,
            category,
            b_enable
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?}, category={:?}, b_enable={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_BREAK_ON_CATEGORY,
                producer,
                category,
                b_enable
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_BREAK_ON_CATEGORY,
            ));
        }
        Ok(())
    }
    fn set_break_on_severity(
        &self,
        producer: component_object_model::structures::Guid,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &producer;
        let _ = &severity;
        let _ = &b_enable;
        <A as Recorded>::record(format!(
            "{}(producer={:?}, severity={:?}, b_enable={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_BREAK_ON_SEVERITY,
            producer,
            severity,
            b_enable
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?}, severity={:?}, b_enable={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_BREAK_ON_SEVERITY,
                producer,
                severity,
                b_enable
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_BREAK_ON_SEVERITY,
            ));
        }
        Ok(())
    }
    fn set_break_on_id(
        &self,
        producer: component_object_model::structures::Guid,
        id: i32,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &producer;
        let _ = &id;
        let _ = &b_enable;
        <A as Recorded>::record(format!(
            "{}(producer={:?}, id={:?}, b_enable={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_BREAK_ON_ID,
            producer,
            id,
            b_enable
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?}, id={:?}, b_enable={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_BREAK_ON_ID,
                producer,
                id,
                b_enable
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_BREAK_ON_ID,
            ));
        }
        Ok(())
    }
    fn get_break_on_category(
        &self,
        producer: component_object_model::structures::Guid,
        category: directx_graphics_infrastructure::enumerations::InfoQueueMessageCategory,
    ) -> bool {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &producer;
        let _ = &category;
        <A as Recorded>::record(format!(
            "{}(producer={:?}, category={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_BREAK_ON_CATEGORY,
            producer,
            category
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?}, category={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_BREAK_ON_CATEGORY,
                producer,
                category
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        drawn.truth()
    }
    fn get_break_on_severity(
        &self,
        producer: component_object_model::structures::Guid,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
    ) -> bool {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &producer;
        let _ = &severity;
        <A as Recorded>::record(format!(
            "{}(producer={:?}, severity={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_BREAK_ON_SEVERITY,
            producer,
            severity
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?}, severity={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_BREAK_ON_SEVERITY,
                producer,
                severity
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        drawn.truth()
    }
    fn get_break_on_id(&self, producer: component_object_model::structures::Guid, id: i32) -> bool {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &producer;
        let _ = &id;
        <A as Recorded>::record(format!(
            "{}(producer={:?}, id={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_BREAK_ON_ID,
            producer,
            id
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?}, id={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_BREAK_ON_ID,
                producer,
                id
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        drawn.truth()
    }
    fn set_mute_debug_output(
        &self,
        producer: component_object_model::structures::Guid,
        b_mute: bool,
    ) {
        let _ = &producer;
        let _ = &b_mute;
        <A as Recorded>::record(format!(
            "{}(producer={:?}, b_mute={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_MUTE_DEBUG_OUTPUT,
            producer,
            b_mute
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?}, b_mute={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_MUTE_DEBUG_OUTPUT,
                producer,
                b_mute
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn get_mute_debug_output(&self, producer: component_object_model::structures::Guid) -> bool {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &producer;
        <A as Recorded>::record(format!(
            "{}(producer={:?})",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_MUTE_DEBUG_OUTPUT,
            producer
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(producer={:?})",
                directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_MUTE_DEBUG_OUTPUT,
                producer
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                    self.identity()
                )
            ),
        );
        drawn.truth()
    }
}

impl<A: Recorded> directx_graphics_infrastructure::KeyedMutex for RecordedKeyedMutex<A> {
    fn acquire_sync(
        &self,
        key: u64,
        dw_milliseconds: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &key;
        let _ = &dw_milliseconds;
        <A as Recorded>::record(format!(
            "{}(key={:?}, dw_milliseconds={:?})",
            directx_graphics_infrastructure::names::IDXGI_KEYED_MUTEX_ACQUIRE_SYNC,
            key,
            dw_milliseconds
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(key={:?}, dw_milliseconds={:?})",
                directx_graphics_infrastructure::names::IDXGI_KEYED_MUTEX_ACQUIRE_SYNC,
                key,
                dw_milliseconds
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_KEYED_MUTEX_ACQUIRE_SYNC,
            ));
        }
        Ok(())
    }
    fn release_sync(&self, key: u64) -> Result<(), component_object_model::structures::HResult> {
        let _ = &key;
        <A as Recorded>::record(format!(
            "{}(key={:?})",
            directx_graphics_infrastructure::names::IDXGI_KEYED_MUTEX_RELEASE_SYNC,
            key
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(key={:?})",
                directx_graphics_infrastructure::names::IDXGI_KEYED_MUTEX_RELEASE_SYNC,
                key
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_KEYED_MUTEX_RELEASE_SYNC,
            ));
        }
        Ok(())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::DeviceSubObject for RecordedKeyedMutex<A> {
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Object for RecordedKeyedMutex<A> {
    type Api = A;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                name,
                data
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            ));
        }
        Ok(())
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &unknown;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, unknown={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                name,
                unknown.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| match &object {
                        directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                            directx_graphics_infrastructure::names::ADAPTER_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                            directx_graphics_infrastructure::names::DEBUG_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                            directx_graphics_infrastructure::names::DEVICE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                            directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                            directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                            directx_graphics_infrastructure::names::RESOURCE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                            directx_graphics_infrastructure::names::SURFACE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                            directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                            "foreign".to_string(),
                    }
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            ));
        }
        Ok(())
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
                name,
                data.as_ref().map(|held| byte_count(held))
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Output6 for RecordedOutput<A> {
    fn get_desc1(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::OutputDesc1,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT6_GET_DESC1,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_OUTPUT6_GET_DESC1),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT6_GET_DESC1,
            ));
        }
        Ok(directx_graphics_infrastructure::structures::OutputDesc1 {
            device_name: core::array::from_fn(|_| drawn.draw::<u16>()),
            desktop_coordinates: component_object_model::structures::Rect {
                left: drawn.draw::<i32>(),
                top: drawn.draw::<i32>(),
                right: drawn.draw::<i32>(),
                bottom: drawn.draw::<i32>(),
            },
            attached_to_desktop: drawn.truth(),
            rotation: directx_graphics_infrastructure::enumerations::ModeRotation(drawn.draw()),
            monitor: component_object_model::structures::Hmonitor(drawn.draw()),
            bits_per_color: drawn.draw::<u32>(),
            color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType(
                drawn.draw(),
            ),
            red_primary: core::array::from_fn(|_| drawn.draw_half::<f32>()),
            green_primary: core::array::from_fn(|_| drawn.draw_half::<f32>()),
            blue_primary: core::array::from_fn(|_| drawn.draw_half::<f32>()),
            white_point: core::array::from_fn(|_| drawn.draw_half::<f32>()),
            min_luminance: drawn.draw_half::<f32>(),
            max_luminance: drawn.draw_half::<f32>(),
            max_full_frame_luminance: drawn.draw_half::<f32>(),
        })
    }
    fn check_hardware_composition_support(
        &self,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(directx_graphics_infrastructure::names::IDXGI_OUTPUT6_CHECK_HARDWARE_COMPOSITION_SUPPORT));
        <A as Recorded>::record_arguments(called(directx_graphics_infrastructure::names::IDXGI_OUTPUT6_CHECK_HARDWARE_COMPOSITION_SUPPORT), &format!(" on {}", named(directx_graphics_infrastructure::names::OUTPUT_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_OUTPUT6_CHECK_HARDWARE_COMPOSITION_SUPPORT));
        }
        Ok(drawn.draw::<u32>())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Output5 for RecordedOutput<A> {
    fn duplicate_output1(&self, device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>, flags: u32, supported_formats: &[directx_graphics_infrastructure::enumerations::Format]) -> Result<<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::OutputDuplication, component_object_model::structures::HResult>{
        let _ = &device;
        let _ = &flags;
        let _ = &supported_formats;
        <A as Recorded>::record(format!(
            "{}(flags={:?})",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT5_DUPLICATE_OUTPUT1,
            flags
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(device={:?}, flags={:?}, supported_formats={:?})",
                directx_graphics_infrastructure::names::IDXGI_OUTPUT5_DUPLICATE_OUTPUT1,
                match &device {
                    directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                        directx_graphics_infrastructure::names::ADAPTER_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                        directx_graphics_infrastructure::names::DEBUG_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                        directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                        directx_graphics_infrastructure::names::DEVICE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                        directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                        directx_graphics_infrastructure::names::FACTORY_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                        directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                        directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                        directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                        directx_graphics_infrastructure::names::OUTPUT_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                        directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                        directx_graphics_infrastructure::names::RESOURCE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                        directx_graphics_infrastructure::names::SURFACE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                        directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                        directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                        directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                        "foreign".to_string(),
                },
                flags,
                supported_formats
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT5_DUPLICATE_OUTPUT1,
            ));
        }
        Ok(RecordedOutputDuplication::new())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Output4 for RecordedOutput<A> {
    fn check_overlay_color_space_support(
        &self,
        format: directx_graphics_infrastructure::enumerations::Format,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
        concerned_device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &format;
        let _ = &color_space;
        let _ = &concerned_device;
        <A as Recorded>::record(format!(
            "{}(format={:?}, color_space={:?})",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT4_CHECK_OVERLAY_COLOR_SPACE_SUPPORT,
            format,
            color_space
        ));
        <A as Recorded>::record_arguments(format!("{}(format={:?}, color_space={:?}, concerned_device={:?})", directx_graphics_infrastructure::names::IDXGI_OUTPUT4_CHECK_OVERLAY_COLOR_SPACE_SUPPORT, format, color_space, match &concerned_device { directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(directx_graphics_infrastructure::names::ADAPTER_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Debug(x) => named(directx_graphics_infrastructure::names::DEBUG_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Device(x) => named(directx_graphics_infrastructure::names::DEVICE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Factory(x) => named(directx_graphics_infrastructure::names::FACTORY_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(directx_graphics_infrastructure::names::INFO_QUEUE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(directx_graphics_infrastructure::names::KEYED_MUTEX_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Output(x) => named(directx_graphics_infrastructure::names::OUTPUT_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Resource(x) => named(directx_graphics_infrastructure::names::RESOURCE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Surface(x) => named(directx_graphics_infrastructure::names::SURFACE_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(directx_graphics_infrastructure::names::SWAP_CHAIN_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND, x.identity()), directx_graphics_infrastructure::UnknownRef::Unknown(_) => "foreign".to_string() }), &format!(" on {}", named(directx_graphics_infrastructure::names::OUTPUT_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_OUTPUT4_CHECK_OVERLAY_COLOR_SPACE_SUPPORT));
        }
        Ok(drawn.draw::<u32>())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Output3 for RecordedOutput<A> {
    fn check_overlay_support(
        &self,
        enum_format: directx_graphics_infrastructure::enumerations::Format,
        concerned_device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &enum_format;
        let _ = &concerned_device;
        <A as Recorded>::record(format!(
            "{}(enum_format={:?})",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT3_CHECK_OVERLAY_SUPPORT,
            enum_format
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(enum_format={:?}, concerned_device={:?})",
                directx_graphics_infrastructure::names::IDXGI_OUTPUT3_CHECK_OVERLAY_SUPPORT,
                enum_format,
                match &concerned_device {
                    directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                        directx_graphics_infrastructure::names::ADAPTER_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                        directx_graphics_infrastructure::names::DEBUG_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                        directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                        directx_graphics_infrastructure::names::DEVICE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                        directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                        directx_graphics_infrastructure::names::FACTORY_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                        directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                        directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                        directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                        directx_graphics_infrastructure::names::OUTPUT_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                        directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                        directx_graphics_infrastructure::names::RESOURCE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                        directx_graphics_infrastructure::names::SURFACE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                        directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                        directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                        directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                        "foreign".to_string(),
                }
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT3_CHECK_OVERLAY_SUPPORT,
            ));
        }
        Ok(drawn.draw::<u32>())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Output2 for RecordedOutput<A> {
    fn supports_overlays(&self) -> bool {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT2_SUPPORTS_OVERLAYS,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_OUTPUT2_SUPPORTS_OVERLAYS),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        drawn.truth()
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Output1 for RecordedOutput<A> {
    fn get_display_mode_list1(
        &self,
        enum_format: directx_graphics_infrastructure::enumerations::Format,
        flags: directx_graphics_infrastructure::enumerations::EnumModes,
    ) -> Result<
        Vec<directx_graphics_infrastructure::structures::ModeDesc1>,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &enum_format;
        let _ = &flags;
        <A as Recorded>::record(format!(
            "{}(enum_format={:?}, flags={:?})",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT1_GET_DISPLAY_MODE_LIST1,
            enum_format,
            flags
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(enum_format={:?}, flags={:?})",
                directx_graphics_infrastructure::names::IDXGI_OUTPUT1_GET_DISPLAY_MODE_LIST1,
                enum_format,
                flags
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT1_GET_DISPLAY_MODE_LIST1,
            ));
        }
        Ok((0..<A as Recorded>::answered_list_length())
            .map(|_| directx_graphics_infrastructure::structures::ModeDesc1 {
                width: drawn.draw::<u32>(),
                height: drawn.draw::<u32>(),
                refresh_rate: directx_graphics_infrastructure::structures::Rational {
                    numerator: drawn.draw::<u32>(),
                    denominator: drawn.draw::<u32>(),
                },
                format: directx_graphics_infrastructure::enumerations::Format(drawn.draw()),
                scanline_ordering: directx_graphics_infrastructure::enumerations::ModeScanlineOrder(
                    drawn.draw(),
                ),
                scaling: directx_graphics_infrastructure::enumerations::ModeScaling(drawn.draw()),
                stereo: drawn.truth(),
            })
            .collect())
    }
    fn find_closest_matching_mode1(
        &self,
        mode_to_match: &directx_graphics_infrastructure::structures::ModeDesc1,
        concerned_device: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<
        directx_graphics_infrastructure::structures::ModeDesc1,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &mode_to_match;
        let _ = &concerned_device;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT1_FIND_CLOSEST_MATCHING_MODE1,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(mode_to_match={:?}, concerned_device={:?})",
                directx_graphics_infrastructure::names::IDXGI_OUTPUT1_FIND_CLOSEST_MATCHING_MODE1,
                mode_to_match,
                concerned_device.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| match &object {
                        directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                            directx_graphics_infrastructure::names::ADAPTER_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                            directx_graphics_infrastructure::names::DEBUG_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                            directx_graphics_infrastructure::names::DEVICE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                            directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                            directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                            directx_graphics_infrastructure::names::RESOURCE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                            directx_graphics_infrastructure::names::SURFACE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                            directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                            "foreign".to_string(),
                    }
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT1_FIND_CLOSEST_MATCHING_MODE1,
            ));
        }
        Ok(directx_graphics_infrastructure::structures::ModeDesc1 {
            width: drawn.draw::<u32>(),
            height: drawn.draw::<u32>(),
            refresh_rate: directx_graphics_infrastructure::structures::Rational {
                numerator: drawn.draw::<u32>(),
                denominator: drawn.draw::<u32>(),
            },
            format: directx_graphics_infrastructure::enumerations::Format(drawn.draw()),
            scanline_ordering: directx_graphics_infrastructure::enumerations::ModeScanlineOrder(
                drawn.draw(),
            ),
            scaling: directx_graphics_infrastructure::enumerations::ModeScaling(drawn.draw()),
            stereo: drawn.truth(),
        })
    }
    fn get_display_surface_data1(
        &self,
        destination: &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &destination;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT1_GET_DISPLAY_SURFACE_DATA1,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(destination={:?})",
                directx_graphics_infrastructure::names::IDXGI_OUTPUT1_GET_DISPLAY_SURFACE_DATA1,
                named(
                    directx_graphics_infrastructure::names::RESOURCE_KIND,
                    destination.identity()
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT1_GET_DISPLAY_SURFACE_DATA1,
            ));
        }
        Ok(())
    }
    fn duplicate_output(&self, device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>) -> Result<<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::OutputDuplication, component_object_model::structures::HResult>{
        let _ = &device;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT1_DUPLICATE_OUTPUT,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(device={:?})",
                directx_graphics_infrastructure::names::IDXGI_OUTPUT1_DUPLICATE_OUTPUT,
                match &device {
                    directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                        directx_graphics_infrastructure::names::ADAPTER_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                        directx_graphics_infrastructure::names::DEBUG_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                        directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                        directx_graphics_infrastructure::names::DEVICE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                        directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                        directx_graphics_infrastructure::names::FACTORY_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                        directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                        directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                        directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                        directx_graphics_infrastructure::names::OUTPUT_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                        directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                        directx_graphics_infrastructure::names::RESOURCE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                        directx_graphics_infrastructure::names::SURFACE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                        directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                        directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                        directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                        "foreign".to_string(),
                }
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT1_DUPLICATE_OUTPUT,
            ));
        }
        Ok(RecordedOutputDuplication::new())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Output for RecordedOutput<A> {
    fn get_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::OutputDesc,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DESC,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DESC),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DESC,
            ));
        }
        Ok(directx_graphics_infrastructure::structures::OutputDesc {
            device_name: core::array::from_fn(|_| drawn.draw::<u16>()),
            desktop_coordinates: component_object_model::structures::Rect {
                left: drawn.draw::<i32>(),
                top: drawn.draw::<i32>(),
                right: drawn.draw::<i32>(),
                bottom: drawn.draw::<i32>(),
            },
            attached_to_desktop: drawn.truth(),
            rotation: directx_graphics_infrastructure::enumerations::ModeRotation(drawn.draw()),
            monitor: component_object_model::structures::Hmonitor(drawn.draw()),
        })
    }
    fn get_display_mode_list(
        &self,
        enum_format: directx_graphics_infrastructure::enumerations::Format,
        flags: directx_graphics_infrastructure::enumerations::EnumModes,
    ) -> Result<
        Vec<directx_graphics_infrastructure::structures::ModeDesc>,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &enum_format;
        let _ = &flags;
        <A as Recorded>::record(format!(
            "{}(enum_format={:?}, flags={:?})",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DISPLAY_MODE_LIST,
            enum_format,
            flags
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(enum_format={:?}, flags={:?})",
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DISPLAY_MODE_LIST,
                enum_format,
                flags
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DISPLAY_MODE_LIST,
            ));
        }
        Ok((0..<A as Recorded>::answered_list_length())
            .map(|_| directx_graphics_infrastructure::structures::ModeDesc {
                width: drawn.draw::<u32>(),
                height: drawn.draw::<u32>(),
                refresh_rate: directx_graphics_infrastructure::structures::Rational {
                    numerator: drawn.draw::<u32>(),
                    denominator: drawn.draw::<u32>(),
                },
                format: directx_graphics_infrastructure::enumerations::Format(drawn.draw()),
                scanline_ordering: directx_graphics_infrastructure::enumerations::ModeScanlineOrder(
                    drawn.draw(),
                ),
                scaling: directx_graphics_infrastructure::enumerations::ModeScaling(drawn.draw()),
            })
            .collect())
    }
    fn find_closest_matching_mode(
        &self,
        mode_to_match: &directx_graphics_infrastructure::structures::ModeDesc,
        concerned_device: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<
        directx_graphics_infrastructure::structures::ModeDesc,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &mode_to_match;
        let _ = &concerned_device;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_FIND_CLOSEST_MATCHING_MODE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(mode_to_match={:?}, concerned_device={:?})",
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_FIND_CLOSEST_MATCHING_MODE,
                mode_to_match,
                concerned_device.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| match &object {
                        directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                            directx_graphics_infrastructure::names::ADAPTER_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                            directx_graphics_infrastructure::names::DEBUG_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                            directx_graphics_infrastructure::names::DEVICE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                            directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                            directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                            directx_graphics_infrastructure::names::RESOURCE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                            directx_graphics_infrastructure::names::SURFACE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                            directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                            "foreign".to_string(),
                    }
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_FIND_CLOSEST_MATCHING_MODE,
            ));
        }
        Ok(directx_graphics_infrastructure::structures::ModeDesc {
            width: drawn.draw::<u32>(),
            height: drawn.draw::<u32>(),
            refresh_rate: directx_graphics_infrastructure::structures::Rational {
                numerator: drawn.draw::<u32>(),
                denominator: drawn.draw::<u32>(),
            },
            format: directx_graphics_infrastructure::enumerations::Format(drawn.draw()),
            scanline_ordering: directx_graphics_infrastructure::enumerations::ModeScanlineOrder(
                drawn.draw(),
            ),
            scaling: directx_graphics_infrastructure::enumerations::ModeScaling(drawn.draw()),
        })
    }
    fn wait_for_v_blank(&self) -> Result<(), component_object_model::structures::HResult> {
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_WAIT_FOR_V_BLANK,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_OUTPUT_WAIT_FOR_V_BLANK),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_WAIT_FOR_V_BLANK,
            ));
        }
        Ok(())
    }
    fn take_ownership(
        &self,
        device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        exclusive: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &device;
        let _ = &exclusive;
        <A as Recorded>::record(format!(
            "{}(exclusive={:?})",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_TAKE_OWNERSHIP,
            exclusive
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(device={:?}, exclusive={:?})",
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_TAKE_OWNERSHIP,
                match &device {
                    directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                        directx_graphics_infrastructure::names::ADAPTER_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                        directx_graphics_infrastructure::names::DEBUG_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                        directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                        directx_graphics_infrastructure::names::DEVICE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                        directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                        directx_graphics_infrastructure::names::FACTORY_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                        directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                        directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                        directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                        directx_graphics_infrastructure::names::OUTPUT_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                        directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                        directx_graphics_infrastructure::names::RESOURCE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                        directx_graphics_infrastructure::names::SURFACE_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                        directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                        directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                        directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                        x.identity()
                    ),
                    directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                        "foreign".to_string(),
                },
                exclusive
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_TAKE_OWNERSHIP,
            ));
        }
        Ok(())
    }
    fn release_ownership(&self) {
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_RELEASE_OWNERSHIP,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_OUTPUT_RELEASE_OWNERSHIP),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn get_gamma_control_capabilities(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::GammaControlCapabilities,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_GAMMA_CONTROL_CAPABILITIES,
        ));
        <A as Recorded>::record_arguments(
            called(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_GAMMA_CONTROL_CAPABILITIES,
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_GAMMA_CONTROL_CAPABILITIES,
            ));
        }
        Ok(
            directx_graphics_infrastructure::structures::GammaControlCapabilities {
                scale_and_offset_supported: drawn.truth(),
                max_converted_value: drawn.draw_half::<f32>(),
                min_converted_value: drawn.draw_half::<f32>(),
                num_gamma_control_points: drawn.draw::<u32>(),
                control_point_positions: core::array::from_fn(|_| drawn.draw_half::<f32>()),
            },
        )
    }
    fn set_gamma_control(
        &self,
        array: &directx_graphics_infrastructure::structures::GammaControl,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &array;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_SET_GAMMA_CONTROL,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(array={:?})",
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_SET_GAMMA_CONTROL,
                array
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_SET_GAMMA_CONTROL,
            ));
        }
        Ok(())
    }
    fn get_gamma_control(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::GammaControl,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_GAMMA_CONTROL,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_GAMMA_CONTROL),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_GAMMA_CONTROL,
            ));
        }
        Ok(directx_graphics_infrastructure::structures::GammaControl {
            scale: directx_graphics_infrastructure::structures::Rgb {
                red: drawn.draw_half::<f32>(),
                green: drawn.draw_half::<f32>(),
                blue: drawn.draw_half::<f32>(),
            },
            offset: directx_graphics_infrastructure::structures::Rgb {
                red: drawn.draw_half::<f32>(),
                green: drawn.draw_half::<f32>(),
                blue: drawn.draw_half::<f32>(),
            },
            gamma_curve: core::array::from_fn(|_| {
                directx_graphics_infrastructure::structures::Rgb {
                    red: drawn.draw_half::<f32>(),
                    green: drawn.draw_half::<f32>(),
                    blue: drawn.draw_half::<f32>(),
                }
            }),
        })
    }
    fn set_display_surface(
        &self,
        scanout_surface: &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &scanout_surface;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_SET_DISPLAY_SURFACE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(scanout_surface={:?})",
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_SET_DISPLAY_SURFACE,
                named(
                    directx_graphics_infrastructure::names::SURFACE_KIND,
                    scanout_surface.identity()
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_SET_DISPLAY_SURFACE,
            ));
        }
        Ok(())
    }
    fn get_display_surface_data(
        &self,
        destination: &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &destination;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DISPLAY_SURFACE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(destination={:?})",
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DISPLAY_SURFACE_DATA,
                named(
                    directx_graphics_infrastructure::names::SURFACE_KIND,
                    destination.identity()
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DISPLAY_SURFACE_DATA,
            ));
        }
        Ok(())
    }
    fn get_frame_statistics(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::FrameStatistics,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_FRAME_STATISTICS,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_FRAME_STATISTICS),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_FRAME_STATISTICS,
            ));
        }
        Ok(
            directx_graphics_infrastructure::structures::FrameStatistics {
                present_count: drawn.draw::<u32>(),
                present_refresh_count: drawn.draw::<u32>(),
                sync_refresh_count: drawn.draw::<u32>(),
                sync_qpc_time: drawn.draw::<i64>(),
                sync_gpu_time: drawn.draw::<i64>(),
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Object for RecordedOutput<A> {
    type Api = A;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                name,
                data
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            ));
        }
        Ok(())
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &unknown;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, unknown={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                name,
                unknown.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| match &object {
                        directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                            directx_graphics_infrastructure::names::ADAPTER_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                            directx_graphics_infrastructure::names::DEBUG_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                            directx_graphics_infrastructure::names::DEVICE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                            directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                            directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                            directx_graphics_infrastructure::names::RESOURCE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                            directx_graphics_infrastructure::names::SURFACE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                            directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                            "foreign".to_string(),
                    }
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            ));
        }
        Ok(())
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
                name,
                data.as_ref().map(|held| byte_count(held))
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::OutputDuplication
    for RecordedOutputDuplication<A>
{
    fn get_desc(&self) -> directx_graphics_infrastructure::structures::OutduplDesc {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_DESC,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_DESC),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                    self.identity()
                )
            ),
        );
        directx_graphics_infrastructure::structures::OutduplDesc {
            mode_desc: directx_graphics_infrastructure::structures::ModeDesc {
                width: drawn.draw::<u32>(),
                height: drawn.draw::<u32>(),
                refresh_rate: directx_graphics_infrastructure::structures::Rational {
                    numerator: drawn.draw::<u32>(),
                    denominator: drawn.draw::<u32>(),
                },
                format: directx_graphics_infrastructure::enumerations::Format(drawn.draw()),
                scanline_ordering: directx_graphics_infrastructure::enumerations::ModeScanlineOrder(
                    drawn.draw(),
                ),
                scaling: directx_graphics_infrastructure::enumerations::ModeScaling(drawn.draw()),
            },
            rotation: directx_graphics_infrastructure::enumerations::ModeRotation(drawn.draw()),
            desktop_image_in_system_memory: drawn.truth(),
        }
    }
    fn acquire_next_frame(
        &self,
        timeout_in_milliseconds: u32,
    ) -> Result<
        (
            directx_graphics_infrastructure::structures::OutduplFrameInfo,
            <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource,
        ),
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &timeout_in_milliseconds;
        <A as Recorded>::record(format!(
            "{}(timeout_in_milliseconds={:?})",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_ACQUIRE_NEXT_FRAME,
            timeout_in_milliseconds
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(timeout_in_milliseconds={:?})",
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_ACQUIRE_NEXT_FRAME,
                timeout_in_milliseconds
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_ACQUIRE_NEXT_FRAME,
            ));
        }
        Ok((
            directx_graphics_infrastructure::structures::OutduplFrameInfo {
                last_present_time: drawn.draw::<i64>(),
                last_mouse_update_time: drawn.draw::<i64>(),
                accumulated_frames: drawn.draw::<u32>(),
                rects_coalesced: drawn.truth(),
                protected_content_masked_out: drawn.truth(),
                pointer_position:
                    directx_graphics_infrastructure::structures::OutduplPointerPosition {
                        position: component_object_model::structures::Point {
                            x: drawn.draw::<i32>(),
                            y: drawn.draw::<i32>(),
                        },
                        visible: drawn.truth(),
                    },
                total_metadata_buffer_size: drawn.draw::<u32>(),
                pointer_shape_buffer_size: drawn.draw::<u32>(),
            },
            RecordedResource::new(),
        ))
    }
    fn get_frame_dirty_rects(
        &self,
        dirty_rects_buffer: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &dirty_rects_buffer;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_DIRTY_RECTS,
        ));
        <A as Recorded>::record_arguments(format!("{}(dirty_rects_buffer={:?})", directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_DIRTY_RECTS, byte_count(&dirty_rects_buffer)), &format!(" on {}", named(directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_DIRTY_RECTS));
        }
        if drawn.is_known() {
            let mut filled = KnownValues::new();
            known_fill(dirty_rects_buffer, filled.draw::<usize>());
        }
        Ok(drawn.draw::<u32>())
    }
    fn get_frame_move_rects(
        &self,
        move_rect_buffer: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &move_rect_buffer;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_MOVE_RECTS,
        ));
        <A as Recorded>::record_arguments(format!("{}(move_rect_buffer={:?})", directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_MOVE_RECTS, byte_count(&move_rect_buffer)), &format!(" on {}", named(directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_MOVE_RECTS));
        }
        if drawn.is_known() {
            let mut filled = KnownValues::new();
            known_fill(move_rect_buffer, filled.draw::<usize>());
        }
        Ok(drawn.draw::<u32>())
    }
    fn get_frame_pointer_shape(
        &self,
        pointer_shape_buffer: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<
        (
            u32,
            directx_graphics_infrastructure::structures::OutduplPointerShapeInfo,
        ),
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &pointer_shape_buffer;
        <A as Recorded>::record(called(directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_POINTER_SHAPE));
        <A as Recorded>::record_arguments(format!("{}(pointer_shape_buffer={:?})", directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_POINTER_SHAPE, byte_count(&pointer_shape_buffer)), &format!(" on {}", named(directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_POINTER_SHAPE));
        }
        if drawn.is_known() {
            let mut filled = KnownValues::new();
            known_fill(pointer_shape_buffer, filled.draw::<usize>());
        }
        Ok((
            drawn.draw::<u32>(),
            directx_graphics_infrastructure::structures::OutduplPointerShapeInfo {
                type_: drawn.draw::<u32>(),
                width: drawn.draw::<u32>(),
                height: drawn.draw::<u32>(),
                pitch: drawn.draw::<u32>(),
                hot_spot: component_object_model::structures::Point {
                    x: drawn.draw::<i32>(),
                    y: drawn.draw::<i32>(),
                },
            },
        ))
    }
    fn map_desktop_surface(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::MappedRect,
        component_object_model::structures::HResult,
    > {
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_MAP_DESKTOP_SURFACE,
        ));
        <A as Recorded>::record_arguments(called(directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_MAP_DESKTOP_SURFACE), &format!(" on {}", named(directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_MAP_DESKTOP_SURFACE));
        }
        Err(E_NOTIMPL)
    }
    fn un_map_desktop_surface(&self) -> Result<(), component_object_model::structures::HResult> {
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_UN_MAP_DESKTOP_SURFACE,
        ));
        <A as Recorded>::record_arguments(called(directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_UN_MAP_DESKTOP_SURFACE), &format!(" on {}", named(directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_UN_MAP_DESKTOP_SURFACE));
        }
        Ok(())
    }
    fn release_frame(&self) -> Result<(), component_object_model::structures::HResult> {
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_RELEASE_FRAME,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_RELEASE_FRAME),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_RELEASE_FRAME,
            ));
        }
        Ok(())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Object for RecordedOutputDuplication<A> {
    type Api = A;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                name,
                data
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            ));
        }
        Ok(())
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &unknown;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, unknown={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                name,
                unknown.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| match &object {
                        directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                            directx_graphics_infrastructure::names::ADAPTER_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                            directx_graphics_infrastructure::names::DEBUG_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                            directx_graphics_infrastructure::names::DEVICE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                            directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                            directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                            directx_graphics_infrastructure::names::RESOURCE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                            directx_graphics_infrastructure::names::SURFACE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                            directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                            "foreign".to_string(),
                    }
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            ));
        }
        Ok(())
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
                name,
                data.as_ref().map(|held| byte_count(held))
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Resource1 for RecordedResource<A> {
    fn create_subresource_surface(
        &self,
        index: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface,
        component_object_model::structures::HResult,
    > {
        let _ = &index;
        <A as Recorded>::record(format!(
            "{}(index={:?})",
            directx_graphics_infrastructure::names::IDXGI_RESOURCE1_CREATE_SUBRESOURCE_SURFACE,
            index
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(index={:?})",
                directx_graphics_infrastructure::names::IDXGI_RESOURCE1_CREATE_SUBRESOURCE_SURFACE,
                index
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::RESOURCE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_RESOURCE1_CREATE_SUBRESOURCE_SURFACE,
            ));
        }
        Ok(RecordedSurface::new())
    }
    fn create_shared_handle(
        &self,
        attributes: Option<&component_object_model::structures::SecurityAttributes>,
        dw_access: u32,
        lp_name: Option<&[u16]>,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        let _ = &attributes;
        let _ = &dw_access;
        let _ = &lp_name;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_RESOURCE1_CREATE_SHARED_HANDLE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(attributes={:?}, dw_access={:?}, lp_name={:?})",
                directx_graphics_infrastructure::names::IDXGI_RESOURCE1_CREATE_SHARED_HANDLE,
                attributes,
                dw_access,
                lp_name
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::RESOURCE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_RESOURCE1_CREATE_SHARED_HANDLE,
            ));
        }
        Err(E_NOTIMPL)
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Resource for RecordedResource<A> {
    fn get_shared_handle(
        &self,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_RESOURCE_GET_SHARED_HANDLE,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_RESOURCE_GET_SHARED_HANDLE),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::RESOURCE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_RESOURCE_GET_SHARED_HANDLE,
            ));
        }
        Ok(component_object_model::structures::Handle(drawn.draw()))
    }
    fn get_usage(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::Usage,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_RESOURCE_GET_USAGE,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_RESOURCE_GET_USAGE),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::RESOURCE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_RESOURCE_GET_USAGE,
            ));
        }
        Ok(directx_graphics_infrastructure::enumerations::Usage(
            drawn.draw(),
        ))
    }
    fn set_eviction_priority(
        &self,
        eviction_priority: directx_graphics_infrastructure::enumerations::ResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &eviction_priority;
        <A as Recorded>::record(format!(
            "{}(eviction_priority={:?})",
            directx_graphics_infrastructure::names::IDXGI_RESOURCE_SET_EVICTION_PRIORITY,
            eviction_priority
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(eviction_priority={:?})",
                directx_graphics_infrastructure::names::IDXGI_RESOURCE_SET_EVICTION_PRIORITY,
                eviction_priority
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::RESOURCE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_RESOURCE_SET_EVICTION_PRIORITY,
            ));
        }
        Ok(())
    }
    fn get_eviction_priority(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ResourcePriority,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_RESOURCE_GET_EVICTION_PRIORITY,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_RESOURCE_GET_EVICTION_PRIORITY),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::RESOURCE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_RESOURCE_GET_EVICTION_PRIORITY,
            ));
        }
        Ok(directx_graphics_infrastructure::enumerations::ResourcePriority(drawn.draw()))
    }
}

impl<A: Recorded> directx_graphics_infrastructure::DeviceSubObject for RecordedResource<A> {
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::RESOURCE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Object for RecordedResource<A> {
    type Api = A;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                name,
                data
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::RESOURCE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            ));
        }
        Ok(())
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &unknown;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, unknown={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                name,
                unknown.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| match &object {
                        directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                            directx_graphics_infrastructure::names::ADAPTER_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                            directx_graphics_infrastructure::names::DEBUG_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                            directx_graphics_infrastructure::names::DEVICE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                            directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                            directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                            directx_graphics_infrastructure::names::RESOURCE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                            directx_graphics_infrastructure::names::SURFACE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                            directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                            "foreign".to_string(),
                    }
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::RESOURCE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            ));
        }
        Ok(())
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
                name,
                data.as_ref().map(|held| byte_count(held))
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::RESOURCE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::RESOURCE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Surface2 for RecordedSurface<A> {
    fn get_resource(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        (
            directx_graphics_infrastructure::UnknownObject<Self::Api>,
            u32,
        ),
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SURFACE2_GET_RESOURCE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_SURFACE2_GET_RESOURCE,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SURFACE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SURFACE2_GET_RESOURCE,
            ));
        }
        Ok((
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
            drawn.draw::<u32>(),
        ))
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Surface1 for RecordedSurface<A> {
    fn get_dc(
        &self,
        discard: bool,
    ) -> Result<component_object_model::structures::Hdc, component_object_model::structures::HResult>
    {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &discard;
        <A as Recorded>::record(format!(
            "{}(discard={:?})",
            directx_graphics_infrastructure::names::IDXGI_SURFACE1_GET_DC,
            discard
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(discard={:?})",
                directx_graphics_infrastructure::names::IDXGI_SURFACE1_GET_DC,
                discard
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SURFACE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SURFACE1_GET_DC,
            ));
        }
        Ok(component_object_model::structures::Hdc(drawn.draw()))
    }
    fn release_dc(
        &self,
        dirty_rect: Option<&component_object_model::structures::Rect>,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &dirty_rect;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SURFACE1_RELEASE_DC,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(dirty_rect={:?})",
                directx_graphics_infrastructure::names::IDXGI_SURFACE1_RELEASE_DC,
                dirty_rect
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SURFACE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SURFACE1_RELEASE_DC,
            ));
        }
        Ok(())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Surface for RecordedSurface<A> {
    fn get_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::SurfaceDesc,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SURFACE_GET_DESC,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_SURFACE_GET_DESC),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SURFACE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SURFACE_GET_DESC,
            ));
        }
        Ok(directx_graphics_infrastructure::structures::SurfaceDesc {
            width: drawn.draw::<u32>(),
            height: drawn.draw::<u32>(),
            format: directx_graphics_infrastructure::enumerations::Format(drawn.draw()),
            sample_desc: directx_graphics_infrastructure::structures::SampleDesc {
                count: drawn.draw::<u32>(),
                quality: drawn.draw::<u32>(),
            },
        })
    }
    fn map(
        &self,
        map_flags: directx_graphics_infrastructure::enumerations::MapFlags,
    ) -> Result<
        directx_graphics_infrastructure::structures::MappedRect,
        component_object_model::structures::HResult,
    > {
        let _ = &map_flags;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SURFACE_MAP,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(map_flags={:?})",
                directx_graphics_infrastructure::names::IDXGI_SURFACE_MAP,
                map_flags
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SURFACE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SURFACE_MAP,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn unmap(&self) -> Result<(), component_object_model::structures::HResult> {
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SURFACE_UNMAP,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_SURFACE_UNMAP),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SURFACE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SURFACE_UNMAP,
            ));
        }
        Ok(())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::DeviceSubObject for RecordedSurface<A> {
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SURFACE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Object for RecordedSurface<A> {
    type Api = A;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                name,
                data
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SURFACE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            ));
        }
        Ok(())
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &unknown;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, unknown={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                name,
                unknown.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| match &object {
                        directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                            directx_graphics_infrastructure::names::ADAPTER_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                            directx_graphics_infrastructure::names::DEBUG_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                            directx_graphics_infrastructure::names::DEVICE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                            directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                            directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                            directx_graphics_infrastructure::names::RESOURCE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                            directx_graphics_infrastructure::names::SURFACE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                            directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                            "foreign".to_string(),
                    }
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SURFACE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            ));
        }
        Ok(())
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
                name,
                data.as_ref().map(|held| byte_count(held))
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SURFACE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SURFACE_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::SwapChain4 for RecordedSwapChain<A> {
    fn set_hdr_meta_data(
        &self,
        type_: directx_graphics_infrastructure::enumerations::HdrMetadataType,
        meta_data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &type_;
        let _ = &meta_data;
        <A as Recorded>::record(format!(
            "{}(type_={:?})",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN4_SET_HDR_META_DATA,
            type_
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(type_={:?}, meta_data={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN4_SET_HDR_META_DATA,
                type_,
                meta_data
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN4_SET_HDR_META_DATA,
            ));
        }
        Ok(())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::SwapChain3 for RecordedSwapChain<A> {
    fn get_current_back_buffer_index(&self) -> u32 {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_GET_CURRENT_BACK_BUFFER_INDEX,
        ));
        <A as Recorded>::record_arguments(called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_GET_CURRENT_BACK_BUFFER_INDEX), &format!(" on {}", named(directx_graphics_infrastructure::names::SWAP_CHAIN_KIND, self.identity())));
        drawn.draw::<u32>()
    }
    fn check_color_space_support(
        &self,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &color_space;
        <A as Recorded>::record(format!(
            "{}(color_space={:?})",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_CHECK_COLOR_SPACE_SUPPORT,
            color_space
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(color_space={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_CHECK_COLOR_SPACE_SUPPORT,
                color_space
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_CHECK_COLOR_SPACE_SUPPORT,
            ));
        }
        Ok(drawn.draw::<u32>())
    }
    fn set_color_space1(
        &self,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &color_space;
        <A as Recorded>::record(format!(
            "{}(color_space={:?})",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_SET_COLOR_SPACE1,
            color_space
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(color_space={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_SET_COLOR_SPACE1,
                color_space
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_SET_COLOR_SPACE1,
            ));
        }
        Ok(())
    }
    fn resize_buffers1(
        &self,
        width: u32,
        height: u32,
        format: directx_graphics_infrastructure::enumerations::Format,
        swap_chain_flags: u32,
        creation_node_mask: &[u32],
        present_queue: &[Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>],
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &width;
        let _ = &height;
        let _ = &format;
        let _ = &swap_chain_flags;
        let _ = &creation_node_mask;
        let _ = &present_queue;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_RESIZE_BUFFERS1,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(width={:?}, height={:?}, format={:?}, swap_chain_flags={:?}, creation_node_mask={:?}, present_queue={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_RESIZE_BUFFERS1,
                width,
                height,
                format,
                swap_chain_flags,
                creation_node_mask,
                present_queue
                    .iter()
                    .map(|item| item.as_ref().map_or_else(
                        || "none".to_string(),
                        |object| match &object {
                            directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                                directx_graphics_infrastructure::names::ADAPTER_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                                directx_graphics_infrastructure::names::DEBUG_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) =>
                                named(
                                    directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                                    x.identity()
                                ),
                            directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                                directx_graphics_infrastructure::names::DEVICE_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::DisplayControl(x) =>
                                named(
                                    directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                                    x.identity()
                                ),
                            directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                                directx_graphics_infrastructure::names::FACTORY_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                                directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                                directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                                directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                                directx_graphics_infrastructure::names::OUTPUT_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) =>
                                named(
                                    directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                                    x.identity()
                                ),
                            directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                                directx_graphics_infrastructure::names::RESOURCE_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                                directx_graphics_infrastructure::names::SURFACE_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                                directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                                x.identity()
                            ),
                            directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) =>
                                named(
                                    directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                                    x.identity()
                                ),
                            directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) =>
                                named(
                                    directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                                    x.identity()
                                ),
                            directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                                "foreign".to_string(),
                        }
                    ))
                    .collect::<Vec<_>>()
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_RESIZE_BUFFERS1,
            ));
        }
        Err(E_NOTIMPL)
    }
}

impl<A: Recorded> directx_graphics_infrastructure::SwapChain2 for RecordedSwapChain<A> {
    fn set_source_size(
        &self,
        width: u32,
        height: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &width;
        let _ = &height;
        <A as Recorded>::record(format!(
            "{}(width={:?}, height={:?})",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_SET_SOURCE_SIZE,
            width,
            height
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(width={:?}, height={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_SET_SOURCE_SIZE,
                width,
                height
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_SET_SOURCE_SIZE,
            ));
        }
        Ok(())
    }
    fn get_source_size(&self) -> Result<(u32, u32), component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_SOURCE_SIZE,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_SOURCE_SIZE),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_SOURCE_SIZE,
            ));
        }
        Ok((drawn.draw::<u32>(), drawn.draw::<u32>()))
    }
    fn set_maximum_frame_latency(
        &self,
        max_latency: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &max_latency;
        <A as Recorded>::record(format!(
            "{}(max_latency={:?})",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_SET_MAXIMUM_FRAME_LATENCY,
            max_latency
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(max_latency={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_SET_MAXIMUM_FRAME_LATENCY,
                max_latency
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_SET_MAXIMUM_FRAME_LATENCY,
            ));
        }
        Ok(())
    }
    fn get_maximum_frame_latency(
        &self,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_MAXIMUM_FRAME_LATENCY,
        ));
        <A as Recorded>::record_arguments(
            called(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_MAXIMUM_FRAME_LATENCY,
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_MAXIMUM_FRAME_LATENCY,
            ));
        }
        Ok(drawn.draw::<u32>())
    }
    fn get_frame_latency_waitable_object(&self) -> component_object_model::structures::Handle {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_FRAME_LATENCY_WAITABLE_OBJECT));
        <A as Recorded>::record_arguments(called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_FRAME_LATENCY_WAITABLE_OBJECT), &format!(" on {}", named(directx_graphics_infrastructure::names::SWAP_CHAIN_KIND, self.identity())));
        component_object_model::structures::Handle(drawn.draw())
    }
    fn set_matrix_transform(
        &self,
        matrix: &directx_graphics_infrastructure::structures::Matrix3x2F,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &matrix;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_SET_MATRIX_TRANSFORM,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(matrix={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_SET_MATRIX_TRANSFORM,
                matrix
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_SET_MATRIX_TRANSFORM,
            ));
        }
        Ok(())
    }
    fn get_matrix_transform(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::Matrix3x2F,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_MATRIX_TRANSFORM,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_MATRIX_TRANSFORM),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_MATRIX_TRANSFORM,
            ));
        }
        Ok(directx_graphics_infrastructure::structures::Matrix3x2F {
            _11: drawn.draw_half::<f32>(),
            _12: drawn.draw_half::<f32>(),
            _21: drawn.draw_half::<f32>(),
            _22: drawn.draw_half::<f32>(),
            _31: drawn.draw_half::<f32>(),
            _32: drawn.draw_half::<f32>(),
        })
    }
}

impl<A: Recorded> directx_graphics_infrastructure::SwapChain1 for RecordedSwapChain<A> {
    fn get_desc1(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::SwapChainDesc1,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_DESC1,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_DESC1),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_DESC1,
            ));
        }
        Ok(
            directx_graphics_infrastructure::structures::SwapChainDesc1 {
                width: drawn.draw::<u32>(),
                height: drawn.draw::<u32>(),
                format: directx_graphics_infrastructure::enumerations::Format(drawn.draw()),
                stereo: drawn.truth(),
                sample_desc: directx_graphics_infrastructure::structures::SampleDesc {
                    count: drawn.draw::<u32>(),
                    quality: drawn.draw::<u32>(),
                },
                buffer_usage: directx_graphics_infrastructure::enumerations::Usage(drawn.draw()),
                buffer_count: drawn.draw::<u32>(),
                scaling: directx_graphics_infrastructure::enumerations::Scaling(drawn.draw()),
                swap_effect: directx_graphics_infrastructure::enumerations::SwapEffect(
                    drawn.draw(),
                ),
                alpha_mode: directx_graphics_infrastructure::enumerations::AlphaMode(drawn.draw()),
                flags: drawn.draw::<u32>(),
            },
        )
    }
    fn get_fullscreen_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::SwapChainFullscreenDesc,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_FULLSCREEN_DESC,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_FULLSCREEN_DESC),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_FULLSCREEN_DESC,
            ));
        }
        Ok(
            directx_graphics_infrastructure::structures::SwapChainFullscreenDesc {
                refresh_rate: directx_graphics_infrastructure::structures::Rational {
                    numerator: drawn.draw::<u32>(),
                    denominator: drawn.draw::<u32>(),
                },
                scanline_ordering: directx_graphics_infrastructure::enumerations::ModeScanlineOrder(
                    drawn.draw(),
                ),
                scaling: directx_graphics_infrastructure::enumerations::ModeScaling(drawn.draw()),
                windowed: drawn.truth(),
            },
        )
    }
    fn get_hwnd(
        &self,
    ) -> Result<component_object_model::structures::Hwnd, component_object_model::structures::HResult>
    {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_HWND,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_HWND),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_HWND,
            ));
        }
        Ok(component_object_model::structures::Hwnd(drawn.draw()))
    }
    fn get_core_window(
        &self,
        refiid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &refiid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_CORE_WINDOW,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(refiid={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_CORE_WINDOW,
                refiid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_CORE_WINDOW,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(refiid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
    fn present1(
        &self,
        sync_interval: u32,
        present_flags: directx_graphics_infrastructure::enumerations::Present,
        present_parameters: &directx_graphics_infrastructure::structures::PresentParameters,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &sync_interval;
        let _ = &present_flags;
        let _ = &present_parameters;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_PRESENT1,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(sync_interval={:?}, present_flags={:?}, present_parameters={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_PRESENT1,
                sync_interval,
                present_flags,
                present_parameters
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_PRESENT1,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn is_temporary_mono_supported(&self) -> bool {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_IS_TEMPORARY_MONO_SUPPORTED,
        ));
        <A as Recorded>::record_arguments(called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_IS_TEMPORARY_MONO_SUPPORTED), &format!(" on {}", named(directx_graphics_infrastructure::names::SWAP_CHAIN_KIND, self.identity())));
        drawn.truth()
    }
    fn get_restrict_to_output(
        &self,
    ) -> Result<
        Option<
            <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        >,
        component_object_model::structures::HResult,
    > {
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_RESTRICT_TO_OUTPUT,
        ));
        <A as Recorded>::record_arguments(
            called(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_RESTRICT_TO_OUTPUT,
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_RESTRICT_TO_OUTPUT,
            ));
        }
        Ok(if <A as Recorded>::answering_none() {
            None
        } else {
            Some(RecordedOutput::new())
        })
    }
    fn set_background_color(
        &self,
        color: &directx_graphics_infrastructure::structures::Rgba,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &color;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_SET_BACKGROUND_COLOR,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(color={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_SET_BACKGROUND_COLOR,
                color
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_SET_BACKGROUND_COLOR,
            ));
        }
        Ok(())
    }
    fn get_background_color(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::Rgba,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_BACKGROUND_COLOR,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_BACKGROUND_COLOR),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_BACKGROUND_COLOR,
            ));
        }
        Ok(directx_graphics_infrastructure::structures::Rgba {
            r: drawn.draw_half::<f32>(),
            g: drawn.draw_half::<f32>(),
            b: drawn.draw_half::<f32>(),
            a: drawn.draw_half::<f32>(),
        })
    }
    fn set_rotation(
        &self,
        rotation: directx_graphics_infrastructure::enumerations::ModeRotation,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &rotation;
        <A as Recorded>::record(format!(
            "{}(rotation={:?})",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_SET_ROTATION,
            rotation
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(rotation={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_SET_ROTATION,
                rotation
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_SET_ROTATION,
            ));
        }
        Ok(())
    }
    fn get_rotation(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ModeRotation,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_ROTATION,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_ROTATION),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_ROTATION,
            ));
        }
        Ok(directx_graphics_infrastructure::enumerations::ModeRotation(
            drawn.draw(),
        ))
    }
}

impl<A: Recorded> directx_graphics_infrastructure::SwapChain for RecordedSwapChain<A> {
    fn present(
        &self,
        sync_interval: u32,
        flags: directx_graphics_infrastructure::enumerations::Present,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &sync_interval;
        let _ = &flags;
        <A as Recorded>::record(format!(
            "{}(sync_interval={:?}, flags={:?})",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_PRESENT,
            sync_interval,
            flags
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(sync_interval={:?}, flags={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_PRESENT,
                sync_interval,
                flags
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_PRESENT,
            ));
        }
        Ok(())
    }
    fn get_buffer(
        &self,
        buffer: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Buffer,
        component_object_model::structures::HResult,
    > {
        let _ = &buffer;
        <A as Recorded>::record(format!(
            "{}(buffer={:?})",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_BUFFER,
            buffer
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(buffer={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_BUFFER,
                buffer
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_BUFFER,
            ));
        }
        A::made_buffer().ok_or(E_NOTIMPL)
    }
    fn set_fullscreen_state(
        &self,
        fullscreen: bool,
        target: Option<
            &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &fullscreen;
        let _ = &target;
        <A as Recorded>::record(format!(
            "{}(fullscreen={:?})",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_SET_FULLSCREEN_STATE,
            fullscreen
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(fullscreen={:?}, target={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_SET_FULLSCREEN_STATE,
                fullscreen,
                target.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| named(
                        directx_graphics_infrastructure::names::OUTPUT_KIND,
                        object.identity()
                    )
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_SET_FULLSCREEN_STATE,
            ));
        }
        Ok(())
    }
    fn get_fullscreen_state(
        &self,
    ) -> Result<
        (
            bool,
            <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        ),
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_FULLSCREEN_STATE,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_FULLSCREEN_STATE),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_FULLSCREEN_STATE,
            ));
        }
        Ok((drawn.truth(), RecordedOutput::new()))
    }
    fn get_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::SwapChainDesc,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_DESC,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_DESC),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_DESC,
            ));
        }
        Ok(directx_graphics_infrastructure::structures::SwapChainDesc {
            buffer_desc: directx_graphics_infrastructure::structures::ModeDesc {
                width: drawn.draw::<u32>(),
                height: drawn.draw::<u32>(),
                refresh_rate: directx_graphics_infrastructure::structures::Rational {
                    numerator: drawn.draw::<u32>(),
                    denominator: drawn.draw::<u32>(),
                },
                format: directx_graphics_infrastructure::enumerations::Format(drawn.draw()),
                scanline_ordering: directx_graphics_infrastructure::enumerations::ModeScanlineOrder(
                    drawn.draw(),
                ),
                scaling: directx_graphics_infrastructure::enumerations::ModeScaling(drawn.draw()),
            },
            sample_desc: directx_graphics_infrastructure::structures::SampleDesc {
                count: drawn.draw::<u32>(),
                quality: drawn.draw::<u32>(),
            },
            buffer_usage: directx_graphics_infrastructure::enumerations::Usage(drawn.draw()),
            buffer_count: drawn.draw::<u32>(),
            output_window: component_object_model::structures::Hwnd(drawn.draw()),
            windowed: drawn.truth(),
            swap_effect: directx_graphics_infrastructure::enumerations::SwapEffect(drawn.draw()),
            flags: drawn.draw::<u32>(),
        })
    }
    fn resize_buffers(
        &self,
        buffer_count: u32,
        width: u32,
        height: u32,
        new_format: directx_graphics_infrastructure::enumerations::Format,
        swap_chain_flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &buffer_count;
        let _ = &width;
        let _ = &height;
        let _ = &new_format;
        let _ = &swap_chain_flags;
        <A as Recorded>::record(format!(
            "{}(buffer_count={:?}, width={:?}, height={:?}, new_format={:?}, swap_chain_flags={:?})",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_RESIZE_BUFFERS,
            buffer_count,
            width,
            height,
            new_format,
            swap_chain_flags
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(buffer_count={:?}, width={:?}, height={:?}, new_format={:?}, swap_chain_flags={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_RESIZE_BUFFERS,
                buffer_count,
                width,
                height,
                new_format,
                swap_chain_flags
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_RESIZE_BUFFERS,
            ));
        }
        Ok(())
    }
    fn resize_target(
        &self,
        new_target_parameters: &directx_graphics_infrastructure::structures::ModeDesc,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &new_target_parameters;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_RESIZE_TARGET,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(new_target_parameters={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_RESIZE_TARGET,
                new_target_parameters
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_RESIZE_TARGET,
            ));
        }
        Ok(())
    }
    fn get_containing_output(
        &self,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        component_object_model::structures::HResult,
    > {
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_CONTAINING_OUTPUT,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_CONTAINING_OUTPUT),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_CONTAINING_OUTPUT,
            ));
        }
        Ok(RecordedOutput::new())
    }
    fn get_frame_statistics(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::FrameStatistics,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_FRAME_STATISTICS,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_FRAME_STATISTICS),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_FRAME_STATISTICS,
            ));
        }
        Ok(
            directx_graphics_infrastructure::structures::FrameStatistics {
                present_count: drawn.draw::<u32>(),
                present_refresh_count: drawn.draw::<u32>(),
                sync_refresh_count: drawn.draw::<u32>(),
                sync_qpc_time: drawn.draw::<i64>(),
                sync_gpu_time: drawn.draw::<i64>(),
            },
        )
    }
    fn get_last_present_count(&self) -> Result<u32, component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_LAST_PRESENT_COUNT,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_LAST_PRESENT_COUNT),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_LAST_PRESENT_COUNT,
            ));
        }
        Ok(drawn.draw::<u32>())
    }
}

impl<A: Recorded> directx_graphics_infrastructure::DeviceSubObject for RecordedSwapChain<A> {
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::Object for RecordedSwapChain<A> {
    type Api = A;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                name,
                data
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            ));
        }
        Ok(())
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &unknown;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, unknown={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                name,
                unknown.as_ref().map_or_else(
                    || "none".to_string(),
                    |object| match &object {
                        directx_graphics_infrastructure::UnknownRef::Adapter(x) => named(
                            directx_graphics_infrastructure::names::ADAPTER_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Debug(x) => named(
                            directx_graphics_infrastructure::names::DEBUG_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x) => named(
                            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Device(x) => named(
                            directx_graphics_infrastructure::names::DEVICE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::DisplayControl(x) => named(
                            directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Factory(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::FactoryMedia(x) => named(
                            directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::InfoQueue(x) => named(
                            directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::KeyedMutex(x) => named(
                            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Output(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::OutputDuplication(x) => named(
                            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Resource(x) => named(
                            directx_graphics_infrastructure::names::RESOURCE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Surface(x) => named(
                            directx_graphics_infrastructure::names::SURFACE_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChain(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x) => named(
                            directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x) => named(
                            directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                            x.identity()
                        ),
                        directx_graphics_infrastructure::UnknownRef::Unknown(_) =>
                            "foreign".to_string(),
                    }
                )
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            ));
        }
        Ok(())
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let _ = &name;
        let _ = &data;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(name={:?}, data={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
                name,
                data.as_ref().map(|held| byte_count(held))
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                riid
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
}

impl<A: Recorded> directx_graphics_infrastructure::SwapChainMedia for RecordedSwapChainMedia<A> {
    fn get_frame_statistics_media(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::FrameStatisticsMedia,
        component_object_model::structures::HResult,
    > {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_MEDIA_GET_FRAME_STATISTICS_MEDIA));
        <A as Recorded>::record_arguments(called(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_MEDIA_GET_FRAME_STATISTICS_MEDIA), &format!(" on {}", named(directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_MEDIA_GET_FRAME_STATISTICS_MEDIA));
        }
        Ok(
            directx_graphics_infrastructure::structures::FrameStatisticsMedia {
                present_count: drawn.draw::<u32>(),
                present_refresh_count: drawn.draw::<u32>(),
                sync_refresh_count: drawn.draw::<u32>(),
                sync_qpc_time: drawn.draw::<i64>(),
                sync_gpu_time: drawn.draw::<i64>(),
                composition_mode:
                    directx_graphics_infrastructure::enumerations::FramePresentationMode(
                        drawn.draw(),
                    ),
                approved_present_duration: drawn.draw::<u32>(),
            },
        )
    }
    fn set_present_duration(
        &self,
        duration: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &duration;
        <A as Recorded>::record(format!(
            "{}(duration={:?})",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_MEDIA_SET_PRESENT_DURATION,
            duration
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(duration={:?})",
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_MEDIA_SET_PRESENT_DURATION,
                duration
            ),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_MEDIA_SET_PRESENT_DURATION,
            ));
        }
        Ok(())
    }
    fn check_present_duration_support(
        &self,
        desired_present_duration: u32,
    ) -> Result<(u32, u32), component_object_model::structures::HResult> {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        let _ = &desired_present_duration;
        <A as Recorded>::record(format!("{}(desired_present_duration={:?})", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_MEDIA_CHECK_PRESENT_DURATION_SUPPORT, desired_present_duration));
        <A as Recorded>::record_arguments(format!("{}(desired_present_duration={:?})", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_MEDIA_CHECK_PRESENT_DURATION_SUPPORT, desired_present_duration), &format!(" on {}", named(directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND, self.identity())));
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_MEDIA_CHECK_PRESENT_DURATION_SUPPORT));
        }
        Ok((drawn.draw::<u32>(), drawn.draw::<u32>()))
    }
}

impl<A: Recorded> directx_graphics_infrastructure::GraphicsAnalysis
    for RecordedGraphicsAnalysis<A>
{
    fn begin_capture(&self) {
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDX_GRAPHICS_ANALYSIS_BEGIN_CAPTURE,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDX_GRAPHICS_ANALYSIS_BEGIN_CAPTURE),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                    self.identity()
                )
            ),
        );
    }
    fn end_capture(&self) {
        <A as Recorded>::record(called(
            directx_graphics_infrastructure::names::IDX_GRAPHICS_ANALYSIS_END_CAPTURE,
        ));
        <A as Recorded>::record_arguments(
            called(directx_graphics_infrastructure::names::IDX_GRAPHICS_ANALYSIS_END_CAPTURE),
            &format!(
                " on {}",
                named(
                    directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                    self.identity()
                )
            ),
        );
    }
}

/// The recorder's library: `DirectXGraphicsInfrastructure` and every API it extends.
#[derive(Clone, Copy, Debug, Default)]
pub struct Recorder;

impl directx_graphics_infrastructure::DirectXGraphicsInfrastructure for Recorder {
    type Adapter = RecordedAdapter<Self>;
    type Debug = RecordedDebug<Self>;
    type DecodeSwapChain = RecordedDecodeSwapChain<Self>;
    type Device = RecordedDevice<Self>;
    type DisplayControl = RecordedDisplayControl<Self>;
    type Factory = RecordedFactory<Self>;
    type FactoryMedia = RecordedFactoryMedia<Self>;
    type InfoQueue = RecordedInfoQueue<Self>;
    type KeyedMutex = RecordedKeyedMutex<Self>;
    type Output = RecordedOutput<Self>;
    type OutputDuplication = RecordedOutputDuplication<Self>;
    type Resource = RecordedResource<Self>;
    type Surface = RecordedSurface<Self>;
    type SwapChain = RecordedSwapChain<Self>;
    type SwapChainMedia = RecordedSwapChainMedia<Self>;
    type GraphicsAnalysis = RecordedGraphicsAnalysis<Self>;
    type Buffer = RecordedSurface<Self>;

    fn create_dxgi_factory(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        record(called(
            directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY,
        ));
        record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY,
                riid
            ),
            "",
        );
        if answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
    fn create_dxgi_factory1(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self>,
        component_object_model::structures::HResult,
    > {
        let _ = &riid;
        record(called(
            directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY1,
        ));
        record_arguments(
            format!(
                "{}(riid={:?})",
                directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY1,
                riid
            ),
            "",
        );
        if answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY1,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
    fn create_dxgi_factory2(
        &self,
        flags: directx_graphics_infrastructure::enumerations::CreateFactoryFlags,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self>,
        component_object_model::structures::HResult,
    > {
        let _ = &flags;
        let _ = &riid;
        record(format!(
            "{}(flags={:?})",
            directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY2,
            flags
        ));
        record_arguments(
            format!(
                "{}(flags={:?}, riid={:?})",
                directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY2,
                flags,
                riid
            ),
            "",
        );
        if answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY2,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
            } else {
                return Err(E_NOINTERFACE);
            },
        )
    }
    fn dxgi_declare_adapter_removal_support(
        &self,
    ) -> Result<(), component_object_model::structures::HResult> {
        record(called(
            directx_graphics_infrastructure::names::DXGI_DECLARE_ADAPTER_REMOVAL_SUPPORT,
        ));
        record_arguments(
            called(directx_graphics_infrastructure::names::DXGI_DECLARE_ADAPTER_REMOVAL_SUPPORT),
            "",
        );
        if answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::DXGI_DECLARE_ADAPTER_REMOVAL_SUPPORT,
            ));
        }
        Ok(())
    }
    fn dxgi_disable_v_blank_virtualization(
        &self,
    ) -> Result<(), component_object_model::structures::HResult> {
        record(called(
            directx_graphics_infrastructure::names::DXGI_DISABLE_V_BLANK_VIRTUALIZATION,
        ));
        record_arguments(
            called(directx_graphics_infrastructure::names::DXGI_DISABLE_V_BLANK_VIRTUALIZATION),
            "",
        );
        if answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::DXGI_DISABLE_V_BLANK_VIRTUALIZATION,
            ));
        }
        Ok(())
    }
    fn dxgi_get_debug_interface1(
        &self,
        flags: u32,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self>,
        component_object_model::structures::HResult,
    > {
        let _ = &flags;
        let _ = &riid;
        record(format!(
            "{}(flags={:?})",
            directx_graphics_infrastructure::names::DXGI_GET_DEBUG_INTERFACE1,
            flags
        ));
        record_arguments(
            format!(
                "{}(flags={:?}, riid={:?})",
                directx_graphics_infrastructure::names::DXGI_GET_DEBUG_INTERFACE1,
                flags,
                riid
            ),
            "",
        );
        if answering_failures() {
            return Err(failure_of(
                directx_graphics_infrastructure::names::DXGI_GET_DEBUG_INTERFACE1,
            ));
        }
        Ok(
            if [
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
                directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Adapter(RecordedAdapter::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Debug(RecordedDebug::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(
                    RecordedDecodeSwapChain::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Device(RecordedDevice::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::DisplayControl(
                    RecordedDisplayControl::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
                directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Factory(RecordedFactory::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::FactoryMedia(
                    RecordedFactoryMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::InfoQueue(RecordedInfoQueue::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::KeyedMutex(RecordedKeyedMutex::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Output(RecordedOutput::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::OutputDuplication(
                    RecordedOutputDuplication::new(),
                )
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
                directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Resource(RecordedResource::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::Surface(RecordedSurface::new())
            } else if [
                directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
                directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
            ]
            .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChain(RecordedSwapChain::new())
            } else if [directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::SwapChainMedia(
                    RecordedSwapChainMedia::new(),
                )
            } else if [directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]
                .contains(riid)
            {
                directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(
                    RecordedGraphicsAnalysis::new(),
                )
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
    fn made_buffer() -> Option<RecordedSurface<Self>> {
        answering_bound().then(RecordedSurface::new)
    }
}

/// Whether a getter of a bound object answers one (`answer_bound`).
fn answering_bound() -> bool {
    ANSWER_BOUND.load(Ordering::SeqCst)
}

/// Returns the caller's bytes as the log of arguments shows them: how many there are.
fn byte_count(
    held: &wcontainers_component_object_model::structures::HeldBytesMut<
        '_,
        impl wcontainers_volatile_bytes::VolatileBytesMut,
    >,
) -> String {
    format!("{} bytes", held.bytes.len())
}

/// An object's kind and identity as the log of arguments shows them: `IDENTITY_MARK`, the kind, `@`, the identity.
fn named(kind: &str, identity: u64) -> String {
    let mut name = String::from(IDENTITY_MARK);
    name.push_str(kind);
    name.push('@');
    name.push_str(&identity.to_string());
    name
}
