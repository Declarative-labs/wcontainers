//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What the hostile implementation of Direct3D 11 notes of known arguments, called without the glues: each as what it is.

use wcontainers_component_object_model::structures::Guid;
use wcontainers_component_object_model_conformance::arguments::arms_misnamed;
use wcontainers_direct3d_11::names::{
    ID3D11_DEVICE_CREATE_GEOMETRY_SHADER_WITH_STREAM_OUTPUT,
    ID3D11_DEVICE_SET_PRIVATE_DATA_INTERFACE,
};
use wcontainers_direct3d_11::structures::SoDeclarationEntry;
use wcontainers_direct3d_11::{Device as _, UnknownRef};
use wcontainers_direct3d_11_hostile::{
    HostileBuffer, HostileDevice, HostileLibrary, HostileUserDefinedAnnotation, choices_reached,
    note_choices,
};

/// A text that may be none is noted as none, empty or a text, and a reference of several kinds as the kind it names.
#[test]
fn a_text_and_a_reference_are_noted_as_what_they_are() {
    note_choices();
    let device = HostileDevice::<HostileLibrary>::new();
    let noted = |place: &str, part: &str| {
        choices_reached()
            .into_iter()
            .filter(|(at, of, _)| *at == place && *of == part)
            .map(|(.., choice)| choice)
            .collect::<Vec<&str>>()
    };
    let named = |semantic_name: Option<&core::ffi::CStr>| {
        let entry = SoDeclarationEntry {
            stream: 0,
            semantic_name: semantic_name.map(core::ffi::CStr::to_owned),
            semantic_index: 0,
            start_component: 0,
            component_count: 0,
            output_slot: 0,
        };
        // (The shader it answers is not asked for: the arguments alone are noted.)
        let _ = device.create_geometry_shader_with_stream_output(&[], &[entry], &[], 0, None);
        noted(
            ID3D11_DEVICE_CREATE_GEOMETRY_SHADER_WITH_STREAM_OUTPUT,
            "so_declaration[].semantic_name",
        )
    };
    assert_eq!(named(None), ["none"]);
    assert_eq!(named(Some(c"")), ["empty", "none"]);
    assert_eq!(named(Some(c"POSITION")), ["empty", "none", "text"]);
    let held = |data: Option<UnknownRef<'_, HostileLibrary>>| {
        let _ = device.set_private_data_interface(&Guid::default(), data);
        noted(ID3D11_DEVICE_SET_PRIVATE_DATA_INTERFACE, "data")
    };
    assert_eq!(
        held(Some(UnknownRef::Buffer(&HostileBuffer::new()))),
        ["direct3d_11::Buffer", "given"]
    );
    assert_eq!(
        held(Some(UnknownRef::UserDefinedAnnotation(
            &HostileUserDefinedAnnotation::new()
        ))),
        [
            "direct3d_11::Buffer",
            "direct3d_11::UserDefinedAnnotation",
            "given"
        ]
    );
    assert_eq!(
        held(None),
        [
            "direct3d_11::Buffer",
            "direct3d_11::UserDefinedAnnotation",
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
