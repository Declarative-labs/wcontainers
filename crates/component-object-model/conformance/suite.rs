//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The checks every conformance suite of a COM API makes on its own results, and the recorders' tests on their answers.
//!
//! Each comparison here is a function of the lines the drives noted alone, so that checks_tests.rs decides every condition by lines made
//! for it.

pub mod answers;
pub mod arguments;
pub mod documented;
pub mod drives;
mod exceptions;
mod interfaces;
pub mod known;
pub mod limits;
pub mod logged;
#[cfg(test)]
mod made_up;
mod otherwise;
mod said;
pub mod shown;
#[cfg(test)]
mod stand_ins;
pub mod swept;
pub mod whole;

use std::collections::BTreeMap;

use said::{Finding, Said};
use whole::{ANSWERED, FAILED, ON, SUCCESS, WROTE};

pub use interfaces::key_of as method_key;

/// The objects of one kind a suite made, in the order made.
#[derive(Debug)]
pub struct Held<T>(Vec<T>);

impl<T> Held<T> {
    pub fn none() -> Held<T> {
        Held(Vec::new())
    }

    pub fn is_none(&self) -> bool {
        self.0.is_empty()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn as_ref(&self) -> Option<&T> {
        self.0.first()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.0.iter()
    }

    /// Returns the object at `at`, if as many are held.
    pub fn get(&self, at: usize) -> Option<&T> {
        self.0.get(at)
    }

    /// Returns the object at `at`, or the last where fewer are held: an implementation that makes one alone is called with it.
    pub fn at(&self, at: usize) -> Option<&T> {
        self.0.get(at).or(self.0.last())
    }

    /// Returns the second object, or the first where it is alone (`at`).
    pub fn second(&self) -> Option<&T> {
        self.at(1)
    }

    pub fn hold(&mut self, object: T) {
        self.0.push(object);
    }
}

/// What the text of a line of what the implementation received holds after its label.
pub(crate) const RECEIVED: &str = ": the implementation received ";

/// A call of the limit drive: its method, what is limited, its answer when a glue refuses it, and whether it is asked how many first.
pub type Limit<'a> = (&'a str, &'a str, Option<&'a str>, bool);

/// The label a call of the limit drive notes what the implementation received under: its method, then what is limited.
pub fn limit_label(place: &str, what: &str) -> String {
    format!("{place} {what}")
}

/// Returns the method's place of a line the limit drive notes: the first word, whichever kind of line it is.
pub(crate) fn limit_line_place(line: &str) -> &str {
    line.split(' ').next().unwrap_or(line)
}

/// The method of a call's label (`Interface::Method on Kind`), or the export a label names alone.
pub(crate) fn place_of(label: &str) -> &str {
    label.split_once(ON).map_or(label, |(place, _)| place)
}

/// Returns what is wrong of the limit drive's lines, each call of `limits` in the drive's order.
///
/// `wanted` are made directly at each limit, `got` through both glues at it, and `past` through both glues one past it.
/// At the limit, every line must be the same and every call must reach the implementation (its received list starts with
/// a line of its own method). One past it, every call must be driven, the implementation must receive nothing unless it
/// is asked how many first, and a call with a refused answer must answer it (the caller's bytes the call wrote are noted
/// between its answer and what the implementation received).
pub(crate) fn compare_limits(
    wanted: &[String],
    got: &[String],
    past: &[String],
    limits: &[Limit<'_>],
) -> Vec<Finding> {
    let mut found: Vec<Finding> = got
        .iter()
        .zip(wanted)
        .filter(|(got, wanted)| got != wanted)
        .map(|(got, wanted)| {
            Said::DiffersAtALimit.of(shortened(got), format!("for {}", shortened(wanted)))
        })
        .collect();
    for &(place, what, answer, asked_first) in limits {
        let received = format!("{}{RECEIVED}", limit_label(place, what));
        if !got
            .iter()
            .any(|line| line.starts_with(&format!("{received}[\"{place}(")))
        {
            found.push(Said::UnreachedAtALimit.of(place, what));
        }
        let Some(at) = past.iter().position(|line| line.starts_with(&received)) else {
            found.push(Said::NotDrivenPast.of(place, what));
            continue;
        };
        if !asked_first && past[at] != format!("{received}[]") {
            found.push(Said::ReceivedPast.of(place, what));
        }
        if let Some(answer) = answer {
            // What a call wrote stands between its answer and what the implementation received.
            let wrote = format!("{place}{WROTE}");
            let line = past[..at]
                .iter()
                .rfind(|line| !line.starts_with(&wrote))
                .map_or("", String::as_str);
            if line != format!("{place}{ANSWERED}{answer}") {
                found.push(Said::AnsweredPast.of(format!("{place} {what}"), shortened(line)));
            }
        }
    }
    found
}

/// The most characters of a line a report shows.
const SHOWN: usize = 300;

fn shortened(line: &str) -> String {
    line.chars().take(SHOWN).collect()
}

/// Whether `line` of what the implementation received is a call of `place`: the place, then its arguments' bracket.
pub(crate) fn of_place(line: &str, place: &str) -> bool {
    line.strip_prefix(place)
        .is_some_and(|arguments| arguments.starts_with('('))
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Placement {
    /// The implementation logged no argument during the call: nothing to check.
    NotHeld,
    /// Logged under its own method in both logs.
    Placed,
    /// Logged as another method's, with what was logged.
    Misplaced(String),
}

/// Returns where the call of `place` was logged, by the arguments `received` during it and the calls of `place` before and after it.
///
/// A call is held when the implementation logged arguments during it, and then misplaced when no line among them is of
/// its own place, or when its log of calls did not gain exactly one call of it.
pub(crate) fn placement(
    place: &str,
    received: &[String],
    calls_before: usize,
    calls_after: usize,
) -> Placement {
    if received.is_empty() {
        return Placement::NotHeld;
    }
    let own = received.iter().any(|line| of_place(line, place));
    let logged = calls_before.checked_add(1) == Some(calls_after);
    if own && logged {
        Placement::Placed
    } else {
        Placement::Misplaced(format!(
            "received {received:?}, of its own place {own}, one new call of it logged {logged}"
        ))
    }
}

/// Held by the drive running now, if any (`alone`).
static DRIVING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Waits until no other drive of any suite runs in the process, and keeps it so until the guard is dropped.
///
/// An implementation's logs outlive a drive, so each drive holds this guard while its objects live (drives.rs `with_objects`): no
/// other test's calls reach the logs it reads.
pub(crate) fn alone() -> std::sync::MutexGuard<'static, ()> {
    DRIVING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Whether a drive holds `alone`'s guard now, on any thread.
#[cfg(test)]
fn driving() -> bool {
    matches!(DRIVING.try_lock(), Err(std::sync::TryLockError::WouldBlock))
}

/// Returns the method's place of a line the drive notes: the text before its first mark, which a kind may stand after too.
pub(crate) fn answer_place(line: &str) -> &str {
    [ANSWERED, WROTE, ON, ": "]
        .iter()
        .fold(line, |place, mark| {
            place.split_once(mark).map_or(place, |(before, _)| before)
        })
}

/// The mark between two lines the implementation logged, and those around them all, as a line of what it received shows them.
const BETWEEN_LOGGED: &str = "\", \"";
const LOGGED: &[&str] = &["[\"", "\"]"];
/// What a logged call shows the object it was called on after.
const ON_AN_OBJECT: &str = " on #";

/// Returns the lines the implementation logged that `received` (the text after `RECEIVED`) shows, in order.
pub(crate) fn logged_lines(received: &str) -> Vec<&str> {
    let Some(inside) = received
        .strip_prefix(LOGGED[0])
        .and_then(|rest| rest.strip_suffix(LOGGED[1]))
    else {
        return Vec::new();
    };
    inside.split(BETWEEN_LOGGED).collect()
}

/// What each of C's notes starts with, among the lines the implementation logged (documented.rs).
const OF_C: &str = "C ";

/// Returns whether `line` is a note of C's.
pub(crate) fn is_of_c(line: &str) -> bool {
    line.starts_with(OF_C)
}

/// Returns when C read a value of a call of `place`, its documented path, and what it read; none of a line that is no such note.
pub(crate) fn of_c<'a>(line: &'a str, place: &str) -> Option<(&'a str, &'a str, &'a str)> {
    let (way, rest) = line
        .strip_prefix(OF_C)?
        .strip_prefix(place)?
        .strip_prefix(' ')?
        .split_once(' ')?;
    let (path, value) = rest.split_once('=')?;
    Some((way, path, value))
}

/// Returns whether the logged line `logged` is the call `call`, on whichever object.
fn is_the_call(logged: &str, call: &str) -> bool {
    logged
        .strip_prefix(call)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(ON_AN_OBJECT))
}

/// Returns `line` without the calls the calling glue makes of its own for `place` (`extra`), on whichever object each is made.
pub(crate) fn without_extra(line: &str, place: &str, extra: &[(&str, &str)]) -> String {
    let own: Vec<&str> = extra
        .iter()
        .filter(|(of, _)| *of == place)
        .map(|(_, call)| *call)
        .collect();
    let Some((label, received)) = line.split_once(RECEIVED) else {
        return line.to_string();
    };
    let left: Vec<&str> = logged_lines(received)
        .into_iter()
        .filter(|logged| !own.iter().any(|call| is_the_call(logged, call)))
        .collect();
    format!("{label}{RECEIVED}{}", shown_lines(&left))
}

/// Returns the lines the implementation logged as a line of what it received shows them (`logged_lines` reads them again).
fn shown_lines(logged: &[impl AsRef<str>]) -> String {
    if logged.is_empty() {
        return "[]".to_string();
    }
    let logged: Vec<&str> = logged.iter().map(AsRef::as_ref).collect();
    format!("{}{}{}", LOGGED[0], logged.join(BETWEEN_LOGGED), LOGGED[1])
}

/// Returns whether the label of `line` starts with an entry of `refused`, then a space or a colon.
pub(crate) fn refused_by_design(line: &str, refused: &[&str]) -> bool {
    line.contains(RECEIVED)
        && refused.iter().any(|entry| {
            line.strip_prefix(entry)
                .is_some_and(|rest| rest.starts_with([' ', ':']))
        })
}

/// Returns the numbers of the lines of two drives where they are not the same.
pub(crate) fn not_as_many(got: &[String], wanted: &[String]) -> Option<Finding> {
    (got.len() != wanted.len())
        .then(|| Said::NotAsManyLines.of(got.len(), format!("and {}", wanted.len())))
}

/// Returns each line the drive through both glues noted otherwise than the one made directly, and each method that differs by design.
///
/// The calls the calling glue makes of its own are taken out first (`without_extra`).
pub(crate) fn compare_received(
    got: &[String],
    wanted: &[String],
    refused: &[&str],
    extra: &[(&str, &str)],
) -> (Vec<Finding>, Vec<String>) {
    let mut differing = Vec::new();
    let mut accepted: Vec<String> = Vec::new();
    for (got_line, wanted_line) in got.iter().zip(wanted) {
        if got_line == wanted_line {
            continue;
        }
        let place = answer_place(got_line);
        if without_extra(got_line, place, extra) == *wanted_line {
            continue;
        }
        if refused_by_design(got_line, refused) {
            accepted.push(place.to_string());
        } else {
            differing.push(Said::Differs.of(got_line, format!("for {wanted_line}")));
        }
    }
    accepted.dedup();
    (differing, accepted)
}

/// Returns what `compare_received` does where the implementation answers otherwise, as a method `refused` names may too.
pub(crate) fn compare_otherwise(
    got: &[String],
    wanted: &[String],
    refused: &[&str],
    extra: &[(&str, &str)],
) -> (Vec<Finding>, Vec<String>) {
    let (mut held, mut held_directly, mut accepted) = (Vec::new(), Vec::new(), Vec::new());
    for (got_line, wanted_line) in got.iter().zip(wanted) {
        let place = answer_place(got_line);
        // (A line that differs by the calling glue's own calls alone is one that does not.)
        if without_extra(got_line, place, extra) != *wanted_line
            && got_line != wanted_line
            && refused.contains(&place)
        {
            accepted.push(place.to_string());
        } else {
            held.push(got_line.clone());
            held_directly.push(wanted_line.clone());
        }
    }
    accepted.sort();
    accepted.dedup();
    (
        compare_received(&held, &held_directly, &[], extra).0,
        accepted,
    )
}

/// Returns each entry of `refused` and `extra` that explains nothing, though the drive calls its method.
///
/// It names a call that does not differ (`accepted`: those that do), or one of the calling glue's own that was not received.
pub(crate) fn needless(
    got: &[String],
    wanted: &[String],
    accepted: &[String],
    refused: &[&str],
    extra: &[(&str, &str)],
) -> Vec<Finding> {
    let called = |place: &str| {
        wanted
            .iter()
            .any(|line| line.contains(RECEIVED) && answer_place(line) == place)
    };
    let received = |place: &str, call: &str| {
        got.iter().any(|line| {
            answer_place(line) == place
                && line.split_once(RECEIVED).is_some_and(|(_, received)| {
                    logged_lines(received)
                        .iter()
                        .any(|logged| is_the_call(logged, call))
                })
        })
    };
    let refused = refused
        .iter()
        .filter(|place| called(place) && !accepted.iter().any(|accepted| accepted == *place))
        .map(|place| Said::DoesNotDiffer.of(place, ""));
    refused
        .chain(
            extra
                .iter()
                .filter(|(place, call)| called(place) && !received(place, call))
                .map(|(place, call)| Said::ReceivedWithout.of(place, call)),
        )
        .collect()
}

/// The objects a drive's calls name: the number of each among those of its kind, by its kind and its identity.
#[derive(Debug, Default)]
pub(crate) struct Met {
    /// Those the drive holds, of each kind that can be asked which object it is.
    held: BTreeMap<String, BTreeMap<u64, usize>>,
    /// Those of every other kind met so far.
    others: BTreeMap<String, BTreeMap<u64, usize>>,
}

impl Met {
    /// Notes the object each of `lines` was called on, as the implementation logged them while each object held was asked in order.
    pub(crate) fn meet(&mut self, lines: &[String]) {
        let mut asked: BTreeMap<&str, usize> = BTreeMap::new();
        for object in lines.iter().filter_map(|line| {
            line.rfind(ON_AN_OBJECT)
                .and_then(|at| objects(&line[at..]).next())
        }) {
            let place = asked.entry(object.kind).or_default();
            self.held
                .entry(object.kind.to_string())
                .or_default()
                .entry(object.identity)
                .or_insert(*place);
            *place += 1;
        }
    }
}

/// What stands before the number of an object no drive holds, as a line names it.
pub(crate) const NEW: &str = "new";

/// An object a text names: where its name stands there, its kind, and its identity.
struct Object<'t> {
    at: std::ops::Range<usize>,
    kind: &'t str,
    identity: u64,
}

/// Returns each object `text` names (`#`, its kind's path, `@`, its identity), in order.
fn objects(text: &str) -> impl Iterator<Item = Object<'_>> {
    text.match_indices('#').filter_map(|(at, mark)| {
        let (kind, after) = text[at + mark.len()..].split_once('@')?;
        let digits = after
            .find(|character: char| !character.is_ascii_digit())
            .unwrap_or(after.len());
        let end = text.len() - after.len() + digits;
        let is_a_path = kind
            .chars()
            .all(|character| character.is_alphanumeric() || ['_', ':'].contains(&character));
        Some(Object {
            at: at..end,
            kind,
            identity: after[..digits].parse().ok()?,
        })
        .filter(|_| is_a_path)
    })
}

/// Returns the lines the implementation logged during one call with each object named by its kind and a number in place of its identity.
///
/// Identities are the whole program's, and the same drive holds and passes the same objects, directly and through both glues: one
/// held is named by its place among those held (`Met`), and one the drive does not hold by the order those first met in the call were
/// made in (`NEW`), so that a list reversed, or one object passed for another in every call alike, is seen. An object of a kind that
/// cannot be asked is numbered on from call to call, those first met in one by the order they were made in.
pub(crate) fn numbered(met: &mut Met, lines: &[String]) -> Vec<String> {
    let mut first_met: BTreeMap<&str, std::collections::BTreeSet<u64>> = BTreeMap::new();
    for Object { kind, identity, .. } in lines.iter().flat_map(|line| objects(line)) {
        if !met.held.contains_key(kind)
            && !met
                .others
                .get(kind)
                .is_some_and(|of| of.contains_key(&identity))
        {
            first_met.entry(kind).or_default().insert(identity);
        }
    }
    for (kind, identities) in first_met {
        let of = met.others.entry(kind.to_string()).or_default();
        for identity in identities {
            of.insert(identity, of.len());
        }
    }
    let held = |kind: &str, identity: u64| {
        met.held
            .get(kind)
            .or(met.others.get(kind))
            .and_then(|of| of.get(&identity))
    };
    let mut new: BTreeMap<&str, std::collections::BTreeSet<u64>> = BTreeMap::new();
    for Object { kind, identity, .. } in lines
        .iter()
        .flat_map(|line| objects(line))
        .filter(|object| held(object.kind, object.identity).is_none())
    {
        new.entry(kind).or_default().insert(identity);
    }
    let new: BTreeMap<(&str, u64), usize> = new
        .into_iter()
        .flat_map(|(kind, of)| {
            of.into_iter()
                .enumerate()
                .map(move |(at, identity)| ((kind, identity), at))
        })
        .collect();
    let number = |line: &String| {
        let (mut out, mut named) = (String::with_capacity(line.len()), usize::MIN);
        for Object { at, kind, identity } in objects(line) {
            let name = held(kind, identity).map_or_else(
                || format!("{NEW}{}", new[&(kind, identity)]),
                usize::to_string,
            );
            out.extend([&line[named..at.start], "#", kind, "@", &name]);
            named = at.end;
        }
        out + &line[named..]
    };
    lines.iter().map(number).collect()
}

/// Returns whether the answer of a line `answers_of` notes holds a number that is zero.
///
/// The answer is the text after ` -> `; a number is a word of digits, a sign and a point alone.
pub(crate) fn holds_a_zero(line: &str) -> bool {
    let Some((_, answer)) = line.split_once(ANSWERED) else {
        return false;
    };
    answer
        .split(|character: char| {
            !(character.is_ascii_alphanumeric() || character == '.' || character == '-')
        })
        .any(|word| {
            word.contains('0')
                && word
                    .chars()
                    .all(|character| matches!(character, '0' | '.' | '-'))
        })
}

/// What one drive did: methods called, skipped for want of an object or an argument, and calls that panicked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Driven {
    called: usize,
    skipped: usize,
    panicked: usize,
}

impl Driven {
    /// Makes `call`, which answers whether it was made: a call that panicked was made, and is counted as panicked too.
    pub fn attempt(&mut self, call: impl FnOnce() -> bool) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(call)) {
            Ok(true) => self.called += 1,
            Ok(false) => self.skipped += 1,
            Err(_) => {
                self.called += 1;
                self.panicked += 1;
            }
        }
    }

    /// Returns what is wrong of a drive that did this: a call panicked, or none was made.
    pub(crate) fn wrong(self) -> Vec<Finding> {
        let panicked = (self.panicked > 0).then(|| Said::Panicked.of(self.panicked, ""));
        panicked
            .into_iter()
            .chain(
                (self.called == 0)
                    .then(|| Said::CalledNothing.of("a drive that skipped", self.skipped)),
            )
            .collect()
    }
}

/// Runs a maker: its object, if any (a panic is counted by the drive, not here).
pub fn made<T>(make: impl FnOnce() -> Option<T>) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(make))
        .ok()
        .flatten()
}

/// A method's failure is negative, as every HRESULT failure is.
pub fn failure_is_negative<T>(
    answer: Result<T, wcontainers_component_object_model::structures::HResult>,
) -> bool {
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
pub fn equals_its_clone<T: Clone + Eq>(object: T) -> bool {
    assert!(object.clone() == object, "an object differs from its clone");
    true
}

/// Returns the line of a call of `place` that panicked, or that noted no answer (`noted` before it, `now` after) for want of an object.
pub(crate) fn every_not_called_line(
    place: &str,
    panicked: bool,
    noted: usize,
    now: usize,
) -> Option<String> {
    if panicked {
        Some(format!("{place}: panicked"))
    } else {
        (now == noted).then(|| format!("{place}: not called, for want of an object"))
    }
}

/// Returns the line of what was received during the call of `place`: each line `numbered`, one asked again in a row once.
pub(crate) fn received_line(place: &str, met: &mut Met, logged: &[String]) -> String {
    let mut received = numbered(met, logged);
    received.dedup();
    format!("{place}{RECEIVED}{received:?}")
}

/// Returns the one number an answer line shows: digits alone, or in a name's brackets, of a success or of no result.
pub(crate) fn one_number(line: &str) -> Option<u64> {
    let (_, answer) = line.split_once(ANSWERED)?;
    if answer.starts_with(FAILED) {
        return None;
    }
    let value = answer
        .strip_prefix(SUCCESS)
        .and_then(|rest| rest.strip_suffix(')'))
        .unwrap_or(answer);
    let number = match value.split_once('(') {
        None => value,
        Some((name, rest))
            if !name.is_empty()
                && name
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric()) =>
        {
            rest.strip_suffix(')')?
        }
        Some(_) => return None,
    };
    if number.chars().all(|character| character.is_ascii_digit()) {
        number.parse().ok()
    } else {
        None
    }
}

/// Returns each answer of `lines` that is one number (`one_number`) and not its method's first known value.
///
/// A method draws its answer from a new source (known.rs), apart from the one of the caller's bytes it writes.
fn not_first_known_values(lines: &[String]) -> Vec<Finding> {
    let is_another = |line: &&String| {
        one_number(line)
            .is_some_and(|number| usize::try_from(number).ok() != Some(known::FIRST_NUMBER))
    };
    lines
        .iter()
        .filter(is_another)
        .map(|line| Said::NotTheFirstValue.of(line, ""))
        .collect()
}

/// How many values a known byte of the recorder's is one of, from 1 (recorder.rs `known_byte`).
const RECORDER_BYTE_SPAN: usize = 126;

/// What a known byte of the recorder's moves by from one byte to the next (recorder.rs `known_byte`).
const RECORDER_BYTE_STRIDE: usize = 29;

/// Returns the known byte the recorder writes at `at` of the caller's bytes of salt `salt` (recorder.rs `known_byte`).
pub(crate) fn known_byte(salt: usize, at: usize) -> usize {
    1 + (salt + at * RECORDER_BYTE_STRIDE) % RECORDER_BYTE_SPAN
}

/// Returns each of `lines` whose bytes, the caller's that a method wrote, are not the recorder's known ones.
///
/// A method that writes several of the caller's bytes draws a number for each, from the first number on.
fn not_known_bytes(lines: &[String]) -> Vec<Finding> {
    let mut other = Vec::new();
    let mut before = 0;
    for line in lines {
        let Some((_, bytes)) = line.split_once(WROTE) else {
            before = 0;
            continue;
        };
        let known: Vec<usize> = (0..bytes.split(',').count())
            .map(|at| known_byte(known::FIRST_NUMBER + before, at))
            .collect();
        before += 1;
        if bytes != format!("{known:?}") {
            other.push(Said::NotTheKnownBytes.of(line, ""));
        }
    }
    other
}

/// Returns what of a recorder's `answers`, those both glues carry, is not its known values: no number in one is zero (`holds_a_zero`), one
/// of one number is its method's first known value, and the bytes written are the known ones.
///
/// A glue that zeroes a value, or a recorder that draws another first, is seen by these alone.
pub(crate) fn answers_unknown(answers: &[String]) -> Vec<Finding> {
    let mut found: Vec<Finding> = answers
        .iter()
        .filter(|line| holds_a_zero(line))
        .map(|line| Said::HoldsAZero.of(line, ""))
        .collect();
    found.extend(not_first_known_values(answers));
    found.extend(not_known_bytes(answers));
    if answers.is_empty() {
        found.push(Said::AnswersNothing.of("", "the recorder"));
    }
    found
}

/// Returns each of `places` that no line of `lines` answers (a line that notes a call not made answers nothing).
fn unreached<'p>(lines: &[String], places: &[&'p str]) -> Vec<&'p str> {
    places
        .iter()
        .copied()
        .filter(|place| {
            !lines
                .iter()
                .any(|line| answer_place(line) == *place && line.contains(ANSWERED))
        })
        .collect()
}

/// Returns each answer of a method of `places`, of every call's answers, that is not the text it is listed with, each method of those and
/// of `logged` that no line answers, and each of `unmade` that one does.
///
/// The text is the recorder's answer (recorder.rs), the same at every call; `logged` have none, and `unmade` are of a kind the suite
/// makes no object of.
pub(crate) fn answers_held(
    lines: &[String],
    places: &[(&str, &str)],
    logged: &[&str],
    unmade: &[&str],
) -> Vec<Finding> {
    let reached: Vec<&str> = places
        .iter()
        .map(|(place, _)| *place)
        .chain(logged.iter().copied())
        .collect();
    let mut found: Vec<Finding> = unreached(lines, &reached)
        .into_iter()
        .map(|place| Said::Unreached.of(place, ""))
        .collect();
    let never = unreached(lines, unmade);
    found.extend(
        unmade
            .iter()
            .filter(|place| !never.contains(place))
            .map(|place| Said::ReachedOfNoKind.of(place, "")),
    );
    let answers = lines
        .iter()
        .filter_map(|line| Some((line, answer_place(line), line.split_once(ANSWERED)?.1)));
    let is_another = |place: &str, answer: &str| {
        places
            .iter()
            .any(|(of, text)| *of == place && *text != answer)
    };
    found.extend(
        answers
            .filter(|(_, place, answer)| is_another(place, answer))
            .map(|(line, ..)| Said::AnsweredOtherwise.of(line, "")),
    );
    found
}

/// Returns each line of a method of `places` whose call was not placed (`placement`).
///
/// `held`: the label of every call the drive's check of the implementation's logs held; `misplaced`: of each it found
/// misplaced, with what was logged. A placed call logged its arguments under its own place, and one new call of it.
pub(crate) fn not_logged(
    lines: &[String],
    places: &[&str],
    held: &[String],
    misplaced: &[(String, String)],
) -> Vec<Finding> {
    let of_a_place = lines
        .iter()
        .filter(|line| places.contains(&answer_place(line)))
        .filter_map(|line| line.split_once(ANSWERED));
    let placed = |label: &str| {
        held.iter().any(|call| call == label) && !misplaced.iter().any(|(call, _)| call == label)
    };
    of_a_place
        .filter(|(label, _)| !placed(label))
        .map(|(label, _)| Said::LoggedAsNoCall.of(label, ""))
        .collect()
}

#[cfg(test)]
#[path = "checks_tests.rs"]
mod tests;
