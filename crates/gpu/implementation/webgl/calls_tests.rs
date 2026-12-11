//! The judge of redundant sets itself: each piece it knows is noted when set again to the value it
//! holds, and not once a call that may change it behind the set came between.

use super::Recorded;

/// The arguments of a call, as `note` gives them.
fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| String::from(*v)).collect()
}

/// Runs the calls in order through a recorder's judge and returns the calls it noted redundant,
/// leaving it with none so that its drop passes.
fn judged(calls: &[(&'static str, &[&str])]) -> Vec<String> {
    let recorded = Recorded::new(());
    for &(name, values) in calls {
        recorded.judge(name, &args(values));
    }
    recorded.redundant.take()
}

/// Every piece of each family is noted when set twice to one value, and only the second set.
#[test]
fn a_piece_set_again_to_its_value_is_noted() {
    let cases: &[(&'static str, &[&str])] = &[
        ("enable", &["3042"]),
        ("disable", &["3042"]),
        ("enablei_oes", &["3042", "1"]),
        ("disablei_oes", &["3042", "1"]),
        ("color_mask", &["true", "false", "true", "true"]),
        ("blend_func_separate", &["1", "0", "1", "0"]),
        ("blend_equation_separate", &["32774", "32774"]),
        ("color_maski_oes", &["2", "true", "true", "false", "true"]),
        ("blend_func_separatei_oes", &["2", "1", "0", "1", "0"]),
        ("blend_equation_separatei_oes", &["2", "32774", "32774"]),
        ("polygon_offset", &["1.0", "2.0"]),
        ("polygon_offset_clamp_ext", &["1.0", "2.0", "3.0"]),
        ("scissor", &["0", "0", "4", "4"]),
        ("viewport", &["0", "0", "4", "4"]),
        ("depth_func", &["513"]),
        ("depth_mask", &["false"]),
        ("blend_color", &["0.0", "0.0", "0.0", "1.0"]),
        ("cull_face", &["1029"]),
        ("front_face", &["2305"]),
        ("depth_rangef", &["0.0", "1.0"]),
        ("bind_vertex_array", &["3"]),
        ("clip_control_ext", &["36001", "37727"]),
        ("provoking_vertex_angle", &["36429"]),
        ("polygon_mode_angle", &["1032", "6913"]),
    ];
    for &(name, values) in cases {
        let call = format!("{name}({})", values.join(", "));
        assert_eq!(
            judged(&[(name, values), (name, values)]),
            [call.as_str()],
            "{call}"
        );
    }
}

/// A set to another value, of the same piece or of another piece of the family, is not noted.
#[test]
fn a_piece_set_to_another_value_or_another_piece_is_not_noted() {
    let none: [String; 0] = [];
    assert_eq!(
        judged(&[("enable", &["3042"]), ("disable", &["3042"])]),
        none
    );
    assert_eq!(
        judged(&[("enable", &["3042"]), ("enable", &["2929"])]),
        none
    );
    assert_eq!(
        judged(&[
            ("enablei_oes", &["3042", "0"]),
            ("enablei_oes", &["3042", "1"])
        ]),
        none
    );
    assert_eq!(
        judged(&[
            ("color_maski_oes", &["0", "true", "true", "true", "true"]),
            ("color_maski_oes", &["1", "true", "true", "true", "true"])
        ]),
        none
    );
    assert_eq!(
        judged(&[
            ("polygon_mode_angle", &["1032", "6913"]),
            ("polygon_mode_angle", &["1028", "6913"])
        ]),
        none
    );
}

/// `polygonOffset` is the clamped offset with a clamp of zero: either set after the other with the
/// same values is noted.
#[test]
fn a_polygon_offset_is_its_clamped_form_with_no_clamp() {
    assert_eq!(
        judged(&[
            ("polygon_offset", &["1.0", "2.0"]),
            ("polygon_offset_clamp_ext", &["1.0", "2.0", "0.0"])
        ]),
        ["polygon_offset_clamp_ext(1.0, 2.0, 0.0)"]
    );
    assert_eq!(
        judged(&[
            ("polygon_offset_clamp_ext", &["1.0", "2.0", "0.0"]),
            ("polygon_offset", &["1.0", "2.0"])
        ]),
        ["polygon_offset(1.0, 2.0)"]
    );
}

/// A call that may change pieces behind their sets forgets them, and only them: a deletion of vertex
/// arrays the vertex array binding, a capability set as a whole its indexed values (of that
/// capability alone), an indexed one the whole, and a whole colour mask, blend function or blend
/// equation its indexed values (of that family alone), and each indexed one the whole.
#[test]
fn a_call_that_may_change_a_piece_forgets_it_alone() {
    let none: [String; 0] = [];
    assert_eq!(
        judged(&[
            ("bind_vertex_array", &["3"]),
            ("delete_vertex_arrays", &["[3]"]),
            ("bind_vertex_array", &["3"])
        ]),
        none
    );
    assert_eq!(
        judged(&[
            ("enablei_oes", &["3042", "0"]),
            ("enablei_oes", &["3024", "0"]),
            ("enable", &["3042"]),
            ("enablei_oes", &["3042", "0"]),
            ("enablei_oes", &["3024", "0"])
        ]),
        ["enablei_oes(3024, 0)"]
    );
    assert_eq!(
        judged(&[
            ("enable", &["3042"]),
            ("enable", &["3024"]),
            ("disablei_oes", &["3042", "1"]),
            ("enable", &["3042"]),
            ("enable", &["3024"])
        ]),
        ["enable(3024)"]
    );
    for (whole, indexed) in [
        ("color_mask", "color_maski_oes"),
        ("blend_func_separate", "blend_func_separatei_oes"),
        ("blend_equation_separate", "blend_equation_separatei_oes"),
    ] {
        assert_eq!(
            judged(&[
                (indexed, &["1", "5"]),
                ("depth_func", &["513"]),
                (whole, &["5"]),
                (indexed, &["1", "5"]),
                ("depth_func", &["513"])
            ]),
            ["depth_func(513)"],
            "{whole}"
        );
        assert_eq!(
            judged(&[
                (whole, &["5"]),
                ("depth_func", &["513"]),
                (indexed, &["1", "5"]),
                (whole, &["5"]),
                ("depth_func", &["513"])
            ]),
            ["depth_func(513)"],
            "{indexed}"
        );
    }
}

/// Calls of no known piece are not judged.
#[test]
fn calls_of_no_known_piece_are_not_judged() {
    let none: [String; 0] = [];
    assert_eq!(
        judged(&[
            ("bind_texture", &["3553", "1"]),
            ("bind_texture", &["3553", "1"])
        ]),
        none
    );
}

/// A recorder dropped holding a redundant set fails the test that made it.
#[test]
#[should_panic(expected = "1 calls set GL state to the value it held: [\"enable(3042)\"]")]
fn a_recorder_dropped_with_a_redundant_set_fails() {
    let recorded = Recorded::new(());
    recorded.judge("enable", &args(&["3042"]));
    recorded.judge("enable", &args(&["3042"]));
}

/// A recorder dropped while its test already fails leaves that failure as it is.
#[test]
fn a_recorder_dropped_in_a_failing_test_keeps_its_failure() {
    let failed = std::panic::catch_unwind(|| {
        let recorded = Recorded::new(());
        recorded.judge("enable", &args(&["3042"]));
        recorded.judge("enable", &args(&["3042"]));
        panic!("the test's own failure");
    });
    let reason = failed.expect_err("the test failed");
    assert_eq!(
        reason.downcast_ref::<&str>(),
        Some(&"the test's own failure")
    );
}
