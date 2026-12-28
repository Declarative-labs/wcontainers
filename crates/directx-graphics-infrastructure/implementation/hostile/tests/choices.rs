//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! A fuzz of DXGI's hostile driver makes every random choice its methods' arguments have, through both glues.

use std::collections::BTreeSet;

use wcontainers_component_object_model_conformance::arguments::{CALLED_BY_THE_GLUE, LEFT_OUT};
use wcontainers_directx_graphics_infrastructure::names::{
    IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_HWND, IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
    IDXGI_OUTPUT_SET_GAMMA_CONTROL,
};
use wcontainers_directx_graphics_infrastructure_hostile::{
    NEVER_CROSSING, Objects, Rng, choices_listed, choices_reached, fuzz_of, make_all, note_choices,
    reached,
};

/// The calls between two looks at what the fuzz chose, and the most looks: a choice never made in all of them is not one
/// the fuzz makes.
const CHOICE_CALLS: u64 = 100_000;
const CHOICE_LOOKS: usize = 20;
/// The looks' worth of calls of the methods that refuse a choice (`NEVER_CROSSING`).
const REFUSED_LOOKS: u64 = 5;

/// Choices the headers' annotations and types allow, one of each form an argument takes: `CHOICES` lists each, so that a
/// form left out of the list is seen.
const ALLOWED: [(&str, &str, &str); 8] = [
    (IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE, "unknown", "none"),
    (
        IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_HWND,
        "desc.stereo",
        "true",
    ),
    (IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_HWND, "desc.width", "0"),
    (
        IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_HWND,
        "restrict_to_output",
        "given",
    ),
    (IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_HWND, "h_wnd", "other"),
    (
        IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_HWND,
        "desc.scaling",
        "other",
    ),
    (
        IDXGI_OUTPUT_SET_GAMMA_CONTROL,
        "array.gamma_curve[]",
        "unlike the first",
    ),
    (
        IDXGI_OUTPUT_SET_GAMMA_CONTROL,
        "array.gamma_curve[].red",
        "0",
    ),
];

/// Every choice of every part of an argument that `CHOICES` lists reaches the implementation, and no other.
#[test]
fn a_fuzz_makes_every_choice_of_every_argument() {
    let mut objects = Objects::new();
    make_all(&mut objects);
    let listed = choices_listed();
    for (place, part, choice) in ALLOWED {
        assert!(
            listed.contains(&(place, part, choice)),
            "{place}: {part} may be {choice}, which CHOICES leaves out"
        );
    }
    note_choices();
    let mut rng = Rng::new(1);
    let looks = (1..=CHOICE_LOOKS).find(|_| {
        // The methods of a choice not made yet, then every method of their interfaces: one may need another called before it.
        let reached = choices_reached();
        let left: BTreeSet<&str> = listed
            .iter()
            .filter(|choice| !reached.contains(choice))
            .map(|(place, ..)| *place)
            .collect();
        let interface = |place: &str| place.split("::").next().unwrap_or(place).to_string();
        let interfaces: BTreeSet<String> = left.iter().map(|place| interface(place)).collect();
        fuzz_of(&mut objects, &mut rng, CHOICE_CALLS, &|_| {}, &|place| {
            left.contains(place)
        });
        fuzz_of(&mut objects, &mut rng, CHOICE_CALLS, &|_| {}, &|place| {
            interfaces.contains(&interface(place))
        });
        choices_reached() == listed
    });
    let refused: BTreeSet<&str> = NEVER_CROSSING.iter().map(|(place, ..)| *place).collect();
    fuzz_of(
        &mut objects,
        &mut rng,
        CHOICE_CALLS * REFUSED_LOOKS,
        &|_| {},
        &|place| refused.contains(place),
    );
    println!(
        "FUZZ CHOICES: listed {}, reached {}, after {looks:?} times {CHOICE_CALLS} calls",
        listed.len(),
        choices_reached().len()
    );
    for choice in listed
        .iter()
        .filter(|choice| !choices_reached().contains(choice))
    {
        println!("NEVER CHOSEN: {choice:?}");
    }
    for choice in choices_reached()
        .iter()
        .filter(|choice| !listed.contains(choice))
    {
        println!("NOT LISTED: {choice:?}");
    }
    assert_eq!(
        choices_reached(),
        listed,
        "the choices that reached the implementation are not those CHOICES lists"
    );
    // Nor does a call of a method left out by name reach it.
    let left_out: Vec<&str> = LEFT_OUT
        .iter()
        .map(|(place, _)| *place)
        .filter(|place| *place != CALLED_BY_THE_GLUE)
        .collect();
    let calls = fuzz_of(&mut objects, &mut rng, CHOICE_CALLS, &|_| {}, &|place| {
        left_out.contains(&place)
    });
    assert!(calls.driven.called > 0, "no method left out was called");
    assert_eq!(
        left_out
            .into_iter()
            .filter(|place| reached(place) > 0)
            .collect::<Vec<&str>>(),
        Vec::<&str>::new(),
        "a method left out reached the implementation"
    );
}
