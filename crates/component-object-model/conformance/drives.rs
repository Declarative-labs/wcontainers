//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The drives every suite makes of an implementation, and what each holds.
//!
//! Each function that holds something returns what it found wrong, and a test asserts that it is nothing. What a run through both glues
//! holds is one function (`differences_through_both_glues`): a drive of it left out leaves a stand-in accepted (stand_ins_tests.rs).

use super::answers::{Answers, Logs};
use super::said::{Finding, Said, told};
use super::{
    Driven, Limit, alone, answers_held, answers_unknown, compare_limits, compare_otherwise,
    compare_received, documented, limit_line_place, needless, not_as_many, not_logged, otherwise,
    whole, without_extra,
};

/// One way an implementation answers otherwise: what is said of it, what sets it through both glues and directly, and what differs by design.
pub type OtherAnswers<'a> = (&'a str, fn(bool), fn(bool), &'a [&'a str]);

/// How many objects of each kind a suite made, by the kind's name, and the method that made the second.
pub type ObjectsMade = Vec<(&'static str, usize, &'static str)>;

/// A suite of one API over an implementation `A` of its library, whose objects are `O`.
pub struct Suite<A, O> {
    /// The name the API's code gives its interface.
    pub alias: &'static str,
    /// The limit drive's calls, in its order.
    pub limits: &'static [Limit<'static>],
    /// Makes an object of every kind it can of an implementation's, and then as many more as the lists at a limit name.
    pub objects: fn(A) -> O,
    pub make_many: fn(&mut O),
    /// Asks each object which it is, in the order held.
    pub ask_all: fn(&O),
    /// Calls every method of every object and every export.
    pub drive: fn(&O, &Answers) -> Driven,
    /// Calls every method whose lists a glue limits, each list at the limit or one past it.
    pub drive_limits: fn(&O, &Answers, bool, fn(Option<u32>)) -> Driven,
    pub objects_made: fn(&O) -> ObjectsMade,
}

/// What differs through both glues by design.
#[derive(Clone, Copy, Debug)]
pub struct Design<'a> {
    /// The methods an implementation receives otherwise.
    pub refused: &'a [&'a str],
    /// The calls the calling glue makes of its own for a method, as the implementation logs them.
    pub extra: &'a [(&'a str, &'a str)],
    /// Each way the implementation answers otherwise.
    pub others: &'a [OtherAnswers<'a>],
}

/// Gives `run` the objects of `api`, no other drive of any suite running in the process until they are gone.
fn with_objects<A, O, T>(suite: &Suite<A, O>, api: A, run: impl FnOnce(&mut O) -> T) -> T {
    let _alone = alone();
    let mut objects = (suite.objects)(api);
    run(&mut objects)
}

/// Returns what is wrong of the answers of the objects a drive of `api` calls, once `ask` has asked each for each interface there is, and `noted` read C's notes.
pub fn interfaces_answered_otherwise<A, O>(
    suite: &Suite<A, O>,
    api: A,
    ask: impl FnOnce(),
    noted: impl Fn() -> Vec<String>,
) -> Vec<String> {
    with_objects(suite, api, |_| {
        // (What the objects were made by is no answer to it.)
        noted();
        ask();
        documented::answered_otherwise(suite.alias, &noted())
    })
}

/// Returns what a drive of every method of `api` notes, its objects met first where it reads `logs`.
fn driven<A, O>(suite: &Suite<A, O>, api: A, logs: Option<Logs>) -> (Driven, Answers) {
    with_objects(suite, api, |objects| {
        let answers = logs.map_or_else(Answers::default, Answers::reading);
        answers.meet(|| (suite.ask_all)(objects));
        ((suite.drive)(objects, &answers), answers)
    })
}

/// Returns what is wrong of a drive of every method of `api`: a call panicked, an answer broke what every one promises, or none was made.
pub fn every_method_answers<A, O>(suite: &Suite<A, O>, api: A) -> Vec<String> {
    told(driven(suite, api, None).0.wrong())
}

/// Returns what each method the suite compares answered, in the order called.
pub fn answers_of<A, O>(suite: &Suite<A, O>, api: A) -> Vec<String> {
    driven(suite, api, None).1.into_lines()
}

/// Returns every call's answer, compared or not, under its method and kind, in the order called, and each call that made none.
pub fn every_answer_of<A, O>(suite: &Suite<A, O>, api: A) -> Vec<String> {
    driven(suite, api, None).1.into_every().0
}

/// Returns what a drive of every method of `api` notes while the implementation answers as `set` sets it.
fn driven_while<A, O>(suite: &Suite<A, O>, api: A, set: fn(bool), logs: Logs) -> Answers {
    with_objects(suite, api, |objects| {
        let answers = Answers::reading(logs);
        answers.meet(|| (suite.ask_all)(objects));
        set(true);
        (suite.drive)(objects, &answers);
        set(false);
        answers
    })
}

/// Returns `answers_of`'s lines while the implementation answers as `set` sets it, each followed by what it received.
fn received_while<A, O>(suite: &Suite<A, O>, api: A, set: fn(bool), logs: Logs) -> Vec<String> {
    driven_while(suite, api, set, logs).into_lines()
}

/// Returns the limit drive's lines on `objects`, less the calling glue's own calls (`extra`), and what is wrong of the drive.
///
/// Each list is at its limit, or one `past` it. A suite of no limit drives none.
fn limits_received<A, O>(
    suite: &Suite<A, O>,
    objects: &O,
    past: bool,
    logs: Logs,
    extra: &[(&str, &str)],
) -> (Vec<String>, Vec<Finding>) {
    let answers = Answers::reading(logs);
    let driven = (suite.drive_limits)(objects, &answers, past, logs.lists);
    let lines = answers
        .into_lines()
        .iter()
        .map(|line| without_extra(line, limit_line_place(line), extra))
        .collect();
    (
        lines,
        if suite.limits.is_empty() {
            Vec::new()
        } else {
            driven.wrong()
        },
    )
}

/// Returns what is wrong of each list at a glue's limit through both glues, `api`'s, beside `reference`'s own.
///
/// At the limit every call reaches the implementation, and every answer and element is what the same call made directly gives; one past it
/// the implementation receives nothing, and the call answers as a glue's refusal does.
fn limits_wrong<A, O, R, P>(
    suite: &Suite<A, O>,
    api: A,
    of_the_reference: &Suite<R, P>,
    reference: R,
    logs: Logs,
    extra: &[(&str, &str)],
) -> Vec<Finding> {
    let (wanted, mut found) = with_objects(of_the_reference, reference, |objects| {
        (of_the_reference.make_many)(objects);
        limits_received(of_the_reference, objects, false, logs, &[])
    });
    let [got, past] = with_objects(suite, api, |objects| {
        (suite.make_many)(objects);
        [false, true].map(|past| {
            let (lines, wrong) = limits_received(suite, objects, past, logs, extra);
            found.extend(wrong);
            lines
        })
    });
    found.extend(not_as_many(&got, &wanted));
    found.extend(compare_limits(&wanted, &got, &past, suite.limits));
    found
}

/// Returns what is wrong of a run of `suite` on `api`, served and called through both glues, beside `reference`, called directly.
///
/// Every answer and every argument received is what the same call made directly gives, but for what `design` names, which is so. The same
/// holds while the implementation answers otherwise, and of each list at a glue's limit.
pub fn differences_through_both_glues<A, O, R, P>(
    suite: &Suite<A, O>,
    api: impl Fn() -> A,
    of_the_reference: &Suite<R, P>,
    reference: impl Fn() -> R,
    logs: Logs,
    design: &Design<'_>,
) -> Vec<String> {
    let mut found = driven(suite, api(), None).0.wrong();
    let (wanted, misplaced) = driven(of_the_reference, reference(), Some(logs))
        .1
        .into_placed();
    let got = driven(suite, api(), Some(logs)).1.into_lines();
    let (differing, accepted) = compare_received(&got, &wanted, design.refused, design.extra);
    found.extend(
        misplaced
            .iter()
            .map(|(label, logged)| Said::LoggedAsAnother.of(label, logged)),
    );
    found.extend(not_as_many(&got, &wanted).into_iter().chain(differing));
    found.extend(needless(
        &got,
        &wanted,
        &accepted,
        design.refused,
        design.extra,
    ));
    for (what, through, directly, refused) in design.others {
        let wanted = received_while(of_the_reference, reference(), *directly, logs);
        let got = received_while(suite, api(), *through, logs);
        let (differing, accepted) = compare_otherwise(&got, &wanted, refused, design.extra);
        let wrong = not_as_many(&got, &wanted)
            .into_iter()
            .chain(differing)
            .chain(needless(&got, &wanted, &accepted, refused, &[]));
        found.extend(wrong.map(|finding| finding.during(what)));
    }
    found.extend(limits_wrong(
        suite,
        api(),
        of_the_reference,
        reference(),
        logs,
        design.extra,
    ));
    told(found)
}

/// Returns each call of the suite's drives of the recorder `api` that is not whole, and no exception says why (whole.rs `differences`).
pub fn calls_not_whole<A, O>(suite: &Suite<A, O>, api: impl Fn() -> A, logs: Logs) -> Vec<String> {
    let lines = driven(suite, api(), Some(logs)).1.into_lines();
    let (limits, made) = with_objects(suite, api(), |objects| {
        let made = (suite.objects_made)(objects);
        (suite.make_many)(objects);
        (limits_received(suite, objects, false, logs, &[]).0, made)
    });
    whole::differences(suite.alias, &lines, &limits, &made)
}

/// Returns each value of the drives of `api` that C between its two glues reads otherwise by the header's own names.
///
/// `logs` are the implementation's, each call's followed by C's notes of it. The drives are one of known values, and one of each of `others`,
/// in which the implementation answers otherwise.
pub fn misread_by_the_header<A, O>(
    suite: &Suite<A, O>,
    api: impl Fn() -> A,
    logs: Logs,
    others: &[fn(bool)],
) -> Vec<String> {
    let known = driven(suite, api(), Some(logs)).1;
    let drives: Vec<_> = std::iter::once(known)
        .chain(
            others
                .iter()
                .map(|set| driven_while(suite, api(), *set, logs)),
        )
        .map(Answers::into_lines_and_every)
        .collect();
    documented::differences(suite.alias, &drives)
}

/// Returns each answer of the recorder `api` that is not what each of `others` asks of it (otherwise.rs `differences`).
pub fn answers_not_otherwise<A, O>(
    suite: &Suite<A, O>,
    api: impl Fn() -> A,
    logs: Logs,
    others: [fn(bool); otherwise::DRIVES],
) -> Vec<String> {
    otherwise::differences(
        suite.alias,
        &others.map(|set| received_while(suite, api(), set, logs)),
    )
}

/// Returns each answer of the recorder `api`, of those the suite compares, that is not its known values.
pub fn answers_not_known<A, O>(suite: &Suite<A, O>, api: A) -> Vec<String> {
    told(answers_unknown(&answers_of(suite, api)))
}

/// The recorder's answers to the methods the suite compares no answer of.
#[derive(Clone, Copy, Debug)]
pub struct NotCompared<'a> {
    /// The text of each method's answer (recorder.rs), and the methods of no result, whose calls are logged.
    pub answers: &'a [(&'a str, &'a str)],
    pub logged: &'a [&'a str],
    /// The methods of a kind the suite makes no object of.
    pub unmade: &'a [&'a str],
}

/// Returns what is wrong of the recorder `api`'s answers to the methods the suite compares no answer of, which `held` lists.
///
/// No comparison through both glues sees these. The logs are the whole process's: a second drive's calls are each logged as one more, as the
/// first's are.
pub fn answers_not_compared<A, O>(
    suite: &Suite<A, O>,
    api: impl Fn() -> A,
    logs: Logs,
    held: NotCompared<'_>,
) -> Vec<String> {
    let NotCompared {
        answers,
        logged,
        unmade,
    } = held;
    let named: Vec<&str> = answers
        .iter()
        .map(|(place, _)| *place)
        .chain(logged.iter().copied())
        .chain(unmade.iter().copied())
        .collect();
    let mut found = whole::held_otherwise(suite.alias, &named);
    for _ in 0..DRIVES_OF_ONE_LOG {
        let (every, placed, misplaced) = driven(suite, api(), Some(logs)).1.into_every();
        found.extend(answers_held(&every, answers, logged, unmade));
        found.extend(not_logged(&every, logged, &placed, &misplaced));
    }
    told(found)
}

/// How many drives one after another a log is read in: a call logged at the first alone is seen.
const DRIVES_OF_ONE_LOG: usize = 2;

#[cfg(test)]
#[path = "drives_tests.rs"]
mod drives_tests;
