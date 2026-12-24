//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Whether the recorder of direct3d-common logs everything its methods are given, held to the interfaces' own text.

/// Checks that each parameter of each method a call reaches is logged as it was received.
#[test]
fn every_argument_is_logged() {
    assert_eq!(
        wcontainers_component_object_model_conformance::logged::unlogged(
            "direct3d_common",
            include_str!("recorder.rs")
        ),
        Vec::<String>::new()
    );
}
