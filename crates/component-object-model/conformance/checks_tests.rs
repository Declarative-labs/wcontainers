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
            "received {received:?}, of its own place false, a new call of it logged true"
        ))
    );
}

#[test]
fn a_call_whose_arguments_are_of_a_longer_place_is_misplaced() {
    let received = lines(&["I::MLonger(a=1)"]);
    assert_eq!(
        placement(PLACE, &received, 3, 4),
        Placement::Misplaced(format!(
            "received {received:?}, of its own place false, a new call of it logged true"
        ))
    );
}

#[test]
fn a_call_with_no_new_call_in_its_log_is_misplaced() {
    let received = lines(&["I::M(a=1)"]);
    assert_eq!(
        placement(PLACE, &received, 4, 4),
        Placement::Misplaced(format!(
            "received {received:?}, of its own place true, a new call of it logged false"
        ))
    );
}

#[test]
fn a_call_of_neither_log_is_misplaced() {
    let received = lines(&["J::N(b=1)"]);
    assert_eq!(
        placement(PLACE, &received, 4, 4),
        Placement::Misplaced(format!(
            "received {received:?}, of its own place false, a new call of it logged false"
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
fn an_extra_call_is_taken_out_first_last_or_alone() {
    let extra = [(PLACE, "I::Get()")];
    assert_eq!(
        without_extra("I::M: x [\"I::Get()\", \"I::M(a=1)\"]", PLACE, &extra),
        "I::M: x [\"I::M(a=1)\"]"
    );
    assert_eq!(
        without_extra("I::M: x [\"I::M(a=1)\", \"I::Get()\"]", PLACE, &extra),
        "I::M: x [\"I::M(a=1)\"]"
    );
    assert_eq!(
        without_extra("I::M: x [\"I::Get()\"]", PLACE, &extra),
        "I::M: x []"
    );
}

#[test]
fn an_extra_call_of_another_place_is_kept() {
    let extra = [(OTHER, "I::Get()")];
    assert_eq!(
        without_extra("I::M: x [\"I::Get()\"]", PLACE, &extra),
        "I::M: x [\"I::Get()\"]"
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

#[test]
fn each_object_is_numbered_by_the_order_met_within_its_kind() {
    let mut met = Vec::new();
    assert_eq!(
        numbered(&mut met, "I::M(a=#K@70, b=#K@50, c=#L@70, d=#K@70)"),
        "I::M(a=#K@0, b=#K@1, c=#L@0, d=#K@0)"
    );
    assert_eq!(numbered(&mut met, "J::N(#K@50)"), "J::N(#K@1)");
    assert_eq!(
        met,
        vec![
            ("K".to_string(), 70),
            ("K".to_string(), 50),
            ("L".to_string(), 70)
        ]
    );
}

#[test]
fn a_mark_that_names_no_object_is_kept() {
    let mut met = Vec::new();
    assert_eq!(numbered(&mut met, "no mark"), "no mark");
    assert_eq!(numbered(&mut met, "a # b"), "a # b");
    assert_eq!(numbered(&mut met, "#K@x, #K@12y"), "#K@x, #K@0y");
    assert_eq!(met, vec![("K".to_string(), 12)]);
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
            called: 2,
            skipped: 2,
            panicked: 1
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
    let mut met = Vec::new();
    let logged = lines(&["I::M(#K@9)", "I::M(#K@9)", "J::N(#K@4)", "I::M(#K@9)"]);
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
fn an_answer_of_one_number_is_the_first_known_value_after_any_salt() {
    let lines = lines(&[
        "I::M -> Ok(1)",
        "J::N -> 2",
        "J::N wrote [2, 3]",
        "I::M -> Ok(Hdc(2))",
        "I::M -> Desc { a: 2 }",
        "I::M wrote [1]",
        "J::N -> 1",
        "I::M wrote [1]",
        "J::N -> 3",
    ]);
    assert_eq!(
        not_first_known_values(&lines),
        (
            5,
            vec!["I::M -> Ok(Hdc(2))".to_string(), "J::N -> 3".to_string()]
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

#[test]
fn written_bytes_are_the_known_bytes_of_the_first_salt() {
    let noted = lines(&[
        "I::M -> Ok(())",
        "I::M wrote [2, 31, 60, 89, 118, 21]",
        "J::N wrote [3, 32, 61]",
        "J::N wrote [2, 31, 61]",
        "J::N wrote [2, 31]",
        "J::N wrote [2, 31, 60, 0]",
        "J::N -> 2",
    ]);
    let (written, other) = not_known_bytes(&noted);
    assert_eq!(written, 5);
    assert_eq!(
        other,
        vec![noted[2].clone(), noted[3].clone(), noted[5].clone()]
    );
    assert_eq!(not_known_bytes(&lines(&["I::M -> 2"])), (0, Vec::new()));
}

#[test]
fn the_numbers_of_an_answer_are_its_words_of_digits_alone() {
    assert_eq!(
        numbers_of(
            "Ok(ModeDesc1 { width: 1, _11: 2.5, rate: Rational(3), d3: [4, 5], x: -6, f: 1.5e3 })"
        ),
        vec!["1", "2.5", "3", "4", "5", "6"]
    );
    assert_eq!(numbers_of("Ok(an object)"), Vec::<&str>::new());
    assert_eq!(numbers_of("a: .5, b: 2."), vec!["2."]);
}

#[test]
fn a_new_source_draws_one_to_the_largest_i8_then_one_again() {
    assert_eq!(drawn_value(0), 1);
    assert_eq!(drawn_value(1), 2);
    assert_eq!(drawn_value(126), 127);
    assert_eq!(drawn_value(127), 1);
    assert_eq!(drawn_value(128), 2);
}

#[test]
fn a_drawn_answer_holds_one_two_three_in_order_and_halves() {
    let lines = lines(&[
        "I::M on K -> Desc { a: 1, b: Format(2), c: true, d: 3.5, e: [4, 5] }",
        "I::M on L -> 1",
        "I::M on K with every object element and optional list none -> [R(1), R(2)]",
        "I::M on K -> Desc { a: 2, b: Format(3) }",
        "I::M on K -> Desc { a: 1, b: Format(3) }",
        "I::M on K -> Desc { a: 1.25 }",
        "I::M on K -> 0",
        "I::M on K -> nothing",
        "I::M on K 7 -> 1",
        "J::N on K -> 7",
        "I::M on K: not called, for want of an object",
        "I::M on K -> Desc { a: 1, c: false }",
        "I::M on K -> None",
        "I::M on K -> Desc { is_false: 1 }",
    ]);
    let report = held_answers(&lines, &[("I::M", Answered::Returns)], Held::Drawn);
    assert_eq!(
        report,
        HeldReport {
            answered: 12,
            unreached: Vec::new(),
            other: vec![
                lines[3].clone(),
                lines[4].clone(),
                lines[5].clone(),
                lines[6].clone(),
                lines[11].clone(),
                lines[12].clone()
            ]
        }
    );
}

#[test]
fn an_answer_documented_to_succeed_is_ok_and_one_documented_to_fail_is_not_implemented() {
    let lines = lines(&[
        "I::M on K -> Ok(Hdc(1))",
        "I::M on K -> Err(HResult(-2147467263))",
        "I::M on K -> Hdc(1)",
        "I::M on K -> Ok(Hdc(2))",
        "I::M on K -> Ok(an object)",
        "I::M on K -> Ok(())",
        "I::M on K 7 -> Ok(Hdc(1))",
        "J::N on K -> Err(HResult(-2147467263))",
        "J::N on K -> Err(0x80004001)",
        "J::N on K -> Ok(0)",
        "J::N on K -> Err(HResult(-1))",
        "J::N on K -> Err(HResult(-2147467263)) ",
        "J::N on K -> Err(0x80004002)",
    ]);
    let report = held_answers(
        &lines,
        &[("I::M", Answered::Succeeds), ("J::N", Answered::Fails)],
        Held::Drawn,
    );
    assert_eq!(
        report,
        HeldReport {
            answered: 13,
            unreached: Vec::new(),
            other: vec![
                lines[1].clone(),
                lines[2].clone(),
                lines[3].clone(),
                lines[9].clone(),
                lines[10].clone(),
                lines[11].clone(),
                lines[12].clone()
            ]
        }
    );
    // A success of zeros where the method fails, held as a made value.
    let zero = ["J::N on K -> Ok(0)", "I::M on K -> Ok(0)"].map(String::from);
    let report = held_answers(
        &zero,
        &[("J::N", Answered::Fails), ("I::M", Answered::Succeeds)],
        Held::Made,
    );
    assert_eq!(
        report,
        HeldReport {
            answered: 2,
            unreached: Vec::new(),
            other: vec![zero[0].clone()]
        }
    );
}

#[test]
fn a_drawn_answer_after_the_largest_i8_starts_again_at_one() {
    let numbers: Vec<String> = (1..=127)
        .chain(1..=2)
        .map(|value: u32| value.to_string())
        .collect();
    let line = format!("I::M -> [{}]", numbers.join(", "));
    assert_eq!(
        held_answers(
            std::slice::from_ref(&line),
            &[("I::M", Answered::Returns)],
            Held::Drawn
        )
        .other,
        Vec::<String>::new()
    );
    let past: Vec<String> = (1..=129).map(|value: u32| value.to_string()).collect();
    let past_line = format!("I::M -> [{}]", past.join(", "));
    assert_eq!(
        held_answers(
            std::slice::from_ref(&past_line),
            &[("I::M", Answered::Returns)],
            Held::Drawn
        )
        .other,
        vec![past_line]
    );
}

#[test]
fn a_made_answer_holds_only_zeros_no_and_none() {
    let lines = lines(&[
        "I::M on K -> (0, Desc { a: 0, b: 0.0, c: false }, [])",
        "I::M on K -> 1",
        "I::M on K -> 10",
        "I::M on K -> 0.5",
        "I::M on K -> None",
        "I::M on K -> Some(an object)",
        "I::M on K -> Desc { c: true }",
        "I::M on K -> (None, [])",
        "I::M on K -> Desc { is_true: 0, has_Some: 0 }",
    ]);
    let report = held_answers(&lines, &[("I::M", Answered::Returns)], Held::Made);
    assert_eq!(
        report,
        HeldReport {
            answered: 9,
            unreached: Vec::new(),
            other: vec![
                lines[1].clone(),
                lines[2].clone(),
                lines[3].clone(),
                lines[5].clone(),
                lines[6].clone()
            ]
        }
    );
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
        &[("I::M", Answered::Succeeds), ("J::N", Answered::Fails)],
        Held::Drawn,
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
