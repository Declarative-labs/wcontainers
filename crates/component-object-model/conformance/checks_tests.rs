//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Each condition of the suite's checks on its own results (checks.rs), made to decide the outcome by lines written here:
//! every expected value is the one the check's documentation states, worked out by hand.

use super::*;

/// The method of every made-up line here.
const PLACE: &str = "I::M";
/// A second method, whose name does not start with `PLACE`'s.
const OTHER: &str = "J::N";
/// What `PLACE`'s calls limit.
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

#[test]
fn the_line_counts_are_through_both_glues_then_directly() {
    let got = lines(&["a", "b", "c"]);
    let wanted = lines(&["a"]);
    let report = compare_limits(&wanted, &got, &[], &[]);
    assert_eq!(report.lengths, (3, 1));
    assert_eq!(
        report,
        LimitReport {
            lengths: (3, 1),
            ..LimitReport::default()
        }
    );
}

#[test]
fn equal_lines_at_the_limit_differ_in_nothing() {
    let at_limit = vec![reached()];
    let report = compare_limits(
        &at_limit,
        &at_limit,
        &refused_past(REFUSED),
        &one_limit(Some(REFUSED), false),
    );
    assert_eq!(
        report,
        LimitReport {
            lengths: (1, 1),
            ..LimitReport::default()
        }
    );
}

#[test]
fn a_line_changed_at_the_limit_differs_under_its_label() {
    let wanted = vec![reached(), "x".to_string()];
    let got = vec![received("[\"I::M(a=2)\"]"), "x".to_string()];
    let report = compare_limits(
        &wanted,
        &got,
        &refused_past(REFUSED),
        &one_limit(Some(REFUSED), false),
    );
    assert_eq!(
        report.differing,
        vec![format!(
            "0: through both glues {}, directly {}",
            got[0], wanted[0]
        )]
    );
    assert_eq!(report.differing_labels, vec![limit_label(PLACE, WHAT)]);
    assert_eq!(report.unreached, Vec::<String>::new());
    assert_eq!(report.wrong_past, Vec::<String>::new());
}

#[test]
fn a_line_noted_under_another_label_through_both_glues_differs_under_that_label() {
    // The line through both glues is of the same call, but noted under what another call limits: `differing_labels`
    // holds the label the glues noted it under, the line through both glues' own.
    let wanted = vec![reached()];
    let got = vec![format!(
        "{}{RECEIVED}[\"I::M(a=1)\"]",
        limit_label(PLACE, "count D")
    )];
    let report = compare_limits(&wanted, &got, &[], &[]);
    assert_eq!(
        report.differing,
        vec![format!(
            "0: through both glues {}, directly {}",
            got[0], wanted[0]
        )]
    );
    assert_eq!(report.differing_labels, vec!["I::M count D".to_string()]);
}

#[test]
fn a_differing_line_is_shown_to_its_first_three_hundred_characters() {
    let long = "y".repeat(301);
    let report = compare_limits(&lines(&["x"]), &[long], &[], &[]);
    assert_eq!(
        report.differing,
        vec![format!(
            "0: through both glues {}, directly x",
            "y".repeat(300)
        )]
    );
}

#[test]
fn a_call_whose_implementation_received_nothing_at_the_limit_is_unreached() {
    let at_limit = vec![received("[]")];
    let report = compare_limits(
        &at_limit,
        &at_limit,
        &refused_past(REFUSED),
        &one_limit(Some(REFUSED), false),
    );
    assert_eq!(report.unreached, vec![limit_label(PLACE, WHAT)]);
    assert_eq!(report.wrong_past, Vec::<String>::new());
}

#[test]
fn a_call_whose_implementation_received_another_method_at_the_limit_is_unreached() {
    let at_limit = vec![received("[\"J::N(a=1)\"]")];
    let report = compare_limits(
        &at_limit,
        &at_limit,
        &refused_past(REFUSED),
        &one_limit(Some(REFUSED), false),
    );
    assert_eq!(report.unreached, vec![limit_label(PLACE, WHAT)]);
}

#[test]
fn a_call_reached_only_under_another_label_is_unreached() {
    let at_limit = vec![format!(
        "{}{RECEIVED}[\"I::M(a=1)\"]",
        limit_label(PLACE, "count D")
    )];
    let report = compare_limits(
        &at_limit,
        &at_limit,
        &refused_past(REFUSED),
        &one_limit(Some(REFUSED), false),
    );
    assert_eq!(report.unreached, vec![limit_label(PLACE, WHAT)]);
}

#[test]
fn a_call_reached_only_directly_at_the_limit_is_unreached() {
    // Whether the call reached the implementation is read from the lines through both glues.
    let wanted = vec![reached()];
    let got = vec![received("[]")];
    let report = compare_limits(
        &wanted,
        &got,
        &refused_past(REFUSED),
        &one_limit(Some(REFUSED), false),
    );
    assert_eq!(report.unreached, vec![limit_label(PLACE, WHAT)]);
    let report = compare_limits(
        &got,
        &wanted,
        &refused_past(REFUSED),
        &one_limit(Some(REFUSED), false),
    );
    assert_eq!(report.unreached, Vec::<String>::new());
}

#[test]
fn a_call_is_found_past_the_limit_by_its_whole_label_and_not_by_a_longer_one() {
    // Two counts of one method, the second's name the first's and more: each call one past the limit is found by its
    // label and what the implementation received, never by the longer label's line.
    let longer = "count CD";
    let limits = [
        (PLACE, WHAT, Some(REFUSED), false),
        (PLACE, longer, Some(REFUSED), false),
    ];
    let at_limit = vec![
        reached(),
        format!("{}{RECEIVED}[\"I::M(a=1)\"]", limit_label(PLACE, longer)),
    ];
    let past = vec![
        format!("{PLACE} -> {REFUSED}"),
        format!("{}{RECEIVED}[\"I::M(a=2)\"]", limit_label(PLACE, longer)),
        format!("{PLACE} -> {REFUSED}"),
        received("[]"),
    ];
    let report = compare_limits(&at_limit, &at_limit, &past, &limits);
    assert_eq!(
        report.wrong_past,
        vec!["I::M count CD: the implementation received something".to_string()]
    );
}

#[test]
fn a_call_with_no_line_one_past_the_limit_is_not_driven() {
    let at_limit = vec![reached()];
    let past = lines(&[&format!("{PLACE} -> {REFUSED}")]);
    let report = compare_limits(
        &at_limit,
        &at_limit,
        &past,
        &one_limit(Some(REFUSED), false),
    );
    assert_eq!(
        report.wrong_past,
        vec![format!("{}: not driven", limit_label(PLACE, WHAT))]
    );
}

#[test]
fn a_call_one_past_the_limit_that_reaches_the_implementation_is_wrong() {
    let at_limit = vec![reached()];
    let past = vec![format!("{PLACE} -> {REFUSED}"), reached()];
    let report = compare_limits(
        &at_limit,
        &at_limit,
        &past,
        &one_limit(Some(REFUSED), false),
    );
    assert_eq!(
        report.wrong_past,
        vec![format!(
            "{}: the implementation received something",
            limit_label(PLACE, WHAT)
        )]
    );
}

#[test]
fn a_call_asked_how_many_first_may_reach_the_implementation_one_past_the_limit() {
    let at_limit = vec![reached()];
    let past = vec![format!("{PLACE} -> {REFUSED}"), reached()];
    let report = compare_limits(&at_limit, &at_limit, &past, &one_limit(Some(REFUSED), true));
    assert_eq!(report.wrong_past, Vec::<String>::new());
}

#[test]
fn a_call_one_past_the_limit_with_another_answer_is_wrong() {
    let at_limit = vec![reached()];
    let past = refused_past("Ok(())");
    let report = compare_limits(
        &at_limit,
        &at_limit,
        &past,
        &one_limit(Some(REFUSED), false),
    );
    assert_eq!(
        report.wrong_past,
        vec![format!(
            "{}: answered {PLACE} -> Ok(()), not {REFUSED}",
            limit_label(PLACE, WHAT)
        )]
    );
}

#[test]
fn a_call_one_past_the_limit_with_no_answer_line_before_it_is_wrong() {
    let at_limit = vec![reached()];
    let past = vec![received("[]")];
    let report = compare_limits(
        &at_limit,
        &at_limit,
        &past,
        &one_limit(Some(REFUSED), false),
    );
    assert_eq!(
        report.wrong_past,
        vec![format!(
            "{}: answered nothing, not {REFUSED}",
            limit_label(PLACE, WHAT)
        )]
    );
}

#[test]
fn a_call_one_past_the_limit_after_another_line_is_wrong() {
    let at_limit = vec![reached()];
    let past = vec![
        format!("{PLACE} -> {REFUSED}"),
        "J::N wrote [1]".to_string(),
        received("[]"),
    ];
    let report = compare_limits(
        &at_limit,
        &at_limit,
        &past,
        &one_limit(Some(REFUSED), false),
    );
    assert_eq!(
        report.wrong_past,
        vec![format!(
            "{}: answered J::N wrote [1], not {REFUSED}",
            limit_label(PLACE, WHAT)
        )]
    );
}

#[test]
fn the_bytes_a_call_wrote_are_passed_over_to_its_answer() {
    let at_limit = vec![reached()];
    let past = vec![
        format!("{PLACE} -> {REFUSED}"),
        format!("{PLACE} wrote [1]"),
        format!("{PLACE} wrote [2]"),
        received("[]"),
    ];
    let report = compare_limits(
        &at_limit,
        &at_limit,
        &past,
        &one_limit(Some(REFUSED), false),
    );
    assert_eq!(report.wrong_past, Vec::<String>::new());
}

#[test]
fn bytes_written_with_no_answer_before_them_answer_nothing() {
    let at_limit = vec![reached()];
    let past = vec![format!("{PLACE} wrote [1]"), received("[]")];
    let report = compare_limits(
        &at_limit,
        &at_limit,
        &past,
        &one_limit(Some(REFUSED), false),
    );
    assert_eq!(
        report.wrong_past,
        vec![format!(
            "{}: answered nothing, not {REFUSED}",
            limit_label(PLACE, WHAT)
        )]
    );
}

#[test]
fn a_call_of_no_refused_answer_is_not_held_to_one() {
    let at_limit = vec![reached()];
    let past = vec!["anything".to_string(), received("[]")];
    let report = compare_limits(&at_limit, &at_limit, &past, &one_limit(None, false));
    assert_eq!(report.wrong_past, Vec::<String>::new());
}

#[test]
fn each_call_is_compared_on_its_own_lines() {
    let limits = [
        (PLACE, WHAT, Some(REFUSED), false),
        (OTHER, WHAT, Some("Ok(())"), false),
    ];
    let other_received = format!("{}{RECEIVED}", limit_label(OTHER, WHAT));
    let at_limit = vec![reached(), format!("{other_received}[\"J::N(b=1)\"]")];
    let past = vec![
        format!("{PLACE} -> {REFUSED}"),
        received("[]"),
        format!("{OTHER} -> Ok(())"),
        format!("{other_received}[]"),
    ];
    let report = compare_limits(&at_limit, &at_limit, &past, &limits);
    assert_eq!(
        report,
        LimitReport {
            lengths: (2, 2),
            ..LimitReport::default()
        }
    );
    let wrong = vec![
        format!("{PLACE} -> {REFUSED}"),
        received("[]"),
        format!("{OTHER} -> {REFUSED}"),
        format!("{other_received}[]"),
    ];
    let report = compare_limits(&at_limit, &at_limit, &wrong, &limits);
    assert_eq!(
        report.wrong_past,
        vec![format!(
            "{}: answered {OTHER} -> {REFUSED}, not Ok(())",
            limit_label(OTHER, WHAT)
        )]
    );
}

#[test]
fn a_label_is_the_method_then_what_is_limited() {
    assert_eq!(limit_label(PLACE, WHAT), "I::M count C");
    assert_eq!(limit_line_label(&received("[]")), "I::M count C");
    assert_eq!(limit_line_label("I::M count C"), "I::M count C");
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
        differing,
        vec!["3: through both glues J::N -> 3, directly J::N -> 2".to_string()]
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
        differing,
        vec![format!(
            "0: through both glues {}, directly {}",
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
    assert_eq!(differing, Vec::<String>::new());
    assert_eq!(accepted, lines(&["J::N", "I::M", "J::N"]));
}

/// Where the implementation answers otherwise, a method named may differ in any line, and no other in one.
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
    let differing = lines(&[
        "0: through both glues I::M -> 2, directly I::M -> 1",
        "1: through both glues I::M on K: the implementation received [3], directly I::M on K: the implementation received [2]",
    ]);
    assert_eq!(
        compare_otherwise(&got, &wanted, &[OTHER], &[]),
        (differing, vec![OTHER.to_string()])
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

/// An object held is named by its place among those of its kind asked first, and one first met in a call by the order made, so that a
/// reversed list differs.
#[test]
fn each_object_is_numbered_by_its_place_within_its_kind() {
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
    assert_eq!(numbered(&mut met, &lines(&["#K@12y"])), ["#K@0y"]);
}

/// The objects held are the first made first, and past the last the last again.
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
        [held.at(0), held.at(1), held.at(2)],
        [Some(&'a'), Some(&'b'), Some(&'b')]
    );
}

/// The steps run are told once, in order.
#[test]
fn the_steps_run_are_told_in_order_and_once() {
    ran("one");
    ran("two");
    assert_eq!(steps_run(), ["one", "two"]);
    assert_eq!(steps_run(), Vec::<String>::new());
}

/// The run through both glues is these drives, each once, those of other answers by what SUITE_ANSWERS says of them.
#[test]
fn the_steps_are_the_six_drives_of_the_run() {
    assert_eq!(
        STEPS,
        [
            "each method answers",
            "each answer and argument compared",
            "each method failing",
            "each method answering nothing",
            "each list of objects one short",
            "each list at its limit"
        ]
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
fn the_last_value_digit_is_after_the_bracket_and_outside_identities() {
    assert_eq!(last_value_digit("I1::M(a=12, b=#K@34)"), Some((9, '2')));
    assert_eq!(last_value_digit("I::M(#K@3)"), None);
    assert_eq!(last_value_digit("I::M3"), None);
    assert_eq!(last_value_digit("I1::M(#K@3)"), None);
    assert_eq!(last_value_digit("I::M(#K@3 5)"), Some((10, '5')));
    assert_eq!(
        last_value_digit("I::M(a=7, b=#K11::L@34, c=x) on #K11::L@35"),
        Some((7, '7')),
        "no digit of a kind's name"
    );
}

#[test]
fn each_change_changes_every_line_as_it_says() {
    let given = lines(&["I::M(a=12)", "J::N(#K@3)"]);
    assert_eq!(changed(Change::Unchanged, given.clone()), given);
    assert_eq!(
        changed(Change::DigitChanged, given.clone()),
        lines(&["I::M(a=13)", "J::N(#K@3)NoInterface::NoMethod"])
    );
    assert_eq!(
        changed(Change::DigitChanged, lines(&["I::M(a=9)"])),
        lines(&["I::M(a=:)"])
    );
    assert_eq!(
        changed(Change::CharacterAdded, given.clone()),
        lines(&[
            "I::M(a=12)NoInterface::NoMethod",
            "J::N(#K@3)NoInterface::NoMethod"
        ])
    );
    assert_eq!(
        changed(Change::PlaceRenamed, given.clone()),
        lines(&["NoInterface::NoMethod(a=12)", "NoInterface::NoMethod(#K@3)"])
    );
    assert_eq!(
        changed(Change::PlaceLengthened, given.clone()),
        lines(&[
            "I::MNoInterface::NoMethod(a=12)",
            "J::NNoInterface::NoMethod(#K@3)"
        ])
    );
    assert_eq!(
        changed(Change::LineAdded, given),
        lines(&["I::M(a=12)", "J::N(#K@3)", "NoInterface::NoMethod()"])
    );
    assert_eq!(
        changed(Change::LineAdded, Vec::new()),
        lines(&["NoInterface::NoMethod()"])
    );
    assert_eq!(
        changed(Change::PlaceRenamed, lines(&["no bracket"])),
        lines(&["no bracket"])
    );
    assert_eq!(
        changed(Change::PlaceLengthened, lines(&["no bracket"])),
        lines(&["no bracket"])
    );
}

/// Only what the implementation received is changed, each line it logged, and one is added to none.
#[test]
fn what_was_received_is_changed_line_by_line() {
    let given = vec![
        "I::M -> 1".to_string(),
        received("[\"I::M(a=1)\", \"J::N(b=2)\"]"),
        received("[]"),
    ];
    assert_eq!(received_changed(Change::Unchanged, &given), given);
    assert_eq!(
        received_changed(Change::DigitChanged, &given),
        [
            "I::M -> 1".to_string(),
            received("[\"I::M(a=2)\", \"J::N(b=3)\"]"),
            received("[]")
        ]
    );
    assert_eq!(
        received_changed(Change::LineAdded, &given),
        [
            "I::M -> 1".to_string(),
            received("[\"I::M(a=1)\", \"J::N(b=2)\", \"NoInterface::NoMethod()\"]"),
            received("[\"NoInterface::NoMethod()\"]")
        ]
    );
}

#[test]
fn only_a_refused_answer_line_is_changed() {
    let past = vec![
        format!("{PLACE} -> {REFUSED}"),
        received("[]"),
        format!("{PLACE} -> Ok(())"),
        format!("{OTHER} -> {REFUSED}"),
    ];
    let limits = [
        (PLACE, WHAT, Some(REFUSED), false),
        (OTHER, WHAT, None, false),
    ];
    assert_eq!(
        answers_changed(&past, &limits),
        vec![
            format!("{PLACE} -> {REFUSED}{NO_PLACE}"),
            received("[]"),
            format!("{PLACE} -> Ok(())"),
            format!("{OTHER} -> {REFUSED}")
        ]
    );
}

#[test]
fn a_drive_counts_each_call_by_how_it_ended() {
    let mut driven = Driven::default();
    driven.attempt(|| true);
    driven.attempt(|| false);
    driven.attempt(|| false);
    driven.attempt(|| panic!("a planted panic"));
    assert_eq!(
        driven,
        Driven {
            again: 0,
            called: 2,
            skipped: 2,
            panicked: 1
        }
    );
    // A call made in two rounds is made again in the second, called or not.
    let mut twice = Driven::default();
    known::in_rounds(|| twice.attempt(|| known::KnownValues::new().truth()));
    assert_eq!(
        twice,
        Driven {
            again: 1,
            called: 1,
            skipped: 1,
            panicked: 0
        }
    );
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
fn an_answer_of_one_number_is_the_first_known_value_whatever_bytes_the_method_wrote() {
    let lines = lines(&[
        "I::M -> Ok(2)",
        "J::N -> 3",
        "J::N wrote [2, 3]",
        "I::M -> Ok(Hdc(1))",
        "I::M -> Desc { a: 1 }",
        "I::M wrote [1]",
        "J::N -> 2",
        "I::M wrote [1]",
        "J::N -> Ok(Hdc(2))",
    ]);
    assert_eq!(
        not_first_known_values(&lines),
        (
            5,
            vec!["J::N -> 3".to_string(), "I::M -> Ok(Hdc(1))".to_string()]
        )
    );
    assert_eq!(not_first_known_values(&[]), (0, Vec::new()));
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

/// The first bytes a call writes are of the first number drawn, 2, and each other's of the next: 1 + (2 + 29 * at) % 126, worked out by hand.
#[test]
fn written_bytes_are_the_known_bytes_of_the_numbers_drawn() {
    let noted = lines(&[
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
    ]);
    let (written, other) = not_known_bytes(&noted);
    assert_eq!(written, 6);
    assert_eq!(
        other,
        vec![noted[4].clone(), noted[5].clone(), noted[8].clone()]
    );
    assert_eq!(not_known_bytes(&lines(&["I::M -> 2"])), (0, Vec::new()));
}

#[test]
fn an_answer_holds_only_where_it_is_its_places_text_exactly() {
    let lines = lines(&[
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
    let report = held_answers(&lines, &[(PLACE, "(None, [])"), (OTHER, "Ok(Hdc(1))")]);
    assert_eq!(
        report,
        HeldReport {
            answered: 10,
            unreached: Vec::new(),
            other: vec![
                lines[2].clone(),
                lines[3].clone(),
                lines[4].clone(),
                lines[5].clone(),
                lines[9].clone(),
                lines[10].clone(),
                lines[11].clone()
            ]
        }
    );
    assert_eq!(held_answers(&lines, &[]), HeldReport::default());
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
    let places = [PLACE, OTHER, "K::O", "K::OP", "L::P"];
    // K::O is answered by no line; J::N's call was misplaced; L::P's call was not held (another kind's label was).
    assert_eq!(
        not_logged(&answers, &places, &held, &misplaced),
        vec!["K::O".to_string(), answers[2].clone(), answers[5].clone()]
    );
    // Every call held and none misplaced.
    assert_eq!(
        not_logged(&answers, &[PLACE, "K::OP"], &held, &[]),
        Vec::<String>::new()
    );
    // A call held on one kind holds no call of another kind.
    assert_eq!(
        not_logged(&answers, &[PLACE], &held[..1], &[]),
        vec![answers[1].clone()]
    );
    // A call of a place not listed is not looked at.
    assert_eq!(
        not_logged(&answers, &["K::OP"], &held[3..4], &[]),
        Vec::<String>::new()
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
fn a_place_no_line_answers_is_unreached() {
    let lines = lines(&[
        "I::M on K: not called, for want of an object",
        "I::MN on K -> 1",
        "J::N on K -> Err(HResult(-2147467263))",
        "K::O wrote [1]",
    ]);
    let report = held_answers(
        &lines,
        &[(PLACE, "Ok(())"), (OTHER, "Err(HResult(-2147467263))")],
    );
    assert_eq!(
        report,
        HeldReport {
            answered: 1,
            unreached: vec!["I::M".to_string()],
            other: Vec::new()
        }
    );
    assert_eq!(
        unreached(&lines, &["I::M", "J::N", "K::O", "I::MN"]),
        vec!["I::M".to_string(), "K::O".to_string()]
    );
}

/// Checks that a call named as differing by design, or as the glue's own, is told where the drive calls it and it explains nothing.
#[test]
fn a_difference_named_and_not_there_is_told() {
    let received = |place: &str, calls: &str| {
        format!("{place} on api::Kind: the implementation received [{calls}]")
    };
    let wanted = [received(PLACE, "\"I::M()\"")];
    let extra = [(PLACE, "K::P(a=true)")];
    let got = |calls: &str| [received(PLACE, calls)];
    assert_eq!(
        needless(
            &got("\"K::P(a=true)\", \"I::M()\""),
            &wanted,
            &[PLACE.to_string()],
            &[PLACE],
            &extra
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        needless(
            &got("\"I::M()\""),
            &wanted,
            &[PLACE.to_string()],
            &[PLACE],
            &extra
        ),
        ["I::M is received without K::P(a=true)"]
    );
    assert_eq!(
        needless(&got("\"K::P(a=true)\""), &wanted, &[], &[PLACE], &extra),
        ["I::M does not differ"]
    );
    // (Another API's suite calls it, not this one's.)
    assert_eq!(
        needless(&got(""), &wanted, &[], &[OTHER], &[(OTHER, "K::P()")]),
        Vec::<String>::new()
    );
}

/// Checks that a line of the limit drive is of the method its first word names, whichever kind of line it is.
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
