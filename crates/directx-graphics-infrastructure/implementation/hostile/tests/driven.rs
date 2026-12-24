//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What the crate's driver calls and its tests judge is every method and interface of the API, held to the interfaces' own
//! text.

use std::collections::BTreeSet;

use wcontainers_component_object_model_conformance::{
    arguments::CALLED_BY_THE_GLUE, whole::interfaces_answered,
};
use wcontainers_directx_graphics_infrastructure_hostile::{
    ANSWERED, EFFECTS, LyingBytes, Objects, choices_listed, drive, make_all, make_created, reached,
};

/// The part of a call that is the call itself, in `CHOICES`.
const WHOLE_CALL: &str = "";

/// Every method a call of which reaches an implementation is called by a drive.
///
/// It is made on the objects handed out by an interface id, whose descriptions no glue recorded, or on those created, which
/// alone take an upload.
#[test]
fn every_method_that_reaches_the_implementation_is_driven() {
    for make in [make_all, make_created] {
        let mut objects = Objects::new();
        make(&mut objects);
        drive(&objects, &|| LyingBytes::lengths(&[64]));
    }
    let undriven: Vec<&str> = choices_listed()
        .into_iter()
        .filter(|(place, part, _)| *part == WHOLE_CALL && reached(place) == 0)
        .map(|(place, ..)| place)
        .collect();
    assert_eq!(undriven, Vec::<&str>::new());
}

/// The one method a glue answers for the system by itself is the one the tests of the effects watch.
#[test]
fn the_method_the_glue_answers_is_watched() {
    assert_eq!(ANSWERED, [(CALLED_BY_THE_GLUE, "true")]);
}

/// Every interface and export the objects and the library answer is of a group judged by its effects, and no other is.
#[test]
fn every_interface_is_judged_by_its_effects() {
    let judged: BTreeSet<String> = EFFECTS
        .iter()
        .flat_map(|(interfaces, _)| interfaces.iter().map(|interface| interface.to_string()))
        .collect();
    let answered = interfaces_answered("directx_graphics_infrastructure");
    assert_eq!(
        (
            judged.difference(&answered).collect::<Vec<_>>(),
            answered.difference(&judged).collect::<Vec<_>>()
        ),
        (Vec::new(), Vec::new())
    );
}
