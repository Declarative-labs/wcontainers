//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The checks every conformance suite of a COM API makes on its own results, and the recorders' tests on their answers,
//! each a function of the lines the drives noted alone, so that every condition in them is tested on lines made to decide
//! it (checks_tests.rs). One source for every suite.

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

/// Where the call of `place` was logged: `received`, the lines of arguments the implementation logged during it, and its
/// log of calls of `place` before and after it.
///
/// A call is held when the implementation logged arguments during it, and then misplaced when no line among them is of
/// its own place, or when no new call of it is in its log of calls.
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
    let logged = calls_after > calls_before;
    if own && logged {
        Placement::Placed
    } else {
        Placement::Misplaced(format!(
            "received {received:?}, of its own place {own}, a new call of it logged {logged}"
        ))
    }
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

/// `line` with each call the calling glue makes of its own for `place` (`extra`: the method and the line) taken out of
/// the list of what the implementation received: first, last or alone in it.
pub fn without_extra(line: &str, place: &str, extra: &[(&str, &str)]) -> String {
    let mut without = line.to_string();
    for (_, call) in extra.iter().filter(|(of, _)| *of == place) {
        for form in [
            format!(", \"{call}\""),
            format!("\"{call}\", "),
            format!("\"{call}\""),
        ] {
            without = without.replace(&form, "");
        }
    }
    without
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

/// The line with each object the implementation logged (`#`, its kind, `@`, its identity) as its kind and the order in
/// which the drive first met it among the objects of that kind (`met`: every object met so far, by kind and identity).
///
/// The same drive passes the same objects in the same order, directly and through both glues (an object one glue hands
/// out by an interface id is the object it is of, so that only the order within a kind is compared).
pub fn numbered(met: &mut Vec<(String, u64)>, line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find('#') {
        out.push_str(&rest[..=at]);
        rest = &rest[at + 1..];
        let Some((kind, after)) = rest.split_once('@') else {
            continue;
        };
        let digits = after.len()
            - after
                .trim_start_matches(|character: char| character.is_ascii_digit())
                .len();
        let Ok(identity) = after[..digits].parse::<u64>() else {
            continue;
        };
        let of_kind: Vec<u64> = met
            .iter()
            .filter(|(seen, _)| seen == kind)
            .map(|(_, seen)| *seen)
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
    pub called: usize,
    pub skipped: usize,
    pub panicked: usize,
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
pub fn received_line(place: &str, met: &mut Vec<(String, u64)>, logged: &[String]) -> String {
    let mut received: Vec<String> = logged.iter().map(|line| numbered(met, line)).collect();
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
/// the method's first known value: 1, or 2 when the method writes caller's bytes (its line is followed by the method's
/// `wrote` line), whose salt is the first value it draws (recorder.rs `KnownValues`).
pub fn not_first_known_values(lines: &[String]) -> (usize, Vec<String>) {
    let mut numbers = 0;
    let mut other = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        let Some(number) = one_number(line) else {
            continue;
        };
        numbers += 1;
        let wrote = format!("{} wrote ", answer_place(line));
        let salted = lines
            .get(at + 1)
            .is_some_and(|next| next.starts_with(&wrote));
        if number != 1 + u64::from(salted) {
            other.push(line.clone());
        }
    }
    (numbers, other)
}

/// The salt of a method's first caller's bytes: the first value a new source of known values draws (recorder.rs
/// `KnownValues`), drawn before the method's answer.
const FIRST_SALT: usize = 1;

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
/// bytes are not the recorder's known bytes of salt `FIRST_SALT`: only a call's first caller's bytes are noted, and their
/// salt is the first value the method draws (recorder.rs `known_fill`).
pub fn not_known_bytes(lines: &[String]) -> (usize, Vec<String>) {
    let mut written = 0;
    let mut other = Vec::new();
    for line in lines {
        let Some((_, bytes)) = line.split_once(" wrote ") else {
            continue;
        };
        written += 1;
        let known: Vec<usize> = (0..bytes.split(',').count())
            .map(|at| known_byte(FIRST_SALT, at))
            .collect();
        if bytes != format!("{known:?}") {
            other.push(line.clone());
        }
    }
    (written, other)
}

/// The numbers of an answer, in order: each word that starts with a digit and holds only digits and points, between
/// characters that are none of a letter, a digit, an underscore or a point (so that a name's digits, `ModeDesc1` or
/// `_11`, are no number).
pub fn numbers_of(answer: &str) -> Vec<&str> {
    answer
        .split(|character: char| {
            !(character.is_ascii_alphanumeric() || character == '_' || character == '.')
        })
        .filter(|word| {
            word.starts_with(|character: char| character.is_ascii_digit())
                && word
                    .chars()
                    .all(|character| character.is_ascii_digit() || character == '.')
        })
        .collect()
}

/// The value a new source of known values draws `at` values after its first (from 0): 1, 2 and on to `i8::MAX`, then 1
/// again (recorder.rs `KnownValues`).
pub fn drawn_value(at: usize) -> usize {
    at % usize::from(i8::MAX.unsigned_abs()) + 1
}

/// How the recorder answers a method the suite compares no answer of (recorder.rs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// Its values drawn in order from a new source: the recorder's answer to a method a glue answers from its own record.
    ///
    /// Each value is `drawn_value`'s, a floating-point one as the value and a half, never a type's default (no word of
    /// `DEFAULT_WORDS`).
    Drawn,
    /// Its type's made value, every number zero and no word of `KNOWN_WORDS`: the answer to a method no glue carries.
    Made,
}

/// Whether the recorder answers a method success or failure, as recorder.rs documents it for that method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answered {
    /// Success: `Ok` and its values, held as `Held` says.
    Succeeds,
    /// The recorder's `NOT_IMPLEMENTED`, its answer where it makes no value of a method's result.
    Fails,
    /// Its values alone, held as `Held` says: a method whose result has no status.
    Returns,
}

/// The recorder's answer where it makes no value of a method's result: E_NOTIMPL, 0x80004001
/// ([Microsoft's COM error codes](https://learn.microsoft.com/windows/win32/com/com-error-codes-1)), as an answer's line
/// shows it: by the `HResult`'s `Debug`, or by its code.
pub const NOT_IMPLEMENTED: [&str; 2] = ["Err(HResult(-2147467263))", "Err(0x80004001)"];

/// The words of a type's default that an answer shows, no and none, which a known value never holds.
///
/// A known value is true, or an optional value given (recorder.rs `KnownValues`).
pub const DEFAULT_WORDS: &[&str] = &["false", "None"];

/// The words of a known value that an answer shows, yes and one given, which a made value never holds.
pub const KNOWN_WORDS: &[&str] = &["true", "Some"];

/// What `held_answers` found.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct HeldReport {
    /// How many answers of the places were held: every line of one.
    pub answered: usize,
    /// Each place no line answers (a line that notes a call not made answers nothing).
    pub unreached: Vec<String>,
    /// Each line held that is not as its place's `Answered` and `Held` say.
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

/// Whether the values of `answer` are as `held` says.
pub fn values_hold(answer: &str, held: Held) -> bool {
    let has_word = |words: &[&str]| {
        answer
            .split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
            .any(|word| words.contains(&word))
    };
    match held {
        Held::Drawn => {
            !has_word(DEFAULT_WORDS)
                && numbers_of(answer).iter().enumerate().all(|(at, number)| {
                    let value = drawn_value(at);
                    *number == value.to_string() || *number == format!("{value}.5")
                })
        }
        Held::Made => {
            !has_word(KNOWN_WORDS)
                && numbers_of(answer)
                    .iter()
                    .all(|number| number.trim_matches(['0', '.']).is_empty())
        }
    }
}

/// Holds each answer of a method of `places`, of every call's answers (`every_answer_of`), as `Answered` and `held` say.
///
/// A failure is the recorder's `NOT_IMPLEMENTED`; a success is `Ok` and values as `held` says.
pub fn held_answers(lines: &[String], places: &[(&str, Answered)], held: Held) -> HeldReport {
    let names: Vec<&str> = places.iter().map(|(place, _)| *place).collect();
    let mut report = HeldReport {
        unreached: unreached(lines, &names),
        ..HeldReport::default()
    };
    for &(place, answered) in places {
        for (line, answer) in lines
            .iter()
            .filter(|line| answer_place(line) == place)
            .filter_map(|line| line.split_once(" -> ").map(|(_, answer)| (line, answer)))
        {
            report.answered += 1;
            let holds = match answered {
                Answered::Fails => NOT_IMPLEMENTED.contains(&answer),
                Answered::Succeeds => answer.starts_with("Ok(") && values_hold(answer, held),
                Answered::Returns => values_hold(answer, held),
            };
            if !holds {
                report.other.push(line.clone());
            }
        }
    }
    report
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

/// Returns where the last digit of `line`'s arguments is that is no object's identity (`#Kind@identity`), and the digit.
///
/// The arguments follow the place's opening bracket. The drive numbers identities by the order it meets them, so a changed
/// identity would read the same.
pub fn last_value_digit(line: &str) -> Option<(usize, char)> {
    let mut found = None;
    let mut in_identity = false;
    let arguments = line.find('(')?;
    for (at, character) in line[arguments..].char_indices() {
        if !character.is_ascii_digit() {
            in_identity = character == '@';
        } else if !in_identity {
            found = Some((arguments + at, character));
        }
    }
    found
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
