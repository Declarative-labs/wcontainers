//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! A fuzz of the hostile implementation's driver makes every random choice its methods' arguments have, through both glues.

use wcontainers_directx_graphics_infrastructure_hostile::{
    Objects, Rng, choices_listed, choices_reached, fuzz, make_all, note_choices,
};

/// The calls between two looks at what the fuzz chose, and the most looks: a choice never made in all of them is not one
/// the fuzz makes.
const CALLS: u64 = 100_000;
const LOOKS: usize = 40;

/// Every choice of every part of an argument that `CHOICES` lists reaches the implementation, and no other.
#[test]
fn a_fuzz_makes_every_choice_of_every_argument() {
    let mut objects = Objects::new();
    make_all(&mut objects);
    let listed = choices_listed(&objects.held());
    assert!(!listed.is_empty(), "no choice is listed");
    note_choices(true);
    let mut rng = Rng::new(1);
    let looks = (1..=LOOKS).find(|_| {
        fuzz(&mut objects, &mut rng, CALLS, &|_| {});
        choices_reached() == listed
    });
    println!(
        "FUZZ CHOICES: listed {}, reached {}, after {looks:?} times {CALLS} calls",
        listed.len(),
        choices_reached().len()
    );
    for choice in listed
        .iter()
        .filter(|choice| !choices_reached().contains(choice))
    {
        println!("NEVER CHOSEN: {choice:?}");
    }
    assert_eq!(
        choices_reached(),
        listed,
        "the choices that reached the implementation are not those CHOICES lists"
    );
}
