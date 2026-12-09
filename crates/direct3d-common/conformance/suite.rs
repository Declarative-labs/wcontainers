//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The conformance suite of direct3d-common, written against the traits alone (src/glue_hostile.rs): an object of every kind
//! the implementation makes, every method of every kind and every export called on them, each answer checked as the
//! interface promises.

#![allow(
    unused_variables,
    unused_imports,
    dead_code,
    unreachable_code,
    clippy::let_unit_value,
    clippy::unit_arg,
    clippy::redundant_closure_call,
    clippy::too_many_lines,
    clippy::unnecessary_lazy_evaluations,
    clippy::option_map_unit_fn,
    clippy::bool_assert_comparison,
    clippy::eq_op,
    clippy::format_in_format_args,
    clippy::to_string_in_format_args,
    reason = "generated: every call has the same shape"
)]

use wcontainers_component_object_model as component_object_model;
use wcontainers_direct3d_common as direct3d_common;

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
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(make))
        .ok()
        .flatten()
}

/// The caller's bytes: a buffer of ours, read and written in full.
#[derive(Debug, Default)]
struct SuiteBytes(std::sync::Mutex<Vec<u8>>);

/// How many bytes the suite lends where a method writes bytes of the caller's.
const LENT_BYTES: usize = 256;

fn bytes() -> SuiteBytes {
    SuiteBytes(std::sync::Mutex::new(vec![0; LENT_BYTES]))
}

impl wcontainers_volatile_bytes::VolatileBytes for SuiteBytes {
    fn len(&self) -> u64 {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len() as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> [u8; LENGTH] {
        let mut bytes = [u8::MIN; LENGTH];
        wcontainers_volatile_bytes::VolatileBytes::read_at(self, offset, &mut bytes);
        bytes
    }

    /// A read past the end, which the owner's requirement rules out, takes only the bytes inside.
    fn read_at(&self, offset: u64, into: &mut [u8]) {
        let held = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let from = usize::try_from(offset)
            .ok()
            .and_then(|offset| held.get(offset..))
            .unwrap_or_default();
        let count = into.len().min(from.len());
        into[..count].copy_from_slice(&from[..count]);
    }
}

/// A write or a copy past the end keeps only the bytes that land inside.
impl wcontainers_volatile_bytes::VolatileBytesMut for SuiteBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) {
        wcontainers_volatile_bytes::VolatileBytesMut::write_at(self, offset, &bytes);
    }

    fn write_at(&mut self, offset: u64, bytes: &[u8]) {
        let mut held = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let to = usize::try_from(offset)
            .ok()
            .and_then(|offset| held.get_mut(offset..))
            .unwrap_or_default();
        let count = bytes.len().min(to.len());
        to[..count].copy_from_slice(&bytes[..count]);
    }

    fn copy_from(&mut self, offset: u64, source: &Self, source_offset: u64, length: usize) {
        let moved: Vec<u8> = source
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .skip(usize::try_from(source_offset).unwrap_or(usize::MAX))
            .take(length)
            .copied()
            .collect();
        wcontainers_volatile_bytes::VolatileBytesMut::write_at(self, offset, &moved);
    }
}

/// A method's failure is negative, as every HRESULT failure is.
fn failure_is_negative<T>(answer: Result<T, component_object_model::structures::HResult>) -> bool {
    if let Err(failure) = answer {
        assert!(
            failure.0 < 0,
            "a failure answered as {:#x}, which reads as success",
            failure.0
        );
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

/// The method of a call's label (`Interface::Method on Kind`), or the export a label names alone.
fn place_of(label: &str) -> &str {
    label.split(" on ").next().unwrap_or(label)
}

/// What each method both glues carry to the implementation answered, in the order called: the place and the answer's
/// every field (`Debug`), an object in it named only as one (its identity is no value); and the caller's bytes after a
/// method that writes them. The same drive made on an implementation directly and through both glues must give the same.
/// Apart, every call's answer, compared or not, under its place and kind (`every_answer_of`).
//
// The last three fields: every call the implementation logged as another method's (`Answers::misplaced_since`), how many
// calls of the method its log of calls held before the call, and every call that check held.
#[derive(Debug, Default)]
struct Answers(
    std::sync::Mutex<Vec<String>>,
    Option<Received>,
    std::sync::atomic::AtomicUsize,
    std::sync::Mutex<Vec<(String, u64)>>,
    std::sync::Mutex<Vec<String>>,
    std::sync::Mutex<Vec<(String, String)>>,
    std::sync::atomic::AtomicUsize,
    std::sync::Mutex<Vec<String>>,
);

/// The implementation's own logs, read by the drive: of the arguments it received, and of its calls by place.
///
/// How many arguments' lines so far, and those after the first n; and, where the implementation keeps one, its log of
/// calls of a place (`Interface::Method`, or an export).
type Received = (
    fn() -> usize,
    fn(usize) -> Vec<String>,
    Option<fn(&str) -> Vec<String>>,
);

impl Answers {
    fn with_received(received: Received) -> Answers {
        Answers(
            std::sync::Mutex::default(),
            Some(received),
            std::sync::atomic::AtomicUsize::new(0),
            std::sync::Mutex::default(),
            std::sync::Mutex::default(),
            std::sync::Mutex::default(),
            std::sync::atomic::AtomicUsize::new(0),
            std::sync::Mutex::default(),
        )
    }

    /// Marks where the implementation's logs stand before the drive's call labeled `label`.
    ///
    /// A label is `Interface::Method on Kind`, or the export.
    fn start_call(&self, label: &str) {
        self.start();
        if let Some((_, _, Some(calls))) = self.1 {
            self.6.store(
                calls(place_of(label)).len(),
                std::sync::atomic::Ordering::SeqCst,
            );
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
        if received.is_empty() {
            return;
        }
        self.7
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(label.to_string());
        let place = place_of(label);
        let own = received
            .iter()
            .any(|line| line.starts_with(place) && line[place.len()..].starts_with('('));
        let logged = calls(place).len() > self.6.load(std::sync::atomic::Ordering::SeqCst);
        if !own || !logged {
            self.5.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push((label.to_string(), format!("received {received:?}, of its own place {own}, a new call of it logged {logged}")));
        }
    }

    fn misplaced(&self) -> Vec<(String, String)> {
        self.5
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Returns the label of every call `misplaced_since` held.
    fn held(&self) -> Vec<String> {
        self.7
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Notes a call's answer among every call's (`every_answer_of`).
    fn every(&self, line: String) {
        self.4
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(line);
    }

    /// How many of every call's answers are noted.
    fn every_len(&self) -> usize {
        self.4
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }

    /// Notes among every call's answers a call that panicked, or that noted none since `noted` (skipped for want of an
    /// object: the implementation makes none of an argument's kind).
    fn every_not_called_since(&self, noted: usize, place: &str, panicked: bool) {
        if panicked {
            self.every(format!("{place}: panicked"));
        } else if self.every_len() == noted {
            self.every(format!("{place}: not called, for want of an object"));
        }
        self.misplaced_since(place);
    }

    fn every_lines(self) -> Vec<String> {
        self.4
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Marks where the implementation's log of arguments stands before a compared call.
    fn start(&self) {
        if let Some((logged, _, _)) = self.1 {
            self.2.store(logged(), std::sync::atomic::Ordering::SeqCst);
        }
    }

    fn push(&self, line: String) {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(line);
    }

    /// The caller's bytes after the method.
    fn bytes(&self, place: &str, bytes: &SuiteBytes) {
        let held = bytes
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        self.push(format!("{place} wrote {held:?}"));
    }

    fn len(&self) -> usize {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }

    /// Notes a call that noted nothing since `noted` answers (skipped for want of an object, or panicked).
    fn not_called_since(&self, noted: usize, place: &str) {
        if self.len() == noted {
            self.push(format!("{place}: not called, or panicked"));
        }
        // What the implementation received during the call, every argument.
        if let Some((_, since, _)) = self.1 {
            // The same call asked again (a list's length, then the list) is one call received.
            let mut received: Vec<String> = since(self.2.load(std::sync::atomic::Ordering::SeqCst))
                .iter()
                .map(|line| self.numbered(line))
                .collect();
            received.dedup();
            self.push(format!("{place}: the implementation received {received:?}"));
        }
    }

    /// The line with each object the implementation logged (`#`, its kind, `@`, its identity) as its kind and the order in
    /// which this drive first met it among the objects of that kind: the same drive passes the same objects in the same
    /// order, directly and through both glues (an object one glue hands out by an interface id is the object it is of,
    /// so that only the order within a kind is compared).
    fn numbered(&self, line: &str) -> String {
        let mut met = self
            .3
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut out = String::new();
        let mut rest = line;
        while let Some(at) = rest.find('#') {
            out.push_str(&rest[..=at]);
            rest = &rest[at + 1..];
            let Some((kind, after)) = rest.split_once('@') else {
                continue;
            };
            let digits = after.len() - after.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            let Ok(identity) = after[..digits].parse::<u64>() else {
                continue;
            };
            let of_kind: Vec<u64> = met
                .iter()
                .filter(|(seen, _)| seen == kind)
                .map(|(_, id)| *id)
                .collect();
            let order = of_kind
                .iter()
                .position(|seen| *seen == identity)
                .unwrap_or_else(|| {
                    met.push((kind.to_string(), identity));
                    of_kind.len()
                });
            out.push_str(kind);
            out.push('@');
            out.push_str(&order.to_string());
            rest = &after[digits..];
        }
        out.push_str(rest);
        out
    }

    fn lines(self) -> Vec<String> {
        self.0
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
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

/// One object of each kind the suite made, by kind (`k`), and a second of each kind a creation makes (`s`), so that a
/// glue passing one object of a kind for another is seen.
struct Objects<A: direct3d_common::Direct3DCommon> {
    api: A,
    k0: Option<<A as direct3d_common::Direct3DCommon>::Blob>,
    s0: Option<<A as direct3d_common::Direct3DCommon>::Blob>,
    k1: Option<<A as direct3d_common::Direct3DCommon>::DestructionNotifier>,
    s1: Option<<A as direct3d_common::Direct3DCommon>::DestructionNotifier>,
}

impl<A: direct3d_common::Direct3DCommon> Objects<A> {
    fn new(api: A) -> Objects<A> {
        Objects {
            api,
            k0: None,
            s0: None,
            k1: None,
            s1: None,
        }
    }

    fn kinds_held(&self) -> usize {
        [self.k0.is_some(), self.k1.is_some()]
            .iter()
            .filter(|held| **held)
            .count()
    }
}

/// Makes an object of every kind it can, by every method that hands one out, in rounds until none is new: first by
/// the methods that hand out an object of their own kind, then by those too that hand out an interface by id.
fn make_all<A: direct3d_common::Direct3DCommon>(o: &mut Objects<A>) -> usize {
    for by_id in [false, true] {
        for _ in 0..6 {
            let before = o.kinds_held();
            if o.kinds_held() == before {
                break;
            }
        }
    }
    o.kinds_held()
}

/// Calls every method on every object held, and the exports, each answer checked, and notes in `answers` what each
/// method both glues carry to the implementation answered.
fn drive<A: direct3d_common::Direct3DCommon>(o: &Objects<A>, answers: &Answers) -> Driven {
    let mut driven = Driven::default();
    // ID3DBlob::GetBufferPointer on direct3d_common::Blob
    {
        let call_label = format!(
            "{} on {}",
            direct3d_common::names::ID3D_BLOB_GET_BUFFER_POINTER,
            direct3d_common::names::BLOB_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k0.as_ref() else {
                return false;
            };
            answered({
                let answer = direct3d_common::Blob::get_buffer_pointer(this);
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3DBlob::GetBufferSize on direct3d_common::Blob
    {
        let call_label = format!(
            "{} on {}",
            direct3d_common::names::ID3D_BLOB_GET_BUFFER_SIZE,
            direct3d_common::names::BLOB_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k0.as_ref() else {
                return false;
            };
            answered({
                let answer = {
                    let answer = direct3d_common::Blob::get_buffer_size(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    direct3d_common::names::ID3D_BLOB_GET_BUFFER_SIZE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3DDestructionNotifier::RegisterDestructionCallback on direct3d_common::DestructionNotifier
    {
        let call_label = format!(
            "{} on {}",
            direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_REGISTER_DESTRUCTION_CALLBACK,
            direct3d_common::names::DESTRUCTION_NOTIFIER_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k1.as_ref() else {
                return false;
            };
            let mut lying = bytes();
            failure_is_negative({
                let answer = direct3d_common::DestructionNotifier::register_destruction_callback(
                    this,
                    drawn.draw::<usize>(),
                    &mut lying,
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3DDestructionNotifier::UnregisterDestructionCallback on direct3d_common::DestructionNotifier
    {
        let call_label = format!(
            "{} on {}",
            direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_UNREGISTER_DESTRUCTION_CALLBACK,
            direct3d_common::names::DESTRUCTION_NOTIFIER_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k1.as_ref() else { return false; };
        failure_is_negative({ let answer = { let answer = direct3d_common::DestructionNotifier::unregister_destruction_callback(this, drawn.draw::<u32>()); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_UNREGISTER_DESTRUCTION_CALLBACK, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    driven
}

/// The limit drive: every method both glues carry whose arrays a glue limits by a count (src/glue.rs `count_limit`), on
/// the objects held, each such count's arrays (or the count itself, of arrays out) at the limit, or one past it (`past`);
/// notes in `answers` what each call answered and what the implementation received.
fn drive_limits<A: direct3d_common::Direct3DCommon>(
    o: &Objects<A>,
    answers: &Answers,
    past: bool,
    lists: fn(Option<u32>),
) -> Driven {
    Driven::default()
}

/// The limit drive's calls, in its order: the method and what is limited (its label is the two, `limit_label`), and
/// the answer the call gives when a glue refuses it (none where the suite notes no answer), and whether the implementation
/// is asked how many first (a count by pointer: one past the limit it is asked that, and no more).
const LIMITS: [(&str, &str, Option<&str>, bool); 0] = [];

/// The label a call of the limit drive notes what the implementation received under: its method, then what is limited.
fn limit_label(place: &str, what: &str) -> String {
    format!("{place} {what}")
}

/// The counts a glue limits that the limit drive does not reach: each by its method, then what is limited and why (the C
/// caller's limit sweep reaches the serving glue's).
pub const LIMITS_NOT_DRIVEN: [(&str, &str); 0] = [];

/// The calling glue's limit drive (`drive_limits`) on `api`, each count at its limit or one past it (`past`): what each call
/// answered and what the implementation received, in the order called.
pub fn limits_received_of<A: direct3d_common::Direct3DCommon>(
    api: A,
    past: bool,
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
    lists: fn(Option<u32>),
) -> Vec<String> {
    let mut o = Objects::new(api);
    make_all(&mut o);
    let answers = Answers::with_received((logged, since, None));
    let driven = drive_limits(&o, &answers, past, lists);
    assert_eq!(driven.panicked, 0, "a call of the limit drive panicked");
    answers.lines()
}

/// Every array a glue limits by a count, through both glues (`api` gives `reference` served and called through both glues):
/// at the limit each call reaches the implementation, and every answer and every element the implementation received is
/// what the same call made directly gives (no method src/api.rs `SUITE_DIFFERENT` names has a count a glue limits); one
/// past the limit the implementation receives nothing and the call answers as a glue's refusal does.
pub fn every_limit_holds_through_both_glues<
    A: direct3d_common::Direct3DCommon,
    R: direct3d_common::Direct3DCommon,
>(
    api: impl Fn() -> A,
    reference: impl Fn() -> R,
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
    lists: fn(Option<u32>),
) {
    let report = limit_report(&api, reference(), logged, since, lists);
    println!(
        "LIMITS direct3d-common: {} counts a glue limits driven through both glues ({} lines), {} not driven, {} of objects the suite cannot make; differing at the limit {}, never reaching the implementation at it {}, wrong one past it {}",
        LIMITS.len(),
        report.lengths.0,
        LIMITS_NOT_DRIVEN.len(),
        report.not_made.len(),
        report.differing.len(),
        report.unreached.len(),
        report.wrong_past.len()
    );
    for line in report.differing.iter().chain(&report.wrong_past) {
        println!("LIMIT DIFFERS {line}");
    }
    for label in &report.unreached {
        println!("LIMIT UNREACHED {label}");
    }
    for label in &report.not_made {
        println!("LIMIT NOT MADE {label}");
    }
    assert_eq!(
        report.not_made,
        Vec::<String>::new(),
        "a call of the limit drive was not made, for want of an object"
    );
    assert_eq!(
        report.lengths.0, report.lengths.1,
        "through both glues, a different number of lines"
    );
    assert_eq!(
        report.differing,
        Vec::<String>::new(),
        "at the limit, an answer or an argument differs through both glues"
    );
    assert_eq!(
        report.unreached,
        Vec::<String>::new(),
        "at the limit, a call never reached the implementation"
    );
    assert_eq!(
        report.wrong_past,
        Vec::<String>::new(),
        "one past the limit, a call reached the implementation or answered otherwise"
    );
    // (An API whose suite drives no limit has no comparison to check.)
    if !LIMITS.is_empty() {
        a_changed_argument_at_the_limit_is_reported(&api, &reference, logged, since, lists);
    }
}

/// What the limit drive's comparison found (`limit_report`): every list is empty when the glues hold every limit.
#[derive(Debug, Default)]
struct LimitReport {
    /// How many lines the drive noted through both glues, then directly.
    lengths: (usize, usize),
    /// Each line through both glues that differs from the same line directly, by its place in the drive, with both.
    differing: Vec<String>,
    /// The label of each line in `differing` (`limit_label`), in the same order.
    differing_labels: Vec<String>,
    /// The label of each call the drive could not make, for want of an object.
    not_made: Vec<String>,
    /// The label of each call made at the limit that never reached the implementation through both glues.
    unreached: Vec<String>,
    /// Each call one past the limit that reached the implementation or answered otherwise than a glue's refusal.
    wrong_past: Vec<String>,
}

/// Returns the label a line of what the implementation received notes a call under: the text before what it received.
fn limit_line_label(line: &str) -> &str {
    line.split(": the implementation received ")
        .next()
        .unwrap_or(line)
}

/// Returns the label of every call of the limit drive, in its order (`LIMITS`).
fn limit_labels() -> Vec<String> {
    LIMITS
        .iter()
        .map(|(place, what, _, _)| limit_label(place, what))
        .collect()
}

/// Runs the limit drive on `reference` directly, then through both glues (`api`), and reports how the lines differ.
///
/// The drive through both glues runs at each limit and one past it; `every_limit_holds_through_both_glues` asserts that the
/// report finds nothing.
fn limit_report<A: direct3d_common::Direct3DCommon, R: direct3d_common::Direct3DCommon>(
    api: impl Fn() -> A,
    reference: R,
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
    lists: fn(Option<u32>),
) -> LimitReport {
    let wanted = limits_received_of(reference, false, logged, since, lists);
    let got = limits_received_of(api(), false, logged, since, lists);
    let past = limits_received_of(api(), true, logged, since, lists);
    let mut report = LimitReport {
        lengths: (got.len(), wanted.len()),
        ..LimitReport::default()
    };
    for (at, (got_line, wanted_line)) in got.iter().zip(&wanted).enumerate() {
        if got_line != wanted_line {
            report.differing.push(format!(
                "{at}: through both glues {}, directly {}",
                got_line.chars().take(300).collect::<String>(),
                wanted_line.chars().take(300).collect::<String>()
            ));
            report
                .differing_labels
                .push(limit_line_label(got_line).to_string());
        }
    }
    // Every call is made, at the limit and one past it (`every_limit_holds_through_both_glues` asserts that none is not).
    report.not_made = limit_labels()
        .into_iter()
        .filter(|label| wanted.contains(&format!("{label}: not called, or panicked")))
        .collect();
    report.unreached = LIMITS
        .iter()
        .filter(|(place, what, _, _)| {
            let label = limit_label(place, what);
            !got.iter().any(|line| {
                line.starts_with(&format!("{label}: the implementation received [\"{place}("))
            })
        })
        .map(|(place, what, _, _)| limit_label(place, what))
        .collect();
    // Each call's own lines: what the implementation received under its label, and its answer the line before it.
    for (place, what, answer, asked_first) in &LIMITS {
        let label = limit_label(place, what);
        let Some(at) = past
            .iter()
            .position(|line| line.starts_with(&format!("{label}: the implementation received ")))
        else {
            report.wrong_past.push(format!("{label}: not driven"));
            continue;
        };
        if !asked_first && past[at] != format!("{label}: the implementation received []") {
            report
                .wrong_past
                .push(format!("{label}: the implementation received something"));
        }
        // (The caller's bytes the call wrote are noted between its answer and what the implementation received.)
        let mut answered_at = at;
        while answered_at > 0 && past[answered_at - 1].starts_with(&format!("{place} wrote ")) {
            answered_at -= 1;
        }
        if let Some(answer) = answer
            && (answered_at == 0 || past[answered_at - 1] != format!("{place} -> {answer}"))
        {
            report.wrong_past.push(format!(
                "{label}: answered {}, not {answer}",
                past[answered_at.saturating_sub(1)]
                    .chars()
                    .take(200)
                    .collect::<String>()
            ));
        }
    }
    report
}

/// What `changed_since` does to what the implementation received.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    /// Nothing.
    Unchanged,
    /// The last digit of each line's arguments the next character, so that the line keeps its length (a line of no such
    /// digit gains `NO_PLACE`).
    DigitChanged,
    /// `NO_PLACE` added at the end of each line, so that the line is longer.
    CharacterAdded,
    /// Each line's place replaced by `NO_PLACE`.
    PlaceRenamed,
    /// A line of `NO_PLACE` added, even to none.
    LineAdded,
}

/// The place `Change` writes: no method's.
const NO_PLACE: &str = "NoInterface::NoMethod";

/// How `changed_since` changes the lines it reads now.
static CHANGE: std::sync::Mutex<Change> = std::sync::Mutex::new(Change::Unchanged);

/// Sets how `changed_since` changes the lines it reads from now on.
fn change_to(change: Change) {
    *CHANGE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = change;
}

/// The implementation's own log of arguments, which `changed_since` and `renamed_since` read.
static UNCHANGED_SINCE: std::sync::Mutex<Option<fn(usize) -> Vec<String>>> =
    std::sync::Mutex::new(None);

/// Returns where the last digit of `line`'s arguments is that is no object's identity (`#Kind@identity`), and the digit.
///
/// The arguments follow the place's opening bracket. The drive numbers identities by the order it meets them, so a changed
/// identity would read the same.
fn last_value_digit(line: &str) -> Option<(usize, char)> {
    let mut found = None;
    let mut in_identity = false;
    let arguments = line.find('(')?;
    for (at, character) in line.char_indices().skip_while(|(at, _)| *at <= arguments) {
        if !character.is_ascii_digit() {
            in_identity = character == '@';
        } else if !in_identity {
            found = Some((at, character));
        }
    }
    found
}

/// Returns `line` with its place replaced by `NO_PLACE`.
fn renamed(line: String) -> String {
    match line.split_once('(') {
        Some((_, arguments)) => format!("{NO_PLACE}({arguments}"),
        None => line,
    }
}

/// Returns the implementation's log of arguments after the first `from`, changed as `CHANGE` says.
///
/// It is what the implementation would have received from a glue that passed an argument otherwise.
fn changed_since(from: usize) -> Vec<String> {
    let since = *UNCHANGED_SINCE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut lines = since.map(|since| since(from)).unwrap_or_default();
    let change = *CHANGE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match change {
        Change::Unchanged => {}
        Change::LineAdded => lines.push(format!("{NO_PLACE}()")),
        Change::PlaceRenamed => lines = lines.into_iter().map(renamed).collect(),
        Change::CharacterAdded => lines.iter_mut().for_each(|line| line.push_str(NO_PLACE)),
        Change::DigitChanged => {
            for line in &mut lines {
                // The digit's next character (nine's is a colon): the line keeps its length. A line of no digit among its
                // arguments is changed as it can be: longer.
                match last_value_digit(line).and_then(|(at, digit)| {
                    char::from_u32(u32::from(digit) + 1).map(|next| (at, digit, next))
                }) {
                    Some((at, digit, next)) => {
                        line.replace_range(at..at + digit.len_utf8(), &next.to_string())
                    }
                    None => line.push_str(NO_PLACE),
                }
            }
        }
    }
    lines
}

/// Checks that the limit comparison reports each change of what the implementation received through both glues.
///
/// Every line changed at the limit (a digit, then a character added) makes every call differ and nothing else; every
/// line under no method's place also leaves every call unreached; a line added one past the limit makes every call not
/// asked how many first reach the implementation.
fn a_changed_argument_at_the_limit_is_reported<
    A: direct3d_common::Direct3DCommon,
    R: direct3d_common::Direct3DCommon,
>(
    api: impl Fn() -> A,
    reference: impl Fn() -> R,
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
    lists: fn(Option<u32>),
) {
    *UNCHANGED_SINCE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(since);
    let every = limit_labels();
    let unasked: Vec<String> = LIMITS
        .iter()
        .filter(|(_, _, _, asked_first)| !asked_first)
        .map(|(place, what, _, _)| {
            format!(
                "{}: the implementation received something",
                limit_label(place, what)
            )
        })
        .collect();
    let none = Vec::<String>::new();
    // Each case: the change at the limit, the change one past it, and the labels differing, unreached and wrong past it.
    let cases = [
        (
            Change::DigitChanged,
            Change::Unchanged,
            &every,
            &none,
            &none,
        ),
        (
            Change::CharacterAdded,
            Change::Unchanged,
            &every,
            &none,
            &none,
        ),
        (
            Change::PlaceRenamed,
            Change::Unchanged,
            &every,
            &every,
            &none,
        ),
        (Change::Unchanged, Change::LineAdded, &none, &none, &unasked),
    ];
    for (at_limit, one_past, differing, unreached, wrong_past) in cases {
        change_to(Change::Unchanged);
        let runs = std::sync::atomic::AtomicBool::new(false);
        let report = limit_report(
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
        println!(
            "LIMIT CHANGE {at_limit:?} then {one_past:?}: {} calls, {} differing, {} unreached, {} wrong past the limit",
            every.len(),
            report.differing_labels.len(),
            report.unreached.len(),
            report.wrong_past.len()
        );
        assert!(!every.is_empty(), "the limit drive makes no call");
        assert_eq!(
            report.not_made, none,
            "a call of the limit drive was not made"
        );
        assert_eq!(
            &report.differing_labels, differing,
            "changed {at_limit:?} at the limit, the calls reported differing"
        );
        assert_eq!(
            &report.unreached, unreached,
            "changed {at_limit:?} at the limit, the calls reported unreached"
        );
        assert_eq!(
            &report.wrong_past, wrong_past,
            "changed {one_past:?} past the limit, the calls reported wrong"
        );
    }
    *UNCHANGED_SINCE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

/// Returns the implementation's log of arguments after the first `from`, each line's place replaced by `NO_PLACE`.
fn renamed_since(from: usize) -> Vec<String> {
    let since = *UNCHANGED_SINCE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    since
        .map(|since| since(from))
        .unwrap_or_default()
        .into_iter()
        .map(renamed)
        .collect()
}

/// Asserts that no call is misplaced: each was logged under its own method (`Answers::misplaced_since`).
fn assert_placed(misplaced: &[(String, String)]) {
    assert_eq!(
        misplaced,
        &[] as &[(String, String)],
        "directly, a call was logged under another method than its own"
    );
}

/// Returns one call of a place, whatever was called: a log of calls in which no call is ever new.
fn the_same_calls(place: &str) -> Vec<String> {
    vec![format!("{place}()")]
}

/// Checks that the drive reports misplaced every call the implementation logs as another method's.
///
/// With every line of the log of arguments under no method's place, and then with no call ever new in the log of calls,
/// every call the check holds is reported, and the check holds at least one.
fn a_misplaced_call_is_reported<R: direct3d_common::Direct3DCommon>(
    reference: impl Fn() -> R,
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
    calls: fn(&str) -> Vec<String>,
) {
    *UNCHANGED_SINCE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(since);
    let renamed_log: Received = (logged, renamed_since, Some(calls));
    let uncalled: Received = (logged, since, Some(the_same_calls));
    for (what, received) in [
        ("arguments logged as another's", renamed_log),
        ("no new call logged", uncalled),
    ] {
        let (_, misplaced, held) = drive_received(reference(), received);
        let reported: Vec<String> = misplaced.iter().map(|(label, _)| label.clone()).collect();
        println!(
            "MISPLACED CHECK, {what}: {} calls held, {} reported",
            held.len(),
            reported.len()
        );
        assert!(!held.is_empty(), "the check held no call");
        assert_eq!(
            reported, held,
            "with {what}, the calls reported misplaced are not every call held"
        );
        assert!(
            std::panic::catch_unwind(|| assert_placed(&misplaced)).is_err(),
            "with {what}, no call is refused as misplaced"
        );
    }
    *UNCHANGED_SINCE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}
/// The number of counts a glue limits, of methods the suite calls, that its limit drive drives.
pub const LIMITS_DRIVEN: usize = 0;

/// The number of methods and exports the suite calls where it holds the objects and can make the arguments.
const CALLS: usize = 4;

/// The number of answers the suite notes and compares: each answer of a method both glues carry to the
/// implementation, and the caller's bytes after each such method that writes them.
const COMPARED: usize = 6;

/// Makes an object of every kind the implementation makes and calls every method of every kind and every export on
/// them: no method panics, a failure is negative, an object handed out equals its clone.
pub fn every_method_answers<A: direct3d_common::Direct3DCommon>(api: A) {
    let mut o = Objects::new(api);
    let kinds = make_all(&mut o);
    let driven = drive(&o, &Answers::default());
    println!(
        "SUITE direct3d-common: kinds made {kinds}, calls {CALLS}: called {}, skipped {}, panicked {}",
        driven.called, driven.skipped, driven.panicked
    );
    assert_eq!(driven.panicked, 0, "a method panicked");
    assert_eq!(
        driven.called + driven.skipped,
        CALLS,
        "a call was neither made nor skipped"
    );
}

/// Makes an object of every kind and drives every method as `every_method_answers` does, and returns what each
/// method both glues carry to the implementation answered, in the order called.
pub fn answers_of<A: direct3d_common::Direct3DCommon>(api: A) -> Vec<String> {
    let mut o = Objects::new(api);
    make_all(&mut o);
    let answers = Answers::default();
    drive(&o, &answers);
    answers.lines()
}

/// Makes an object of every kind and drives every method as `every_method_answers` does, and returns every call's
/// answer, compared or not, each under its method and the kind of object it was called on (`Interface::Method on Kind`, or
/// the export's name), in the order called; a call that panicked, or was skipped for want of an object, is noted as such.
pub fn every_answer_of<A: direct3d_common::Direct3DCommon>(api: A) -> Vec<String> {
    let mut o = Objects::new(api);
    make_all(&mut o);
    let answers = Answers::default();
    drive(&o, &answers);
    answers.every_lines()
}

/// Drives `api` and `reference` alike and compares every answer noted, field by field, in the order called: `api` is
/// `reference` served and called through both glues, so each answer must be what the implementation gave.
pub fn every_answer_equals_the_reference<
    A: direct3d_common::Direct3DCommon,
    R: direct3d_common::Direct3DCommon,
>(
    api: A,
    reference: R,
) {
    let got = answers_of(api);
    let wanted = answers_of(reference);
    println!(
        "ANSWERS direct3d-common: the reference answered {} of {COMPARED}, through both glues {}",
        wanted.len(),
        got.len()
    );
    let differing: Vec<String> = got
        .iter()
        .zip(&wanted)
        .enumerate()
        .filter(|(_, (got, wanted))| got != wanted)
        .map(|(at, (got, wanted))| {
            format!("answer {at}: through both glues {got}, the implementation {wanted}")
        })
        .collect();
    for line in &differing {
        println!("DIFFERS {line}");
    }
    assert_eq!(
        differing,
        Vec::<String>::new(),
        "answers differ through both glues"
    );
    assert_eq!(
        got.len(),
        wanted.len(),
        "through both glues, a different number of answers"
    );
    assert_eq!(
        wanted.len(),
        COMPARED,
        "the reference answered a different number of answers than the suite notes"
    );
}

/// As `answers_of`, with what the implementation received during each compared call after its answer (`logged` and
/// `since`: the implementation's own log of the arguments it received).
pub fn answers_received_of<A: direct3d_common::Direct3DCommon>(
    api: A,
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
) -> Vec<String> {
    drive_received(api, (logged, since, None)).0
}

/// Returns the drive's lines made with `received`, every call logged as another method's, and every call held.
///
/// The lines are what each compared call answered and what the implementation received; a call is held and found
/// misplaced as `Answers::misplaced_since` says.
fn drive_received<A: direct3d_common::Direct3DCommon>(
    api: A,
    received: Received,
) -> (Vec<String>, Vec<(String, String)>, Vec<String>) {
    let mut o = Objects::new(api);
    make_all(&mut o);
    let answers = Answers::with_received(received);
    drive(&o, &answers);
    let misplaced = answers.misplaced();
    let held = answers.held();
    (answers.lines(), misplaced, held)
}

/// As `every_answer_equals_the_reference`, and every argument the implementation received through both glues equals
/// what it received from the same call made directly: nothing the caller passed is dropped, zeroed or mixed up on the
/// way. A method whose call through both glues differs by design (a check of the glue's on an argument the suite
/// passes, an answer the glue gives from its own record, a bit a row clears) must be one of `refused` (src/api.rs
/// `SUITE_DIFFERENT`, each with the reason). A call the calling glue makes of its own for a method (`extra`: the method and
/// the line, src/api.rs `SUITE_EXTRA_CALLS`) is taken out of what the implementation received before the comparison.
//
// Made directly, every call is logged under its own method in both of the implementation's logs (`calls`: of calls).
pub fn every_answer_and_argument_equals_the_reference<
    A: direct3d_common::Direct3DCommon,
    R: direct3d_common::Direct3DCommon,
>(
    api: A,
    reference: impl Fn() -> R,
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
    calls: fn(&str) -> Vec<String>,
    refused: &[&str],
    extra: &[(&str, &str)],
) {
    let (wanted, misplaced, _) = drive_received(reference(), (logged, since, Some(calls)));
    let got = answers_received_of(api, logged, since);
    let mut differing = Vec::new();
    let mut accepted = Vec::new();
    for (at, (got_line, wanted_line)) in got.iter().zip(&wanted).enumerate() {
        if got_line == wanted_line {
            continue;
        }
        // The method's place: the text before " -> ", " wrote " or " on " (a line of a call not made, or of what the
        // implementation received, names the kind too).
        let place = got_line
            .split(" -> ")
            .next()
            .unwrap_or_default()
            .split(" wrote ")
            .next()
            .unwrap_or_default()
            .split(" on ")
            .next()
            .unwrap_or_default()
            .split(": ")
            .next()
            .unwrap_or_default()
            .to_string();
        let mut without_extra = got_line.clone();
        for (_, line) in extra.iter().filter(|(at, _)| *at == place) {
            for form in [
                format!(", \"{line}\""),
                format!("\"{line}\", "),
                format!("\"{line}\""),
            ] {
                without_extra = without_extra.replace(&form, "");
            }
        }
        if without_extra == *wanted_line {
            continue;
        }
        // Only what the implementation received may differ by design: every answer must be the implementation's.
        let received = got_line.contains(": the implementation received ");
        if received
            && (refused.contains(&place.as_str())
                || refused.iter().any(|entry| {
                    got_line.starts_with(entry) && got_line[entry.len()..].starts_with([' ', ':'])
                }))
        {
            accepted.push(place);
        } else {
            differing.push(format!(
                "{at}: through both glues {got_line}, directly {wanted_line}"
            ));
        }
    }
    accepted.dedup();
    println!(
        "ANSWERS AND ARGUMENTS direct3d-common: {} lines directly, {} through both glues; {} methods differing as src/api.rs SUITE_DIFFERENT states: {accepted:?}",
        wanted.len(),
        got.len(),
        accepted.len()
    );
    for line in &differing {
        println!("DIFFERS {line}");
    }
    for (label, logged) in &misplaced {
        println!("MISPLACED {label}: {logged}");
    }
    assert_eq!(
        differing,
        Vec::<String>::new(),
        "answers or arguments differ through both glues"
    );
    assert_eq!(
        got.len(),
        wanted.len(),
        "through both glues, a different number of answers"
    );
    assert_placed(&misplaced);
    a_misplaced_call_is_reported(reference, logged, since, calls);
}

/// Runs each suite function above as its own test on the value an implementation gives; given a reference, also
/// compares every answer of the value with the reference's.
#[macro_export]
macro_rules! tests {
    ($value:expr) => {
        #[test]
        fn every_method_answers() {
            $crate::every_method_answers($value);
        }
    };
    ($value:expr, $reference:expr) => {
        $crate::tests!($value);

        #[test]
        fn every_answer_equals_the_reference() {
            $crate::every_answer_equals_the_reference($value, $reference);
        }
    };
    ($value:expr, $reference:expr, $logged:expr, $since:expr, $calls:expr, $refused:expr, $extra:expr, $lists:expr) => {
        // One test, so that no other drive adds to the implementation's log of arguments while it is read.
        #[test]
        fn every_method_answers_and_every_answer_and_argument_equals_the_reference() {
            $crate::every_method_answers($value);
            $crate::every_answer_and_argument_equals_the_reference(
                $value,
                || $reference,
                $logged,
                $since,
                $calls,
                $refused,
                $extra,
            );
            $crate::every_limit_holds_through_both_glues(
                || $value,
                || $reference,
                $logged,
                $since,
                $lists,
            );
        }
    };
}

#[cfg(test)]
#[path = "bytes_tests.rs"]
mod bytes_tests;
