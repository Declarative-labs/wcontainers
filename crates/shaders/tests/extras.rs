//! What the DXIL route reports a program asks of the pipeline beyond its code
//! (`Reflection::extras`), for programs built on Linux (tests/linux/dxil.hlsl): a compute program's
//! workgroup size as its `numthreads` gives it, and for a pixel program whether it writes to
//! storage and whether it discards, wherever in its control flow the write or the discard lies.

use std::path::Path;
use wcontainers_gpu::reflect::{StageExtras, VariantFlags, VariantKey};
use wcontainers_gpu::shader::ShaderStage;
use wcontainers_shaders::{Source, convert};

fn extras(name: &str) -> StageExtras {
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/linux")
            .join(format!("{name}.dxil")),
    )
    .expect(name);
    convert(Source::Dxil(&bytes), &VariantKey::default(), None)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
        .reflection
        .extras
}

/// `cs_gather_offsets` declares `[numthreads(6, 1, 1)]`.
#[test]
fn a_compute_program_reports_its_workgroup_size() {
    assert_eq!(
        extras("cs_gather_offsets"),
        StageExtras::Compute {
            workgroup_size: [6, 1, 1]
        }
    );
}

/// A pixel program that writes to storage has side effects and one that discards discards: none for
/// `ps_plain`; a store into a structured buffer inside an if, an image store inside a switch and an
/// atomic at the top are side effects; a discard inside an if inside a loop is a discard.
#[test]
fn a_pixel_program_reports_its_writes_and_discards_wherever_they_lie() {
    let pixel = |side_effects, discards| StageExtras::Pixel {
        early_tests: false,
        side_effects,
        discards,
        per_sample: false,
    };
    for (name, want) in [
        ("ps_plain", pixel(false, false)),
        ("ps_store_in_branch", pixel(true, false)),
        ("ps_image_in_switch", pixel(true, false)),
        ("ps_atomic", pixel(true, false)),
        ("ps_discard_in_loop", pixel(false, true)),
    ] {
        assert_eq!(extras(name), want, "{name}");
    }
}

/// A geometry program's first module is the compute form by default and the vertex program of the
/// replay form (`GEOMETRY_REPLAY`, for back ends without compute) on the DXIL route as on the DXBC
/// route: `gs_clip_two`.
#[test]
fn a_geometry_programs_replay_form_is_a_vertex_program_on_the_dxil_route() {
    let bytes =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/gs_clip_two.dxil"))
            .expect("gs_clip_two");
    let stage = |key: &VariantKey| {
        convert(Source::Dxil(&bytes), key, None)
            .unwrap_or_else(|e| panic!("gs_clip_two: {e}"))
            .modules[0]
            .stage
    };
    assert_eq!(stage(&VariantKey::default()), ShaderStage::Compute);
    let replay = VariantKey {
        flags: VariantFlags::GEOMETRY_REPLAY,
        ..Default::default()
    };
    assert_eq!(stage(&replay), ShaderStage::Vertex);
}
