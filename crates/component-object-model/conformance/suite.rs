//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The checks every conformance suite of a COM API makes on its own results, and the recorders' tests on their answers,
//! each a function of the lines the drives noted alone, so that every condition in them is tested on lines made to decide
//! it (checks_tests.rs). One source for every suite.

pub mod arguments;
mod interfaces;
pub mod known;
pub mod limits;
pub mod logged;
pub mod otherwise;
pub mod shown;
pub mod swept;
pub mod whole;

use std::cell::RefCell;
use std::collections::BTreeMap;

pub use interfaces::key_of as method_key;

/// The steps of a suite's run through both glues, by what the implementation does during each drive.
pub const EVERY_METHOD: &str = "each method answers";
pub const EVERY_ANSWER: &str = "each answer and argument compared";
pub const EVERY_LIMIT: &str = "each list at its limit";

/// Every step of a suite's run through both glues, in order (a suite's `every_step_ran`).
pub const STEPS: [&str; 6] = [
    EVERY_METHOD,
    EVERY_ANSWER,
    "each method failing",
    "each method answering nothing",
    "each list of objects one short",
    EVERY_LIMIT,
];

thread_local! {
    /// The steps run on this thread that `steps_run` has not told yet.
    static RAN: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Notes that the run made the step `step`, once its checks held.
pub fn ran(step: &str) {
    RAN.with_borrow_mut(|ran| ran.push(step.to_string()));
}

/// Returns the steps run on this thread since it was last asked, in order.
pub fn steps_run() -> Vec<String> {
    RAN.take()
}

/// The objects of one kind a suite made, in the order made.
#[derive(Debug)]
pub struct Held<T>(Vec<T>);

impl<T> Held<T> {
    /// Returns no object.
    pub fn none() -> Held<T> {
        Held(Vec::new())
    }

    pub fn is_none(&self) -> bool {
        self.0.is_empty()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Returns the first object, if any is held.
    pub fn as_ref(&self) -> Option<&T> {
        self.0.first()
    }

    /// Returns each object, in the order made.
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

    pub fn hold(&mut self, object: T) {
        self.0.push(object);
    }
}

/// What the text of a line of what the implementation received holds after its label.
pub const RECEIVED: &str = ": the implementation received ";

/// A call of the limit drive: the method and what is limited, the answer the call gives when a glue refuses it (none
/// where the suite notes no answer), and whether the implementation is asked how many first.
pub type Limit<'a> = (&'a str, &'a str, Option<&'a str>, bool);

/// What the limit drive's comparison found (`compare_limits`): every list is empty when the glues hold every limit.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct LimitReport {
    /// How many lines the drive noted through both glues, then directly.
    pub lengths: (usize, usize),
    /// Each line through both glues that differs from the same line directly, by its place in the drive, with both.
    pub differing: Vec<String>,
    /// The label of each line through both glues in `differing` (`limit_line_label`), in the same order: the call the
    /// glues noted it under.
    pub differing_labels: Vec<String>,
    /// The label of each call made at the limit that never reached the implementation through both glues.
    pub unreached: Vec<String>,
    /// Each call one past the limit that reached the implementation or answered otherwise than a glue's refusal.
    pub wrong_past: Vec<String>,
}

/// The label a call of the limit drive notes what the implementation received under: its method, then what is limited.
pub fn limit_label(place: &str, what: &str) -> String {
    format!("{place} {what}")
}

/// Returns the label a line of what the implementation received notes a call under: the text before what it received.
pub fn limit_line_label(line: &str) -> &str {
    line.split_once(RECEIVED).map_or(line, |(label, _)| label)
}

/// Returns the method's place of a line the limit drive notes: the first word, whichever kind of line it is.
pub fn limit_line_place(line: &str) -> &str {
    line.split(' ').next().unwrap_or(line)
}

/// The method of a call's label (`Interface::Method on Kind`), or the export a label names alone.
pub fn place_of(label: &str) -> &str {
    label.split_once(" on ").map_or(label, |(place, _)| place)
}

/// Compares the limit drive's lines: `wanted` made directly at each limit, `got` through both glues at it, and `past`
/// through both glues one past it, each call of `limits` in the drive's order.
///
/// At the limit, every line must be the same and every call must reach the implementation (its received list starts with
/// a line of its own method). One past it, every call must be driven, the implementation must receive nothing unless it
/// is asked how many first, and a call with a refused answer must answer it (the caller's bytes the call wrote are noted
/// between its answer and what the implementation received).
pub fn compare_limits(
    wanted: &[String],
    got: &[String],
    past: &[String],
    limits: &[Limit<'_>],
) -> LimitReport {
    let mut report = LimitReport {
        lengths: (got.len(), wanted.len()),
        ..LimitReport::default()
    };
    for (at, (got_line, wanted_line)) in got.iter().zip(wanted).enumerate() {
        if got_line != wanted_line {
            report.differing.push(format!(
                "{at}: through both glues {}, directly {}",
                shortened(got_line),
                shortened(wanted_line)
            ));
            report
                .differing_labels
                .push(limit_line_label(got_line).to_string());
        }
    }
    for &(place, what, answer, asked_first) in limits {
        let label = limit_label(place, what);
        let reached = format!("{label}{RECEIVED}[\"{place}(");
        if !got.iter().any(|line| line.starts_with(&reached)) {
            report.unreached.push(label.clone());
        }
        let received = format!("{label}{RECEIVED}");
        let Some(at) = past.iter().position(|line| line.starts_with(&received)) else {
            report.wrong_past.push(format!("{label}: not driven"));
            continue;
        };
        if !asked_first && past[at] != format!("{received}[]") {
            report
                .wrong_past
                .push(format!("{label}: the implementation received something"));
        }
        let wrote = format!("{place} wrote ");
        let mut answered_at = at;
        while answered_at > 0 && past[answered_at - 1].starts_with(&wrote) {
            answered_at -= 1;
        }
        if let Some(answer) = answer {
            let line = answered_at
                .checked_sub(1)
                .map(|before| past[before].as_str());
            if line != Some(format!("{place} -> {answer}").as_str()) {
                report.wrong_past.push(format!(
                    "{label}: answered {}, not {answer}",
                    shortened(line.unwrap_or("nothing"))
                ));
            }
        }
    }
    report
}

/// The most characters of a line a report shows.
const SHOWN: usize = 300;

/// The line's first `SHOWN` characters.
fn shortened(line: &str) -> String {
    line.chars().take(SHOWN).collect()
}

/// Whether `line` of what the implementation received is a call of `place`: the place, then its arguments' bracket.
pub fn of_place(line: &str, place: &str) -> bool {
    line.strip_prefix(place)
        .is_some_and(|arguments| arguments.starts_with('('))
}

/// What the misplaced check finds of one call (`placement`).
#[derive(Debug, PartialEq, Eq)]
pub enum Placement {
    /// The implementation logged no argument during the call: nothing to check.
    NotHeld,
    /// Logged under its own method in both logs.
    Placed,
    /// Logged as another method's, with what was logged.
    Misplaced(String),
}

/// Where the call of `place` was logged: `received`, the arguments the implementation logged during it, and its log of
/// calls of `place` before and after it.
///
/// A call is held when the implementation logged arguments during it, and then misplaced when no line among them is of
/// its own place, or when its log of calls did not gain exactly one call of it.
pub fn placement(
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
/// An implementation's logs outlive a drive, so each drive holds this guard while its objects live (a suite's
/// `Objects`): no other test's calls reach the logs it reads.
pub fn alone() -> std::sync::MutexGuard<'static, ()> {
    DRIVING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Whether a drive holds `alone`'s guard now, on any thread.
pub fn driving() -> bool {
    matches!(DRIVING.try_lock(), Err(std::sync::TryLockError::WouldBlock))
}

/// The method's place of a line the drive notes: the text before ` -> `, ` wrote `, ` on ` or `: ` (a line of a call
/// not made, or of what the implementation received, names the kind too).
pub fn answer_place(line: &str) -> &str {
    [" -> ", " wrote ", " on ", ": "]
        .iter()
        .fold(line, |place, mark| {
            place.split_once(mark).map_or(place, |(before, _)| before)
        })
}

/// The mark between two lines the implementation logged, and those around them all, as a line of what it received shows them.
const BETWEEN_LOGGED: &str = "\", \"";
const LOGGED: [&str; 2] = ["[\"", "\"]"];
/// What a logged call shows the object it was called on after.
const ON_AN_OBJECT: &str = " on #";

/// Returns the lines the implementation logged that `received` (the text after `RECEIVED`) shows, in order.
pub fn logged_lines(received: &str) -> Vec<&str> {
    let Some(inside) = received
        .strip_prefix(LOGGED[0])
        .and_then(|rest| rest.strip_suffix(LOGGED[1]))
    else {
        return Vec::new();
    };
    inside.split(BETWEEN_LOGGED).collect()
}

/// Returns whether the logged line `logged` is the call `call`, on whichever object.
fn is_the_call(logged: &str, call: &str) -> bool {
    logged
        .strip_prefix(call)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(ON_AN_OBJECT))
}

/// `line` with each call the calling glue makes of its own for `place` (`extra`: the method and the call) taken out of
/// the list of what the implementation received, on whichever object it is made.
pub fn without_extra(line: &str, place: &str, extra: &[(&str, &str)]) -> String {
    let own: Vec<&str> = extra
        .iter()
        .filter(|(of, _)| *of == place)
        .map(|(_, call)| *call)
        .collect();
    let Some((label, received)) = line.split_once(RECEIVED).filter(|_| !own.is_empty()) else {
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

/// Whether `line`, of what the implementation received, is one `refused` names as differing by design: its label starts
/// with an entry (a place, or a place and its kind), then a space or a colon.
pub fn refused_by_design(line: &str, refused: &[&str]) -> bool {
    line.contains(RECEIVED)
        && refused.iter().any(|entry| {
            line.strip_prefix(entry)
                .is_some_and(|rest| rest.starts_with([' ', ':']))
        })
}

/// What the drive through both glues (`got`) noted otherwise than the drive made directly (`wanted`), line by line: each
/// differing line, and the place of each method that differs by design (`refused_by_design`, each once in a row),
/// after the calls the calling glue makes of its own (`without_extra`) are taken out.
pub fn compare_received(
    got: &[String],
    wanted: &[String],
    refused: &[&str],
    extra: &[(&str, &str)],
) -> (Vec<String>, Vec<String>) {
    let mut differing = Vec::new();
    let mut accepted: Vec<String> = Vec::new();
    for (at, (got_line, wanted_line)) in got.iter().zip(wanted).enumerate() {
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
            differing.push(format!(
                "{at}: through both glues {got_line}, directly {wanted_line}"
            ));
        }
    }
    accepted.dedup();
    (differing, accepted)
}

/// One way an implementation answers otherwise than known values: what is said of it, what sets it (and unsets it) through both
/// glues and what sets it directly, and the methods that differ there by design.
pub type OtherAnswers<'a> = (&'a str, fn(bool), fn(bool), &'a [&'a str]);

/// As `compare_received`, of drives whose implementation answers otherwise than known values: a method `refused` names may
/// answer otherwise too.
pub fn compare_otherwise(
    got: &[String],
    wanted: &[String],
    refused: &[&str],
    extra: &[(&str, &str)],
) -> (Vec<String>, Vec<String>) {
    let (mut held, mut held_directly, mut accepted) = (Vec::new(), Vec::new(), Vec::new());
    for (got_line, wanted_line) in got.iter().zip(wanted) {
        let place = answer_place(got_line);
        if got_line != wanted_line && refused.contains(&place) {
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

/// Returns each entry of `refused` and `extra` whose method the drive calls (`wanted`, the lines made directly) and which
/// explains nothing: a call named as differing by design that does not differ (`accepted`: those that do), or a call named
/// as the calling glue's own that the implementation did not receive through both glues (`got`).
pub fn needless(
    got: &[String],
    wanted: &[String],
    accepted: &[String],
    refused: &[&str],
    extra: &[(&str, &str)],
) -> Vec<String> {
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
        .map(|place| format!("{place} does not differ"));
    refused
        .chain(
            extra
                .iter()
                .filter(|(place, call)| called(place) && !received(place, call))
                .map(|(place, call)| format!("{place} is received without {call}")),
        )
        .collect()
}

/// The objects a drive's calls name: the number of each among those of its kind, by its kind and its identity.
#[derive(Debug, Default)]
pub struct Met {
    /// Those the drive holds, of each kind that can be asked which object it is.
    held: BTreeMap<String, BTreeMap<u64, usize>>,
    /// Those of every other kind met so far.
    others: BTreeMap<String, BTreeMap<u64, usize>>,
}

impl Met {
    /// Notes the object each of `lines` was called on, as the implementation logged them while each object held was asked in order.
    pub fn meet(&mut self, lines: &[String]) {
        let mut asked: BTreeMap<&str, usize> = BTreeMap::new();
        for (_, kind, identity, _) in lines.iter().filter_map(|line| {
            line.rfind(ON_AN_OBJECT)
                .and_then(|at| first_object(&line[at..]))
        }) {
            let place = asked.entry(kind).or_default();
            self.held
                .entry(kind.to_string())
                .or_default()
                .entry(identity)
                .or_insert(*place);
            *place += 1;
        }
    }
}

/// What stands before the number of an object no drive holds, as a line names it.
pub const NEW: &str = "new";

/// Splits `text` after the first object it names (`#`, its kind, `@`, its identity): the text before it, its kind and
/// identity, and the text after.
fn first_object(text: &str) -> Option<(&str, &str, u64, &str)> {
    let (before, named) = text.split_once('#')?;
    let (kind, after) = named.split_once('@')?;
    let end = after
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(after.len());
    Some((before, kind, after[..end].parse().ok()?, &after[end..]))
}

/// Returns the lines the implementation logged during one call with each object named by its kind and a number in place of its identity.
///
/// Identities are the whole program's, and the same drive holds and passes the same objects, directly and through both glues: one
/// held is named by its place among those held (`Met`), and one the drive does not hold by the order those first met in the call were
/// made in (`NEW`), so that a list reversed, or one object passed for another in every call alike, is seen. An object of a kind that
/// cannot be asked is numbered on from call to call, those first met in one by the order they were made in.
pub fn numbered(met: &mut Met, lines: &[String]) -> Vec<String> {
    let mut first_met: BTreeMap<&str, std::collections::BTreeSet<u64>> = BTreeMap::new();
    for line in lines {
        let mut rest = line.as_str();
        while let Some((_, kind, identity, after)) = first_object(rest) {
            if !met.held.contains_key(kind)
                && !met
                    .others
                    .get(kind)
                    .is_some_and(|of| of.contains_key(&identity))
            {
                first_met.entry(kind).or_default().insert(identity);
            }
            rest = after;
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
    for line in lines {
        let mut rest = line.as_str();
        while let Some((_, kind, identity, after)) = first_object(rest) {
            if held(kind, identity).is_none() {
                new.entry(kind).or_default().insert(identity);
            }
            rest = after;
        }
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
        let mut out = String::with_capacity(line.len());
        let mut rest = line.as_str();
        while let Some((before, kind, identity, after)) = first_object(rest) {
            let name = held(kind, identity).map_or_else(
                || format!("{NEW}{}", new[&(kind, identity)]),
                usize::to_string,
            );
            out.extend([before, "#", kind, "@", &name]);
            rest = after;
        }
        out + rest
    };
    lines.iter().map(number).collect()
}

/// Returns whether the answer of a line `answers_of` notes holds a number that is zero.
///
/// The answer is the text after ` -> `; a number is a word of digits, a sign and a point alone.
pub fn holds_a_zero(line: &str) -> bool {
    let Some((_, answer)) = line.split_once(" -> ") else {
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
    /// How many of the calls called or skipped were made again, in a round after the first (known.rs `in_rounds`).
    pub again: usize,
    pub called: usize,
    pub skipped: usize,
    pub panicked: usize,
}

impl Driven {
    /// Makes `call`, which answers whether it was made: a call that panicked was made, and is counted as panicked too.
    pub fn attempt(&mut self, call: impl FnOnce() -> bool) {
        self.again += usize::from(known::round() > 0);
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

/// The line noted among every call's answers for the call of `place`: that it panicked, or, when it noted no answer
/// (`noted` before it, `now` after), that it was not called for want of an object.
pub fn every_not_called_line(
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

/// The line of what the implementation received during the call of `place`: each line it logged, numbered
/// (`numbered`), the same line asked again in a row (a list's length, then the list) once.
pub fn received_line(place: &str, met: &mut Met, logged: &[String]) -> String {
    let mut received = numbered(met, logged);
    received.dedup();
    format!("{place}{RECEIVED}{received:?}")
}

/// The number an answer line `every_answer_of` notes is, when the answer is one number: the text after ` -> `, a success
/// (`Ok(..)`) or not, of digits alone or of a name and digits alone in its brackets (`Name(1)`). None for a failure.
pub fn one_number(line: &str) -> Option<u64> {
    let (_, answer) = line.split_once(" -> ")?;
    if answer.starts_with("Err(") {
        return None;
    }
    let value = answer
        .strip_prefix("Ok(")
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

/// Of the lines `answers_of` notes, how many answers are one number (`one_number`), and each such answer that is not
/// the method's first known value: a method draws its answer from a new source of its own (known.rs), apart from the one it
/// draws the caller's bytes it writes from.
pub fn not_first_known_values(lines: &[String]) -> (usize, Vec<String>) {
    let mut numbers = 0;
    let mut other = Vec::new();
    for line in lines {
        let Some(number) = one_number(line) else {
            continue;
        };
        numbers += 1;
        if usize::try_from(number).ok() != Some(known::FIRST_NUMBER) {
            other.push(line.clone());
        }
    }
    (numbers, other)
}

/// How many values a known byte of the recorder's is one of, from 1 (recorder.rs `known_byte`).
const RECORDER_BYTE_SPAN: usize = 126;

/// What a known byte of the recorder's moves by from one byte to the next (recorder.rs `known_byte`).
const RECORDER_BYTE_STRIDE: usize = 29;

/// The known byte the recorder writes at `at` of the caller's bytes of salt `salt`, as recorder.rs `known_byte` documents
/// it: one of `RECORDER_BYTE_SPAN` values from 1, moving by `RECORDER_BYTE_STRIDE` from one byte to the next.
pub fn known_byte(salt: usize, at: usize) -> usize {
    1 + (salt + at * RECORDER_BYTE_STRIDE) % RECORDER_BYTE_SPAN
}

/// Of the lines `answers_of` notes, how many hold the caller's bytes a method wrote (`{place} wrote [..]`), and each whose
/// bytes are not the recorder's known bytes (recorder.rs `known_fill`).
///
/// A method that writes several of the caller's bytes draws a number for each, from the first number on.
pub fn not_known_bytes(lines: &[String]) -> (usize, Vec<String>) {
    let mut written = 0;
    let mut other = Vec::new();
    let mut before = 0;
    for line in lines {
        let Some((_, bytes)) = line.split_once(" wrote ") else {
            before = 0;
            continue;
        };
        written += 1;
        let known: Vec<usize> = (0..bytes.split(',').count())
            .map(|at| known_byte(known::FIRST_NUMBER + before, at))
            .collect();
        before += 1;
        if bytes != format!("{known:?}") {
            other.push(line.clone());
        }
    }
    (written, other)
}

/// What `held_answers` found.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct HeldReport {
    /// How many answers of the places were held: every line of one.
    pub answered: usize,
    /// Each place no line answers (a line that notes a call not made answers nothing).
    pub unreached: Vec<String>,
    /// Each line held whose answer is not its place's text.
    pub other: Vec<String>,
}

/// Returns each of `places` that no line of `lines` answers (a line that notes a call not made answers nothing).
pub fn unreached(lines: &[String], places: &[&str]) -> Vec<String> {
    places
        .iter()
        .filter(|place| {
            !lines
                .iter()
                .any(|line| answer_place(line) == **place && line.contains(" -> "))
        })
        .map(|place| place.to_string())
        .collect()
}

/// Holds each answer of a method of `places`, of every call's answers (`every_answer_of`), to the text it is listed with.
///
/// The text is the recorder's answer (recorder.rs), the same at every call.
pub fn held_answers(lines: &[String], places: &[(&str, &str)]) -> HeldReport {
    let names: Vec<&str> = places.iter().map(|(place, _)| *place).collect();
    let mut report = HeldReport {
        unreached: unreached(lines, &names),
        ..HeldReport::default()
    };
    for &(place, text) in places {
        for (line, answer) in lines
            .iter()
            .filter(|line| answer_place(line) == place)
            .filter_map(|line| line.split_once(" -> ").map(|(_, answer)| (line, answer)))
        {
            report.answered += 1;
            if answer != text {
                report.other.push(line.clone());
            }
        }
    }
    report
}

/// Returns each place of `places` that no line answers, then each line of one whose call was not placed (`placement`).
///
/// `held`: the label of every call the drive's check of the implementation's logs held; `misplaced`: of each it found
/// misplaced, with what was logged. A placed call logged its arguments under its own place, and one new call of it.
pub fn not_logged(
    lines: &[String],
    places: &[&str],
    held: &[String],
    misplaced: &[(String, String)],
) -> Vec<String> {
    let mut found = unreached(lines, places);
    for line in lines
        .iter()
        .filter(|line| places.contains(&answer_place(line)))
    {
        let Some((label, _)) = line.split_once(" -> ") else {
            continue;
        };
        let placed = held.iter().any(|call| call == label)
            && !misplaced.iter().any(|(call, _)| call == label);
        if !placed {
            found.push(line.clone());
        }
    }
    found
}

/// The place `Change` writes: no method's.
pub const NO_PLACE: &str = "NoInterface::NoMethod";

/// A change the suite makes to what the implementation received, to show that its comparison sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Nothing.
    Unchanged,
    /// The last digit of each line's arguments the next character, so that the line keeps its length (a line of no such
    /// digit gains `NO_PLACE`).
    DigitChanged,
    /// `NO_PLACE` added at the end of each line, so that the line is longer.
    CharacterAdded,
    /// Each line's place replaced by `NO_PLACE`.
    PlaceRenamed,
    /// Each line's place followed by `NO_PLACE`: a longer method's name that starts with the place.
    PlaceLengthened,
    /// A line of `NO_PLACE` added, even to none.
    LineAdded,
}

/// Returns where the last digit of `line`'s arguments is that names no object (`#Kind@identity`), and the digit.
///
/// The arguments follow the place's opening bracket. The drive numbers identities by the order the objects were made in, so a
/// changed one may read the same.
pub fn last_value_digit(line: &str) -> Option<(usize, char)> {
    let mut found = None;
    let mut rest = &line[line.find('(')?..];
    loop {
        let (before, after) =
            first_object(rest).map_or((rest, None), |(before, .., after)| (before, Some(after)));
        let at = line.len() - rest.len();
        found = before
            .char_indices()
            .filter(|(_, character)| character.is_ascii_digit())
            .last()
            .map(|(digit, character)| (at + digit, character))
            .or(found);
        let Some(after) = after else { return found };
        rest = after;
    }
}

/// Returns `lines` changed as `change` says.
pub fn changed(change: Change, mut lines: Vec<String>) -> Vec<String> {
    match change {
        Change::Unchanged => {}
        Change::LineAdded => lines.push(format!("{NO_PLACE}()")),
        Change::PlaceRenamed => {
            for line in &mut lines {
                if let Some((_, arguments)) = line.split_once('(') {
                    *line = format!("{NO_PLACE}({arguments}");
                }
            }
        }
        Change::PlaceLengthened => {
            for line in &mut lines {
                if let Some((place, arguments)) = line.split_once('(') {
                    *line = format!("{place}{NO_PLACE}({arguments}");
                }
            }
        }
        Change::CharacterAdded => lines.iter_mut().for_each(|line| line.push_str(NO_PLACE)),
        Change::DigitChanged => {
            for line in &mut lines {
                // The digit's next character (nine's is a colon), in the digit's one byte (an ASCII digit's): the line keeps
                // its length. A line of no digit among its arguments is changed as it can be: longer.
                match last_value_digit(line).and_then(|(at, digit)| {
                    char::from_u32(u32::from(digit) + 1).map(|next| (at, next))
                }) {
                    Some((at, next)) => line.replace_range(at..=at, &next.to_string()),
                    None => line.push_str(NO_PLACE),
                }
            }
        }
    }
    lines
}

/// Returns `lines` of a drive with what the implementation received in each changed as `change` says (`changed`): what a glue that
/// passed an argument otherwise would have had it note.
pub fn received_changed(change: Change, lines: &[String]) -> Vec<String> {
    let of = |line: &String| {
        let Some((label, received)) = line.split_once(RECEIVED) else {
            return line.clone();
        };
        let logged = logged_lines(received)
            .into_iter()
            .map(str::to_string)
            .collect();
        format!("{label}{RECEIVED}{}", shown_lines(&changed(change, logged)))
    };
    lines.iter().map(of).collect()
}

/// `past` with the answer line of each call of `limits` that has a refused answer changed (`NO_PLACE` added to it): what a
/// glue that answered a call one past its limit otherwise than its refusal would have noted.
pub fn answers_changed(past: &[String], limits: &[Limit<'_>]) -> Vec<String> {
    past.iter()
        .map(|line| {
            let refused = limits.iter().any(|(place, _, answer, _)| {
                answer.is_some_and(|answer| *line == format!("{place} -> {answer}"))
            });
            if refused {
                format!("{line}{NO_PLACE}")
            } else {
                line.clone()
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "checks_tests.rs"]
mod tests;
