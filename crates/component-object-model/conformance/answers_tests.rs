//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of what a drive notes of each call, on calls made up here.

use super::super::known::KnownValues;
use super::super::made_up::{DATA, LOGS, MadeUp, PRIORITY, Wrong, forget};
use super::super::said::told;
use super::*;

const LABEL: &str = "ID3D11Resource::GetEvictionPriority on direct3d_11::Buffer";

/// Returns what is noted of the call `call` labeled `LABEL`, compared or not, by a drive that reads the logs: the compared lines, every
/// answer, the calls held, and those misplaced.
fn noted(
    compared: bool,
    call: impl Fn(&Answers, &str) -> bool,
) -> (Vec<String>, Vec<String>, Vec<String>, Vec<(String, String)>) {
    forget();
    let answers = Answers::reading(LOGS);
    one_call(&mut Driven::default(), &answers, LABEL, compared, |label| {
        call(&answers, label)
    });
    let lines = answers.lines.borrow().clone();
    let (every, held, misplaced) = answers.into_every();
    (lines, every, held, misplaced)
}

/// Calls `PRIORITY` of an implementation wrong as `wrong` says, and notes its answer as a suite does.
fn ask(answers: &Answers, label: &str, wrong: Wrong) -> bool {
    let answer = MadeUp::wrong(wrong).priority();
    answers.every(format!("{label} -> {answer}"));
    answers.push(format!("{PRIORITY} -> {answer}"));
    true
}

const RECEIVED_LINE: &str = "ID3D11Resource::GetEvictionPriority on direct3d_11::Buffer: the implementation received [\"ID3D11Resource::GetEvictionPriority() on #direct3d_11::Buffer@0\"]";

#[test]
fn a_call_is_noted_with_its_answer_and_what_was_received() {
    let answered = vec![format!("{LABEL} -> 2")];
    let held = vec![LABEL.to_string()];
    assert_eq!(
        noted(true, |answers, label| ask(answers, label, Wrong::Nothing)),
        (
            vec![format!("{PRIORITY} -> 2"), RECEIVED_LINE.to_string()],
            answered.clone(),
            held.clone(),
            Vec::new()
        )
    );
    assert_eq!(
        noted(false, |answers, label| ask(answers, label, Wrong::Nothing)).0,
        [format!("{PRIORITY} -> 2")],
        "one not compared is not asked what was received"
    );
    // Skipped, panicked, and answered with nothing logged.
    let nothing = format!("{LABEL}: the implementation received []");
    assert_eq!(
        noted(true, |_, _| false),
        (
            vec![nothing.clone()],
            vec![format!("{LABEL}: not called, for want of an object")],
            Vec::new(),
            Vec::new()
        )
    );
    assert_eq!(
        noted(true, |_, _| panic!("a planted panic")).1,
        [format!("{LABEL}: panicked")]
    );
}

#[test]
fn a_call_logged_as_another_methods_is_misplaced() {
    let another = |answers: &Answers, label: &str| {
        MadeUp::default().set_data(&[1]);
        ask(answers, label, Wrong::Nothing)
    };
    assert_eq!(
        noted(true, another).3,
        [],
        "its own call is among those logged"
    );
    let misplaced = noted(true, |_, _| {
        MadeUp::default().set_data(&[1]);
        true
    });
    assert_eq!(misplaced.2, [LABEL]);
    let [(label, logged)] = misplaced.3.as_slice() else {
        panic!("one misplaced, not {:?}", misplaced.3)
    };
    assert!(
        label == LABEL
            && logged.contains(DATA)
            && logged.ends_with("of its own place false, one new call of it logged false"),
        "{logged}"
    );
    // The calls before this one are none of it.
    let after = noted(true, |answers, label| {
        MadeUp::default().set_data(&[1]);
        MadeUp::default().priority();
        ask(answers, label, Wrong::Nothing)
    });
    assert!(
        after.3[0]
            .1
            .ends_with("of its own place true, one new call of it logged false")
    );
}

/// A call of a Boolean is made in two rounds: each notes what is compared, and the first alone the implementation's own answer.
#[test]
fn a_call_of_two_rounds_notes_its_own_answer_once() {
    let of = |last: bool| {
        noted(true, move |answers, label| {
            let truth = KnownValues::new().truth();
            (truth || last) && ask(answers, label, Wrong::Nothing)
        })
    };
    let (lines, every, held, _) = of(true);
    assert_eq!(
        (lines.len(), every, held),
        (4, vec![format!("{LABEL} -> 2")], vec![LABEL.to_string(); 2])
    );
    assert_eq!(
        of(false).1,
        [format!("{LABEL} -> 2")],
        "skipped in the second round, which the first's answer stands for"
    );
}

#[test]
fn a_drive_that_reads_no_log_notes_answers_alone() {
    forget();
    let answers = Answers::default();
    answers.meet(|| unreachable!("no object is asked which it is"));
    assert!(!answers.asks() && Answers::reading(LOGS).asks());
    one_call(&mut Driven::default(), &answers, LABEL, true, |label| {
        ask(&answers, label, Wrong::Nothing)
    });
    one_limit(&mut Driven::default(), &answers, "I::M count C", || {});
    assert_eq!(answers.into_lines(), [format!("{PRIORITY} -> 2")]);
}

#[test]
fn a_limit_notes_what_was_received_under_its_label() {
    forget();
    let answers = Answers::reading(LOGS);
    answers.meet(|| {
        MadeUp::default().priority();
    });
    let mut driven = Driven::default();
    MadeUp::default().set_data(&[1]);
    one_limit(&mut driven, &answers, "I::M count C", || {
        MadeUp::default().priority();
    });
    one_limit(&mut driven, &answers, "I::M count D", || {
        panic!("a planted panic")
    });
    assert_eq!(told(driven.wrong()), ["1 calls panicked"]);
    assert_eq!(
        answers.into_lines(),
        [
            "I::M count C: the implementation received [\"ID3D11Resource::GetEvictionPriority() on #direct3d_11::Buffer@0\"]",
            "I::M count D: the implementation received []"
        ]
    );
}

/// An object met before the drive is named by its place among those of its kind met, and one that is not as new.
#[test]
fn an_object_is_named_by_those_met() {
    thread_local! {
        static LOGGED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }
    let log = |object: u32| {
        LOGGED.with_borrow_mut(|logged| logged.push(format!("I::Get() on #a::Kind@{object}")))
    };
    let answers = Answers::reading(Logs {
        logged: || LOGGED.with_borrow(Vec::len),
        since: |from| LOGGED.with_borrow(|logged| logged[from..].to_vec()),
        ..LOGS
    });
    log(5);
    answers.meet(|| [9, 5].into_iter().for_each(log));
    one_limit(&mut Driven::default(), &answers, "I::M", || {
        [5, 9, 7].into_iter().for_each(log)
    });
    assert_eq!(
        answers.into_lines(),
        [
            "I::M: the implementation received [\"I::Get() on #a::Kind@1\", \"I::Get() on #a::Kind@0\", \"I::Get() on #a::Kind@new0\"]"
        ]
    );
}

#[test]
fn the_bytes_a_method_wrote_are_noted_whole() {
    let answers = Answers::default();
    let mut lent = bytes();
    assert_eq!(lent.len(), 256);
    lent.write_at(
        &mut wcontainers_memory_write_logs::memory_writer::MemoryWriter::new(),
        1,
        &[7],
    );
    answers.bytes(PRIORITY, &lent);
    let mut whole = [0_u8; 256];
    whole[1] = 7;
    assert_eq!(
        answers.into_lines(),
        [format!("{PRIORITY} wrote {whole:?}")]
    );
}

#[test]
fn each_summary_shows_its_own_form() {
    assert_eq!(
        [
            ok("1".to_string()),
            some("1".to_string()),
            err(0x8000_4001_u32),
            err(-1_i32)
        ],
        ["Ok(1)", "Some(1)", "Err(0x80004001)", "Err(0xffffffff)"]
    );
    let two = || vec!["1".to_string(), "2".to_string()];
    assert_eq!(
        [list(two()), tuple(two()), mapped(3, 4)],
        [
            "[1, 2]",
            "(1, 2)",
            "MappedSubresource { row_pitch: 3, depth_pitch: 4 }"
        ]
    );
    assert_eq!((AN_OBJECT, NONE), ("an object", "None"));
    assert!(answered(1));
}
