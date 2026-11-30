//! The back end's own checks that reach a route no shared suite test takes on this host, on the
//! system's OpenGL ES 3 context (Mesa's, through the EGL library `WCONTAINERS_EGL_FOLDER` names, as
//! tests/conformance.rs runs): signed normalised texels drawn into (EXT_render_snorm) and copied by
//! a draw; a view from a raised base level loaded and sampled in one draw, which loads through the sampled
//! unit (Chrome's SwiftShader loads another level there); the float targets of a device keeping special
//! values; that no format which is no target reports a target's uses; and the GLSL ES 3.00 stand-ins for
//! gathers and bit functions.
//! A check whose route ran nothing fails here, since these run for that route alone.
#![cfg(target_os = "linux")]

/// The host the checks name: the back end on the system's EGL library, and no window.
mod host {
    use wcontainers_gpu::{Gpu, StandaloneGpu, error::DeviceStatus};

    /// The device the checks run on: the back end on the OpenGL ES crate's direct implementation.
    pub type Backend = wcontainers_gpu_webgl::Gl<wcontainers_opengl_es_direct::OpenGlEsContext>;

    /// A new device on the system's EGL library.
    pub fn make() -> Backend {
        let mut b = Backend::new(wcontainers_gpu_webgl::GlConfig {
            egl: None,
            off: Vec::new(),
        })
        .expect("an OpenGL ES 3.0 context from the system's EGL library");
        assert_eq!(
            b.status(),
            DeviceStatus::Ok,
            "the back end was lost as it was made: {}",
            b.last_log()
        );
        b
    }

    /// No check run here presents, so there is no window.
    pub fn window(_: &mut Backend) -> u32 {
        unreachable!("no check run on this host presents")
    }

    /// No check run here presents, so nothing is shown.
    pub fn shown(_: &mut Backend, _: u32) -> Vec<u8> {
        unreachable!("no check run on this host presents")
    }
}

#[allow(
    dead_code,
    unused_imports,
    reason = "the checks run here are a few of checks.rs's"
)]
#[path = "../examples/common/checks.rs"]
mod checks;
#[allow(
    dead_code,
    unused_imports,
    reason = "the checks run here use a part of the kit"
)]
#[path = "../examples/common/kit.rs"]
mod kit;

/// Runs `check` once (seed 0); its route must have run.
fn reached(check: fn()) {
    checks::seeded(check, 0, 1);
    let why = checks::take_not_run();
    assert!(why.is_empty(), "the check's route ran nothing here: {why}");
}

#[test]
fn signed_normalised_texels_drawn_then_copied() {
    reached(checks::signed_normalised_texels_drawn_then_copied);
}

#[test]
fn signed_normalised_minimum_judged_by_whole_components() {
    reached(checks::signed_normalised_minimum_judged_by_whole_components);
}

#[test]
fn loads_count_levels_from_the_view() {
    reached(checks::loads_count_levels_from_the_view);
}

#[test]
fn a_view_from_a_raised_level_is_loaded_and_sampled_in_one_draw() {
    reached(checks::a_view_from_a_raised_level_is_loaded_and_sampled_in_one_draw);
}

#[test]
fn gathers_equal_their_footprints() {
    reached(checks::gathers_equal_their_footprints);
}

#[test]
fn cube_gathers_at_ties_take_the_sampled_faces_footprint() {
    reached(checks::cube_gathers_at_ties_take_the_sampled_faces_footprint);
}

#[test]
fn formats_that_are_no_target_report_no_target_use() {
    reached(checks::formats_that_are_no_target_report_no_target_use);
}

#[test]
fn bit_operations_equal_their_definition() {
    reached(checks::bit_operations_equal_their_definition);
}

#[test]
fn sizes_of_arrays_and_3d_textures_count_from_the_view() {
    reached(checks::sizes_of_arrays_and_3d_textures_count_from_the_view);
}

/// Mesa's draws keep infinities and NaNs in every float target (MEASURED by the probe's own draws), so the
/// back end reports drawing, blending, resolving and Mesa's sample counts for each, which a device losing
/// them (ANGLE on SwiftShader) has withdrawn.
#[test]
fn float_targets_of_a_device_keeping_special_values_report_drawing() {
    use wcontainers_gpu::{Gpu, caps::FormatUse, format::Format};
    let b = host::make();
    let formats = b.caps().formats.clone();
    for format in [
        Format::R16Float,
        Format::Rg16Float,
        Format::Rgba16Float,
        Format::Rg11b10Float,
    ] {
        let at = format as usize;
        let uses = FormatUse::RENDER | FormatUse::BLEND | FormatUse::RESOLVE;
        assert!(
            formats.uses[at].contains(uses),
            "{format:?} reports {:?}",
            formats.uses[at]
        );
        assert!(
            formats.samples[at] > 1,
            "{format:?} reports sample counts {:#x}",
            formats.samples[at]
        );
    }
}
