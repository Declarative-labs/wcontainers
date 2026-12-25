//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Whether the recorder of directx-graphics-infrastructure logs everything its methods are given, held to the interfaces' own text.

/// Checks that each parameter of each method a call reaches is logged as it was received.
#[test]
fn every_argument_is_logged() {
    assert_eq!(
        wcontainers_component_object_model_conformance::logged::unlogged(
            "directx_graphics_infrastructure",
            include_str!("recorder.rs")
        ),
        Vec::<String>::new()
    );
}

/// Checks that the suite shows each part of each answer by that part alone.
#[test]
fn every_part_of_an_answer_is_shown_as_itself() {
    assert_eq!(
        wcontainers_component_object_model_conformance::shown::misshown(
            "directx_graphics_infrastructure",
            include_str!("../../conformance/suite.rs")
        ),
        Vec::<String>::new()
    );
}
