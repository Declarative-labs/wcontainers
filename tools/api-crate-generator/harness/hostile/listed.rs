//! What the crate lists of each method's arguments is what the interfaces' own text allows, and nothing is left out
//! without a reason.

use HOSTILE_CRATE::{CHOICES, NEVER_CROSSING};
use wcontainers_component_object_model_conformance::arguments::differences;

/// Every method of the API's objects and library is listed with every choice of every argument, or is left out by name.
#[test]
fn every_method_and_argument_is_listed_or_left_out_by_name() {
    let listed: Vec<(&str, &str, &str)> = CHOICES.iter().flat_map(|&(place, part, choices)| choices.iter().map(move |&choice| (place, part, choice))).collect();
    assert_eq!(differences("API_ALIAS", &listed, NEVER_CROSSING), Vec::<String>::new());
}
