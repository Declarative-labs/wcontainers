//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Each condition of the suite's checks on its own results (checks.rs), made to decide the outcome by lines written here.

use super::*;

/// The method of every made-up line here.
const PLACE: &str = "I::M";
/// A second method, whose name does not start with `PLACE`'s.
const OTHER: &str = "J::N";
const WHAT: &str = "count C";
/// The answer a glue's refusal of `PLACE` gives.
const REFUSED: &str = "Err(HResult(-2147024809))";

fn lines(each: &[&str]) -> Vec<String> {
    each.iter().map(|line| (*line).to_string()).collect()
}

/// `PLACE`'s limit drive line of what the implementation received, `list` the list's text.
fn received(list: &str) -> String {
    format!("{}{RECEIVED}{list}", limit_label(PLACE, WHAT))
}

/// One call of `PLACE`, with `answer` its refused answer and `asked_first` as given.
fn one_limit(answer: Option<&'static str>, asked_first: bool) -> [Limit<'static>; 1] {
    [(PLACE, WHAT, answer, asked_first)]
}

/// The lines one past the limit of a call that answered `answer` and reached nothing.
fn refused_past(answer: &str) -> Vec<String> {
    vec![format!("{PLACE} -> {answer}"), received("[]")]
}

/// At the limit: the line the implementation received of its own method.
fn reached() -> String {
    received("[\"I::M(a=1)\"]")
}

/// Returns what is told of `limits`, whose lines are `at` directly and through both glues, and `past` one past each.
fn limited(at: [&[String]; 2], past: &[String], limits: &[Limit<'_>]) -> Vec<String> {
    said::told(compare_limits(at[0], at[1], past, limits))
}

const UNREACHED: &str = "I::M count C does not reach the implementation at a limit";
const REACHED_PAST: &str = "I::M count C reaches the implementation one past a limit";

#[test]
fn a_call_at_its_limit_is_the_same_and_reaches_the_implementation() {
    let (right, past, one) = (
        [reached()],
        refused_past(REFUSED),
        one_limit(Some(REFUSED), false),
    );
    let told = |wanted: &[String], got: &[String]| limited([wanted, got], &past, &one);
    assert_eq!(told(&right, &right), Vec::<String>::new());
    let another = [received("[\"I::M(a=2)\"]")];
    assert_eq!(
        told(&right, &another),
        [format!(
            "{} for {} is not what the call made directly gives at a limit",
            another[0], right[0]
        )]
    );
    // Nothing received, another method's call, and a call under another label reach no implementation, whatever both drives note.
    let under_another = format!("{}{RECEIVED}[\"I::M(a=1)\"]", limit_label(PLACE, "count D"));
    for lines in [
        received("[]"),
        received("[\"J::N(a=1)\"]"),
        received("[\"I::MN(a=1)\"]"),
        under_another,
    ] {
        assert_eq!(told(&[lines.clone()], &[lines]), [UNREACHED]);
    }
    // It is read from the lines through both glues.
    assert!(
        told(&right, &[received("[]")]).contains(&UNREACHED.to_string())
            && !told(&[received("[]")], &right).contains(&UNREACHED.to_string())
    );
    // A line of many characters is shown to its first three hundred.
    let long = [format!("{}{}", reached(), "y".repeat(300))];
    let start = long[0].chars().take(300).collect::<String>();
    assert_eq!(
        told(&right, &long),
        [format!(
            "{start} for {} is not what the call made directly gives at a limit",
            right[0]
        )]
    );
}

#[test]
fn a_call_one_past_its_limit_answers_a_refusal_and_reaches_no_implementation() {
    let right = [reached()];
    let told = |past: &[String], answer: Option<&'static str>, asked_first: bool| {
        limited([&right, &right], past, &one_limit(answer, asked_first))
    };
    let answered = |answer: &str| {
        format!("I::M count C {answer} is not how a glue refuses it one past a limit")
    };
    assert_eq!(
        told(&refused_past(REFUSED), Some(REFUSED), false),
        Vec::<String>::new()
    );
    assert_eq!(
        told(&[format!("{PLACE} -> {REFUSED}")], Some(REFUSED), false),
        ["I::M count C is not driven one past a limit"]
    );
    let reaching = [format!("{PLACE} -> {REFUSED}"), reached()];
    assert_eq!(told(&reaching, Some(REFUSED), false), [REACHED_PAST]);
    assert_eq!(
        told(&reaching, Some(REFUSED), true),
        Vec::<String>::new(),
        "asked how many first"
    );
    assert_eq!(
        told(&refused_past("Ok(())"), Some(REFUSED), false),
        [answered("I::M -> Ok(())")]
    );
    assert_eq!(
        told(&[received("[]")], Some(REFUSED), false),
        ["I::M count C is not how a glue refuses it one past a limit"],
        "no answer"
    );
    assert_eq!(
        told(&["anything".to_string(), received("[]")], None, false),
        Vec::<String>::new(),
        "no answer is asked of it"
    );
    // What the call wrote is passed over to its answer, and another method's line is none of it.
    let after = |line: &str| {
        [
            format!("{PLACE} -> {REFUSED}"),
            line.to_string(),
            received("[]"),
        ]
    };
    assert_eq!(
        told(&after("I::M wrote [1]"), Some(REFUSED), false),
        Vec::<String>::new()
    );
    assert_eq!(
        told(&after("J::N wrote [1]"), Some(REFUSED), false),
        [answered("J::N wrote [1]")]
    );
    assert_eq!(
        told(
            &["I::M wrote [1]".to_string(), received("[]")],
            Some(REFUSED),
            false
        )
        .len(),
        1,
        "bytes with no answer before them"
    );
}

/// Checks that each of two calls, of two counts of one method and of two methods, is held by its own lines.
#[test]
fn a_call_is_found_by_its_whole_label() {
    let longer = |list: &str| format!("{}{RECEIVED}{list}", limit_label(PLACE, "count CD"));
    let limits = [
        (PLACE, WHAT, Some(REFUSED), false),
        (PLACE, "count CD", Some(REFUSED), false),
    ];
    let at = [reached(), longer("[\"I::M(a=1)\"]")];
    let refusal = format!("{PLACE} -> {REFUSED}");
    assert_eq!(
        limited(
            [&at, &at],
            &[
                refusal.clone(),
                longer("[\"I::M(a=2)\"]"),
                refusal.clone(),
                received("[]")
            ],
            &limits
        ),
        ["I::M count CD reaches the implementation one past a limit"]
    );
    let other = |list: &str| format!("{}{RECEIVED}{list}", limit_label(OTHER, WHAT));
    let limits = [
        (PLACE, WHAT, Some(REFUSED), false),
        (OTHER, WHAT, Some("Ok(())"), false),
    ];
    let at = [reached(), other("[\"J::N(b=1)\"]")];
    let past = |answer: &str| {
        [
            refusal.clone(),
            received("[]"),
            format!("{OTHER} -> {answer}"),
            other("[]"),
        ]
    };
    assert_eq!(
        limited([&at, &at], &past("Ok(())"), &limits),
        Vec::<String>::new()
    );
    assert_eq!(
        limited([&at, &at], &past(REFUSED), &limits),
        [format!(
            "J::N count C J::N -> {REFUSED} is not how a glue refuses it one past a limit"
        )]
    );
}

#[test]
fn two_drives_note_as_many_lines() {
    let of = |got: usize, wanted: usize| {
        not_as_many(&vec![String::new(); got], &vec![String::new(); wanted])
            .map(|finding| finding.to_string())
    };
    assert_eq!([of(3, 3), of(0, 0)], [None, None]);
    assert_eq!(
        [of(3, 1), of(1, 3)],
        ["3 and 1", "1 and 3"].map(|two| Some(format!(
            "{two} are the numbers of lines through both glues and directly"
        )))
    );
}

#[test]
fn a_place_is_the_label_before_the_kind() {
    assert_eq!(place_of("I::M on api::Kind"), "I::M");
    assert_eq!(place_of("Export"), "Export");
}

#[test]
fn a_line_of_the_place_then_its_bracket_is_of_the_place() {
    assert!(of_place("I::M(a=1)", PLACE));
    assert!(!of_place("I::MLonger(a=1)", PLACE));
    assert!(!of_place("J::N(a=1)", PLACE));
    assert!(!of_place("x I::M(a=1)", PLACE));
}

#[test]
fn a_call_that_logged_no_argument_is_not_held() {
    assert_eq!(placement(PLACE, &[], 0, 0), Placement::NotHeld);
    assert_eq!(placement(PLACE, &[], 0, 1), Placement::NotHeld);
}

#[test]
fn a_call_logged_in_both_logs_under_its_own_place_is_placed() {
    assert_eq!(
        placement(PLACE, &lines(&["J::N(b=1)", "I::M(a=1)"]), 3, 4),
        Placement::Placed
    );
}

#[test]
fn a_call_whose_arguments_are_of_another_place_is_misplaced() {
    let received = lines(&["J::N(b=1)"]);
    assert_eq!(
        placement(PLACE, &received, 3, 4),
        Placement::Misplaced(format!(
            "received {received:?}, of its own place false, one new call of it logged true"
        ))
    );
}

#[test]
fn a_call_whose_arguments_are_of_a_longer_place_is_misplaced() {
    let received = lines(&["I::MLonger(a=1)"]);
    assert_eq!(
        placement(PLACE, &received, 3, 4),
        Placement::Misplaced(format!(
            "received {received:?}, of its own place false, one new call of it logged true"
        ))
    );
}

#[test]
fn a_call_with_no_new_call_in_its_log_is_misplaced() {
    let received = lines(&["I::M(a=1)"]);
    assert_eq!(
        placement(PLACE, &received, 4, 4),
        Placement::Misplaced(format!(
            "received {received:?}, of its own place true, one new call of it logged false"
        ))
    );
}

#[test]
fn a_call_logged_twice_in_its_log_of_calls_is_misplaced() {
    let received = lines(&["I::M(a=1)"]);
    assert_eq!(
        placement(PLACE, &received, 3, 5),
        Placement::Misplaced(format!(
            "received {received:?}, of its own place true, one new call of it logged false"
        ))
    );
    assert_eq!(
        placement(PLACE, &received, usize::MAX, usize::MAX),
        Placement::Misplaced(format!(
            "received {received:?}, of its own place true, one new call of it logged false"
        ))
    );
}

#[test]
fn a_call_of_neither_log_is_misplaced() {
    let received = lines(&["J::N(b=1)"]);
    assert_eq!(
        placement(PLACE, &received, 4, 4),
        Placement::Misplaced(format!(
            "received {received:?}, of its own place false, one new call of it logged false"
        ))
    );
}

#[test]
fn a_place_is_the_text_before_each_mark_of_a_line() {
    assert_eq!(answer_place("I::M -> Ok(1)"), "I::M");
    assert_eq!(answer_place("I::M wrote [1]"), "I::M");
    assert_eq!(answer_place("I::M on api::Kind: not called"), "I::M");
    assert_eq!(
        answer_place("Export: the implementation received []"),
        "Export"
    );
    assert_eq!(answer_place("I::M"), "I::M");
}

#[test]
fn an_extra_call_is_taken_out_wherever_it_stands_and_on_whichever_object() {
    let extra = [(PLACE, "I::Get(on=true)")];
    let line = |logged: &str| format!("{PLACE} on api::Kind{RECEIVED}{logged}");
    let without = |logged: &str| without_extra(&line(logged), PLACE, &extra);
    let own = line("[\"I::M(a=1)\"]");
    assert_eq!(without("[\"I::Get(on=true)\", \"I::M(a=1)\"]"), own);
    assert_eq!(without("[\"I::M(a=1)\", \"I::Get(on=true)\"]"), own);
    assert_eq!(
        without("[\"I::Get(on=true) on #K@3\", \"I::M(a=1)\", \"I::Get(on=true) on #K@4\"]"),
        own
    );
    assert_eq!(without("[\"I::Get(on=true)\"]"), line("[]"));
    assert_eq!(without("[]"), line("[]"));
    // Another call of its name, one that only starts as it does, and one of another place are not it.
    for kept in [
        "[\"I::Get(on=false)\"]",
        "[\"I::Get(on=true), more\"]",
        "[\"an I::Get(on=true)\"]",
    ] {
        assert_eq!(without(kept), line(kept));
    }
    assert_eq!(
        without_extra(&line("[\"I::Get(on=true)\"]"), OTHER, &extra),
        line("[\"I::Get(on=true)\"]")
    );
    assert_eq!(without_extra("I::M -> 1", PLACE, &extra), "I::M -> 1");
}

#[test]
fn the_lines_logged_are_each_whole() {
    assert_eq!(
        logged_lines("[\"I::M(a=1)\", \"J::N(b=[\\\"x\\\", \\\"y\\\"])\"]"),
        ["I::M(a=1)", "J::N(b=[\\\"x\\\", \\\"y\\\"])"]
    );
    assert_eq!(
        [logged_lines("[]"), logged_lines("I::M")],
        [Vec::<&str>::new(), Vec::new()]
    );
}

#[test]
fn a_received_line_of_a_refused_place_differs_by_design() {
    let line = format!("I::M on api::Kind{RECEIVED}[]");
    assert!(refused_by_design(&line, &[PLACE]));
    assert!(!refused_by_design(&line, &[OTHER]));
    assert!(refused_by_design(
        &format!("Export{RECEIVED}[]"),
        &["Export"]
    ));
    assert!(!refused_by_design(
        &format!("ExportLonger{RECEIVED}[]"),
        &["Export"]
    ));
}

#[test]
fn an_answer_line_of_a_refused_place_does_not_differ_by_design() {
    assert!(!refused_by_design("I::M -> Ok(1)", &[PLACE]));
}

#[test]
fn a_received_line_whose_label_starts_with_a_refused_entry_differs_by_design() {
    let entry = "I::M on api::Kind";
    assert!(refused_by_design(
        &format!("I::M on api::Kind{RECEIVED}[]"),
        &[entry]
    ));
    assert!(refused_by_design(
        &format!("I::M on api::Kind with every object element none{RECEIVED}[]"),
        &[entry]
    ));
    assert!(!refused_by_design(
        &format!("I::M on api::KindLonger{RECEIVED}[]"),
        &[entry]
    ));
    assert!(!refused_by_design(
        &format!("x I::M on api::Kind{RECEIVED}[]"),
        &[entry]
    ));
}

#[test]
fn received_lines_are_compared_after_extra_calls_and_refused_places() {
    let wanted = lines(&[
        "I::M -> 1",
        "I::M on K: the implementation received [\"I::M(a=1)\"]",
        "J::N on K: the implementation received [\"J::N(b=1)\"]",
        "J::N -> 2",
    ]);
    let got = lines(&[
        "I::M -> 1",
        "I::M on K: the implementation received [\"I::Get()\", \"I::M(a=1)\"]",
        "J::N on K: the implementation received [\"J::N(b=9)\"]",
        "J::N -> 3",
    ]);
    let (differing, accepted) = compare_received(&got, &wanted, &[OTHER], &[(PLACE, "I::Get()")]);
    assert_eq!(
        said::told(differing),
        ["J::N -> 3 for J::N -> 2 is not what the call made directly gives"]
    );
    assert_eq!(accepted, vec![OTHER.to_string()]);
    let (differing, accepted) = compare_received(&got, &wanted, &[], &[]);
    assert_eq!(differing.len(), 3);
    assert_eq!(accepted, Vec::<String>::new());
}

#[test]
fn an_equal_line_holding_an_extra_call_differs_in_nothing() {
    // Equal lines are the same whatever they hold: an extra call is taken out only of a line that differs.
    let both = lines(&["I::M on K: the implementation received [\"I::Get()\", \"I::M(a=1)\"]"]);
    assert_eq!(
        compare_received(&both, &both, &[], &[(PLACE, "I::Get()")]),
        (Vec::new(), Vec::new())
    );
}

#[test]
fn a_line_differs_by_design_by_the_label_through_both_glues() {
    // The line through both glues is of a refused place, the line made directly of another: refused by design, by the
    // place of the line through both glues.
    let wanted = lines(&["I::M on K: the implementation received []"]);
    let got = lines(&["J::N on K: the implementation received []"]);
    assert_eq!(
        compare_received(&got, &wanted, &[OTHER], &[]),
        (Vec::new(), vec![OTHER.to_string()])
    );
    let (differing, accepted) = compare_received(&wanted, &got, &[OTHER], &[]);
    assert_eq!(
        said::told(differing),
        [format!(
            "{} for {} is not what the call made directly gives",
            wanted[0], got[0]
        )]
    );
    assert_eq!(accepted, Vec::<String>::new());
}

#[test]
fn a_method_differing_by_design_twice_in_a_row_is_named_once() {
    let wanted = lines(&[
        "J::N: the implementation received [1]",
        "J::N: the implementation received [2]",
        "I::M: the implementation received [1]",
        "J::N: the implementation received [3]",
    ]);
    let got = lines(&[
        "J::N: the implementation received [9]",
        "J::N: the implementation received [8]",
        "I::M: the implementation received [7]",
        "J::N: the implementation received [6]",
    ]);
    let (differing, accepted) = compare_received(&got, &wanted, &[OTHER, PLACE], &[]);
    assert_eq!(differing, []);
    assert_eq!(accepted, lines(&["J::N", "I::M", "J::N"]));
}

#[test]
fn a_method_named_may_answer_otherwise_and_no_other() {
    let wanted = lines(&[
        "J::N -> None",
        "J::N on K: the implementation received [1]",
        "I::M -> 1",
        "I::M on K: the implementation received [2]",
        "J::N -> None",
    ]);
    let got = lines(&[
        "J::N -> Some(an object)",
        "J::N on K: the implementation received []",
        "I::M -> 2",
        "I::M on K: the implementation received [3]",
        "J::N -> None",
    ]);
    let (differing, accepted) = compare_otherwise(&got, &wanted, &[OTHER], &[]);
    let told = [
        "I::M -> 2 for I::M -> 1",
        "I::M on K: the implementation received [3] for I::M on K: the implementation received [2]",
    ];
    assert_eq!(
        (said::told(differing), accepted),
        (
            told.map(|two| format!("{two} is not what the call made directly gives"))
                .to_vec(),
            vec![OTHER.to_string()]
        )
    );
    assert_eq!(
        compare_otherwise(&got, &wanted, &[OTHER, PLACE], &[]),
        (Vec::new(), lines(&[PLACE, OTHER]))
    );
    assert_eq!(
        compare_otherwise(&wanted, &wanted, &[OTHER], &[]),
        (Vec::new(), Vec::new())
    );
    // A call of the calling glue's own is taken out here too.
    let extra = lines(&["I::M on K: the implementation received [\"I::Get()\", \"I::M(a=2)\"]"]);
    let without = lines(&["I::M on K: the implementation received [\"I::M(a=2)\"]"]);
    assert_eq!(
        compare_otherwise(&extra, &without, &[], &[(PLACE, "I::Get()")]),
        (Vec::new(), Vec::new())
    );
}

#[test]
fn each_object_is_numbered_by_its_place_within_its_kind() {
    // An object held is named by its place among those of its kind asked first, and one first met in a call by the order made, so that a
    // reversed list differs.
    let mut met = Met::default();
    met.meet(&lines(&[
        "I::Get() on #K@70",
        "I::Get(a=#L@9) on #K@50",
        "J::Get() on #L@70",
        "no object",
    ]));
    assert_eq!(
        numbered(
            &mut met,
            &lines(&["I::M(a=#K@70, b=#K@50, c=#L@70, d=#K@70) on #L@9"])
        ),
        ["I::M(a=#K@0, b=#K@1, c=#L@0, d=#K@0) on #L@new0"]
    );
    assert_eq!(
        numbered(
            &mut met,
            &lines(&["I::M(#K@90, #K@80)", "J::N() on #K@85", "J::N() on #K@50"])
        ),
        [
            "I::M(#K@new2, #K@new0)",
            "J::N() on #K@new1",
            "J::N() on #K@1"
        ]
    );
    assert_eq!(
        numbered(&mut met, &lines(&["J::N() on #K@90"])),
        ["J::N() on #K@new0"],
        "each call's new objects are its own"
    );
    // Objects of a kind none of which was asked are numbered on from call to call.
    assert_eq!(
        numbered(&mut met, &lines(&["(#O@6, #O@5)"])),
        ["(#O@1, #O@0)"]
    );
    assert_eq!(
        numbered(&mut met, &lines(&["(#O@4, #O@6)"])),
        ["(#O@2, #O@1)"]
    );
    // One asked twice keeps its first place, and the next still has its own.
    let mut twice = Met::default();
    twice.meet(&lines(&[
        "I::Get() on #K@7",
        "I::Get() on #K@7",
        "I::Get() on #K@8",
    ]));
    assert_eq!(
        numbered(&mut twice, &lines(&["(#K@7, #K@8)"])),
        ["(#K@0, #K@2)"]
    );
}

#[test]
fn a_line_that_names_no_object_is_kept() {
    let mut met = Met::default();
    assert_eq!(
        numbered(&mut met, &lines(&["no mark", "a # b", "#K@x"])),
        ["no mark", "a # b", "#K@x"]
    );
    assert_eq!(
        numbered(&mut Met::default(), &lines(&["a # b=#K@70, #a::B_2@5"])),
        ["a # b=#K@0, #a::B_2@0"]
    );
    assert_eq!(numbered(&mut met, &lines(&["#K@12y"])), ["#K@0y"]);
}

#[test]
fn held_objects_are_given_in_the_order_made() {
    let mut held = Held::none();
    assert_eq!(
        (
            held.is_none(),
            held.len(),
            held.as_ref(),
            held.get(0),
            held.at(0)
        ),
        (true, 0, None, None, None)
    );
    held.hold('a');
    held.hold('b');
    assert_eq!(
        (held.is_none(), held.len(), held.as_ref()),
        (false, 2, Some(&'a'))
    );
    assert_eq!(
        [held.get(0), held.get(1), held.get(2)],
        [Some(&'a'), Some(&'b'), None]
    );
    assert_eq!(held.iter().collect::<String>(), "ab");
    assert_eq!(
        [held.at(0), held.at(1), held.at(2), held.second()],
        [Some(&'a'), Some(&'b'), Some(&'b'), Some(&'b')]
    );
}

#[test]
fn a_zero_is_seen_in_every_form_of_an_answer() {
    assert!(holds_a_zero("I::M -> 0"));
    assert!(holds_a_zero("I::M -> Ok(Desc { width: 0, depth: 1 })"));
    assert!(holds_a_zero("I::M -> [1, 0.0]"));
    assert!(holds_a_zero("I::M -> Kind(-0)"));
    assert!(holds_a_zero("I::M -> 00"));
}

#[test]
fn no_other_number_reads_as_zero() {
    assert!(!holds_a_zero(
        "I::M -> Ok(Desc { width: 10, depth: 1.5, kind: D3D11 })"
    ));
    assert!(!holds_a_zero("I::M -> 1.0"));
    assert!(!holds_a_zero("I::M -> 1-0"));
    assert!(!holds_a_zero("I::M -> x0"));
    assert!(!holds_a_zero("I::M -> . - .-"));
    assert!(!holds_a_zero(
        "I::M on api::Kind: not called, for want of an object 0"
    ));
    // A zero before the answer is not the answer's.
    assert!(!holds_a_zero("I::0 -> 1"));
}

#[test]
fn a_maker_that_panics_makes_nothing() {
    assert_eq!(made(|| Some(7)), Some(7));
    assert_eq!(made::<u8>(|| None), None);
    assert_eq!(made::<u8>(|| panic!("a planted panic")), None);
}

#[test]
fn a_failure_must_be_negative() {
    use wcontainers_component_object_model::structures::HResult;
    assert!(failure_is_negative::<u8>(Ok(0)));
    assert!(failure_is_negative::<u8>(Err(HResult(-1))));
    assert!(std::panic::catch_unwind(|| failure_is_negative::<u8>(Err(HResult(0)))).is_err());
    assert!(std::panic::catch_unwind(|| failure_is_negative::<u8>(Err(HResult(1)))).is_err());
}

/// A value whose clone is another value: what a glue that copied an object instead of handing it out gives.
#[derive(Debug, PartialEq, Eq)]
struct CopiedOnClone(u8);

impl Clone for CopiedOnClone {
    fn clone(&self) -> CopiedOnClone {
        CopiedOnClone(self.0 + 1)
    }
}

#[test]
fn an_object_must_equal_its_clone() {
    assert!(equals_its_clone(5_u8));
    assert!(std::panic::catch_unwind(|| equals_its_clone(CopiedOnClone(5))).is_err());
}

#[test]
fn every_call_that_panicked_or_noted_nothing_is_noted() {
    assert_eq!(
        every_not_called_line(PLACE, true, 3, 4),
        Some("I::M: panicked".to_string())
    );
    assert_eq!(
        every_not_called_line(PLACE, true, 3, 3),
        Some("I::M: panicked".to_string())
    );
    assert_eq!(
        every_not_called_line(PLACE, false, 3, 3),
        Some("I::M: not called, for want of an object".to_string())
    );
    assert_eq!(every_not_called_line(PLACE, false, 3, 4), None);
}

#[test]
fn what_the_implementation_received_is_numbered_and_each_repeat_in_a_row_once() {
    let mut met = Met::default();
    let logged = lines(&["I::M(#K@4)", "I::M(#K@4)", "J::N(#K@9)", "I::M(#K@4)"]);
    assert_eq!(
        received_line(PLACE, &mut met, &logged),
        format!("I::M{RECEIVED}[\"I::M(#K@0)\", \"J::N(#K@1)\", \"I::M(#K@0)\"]")
    );
    assert_eq!(
        received_line(PLACE, &mut met, &[]),
        format!("I::M{RECEIVED}[]")
    );
}

#[test]
fn an_answer_of_one_number_is_read_in_every_form() {
    assert_eq!(one_number("I::M on api::Kind -> 1"), Some(1));
    assert_eq!(one_number("I::M on api::Kind -> Ok(12)"), Some(12));
    assert_eq!(one_number("I::M on api::Kind -> Ok(Hdc2(3))"), Some(3));
    assert_eq!(one_number("I::M on api::Kind -> Hdc(4)"), Some(4));
}

#[test]
fn no_other_answer_is_one_number() {
    assert_eq!(
        one_number("I::M on api::Kind: not called, for want of an object 1"),
        None
    );
    assert_eq!(one_number("I::M on api::Kind -> Err(5)"), None);
    assert_eq!(one_number("I::M on api::Kind -> Err(HResult(-1))"), None);
    assert_eq!(one_number("I::M on api::Kind -> Ok(())"), None);
    assert_eq!(one_number("I::M on api::Kind -> Ok((1))"), None);
    assert_eq!(one_number("I::M on api::Kind -> Ok(a::B(1))"), None);
    assert_eq!(one_number("I::M on api::Kind -> Ok(Hdc(1)"), None);
    assert_eq!(one_number("I::M on api::Kind -> Ok(Hdc(1x))"), None);
    assert_eq!(one_number("I::M on api::Kind -> Ok(Hdc(+1))"), None);
    assert_eq!(one_number("I::M on api::Kind -> Ok(Hdc())"), None);
    assert_eq!(one_number("I::M on api::Kind -> 1.5"), None);
    assert_eq!(one_number("I::M on api::Kind -> Ok(Desc { a: 1 })"), None);
}

#[test]
fn a_known_byte_is_one_past_the_salt_and_twenty_nine_times_its_place_within_a_hundred_and_twenty_six()
 {
    // recorder.rs `known_byte`: 1 + (salt + 29 * at) % 126, worked out by hand.
    assert_eq!(known_byte(1, 0), 2);
    assert_eq!(known_byte(1, 1), 31);
    assert_eq!(known_byte(1, 4), 118);
    assert_eq!(known_byte(1, 5), 21);
    assert_eq!(known_byte(2, 0), 3);
    assert_eq!(known_byte(0, 13), 126);
    assert_eq!(known_byte(125, 0), 126);
    assert_eq!(known_byte(126, 0), 1);
}

/// Returns what is told of a recorder's `answers`, each by the end of what is said.
fn unknown(answers: &[&str]) -> Vec<String> {
    said::told(answers_unknown(&lines(answers)))
}

#[test]
fn an_answer_of_one_number_is_the_first_known_value_whatever_bytes_the_method_wrote() {
    let told = unknown(&[
        "I::M -> Ok(2)",
        "J::N -> 3",
        "J::N wrote [3, 32]",
        "I::M -> Ok(Hdc(1))",
        "I::M -> Desc { a: 1 }",
        "J::N -> 2",
        "J::N -> Ok(Hdc(2))",
    ]);
    assert_eq!(
        told,
        ["J::N -> 3", "I::M -> Ok(Hdc(1))"]
            .map(|line| format!("{line} is one number, and not the first known value"))
    );
    assert_eq!(
        unknown(&["I::M -> [1, 0]"]),
        ["I::M -> [1, 0] holds a zero"]
    );
    assert_eq!(unknown(&[]), ["the recorder answers no call"]);
}

/// The first bytes a call writes are of the first number drawn, 2, and each other's of the next: 1 + (2 + 29 * at) % 126, worked out by hand.
#[test]
fn written_bytes_are_the_known_bytes_of_the_numbers_drawn() {
    let noted = [
        "I::M -> Ok(())",
        "I::M wrote [3, 32, 61, 90, 119, 22]",
        "I::M wrote [4, 33, 62]",
        "J::N -> Ok(())",
        "J::N wrote [4, 33, 62]",
        "J::N wrote [4, 33, 63]",
        "J::N -> Ok(())",
        "J::N wrote [3, 32]",
        "J::N wrote [4, 33, 62, 0]",
        "J::N -> 2",
    ];
    assert_eq!(
        unknown(&noted),
        [noted[4], noted[5], noted[8]]
            .map(|line| format!("{line} is not the known bytes of the number drawn"))
    );
}

#[test]
fn an_answer_holds_only_where_it_is_its_places_text_exactly() {
    let noted = lines(&[
        "I::M on K -> (None, [])",
        "I::M on K with every object element and optional list none -> (None, [])",
        "I::M on K -> (None, [None])",
        "I::M on K -> (None, [], 0)",
        "I::M on K -> (None, [] )",
        "I::M on K -> (Some(an object), [])",
        "I::M on K: not called, for want of an object",
        "I::MN on K -> 1",
        "J::N on K -> Ok(Hdc(1))",
        "J::N on L -> Ok(Hdc(2))",
        "J::N on K -> Err(HResult(-2147467263))",
        "J::N on K -> Ok(Hdc(1)) ",
        "K::O wrote [1]",
    ]);
    let told = |places: &[(&str, &str)], logged: &[&str], unmade: &[&str]| {
        said::told(answers_held(&noted, places, logged, unmade))
    };
    assert_eq!(
        told(&[(PLACE, "(None, [])"), (OTHER, "Ok(Hdc(1))")], &[], &[]),
        [2, 3, 4, 5, 9, 10, 11]
            .map(|at| format!("{} is not the text of the recorder's answer", noted[at]))
    );
    assert_eq!(told(&[], &[], &[]), Vec::<String>::new());
    // A line that notes a call not made, or bytes, answers nothing.
    let unreached = |place: &str| format!("{place} is answered by no call");
    assert_eq!(
        told(&[("K::O", "1")], &["I::MNO", "I::MN"], &[]),
        [unreached("K::O"), unreached("I::MNO")]
    );
    assert_eq!(
        told(&[], &[], &["K::O", "I::MN"]),
        ["I::MN is of a kind the suite makes none of, and is reached"]
    );
}

#[test]
fn a_call_of_no_result_is_logged_only_where_its_own_call_was_placed() {
    let answers = lines(&[
        "I::M on K -> nothing",
        "I::M on L -> nothing",
        "J::N on K -> nothing",
        "K::O on K: not called, for want of an object",
        "K::OP on K -> nothing",
        "L::P on K -> nothing",
    ]);
    let held = lines(&[
        "I::M on K",
        "I::M on L",
        "J::N on K",
        "K::OP on K",
        "L::P on L",
    ]);
    let misplaced = vec![("J::N on K".to_string(), "logged twice".to_string())];
    let told = |places: &[&str], held: &[String], misplaced: &[(String, String)]| {
        said::told(not_logged(&answers, places, held, misplaced))
    };
    let wrong = |labels: &[&str]| {
        labels
            .iter()
            .map(|label| format!("{label} is a call not logged as its own"))
            .collect::<Vec<_>>()
    };
    // J::N's call was misplaced; L::P's call was not held (another kind's label was); K::O was not called.
    assert_eq!(
        told(&[PLACE, OTHER, "K::O", "K::OP", "L::P"], &held, &misplaced),
        wrong(&["J::N on K", "L::P on K"])
    );
    assert_eq!(told(&[PLACE, "K::OP"], &held, &[]), wrong(&[]));
    assert_eq!(
        told(&[PLACE], &held[..1], &[]),
        wrong(&["I::M on L"]),
        "a call held on one kind holds none of another"
    );
    assert_eq!(
        told(&["K::OP"], &held[3..4], &[]),
        wrong(&[]),
        "a call of a place not listed is not looked at"
    );
}

#[test]
fn a_drive_counts_each_call_by_how_it_ended() {
    let mut driven = Driven::default();
    assert_eq!(
        said::told(driven.wrong()),
        ["a drive that skipped 0 called no method"]
    );
    driven.attempt(|| false);
    assert_eq!(
        said::told(driven.wrong()),
        ["a drive that skipped 1 called no method"]
    );
    driven.attempt(|| true);
    driven.attempt(|| false);
    assert_eq!(
        (driven, driven.wrong()),
        (
            Driven {
                called: 1,
                skipped: 2,
                panicked: 0
            },
            Vec::new()
        )
    );
    driven.attempt(|| panic!("a planted panic"));
    assert_eq!(
        (driven, said::told(driven.wrong())),
        (
            Driven {
                called: 2,
                skipped: 2,
                panicked: 1
            },
            vec!["1 calls panicked".to_string()]
        )
    );
}

#[test]
fn a_drive_holds_the_process_alone_until_its_guard_is_dropped() {
    let elsewhere = || std::thread::scope(|scope| scope.spawn(driving).join().unwrap_or_default());
    assert!(!driving(), "no drive runs before the guard");
    let guard = alone();
    assert!(driving(), "the guard's own thread sees the drive");
    assert!(elsewhere(), "another thread sees the drive");
    drop(guard);
    assert!(!driving(), "no drive runs after the guard is dropped");
    assert!(
        !elsewhere(),
        "another thread sees no drive after the guard is dropped"
    );
    // A drive that panicked holds the guard no more, and the next drive still runs.
    let panicked = std::thread::spawn(|| {
        let _guard = alone();
        panic!("a drive panics while it holds the guard");
    })
    .join();
    assert!(panicked.is_err(), "the drive panicked");
    assert!(!driving(), "no drive runs after one panicked");
    let next = alone();
    assert!(driving(), "the next drive runs");
    drop(next);
    assert!(!driving(), "no drive runs after the next one");
}

#[test]
fn a_difference_named_and_not_there_is_told() {
    let received = |place: &str, calls: &str| {
        format!("{place} on api::Kind: the implementation received [{calls}]")
    };
    let wanted = [received(PLACE, "\"I::M()\"")];
    let extra = [(PLACE, "K::P(a=true)")];
    let got = |calls: &str| [received(PLACE, calls)];
    let told = |calls: &str, accepted: &[String]| {
        said::told(needless(&got(calls), &wanted, accepted, &[PLACE], &extra))
    };
    assert_eq!(
        told("\"K::P(a=true)\", \"I::M()\"", &[PLACE.to_string()]),
        Vec::<String>::new()
    );
    assert_eq!(
        told("\"I::M()\"", &[PLACE.to_string()]),
        ["I::M K::P(a=true) is received without the call said to be the calling glue's own"]
    );
    assert_eq!(
        told("\"K::P(a=true)\"", &[]),
        ["I::M is said to differ by design, and does not"]
    );
    // (Another API's suite calls it, not this one's.)
    assert_eq!(
        needless(&got(""), &wanted, &[], &[OTHER], &[(OTHER, "K::P()")]),
        []
    );
}

#[test]
fn a_line_of_the_limit_drive_is_of_its_first_word() {
    assert_eq!(
        [
            "I::M -> nothing",
            "I::M count C: the implementation received []",
            "I::M wrote [1]",
            "I::M"
        ]
        .map(limit_line_place),
        ["I::M"; 4]
    );
}
