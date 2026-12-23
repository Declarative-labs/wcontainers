//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What the hostile implementation of Direct3D 12 notes of known arguments, called without the glues: each as what it is.

use wcontainers_component_object_model_conformance::arguments::arms_misnamed;
use wcontainers_direct3d_12::GraphicsCommandList as _;
use wcontainers_direct3d_12::enumerations::{ResourceBarrierFlags, ResourceStates};
use wcontainers_direct3d_12::names::{
    ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER, RESOURCE_KIND,
};
use wcontainers_direct3d_12::structures::{
    ResourceAliasingBarrier, ResourceBarrier, ResourceBarrierAnonymous, ResourceTransitionBarrier,
    ResourceUavBarrier,
};
use wcontainers_direct3d_12_hostile::{
    HostileGraphicsCommandList, HostileLibrary, HostileResource, choices_reached, note_choices,
};

/// A barrier is noted as the member of the union it holds, and each object of it as given or not.
#[test]
fn a_barrier_is_noted_as_the_member_it_holds() {
    note_choices();
    let list = HostileGraphicsCommandList::<HostileLibrary>::new();
    let resource = HostileResource::<HostileLibrary>::new();
    let noted = |part: &str| {
        choices_reached()
            .into_iter()
            .filter(|(place, of, _)| {
                *place == ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER && *of == part
            })
            .map(|(.., choice)| choice)
            .collect::<Vec<&str>>()
    };
    let passed = |anonymous| {
        list.resource_barrier(&[ResourceBarrier {
            flags: ResourceBarrierFlags(0),
            anonymous,
        }])
    };
    passed(ResourceBarrierAnonymous::Uav(ResourceUavBarrier {
        resource: Some(&resource),
    }));
    assert_eq!(
        [
            noted("barriers[].anonymous"),
            noted("barriers[].anonymous.Uav.resource")
        ],
        [["Uav"], ["given"]],
        "a barrier of a {RESOURCE_KIND}"
    );
    passed(ResourceBarrierAnonymous::Aliasing(
        ResourceAliasingBarrier {
            resource_before: None,
            resource_after: Some(&resource),
        },
    ));
    assert_eq!(noted("barriers[].anonymous"), ["Aliasing", "Uav"]);
    assert_eq!(
        [
            noted("barriers[].anonymous.Aliasing.resource_before"),
            noted("barriers[].anonymous.Aliasing.resource_after")
        ],
        [["none"], ["given"]]
    );
    passed(ResourceBarrierAnonymous::Transition(
        ResourceTransitionBarrier {
            resource: None,
            subresource: 0,
            state_before: ResourceStates(0),
            state_after: ResourceStates(4),
        },
    ));
    assert_eq!(
        noted("barriers[].anonymous"),
        ["Aliasing", "Transition", "Uav"]
    );
    let states = ["subresource", "state_before", "state_after"]
        .map(|field| noted(&format!("barriers[].anonymous.Transition.{field}")));
    assert_eq!(states, [["0"], ["0"], ["other"]]);
}

/// Each kind of object and each member of a union is noted by its own name, wherever the crate notes one.
#[test]
fn every_kind_and_member_is_noted_by_its_own_name() {
    let (arms, misnamed) = arms_misnamed(include_str!("../hostile.rs"));
    assert!(arms > 0, "no arm was read");
    assert_eq!(misnamed, []);
}
