//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What the crate lists of each method's arguments is what the interfaces' own text allows, and nothing is left out
//! without a reason.

use wcontainers_component_object_model_conformance::arguments::differences;
use wcontainers_component_object_model_conformance::logged::unused;
use wcontainers_directx_graphics_infrastructure_hostile::{CHOICES, NEVER_CROSSING};

/// Every method of the API's objects and library is listed with every choice of every argument, or is left out by name.
#[test]
fn every_method_and_argument_is_listed_or_left_out_by_name() {
    let listed: Vec<(&str, &str, &str)> = CHOICES
        .iter()
        .flat_map(|&(place, part, choices)| {
            choices.iter().map(move |&choice| (place, part, choice))
        })
        .collect();
    assert_eq!(
        differences("directx_graphics_infrastructure", &listed, NEVER_CROSSING),
        Vec::<String>::new()
    );
}

/// Every method a call reaches uses the bytes it is lent and tells the log of calls each number it is given.
#[test]
fn every_argument_a_lie_needs_is_used() {
    assert_eq!(
        unused(
            "directx_graphics_infrastructure",
            include_str!("../hostile.rs")
        ),
        Vec::<String>::new()
    );
}
