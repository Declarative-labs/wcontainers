//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of what each drive holds: an implementation right, and one wrong in one thing during one drive alone, which that drive tells.

use std::cell::Cell;

use super::super::made_up::{
    CERTIFICATE, DATA, EXTRA, LIMITED, LOGS, MOST, MadeUp, PRIORITY, REFUSED, Wrong,
    answer_failures, answer_nothing, forget, suite,
};
use super::*;

/// Makes an implementation at each asking, the one for the drive at `at` of a run through both glues wrong as `wrong` says.
fn wrong_at(at: usize, wrong: Wrong, glued: bool) -> impl Fn() -> MadeUp {
    let made = Cell::new(0);
    move || {
        let now = made.replace(made.get() + 1);
        MadeUp {
            wrong: if now == at { wrong } else { Wrong::Nothing },
            glued,
        }
    }
}

/// The drives of an implementation through both glues, in the order made, by what it is made for.
const EVERY_METHOD: usize = 0;
const EVERY_ANSWER: usize = 1;
const FAILING: usize = 2;
const NOTHING: usize = 3;
const LIMITS: usize = 4;
/// Those of the reference: one fewer, since only the answers and the limits are compared.
const REFERENCE_ANSWERS: usize = 0;
const REFERENCE_LIMITS: usize = 3;
/// A drive never made.
const NEVER: usize = usize::MAX;

const DESIGN: Design<'static> = Design {
    refused: &[],
    extra: &[(PRIORITY, EXTRA), (DATA, EXTRA)],
    others: &[
        ("failing", answer_failures, answer_failures, &[]),
        ("nothing", answer_nothing, answer_nothing, &[]),
    ],
};

/// Returns what a run through both glues tells of an implementation wrong during the drive at `at`, beside a right one.
fn told_of(at: usize, wrong: Wrong) -> Vec<String> {
    differences_through_both_glues(
        &suite(),
        wrong_at(at, wrong, true),
        &suite(),
        wrong_at(NEVER, wrong, false),
        LOGS,
        &DESIGN,
    )
}

/// Returns what a run through both glues tells of a right implementation beside a reference wrong during its drive at `at`.
fn told_beside(at: usize, wrong: Wrong) -> Vec<String> {
    differences_through_both_glues(
        &suite(),
        wrong_at(NEVER, wrong, true),
        &suite(),
        wrong_at(at, wrong, false),
        LOGS,
        &DESIGN,
    )
}

/// Returns what a run through both glues tells of a right implementation, `design` what is said to differ.
fn told_by(design: &Design<'_>) -> Vec<String> {
    differences_through_both_glues(
        &suite(),
        || MadeUp::through_glues(Wrong::Nothing),
        &suite(),
        MadeUp::default,
        LOGS,
        design,
    )
}

/// Returns whether each of `told` holds one of `parts`, and each part is held.
fn holds(told: &[String], parts: &[&str]) -> bool {
    told.iter()
        .all(|line| parts.iter().any(|part| line.contains(part)))
        && parts
            .iter()
            .all(|part| told.iter().any(|line| line.contains(part)))
}

#[test]
fn a_right_implementation_differs_in_nothing() {
    assert_eq!(told_of(NEVER, Wrong::Nothing), Vec::<String>::new());
    assert_eq!(
        every_method_answers(&suite(), MadeUp::default()),
        Vec::<String>::new()
    );
}

#[test]
fn a_call_that_panics_is_told_of_each_drive_of_its_own() {
    assert_eq!(told_of(EVERY_METHOD, Wrong::Panics), ["1 calls panicked"]);
    assert_eq!(
        every_method_answers(&suite(), MadeUp::wrong(Wrong::Panics)),
        ["1 calls panicked"]
    );
    // At the limit and one past it, and of the reference at the limit alone.
    assert_eq!(
        told_of(LIMITS, Wrong::Panics)
            .iter()
            .filter(|line| *line == "1 calls panicked")
            .count(),
        2
    );
    assert_eq!(
        told_beside(REFERENCE_LIMITS, Wrong::Panics)
            .iter()
            .filter(|line| *line == "1 calls panicked")
            .count(),
        1
    );
}

#[test]
fn a_drive_of_no_call_is_told() {
    assert_eq!(
        told_of(EVERY_METHOD, Wrong::MakesNothing),
        ["a drive that skipped 3 called no method"]
    );
    assert_eq!(
        every_method_answers(&suite(), MadeUp::wrong(Wrong::MakesNothing)),
        ["a drive that skipped 3 called no method"]
    );
}

#[test]
fn an_answer_or_an_argument_that_differs_is_told_by_the_drive_it_differs_in() {
    let priority = |what: &str| {
        format!(
            "{what}{PRIORITY} -> 3 for {PRIORITY} -> 2 is not what the call made directly gives"
        )
    };
    assert_eq!(told_of(EVERY_ANSWER, Wrong::AnswersAnother), [priority("")]);
    assert_eq!(
        told_of(FAILING, Wrong::AnswersAnother),
        [priority("failing: ")]
    );
    let received = |line: &String| {
        line.contains("[21, 23]")
            && line.contains(" for ")
            && line.contains("[21, 22]")
            && line.ends_with("is not what the call made directly gives")
    };
    for (at, what) in [
        (EVERY_ANSWER, "ID3D11Device::"),
        (FAILING, "failing: "),
        (NOTHING, "nothing: "),
    ] {
        let told = told_of(at, Wrong::ReceivesAnother);
        assert!(
            told.len() == 1 && received(&told[0]) && told[0].starts_with(what),
            "{told:?}"
        );
    }
    let written = told_of(EVERY_ANSWER, Wrong::WritesAnother);
    assert!(
        written.len() == 1 && written[0].starts_with(&format!("{CERTIFICATE} wrote [4, 33")),
        "{written:?}"
    );
}

#[test]
fn a_call_left_out_at_the_end_is_told_by_the_numbers_of_lines() {
    // Each call notes its answer and what was received, and the last the bytes it wrote too.
    for (at, what) in [
        (EVERY_ANSWER, ""),
        (FAILING, "failing: "),
        (NOTHING, "nothing: "),
    ] {
        assert_eq!(
            told_of(at, Wrong::LeavesOneOut),
            [format!(
                "{what}4 and 7 are the numbers of lines through both glues and directly"
            )]
        );
    }
}

#[test]
fn a_call_logged_as_another_methods_is_told_of_the_reference() {
    let told = told_beside(REFERENCE_ANSWERS, Wrong::LogsNoCall);
    assert!(
        told.len() == 1
            && told[0].starts_with(&format!("{DATA} on direct3d_11::Device received "))
            && told[0].ends_with("is not its one call in both of the implementation's logs"),
        "{told:?}"
    );
}

#[test]
fn a_difference_said_and_not_there_is_told_by_each_drive() {
    let refused = &[DATA] as &[&str];
    assert_eq!(
        told_by(&Design { refused, ..DESIGN }),
        [format!("{DATA} is said to differ by design, and does not")]
    );
    let failing: [OtherAnswers<'_>; 1] = [("failing", answer_failures, answer_failures, refused)];
    assert_eq!(
        told_by(&Design {
            others: &failing,
            ..DESIGN
        }),
        [format!(
            "failing: {DATA} is said to differ by design, and does not"
        )]
    );
    let extra = &[(PRIORITY, EXTRA), (DATA, EXTRA), (DATA, "I::Get()")];
    assert_eq!(
        told_by(&Design { extra, ..DESIGN }),
        [format!(
            "{DATA} I::Get() is received without the call said to be the calling glue's own"
        )]
    );
    // And without the glue's own call named, the lines of each drive that holds it differ: two of each drive of every method, and the one at the limit,
    // whose first call received is another.
    let told = told_by(&Design {
        extra: &[],
        ..DESIGN
    });
    let starts = [
        "ID3D11Resource::GetEvictionPriority on ",
        "ID3D11Device::SetPrivateData on ",
        "failing: ID3D11Resource",
        "failing: ID3D11Device",
        "nothing: ID3D11Resource",
        "nothing: ID3D11Device",
        "ID3D11Device::SetPrivateData count DataSize: ",
        "ID3D11Device::SetPrivateData count DataSize does not reach ",
    ];
    assert!(
        told.len() == starts.len()
            && told
                .iter()
                .zip(starts)
                .all(|(line, start)| line.starts_with(start)),
        "{told:?}"
    );
}

#[test]
fn an_implementation_is_set_otherwise_for_each_drive_as_the_design_says() {
    // Failing through both glues alone: each method that may fail differs, and by design does.
    let others = |refused: &'static [&'static str]| {
        [(
            "failing",
            answer_failures as fn(bool),
            (|_| {}) as fn(bool),
            refused,
        )]
    };
    let told = told_by(&Design {
        others: &others(&[]),
        ..DESIGN
    });
    assert_eq!(told, [("Err(HResult(-7))", DATA), ("Err(HResult(-8))", CERTIFICATE)].map(|(failure, place)| format!("failing: {place} -> {failure} for {place} -> Ok(()) is not what the call made directly gives")));
    assert_eq!(
        told_by(&Design {
            others: &others(&[DATA, CERTIFICATE]),
            ..DESIGN
        }),
        Vec::<String>::new()
    );
    // Directly alone, and none of it left set for the drive after.
    let directly = [(
        "failing",
        (|_| {}) as fn(bool),
        answer_failures as fn(bool),
        &[] as &[&str],
    )];
    assert_eq!(
        told_by(&Design {
            others: &directly,
            ..DESIGN
        })
        .len(),
        2
    );
    assert_eq!(told_by(&DESIGN), Vec::<String>::new());
}

#[test]
fn each_limit_is_held_at_it_and_one_past_it() {
    let at = |told: Vec<String>, what: &str| {
        assert!(
            told.len() == 1
                && told[0].starts_with(&format!("{DATA} {LIMITED}"))
                && told[0].ends_with(what),
            "{told:?}"
        )
    };
    at(
        told_of(LIMITS, Wrong::TakesMore)
            .into_iter()
            .filter(|line| line.contains(" reaches "))
            .collect(),
        "reaches the implementation one past a limit",
    );
    at(
        told_of(LIMITS, Wrong::AnswersMoreOtherwise),
        "is not how a glue refuses it one past a limit",
    );
    let refused = told_of(LIMITS, Wrong::RefusesTheLimit);
    assert!(
        holds(
            &refused,
            &[
                "does not reach the implementation at a limit",
                "is not what the call made directly gives at a limit"
            ]
        ),
        "{refused:?}"
    );
    let received = told_of(LIMITS, Wrong::ReceivesAnother);
    assert!(
        received.len() == 1
            && received[0].contains("[9, 9, 9, 10]")
            && received[0].ends_with("is not what the call made directly gives at a limit"),
        "{received:?}"
    );
    // A suite of no limit holds none, though its drive makes no call.
    let none = || Suite {
        limits: &[],
        drive_limits: |_, _, _, _| Driven::default(),
        ..suite()
    };
    assert_eq!(
        differences_through_both_glues(
            &none(),
            || MadeUp::through_glues(Wrong::Nothing),
            &none(),
            MadeUp::default,
            LOGS,
            &DESIGN
        ),
        Vec::<String>::new()
    );
    // The numbers of lines, of a drive that notes one line more.
    let more = Suite {
        drive_limits: |api, answers, past, lists| {
            let driven = (suite().drive_limits)(api, answers, past, lists);
            answers.push("more".to_string());
            driven
        },
        ..suite()
    };
    assert_eq!(
        differences_through_both_glues(
            &more,
            || MadeUp::through_glues(Wrong::Nothing),
            &suite(),
            MadeUp::default,
            LOGS,
            &DESIGN
        ),
        ["3 and 2 are the numbers of lines through both glues and directly"]
    );
}

#[test]
fn the_objects_are_met_before_each_drive() {
    let unmet = || Suite {
        ask_all: |_| {},
        ..suite()
    };
    let told = differences_through_both_glues(
        &unmet(),
        || MadeUp::through_glues(Wrong::Nothing),
        &suite(),
        MadeUp::default,
        LOGS,
        &DESIGN,
    );
    let named = |line: &String| {
        line.contains("direct3d_11::Buffer@0") && line.contains("direct3d_11::Buffer@1")
    };
    assert!(
        told.len() == 3
            && told.iter().all(named)
            && ["ID3D11Resource", "failing: ", "nothing: "]
                .iter()
                .zip(&told)
                .all(|(start, line)| line.starts_with(start)),
        "{told:?}"
    );
}

#[test]
fn the_lists_at_a_limit_are_driven_on_as_many_objects_as_they_name() {
    thread_local! {
        static MADE: Cell<usize> = const { Cell::new(0) };
    }
    let counting = || Suite {
        make_many: |_| MADE.set(MADE.get() + 1),
        ..suite()
    };
    assert_eq!(
        differences_through_both_glues(
            &counting(),
            || MadeUp::through_glues(Wrong::Nothing),
            &counting(),
            MadeUp::default,
            LOGS,
            &DESIGN
        ),
        Vec::<String>::new()
    );
    assert_eq!(MADE.get(), 2);
    calls_not_whole(&counting(), MadeUp::default, LOGS);
    assert_eq!(MADE.get(), 3);
}

/// Returns what of `told` is of the methods made up here.
fn of_these(told: Vec<String>) -> Vec<String> {
    let keys = [PRIORITY, DATA, CERTIFICATE].map(super::super::method_key);
    told.into_iter()
        .filter(|line| keys.iter().any(|key| line.split(' ').next() == Some(key)))
        .collect()
}

#[test]
fn a_recorder_s_drives_are_held_to_the_interfaces() {
    let not_whole =
        |suite: &Suite<MadeUp, MadeUp>| of_these(calls_not_whole(suite, MadeUp::default, LOGS));
    // (The made-up suite drives no list none, and one method on one of the kinds that answer it.)
    let known = not_whole(&suite());
    assert!(
        known
            .iter()
            .all(|line| line.contains("is not called with each list none")
                || line.starts_with("id3d11resource::getevictionpriority ")),
        "{known:?}"
    );
    let unlimited = Suite {
        drive_limits: |_, _, _, _| Driven::default(),
        ..suite()
    };
    assert!(
        not_whole(&unlimited).contains(
            &"id3d11device::setprivatedata data is never as long as a limit, and nothing says why"
                .to_string()
        )
    );
    let idle = Suite {
        drive: |_, _| Driven::default(),
        ..suite()
    };
    assert!(not_whole(&idle).contains(
        &"id3d11device::setprivatedata is not compared, and nothing says why".to_string()
    ));
    let unmade = Suite {
        objects_made: |_| Vec::new(),
        ..suite()
    };
    assert!(
        calls_not_whole(&unmade, MadeUp::default, LOGS)
            .contains(&"direct3d11::buffer is never made, and nothing says why".to_string())
    );
    assert!(
        calls_not_whole(&suite(), MadeUp::default, LOGS)
            .contains(&"direct3d11::cryptosession is made once, and nothing says why".to_string())
    );
}

#[test]
fn what_c_reads_otherwise_is_told_of_each_drive() {
    // C's notes of a call, of one method alone, stand after the call in the logs.
    let noting = Logs {
        since: |from| {
            let notes = |line: &String| {
                if line.starts_with(PRIORITY) {
                    [
                        format!("C in {PRIORITY} This=object 176"),
                        format!("C out {PRIORITY} return=2"),
                    ]
                    .to_vec()
                } else {
                    Vec::new()
                }
            };
            (LOGS.since)(from)
                .into_iter()
                .flat_map(|line| [vec![line.clone()], notes(&line)].concat())
                .collect()
        },
        ..LOGS
    };
    let told = |wrong: Wrong, logs: Logs, others: &[fn(bool)]| {
        of_these(misread_by_the_header(
            &suite(),
            || MadeUp::wrong(wrong),
            logs,
            others,
        ))
    };
    let not_read = |place: &str| {
        format!(
            "{} is no call C is asked for by its documented name, and nothing says why",
            super::super::method_key(place)
        )
    };
    let unlogged = [CERTIFICATE, DATA].map(not_read);
    assert_eq!(
        told(Wrong::Nothing, LOGS, &[]),
        [CERTIFICATE, DATA, PRIORITY].map(not_read)
    );
    assert_eq!(told(Wrong::Nothing, noting, &[]), unlogged);
    let priority = super::super::method_key(PRIORITY);
    let otherwise = [
        format!(
            "{priority} return=2 is handed out, and is no part of what is answered, and nothing says why"
        ),
        format!(
            "{priority} the answer is no value C reads of those handed out, in their order, and nothing says why"
        ),
    ];
    let both = [&unlogged[..], &otherwise].concat();
    assert_eq!(told(Wrong::AnswersAnother, noting, &[]), both);
    // Where it is asked to answer nothing it answers zero, and C notes 2 all the same.
    assert_eq!(told(Wrong::Nothing, noting, &[answer_nothing]), both);
}

#[test]
fn a_recorder_answers_otherwise_as_each_drive_asks() {
    let told = |wrong: Wrong| {
        of_these(answers_not_otherwise(
            &suite(),
            || MadeUp::wrong(wrong),
            LOGS,
            [answer_failures, answer_nothing, |_| {}],
        ))
    };
    assert_eq!(told(Wrong::Nothing), Vec::<String>::new());
    assert!(holds(
        &told(Wrong::NeverFails),
        &[
            "id3d11device::setprivatedata the answer does not fail",
            "id3d11cryptosession::getcertificate the answer does not fail"
        ]
    ));
    assert_eq!(
        told(Wrong::FailsAsAnother),
        [
            "id3d11cryptosession::getcertificate the answer fails with another method's code, and nothing says why"
        ]
    );
    assert_eq!(
        told(Wrong::AnswersAnother),
        ["id3d11resource::getevictionpriority the answer is not nothing, and nothing says why"]
    );
}

#[test]
fn a_recorder_s_answers_are_its_known_values() {
    let told = |wrong: Wrong| answers_not_known(&suite(), MadeUp::wrong(wrong));
    assert_eq!(told(Wrong::Nothing), Vec::<String>::new());
    assert_eq!(
        told(Wrong::AnswersZero),
        [
            format!("{PRIORITY} -> 0 holds a zero"),
            format!("{PRIORITY} -> 0 is one number, and not the first known value")
        ]
    );
    assert_eq!(
        told(Wrong::AnswersAnother),
        [format!(
            "{PRIORITY} -> 3 is one number, and not the first known value"
        )]
    );
    let written = told(Wrong::WritesAnother);
    assert!(
        written.len() == 1 && written[0].ends_with("is not the known bytes of the number drawn"),
        "{written:?}"
    );
    let idle = Suite {
        drive: |_, _| Driven::default(),
        ..suite()
    };
    assert_eq!(
        answers_not_known(&idle, MadeUp::default()),
        ["the recorder answers no call"]
    );
}

/// Returns what is told of the recorder's answers `held` lists: of each answer and call, and of what the lists name by its key.
fn told_of_the_held(
    wrong: Wrong,
    answers: &[(&str, &str)],
    logged: &[&str],
    unmade: &[&str],
) -> (Vec<String>, Vec<String>) {
    forget();
    let told = answers_not_compared(
        &suite(),
        || MadeUp::wrong(wrong),
        LOGS,
        NotCompared {
            answers,
            logged,
            unmade,
        },
    );
    told.into_iter()
        .partition(|line| line.starts_with(char::is_uppercase))
}

#[test]
fn an_answer_no_drive_compares_is_the_recorders() {
    let told = |wrong: Wrong, answers: &[(&str, &str)], logged: &[&str], unmade: &[&str]| {
        told_of_the_held(wrong, answers, logged, unmade).0
    };
    assert_eq!(
        told(Wrong::Nothing, &[(PRIORITY, "2")], &[DATA], &["I::M"]),
        Vec::<String>::new()
    );
    assert_eq!(
        told(Wrong::AnswersAnother, &[(PRIORITY, "2")], &[], &[]),
        vec![
            format!(
                "{PRIORITY} on direct3d_11::Buffer -> 3 is not the text of the recorder's answer"
            );
            2
        ]
    );
    assert_eq!(
        told(Wrong::LogsNoCall, &[], &[DATA], &[]),
        vec![format!("{DATA} on direct3d_11::Device is a call not logged as its own"); 2]
    );
    assert_eq!(
        told(Wrong::LogsOneCallAlone, &[], &[PRIORITY], &[]),
        [format!(
            "{PRIORITY} on direct3d_11::Buffer is a call not logged as its own"
        )],
        "of the second drive alone"
    );
    assert_eq!(
        told(Wrong::Nothing, &[("I::M", "1")], &["J::N"], &[]),
        ["I::M is answered by no call", "J::N is answered by no call"].repeat(2)
    );
    assert_eq!(
        told(Wrong::Nothing, &[], &[], &[PRIORITY, "I::M"]),
        vec![format!("{PRIORITY} is of a kind the suite makes none of, and is reached"); 2]
    );
}

#[test]
fn the_answers_held_by_name_are_those_no_drive_compares() {
    let told = |answers: &[(&str, &str)], logged: &[&str], unmade: &[&str]| {
        told_of_the_held(Wrong::Nothing, answers, logged, unmade).1
    };
    let compared = |place: &str| {
        format!(
            "{} is compared by a drive, and held as if by none",
            super::super::method_key(place)
        )
    };
    let not_held =
        "id3d11buffer::getdesc is compared by no drive, and its answer is held by none".to_string();
    for told in [
        told(&[(PRIORITY, "2")], &[], &[]),
        told(&[], &[PRIORITY], &[]),
        told(&[], &[], &[PRIORITY]),
    ] {
        assert!(
            told.contains(&compared(PRIORITY)) && told.contains(&not_held),
            "{told:?}"
        );
    }
    let told = told(&[("ID3D11Buffer::GetDesc", "")], &[], &[]);
    assert!(!told.contains(&not_held) && !told.contains(&compared(PRIORITY)));
}

#[test]
fn the_answers_a_test_reads_are_the_drives() {
    assert_eq!(
        answers_of(&suite(), MadeUp::default())[..2],
        [format!("{PRIORITY} -> 2"), format!("{DATA} -> Ok(())")]
    );
    assert_eq!(
        every_answer_of(&suite(), MadeUp::default()),
        [
            format!("{PRIORITY} on direct3d_11::Buffer -> 2"),
            format!("{DATA} on direct3d_11::Device -> Ok(())"),
            format!("{CERTIFICATE} on direct3d_11::CryptoSession -> Ok(())")
        ]
    );
    assert_eq!(
        every_answer_of(&suite(), MadeUp::wrong(Wrong::Panics))[0],
        format!("{PRIORITY} on direct3d_11::Buffer: panicked")
    );
    assert_eq!(
        (MOST, REFUSED),
        (4, "Err(HResult(-2147024809))"),
        "E_INVALIDARG, as winerror.h documents it"
    );
}
