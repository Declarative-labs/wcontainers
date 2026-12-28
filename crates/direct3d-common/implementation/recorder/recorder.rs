//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! A recording implementation of direct3d-common's traits, for tests only: every call is logged by its place, with the values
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
use wcontainers_direct3d_common as direct3d_common;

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

/// A recorded object of the kind `Blob`.
pub struct RecordedBlob<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedBlob<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedBlob<A> {
        RecordedBlob {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedBlob<A> {
    fn clone(&self) -> RecordedBlob<A> {
        RecordedBlob {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedBlob<A> {
    fn eq(&self, other: &RecordedBlob<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedBlob<A> {}

impl<A> Hash for RecordedBlob<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedBlob<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedBlob")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `DestructionNotifier`.
pub struct RecordedDestructionNotifier<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedDestructionNotifier<A> {
    /// A new object, of an identity of its own.
    pub fn new() -> RecordedDestructionNotifier<A> {
        RecordedDestructionNotifier {
            live: Live::new(),
            api: PhantomData,
        }
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedDestructionNotifier<A> {
    fn clone(&self) -> RecordedDestructionNotifier<A> {
        RecordedDestructionNotifier {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedDestructionNotifier<A> {
    fn eq(&self, other: &RecordedDestructionNotifier<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedDestructionNotifier<A> {}

impl<A> Hash for RecordedDestructionNotifier<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedDestructionNotifier<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedDestructionNotifier")
            .field(&self.live.0)
            .finish()
    }
}

/// An API value whose objects are this recorder's.
pub trait Recorded:
    direct3d_common::Direct3DCommon<
        Blob = RecordedBlob<Self>,
        DestructionNotifier = RecordedDestructionNotifier<Self>,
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
}

impl<A: Recorded> direct3d_common::Blob for RecordedBlob<A> {
    fn get_buffer_pointer(&self) -> u8 {
        <A as Recorded>::record(called(direct3d_common::names::ID3D_BLOB_GET_BUFFER_POINTER));
        <A as Recorded>::record_arguments(
            called(direct3d_common::names::ID3D_BLOB_GET_BUFFER_POINTER),
            &format!(
                " on {}",
                named(direct3d_common::names::BLOB_KIND, self.identity())
            ),
        );
        Default::default()
    }
    fn get_buffer_size(&self) -> usize {
        let mut drawn = KnownValues::answering(<A as Recorded>::answering_none());
        <A as Recorded>::record(called(direct3d_common::names::ID3D_BLOB_GET_BUFFER_SIZE));
        <A as Recorded>::record_arguments(
            called(direct3d_common::names::ID3D_BLOB_GET_BUFFER_SIZE),
            &format!(
                " on {}",
                named(direct3d_common::names::BLOB_KIND, self.identity())
            ),
        );
        drawn.draw::<usize>()
    }
}

impl<A: Recorded> direct3d_common::DestructionNotifier for RecordedDestructionNotifier<A> {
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
        <A as Recorded>::record(called(
            direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_REGISTER_DESTRUCTION_CALLBACK,
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(callback_fn={:?}, data={:?})",
                direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_REGISTER_DESTRUCTION_CALLBACK,
                callback_fn,
                byte_count(&data)
            ),
            &format!(
                " on {}",
                named(
                    direct3d_common::names::DESTRUCTION_NOTIFIER_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_REGISTER_DESTRUCTION_CALLBACK,
            ));
        }
        Err(E_NOTIMPL)
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &callback_id;
        <A as Recorded>::record(format!(
            "{}(callback_id={:?})",
            direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_UNREGISTER_DESTRUCTION_CALLBACK,
            callback_id
        ));
        <A as Recorded>::record_arguments(
            format!(
                "{}(callback_id={:?})",
                direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_UNREGISTER_DESTRUCTION_CALLBACK,
                callback_id
            ),
            &format!(
                " on {}",
                named(
                    direct3d_common::names::DESTRUCTION_NOTIFIER_KIND,
                    self.identity()
                )
            ),
        );
        if <A as Recorded>::answering_failures() {
            return Err(failure_of(
                direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_UNREGISTER_DESTRUCTION_CALLBACK,
            ));
        }
        Ok(())
    }
}

/// The recorder's library: `Direct3DCommon` and every API it extends.
#[derive(Clone, Copy, Debug, Default)]
pub struct Recorder;

impl direct3d_common::Direct3DCommon for Recorder {
    type Blob = RecordedBlob<Self>;
    type DestructionNotifier = RecordedDestructionNotifier<Self>;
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
