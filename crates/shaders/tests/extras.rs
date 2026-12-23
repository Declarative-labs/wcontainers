//! What the DXIL route reports a program asks of the pipeline beyond its code
//! (`Reflection::extras`), for programs built on Linux (tests/linux/dxil.hlsl): a compute program's
//! workgroup size as its `numthreads` gives it, and for a pixel program whether it writes to
//! storage and whether it discards, wherever in its control flow the write or the discard lies.

use std::path::Path;
use wcontainers_gpu::format::Format;
use wcontainers_gpu::reflect::{StageExtras, VariantFlags, VariantKey};
use wcontainers_gpu::shader::ShaderStage;
use wcontainers_shaders::{Source, convert};

/// The extras of `name` converted for `key`.
fn extras_for(name: &str, key: &VariantKey) -> StageExtras {
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/linux")
            .join(format!("{name}.dxil")),
    )
    .expect(name);
    convert(Source::Dxil(&bytes), key, None)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
        .reflection
        .extras
}

fn extras(name: &str) -> StageExtras {
    extras_for(name, &VariantKey::default())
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
/// `ps_plain`; a store into a structured buffer inside an if, an image store inside a switch, an
/// atomic on a buffer and an atomic on a texel of a typed image are side effects; a discard inside
/// an if inside a loop is a discard. Each storage image is viewed in the format a program of its
/// texel type is converted for: `rgba8unorm` for floats, `r32uint` for the atomic's unsigned words,
/// which WebGPU reaches through a texel buffer (`texels_through_buffer`), as it has no image atomics.
#[test]
fn a_pixel_program_reports_its_writes_and_discards_wherever_they_lie() {
    let pixel = |side_effects, discards| StageExtras::Pixel {
        early_tests: false,
        side_effects,
        discards,
        per_sample: false,
    };
    for (name, format, through, want) in [
        ("ps_plain", Format::Rgba8Unorm, 0, pixel(false, false)),
        (
            "ps_store_in_branch",
            Format::Rgba8Unorm,
            0,
            pixel(true, false),
        ),
        (
            "ps_image_in_switch",
            Format::Rgba8Unorm,
            0,
            pixel(true, false),
        ),
        ("ps_atomic", Format::Rgba8Unorm, 0, pixel(true, false)),
        ("ps_texel_atomic", Format::R32Uint, 1, pixel(true, false)),
        (
            "ps_discard_in_loop",
            Format::Rgba8Unorm,
            0,
            pixel(false, true),
        ),
    ] {
        let key = VariantKey {
            storage_formats: vec![(0, format)],
            texels_through_buffer: through,
            ..Default::default()
        };
        assert_eq!(extras_for(name, &key), want, "{name}");
    }
}

/// A pixel program runs once per sample when it reads the sample's number (`ps_sample_index`) or
/// an input at each sample (`ps_sample_input`), and once a pixel otherwise (`ps_plain`).
#[test]
fn a_pixel_program_reading_a_sample_runs_once_per_sample() {
    for (name, per_sample) in [
        ("ps_plain", false),
        ("ps_sample_index", true),
        ("ps_sample_input", true),
    ] {
        let want = StageExtras::Pixel {
            early_tests: false,
            side_effects: false,
            discards: false,
            per_sample,
        };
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

/// The pixel programs of `tests/own` that both of Microsoft's compilers built, each converted by its own route.
fn both_builds() -> Vec<(String, [Result<wcontainers_shaders::Converted, String>; 2])> {
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/own");
    let mut names: Vec<String> = std::fs::read_dir(&own)
        .expect("tests/own")
        .filter_map(|f| f.expect("a file").file_name().into_string().ok())
        .filter_map(|f| Some(f.strip_suffix(".dxbc")?.to_owned()))
        .filter(|n| n.starts_with("ps_") && own.join(format!("{n}.dxil")).exists())
        .collect();
    names.sort();
    let made = |name: &String| {
        ["dxbc", "dxil"].map(|build| {
            let bytes = std::fs::read(own.join(format!("{name}.{build}"))).expect("the bytes");
            let source = match build {
                "dxbc" => Source::Dxbc(&bytes),
                _ => Source::Dxil(&bytes),
            };
            convert(source, &VariantKey::default(), None).map_err(|e| e.to_string())
        })
    };
    names.iter().map(|n| (n.clone(), made(n))).collect()
}

/// Both routes ask the same of the pipeline for one source.
#[test]
fn both_builds_of_a_pixel_program_ask_the_same_of_the_pipeline() {
    let mut compared = 0;
    for (name, builds) in both_builds() {
        if let [Ok(a), Ok(b)] = builds {
            assert_eq!(a.reflection.extras, b.reflection.extras, "{name}");
            compared += 1;
        }
    }
    assert!(compared > 40, "{compared}");
}

/// Direct3D takes a derivative wherever a program asks for one, which WGSL allows only where told: every program's text
/// says so.
#[test]
fn derivatives_may_be_taken_anywhere_on_both_routes() {
    for (name, builds) in both_builds() {
        for made in builds.into_iter().flatten() {
            let m = &made.modules[0];
            let flags = naga::back::wgsl::WriterFlags::empty();
            let text = naga::back::wgsl::write_string(&m.module, &m.info, flags);
            let text = text.unwrap_or_else(|e| panic!("{name}: {e}"));
            let off = "diagnostic(off, derivative_uniformity);";
            assert!(
                text.contains(off),
                "{name}: {}",
                &text[..200.min(text.len())]
            );
        }
    }
}
