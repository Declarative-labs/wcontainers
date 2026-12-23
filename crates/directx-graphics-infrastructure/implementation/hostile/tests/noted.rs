//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What the hostile implementation of DXGI notes of known arguments, called without the glues: each as what it is.

use wcontainers_component_object_model::structures::Guid;
use wcontainers_component_object_model_conformance::arguments::arms_misnamed;
use wcontainers_directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE;
use wcontainers_directx_graphics_infrastructure::{Object as _, UnknownRef};
use wcontainers_directx_graphics_infrastructure_hostile::{
    HostileAdapter, HostileFactory, HostileLibrary, HostileSwapChain, choices_reached, note_choices,
};

/// A reference of several kinds is noted as the kind it names, and none as none.
#[test]
fn a_reference_is_noted_as_the_kind_it_names() {
    note_choices();
    let factory = HostileFactory::<HostileLibrary>::new();
    let held = |unknown: Option<UnknownRef<'_, HostileLibrary>>| {
        // (Its answer is not asked for: the arguments alone are noted.)
        let _ = factory.set_private_data_interface(&Guid::default(), unknown);
        choices_reached()
            .into_iter()
            .filter(|(place, part, _)| {
                *place == IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE && *part == "unknown"
            })
            .map(|(.., choice)| choice)
            .collect::<Vec<&str>>()
    };
    assert_eq!(held(None), ["none"]);
    assert_eq!(
        held(Some(UnknownRef::SwapChain(&HostileSwapChain::new()))),
        [
            "directx_graphics_infrastructure::SwapChain",
            "given",
            "none"
        ]
    );
    assert_eq!(
        held(Some(UnknownRef::Adapter(&HostileAdapter::new()))),
        [
            "directx_graphics_infrastructure::Adapter",
            "directx_graphics_infrastructure::SwapChain",
            "given",
            "none"
        ]
    );
}

/// Each kind of object and each member of a union is noted by its own name, wherever the crate notes one.
#[test]
fn every_kind_and_member_is_noted_by_its_own_name() {
    let (arms, misnamed) = arms_misnamed(include_str!("../hostile.rs"));
    assert!(arms > 0, "no arm was read");
    assert_eq!(misnamed, []);
}
