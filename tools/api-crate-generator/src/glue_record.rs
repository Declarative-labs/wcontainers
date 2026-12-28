//! A recording implementation of every trait of one API, for tests only: `implementation/recorder`.
//!
//! Every call is logged by its place (with the values passed by value); an object asked for is made, one of each kind's
//! type; a structure, a bound object or a list asked for is not (E_NOTIMPL). Served by the serving glue and called
//! through the calling glue, it stands for the system on any machine, so that a hostile test can see what reached the
//! system.

use std::fmt::Write as _;
use std::path::Path;

use super::write::Head;
use super::{ATOMIC_INVARIANT_DEPENDENCY, Glued, MEMORY_WRITE_LOGS_DEPENDENCY, Part, Writer};
use crate::api::Exception;
use crate::emit::{HEADER, Key, alias, package};
use crate::metadata::Method;
use crate::names::{self, LINE_BREAK, LINE_END, NAME_LIST_SEPARATOR, PATH_SEPARATOR, REFERENCE_OF_EVERY_KIND, REFERENCE_SUFFIX};
use crate::rust_types::{self, API_ITSELF, API_OF_AN_OBJECT, DEFAULT_VALUE, GENERIC_CLOSE, GENERIC_OPEN, LIST_CLOSE, LIST_START, NONE_TEXT, OPTION_START, REFERENCE, RESULT_START, SLICE_START, STRUCTURES_MODULE, UNIT, VOLATILE_BYTES};
use crate::tree::{IMPLEMENTATIONS_FOLDER, MANIFEST_FILE, RECORDER_FOLDER};

/// A method's answer as the recorder's body answers it (recorder.rs).
///
/// A recorder test holds the answers of the methods no comparison sees to it (src/glue_hostile.rs
/// `RECORDER_HELD_ANSWERS`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Answer {
    /// No result: what follows from a call is the recorder's log of it.
    Logged,
    /// The text an answer's line shows of the answer (`answer_summary`'s form), the same at every call.
    Shown(String),
    /// No one text.
    ///
    /// An answer a test sets (`answer_none`, `answer_bound`, `answer_lists_of`, `answer_one_of`, `answer_one_short`), one
    /// the caller's arguments shape, or one of a value not known here.
    Unknown,
}

impl Answer {
    /// Returns the answer of a method whose result is `result` and whose answer shows as `shown`.
    pub(super) fn of(result: &str, shown: Option<String>) -> Answer {
        if result == UNIT {
            Answer::Logged
        } else {
            shown.map_or(Answer::Unknown, Answer::Shown)
        }
    }
}

/// The recorder's failure where it makes no value of a method's result.
///
/// E_NOTIMPL, 0x80004001 ([Microsoft's COM error codes](https://learn.microsoft.com/windows/win32/com/com-error-codes-1)).
const NOT_IMPLEMENTED_CODE: u32 = 0x8000_4001;

/// Returns the text an answer's line shows of the recorder's `fallback` answer of a method whose result is `result`.
///
/// E_NOTIMPL (`not_implemented_text`), or the type's made value (none, of an optional result).
fn fallback_text(writer: &Writer<'_, '_>, result: &str, fallback: &str) -> Option<String> {
    if fallback == "Err(E_NOTIMPL)" { Some(not_implemented_text(result)) } else { writer.made_text(result) }
}

/// Returns the text an answer's line shows of a body's answer `value` (its expression) whose parts show as `texts`.
///
/// A part's own text, or a tuple of several; the value itself where it has no part (`()`).
fn shown_answer(mut texts: Vec<Option<String>>, value: &str) -> Option<String> {
    match texts.len() {
        0 => Some(value.to_string()),
        1 => texts.remove(0),
        _ => texts.into_iter().collect::<Option<Vec<String>>>().map(|parts| format!("({})", parts.join(NAME_LIST_SEPARATOR))),
    }
}

/// Returns the text an answer's line shows of E_NOTIMPL answered by a method whose result is `result`.
fn not_implemented_text(result: &str) -> String {
    if result.contains(API_ITSELF) {
        format!("Err({NOT_IMPLEMENTED_CODE:#x})")
    } else {
        format!("Err(HResult({}))", i32::from_ne_bytes(NOT_IMPLEMENTED_CODE.to_ne_bytes()))
    }
}

/// Returns the text an answer's line shows of a list of `length` elements, each element's text drawn by `each`.
///
/// None where an element has no one text.
fn list_text(length: usize, mut each: impl FnMut() -> Option<String>) -> Option<String> {
    let items: Option<Vec<String>> = (0..length).map(|_| each()).collect();
    items.map(|items| format!("[{}]", items.join(NAME_LIST_SEPARATOR)))
}

/// The source a recorder's method draws from for the caller's bytes it fills (recorder.rs `known_fill`).
///
/// It is apart from the source of the method's answer (src/glue_hostile.rs `KNOWN_SOURCE`).
const FILL_SOURCE: &str = "filled";

/// Returns a recorder's answer to a getter of a bound object.
///
/// `result` is the getter's result, `made` the call making the object (src/api.rs `Exception::BoundObject`): the object
/// when a test asked for one (`answer_bound`), else none. None of its answers is noted, so a held place fails generation.
fn bound_object_answer(result: &str, made: String) -> String {
    if result.starts_with(RESULT_START) { format!("{made}.ok_or(E_NOTIMPL)") } else { made }
}

/// Returns the crate alias of an API's recorder.
pub(super) fn recorder_alias(folder: &str) -> String {
    format!("{}_recorder", names::crate_name(folder))
}

/// The length of the bytes the recorder lends for each Map, and the pitches it answers: one 64 KiB page, rows of 4 KiB.
pub(super) const MAPPED: (u32, u32, u32) = (1 << 16, 1 << 12, 1 << 16);

/// The value the hostile implementation answers where the answer must be one of a list of two or more.
///
/// An exception line says so (src/api.rs `Exception::OneOf`), and no D3D_FEATURE_LEVEL is 1.
const NOT_ASKED: i32 = 1;
/// How far past the defaults' largest value the hostile implementation's answer to an empty list is.
///
/// One minor feature level (11_0 0xb000 to 11_1 0xb100), so that it names a value the defaults leave out.
const PAST_DEFAULTS: i32 = 0x100;
/// Stands in the recorder's answer list for a known value of the answer's type, until the types are split.
const KNOWN_MARK: &str = "@KNOWN@";
/// Stands in the recorder's answer list for a known list of `LIST_LENGTH` elements, until the types are split.
const KNOWN_LIST_MARK: &str = "@KNOWN LIST@";
/// How many elements a list answers whose length neither the caller nor a test sets.
///
/// The room C gave, or the count the trait drops as an array in's length, is the glue's to respect, not the recorder's.
const LIST_LENGTH: usize = 2;

/// Returns the expression the log shows of the caller's bytes, the argument `name` of type `ty`; none for any other type.
fn lent_shown(name: &str, ty: &str) -> Option<String> {
    let optional = ty.trim_start().starts_with(OPTION_START);
    ty.contains(VOLATILE_BYTES).then(|| if optional { format!("{name}.as_ref().map(|held| byte_count(held))") } else { format!("byte_count(&{name})") })
}

/// The recorder's log, objects, bytes and helpers, the same in every recorder crate.
pub(super) const RECORDER_BASE: &str = r#"use core::hash::{Hash, Hasher};
use core::marker::PhantomData;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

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
    DURING.lock().unwrap_or_else(PoisonError::into_inner).push((place, Box::new(run)));
}

/// Logs one call, after running what `during_next` named for its place.
fn record(call: String) {
    let due = {
        let mut during = DURING.lock().unwrap_or_else(PoisonError::into_inner);
        let at = during.iter().position(|(place, _)| call.starts_with(place) && call[place.len()..].starts_with('('));
        at.map(|at| during.remove(at).1)
    };
    if let Some(run) = due {
        run();
    }
    let place = call.split('(').next().unwrap_or_default().to_string();
    LOG.lock().unwrap_or_else(PoisonError::into_inner).entry(place).or_default().push(call);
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
    wcontainers_component_object_model::structures::HResult(i32::MIN | i32::try_from(digest(place) & FAILURE_BITS).unwrap_or_default())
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
        let (list, end) = list.strip_suffix(']').map_or((list, ""), |list| (list, "]"));
        out.extend(list.chars().take(LOGGED_OF_LONGER));
        out.push_str(&format!(", {} bytes of digest {:016x}{end}", list.len(), digest(list)));
    }
    out
}

/// What the 64-bit FNV-1a digest starts from, and what it is multiplied by after each byte.
/// (https://www.rfc-editor.org/rfc/rfc9923.html)
const DIGEST_START: u64 = 0xcbf2_9ce4_8422_2325;
const DIGEST_FACTOR: u64 = 0x100_0000_01b3;

/// Returns the 64-bit FNV-1a digest of `text`.
fn digest(text: &str) -> u64 {
    text.bytes().fold(DIGEST_START, |digest, byte| (digest ^ u64::from(byte)).wrapping_mul(DIGEST_FACTOR))
}

/// Logs one call's arguments (`shortened`), with the object it was called on as `receiver` shows it (empty for an export).
fn record_arguments(call: String, receiver: &str) {
    ARGUMENTS.lock().unwrap_or_else(PoisonError::into_inner).push((shortened(call), receiver.to_string()));
}

/// The log line of a call passing no value by value: its place, then an empty list.
fn called(place: &str) -> String {
    format!("{place}()")
}

/// The mark an object's kind starts with in the log of arguments.
const IDENTITY_MARK: char = '#';

/// Returns how many calls' arguments were logged so far.
pub fn arguments_logged() -> usize {
    ARGUMENTS.lock().unwrap_or_else(PoisonError::into_inner).len()
}

/// Returns the arguments of every call logged after the first `from`, oldest first.
pub fn arguments_since(from: usize) -> Vec<String> {
    ARGUMENTS.lock().unwrap_or_else(PoisonError::into_inner).iter().skip(from).map(|(call, _)| call.clone()).collect()
}

/// Returns what `arguments_since` does, each call with the object it was called on after its arguments.
pub fn received_since(from: usize) -> Vec<String> {
    ARGUMENTS.lock().unwrap_or_else(PoisonError::into_inner).iter().skip(from).map(|(call, receiver)| [call.as_str(), receiver].concat()).collect()
}

/// Returns every call of `place` (a method's `Interface::Method`, or an export) logged so far.
pub fn calls(place: &str) -> Vec<String> {
    LOG.lock().unwrap_or_else(PoisonError::into_inner).get(place).cloned().unwrap_or_default()
}

/// Returns how many calls were logged so far.
pub fn logged() -> usize {
    LOG.lock().unwrap_or_else(PoisonError::into_inner).values().map(Vec::len).sum()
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
    pub(super) fn known_fill(held: wcontainers_component_object_model::structures::HeldBytesMut<'_, impl wcontainers_volatile_bytes::VolatileBytesMut>, salt: usize) {
        let wcontainers_component_object_model::structures::HeldBytesMut { bytes, memory_writer } = held;
        let length = usize::try_from(bytes.len()).unwrap_or(KNOWN_MOST).min(KNOWN_MOST);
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
    use super::{IDENTITY_MARK, LONGEST_LOGGED, arguments_logged, arguments_since, digest, received_since, record_arguments};

    /// Returns what the log holds of the call `call`, whose text starts with two `a`s as no other test's does.
    fn logged(call: String) -> Vec<String> {
        let from = arguments_logged();
        record_arguments(call, "");
        arguments_since(from).into_iter().filter(|logged| logged.starts_with("aa")).collect()
    }

    /// The digest is the one its authors publish for these texts.
    #[test]
    fn the_digest_is_the_published_one() {
        assert_eq!(["", "a", "foobar"].map(digest), [0xcbf2_9ce4_8422_2325, 0xaf63_dc4c_8601_ec8c, 0x8594_4171_f739_67e8]);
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
        let [of_b, of_c] = ["1048577 bytes of digest 68d9aa470ef1f1a5", "1048577 bytes of digest 68d9a9470ef1eff2"];
        assert_eq!(logged(format!("{whole}b")), [format!("{start}, {of_b}")]);
        assert_eq!(logged(format!("{whole}c")), [format!("{start}, {of_c}")]);
        assert_eq!(logged(format!("aa(b=[1, 2], c=[{whole}b], d=[{whole}c], e=[3])")), [format!("aa(b=[1, 2], c=[{start}, {of_b}], d=[{start}, {of_c}], e=[3])")]);
        let named = format!("aa(b=[{whole}{IDENTITY_MARK}Kind@7], c=[1])");
        assert_eq!(logged(named.clone()), [named]);
    }
}
"#;

/// The bytes the Direct3D 11 recorder lends for a Map.
pub(super) const RECORDED_BYTES: &str = r#"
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
        LAST_LENT.with(|last| last.borrow().as_ref().map(|bytes| bytes.0.lock().unwrap_or_else(PoisonError::into_inner).clone()))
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
        NEXT_PITCHES.with(|next| next.take()).unwrap_or((MAPPED_ROW_PITCH, MAPPED_DEPTH_PITCH))
    }

    /// Writes at `offset` the start of `bytes` that lands inside.
    fn put(&self, offset: u64, bytes: &[u8]) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let to = usize::try_from(offset).ok().and_then(|offset| held.get_mut(offset..)).unwrap_or_default();
        let count = bytes.len().min(to.len());
        to[..count].copy_from_slice(&bytes[..count]);
    }

    /// The bytes a Map lends: the ones a test chose for it, else new zero bytes; kept as the last lent.
    fn lent() -> RecordedBytes {
        let chosen = NEXT_LENT.with(|next| next.borrow_mut().take());
        let bytes = chosen.map_or_else(RecordedBytes::new, |chosen| RecordedBytes(Arc::new(Mutex::new(chosen))));
        LAST_LENT.with(|last| *last.borrow_mut() = Some(bytes.clone()));
        bytes
    }
}

impl Default for RecordedBytes {
    fn default() -> RecordedBytes {
        RecordedBytes::new()
    }
}

@COUNTER@/// A read past the end, which the owner's requirement rules out,@COUNTED@ takes only the bytes inside: a buffer read
/// leaves the rest of the buffer, an array read gives zero for each byte outside.
impl wcontainers_volatile_bytes::VolatileBytes for RecordedBytes {
    type MemoryWriter = MemoryWriter;

    fn len(&self) -> u64 {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).len() as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, memory_writer: &mut MemoryWriter, offset: u64) -> [u8; LENGTH] {
        let mut bytes = [u8::MIN; LENGTH];
        wcontainers_volatile_bytes::VolatileBytes::read_at(self, memory_writer, offset, &mut bytes);
        bytes
    }

    fn read_at(&self, _memory_writer: &mut MemoryWriter, offset: u64, into: &mut [u8]) {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
@COUNT_READ@        let from = usize::try_from(offset).ok().and_then(|offset| held.get(offset..)).unwrap_or_default();
        let count = into.len().min(from.len());
        into[..count].copy_from_slice(&from[..count]);
    }
}

/// A write or a copy past the end keeps only the bytes that land inside@COUNTED_WRITE@.
impl wcontainers_volatile_bytes::VolatileBytesMut for RecordedBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, memory_writer: &mut MemoryWriter, offset: u64, bytes: [u8; LENGTH]) {
        wcontainers_volatile_bytes::VolatileBytesMut::write_at(self, memory_writer, offset, &bytes);
    }

    fn write_at(&mut self, _memory_writer: &mut MemoryWriter, offset: u64, bytes: &[u8]) {
@COUNT_WRITE@        self.put(offset, bytes);
    }

    fn copy_from(&mut self, _memory_writer: &mut MemoryWriter, offset: u64, source: &Self, source_offset: u64, length: usize) {
        let moved: Vec<u8> = source.0.lock().unwrap_or_else(PoisonError::into_inner).iter().skip(usize::try_from(source_offset).unwrap_or(usize::MAX)).take(length).copied().collect();
        self.put(offset, &moved);
    }
}
"#;

/// Returns the recorder's bytes (`RECORDED_BYTES`).
///
/// `counted` (an API whose serving glue shadows an implementation's bytes, a Lent line, which its lending tests read)
/// has them count every read and write that reaches past their end.
fn recorded_bytes(counted: bool) -> String {
    let counter = "/// Reads and writes that reached past the end of the bytes they asked, in this program (`requests_past_the_end`).\nstatic PAST_THE_END: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);\n\nimpl RecordedBytes {\n    /// Returns how many reads and writes of this program reached past the end of the bytes they asked, which the owner's\n    /// requirement rules out (the glue reads and writes an implementation's bytes, and copies none of them).\n    pub fn requests_past_the_end() -> usize {\n        PAST_THE_END.load(std::sync::atomic::Ordering::Relaxed)\n    }\n\n    /// Counts a request of `length` bytes from `offset` of bytes `held` long when any of them lies past the end.\n    fn asked(held: usize, offset: u64, length: usize) {\n        let inside = usize::try_from(offset).ok().and_then(|offset| offset.checked_add(length)).is_some_and(|end| end <= held);\n        if !inside {\n            PAST_THE_END.fetch_add(1, std::sync::atomic::Ordering::Relaxed);\n        }\n    }\n}\n\n";
    let (counter, counted_words, counted_write, read, write) = if counted {
        (counter, " is counted and", "; a write is counted", "        RecordedBytes::asked(held.len(), offset, into.len());\n", "        RecordedBytes::asked(self.0.lock().unwrap_or_else(PoisonError::into_inner).len(), offset, bytes.len());\n")
    } else {
        ("", "", "", "", "")
    };
    RECORDED_BYTES.replace("@COUNTER@", counter).replace("@COUNTED@", counted_words).replace("@COUNTED_WRITE@", counted_write).replace("@COUNT_READ@", read).replace("@COUNT_WRITE@", write)
}

/// Returns whether the recorder of the API in `folder` names the objects it answers (`answer_next`).
///
/// The tests beside Direct3D 11's recorder (src/emit.rs RECORDER_TESTS) and Direct3D 12's descriptor test need it
/// (RECORDER_ANSWERS).
fn answers_named(folder: &str) -> bool {
    folder == crate::api::DIRECT3D_11.folder || folder == "direct3d-12"
}

/// The objects a test names for the recorder's next makings to answer, in the recorder `answers_named` names.
const RECORDER_ANSWERS: &str = r#"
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
"#;

/// The recorder's helpers only some recorders call, each with what a call of it starts with.
///
/// `write_recorder` writes a helper into a recorder that calls it, so that none holds one it does not use.
const RECORDER_HELPERS: [(&str, &str); 4] = [
    (
        "answered_one_of(",
        r"
/// The value set by `answer_one_of`, if any.
fn answered_one_of() -> Option<i32> {
    i32::try_from(ONE_OF.load(Ordering::SeqCst)).ok()
}
",
    ),
    (
        "answering_bound(",
        r"
/// Whether a getter of a bound object answers one (`answer_bound`).
fn answering_bound() -> bool {
    ANSWER_BOUND.load(Ordering::SeqCst)
}
",
    ),
    (
        "byte_count(",
        r#"
/// Returns the caller's bytes as the log of arguments shows them: how many there are.
fn byte_count(held: &wcontainers_component_object_model::structures::HeldBytesMut<'_, impl wcontainers_volatile_bytes::VolatileBytesMut>) -> String {
    format!("{} bytes", held.bytes.len())
}
"#,
    ),
    (
        "named(",
        r"
/// An object's kind and identity as the log of arguments shows them: `IDENTITY_MARK`, the kind, `@`, the identity.
fn named(kind: &str, identity: u64) -> String {
    let mut name = String::from(IDENTITY_MARK);
    name.push_str(kind);
    name.push('@');
    name.push_str(&identity.to_string());
    name
}
",
    ),
];

/// The logs and the list length of an API value of the recorder's, as its trait `Recorded` declares them and `Recorder` writes them.
///
/// The objects of the APIs one extends are types of those APIs' own recorder crates, each with a log of its own.
const LOGS_DECLARED: &str = "    /// Logs a call one of this API value's objects received (`calls`).\n    fn record(call: String);\n    /// Logs the arguments of one (`arguments_since`).\n    fn record_arguments(call: String, receiver: &str);\n    /// How many elements a list one is asked how many of first holds now (`answer_lists_of`).\n    fn answered_list_length() -> u32;\n    /// Whether each method that may fail fails now (`answer_failures`).\n    fn answering_failures() -> bool;\n    /// Whether each method answers nothing now (`answer_none`).\n    fn answering_none() -> bool;\n    /// Whether each list of objects ends in none now (`answer_last_none`).\n    fn answering_last_none() -> bool;\n    /// How many objects fewer than asked each list of them holds now (`answer_one_short`).\n    fn answered_short_by() -> u32;\n";
const LOGS_WRITTEN: &str = "    fn record(call: String) {\n        record(call);\n    }\n    fn record_arguments(call: String, receiver: &str) {\n        record_arguments(call, receiver);\n    }\n    fn answered_list_length() -> u32 {\n        answered_list_length()\n    }\n    fn answering_failures() -> bool {\n        answering_failures()\n    }\n    fn answering_none() -> bool {\n        answering_none()\n    }\n    fn answering_last_none() -> bool {\n        answering_last_none()\n    }\n    fn answered_short_by() -> u32 {\n        answered_short_by()\n    }\n";

/// How this glue implements a trait.
const HEAD: Head = Head { implemented: "impl<A: Recorded>", generic: "A", api: "A" };

impl Writer<'_, '_> {
    /// Returns a value of type `ty` the recorder can answer with: empty, none, false, zero bytes decoded or a default.
    ///
    /// None for an object or a structure it cannot make.
    pub(super) fn made_value(&self, ty: &str) -> Option<String> {
        rust_types::holding_nothing(ty, &|ty| {
            if let Some(value) = self.struct_values.borrow().get(ty) {
                return Some(value.clone());
            }
            if ty.contains(STRUCTURES_MODULE) || ty.contains(" as ") || ty.starts_with(GENERIC_OPEN) {
                return None;
            }
            Some(rust_types::DEFAULT_VALUE.to_string())
        })
    }

    /// Returns the recorder's known list of `number` elements of type `element`, each drawn anew; none where the element has no known value.
    fn known_list(&self, element: &str, number: &str) -> Option<String> {
        self.shapes.borrow().known_answer(element.trim(), &super::hostile::Lists::default()).map(|value| format!("(0..{number}).map(|_| {value}).collect()"))
    }

    /// Returns the text an answer's line shows (`answer_summary`'s form) of `made_value`'s value of type `ty`.
    ///
    /// None where it is not known here (a C union).
    pub(super) fn made_text(&self, ty: &str) -> Option<String> {
        let ty = ty.trim();
        if ty.starts_with(LIST_START) {
            return Some("[]".to_string());
        }
        if ty.starts_with(OPTION_START) {
            return Some(rust_types::NONE_TEXT.to_string());
        }
        if let Some(parts) = rust_types::tuple_parts(ty) {
            let parts: Option<Vec<String>> = parts.iter().map(|part| self.made_text(part)).collect();
            return parts.map(|parts| format!("({})", parts.join(NAME_LIST_SEPARATOR)));
        }
        // A structure the recorder makes, of `Default` or decoded from zero bytes, shows each field's zero (`zero_text`):
        // zero bytes are each field's zero, whatever the field.
        let shapes = self.shapes.borrow();
        if let Some((element, length)) = shapes.array_of(ty) {
            let items: Option<Vec<String>> = (0..length).map(|_| self.made_text(element)).collect();
            return items.map(|items| format!("[{}]", items.join(NAME_LIST_SEPARATOR)));
        }
        // (A type `made_value` makes none of is never answered: its body is the generator's failure.)
        shapes.zero_text(ty)
    }

    /// Returns a value of an array's element the recorder answers with: zero bytes decoded, or zero.
    fn element_value(&self, element: &Part) -> String {
        match element {
            Part::StructIn { coded, .. } => self.made_value(&coded.path).unwrap_or_else(|| {
                self.failures.borrow_mut().push(format!("PANIC BODY recorder: no value of {}", coded.path));
                DEFAULT_VALUE.to_string()
            }),
            _ => DEFAULT_VALUE.to_string(),
        }
    }

    /// Returns an expression naming, by their identities, the objects an argument `name` of type `ty` holds.
    ///
    /// An object is `#n`, one left out `none`, one of another implementation `foreign`. The argument is one object, an
    /// optional one, a reference of several kinds, or a list of optional objects; none for any other form.
    pub(super) fn identity_of(&self, name: &str, ty: &str) -> Option<String> {
        let ty = ty.trim();
        if let Some(addressed) = self.address_identity(name, ty) {
            return Some(addressed);
        }
        if let Some(held) = self.held_identity(name, ty) {
            return Some(held);
        }
        if let Some(inner) = ty.strip_prefix(OPTION_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
            let one = self.identity_of("object", inner)?;
            if inner.trim().starts_with(SLICE_START) {
                return Some(format!("{name}.map(|object| {one})"));
            }
            return Some(format!("{name}.as_ref().map_or_else(|| \"none\".to_string(), |object| {one})"));
        }
        if let Some(element) = ty.strip_prefix(SLICE_START).and_then(|rest| rest.strip_suffix(LIST_CLOSE)) {
            let element = element.trim();
            // A list of descriptors: each by its heap's identity and its index.
            if let Some(one) = self.descriptor_identity("object", element) {
                return Some(format!("{name}.iter().map(|object| {one}).collect::<Vec<_>>()"));
            }
            // A list of structures holding objects: each as one passed by reference is shown.
            if let Some(one) = self.held_identity("object", &format!("&{element}")) {
                return Some(format!("{name}.iter().map(|object| {one}).collect::<Vec<_>>()"));
            }
            let inner = element.strip_prefix(OPTION_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE))?;
            let one = self.identity_of("object", inner)?;
            return Some(format!("{name}.iter().map(|item| item.as_ref().map_or_else(|| \"none\".to_string(), |object| {one})).collect::<Vec<_>>()"));
        }
        if let Some((top, kind)) = ty.strip_prefix("&<Self::Api as ").or_else(|| ty.strip_prefix("&<Self as ")).and_then(|rest| rest.split_once(">::")) {
            // The kind by its API's alias and name (two APIs may each have a kind of one name).
            let api = top.split(PATH_SEPARATOR).next().unwrap_or(top);
            return Some(format!("named({}, {name}.identity())", Self::kind_constant(api, kind)));
        }
        if let Some(one) = self.descriptor_identity(name, ty) {
            return Some(one);
        }
        // (Every reference enum of the traits is `<Name>Ref<'_, Self::Api>` or `<Name>Ref<'_, Self>`.)
        let (path, _) = ty.split_once(GENERIC_OPEN)?;
        if !path.ends_with(REFERENCE_SUFFIX) {
            return None;
        }
        let mut arms: Vec<String> = if path.ends_with(REFERENCE_OF_EVERY_KIND) {
            let prefix = path.trim_end_matches(REFERENCE_OF_EVERY_KIND);
            let api = self.g.apis.iter().position(|spec| alias(spec) == prefix)?;
            let mut arms: Vec<String> = self.g.kinds_of(api).map(|k| format!("{path}::{}(x) => named({}, x.identity())", self.g.kinds[k].name, Self::kind_constant(prefix, &self.g.kinds[k].name))).collect();
            arms.push(format!("{path}::Unknown(_) => \"foreign\".to_string()"));
            arms
        } else {
            self.g.kinds_deriving(&self.enum_interface(path)).iter().map(|&k| format!("{path}::{}(x) => named({}, x.identity())", self.g.kinds[k].name, self.g.kind_path(k))).collect()
        };
        if arms.is_empty() {
            return None;
        }
        arms.dedup();
        Some(format!("match &{name} {{ {} }}", arms.join(NAME_LIST_SEPARATOR)))
    }

    /// Returns an argument holding GPU addresses (the GPU address line's `GpuAddress<'_, ...>`), each named by its buffer's identity and its offset.
    ///
    /// One by value, a structure holding them (by its fields, each address so named), an optional one or a list of
    /// them; none for any other type.
    pub(super) fn address_identity(&self, name: &str, ty: &str) -> Option<String> {
        let api = self.g.address_api()?;
        let address = format!("{}::GpuAddress<", alias(self.g.apis[api]));
        let ty = ty.trim();
        if !ty.contains(&address) {
            return None;
        }
        let Some(crate::api::Exception::Addresses { resource, .. }) = self.g.addresses_line() else { return None };
        let kind = self.g.kind_named(resource)?;
        let one = |value: &str| format!("format!(\"{{}} at byte {{}}\", named({}, {value}.resource.identity()), {value}.offset)", self.g.kind_path(kind));
        if ty.starts_with(&address) {
            return Some(one(name));
        }
        let structure = |value: &str, path: &str| -> Option<String> {
            let coded = self.coded.borrow().values().flatten().find(|coded| !coded.addresses.is_empty() && coded.path.trim_end_matches("<u64>") == path)?.clone();
            let fields: Vec<String> = coded
                .fields
                .iter()
                .map(|field| match coded.addresses.iter().find(|(named, ..)| named == field) {
                    Some((_, _, Some(_), ..)) => format!("{field}: {value}.{field}.as_ref().map(|address| {})", one("address")),
                    Some(_) => format!("{field}: {}", one(&format!("{value}.{field}"))),
                    None => format!("{field}: {value}.{field}"),
                })
                .collect();
            Some(format!("format!(\"{{:?}}\", {path} {{ {} }})", fields.join(NAME_LIST_SEPARATOR)))
        };
        let path_of = |inner: &str| inner.trim().trim_start_matches(REFERENCE).split_once(GENERIC_OPEN).map(|(path, _)| path.to_string());
        if let Some(inner) = ty.strip_prefix(OPTION_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)) {
            return Some(format!("{name}.map(|value| {})", structure("value", &path_of(inner)?)?));
        }
        if let Some(element) = ty.strip_prefix(SLICE_START).and_then(|rest| rest.strip_suffix(LIST_CLOSE)) {
            return Some(format!("{name}.iter().map(|value| {}).collect::<Vec<_>>()", structure("value", &path_of(element)?)?));
        }
        structure(name, &path_of(ty)?)
    }

    /// Returns a structure generic over the API (it holds an object: a pipeline state's description and its root signature), passed by reference.
    ///
    /// Every field by `Debug`, each object field by its object's identity (`none` for none); none for any other type.
    fn held_identity(&self, name: &str, ty: &str) -> Option<String> {
        let (pattern, values) = self.held_shown(name, ty)?;
        Some(format!("format!(\"{pattern}\", {})", values.join(NAME_LIST_SEPARATOR)))
    }

    /// Returns `held_identity`'s format text and its values, so that a member shown inside another is one format.
    fn held_shown(&self, name: &str, ty: &str) -> Option<(String, Vec<String>)> {
        let bare = ty.strip_prefix(REFERENCE)?.trim();
        let (path, generics) = bare.split_once(GENERIC_OPEN)?;
        // (Only a structure is passed by reference over the API: a reference enum, a descriptor or an address by value.)
        if generics != "'_, Self::Api>" {
            return None;
        }
        let fields = self.shapes.borrow().fields_of(path)?;
        let short = path.rsplit(PATH_SEPARATOR).next().unwrap_or(path);
        let mut shown: Vec<String> = Vec::new();
        let mut values: Vec<String> = Vec::new();
        for (field, field_type) in &fields {
            shown.push(format!("{field}: {{}}"));
            // (A value by its `Debug`, an object or a member by its own text.)
            let debug = || format!("{field}: {{:?}}");
            // `Option<<A as path::Top>::Kind>`: the object by its identity.
            let object = field_type.strip_prefix("Option<&'a <A as ").and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)).and_then(|rest| rest.split_once(">::"));
            let variants = self.shapes.borrow().variants_of(field_type);
            match object {
                Some((top, kind)) => {
                    let api = top.split(PATH_SEPARATOR).next().unwrap_or(top);
                    let kind_constant = Self::kind_constant(api, kind);
                    values.push(format!("{name}.{field}.as_ref().map_or_else(|| \"none\".to_string(), |object| named({kind_constant}, object.identity()))"));
                }
                // A union whose member a field picks (an enum): the variant, and its member as a structure passed by
                // reference is shown.
                None if variants.is_some() => {
                    let variants = variants.unwrap_or_default();
                    let enum_path = field_type.split_once(GENERIC_OPEN).map_or(field_type.as_str(), |(bare, _)| bare);
                    let mut arms = Vec::new();
                    for (variant, member) in &variants {
                        let member = member.split_once(GENERIC_OPEN).map_or(member.as_str(), |(bare, _)| bare);
                        let (pattern, member_values) = self.held_shown("member", &format!("&{member}<'_, Self::Api>"))?;
                        arms.push(format!("{enum_path}::{variant}(member) => format!(\"{variant}({pattern})\", {})", member_values.join(NAME_LIST_SEPARATOR)));
                    }
                    values.push(format!("match &{name}.{field} {{ {} }}", arms.join(NAME_LIST_SEPARATOR)));
                }
                // (Any other field over the API, borrowed for the structure's lifetime (an object of several kinds, a list of them,
                // a structure holding one): not shown.)
                None if field_type.contains("'a") => return None,
                None => {
                    if let Some(last) = shown.last_mut() {
                        *last = debug();
                    }
                    values.push(format!("{name}.{field}"));
                }
            }
        }
        Some((format!("{short} {{{{ {} }}}}", shown.join(NAME_LIST_SEPARATOR)), values))
    }

    /// Returns a descriptor (the descriptor line's `Descriptor<'_, ...>`) named by its heap's identity and its index (`#n@i`); none for any other type.
    fn descriptor_identity(&self, name: &str, ty: &str) -> Option<String> {
        let (path, _) = ty.trim().split_once(GENERIC_OPEN)?;
        let api = self.g.descriptor_api()?;
        if path != format!("{}::Descriptor", alias(self.g.apis[api])) {
            return None;
        }
        let Some(crate::api::Exception::Descriptors { heap, .. }) = self.g.descriptors_line() else { return None };
        let kind = self.g.kind_named(heap)?;
        Some(format!("format!(\"{{}} at {{}}\", named({}, {name}.heap.identity()), {name}.index)", self.g.kind_path(kind)))
    }

    /// Returns the recorder's type of a kind, named from the recorder crate of API `from`.
    fn recorded_type(&self, kind: usize, from: usize) -> String {
        let k = &self.g.kinds[kind];
        if k.api == from { format!("Recorded{}", k.name) } else { format!("{}::Recorded{}", recorder_alias(self.g.apis[k.api].folder), k.name) }
    }

    /// Returns one recorded method, which logs the call, then answers.
    ///
    /// Its body binds a fresh source of known values first where it draws any (src/glue_hostile.rs `with_known`).
    #[allow(clippy::too_many_arguments, reason = "the method's own parts")]
    fn recorded_method(&self, method: &Method, glued: Option<&Glued>, rust_name: &str, inputs: &[(String, String)], result: &str, place: &str, from: usize) -> String {
        let text = self.recorded_method_text(method, glued, rust_name, inputs, result, place, from);
        // (The recorder's values are nothing when a test asks it to: `answer_none`.)
        let source = match (self.hostile.get(), place.contains(PATH_SEPARATOR)) {
            (true, _) => super::hostile::KNOWN_SOURCE_NEW,
            (false, true) => "KnownValues::answering(<A as Recorded>::answering_none())",
            (false, false) => "KnownValues::answering(answering_none())",
        };
        match text.split_once(LINE_END) {
            Some((signature, body)) => format!("{signature}\n{}", super::hostile::with_known(body.to_string(), "", source)),
            None => text,
        }
    }

    /// Notes that the method at `place` of the implementation being written answers `answer`.
    ///
    /// The text a known or made value shows is worked out from the type by `known_text` and `made_text`, never from the
    /// body's own text.
    ///
    /// The last kind written is noted: a method the recorder answers otherwise on another kind fails the recorder's test
    /// of its answers.
    fn note_answer(&self, place: &str, answer: Answer) {
        self.recorded_answers.borrow_mut().insert(place.to_string(), answer);
    }

    /// Returns `recorded_method`'s text before its source of known values is bound.
    #[allow(clippy::too_many_arguments, reason = "the method's own parts")]
    fn recorded_method_text(&self, method: &Method, glued: Option<&Glued>, rust_name: &str, inputs: &[(String, String)], result: &str, place: &str, from: usize) -> String {
        let mut text = String::new();
        let parameters: String = inputs.iter().map(|(name, ty)| format!(", {name}: {ty}")).collect();
        let returns = if result == UNIT { String::new() } else { format!(" -> {result}") };
        let _ = writeln!(text, "    fn {rust_name}(&self{parameters}){returns} {{");
        for (name, _) in inputs {
            let _ = writeln!(text, "        let _ = &{name};");
        }
        let values: Vec<String> = glued
            .map(|glued| glued.parts.iter().filter(|(name, part)| matches!(part, Part::Value { .. }) && inputs.iter().any(|(input, _)| input == name)).map(|(name, _)| format!("{name}={{:?}}")).collect())
            .unwrap_or_default();
        let value_names: Vec<String> = glued
            .map(|glued| glued.parts.iter().filter(|(name, part)| matches!(part, Part::Value { .. }) && inputs.iter().any(|(input, _)| input == name)).map(|(name, _)| name.clone()).collect())
            .unwrap_or_default();
        // The call that ends a lending notes what the memory lent holds when it runs.
        if !self.hostile.get() && self.g.exceptions().any(|exception| matches!(exception, Exception::Lent { until, .. } | Exception::Mapped { until, .. } if *until == place)) {
            let _ = writeln!(text, "        RecordedBytes::unmapped();");
        }
        // A recorder's object logs in the recorder of the API value it is of, whichever crate its type is in, so that a drive
        // of that API reads all its objects received; an export is its own crate's.
        let logs = if self.hostile.get() || !place.contains(PATH_SEPARATOR) { "" } else { "<A as Recorded>::" };
        // The place by its constant in its API's `names` module (src/emit.rs `text_path`).
        let named_place = self.text_constant(place);
        if value_names.is_empty() {
            let _ = writeln!(text, "        {logs}record(called({named_place}));");
        } else {
            let _ = writeln!(text, "        {logs}record(format!(\"{{}}({})\", {named_place}, {}));", values.join(NAME_LIST_SEPARATOR), value_names.join(NAME_LIST_SEPARATOR));
        }
        // A choice is listed only where the calling glue calls the method through to the implementation: a method refused
        // by its form (NOT GLUED) or kept from the system by a pin (src/api.rs: never called, or answered by the glue)
        // never hands its arguments to an implementation, so no fuzz can reach it.
        // Nor does the serving glue call the Mapped line's two methods, lending C no copy of its own, or a Kept line's getter
        // of an object it holds from the start.
        // Nor does it call a method it refuses for a part the system trusts (src/kinds.rs `Treatment::Refused`).
        let called_through = glued.is_some()
            && !matches!(self.g.treatment(place), Some(crate::emit::kinds::Treatment::Refused(_)))
            && !self.g.holds_of(place).iter().any(|hold| matches!(hold, crate::api::Hold::NotCalled { .. } | crate::api::Hold::Answers { .. }))
            && !self.g.exceptions().any(|exception| matches!(exception, Exception::Mapped { method, until, .. } if [*method, *until].contains(&place)) || matches!(exception, Exception::Kept { getter, held_from_the_start: true } if *getter == place));
        if self.hostile.get() {
            // Each random choice the call carries (src/glue_choices.rs).
            if called_through {
                let mut choices = Vec::new();
                let noted = self.noted_choices(&named_place, inputs, &mut choices);
                let _ = writeln!(text, "        if noting() {{\n{noted}        }}");
                self.listed_choices.borrow_mut().extend(choices.into_iter().map(|choice| (place.to_string(), choice)));
            }
        }
        // The recorder logs every argument it received, so that the suite can compare what reaches it through both glues
        // with what the same call made directly passes.
        if !self.hostile.get() {
            // The object called on, by its identity as every other: a glue calling another of its kind is seen.
            let receiver = self.recorded_kind.get().map_or("\"\"".to_string(), |kind| format!("&format!(\" on {{}}\", named({}, self.identity()))", self.g.kind_path(kind)));
            let mut shown: Vec<String> = Vec::new();
            let mut shown_values = String::new();
            for (name, ty) in inputs {
                // An object by its identity (the suite numbers identities in the order they first come), so that a glue
                // passing another object of the same kind is seen; the caller's bytes by their length; plain data whole.
                let plain = || (!ty.contains(API_ITSELF)).then(|| name.clone());
                // (An argument whose objects no form here names is logged by none: the crate's own test, logged.rs, tells each
                // of a method a call reaches.)
                if let Some(value) = self.identity_of(name, ty).or_else(|| lent_shown(name, ty)).or_else(plain) {
                    shown.push(format!("{name}={{:?}}"));
                    let _ = write!(shown_values, ", {value}");
                }
            }
            if shown.is_empty() {
                let _ = writeln!(text, "        {logs}record_arguments(called({named_place}), {receiver});");
            } else {
                let _ = writeln!(text, "        {logs}record_arguments(format!(\"{{}}({})\", {named_place}{shown_values}), {receiver});", shown.join(NAME_LIST_SEPARATOR));
            }
            // A method that may fail fails when a test asks it to (`answer_failures`), whatever it would answer.
            if result.starts_with(RESULT_START) {
                let _ = writeln!(text, "        if {logs}answering_failures() {{ return Err(failure_of({named_place})); }}");
            }
        }
        // The hostile implementation uses every byte lent to it, as the system writes and reads all it is told of.
        if self.hostile.get() {
            for (name, ty) in inputs.iter().filter(|(_, ty)| ty.contains(VOLATILE_BYTES)) {
                if ty.trim_start().starts_with(OPTION_START) {
                    let _ = writeln!(text, "        if let Some(bytes) = {name} {{ touch(bytes); }}");
                } else {
                    let _ = writeln!(text, "        touch({name});");
                }
            }
        }
        let fallback = if result.starts_with(RESULT_START) {
            "Err(E_NOTIMPL)".to_string()
        } else if result == UNIT {
            String::new()
        } else if result.starts_with(OPTION_START) {
            NONE_TEXT.to_string()
        } else {
            DEFAULT_VALUE.to_string()
        };
        let Some(glued) = glued else {
            // A slot the glue does not carry is never reached through C.
            let none = match self.made_value(result) {
                Some(value) if fallback == DEFAULT_VALUE => value,
                _ if fallback == DEFAULT_VALUE => {
                    self.failures.borrow_mut().push(format!("PANIC BODY recorder {place}: no value of {result}"));
                    DEFAULT_VALUE.to_string()
                }
                _ => fallback.clone(),
            };
            self.note_answer(place, Answer::of(result, fallback_text(self, result, &fallback)));
            let _ = writeln!(text, "        {none}\n    }}");
            return text;
        };
        // The recorder answers known values (below), the hostile implementation zeros and its lies.
        let known = !self.hostile.get();
        // The caller's bytes are written only where the recorder answers success (on failure COM promises nothing of
        // them, and the calling glue gives nothing back).
        let mut fills = String::new();
        if known && inputs.iter().any(|(_, ty)| ty.contains(VOLATILE_BYTES)) {
            let _ = writeln!(fills, "        let mut {FILL_SOURCE} = KnownValues::new();");
            for (name, ty) in inputs.iter().filter(|(_, ty)| ty.contains(VOLATILE_BYTES)) {
                // The bytes' salt is the next value of the method's own source of salts (`FILL_SOURCE`), drawn whether or
                // not the bytes are given, so that each of the caller's bytes has a salt of its own and the method's
                // answer draws from its own source as every other method's does.
                let salt = format!("{FILL_SOURCE}.draw::<usize>()");
                if ty.trim_start().starts_with(OPTION_START) {
                    let _ = writeln!(fills, "        let {name}_salt = {salt};\n        if let Some(bytes) = {name} {{ known_fill(bytes, {name}_salt); }}");
                } else {
                    let _ = writeln!(fills, "        known_fill({name}, {salt});");
                }
            }
        }
        // The type of the answer at a position of the result's tuple (or the whole result's).
        let inner = result.strip_prefix(RESULT_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)).map_or(result.to_string(), |rest| rust_types::split_types(rest).first().cloned().unwrap_or_default());
        let tuple_types = rust_types::tuple_parts(inner.trim()).unwrap_or_default();
        // (A tuple has two parts or more: the trait writes no tuple of one.)
        let type_at = |at: usize| if tuple_types.is_empty() { inner.clone() } else { tuple_types.get(at).cloned().unwrap_or_default() };
        let mut answers: Vec<String> = Vec::new();
        // What an answer's line shows of each answer, where every call shows the same (a known value's is worked out once
        // the values before it are: `KNOWN_MARK`).
        let mut texts: Vec<Option<String>> = Vec::new();
        if glued.returned.is_some() {
            answers.push(if known { KNOWN_MARK.to_string() } else { DEFAULT_VALUE.to_string() });
            texts.push(None);
        }
        let one_of = self.g.exceptions().find_map(|exception| match exception {
            Exception::OneOf { method: m, value, list, default } if *m == place => Some((*value, *list, *default)),
            _ => None,
        });
        for ((_, part), param) in glued.parts.iter().zip(&method.params) {
            match part {
                Part::ObjectOut { kinds, .. } if kinds.len() > 1 => {
                    // An object of one of several kinds: the recorder makes the least derived, the hostile implementation the
                    // most derived, whatever the caller asked for; the calling glue asks the object which it is.
                    let made = if self.hostile.get() { kinds[0] } else { kinds[kinds.len() - 1] };
                    let interface_key = self.out_interface(param).unwrap_or_default();
                    let owner = self.g.interface_api.get(&interface_key).copied().unwrap_or(from);
                    answers.push(format!("{}::{}Object::{}({}::new())", alias(self.g.apis[owner]), self.g.trait_names[&interface_key], self.g.kinds[made].name, self.recorded_type(made, from)));
                    texts.push(Some(super::hostile::AN_OBJECT_TEXT.to_string()));
                }
                Part::ObjectOut { kinds, made } => {
                    let new = format!("{}::new()", self.recorded_type(kinds[0], from));
                    // The recorder answers none where it may when a test asks it to (`answer_none`).
                    answers.push(if *made {
                        new
                    } else if known {
                        format!("if {logs}answering_none() {{ None }} else {{ Some({new}) }}")
                    } else {
                        format!("Some({new})")
                    });
                    // (An object or none, as a test sets, shows no one text.)
                    texts.push(made.then(|| super::hostile::AN_OBJECT_TEXT.to_string()));
                }
                Part::ValueOut { element, .. } => match (one_of, element.as_ref()) {
                    (Some((value, list, default)), Part::Value { rust, .. }) if param.name == value => {
                        let list = crate::names::value_name(list);
                        // A level by the header's constant of that value (D3D_FEATURE_LEVEL_11_0).
                        let level = |number: i32| self.value_constant(place, value, number);
                        let first = format!("{list}.first().copied().unwrap_or({})", level(default.first().copied().unwrap_or(0)));
                        // The hostile implementation answers a value none of a list of two or more names (1 is no
                        // feature level), so that the serving glue's check of it is reached; one value asked, it answers
                        // that one, as the recorder does. Asked none, it answers in turn the first default and the value one
                        // step past the defaults' largest (for feature levels 11_1, which the defaults leave out), so that
                        // the check against the defaults is reached and an honest caller still gets every other object.
                        let past_defaults = default.iter().copied().max().unwrap_or(0) + PAST_DEFAULTS;
                        answers.push(if self.hostile.get() {
                            format!("if {list}.is_empty() {{ static EMPTY_LIST_TURN: AtomicU64 = AtomicU64::new(0); if EMPTY_LIST_TURN.fetch_add(1, Ordering::SeqCst).is_multiple_of(2) {{ {first} }} else {{ {} }} }} else if {list}.len() > 1 {{ {rust}({NOT_ASKED}) }} else {{ {first} }}", level(past_defaults))
                        } else {
                            // The recorder answers the value a test sets when the list is empty (`answer_one_of`).
                            format!("if {list}.is_empty() && let Some(set) = answered_one_of() {{ {rust}(set) }} else {{ {first} }}")
                        });
                        texts.push(None);
                    }
                    _ => {
                        answers.push(if known { KNOWN_MARK.to_string() } else { DEFAULT_VALUE.to_string() });
                        texts.push(None);
                    }
                },
                Part::MappedOut { .. } => {
                    answers.push(if self.hostile.get() { "RecordedBytes::new()".to_string() } else { "RecordedBytes::lent()".to_string() });
                    texts.push(Some(super::hostile::AN_OBJECT_TEXT.to_string()));
                }
                Part::LentOut { coded, fields: [data, row, depth], .. } => {
                    let path = coded.path.trim_end_matches("<usize>");
                    if self.hostile.get() {
                        answers.push(format!("{path} {{ {data}: RecordedBytes::new(), {row}: lying_pitch(MAPPED_ROW_PITCH), {depth}: lying_pitch(MAPPED_DEPTH_PITCH) }}"));
                    } else {
                        answers.push(format!("{{ let (row, depth) = RecordedBytes::pitches(); {path} {{ {data}: RecordedBytes::lent(), {row}: row, {depth}: depth }} }}"));
                    }
                    texts.push(None);
                }
                Part::FixedOut { element, .. } => {
                    let value = self.element_value(element);
                    answers.push(if known { KNOWN_MARK.to_string() } else { format!("core::array::from_fn(|_| {value})") });
                    texts.push(None);
                }
                Part::ValuesOut { element, count, by_pointer, .. } => {
                    let value = self.element_value(element);
                    // A few elements: the room C gave (or asked how many of) is the glue's to respect, not the recorder's.
                    // A count the trait drops (it is an array in's length) is not the recorder's to read.
                    let set_by_test = *by_pointer && known;
                    let fixed = !set_by_test && !matches!(glued.parts[*count].1, Part::Value { .. });
                    let number = if set_by_test {
                        format!("{logs}answered_list_length()")
                    } else if fixed {
                        format!("{LIST_LENGTH}_u32")
                    } else if !known {
                        format!("{}.min(4)", glued.parts[*count].0)
                    } else {
                        glued.parts[*count].0.clone()
                    };
                    if !known {
                        answers.push(format!("(0..{number}).map(|_| {value}).collect()"));
                    } else if fixed {
                        // Its values and its text are worked out once the types are split.
                        answers.push(KNOWN_LIST_MARK.to_string());
                    } else {
                        // A length the caller or a test sets: known values, of no one text.
                        let ty = type_at(answers.len());
                        let element = ty.trim().strip_prefix(LIST_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)).unwrap_or_default().to_string();
                        let made = self.known_list(&element, &number);
                        answers.push(made.unwrap_or_else(|| {
                            self.failures.borrow_mut().push(format!("PANIC BODY recorder {place}: no known value of {ty}"));
                            DEFAULT_VALUE.to_string()
                        }));
                    }
                    texts.push(None);
                }
                Part::ObjectsOut { kind, count } => {
                    let new = format!("{}::new()", self.recorded_type(*kind, from));
                    // As many as asked for (the recorder answers what a system answers; a known count is at most 126).
                    // Every element none, or the last, when a test asks it to (`answer_none`, `answer_last_none`).
                    answers.push(if self.hostile.get() {
                        format!("(0..{}).map(|_| Some({new})).collect()", glued.parts[*count].0)
                    } else {
                        let count = &glued.parts[*count].0;
                        format!("(1..=({count}).saturating_sub({logs}answered_short_by())).map(|at| if {logs}answering_none() || {logs}answering_last_none() && at == {count} {{ None }} else {{ Some({new}) }}).collect()")
                    });
                    texts.push(None);
                }
                Part::InterfaceOut { riid } => {
                    // An object of the kind the interface id names, of the API whose interface holds the method.
                    let owner = place.split_once(PATH_SEPARATOR).and_then(|(interface, _)| self.g.interface_api.iter().find(|(k, _)| k.1 == interface).map(|(_, &a)| a)).unwrap_or(self.current.get());
                    let riid_name = &glued.parts[*riid].0;
                    let mut arms = String::new();
                    for kind in self.g.kinds_of(owner) {
                        let k = &self.g.kinds[kind];
                        let iids: Vec<String> = k.ancestors.iter().filter(|a| self.g.interface_api.contains_key(*a)).map(|a| self.iid(a)).collect();
                        let _ = write!(arms, "if [{}].contains({riid_name}) {{ {}::UnknownObject::{}({}::new()) }} else ", iids.join(NAME_LIST_SEPARATOR), alias(self.g.apis[owner]), k.name, self.recorded_type(kind, from));
                    }
                    let _ = write!(arms, "{{ return Err(E_NOINTERFACE); }}");
                    answers.push(arms);
                    texts.push(None);
                }
                Part::StructOut { .. } if known => {
                    // A structure out among the answers: a known one (none known fails generation, as any known answer).
                    answers.push(KNOWN_MARK.to_string());
                    texts.push(None);
                }
                // (A result the recorder can make is never one whose fallback is an error or none: those are answered
                // the same by the next arm.)
                Part::StructOut { .. } if self.made_value(result).is_some() => {
                    // A structure the hostile implementation makes (the recorder's is known, above): zero bytes decoded, or
                    // its default. (The hostile implementation's answers are not held: none is noted.)
                    let value = self.made_value(result).unwrap_or_default();
                    let _ = writeln!(text, "        {value}\n    }}");
                    return text;
                }
                Part::BoundOut { .. } if !self.hostile.get() && self.g.bound_object(place).is_some() && (result.starts_with(RESULT_START) || result.starts_with(OPTION_START)) => {
                    // A bound object: the one the API value that binds it makes when a test asked for one, else none.
                    let Some(Exception::BoundObject { name, .. }) = self.g.bound_object(place) else { return text };
                    let answer = bound_object_answer(result, format!("A::made_{}()", super::snake(name)));
                    let _ = writeln!(text, "        {answer}\n    }}");
                    return text;
                }
                Part::StructOut { .. } | Part::BoundOut { .. } => {
                    let none = if fallback == DEFAULT_VALUE {
                        self.failures.borrow_mut().push(format!("PANIC BODY recorder {place}: no structure or bound object of {result}"));
                        DEFAULT_VALUE.to_string()
                    } else {
                        fallback.clone()
                    };
                    self.note_answer(place, Answer::of(result, fallback_text(self, result, &fallback)));
                    let _ = writeln!(text, "        // A structure or a bound object: the recorder makes none.\n        {none}\n    }}");
                    return text;
                }
                _ => {}
            }
        }
        // The answer's values are its source's first (the caller's bytes take their salts from `FILL_SOURCE`).
        let mut drawn = super::hostile::Drawn::default();
        let lists = super::hostile::Lists::default();
        // Each known answer's type: the result's, or its tuple's part.
        let types = if answers.len() == 1 { vec![inner.clone()] } else { tuple_types.clone() };
        for (at, answer) in answers.iter_mut().enumerate() {
            let listed = answer == KNOWN_LIST_MARK;
            if !listed && answer != KNOWN_MARK {
                continue;
            }
            let ty = types.get(at).cloned().unwrap_or_default();
            // Drawn in order, as the answer's parts are: a list's elements each.
            let made = if listed {
                let element = ty.trim().strip_prefix(LIST_START).and_then(|rest| rest.strip_suffix(GENERIC_CLOSE)).unwrap_or_default();
                texts[at] = list_text(LIST_LENGTH, || self.shapes.borrow().known_text(element, &mut drawn));
                self.known_list(element, &format!("{LIST_LENGTH}_u32"))
            } else {
                // A known answer, never the type's default where the type has another value, so that a glue dropping,
                // zeroing or mixing up what the implementation gave is seen: the suite compares every answer through both
                // glues with the recorder's own. Made of the source of known values and the interface crates' constants
                // (src/glue_hostile.rs `Shapes`), never of the glue's own decoders, so that it shares no code with them.
                // (None known fails generation, below.)
                texts[at] = self.shapes.borrow().known_text(&ty, &mut drawn);
                self.shapes.borrow().known_answer(&ty, &lists)
            };
            *answer = made.unwrap_or_else(|| {
                self.failures.borrow_mut().push(format!("PANIC BODY recorder {place}: no known value of {ty}"));
                DEFAULT_VALUE.to_string()
            });
        }
        if answers.is_empty() && glued.not_yet.is_some() {
            texts.push(Some(true.to_string()));
        }
        let value = match (answers.as_slice(), glued.not_yet) {
            // A not-yet exception line: the recorder's data is always ready, the hostile implementation's never (it has
            // touched the bytes all the same), so that both answers cross both glues.
            ([], Some(_)) if self.hostile.get() => false.to_string(),
            ([], Some(_)) => format!("{}{}", super::hostile::KNOWN_SOURCE, super::hostile::IS_KNOWN),
            ([answer], _) => answer.clone(),
            _ => format!("({})", answers.join(NAME_LIST_SEPARATOR)),
        };
        if !fills.is_empty() {
            // (An answer of nothing, data not ready too, writes none of the caller's bytes.)
            fills = format!("        if {}{} {{\n{fills}        }}\n", super::hostile::KNOWN_SOURCE, super::hostile::IS_KNOWN);
        }
        text.push_str(&fills);
        let shown = shown_answer(texts, &value);
        self.note_answer(place, Answer::of(result, if glued.status { shown.map(|shown| format!("Ok({shown})")) } else { shown }));
        if glued.status {
            let _ = writeln!(text, "        Ok({value})\n    }}");
        } else if value == UNIT {
            text.push_str("    }\n");
        } else {
            let _ = writeln!(text, "        {value}\n    }}");
        }
        text
    }

    /// Returns what the API value's maker of a bound object of `kind` answers: the recorder's, one when a test asked for one (`answer_bound`).
    ///
    /// The hostile implementation's, none (its getters of a bound object answer as before).
    fn bound_made(hostile: bool, kind: &str) -> String {
        if hostile { NONE_TEXT.to_string() } else { format!("answering_bound().then(Recorded{kind}::new)") }
    }

    /// Returns the text of API `api`'s recorder crate.
    pub(super) fn recorder(&self, api: usize) -> String {
        let g = self.g;
        let spec = g.apis[api];
        let top = g.outside_top_path(api);
        let mut text = String::new();
        let _ = writeln!(text, "//! {HEADER}\n//!\n//! A recording implementation of {}'s traits, for tests only: every call is logged by its place, with the values", spec.folder);
        let _ = writeln!(text, "//! passed by value; an object asked for is made; a structure, a bound object or a list asked for is not (E_NOTIMPL).\n");
        text.push_str("#![allow(unused_variables, unused_imports, clippy::let_unit_value, clippy::unit_arg, clippy::new_without_default, reason = \"generated: every method has the same shape\")]\n\n");
        let hostile = self.hostile.get();
        self.listed_choices.borrow_mut().clear();
        text.push_str(if hostile { super::hostile::HOSTILE_BASE } else { RECORDER_BASE });
        let lies = hostile && super::hostile::lies_tested(spec.folder);
        if lies {
            text.push_str(super::hostile::HOSTILE_IDENTITY);
        }
        if hostile {
            text.push_str(&super::choices::hostile_choices());
            text.push_str(if self.asked_apis().is_ok_and(|apis| apis.contains(&api)) { super::hostile::HOSTILE_ASKED } else { super::hostile::HOSTILE_NOT_ASKED });
        }
        let named = !hostile && answers_named(spec.folder);
        if named {
            text.push_str(RECORDER_ANSWERS);
        }
        let lends = spec.exceptions.iter().any(|e| matches!(e, Exception::Lent { .. } | Exception::Mapped { .. }));
        if lends {
            let _ = writeln!(text, "\n/// The bytes every Map lends, and the pitches it answers.\nconst MAPPED_LENGTH: usize = {};\nconst MAPPED_ROW_PITCH: u32 = {};\nconst MAPPED_DEPTH_PITCH: u32 = {};", MAPPED.0, MAPPED.1, MAPPED.2);
            text.push_str(&if hostile { super::hostile::HOSTILE_BYTES.to_string() } else { recorded_bytes(spec.exceptions.iter().any(|e| matches!(e, Exception::Lent { .. }))) });
        }
        let own_kinds: Vec<usize> = g.kinds_of(api).collect();
        for &kind in &own_kinds {
            let name = format!("Recorded{}", g.kinds[kind].name);
            let _ = writeln!(text, "\n/// A recorded object of the kind `{}`.\npub struct {name}<A> {{\n    live: Arc<Live>,\n    api: PhantomData<fn() -> A>,\n}}\n", g.kinds[kind].name);
            let made = if named { "live_for()" } else { "Live::new()" };
            let _ = writeln!(text, "impl<A> {name}<A> {{\n    /// A new object, of an identity of its own{}.\n    pub fn new() -> {name}<A> {{\n        {name} {{ live: {made}, api: PhantomData }}\n    }}\n\n    /// The object's identity.\n    pub fn identity(&self) -> u64 {{\n        self.live.0\n    }}\n}}\n", if named { ", or the one `answer_next` named" } else { "" });
            if self.hostile.get() {
                // The glue never asks Clone (src/trust.rs): it panics, so that a call fails the tests. PartialEq and Hash,
                // which the glue asks to find the object served for an equal value, answer by the object's identity, and
                // lie as the plan says in the crate whose tests tell them lies.
                let _ = writeln!(text, "impl<A> Clone for {name}<A> {{\n    fn clone(&self) -> {name}<A> {{\n        never_asked(CLONE_NAME)\n    }}\n}}\n");
                if lies {
                    let _ = writeln!(text, "impl<A> PartialEq for {name}<A> {{\n    fn eq(&self, other: &{name}<A>) -> bool {{\n        identity_eq(self.live.0 == other.live.0)\n    }}\n}}\n\nimpl<A> Eq for {name}<A> {{}}\n");
                    let _ = writeln!(text, "impl<A> Hash for {name}<A> {{\n    fn hash<H: Hasher>(&self, state: &mut H) {{\n        identity_hash(self.live.0, state);\n    }}\n}}\n");
                } else {
                    let _ = writeln!(text, "impl<A> PartialEq for {name}<A> {{\n    fn eq(&self, other: &{name}<A>) -> bool {{\n        self.live.0 == other.live.0\n    }}\n}}\n\nimpl<A> Eq for {name}<A> {{}}\n");
                    let _ = writeln!(text, "impl<A> Hash for {name}<A> {{\n    fn hash<H: Hasher>(&self, state: &mut H) {{\n        self.live.0.hash(state);\n    }}\n}}\n");
                }
            } else {
                let _ = writeln!(text, "impl<A> Clone for {name}<A> {{\n    fn clone(&self) -> {name}<A> {{\n        {name} {{ live: Arc::clone(&self.live), api: PhantomData }}\n    }}\n}}\n");
                let _ = writeln!(text, "impl<A> PartialEq for {name}<A> {{\n    fn eq(&self, other: &{name}<A>) -> bool {{\n        self.live.0 == other.live.0\n    }}\n}}\n\nimpl<A> Eq for {name}<A> {{}}\n");
                let _ = writeln!(text, "impl<A> Hash for {name}<A> {{\n    fn hash<H: Hasher>(&self, state: &mut H) {{\n        self.live.0.hash(state);\n    }}\n}}\n");
            }
            let _ = writeln!(text, "impl<A> core::fmt::Debug for {name}<A> {{\n    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {{\n        formatter.debug_tuple(\"{name}\").field(&self.live.0).finish()\n    }}\n}}");
        }
        // The trait every API value of the recorder meets: its kinds are this crate's types.
        let mut bindings: Vec<String> = own_kinds.iter().map(|&k| format!("{} = Recorded{}<Self>", g.kinds[k].name, g.kinds[k].name)).collect();
        // Memory a Map lends (an exception line), once for the API.
        if spec.exceptions.iter().any(|exception| matches!(exception, Exception::Lent { .. } | Exception::Mapped { .. })) {
            bindings.push("Mapped = RecordedBytes".to_string());
        }
        let supers: Vec<String> = spec.supertraits.iter().map(|folder| format!("{}::Recorded", recorder_alias(folder))).collect();
        let mut bound = format!("{top}<{}>", bindings.join(NAME_LIST_SEPARATOR));
        for s in &supers {
            bound.push_str(&format!(" + {s}"));
        }
        // The API value's own logs, which every object of it writes to, and each bound object of this API (src/api.rs
        // `Exception::BoundObject`), made by the API value that binds it.
        let mut makers = if hostile { String::new() } else { LOGS_DECLARED.to_string() };
        for exception in spec.exceptions {
            if let Exception::BoundObject { name, .. } = exception {
                let _ = write!(makers, "    /// The `{name}` a getter of one answers when a test asked for one (`answer_bound`), else none.\n    fn made_{}() -> Option<<Self as {top}>::{name}>;\n", super::snake(name));
            }
        }
        let _ = writeln!(text, "\n/// An API value whose objects are this recorder's.\npub trait Recorded: {bound} {{\n{makers}}}\n");
        // Each kind's traits, as the calling glue implements them.
        for &kind in &own_kinds {
            self.recorded_kind.set(Some(kind));
            let k = &g.kinds[kind];
            let name = format!("Recorded{}", k.name);
            let traits = g.kind_traits(k);
            let mut implemented: Vec<Key> = traits.clone();
            for interface_key in &traits {
                text.push_str(&self.trait_head(interface_key, &HEAD, &name));
                for slot in self.slots(interface_key).iter().filter(|slot| self.own_method(slot, interface_key)) {
                    let place = names::path(&interface_key.1, &slot.method.name);
                    let (inputs, result) = self.trait_signature(slot.method, api, API_OF_AN_OBJECT, &place);
                    text.push_str(&self.recorded_method(slot.method, slot.glued.as_ref(), &Self::method_name(slot.method), &inputs, &result, &place, api));
                }
                let _ = writeln!(text, "}}\n");
            }
            let faces = g.face_keys(k);
            for face in &faces {
                let face_api = g.interface_api[face];
                for interface_key in self.chain(face) {
                    if implemented.contains(&interface_key) {
                        continue;
                    }
                    implemented.push(interface_key.clone());
                    text.push_str(&self.trait_head(&interface_key, &HEAD, &name));
                    let saved = self.current.replace(face_api);
                    let slots = self.slots(face);
                    for slot in slots.iter().filter(|slot| self.own_method(slot, &interface_key)) {
                        let place = names::path(&interface_key.1, &slot.method.name);
                        let (inputs, result) = self.trait_signature(slot.method, face_api, API_OF_AN_OBJECT, &place);
                        text.push_str(&self.recorded_method(slot.method, slot.glued.as_ref(), &Self::method_name(slot.method), &inputs, &result, &place, api));
                    }
                    self.current.set(saved);
                    let _ = writeln!(text, "}}\n");
                }
            }
        }
        self.recorded_kind.set(None);
        // The API value: the library's exports, and those of the APIs it extends.
        if let Some(top_name) = spec.top_trait {
            let _ = writeln!(text, "/// The recorder's library: `{top_name}` and every API it extends.\n#[derive(Clone, Copy, Debug, Default)]\npub struct Recorder;\n");
            let mut top_bindings: Vec<String> = own_kinds.iter().map(|&k| format!("    type {} = Recorded{}<Self>;", g.kinds[k].name, g.kinds[k].name)).collect();
            top_bindings.extend(self.bound_names(api, api).into_iter().map(|(name, kind)| format!("    type {name} = Recorded{}<Self>;", g.kinds[kind].name)));
            // Memory a Map lends (an exception line), once for the API.
            if spec.exceptions.iter().any(|exception| matches!(exception, Exception::Lent { .. } | Exception::Mapped { .. })) {
                top_bindings.push("    type Mapped = RecordedBytes;".to_string());
            }
            let _ = writeln!(text, "impl {top} for Recorder {{\n{}\n", top_bindings.join(LINE_BREAK));
            for function in self.exported(api) {
                let (rust_name, inputs, result) = self.export_signature(function, api);
                let glued = self.glue_of(function, &function.name).ok();
                text.push_str(&self.recorded_method(function, glued.as_ref(), &rust_name, &inputs, &result, &function.name, api));
            }
            let own_logs = if hostile { "" } else { LOGS_WRITTEN };
            let mut makers = own_logs.to_string();
            let maker = |(name, kind): (&str, usize)| format!("    fn made_{}() -> Option<Recorded{of}<Self>> {{\n        {}\n    }}\n", super::snake(name), Self::bound_made(hostile, &g.kinds[kind].name), of = g.kinds[kind].name);
            makers.extend(self.bound_names(api, api).into_iter().map(maker));
            let _ = writeln!(text, "}}\n\nimpl Recorded for Recorder {{\n{makers}}}\n");
            for &other in &g.supertraits[api] {
                let folder = &g.apis[other].folder;
                let other_top = g.outside_top_path(other);
                let other_recorder = recorder_alias(folder);
                let mut lines: Vec<String> = g.kinds_of(other).map(|k| format!("    type {} = {other_recorder}::Recorded{}<Self>;", g.kinds[k].name, g.kinds[k].name)).collect();
                lines.extend(self.bound_names(other, api).into_iter().map(|(name, kind)| format!("    type {name} = Recorded{}<Self>;", g.kinds[kind].name)));
                let mut functions = String::new();
                let saved = self.current.replace(other);
                for function in self.exported(other) {
                    let (rust_name, inputs, result) = self.export_signature(function, other);
                    let glued = self.glue_of(function, &function.name).ok();
                    // The other API's objects are of its own recorder crate.
                    functions.push_str(&self.recorded_method(function, glued.as_ref(), &rust_name, &inputs, &result, &function.name, api));
                }
                self.current.set(saved);
                let _ = writeln!(text, "impl {other_top} for Recorder {{\n{}\n{functions}}}\n", lines.join(LINE_BREAK));
                let mut makers = own_logs.to_string();
                makers.extend(self.bound_names(other, api).into_iter().map(maker));
                let _ = writeln!(text, "impl {other_recorder}::Recorded for Recorder {{\n{makers}}}\n");
            }
        }
        if hostile {
            text.push_str(&self.choices_table(api));
        }
        text
    }

    /// Returns the exports of API `api` its top-level trait carries, by name.
    pub(super) fn exported(&self, api: usize) -> Vec<&Method> {
        self.g.exports(api)
    }
}

/// Writes API `api`'s recorder crate under its folder, and returns the report's line.
pub(in crate::emit) fn write_recorder(writer: &Writer<'_, '_>, api: usize, crate_folder: &Path) -> Result<String, String> {
    let g = writer.g;
    writer.current.set(api);
    let spec = g.apis[api];
    let crates = crate_folder.parent().ok_or("no crates folder")?;
    super::hostile::struct_values(writer, crates);
    writer.recorded_answers.borrow_mut().clear();
    let mut text = writer.recorder(api);
    let helpers: String = RECORDER_HELPERS.iter().filter(|(call, _)| text.contains(call)).map(|(_, helper)| *helper).collect();
    text.push_str(&helpers);
    writer.recorders_answers.borrow_mut().append(&mut writer.recorded_answers.borrow_mut());
    writer.struct_values.borrow_mut().clear();
    let mut aliases = super::write::interface_aliases(g);
    aliases.extend(g.apis.iter().map(|other| (recorder_alias(other.folder), format!("{}_recorder", names::crate_name(&package(other))))));
    let known = super::hostile::known_import(&text);
    let mut text = super::write::with_aliases(&text, &aliases).replacen("use core::marker::PhantomData;\n", &format!("use core::marker::PhantomData;\n{known}"), 1);
    let folder = crate_folder.join(IMPLEMENTATIONS_FOLDER).join(RECORDER_FOLDER);
    std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    if spec.exceptions.iter().any(|e| matches!(e, Exception::Lent { .. } | Exception::Mapped { .. })) {
        text.push_str(super::hostile::write_bytes_tests(&folder, "RecordedBytes", "RecordedBytes(std::sync::Arc::new(std::sync::Mutex::new(bytes.to_vec())))")?);
    }
    std::fs::write(folder.join("recorder.rs"), &text).map_err(|error| error.to_string())?;
    let mut manifest = format!(
        "[package]\nname = \"{}-recorder\"\ndescription = \"A recording implementation of {}'s traits, for tests only.\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"recorder.rs\"\n\n[dependencies]\n",
        package(spec),
        spec.folder
    );
    let _ = writeln!(manifest, "{} = {{ path = \"../..\" }}", package(spec));
    for (other, other_spec) in g.apis.iter().enumerate() {
        if other == api {
            continue;
        }
        // (Each the recorder does not name goes with the other unused ones: src/emit.rs `drop_unused_dependencies`.)
        let _ = writeln!(manifest, "{0} = {{ path = \"../../../{1}\" }}\n{0}-recorder = {{ path = \"../../../{1}/implementation/recorder\" }}", package(other_spec), other_spec.folder);
    }
    let _ = writeln!(manifest, "wcontainers-volatile-bytes = {{ path = \"../../../volatile-bytes\" }}");
    let _ = writeln!(manifest, "{MEMORY_WRITE_LOGS_DEPENDENCY}\n{ATOMIC_INVARIANT_DEPENDENCY}");
    if !known.is_empty() {
        let _ = writeln!(manifest, "{} = {{ path = \"../../../{}\" }}", super::hostile::SUITE_CHECKS_PACKAGE, super::hostile::SUITE_CHECKS_FOLDER);
    }
    // The direct crates of the set: their data modules make structures, and the hostile tests reach the recorder
    // through both glues.
    for other_spec in g.apis.iter() {
        if !manifest.contains(&format!("\n{} =", package(other_spec))) {
            let _ = writeln!(manifest, "{} = {{ path = \"../../../{}\" }}", package(other_spec), other_spec.folder);
        }
        let _ = writeln!(manifest, "{}-direct = {{ path = \"../../../{}/implementation/direct\" }}", package(other_spec), other_spec.folder);
    }
    let _ = writeln!(manifest, "\n[dev-dependencies]");
    manifest.push_str("\n[lints]\nworkspace = true\n");
    std::fs::write(folder.join(MANIFEST_FILE), manifest).map_err(|error| error.to_string())?;
    Ok(format!("RECORDER {}: written\n", spec.folder))
}

#[cfg(test)]
mod answer_tests {
    use super::{Answer, bound_object_answer, list_text, not_implemented_text, shown_answer};

    #[test]
    fn a_method_of_no_result_is_logged_and_any_other_shows_its_text_or_none() {
        assert_eq!(Answer::of(crate::rust_types::UNIT, None), Answer::Logged);
        assert_eq!(Answer::of(crate::rust_types::UNIT, Some(crate::rust_types::UNIT.to_string())), Answer::Logged);
        assert_eq!(Answer::of("Result<Hdc, HResult>", Some("Ok(Hdc(1))".to_string())), Answer::Shown("Ok(Hdc(1))".to_string()));
        assert_eq!(Answer::of(crate::rust_types::U32, None), Answer::Unknown);
    }

    /// Checks that the text of E_NOTIMPL is Rust's `Debug` of an `HResult` newtype, or `{:#x}` of the code where the line summarizes.
    ///
    /// Worked out here by Rust's own formatting of 0x80004001 (a result holding an object is summarized).
    #[test]
    fn not_implemented_shows_as_the_hresults_debug_or_as_its_code() {
        #[derive(Debug)]
        struct HResult(#[allow(dead_code, reason = "shown by Debug only")] i32);
        let failure: Result<(), HResult> = Err(HResult(-2_147_467_263));
        assert_eq!(not_implemented_text("Result<u32, HResult>"), format!("{failure:?}"));
        assert_eq!(not_implemented_text("Result<u32, HResult>"), "Err(HResult(-2147467263))");
        assert_eq!(not_implemented_text("Result<<Self::Api as A>::Buffer, HResult>"), "Err(0x80004001)");
    }

    #[test]
    fn an_answer_shows_its_one_part_a_tuple_of_its_parts_or_its_literal() {
        let shown = |texts: &[Option<&str>], value: &str| shown_answer(texts.iter().map(|text| text.map(String::from)).collect(), value);
        assert_eq!(shown(&[], "true").as_deref(), Some("true"));
        assert_eq!(shown(&[], crate::rust_types::UNIT).as_deref(), Some(crate::rust_types::UNIT));
        assert_eq!(shown(&[Some("1")], "drawn.draw::<u32>()").as_deref(), Some("1"));
        assert_eq!(shown(&[None], "x").as_deref(), None);
        assert_eq!(shown(&[Some("1"), Some("[]")], "(a, b)").as_deref(), Some("(1, [])"));
        assert_eq!(shown(&[Some("1"), None], "(a, b)").as_deref(), None);
    }

    #[test]
    fn a_list_shows_each_element_drawn_in_order() {
        let drawn = |texts: &'static [&'static str]| {
            let mut next = texts.iter();
            move || next.next().map(|text| (*text).to_string())
        };
        assert_eq!(list_text(2, drawn(&["1", "2", "3"])).as_deref(), Some("[1, 2]"));
        assert_eq!(list_text(0, drawn(&["1"])).as_deref(), Some("[]"));
        assert_eq!(list_text(2, drawn(&["1"])), None);
    }

    #[test]
    fn a_bound_object_is_answered_by_its_maker() {
        assert_eq!(bound_object_answer("Result<<Self::Api as A>::Buffer, HResult>", "A::made_buffer()".to_string()), "A::made_buffer().ok_or(E_NOTIMPL)");
        assert_eq!(bound_object_answer("Option<<Self::Api as A>::Buffer>", "A::made_buffer()".to_string()), "A::made_buffer()");
    }
}

#[cfg(test)]
mod identity_tests {
    use super::super::hostile::Shapes;
    use super::super::{Writer, api_in, coded_of, writing};
    use super::{MAPPED, fallback_text, lent_shown, recorder_alias};
    use crate::rust_types;

    const FENCE: &str = "&<Self::Api as direct3d_12::Direct3D12>::Fence";
    const NAMED_FENCE: &str = "named(direct3d_12::names::FENCE_KIND, object.identity())";

    /// Checks how each form of an object argument is logged: by its kind's name and its own identity, one left out as none.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_object_is_logged_by_its_kind_and_its_identity() {
        writing("direct3d-12", |writer| {
            let identity = |ty: &str| writer.identity_of("given", ty);
            assert_eq!(identity(FENCE).as_deref(), Some("named(direct3d_12::names::FENCE_KIND, given.identity())"));
            assert_eq!(identity(&format!("Option<{FENCE}>")), Some(format!("given.as_ref().map_or_else(|| \"none\".to_string(), |object| {NAMED_FENCE})")));
            assert_eq!(identity(&format!("&[Option<{FENCE}>]")), Some(format!("given.iter().map(|item| item.as_ref().map_or_else(|| \"none\".to_string(), |object| {NAMED_FENCE})).collect::<Vec<_>>()")));
            assert_eq!(identity(&format!("Option<&[Option<{FENCE}>]>")), Some(format!("given.map(|object| object.iter().map(|item| item.as_ref().map_or_else(|| \"none\".to_string(), |object| {NAMED_FENCE})).collect::<Vec<_>>())")));
            let descriptor = |of: &str| format!("format!(\"{{}} at {{}}\", named(direct3d_12::names::DESCRIPTOR_HEAP_KIND, {of}.heap.identity()), {of}.index)");
            assert_eq!(identity("direct3d_12::Descriptor<'_, Self::Api>"), Some(descriptor("given")));
            assert_eq!(identity("&[direct3d_12::Descriptor<'_, Self::Api>]"), Some(format!("given.iter().map(|object| {}).collect::<Vec<_>>()", descriptor("object"))));
            assert_eq!([rust_types::U32, "direct3d_12::Other<'_, Self::Api>"].map(identity), [None, None]);
            // One of any kind of the API it is of, or of another implementation.
            let any = identity("direct3d_12::UnknownRef<'_, Self::Api>").expect("an object");
            assert!(any.starts_with("match &given { direct3d_12::UnknownRef::") && any.ends_with(", direct3d_12::UnknownRef::Unknown(_) => \"foreign\".to_string() }"), "{any}");
            assert!(any.contains("direct3d_12::UnknownRef::Fence(x) => named(direct3d_12::names::FENCE_KIND, x.identity())"), "{any}");
            assert_eq!(any.matches("(x) => named(direct3d_12::names::").count(), 10, "{any}");
        });
        writing("direct3d-11", |writer| {
            let arms = [("Buffer", "BUFFER"), ("Texture1D", "TEXTURE_1D"), ("Texture2D", "TEXTURE_2D"), ("Texture3D", "TEXTURE_3D")].map(|(kind, name)| format!("direct3d_11::ResourceRef::{kind}(x) => named(direct3d_11::names::{name}_KIND, x.identity())"));
            assert_eq!(writer.identity_of("given", "direct3d_11::ResourceRef<'_, Self::Api>"), Some(format!("match &given {{ {} }}", arms.join(super::NAME_LIST_SEPARATOR))));
        });
    }

    /// Checks how an address is logged: by its buffer's identity and its offset, in each form that holds one.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_address_is_logged_by_its_buffer_and_its_offset() {
        writing("direct3d-12", |writer| {
            let at = |of: &str| format!("format!(\"{{}} at byte {{}}\", named(direct3d_12::names::RESOURCE_KIND, {of}.resource.identity()), {of}.offset)");
            let address = |ty: &str| writer.address_identity("given", ty);
            assert_eq!(address("direct3d_12::GpuAddress<'_, Self::Api>"), Some(at("given")));
            assert_eq!(address(rust_types::U32), None);
            // The structures that hold one, by their codecs.
            let [index, stream] = ["D3D12_INDEX_BUFFER_VIEW", "D3D12_STREAM_OUTPUT_BUFFER_VIEW"].map(|name| coded_of(writer, name).path.trim_end_matches("<u64>").to_string());
            let shown_index = |of: &str| format!("format!(\"{{:?}}\", {index} {{ buffer_location: {}, size_in_bytes: {of}.size_in_bytes, format: {of}.format }})", at(&format!("{of}.buffer_location")));
            assert_eq!(address(&format!("Option<&{index}<direct3d_12::GpuAddress<'_, Self::Api>>>")), Some(format!("given.map(|value| {})", shown_index("value"))));
            assert_eq!(address(&format!("&{index}<direct3d_12::GpuAddress<'_, Self::Api>>")), Some(shown_index("given")));
            let unused = |field: &str| format!("{field}: value.{field}.as_ref().map(|address| {})", at("address"));
            assert_eq!(
                address(&format!("&[{stream}<direct3d_12::GpuAddress<'_, Self::Api>>]")),
                Some(format!("given.iter().map(|value| format!(\"{{:?}}\", {stream} {{ {}, size_in_bytes: value.size_in_bytes, {} }})).collect::<Vec<_>>()", unused("buffer_location"), unused("buffer_filled_size_location")))
            );
        });
        writing("direct3d-11", |writer| assert!(writer.address_identity("given", "direct3d_11::Other<'_, Self::Api>").is_none()));
    }

    /// Checks how a structure that holds an object is logged: each field by its value, the object by its identity, and a union by the member picked.
    ///
    /// Made up: `Held` holds a number, an object and a union of `Pair`, whose one field is a number. A structure that borrows more is not shown, nor is
    /// one passed by value or one over nothing.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_structure_that_holds_an_object_is_logged_by_each_field() {
        writing("direct3d-12", |writer| {
            let object = "Option<&'a <A as direct3d_12::Direct3D12>::Fence>";
            *writer.shapes.borrow_mut() = Shapes::of_structures(&[
                ("a::Held", &[("size", rust_types::U32), ("fence", object), ("picked", "a::Picked<'a, A>")], false),
                ("a::Pair", &[("x", rust_types::U32)], false),
                ("a::Borrows", &[("list", "&'a [u32]")], false),
            ])
            .with_variants("a::Picked", &[("Pair", "a::Pair")]);
            let shown = |ty: &str| writer.held_identity("given", ty);
            let fence = "given.fence.as_ref().map_or_else(|| \"none\".to_string(), |object| named(direct3d_12::names::FENCE_KIND, object.identity()))";
            let picked = "match &given.picked { a::Picked::Pair(member) => format!(\"Pair(Pair {{ x: {:?} }})\", member.x) }";
            assert_eq!(shown("&a::Held<'_, Self::Api>"), Some(format!("format!(\"Held {{{{ size: {{:?}}, fence: {{}}, picked: {{}} }}}}\", given.size, {fence}, {picked})")));
            assert_eq!(["&a::Borrows<'_, Self::Api>", "a::Held<'_, Self::Api>", "&a::Held", "&a::Held<'_, u64>", "&a::Unknown<'_, Self::Api>"].map(shown), [None, None, None, None, None]);
            // Its elements are each logged so, and it before any other form.
            assert_eq!(writer.identity_of("given", "&a::Pair<'_, Self::Api>").as_deref(), Some("format!(\"Pair {{ x: {:?} }}\", given.x)"));
            assert_eq!(writer.identity_of("given", "&[a::Pair<'_, Self::Api>]").as_deref(), Some("given.iter().map(|object| format!(\"Pair {{ x: {:?} }}\", object.x)).collect::<Vec<_>>()"));
        });
    }

    /// Checks the types the recorder gives each trait of an API, and what makes a swap chain's buffer: a surface by itself, a texture where Direct3D 11 is
    /// built on it.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_kind_is_recorded_by_its_own_apis_recorder() {
        let recorder = |folder: &str| {
            let mut text = String::new();
            writing(folder, |writer| text = writer.recorder(api_in(writer, folder)));
            text
        };
        let types = |text: &str, of: &str| {
            let at = text.find(&format!("\nimpl {of} for Recorder {{")).unwrap_or_else(|| panic!("no {of}"));
            text[at..].lines().skip(2).map_while(|line| line.trim().strip_prefix("type ")).map(|line| line.trim_end_matches(';').to_string()).collect::<Vec<_>>()
        };
        let graphics = "directx_graphics_infrastructure::DirectXGraphicsInfrastructure";
        let (own, extended, twelve) = (recorder("directx-graphics-infrastructure"), recorder("direct3d-11"), recorder("direct3d-12"));
        let kinds = ["CommandAllocator", "CommandQueue", "DescriptorHeap", "Device", "Fence", "GraphicsCommandList", "PipelineState", "QueryHeap", "Resource", "RootSignature"];
        assert_eq!(std::collections::BTreeSet::from_iter(types(&twelve, "direct3d_12::Direct3D12")), kinds.map(|kind| format!("{kind} = Recorded{kind}<Self>")).into_iter().chain(["Mapped = RecordedBytes".to_string()]).collect());
        assert!(types(&own, graphics).contains(&"Buffer = RecordedSurface<Self>".to_string()) && own.contains("    fn made_buffer() -> Option<RecordedSurface<Self>> {\n        answering_bound().then(RecordedSurface::new)\n    }\n"), "{own}");
        let of_graphics = types(&extended, graphics);
        assert!(of_graphics.contains(&"Buffer = RecordedTexture2D<Self>".to_string()) && extended.contains("    fn made_buffer() -> Option<RecordedTexture2D<Self>> {\n        answering_bound().then(RecordedTexture2D::new)\n    }\n"), "{of_graphics:?}");
        assert!(of_graphics.iter().filter(|ty| !ty.starts_with("Buffer ")).all(|ty| ty.contains(" = directx_graphics_infrastructure_recorder::Recorded")), "{of_graphics:?}");
        assert_eq!(of_graphics.len(), types(&own, graphics).len());
    }

    /// Checks the recorder's name for a kind's object, from its own crate and from another's.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_recorded_object_is_named_by_its_own_recorder() {
        writing("direct3d-12", |writer| {
            let fence = writer.g.kind_named("ID3D12Fence").expect("a kind");
            assert_eq!(["direct3d-12", "direct3d-11"].map(|from| writer.recorded_type(fence, api_in(writer, from))), ["RecordedFence", "direct3d_12_recorder::RecordedFence"]);
            let shown = |result: &str, fallback: &str| fallback_text(writer, result, fallback);
            assert_eq!([shown("Result<(), HResult>", "Err(E_NOTIMPL)"), shown("Option<u32>", rust_types::NONE_TEXT)], [Some("Err(HResult(-2147467263))".to_string()), Some(rust_types::NONE_TEXT.to_string())]);
        });
        assert_eq!(recorder_alias("direct3d-12"), "direct3d_12_recorder");
        assert_eq!([true, false].map(|hostile| Writer::bound_made(hostile, "Surface")), [rust_types::NONE_TEXT, "answering_bound().then(RecordedSurface::new)"]);
    }

    /// Checks what is logged of the caller's bytes: how many there are; and what a Map lends, one page of 64 KiB in rows of 4 KiB.
    #[test]
    fn the_callers_bytes_are_logged_by_how_many_they_are() {
        assert_eq!(["&impl VolatileBytes", "Option<&impl VolatileBytes>", rust_types::U32].map(|ty| lent_shown("data", ty)), [Some("byte_count(&data)".to_string()), Some("data.as_ref().map(|held| byte_count(held))".to_string()), None]);
        assert_eq!(MAPPED, (65_536, 4_096, 65_536));
    }
}

#[cfg(test)]
mod known_answer_tests {
    use windows_metadata::Type;

    use super::super::hostile::Shapes;
    use super::super::{Glued, Part, ValueForm, generation_with, with_writer_of_no_api};
    use super::Answer;
    use crate::metadata::{Method, Param};

    fn u32_value() -> Part {
        Part::Value { c: crate::rust_types::U32.to_string(), rust: crate::rust_types::U32.to_string(), form: ValueForm::Same }
    }

    /// Returns a value out (one `u32`).
    fn value_out() -> Part {
        Part::ValueOut { size: 4, element: Box::new(u32_value()) }
    }

    /// Returns a list out of `u32`s, counted by part `count`.
    fn values_out(count: usize) -> Part {
        Part::ValuesOut { count, element: Box::new(u32_value()), size: 4, by_pointer: false }
    }

    /// Returns a made-up method of a status whose parts are `parts`, with its made-up C parameters, one per part.
    fn made_up(parts: Vec<(&str, Part)>) -> (Method, Glued) {
        let params = parts.iter().map(|(name, _)| Param { name: name.to_string(), ty: Type::U32, is_in: false, is_out: true, is_optional: false, attributes: Vec::new() }).collect();
        let method = Method { name: "Get".to_string(), return_type: Type::I32, params, library: None, attributes: Vec::new() };
        let parts = parts.into_iter().map(|(name, part)| (name.to_string(), part)).collect();
        (method, Glued { parts, ranges: Vec::new(), status: true, returned: None, not_yet: None, returns_pointer: false })
    }

    /// Checks that a known answer of several parts draws its values in the order of the parts.
    ///
    /// A list's elements each draw, as known.rs documents (each number the next from 2 on): its line shows each part's own draws.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_known_answers_parts_show_the_values_drawn_in_order() {
        with_writer_of_no_api(|writer| {
            let (method, glued) = made_up(vec![("first", value_out()), ("second", value_out())]);
            let _ = writer.recorded_method_text(&method, Some(&glued), "get", &[], "Result<(u32, u32), HResult>", "A::Get", 0);
            let (method, glued) = made_up(vec![("count", Part::Count { c: crate::rust_types::U32.to_string() }), ("list", values_out(0)), ("last", value_out())]);
            let _ = writer.recorded_method_text(&method, Some(&glued), "list", &[], "Result<(Vec<u32>, u32), HResult>", "A::List", 0);
            let answers = writer.recorded_answers.borrow();
            assert_eq!(answers.get("A::Get"), Some(&Answer::Shown("Ok((2, 3))".to_string())));
            assert_eq!(answers.get("A::List"), Some(&Answer::Shown("Ok(([2, 3], 4))".to_string())));
        });
    }

    /// A made-up API whose one exception line answers `A::Get`'s `level` as one of a list (src/api.rs `OneOf`).
    const ONE_OF: crate::api::Api = crate::api::Api {
        exceptions: &[crate::api::Exception::OneOf { method: "A::Get", value: "level", list: "levels", default: &[1] }],
        ..crate::api::COMPONENT_OBJECT_MODEL
    };

    /// Checks that a value is one of a list only at the method and the value its line names.
    ///
    /// Another value of that method, and a value of the same name of another method, are known values (the first draw,
    /// 2).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn only_the_value_its_line_names_is_answered_as_one_of_a_list() {
        super::super::with_writer_of(&[&ONE_OF], |writer| {
            let (method, glued) = made_up(vec![("other", value_out())]);
            let _ = writer.recorded_method_text(&method, Some(&glued), "get", &[], "Result<u32, HResult>", "A::Get", 0);
            let (method, glued) = made_up(vec![("level", value_out())]);
            let _ = writer.recorded_method_text(&method, Some(&glued), "other", &[], "Result<u32, HResult>", "A::Other", 0);
            let answers = writer.recorded_answers.borrow();
            assert_eq!(answers.get("A::Get"), Some(&Answer::Shown("Ok(2)".to_string())));
            assert_eq!(answers.get("A::Other"), Some(&Answer::Shown("Ok(2)".to_string())));
        });
    }

    /// A made-up API whose one exception line makes `A::Get`'s answer a bound object.
    ///
    /// The object is `Buffer` (src/api.rs `BoundObject`).
    const BOUND: crate::api::Api = crate::api::Api {
        exceptions: &[crate::api::Exception::BoundObject { method: "A::Get", name: "Buffer", kind: "IUnknown" }],
        ..crate::api::COMPONENT_OBJECT_MODEL
    };

    /// Checks that a recorder's getter of a bound object answers the made object and notes no answer.
    ///
    /// The object is the one a test asked the API value for. With no answer noted, a held place of it fails generation
    /// (`bound_object_answer`).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_bound_objects_getter_answers_the_made_object_and_notes_nothing() {
        super::super::with_writer_of(&[&BOUND], |writer| {
            let (method, glued) = made_up(vec![("buffer", Part::BoundOut { name: "Buffer".to_string() })]);
            let text = writer.recorded_method_text(&method, Some(&glued), "get", &[], "Result<<Self::Api as A>::Buffer, HResult>", "A::Get", 0);
            assert!(text.contains("\n        A::made_buffer().ok_or(E_NOTIMPL)\n    }"), "{text}");
            assert_eq!(writer.recorded_answers.borrow().get("A::Get"), None);
        });
    }

    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_known_list_of_an_element_of_no_known_value_fails_generation() {
        let counts = [("A::Fixed", Part::Count { c: crate::rust_types::U32.to_string() }), ("A::Counted", u32_value())];
        for (place, count) in counts {
            with_writer_of_no_api(|writer| {
                *writer.shapes.borrow_mut() = Shapes::of_structures(&[("a::structures::Unlaid", &[("flag", crate::rust_types::BOOL)], true)]);
                let (method, glued) = made_up(vec![("count", count), ("list", values_out(0))]);
                let _ = writer.recorded_method_text(&method, Some(&glued), "get", &[], "Result<Vec<a::structures::Unlaid>, HResult>", place, 0);
                let failures = vec![format!("NO NAMED TEXT {place}"), format!("PANIC BODY recorder {place}: no known value of Vec<a::structures::Unlaid>")];
                assert_eq!(*writer.failures.borrow(), failures, "{place}");
                assert_eq!(generation_with(&writer.failures.borrow()), Err(format!("COMPLETE FAILED: 2 findings\n{}\n", failures.join("\n"))));
            });
        }
    }
}

#[cfg(test)]
mod made_value_failure_tests {
    use windows_metadata::Type;

    use super::super::{Coded, Glued, Part, with_writer_of_no_api};
    use crate::metadata::{Method, Param};

    /// A structure the recorder can make no value of: no crate of the set holds it.
    const UNKNOWN: &str = "a::structures::Unknown";

    fn unknown_structure() -> Coded {
        Coded { size: 4, mirror: "UnknownLayout".to_string(), ident: "unknown".to_string(), path: UNKNOWN.to_string(), texts: Vec::new(), fields: Vec::new(), addresses: Vec::new(), indirect: Vec::new(), selected: None }
    }

    fn method(params: &[&str]) -> Method {
        let params = params.iter().map(|name| Param { name: name.to_string(), ty: Type::U32, is_in: false, is_out: true, is_optional: false, attributes: Vec::new() }).collect();
        Method { name: "Get".to_string(), return_type: Type::Void, params, library: None, attributes: Vec::new() }
    }

    /// Checks that an array's element of a structure the recorder makes no value of fails generation, naming the structure.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_element_of_no_value_fails_generation() {
        with_writer_of_no_api(|writer| {
            assert_eq!(writer.element_value(&Part::StructIn { optional: false, coded: unknown_structure() }), crate::rust_types::DEFAULT_VALUE);
            assert_eq!(*writer.failures.borrow(), vec![format!("PANIC BODY recorder: no value of {UNKNOWN}")]);
        });
    }

    /// Checks that a method the glue carries not, answering a structure the recorder makes no value of, fails generation.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_unglued_answer_of_no_value_fails_generation() {
        with_writer_of_no_api(|writer| {
            let _ = writer.recorded_method_text(&method(&[]), None, "get", &[], UNKNOWN, "A::Get", 0);
            assert_eq!(*writer.failures.borrow(), vec!["NO NAMED TEXT A::Get".to_string(), format!("PANIC BODY recorder A::Get: no value of {UNKNOWN}")]);
        });
    }

    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_hostile_structure_out_of_no_value_fails_generation() {
        with_writer_of_no_api(|writer| {
            writer.hostile.set(true);
            let parts = vec![("desc".to_string(), Part::StructOut { coded: unknown_structure() })];
            let glued = Glued { parts, ranges: Vec::new(), status: false, returned: None, not_yet: None, returns_pointer: false };
            let _ = writer.recorded_method_text(&method(&["desc"]), Some(&glued), "get", &[], UNKNOWN, "A::Get", 0);
            assert_eq!(*writer.failures.borrow(), vec!["NO NAMED TEXT A::Get".to_string(), format!("PANIC BODY recorder A::Get: no structure or bound object of {UNKNOWN}")]);
        });
    }
}

#[cfg(test)]
mod made_value_guard_tests {
    use super::super::with_writer_of_no_api;

    /// Checks that the recorder makes a value of a type of no structure only where it has a default of its own.
    ///
    /// It makes none of a structure, an associated type (`A as T`) or a qualified path (`<T>::Kind`).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn the_recorder_makes_no_value_of_a_structure_or_an_associated_type_it_does_not_know() {
        with_writer_of_no_api(|writer| {
            assert_eq!(writer.made_value(crate::rust_types::U32).as_deref(), Some(crate::rust_types::DEFAULT_VALUE));
            assert_eq!(writer.made_value("a::structures::Unknown"), None);
            assert_eq!(writer.made_value("Self::Api as A"), None);
            assert_eq!(writer.made_value("<T>::Buffer"), None);
        });
    }

    /// Checks that a tuple the recorder makes, and the text its answer shows, hold each part whole.
    ///
    /// A comma inside a part's brackets parts nothing.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_tuple_made_holds_each_whole_part() {
        with_writer_of_no_api(|writer| {
            assert_eq!(writer.made_value("(Option<Pair<u8, u16>>, Vec<u32>)").as_deref(), Some("(None, Vec::new())"));
            assert_eq!(writer.made_text("(Option<Pair<u8, u16>>, Vec<u32>)").as_deref(), Some("(None, [])"));
        });
    }
}
