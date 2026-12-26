//! What `convert` refuses and what a variant changes.

use std::path::Path;
use wcontainers_gpu::{
    format::Format, reflect::AddedBinding, reflect::DrawBaseSource, reflect::HelperSlot,
    reflect::HelperValue, reflect::Interpolation, reflect::LinkedValues, reflect::SLOT_KINDS,
    reflect::ScalarKind, reflect::SlotKind, reflect::SystemValue, reflect::TargetInShader,
    reflect::TexelBufferRoute, reflect::VariantFlags, reflect::VariantKey, state::VertexFormat,
};
use wcontainers_shaders::{ConvertError, Source, convert};

fn read(path: &str) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

fn rig(name: &str) -> Vec<u8> {
    read(&format!("../graphics-test/shaders/{name}"))
}

fn wgsl(c: &wcontainers_shaders::Converted) -> String {
    let m = &c.modules[0];
    naga::back::wgsl::write_string(&m.module, &m.info, naga::back::wgsl::WriterFlags::empty())
        .unwrap()
}

/// The GLSL ES 3.00 the WebGL 2 back end writes (its options, as `tests/corpus.rs` copies them).
fn glsl(c: &wcontainers_shaders::Converted) -> Result<String, String> {
    let m = &c.modules[0];
    let options = naga::back::glsl::Options {
        version: naga::back::glsl::Version::Embedded {
            version: 300,
            is_webgl: true,
        },
        writer_flags: naga::back::glsl::WriterFlags::FORCE_POINT_SIZE,
        ..Default::default()
    };
    let pipeline = naga::back::glsl::PipelineOptions {
        shader_stage: m.module.entry_points[0].stage,
        entry_point: wcontainers_shaders::ENTRY_POINT.into(),
        multiview: None,
    };
    let mut text = String::new();
    naga::back::glsl::Writer::new(
        &mut text,
        &m.module,
        &m.info,
        &options,
        &pipeline,
        naga::proc::BoundsCheckPolicies::default(),
    )
    .and_then(|mut w| w.write().map(|_| ()))
    .map_err(|e| format!("{e}"))?;
    Ok(text)
}

/// Every rewrite not built yet is refused by name on both routes, never answered with the plain
/// program.
#[test]
fn unbuilt_variants_are_refused_by_name() {
    let dxbc = rig("dxbc/samplers.ps_sample.dxbc");
    let dxil = rig("dxil/samplers.ps_sample.dxil");
    let cases: Vec<(VariantKey, &str)> = vec![
        (
            VariantKey {
                flags: VariantFlags::PROVOKING_LAST,
                ..Default::default()
            },
            wcontainers_shaders::refusal::PROVOKING_REWRITE,
        ),
        (
            VariantKey {
                storage_packed: 1,
                ..Default::default()
            },
            wcontainers_shaders::refusal::STORAGE_PACKED,
        ),
        (
            VariantKey {
                layout: [1; 32],
                ..Default::default()
            },
            wcontainers_shaders::refusal::ROOT_SIGNATURE_LAYOUT,
        ),
    ];
    for (key, name) in cases {
        for source in [Source::Dxbc(&dxbc), Source::Dxil(&dxil)] {
            let got = convert(source, &key, None).map(|_| ());
            assert_eq!(got, Err(ConvertError::Unsupported(name)), "{key:?}");
        }
    }
    let got = convert(Source::Dxbc(&dxbc), &VariantKey::default(), Some(&[0; 4])).map(|_| ());
    assert_eq!(
        got,
        Err(ConvertError::Unsupported(
            wcontainers_shaders::refusal::ROOT_SIGNATURE_LAYOUT
        ))
    );
    assert!(convert(Source::Dxbc(&dxbc), &VariantKey::default(), None).is_ok());
    assert!(convert(Source::Dxil(&dxil), &VariantKey::default(), None).is_ok());
}

/// A container whose checksum does not match its bytes is refused, as Direct3D refuses it.
#[test]
fn a_container_with_a_wrong_checksum_is_refused() {
    for (name, mut bytes, dxil) in [
        ("triangle.ps.dxbc", rig("dxbc/triangle.ps.dxbc"), false),
        ("triangle.ps.dxil", rig("dxil/triangle.ps.dxil"), true),
    ] {
        let at = bytes.len() - 8;
        bytes[at] ^= 1;
        let source = if dxil {
            Source::Dxil(&bytes)
        } else {
            Source::Dxbc(&bytes)
        };
        match convert(source, &VariantKey::default(), None) {
            Err(ConvertError::Rejected(why)) => assert!(why.contains("checksum"), "{name}: {why}"),
            other => panic!("{name}: {:?}", other.map(|_| ())),
        }
    }
}

/// Direct3D 12's numbering (DXIL, and DXBC of shader model 5.1, which only Direct3D 12 runs): each
/// kind's slots are the program's resources in (space, register) order, so two textures at one
/// register in two spaces get the first two texture bindings and the sampled pairs name slots.
/// Shader model 5.0 keeps Direct3D 11's numbering, the register.
#[test]
fn register_spaces_are_numbered_by_the_programs_own_slots() {
    for source in [
        Source::Dxbc(&read("tests/own/ps_spaces.dxbc")),
        Source::Dxil(&read("tests/own/ps_spaces.dxil")),
    ] {
        let c = convert(source, &VariantKey::default(), None).unwrap();
        let mut bindings: Vec<_> = c
            .reflection
            .bindings
            .iter()
            .map(|b| {
                (
                    b.kind,
                    b.space,
                    b.register,
                    b.set,
                    b.binding,
                    b.binding - SLOT_KINDS[b.kind as usize].first_binding,
                )
            })
            .collect();
        bindings.sort_by_key(|b| b.4);
        assert_eq!(
            bindings,
            [
                (SlotKind::Sampler, 0, 0, 1, 16, 0),
                (SlotKind::Texture, 0, 0, 1, 32, 0),
                (SlotKind::Texture, 1, 0, 1, 33, 1),
            ]
        );
        let mut pairs = c.reflection.sampled_pairs.clone();
        pairs.sort();
        assert_eq!(pairs, [(0, 0), (1, 0)]);
    }
    // Shader model 5.0: the register is the slot, gaps kept.
    let c = convert(
        Source::Dxbc(&read("tests/own/ps_textured.dxbc")),
        &VariantKey::default(),
        None,
    )
    .unwrap();
    assert!(
        c.reflection
            .bindings
            .iter()
            .all(|b| (b.binding - SLOT_KINDS[b.kind as usize].first_binding) == b.register)
    );
}

/// A vertex program writes each output as the pixel program reads it, taken from the pixel program's
/// reflection, so the two link on WebGPU and GLSL ES.
#[test]
fn vertex_outputs_take_the_pixel_programs_interpolation() {
    let ps = convert(
        Source::Dxbc(&read("tests/own/ps_flat.dxbc")),
        &VariantKey::default(),
        None,
    )
    .unwrap();
    let asked: Vec<_> = ps
        .reflection
        .inputs
        .iter()
        .filter(|v| v.system.is_none() && v.interpolation != Interpolation::Perspective)
        .map(|v| (v.location, v.interpolation))
        .collect();
    assert_eq!(asked, [(1, Interpolation::Flat)]);
    let key = VariantKey {
        output_interpolation: asked,
        ..Default::default()
    };
    let vs = convert(Source::Dxbc(&read("tests/own/vs_shade.dxbc")), &key, None).unwrap();
    let text = wgsl(&vs);
    assert!(text.contains("@location(1) @interpolate(flat)"), "{text}");
    assert!(!text.contains("@location(2) @interpolate(flat)"), "{text}");
    let out = vs
        .reflection
        .outputs
        .iter()
        .find(|v| v.location == 1)
        .unwrap();
    assert_eq!(out.interpolation, Interpolation::Flat);

    // The same on the DXIL route, for the rig's vertex shader's colour.
    let key = VariantKey {
        output_interpolation: vec![(1, Interpolation::LinearCentroid)],
        ..Default::default()
    };
    let vs = convert(Source::Dxil(&rig("dxil/triangle.vs.dxil")), &key, None).unwrap();
    let text = wgsl(&vs);
    assert!(
        text.contains("@location(1) @interpolate(linear, centroid)"),
        "{text}"
    );
}

fn own_pair(name: &str) -> [Vec<u8>; 2] {
    [
        read(&format!("tests/own/{name}.dxbc")),
        read(&format!("tests/own/{name}.dxil")),
    ]
}

/// Converts by both routes under `key`; returns each route's result.
fn both(code: &[Vec<u8>; 2], key: &VariantKey) -> [wcontainers_shaders::Converted; 2] {
    [
        convert(Source::Dxbc(&code[0]), key, None).unwrap(),
        convert(Source::Dxil(&code[1]), key, None).unwrap(),
    ]
}

fn slot(value: HelperValue, offset: u32) -> HelperSlot {
    HelperSlot { value, offset }
}

/// The last vertex stage's rewrites: the viewport adjustment's helper follows the draw's bases in one
/// block, and clip depth is rewritten.
#[test]
fn vertex_variants_extend_the_helper_block_on_both_routes() {
    let vs = own_pair("vs_transform");
    let key = VariantKey {
        flags: VariantFlags::VIEWPORT_ADJUST
            | VariantFlags::VIEWPORT_DEPTH_FLIP
            | VariantFlags::CLIP_DEPTH_REWRITE,
        draw_base: DrawBaseSource::Helpers,
        ..Default::default()
    };
    for c in both(&vs, &key) {
        assert_eq!(
            c.reflection.helpers,
            [
                slot(HelperValue::DrawBase, 0),
                slot(HelperValue::ViewportAdjust, 16)
            ]
        );
        assert_eq!(c.reflection.helper_size, 32);
        let text = wgsl(&c);
        assert!(text.contains("viewport: vec4<f32>"), "{text}");
        assert!(text.contains("2f *"), "{text}");
    }
    let key = VariantKey {
        flags: VariantFlags::VIEWPORT_ADJUST,
        ..Default::default()
    };
    for c in both(&vs, &key) {
        assert_eq!(c.reflection.helpers, [slot(HelperValue::ViewportAdjust, 0)]);
        assert_eq!(c.reflection.helper_size, 16);
    }
}

/// The pixel stage's rewrites on both routes: the sample mask, counting, dual-source outputs, the
/// level-of-detail bias and level counts from the helper block.
/// Early tests in the program read the attachment's depth and stencil at their helper bindings,
/// each covered sample's on four samples, and discard in the prologue; other counts are refused.
#[test]
fn early_tests_read_the_attachment_before_the_program() {
    let textured = own_pair("ps_textured");
    let key = |samples, flags| VariantKey {
        flags: VariantFlags::EARLY_TESTS | flags,
        samples,
        ..Default::default()
    };
    for c in both(&textured, &key(1, VariantFlags::empty())) {
        assert_eq!(c.reflection.helpers, [slot(HelperValue::EarlyTests, 0)]);
        assert_eq!(c.reflection.helper_size, 32);
        let text = wgsl(&c);
        assert!(
            text.contains("@group(3) @binding(9) \nvar early_depth: texture_depth_2d;"),
            "{text}"
        );
        assert!(
            text.contains("@group(3) @binding(10) \nvar early_stencil: texture_2d<u32>;"),
            "{text}"
        );
        assert!(text.contains("discard;"), "{text}");
    }
    for c in both(&textured, &key(4, VariantFlags::empty())) {
        let text = wgsl(&c);
        assert!(text.contains("texture_depth_multisampled_2d"), "{text}");
        assert!(text.contains("@builtin(sample_mask)"), "{text}");
    }
    for c in both(&textured, &key(1, VariantFlags::DEPTH_BIAS)) {
        assert_eq!(
            c.reflection.helpers,
            [
                slot(HelperValue::DepthBias, 0),
                slot(HelperValue::EarlyTests, 16)
            ]
        );
    }
    for (samples, name) in [
        (0, wcontainers_shaders::refusal::SAMPLE_COUNT),
        (2, wcontainers_shaders::refusal::EARLY_TESTS_SAMPLES),
    ] {
        for source in [Source::Dxbc(&textured[0]), Source::Dxil(&textured[1])] {
            let got = convert(source, &key(samples, VariantFlags::empty()), None).map(|_| ());
            assert_eq!(got, Err(ConvertError::Unsupported(name)));
        }
    }
}

#[test]
fn pixel_variants_convert_on_both_routes() {
    let textured = own_pair("ps_textured");
    let key = VariantKey {
        flags: VariantFlags::SAMPLE_MASK,
        ..Default::default()
    };
    for c in both(&textured, &key) {
        assert_eq!(c.reflection.helpers, [slot(HelperValue::SampleMask, 0)]);
        assert!(wgsl(&c).contains("@builtin(sample_mask)"));
    }
    let key = VariantKey {
        flags: VariantFlags::COUNTING,
        ..Default::default()
    };
    for c in both(&textured, &key) {
        let text = wgsl(&c);
        assert!(text.contains("vec4<f32>(1f, 1f, 1f, "), "{text}");
        // The entry point writes location 0 alone.
        let m = &c.modules[0].module;
        let result = m.entry_points[0].function.result.as_ref().unwrap();
        let naga::TypeInner::Struct { members, .. } = &m.types[result.ty].inner else {
            panic!("{text}")
        };
        let bindings: Vec<_> = members.iter().map(|m| m.binding.clone()).collect();
        assert!(
            matches!(
                &bindings[..],
                [Some(naga::Binding::Location { location: 0, .. })]
            ),
            "{text}"
        );
    }
    let key = VariantKey {
        lod_bias: 1,
        ..Default::default()
    };
    for c in both(&textured, &key) {
        assert_eq!(
            c.reflection.helpers,
            [slot(HelperValue::LodBias { sampler: 0 }, 0)]
        );
        let text = wgsl(&c);
        assert!(text.contains("textureSampleBias("), "{text}");
    }
    let key = VariantKey {
        flags: VariantFlags::DUAL_SOURCE,
        ..Default::default()
    };
    for c in both(&own_pair("ps_dual"), &key) {
        let text = wgsl(&c);
        assert!(text.contains("@blend_src(1)"), "{text}");
    }
    assert_eq!(
        convert(Source::Dxbc(&textured[0]), &key, None).map(|_| ()),
        Err(ConvertError::Unsupported(
            wcontainers_shaders::refusal::DUAL_SOURCE_WITHOUT_TWO_TARGETS
        ))
    );
    let key = VariantKey {
        flags: VariantFlags::TEXTURE_INFO,
        ..Default::default()
    };
    for c in both(&own_pair("ps_levels"), &key) {
        assert_eq!(
            c.reflection.helpers,
            [slot(HelperValue::TextureLevels { texture: 0 }, 0)]
        );
        let text = wgsl(&c);
        assert!(!text.contains("textureNumLevels"), "{text}");
        // The size is asked of the texture and chosen against the helper's level count.
        assert!(
            text.contains("textureDimensions") && text.contains("select("),
            "{text}"
        );
    }
}

/// A target whose format takes another type than the program's output gets the output's bits as the
/// format's type, as Direct3D writes them; normalised formats and combining are refused by name.
#[test]
fn targets_of_another_type_take_the_outputs_bits() {
    let target = |format, combine| VariantKey {
        targets_in_shader: vec![TargetInShader {
            target: 0,
            format,
            combine,
        }],
        ..Default::default()
    };
    let scalar = |c: &wcontainers_shaders::Converted| {
        let o = c.reflection.outputs.iter();
        o.filter(|o| o.system == Some(SystemValue::Target(0)))
            .map(|o| o.scalar)
            .collect::<Vec<_>>()
    };
    for (pair, format, cast, kind) in [
        (
            "ps_textured",
            Format::Rgba32Uint,
            "bitcast<vec4<u32>>",
            ScalarKind::Uint,
        ),
        (
            "ps_textured",
            Format::R32Sint,
            "bitcast<vec4<i32>>",
            ScalarKind::Sint,
        ),
        (
            "ps_integer",
            Format::Rgba32Float,
            "bitcast<vec4<f32>>",
            ScalarKind::Float,
        ),
    ] {
        let dxbc = read(&format!("tests/own/{pair}.dxbc"));
        let dxil = std::fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/own/{pair}.dxil")),
        );
        let mut sources = vec![Source::Dxbc(&dxbc)];
        sources.extend(dxil.as_deref().ok().map(Source::Dxil));
        for source in sources {
            let c = convert(source, &target(format, false), None).unwrap();
            let text = wgsl(&c);
            assert!(text.contains(cast), "{pair}: {text}");
            assert_eq!(scalar(&c), [kind], "{pair}");
        }
    }
    // The same type: the program is unchanged.
    let code = own_pair("ps_textured");
    let plain = convert(Source::Dxbc(&code[0]), &VariantKey::default(), None).unwrap();
    let same = convert(
        Source::Dxbc(&code[0]),
        &target(Format::Rgba32Float, false),
        None,
    )
    .unwrap();
    assert_eq!(wgsl(&plain), wgsl(&same));
    // Normalised targets stored as the integers of the same bits: the output is encoded.
    for (format, kind) in [
        (Format::Rgba8Unorm, ScalarKind::Uint),
        (Format::R16Unorm, ScalarKind::Uint),
        (Format::Rg16Snorm, ScalarKind::Sint),
    ] {
        for c in both(&code, &target(format, false)) {
            assert_eq!(scalar(&c), [kind], "{format:?}");
            let text = wgsl(&c);
            assert!(!text.contains("bitcast<vec4<"), "{text}");
            glsl(&c).unwrap_or_else(|e| panic!("{format:?}: {e}\n{text}"));
        }
    }
    let integer = read("tests/own/ps_integer.dxbc");
    let got = convert(
        Source::Dxbc(&integer),
        &target(Format::R16Unorm, false),
        None,
    )
    .map(|_| ());
    assert_eq!(
        got,
        Err(ConvertError::Unsupported(
            wcontainers_shaders::refusal::TARGETS_IN_SHADER
        ))
    );
    for (key, name) in [
        (
            target(Format::Bgra8Unorm, false),
            wcontainers_shaders::refusal::NORM_AS_INTEGER,
        ),
        (
            target(Format::Rgba32Float, true),
            wcontainers_shaders::refusal::SAMPLE_COUNT,
        ),
        (
            VariantKey {
                samples: 4,
                ..target(Format::R16Unorm, true)
            },
            wcontainers_shaders::refusal::BLEND_IN_SHADER_MULTISAMPLED,
        ),
    ] {
        let got = convert(Source::Dxbc(&code[0]), &key, None).map(|_| ());
        assert_eq!(got, Err(ConvertError::Unsupported(name)));
    }
    // Combined with the old value: the copy at its binding and the codes in the helper block, on
    // both routes, written as GLSL ES too.
    for (format, kind) in [
        (Format::R16Unorm, ScalarKind::Uint),
        (Format::Rgba16Snorm, ScalarKind::Sint),
        (Format::Rgba32Float, ScalarKind::Float),
    ] {
        let key = VariantKey {
            samples: 1,
            ..target(format, true)
        };
        for c in both(&code, &key) {
            assert_eq!(scalar(&c), [kind], "{format:?}");
            assert!(
                c.reflection
                    .helpers
                    .iter()
                    .any(|h| h.value == HelperValue::TargetCombine { target: 0 }),
                "{format:?}"
            );
            let copy = c.modules[0].module.global_variables.iter().any(|(_, g)| {
                g.binding
                    == Some(naga::ResourceBinding {
                        group: wcontainers_gpu::reflect::HELPER_SET,
                        binding: wcontainers_gpu::reflect::TARGET_COPY_BINDING,
                    })
            });
            assert!(copy, "{format:?}");
            let text = wgsl(&c);
            glsl(&c).unwrap_or_else(|e| panic!("{format:?}: {e}\n{text}"));
        }
    }
    let vs = own_pair("vs_transform");
    let got = convert(
        Source::Dxbc(&vs[0]),
        &target(Format::Rgba32Uint, false),
        None,
    )
    .map(|_| ());
    assert_eq!(
        got,
        Err(ConvertError::Unsupported(
            wcontainers_shaders::refusal::TARGETS_IN_SHADER
        ))
    );
}

/// The minimum level-of-detail clamp: samples go through the merged sampler of their pair in the helper
/// set, composed with the sampler's bias in one callee; loads and gathers are checked against the
/// clamp; comparisons are refused, since their out-of-bounds answer depends on the sampler's function.
#[test]
fn min_lod_clamp_samples_through_the_merged_sampler() {
    let key = VariantKey {
        lod_bias: 1,
        min_lod_clamped: 1,
        ..Default::default()
    };
    for c in both(&own_pair("ps_textured"), &key) {
        assert_eq!(
            c.reflection.helpers,
            [
                slot(HelperValue::LodBias { sampler: 0 }, 0),
                // Right after the bias, as std140 packs it (GLSL ES reads the block so).
                slot(HelperValue::MinLod { texture: 0 }, 8)
            ]
        );
        let text = wgsl(&c);
        assert!(text.contains("@group(3) @binding(16)"), "{text}");
        assert!(text.contains("textureSampleBias("), "{text}");
        assert!(text.contains("select("), "{text}");
    }
    let key = VariantKey {
        min_lod_clamped: 1,
        ..Default::default()
    };
    for name in [
        "dxbc/samplers.ps_gather.dxbc",
        "dxil/samplers.ps_gather.dxil",
    ] {
        let source = rig(name);
        let source = if name.ends_with("dxil") {
            Source::Dxil(&source)
        } else {
            Source::Dxbc(&source)
        };
        let c = convert(source, &key, None).unwrap();
        let text = wgsl(&c);
        assert!(text.contains("textureGather("), "{text}");
        assert!(!text.contains("@group(3) @binding(16)"), "{text}");
        assert!(text.contains("select("), "{text}");
    }
    for name in [
        "dxbc/samplers.ps_compare.dxbc",
        "dxil/samplers.ps_compare.dxil",
    ] {
        let source = rig(name);
        let source = if name.ends_with("dxil") {
            Source::Dxil(&source)
        } else {
            Source::Dxbc(&source)
        };
        assert_eq!(
            convert(source, &key, None).map(|_| ()),
            Err(ConvertError::Unsupported(
                wcontainers_shaders::refusal::MIN_LOD_ON_COMPARISON
            ))
        );
    }
}

/// A vertex program's clip distances become the common form's built-in array, on both routes.
#[test]
fn clip_distances_are_the_built_in_array() {
    for c in both(&own_pair("vs_clip"), &VariantKey::default()) {
        let text = wgsl(&c);
        assert!(text.contains("enable clip_distances;"), "{text}");
        assert!(
            text.contains("@builtin(clip_distances) b1_: array<f32, 2>")
                || text.contains("array<f32, 2>"),
            "{text}"
        );
        assert!(
            c.reflection
                .outputs
                .iter()
                .any(|o| o.system == Some(wcontainers_gpu::reflect::SystemValue::ClipDistance)),
            "{:?}",
            c.reflection.outputs
        );
    }
}

/// Clip distances are listed as the signature has them, one value per register with its mask, so a
/// front counting their components gets every distance, also when they span two registers; the
/// program clips by that many in the program.
#[test]
fn clip_distances_are_listed_per_signature_register() {
    use wcontainers_gpu::reflect::SystemValue;
    for (name, count, registers) in [("vs_clip", 2, 1), ("vs_clip_six", 6, 2)] {
        let code = own_pair(name);
        for c in both(&code, &VariantKey::default()) {
            let clips: Vec<_> = c
                .reflection
                .outputs
                .iter()
                .filter(|o| o.system == Some(SystemValue::ClipDistance))
                .collect();
            let components: u32 = clips.iter().map(|o| o.mask.count_ones()).sum();
            assert_eq!((components, clips.len()), (count, registers), "{clips:?}");
            assert!(
                wgsl(&c).contains(&format!("array<f32, {count}>")),
                "{}",
                wgsl(&c)
            );
        }
        let location = both(&code, &VariantKey::default())[0]
            .reflection
            .outputs
            .iter()
            .filter(|o| o.system.is_none())
            .map(|o| o.location + 1)
            .max()
            .unwrap();
        let key = VariantKey {
            flags: VariantFlags::CLIP_DISTANCE,
            linked: LinkedValues {
                location,
                clip_distances: count as u8,
            },
            ..Default::default()
        };
        for c in both(&code, &key) {
            assert!(!wgsl(&c).contains("clip_distances"), "{}", wgsl(&c));
        }
    }
}

/// Constant buffers read as storage move to the storage range, named as added.
#[test]
fn constants_read_as_storage_are_added_bindings() {
    let key = VariantKey {
        constants_as_storage: 1,
        ..Default::default()
    };
    for c in both(&own_pair("vs_transform"), &key) {
        let b = c
            .reflection
            .bindings
            .iter()
            .find(|b| b.added.is_some())
            .unwrap();
        assert_eq!(b.kind, SlotKind::Storage);
        assert_eq!(
            b.binding,
            SLOT_KINDS[SlotKind::Storage as usize].first_binding
        );
        assert_eq!(b.added, Some(AddedBinding::ConstantsAsStorage(0)));
        assert!(wgsl(&c).contains("var<storage>"), "{}", wgsl(&c));
        // Its registers are runtime-sized, so an index past the declared array reads the buffer.
        let m = &c.modules[0].module;
        let (_, g) = m
            .global_variables
            .iter()
            .find(|(_, g)| g.binding.is_some_and(|r| r.binding == b.binding))
            .unwrap();
        let array = match &m.types[g.ty].inner {
            naga::TypeInner::Struct { members, .. } => members.last().unwrap().ty,
            _ => g.ty,
        };
        assert!(
            matches!(
                m.types[array].inner,
                naga::TypeInner::Array {
                    size: naga::ArraySize::Dynamic,
                    ..
                }
            ),
            "{}",
            wgsl(&c)
        );
    }
}

/// The targets' sample count is read only where the variant fixes it, on both routes.
#[test]
fn the_sample_count_comes_from_the_variant() {
    let code = own_pair("ps_samples");
    let key = VariantKey {
        samples: 4,
        ..Default::default()
    };
    for (source, fixed) in [
        (Source::Dxbc(&code[0]), Source::Dxbc(&code[0])),
        (Source::Dxil(&code[1]), Source::Dxil(&code[1])),
    ] {
        assert_eq!(
            convert(source, &VariantKey::default(), None).map(|_| ()),
            Err(ConvertError::Unsupported(
                wcontainers_shaders::refusal::SAMPLE_COUNT
            ))
        );
        let text = wgsl(&convert(fixed, &key, None).unwrap());
        assert!(text.contains("4u"), "{text}");
    }
}

/// Depth bias in the program writes the biased depth from its helper, on both routes, and leaves a
/// depth the program writes itself as it is.
#[test]
fn depth_bias_writes_the_biased_depth() {
    let key = VariantKey {
        flags: VariantFlags::DEPTH_BIAS,
        ..Default::default()
    };
    for c in both(&own_pair("ps_textured"), &key) {
        assert_eq!(c.reflection.helpers, [slot(HelperValue::DepthBias, 0)]);
        let text = wgsl(&c);
        assert!(text.contains("@builtin(frag_depth)"), "{text}");
        assert!(text.contains("dpdx("), "{text}");
    }
    let own = convert(Source::Dxbc(&read("tests/own/ps_depth.dxbc")), &key, None).unwrap();
    let text = wgsl(&own);
    assert_eq!(text.matches("@builtin(frag_depth)").count(), 1, "{text}");
}

/// Bases from an indirect draw's arguments: the bases' block becomes the arguments' place, and the
/// argument buffer is read in set 3, on both routes.
#[test]
fn draw_bases_from_arguments_read_the_argument_buffer() {
    let key = VariantKey {
        draw_base: DrawBaseSource::Arguments,
        ..Default::default()
    };
    for c in both(&own_pair("vs_transform"), &key) {
        assert_eq!(c.reflection.helpers, [slot(HelperValue::DrawArguments, 0)]);
        let text = wgsl(&c);
        assert!(
            text.contains("@group(3) @binding(11) \nvar<storage> draw_arguments: array<u32>"),
            "{text}"
        );
        assert!(
            text.contains(wcontainers_shaders::ARGUMENTS_OFFSET),
            "{text}"
        );
    }
}

/// The draw's arguments keep the helper block's other members: a typed view's place
/// (`TexelBufferView`) stays where it was, read by the program as before.
#[test]
fn draw_arguments_keep_the_typed_views_place() {
    for draw_base in [DrawBaseSource::Helpers, DrawBaseSource::Arguments] {
        let key = VariantKey {
            draw_base,
            texel_buffers: TexelBufferRoute::Storage,
            texel_formats: vec![(0, Format::R32Float)],
            ..Default::default()
        };
        for c in both(&own_pair("vs_texels"), &key) {
            let bases = match draw_base {
                DrawBaseSource::Arguments => HelperValue::DrawArguments,
                _ => HelperValue::DrawBase,
            };
            assert_eq!(c.reflection.helpers[0], slot(bases, 0), "{draw_base:?}");
            // The view's own set and binding: the first texture slot's, of a vertex program.
            let view = HelperValue::TexelBufferView {
                set: 0,
                binding: 32,
            };
            let values: Vec<_> = c.reflection.helpers.iter().map(|h| h.value).collect();
            assert_eq!(values, [bases, view], "{draw_base:?}");
        }
    }
}

/// Clip distances and depth clamping in the program, on both routes: the vertex program writes its
/// distances and unclamped z at the linked location instead of the built-in, and the pixel program
/// reads them there, discards (one sample) or clears samples (four), and writes the clamped depth.
#[test]
fn clip_distances_and_depth_clamp_pass_through_the_linked_location() {
    let vs = own_pair("vs_clip");
    let ps = own_pair("ps_textured");
    let plain = both(&vs, &VariantKey::default());
    let location = plain[0]
        .reflection
        .outputs
        .iter()
        .filter(|o| o.system.is_none())
        .map(|o| o.location + 1)
        .max()
        .unwrap();
    let flags = VariantFlags::CLIP_DISTANCE | VariantFlags::DEPTH_CLAMP;
    let linked = LinkedValues {
        location,
        clip_distances: 2,
    };
    let key = VariantKey {
        flags,
        linked,
        ..Default::default()
    };
    for c in both(&vs, &key) {
        let text = wgsl(&c);
        assert!(!text.contains("clip_distances"), "{text}");
        assert!(text.contains(&format!("@location({location})")), "{text}");
        assert_eq!(
            wcontainers_shaders::capabilities(&c.modules[0].module),
            wcontainers_shaders::WEBGPU_CAPABILITIES
        );
    }
    for samples in [1, 4] {
        let key = VariantKey {
            flags,
            linked,
            samples,
            ..Default::default()
        };
        for c in both(&ps, &key) {
            assert_eq!(c.reflection.helpers, [slot(HelperValue::DepthRange, 0)]);
            let text = wgsl(&c);
            assert!(text.contains(&format!("@location({location})")), "{text}");
            assert!(text.contains("discard"), "{text}");
            assert!(text.contains("@builtin(frag_depth)"), "{text}");
            assert_eq!(
                text.contains("@builtin(sample_mask)"),
                samples == 4,
                "{text}"
            );
        }
    }
    let refused = |key: VariantKey, code: &[Vec<u8>; 2], name| {
        for source in [Source::Dxbc(&code[0]), Source::Dxil(&code[1])] {
            assert_eq!(
                convert(source, &key, None).map(|_| ()),
                Err(ConvertError::Unsupported(name))
            );
        }
    };
    let key = VariantKey {
        flags: VariantFlags::CLIP_DISTANCE,
        linked,
        ..Default::default()
    };
    refused(key.clone(), &ps, wcontainers_shaders::refusal::SAMPLE_COUNT);
    refused(
        VariantKey {
            samples: 2,
            ..key.clone()
        },
        &ps,
        wcontainers_shaders::refusal::CLIP_DISTANCE_SAMPLES,
    );
    refused(
        VariantKey {
            linked: LinkedValues {
                location,
                clip_distances: 1,
            },
            ..key.clone()
        },
        &vs,
        wcontainers_shaders::refusal::LINKED_CLIP_DISTANCE_COUNT,
    );
    refused(
        VariantKey {
            linked: LinkedValues {
                location,
                clip_distances: 3,
            },
            ..key.clone()
        },
        &vs,
        wcontainers_shaders::refusal::LINKED_CLIP_DISTANCE_COUNT,
    );
    refused(
        VariantKey {
            linked: LinkedValues {
                location: 0,
                clip_distances: 2,
            },
            ..key
        },
        &vs,
        wcontainers_shaders::refusal::LINKED_LOCATION_TAKEN,
    );
}

/// A pixel program reading its clip distances, on both routes: refused by name without the
/// distances in the linked values (no back end reads the built-in in a pixel program), read from
/// them with, and refused where it reads more than they hold (one named distance among them).
#[test]
fn clip_distances_a_pixel_program_reads_come_from_the_linked_values() {
    let ps = own_pair("ps_clip_read");
    let location = 3;
    let key = |clip_distances| VariantKey {
        flags: VariantFlags::CLIP_DISTANCE,
        linked: LinkedValues {
            location,
            clip_distances,
        },
        samples: 1,
        ..Default::default()
    };
    for source in [Source::Dxbc(&ps[0]), Source::Dxil(&ps[1])] {
        let plain = VariantKey {
            samples: 1,
            ..Default::default()
        };
        assert_eq!(
            convert(source, &plain, None).map(|_| ()),
            Err(ConvertError::Unsupported(
                wcontainers_shaders::refusal::CLIP_DISTANCE
            ))
        );
        let c = convert(source, &key(6), None).unwrap();
        let text = wgsl(&c);
        assert!(!text.contains("clip_distances"), "{text}");
        assert!(text.contains(&format!("@location({location})")), "{text}");
        assert!(
            text.contains(&format!("@location({})", location + 1)),
            "{text}"
        );
        assert!(text.contains("discard"), "{text}");
        let reads: Vec<_> = c
            .reflection
            .inputs
            .iter()
            .filter(|v| v.system == Some(wcontainers_gpu::reflect::SystemValue::ClipDistance))
            .map(|v| v.mask)
            .collect();
        assert_eq!(reads.iter().map(|m| m.count_ones()).sum::<u32>(), 6);
        for fewer in [5, 1] {
            assert_eq!(
                convert(source, &key(fewer), None).map(|_| ()),
                Err(ConvertError::Unsupported(
                    wcontainers_shaders::refusal::LINKED_CLIP_DISTANCE_COUNT
                )),
                "{fewer} linked"
            );
        }
    }
}

/// Cull distances a pixel program reads, on both routes (`vs_cull_read`'s four over two registers, the
/// second shared with clip distances; `ps_cull_read` reading three of them): refused by name without
/// `CULL_DISTANCE_LINKED`; with it the vertex program keeps its built-in and passes the four after
/// its clip distances' slot, and the pixel program reads them from there; a geometry program is
/// refused it by name.
#[test]
fn cull_distances_a_pixel_program_reads_come_from_the_linked_values() {
    let (vs, ps) = (own_pair("vs_cull_read"), own_pair("ps_cull_read"));
    let gs = own_pair("gs_distances");
    let location = 2;
    let key = VariantKey {
        flags: VariantFlags::CULL_DISTANCE_LINKED | VariantFlags::CLIP_DISTANCE,
        linked: LinkedValues {
            location,
            clip_distances: 2,
        },
        samples: 1,
        ..Default::default()
    };
    let plain = VariantKey {
        samples: 1,
        ..Default::default()
    };
    fn on(route: usize, code: &[Vec<u8>; 2]) -> Source<'_> {
        match route {
            0 => Source::Dxbc(&code[0]),
            _ => Source::Dxil(&code[1]),
        }
    }
    for route in 0..2 {
        assert_eq!(
            convert(on(route, &ps), &plain, None).map(|_| ()),
            Err(ConvertError::Unsupported(
                wcontainers_shaders::refusal::CULL_DISTANCE
            ))
        );
        let c = convert(on(route, &ps), &key, None).unwrap();
        let text = wgsl(&c);
        assert!(!text.contains("cull_distance"), "{text}");
        assert!(
            text.contains(&format!("@location({})", location + 1)),
            "{text}"
        );
        assert!(
            !text.contains(&format!("@location({})", location + 2)),
            "{text}"
        );

        let v = convert(on(route, &vs), &key, None).unwrap();
        let m = &v.modules[0].module;
        let result = m.entry_points[0].function.result.as_ref().unwrap();
        let naga::TypeInner::Struct { members, .. } = &m.types[result.ty].inner else {
            panic!("{result:?}")
        };
        let bindings: Vec<_> = members.iter().filter_map(|m| m.binding.clone()).collect();
        let at = |l: u32| {
            bindings
                .iter()
                .any(|b| matches!(b, naga::Binding::Location { location, .. } if *location == l))
        };
        assert!(
            at(location) && at(location + 1) && !at(location + 2),
            "{bindings:?}"
        );
        assert!(
            bindings.contains(&naga::Binding::BuiltIn(naga::BuiltIn::CullDistance)),
            "{bindings:?}"
        );
        assert!(
            !bindings.contains(&naga::Binding::BuiltIn(naga::BuiltIn::ClipDistances)),
            "{bindings:?}"
        );

        let geometry = VariantKey {
            flags: VariantFlags::CULL_DISTANCE_LINKED,
            ..Default::default()
        };
        assert_eq!(
            convert(on(route, &gs), &geometry, None).map(|_| ()),
            Err(ConvertError::Unsupported(
                wcontainers_shaders::refusal::GEOMETRY_VARIANT
            ))
        );
    }
}

/// Cull distances linked beside a primitive's number from the stage helper sit after that number:
/// with `PRIMITIVE_ID_FROM_STAGE` as well as `CULL_DISTANCE_LINKED`, the clip distances' slot at 2
/// and the primitive's number after it at 3, the pixel program reads the four cull distances at 4
/// and the vertex program writes them there, on both routes (its linked values from 2: the clip
/// distances' slot and the cull distances); neither uses 3 for them.
#[test]
fn cull_distances_beside_the_primitive_number_sit_after_it() {
    let (vs, ps) = (own_pair("vs_cull_read"), own_pair("ps_cull_read"));
    let location = 2;
    let key = VariantKey {
        flags: VariantFlags::CULL_DISTANCE_LINKED
            | VariantFlags::CLIP_DISTANCE
            | VariantFlags::PRIMITIVE_ID_FROM_STAGE,
        linked: LinkedValues {
            location,
            clip_distances: 2,
        },
        samples: 1,
        ..Default::default()
    };
    for route in 0..2 {
        let on = |code: &[Vec<u8>; 2]| match route {
            0 => convert(Source::Dxbc(&code[0]), &key, None).unwrap(),
            _ => convert(Source::Dxil(&code[1]), &key, None).unwrap(),
        };
        let text = wgsl(&on(&ps));
        assert!(
            text.contains(&format!("@location({})", location + 2)),
            "{text}"
        );
        assert!(
            !text.contains(&format!("@location({})", location + 1)),
            "{text}"
        );
        let v = on(&vs);
        let m = &v.modules[0].module;
        let result = m.entry_points[0].function.result.as_ref().unwrap();
        let naga::TypeInner::Struct { members, .. } = &m.types[result.ty].inner else {
            panic!("{result:?}")
        };
        let mut locations: Vec<u32> = members
            .iter()
            .filter_map(|m| match m.binding {
                Some(naga::Binding::Location { location: l, .. }) if l >= location => Some(l),
                _ => None,
            })
            .collect();
        locations.sort_unstable();
        assert_eq!(locations, [location, location + 2], "route {route}");
    }
}

/// Mirror-once addressing in the program: the sampler's state from the helper block picks the axes to
/// fold, and the implicit level becomes the unfolded coordinate's gradients; gathers, comparisons and
/// texel offsets are refused by name.
#[test]
fn mirror_once_folds_the_coordinate_with_its_own_gradients() {
    let key = VariantKey {
        mirror_once_in_shader: 1,
        ..Default::default()
    };
    for c in both(&own_pair("ps_textured"), &key) {
        assert_eq!(
            c.reflection.helpers,
            [slot(HelperValue::SamplerState { sampler: 0 }, 0)]
        );
        assert_eq!(c.reflection.helper_size, 48);
        let text = wgsl(&c);
        assert!(text.contains("textureSampleGrad("), "{text}");
        assert!(text.contains("abs("), "{text}");
        assert!(text.contains("== 4u"), "{text}");
    }
    let every = VariantKey {
        mirror_once_in_shader: !0,
        ..Default::default()
    };
    for (name, reason) in [
        ("samplers.ps_gather", "MirrorOnceOnGather"),
        ("samplers.ps_compare", "MirrorOnceOnComparison"),
    ] {
        for source in [
            Source::Dxbc(&rig(&format!("dxbc/{name}.dxbc"))),
            Source::Dxil(&rig(&format!("dxil/{name}.dxil"))),
        ] {
            assert_eq!(
                convert(source, &every, None).map(|_| ()),
                Err(ConvertError::Unsupported(reason))
            );
        }
    }
}

/// Pulled vertex inputs leave the entry point, each read from its own added storage binding by the
/// helper block's offset, stride, divisor and bias, on both routes.
#[test]
fn pulled_inputs_are_added_bindings_read_by_the_helpers() {
    let key = VariantKey {
        pulled: vec![(0, VertexFormat::Float32x3), (1, VertexFormat::Unorm16x2)],
        ..Default::default()
    };
    for c in both(&own_pair("vs_transform"), &key) {
        let added: Vec<_> = c
            .reflection
            .bindings
            .iter()
            .filter_map(|b| b.added)
            .collect();
        assert_eq!(
            added,
            [AddedBinding::PulledStream(0), AddedBinding::PulledStream(1)]
        );
        assert_eq!(
            c.reflection.helpers,
            [
                slot(HelperValue::PulledStream { input: 0 }, 0),
                slot(HelperValue::PulledStream { input: 1 }, 16)
            ]
        );
        let text = wgsl(&c);
        let main = &text[text.find("fn main(").unwrap()..];
        let inputs = &main[..main.find("->").unwrap()];
        assert!(!inputs.contains("@location"), "{text}");
        assert!(inputs.contains("@builtin(instance_index)"), "{text}");
        assert!(text.contains("arrayLength((&pulled_1_))"), "{text}");
    }
}

/// Constant buffers read through a texture: the buffer's binding becomes an added texture binding,
/// read by texel fetches, on both routes, for a fixed row (`vs_transform`) and a row picked at run
/// time (`ps_rows`).
#[test]
fn constants_read_through_a_texture_are_texel_fetches() {
    let key = VariantKey {
        constants_as_texture: 1,
        ..Default::default()
    };
    for name in ["vs_transform", "ps_rows"] {
        let code = [
            read(&format!("tests/own/{name}.dxbc")),
            read(&format!("tests/own/{name}.dxil")),
        ];
        for c in both(&code, &key) {
            let b = c
                .reflection
                .bindings
                .iter()
                .find(|b| b.added.is_some())
                .unwrap();
            assert_eq!(b.kind, SlotKind::Texture);
            assert_eq!(b.added, Some(AddedBinding::ConstantsAsTexture(0)));
            let text = wgsl(&c);
            assert!(text.contains("texture_2d<u32>"), "{text}");
            assert!(text.contains("textureLoad"), "{text}");
            assert!(!text.contains("var<uniform>"), "{text}");
        }
    }
}

/// Filtering in the program: every sample of a filtered texture, or through a sampler whose border the
/// program applies, becomes a call into the filter library reading texels with loads, by the sampler's
/// state and border colour from the helper block; the pair leaves the reflection. Every shape of texture
/// the library serves converts on both routes; comparisons and cubes are refused by name.
#[test]
fn filtering_in_the_program_reads_texels_with_loads() {
    for key in [
        VariantKey {
            filter_in_shader: 1,
            ..Default::default()
        },
        VariantKey {
            border_in_shader: 1,
            lod_bias: 1,
            flags: VariantFlags::TEXTURE_INFO,
            ..Default::default()
        },
    ] {
        for c in both(&own_pair("ps_textured"), &key) {
            assert!(c.reflection.sampled_pairs.is_empty());
            let values: Vec<_> = c.reflection.helpers.iter().map(|s| s.value).collect();
            assert!(values.contains(&HelperValue::SamplerState { sampler: 0 }));
            assert!(values.contains(&HelperValue::BorderColor { sampler: 0 }));
            let text = wgsl(&c);
            assert!(!text.contains("textureSample"), "{text}");
            assert!(text.contains("textureLoad("), "{text}");
            // GLSL ES has no level count, which the WebGL 2 back end's fronts read from the helpers.
            if key.flags.contains(VariantFlags::TEXTURE_INFO) {
                assert!(!text.contains("textureNumLevels"), "{text}");
                glsl(&c).unwrap_or_else(|e| panic!("{key:?}: {e}\n{text}"));
            }
        }
    }
    let every = VariantKey {
        filter_in_shader: !0,
        flags: VariantFlags::TEXTURE_INFO,
        ..Default::default()
    };
    for name in [
        "samplers.ps_gather",
        "samplers.ps_sample",
        "textures.ps_1d",
        "textures.ps_2d_array",
        "textures.ps_3d",
        "textures.ps_mips",
    ] {
        let c = convert(
            Source::Dxbc(&rig(&format!("dxbc/{name}.dxbc"))),
            &every,
            None,
        )
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(!wgsl(&c).contains("textureSample"), "{name}");
        if name != "textures.ps_1d" {
            glsl(&c).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        assert!(!wgsl(&c).contains("textureGather"), "{name}");
    }
    // Comparisons take depth textures, which back ends compare and filter natively; the plain reads
    // of a depth texture are filtered from its loads.
    let c = convert(
        Source::Dxbc(&rig("dxbc/samplers.ps_compare.dxbc")),
        &every,
        None,
    )
    .unwrap();
    assert!(wgsl(&c).contains("textureSampleCompare"), "{}", wgsl(&c));
    let shadow = own_pair("ps_shadow");
    for c in both(&shadow, &every) {
        let text = wgsl(&c);
        assert!(text.contains("textureSampleCompare"), "{text}");
        assert!(text.contains("filter_sample"), "{text}");
        assert!(!text.contains("textureSample("), "{text}");
        assert!(!text.contains("textureGather("), "{text}");
    }
    assert_eq!(
        convert(
            Source::Dxbc(&rig("dxbc/textures.ps_cube.dxbc")),
            &every,
            None
        )
        .map(|_| ()),
        Err(ConvertError::Unsupported(
            wcontainers_shaders::refusal::FILTER_IN_SHADER_ON_CUBE
        ))
    );
}

/// A texture a front stores as the integer format of the same bits (`decoded`) is declared as that
/// format on both routes, read only by loads (samples and gathers filtered from them, size queries
/// kept), and written by both back ends; a format with no such integer format, or a texture that
/// is not a single-sampled float one, is refused by name.
#[test]
fn decoded_textures_are_read_as_integers() {
    let refused = |name| Err(ConvertError::Unsupported(name));
    for (format, texels) in [
        (Format::R16Unorm, "u32"),
        (Format::Rg16Snorm, "i32"),
        (Format::Rgba8Snorm, "i32"),
        (Format::Rgb10a2Unorm, "u32"),
    ] {
        for flags in [VariantFlags::empty(), VariantFlags::TEXTURE_INFO] {
            let key = VariantKey {
                decoded: vec![(0, format)],
                lod_bias: 1,
                flags,
                ..Default::default()
            };
            for c in both(&own_pair("ps_filter"), &key) {
                assert!(c.reflection.sampled_pairs.is_empty());
                let text = wgsl(&c);
                assert!(text.contains(&format!("texture_2d<{texels}>")), "{text}");
                assert!(!text.contains("texture_2d<f32>"), "{text}");
                assert!(!text.contains("textureSample"), "{text}");
                assert!(text.contains("textureDimensions"), "{text}");
                if flags.contains(VariantFlags::TEXTURE_INFO) {
                    glsl(&c).unwrap_or_else(|e| panic!("{format:?}: {e}\n{text}"));
                }
            }
        }
    }
    let every = VariantKey {
        decoded: (0..8).map(|slot| (slot, Format::Rgba16Unorm)).collect(),
        flags: VariantFlags::TEXTURE_INFO,
        ..Default::default()
    };
    for name in [
        "samplers.ps_gather",
        "samplers.ps_sample",
        "textures.ps_2d_array",
        "textures.ps_3d",
        "textures.ps_mips",
    ] {
        let c = convert(
            Source::Dxbc(&rig(&format!("dxbc/{name}.dxbc"))),
            &every,
            None,
        )
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        let text = wgsl(&c);
        for float in [
            "texture_2d<f32>",
            "texture_2d_array<f32>",
            "texture_3d<f32>",
        ] {
            assert!(!text.contains(float), "{name}: {text}");
        }
        glsl(&c).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
    let [dxbc, dxil] = own_pair("ps_filter");
    for format in [Format::Bgra8Unorm, Format::R32Float, Format::Rgba8Uint] {
        let key = VariantKey {
            decoded: vec![(0, format)],
            ..Default::default()
        };
        for source in [Source::Dxbc(&dxbc), Source::Dxil(&dxil)] {
            assert_eq!(
                convert(source, &key, None).map(|_| ()),
                refused(wcontainers_shaders::refusal::DECODED_FORMAT),
                "{format:?}"
            );
        }
    }
    let key = VariantKey {
        decoded: vec![(0, Format::R16Unorm)],
        ..Default::default()
    };
    assert_eq!(
        convert(Source::Dxbc(&own_pair("ps_shadow")[0]), &key, None).map(|_| ()),
        refused(wcontainers_shaders::refusal::DECODED_TEXTURE)
    );
}

/// A four-channel float storage texture both read and written (shader model 6's half writes) has
/// no read-write storage form in WebGPU: plain, it is refused by name; through a buffer, it is
/// read and written there.
#[test]
fn read_written_four_channel_storage_goes_through_a_buffer() {
    let code = read("tests/own/ps_halves.dxil");
    let mut key = VariantKey {
        storage_formats: vec![(0, wcontainers_gpu::format::Format::Rgba32Float)],
        ..VariantKey::default()
    };
    let refused = convert(Source::Dxil(&code), &key, None).map(|c| wgsl(&c));
    assert!(
        matches!(
            refused,
            Err(ConvertError::Unsupported(
                wcontainers_shaders::refusal::READ_WRITE_STORAGE_FORMAT
            ))
        ),
        "{refused:?}"
    );
    key.texels_through_buffer = 1;
    let text = wgsl(&convert(Source::Dxil(&code), &key, None).unwrap());
    assert!(!text.contains("texture_storage"), "{text}");
}

/// An array of textures is one texture per element, at the registers Direct3D 12 gives the range,
/// and an element picked at run time is chosen by a switch, by both routes.
#[test]
fn texture_arrays_are_a_texture_per_element() {
    for path in ["tests/own/ps_array.dxil", "tests/own/ps_array.dxbc"] {
        let code = read(path);
        let source = match path.ends_with(".dxil") {
            true => Source::Dxil(&code),
            false => Source::Dxbc(&code),
        };
        let c = convert(source, &VariantKey::default(), None).unwrap();
        let mut textures: Vec<_> = c
            .reflection
            .bindings
            .iter()
            .filter(|b| b.kind == SlotKind::Texture)
            .map(|b| {
                (
                    b.register,
                    b.binding - SLOT_KINDS[b.kind as usize].first_binding,
                )
            })
            .collect();
        textures.sort_unstable();
        assert_eq!(textures, [(0, 0), (1, 1), (2, 2), (3, 3)], "{path}");
        let text = wgsl(&c);
        assert!(text.contains("switch"), "{path}: {text}");
        assert_eq!(
            text.matches("texture_2d<f32>;").count(),
            4,
            "{path}: {text}"
        );
    }
}

/// An array of storage textures is one storage texture per element, each of its view's format; a
/// read or store after a pick at run time is a switch, by both routes.
#[test]
fn storage_texture_arrays_are_a_storage_texture_per_element() {
    const ELEMENTS: u32 = 4;
    let key = VariantKey {
        storage_formats: (0..ELEMENTS).map(|s| (s, Format::R32Uint)).collect(),
        ..Default::default()
    };
    for path in [
        "tests/own/cs_image_array.dxil",
        "tests/own/cs_image_array.dxbc",
    ] {
        let code = read(path);
        let source = || match path.ends_with(".dxil") {
            true => Source::Dxil(&code),
            false => Source::Dxbc(&code),
        };
        let c = convert(source(), &key, None).unwrap();
        let mut storage: Vec<_> = c
            .reflection
            .bindings
            .iter()
            .filter(|b| b.kind == SlotKind::Storage)
            .map(|b| {
                (
                    b.register,
                    b.binding - SLOT_KINDS[b.kind as usize].first_binding,
                )
            })
            .collect();
        storage.sort_unstable();
        assert_eq!(
            storage,
            (0..ELEMENTS).map(|r| (r, r)).collect::<Vec<_>>(),
            "{path}"
        );
        let text = wgsl(&c);
        assert_eq!(
            text.matches("texture_storage_2d<r32uint,read_write>;")
                .count(),
            ELEMENTS as usize,
            "{path}: {text}"
        );
        assert!(text.matches("switch").count() >= 3, "{path}: {text}");
        assert_eq!(
            convert(source(), &VariantKey::default(), None).err(),
            Some(ConvertError::Unsupported(
                wcontainers_shaders::refusal::STORAGE_FORMAT
            )),
            "{path}"
        );
    }
}

/// `cs_buffer_array`'s arrays as declared (kind, register, elements), the unbounded ones sized
/// by [`buffer_array_ranges`].
const BUFFER_ARRAYS: [(SlotKind, u32, u32); 5] = [
    (SlotKind::Uniform, 0, 2),
    (SlotKind::Texture, 0, 3),
    (SlotKind::Texture, 3, 2),
    (SlotKind::Storage, 0, 2),
    (SlotKind::Storage, 2, 2),
];

/// The root signature ranges `cs_buffer_array` is converted under: the unbounded `rest` and `more`
/// take the two registers past their first.
fn buffer_array_ranges() -> Vec<(SlotKind, u32, std::ops::Range<u32>)> {
    let end = |kind| {
        BUFFER_ARRAYS
            .iter()
            .filter(|a| a.0 == kind)
            .map(|a| a.1 + a.2)
            .max()
            .unwrap()
    };
    [SlotKind::Texture, SlotKind::Storage]
        .into_iter()
        .map(|kind| (kind, 0, 0..end(kind)))
        .collect()
}

/// Arrays of constant buffers and typed buffers (fxc's shader model 5.1 and dxc's 6.0), two declared
/// without a length, by both routes: every element a binding at its register, sized by the root
/// signature's ranges, and refused by name without them.
#[test]
fn buffer_arrays_are_a_binding_per_element() {
    let formats = |kind| {
        BUFFER_ARRAYS
            .iter()
            .filter(|a| a.0 == kind)
            .flat_map(|a| a.1..a.1 + a.2)
            .map(|r| (r, Format::R32Uint))
            .collect()
    };
    let key = VariantKey {
        texel_buffers: wcontainers_gpu::reflect::TexelBufferRoute::Storage,
        texel_formats: formats(SlotKind::Texture),
        storage_formats: formats(SlotKind::Storage),
        register_ranges: buffer_array_ranges(),
        ..Default::default()
    };
    let without_ranges = VariantKey {
        register_ranges: Vec::new(),
        ..key.clone()
    };
    let dxbc = read("tests/own/cs_buffer_array.dxbc");
    let dxil = read("tests/own/cs_buffer_array.dxil");
    for source in [Source::Dxbc(&dxbc), Source::Dxil(&dxil)] {
        let c = convert(source, &key, None).unwrap_or_else(|e| panic!("{source:?}: {e}"));
        for (kind, first, elements) in BUFFER_ARRAYS {
            for register in first..first + elements {
                let b = c
                    .reflection
                    .bindings
                    .iter()
                    .find(|b| b.kind == kind && b.register == register)
                    .unwrap_or_else(|| panic!("{kind:?} {register}: {:?}", c.reflection.bindings));
                assert_eq!(
                    (
                        b.binding - SLOT_KINDS[b.kind as usize].first_binding,
                        b.count
                    ),
                    (register, 1),
                    "{b:?}"
                );
            }
        }
        let text = wgsl(&c);
        assert!(text.matches("switch").count() >= 5, "{text}");
        assert_eq!(
            convert(source, &without_ranges, None).err(),
            Some(ConvertError::Unsupported(
                wcontainers_shaders::refusal::UNBOUNDED_RESOURCE_ARRAY
            )),
            "{source:?}"
        );
    }
}

/// Arrays of structured buffers (`cs_structured_array`, fxc's shader model 5.1 and dxc's 6.0), one
/// declared without a length, by both routes: every element a binding at its register, sized by the
/// root signature's ranges, and refused by name without them.
#[test]
fn structured_buffer_arrays_are_a_binding_per_element_on_both_routes() {
    let key = VariantKey {
        register_ranges: vec![(SlotKind::Texture, 0, 0..5), (SlotKind::Storage, 0, 0..3)],
        ..Default::default()
    };
    let without_ranges = VariantKey::default();
    let dxbc = read("tests/own/cs_structured_array.dxbc");
    let dxil = read("tests/own/cs_structured_array.dxil");
    for source in [Source::Dxbc(&dxbc), Source::Dxil(&dxil)] {
        let c = convert(source, &key, None).unwrap_or_else(|e| panic!("{source:?}: {e}"));
        for (kind, n) in [(SlotKind::Texture, 5), (SlotKind::Storage, 3)] {
            for register in 0..n {
                let b = c
                    .reflection
                    .bindings
                    .iter()
                    .find(|b| b.kind == kind && b.register == register)
                    .unwrap_or_else(|| panic!("{kind:?} {register}: {:?}", c.reflection.bindings));
                assert_eq!(
                    (
                        b.binding - SLOT_KINDS[b.kind as usize].first_binding,
                        b.count
                    ),
                    (register, 1),
                    "{b:?}"
                );
            }
        }
        assert_eq!(
            convert(source, &without_ranges, None).err(),
            Some(ConvertError::Unsupported(
                wcontainers_shaders::refusal::UNBOUNDED_RESOURCE_ARRAY
            )),
            "{source:?}"
        );
    }
}

/// Arrays of typed buffers alone (`cs_typed_array`), one of each kind declared without a length, by
/// both routes: every element a binding at its register, sized by the root signature's ranges, and
/// refused by name without them or past the slots a kind holds.
#[test]
fn typed_buffer_arrays_are_a_binding_per_element_on_both_routes() {
    let ranges = vec![(SlotKind::Texture, 0, 0..5), (SlotKind::Storage, 0, 0..3)];
    let formats = |n: u32| (0..n).map(|r| (r, Format::R32Uint)).collect();
    let key = VariantKey {
        texel_buffers: wcontainers_gpu::reflect::TexelBufferRoute::Storage,
        texel_formats: formats(5),
        storage_formats: formats(3),
        register_ranges: ranges.clone(),
        ..Default::default()
    };
    let dxbc = read("tests/own/cs_typed_array.dxbc");
    let dxil = read("tests/own/cs_typed_array.dxil");
    for source in [Source::Dxbc(&dxbc), Source::Dxil(&dxil)] {
        let c = convert(source, &key, None).unwrap_or_else(|e| panic!("{source:?}: {e}"));
        for (kind, n) in [(SlotKind::Texture, 5), (SlotKind::Storage, 3)] {
            for register in 0..n {
                let b = c
                    .reflection
                    .bindings
                    .iter()
                    .find(|b| b.kind == kind && b.register == register)
                    .unwrap_or_else(|| panic!("{kind:?} {register}: {:?}", c.reflection.bindings));
                assert_eq!(
                    (
                        b.binding - SLOT_KINDS[b.kind as usize].first_binding,
                        b.count
                    ),
                    (register, 1),
                    "{b:?}"
                );
            }
        }
        let without = VariantKey {
            register_ranges: Vec::new(),
            ..key.clone()
        };
        assert_eq!(
            convert(source, &without, None).err(),
            Some(ConvertError::Unsupported(
                wcontainers_shaders::refusal::UNBOUNDED_RESOURCE_ARRAY
            ))
        );
    }
    // Past the storage slots: the DXIL route refuses before making the elements.
    let past = VariantKey {
        register_ranges: vec![
            ranges[0].clone(),
            (
                SlotKind::Storage,
                0,
                0..SLOT_KINDS[SlotKind::Storage as usize].slots + 1,
            ),
        ],
        ..key
    };
    assert_eq!(
        convert(Source::Dxil(&dxil), &past, None).err(),
        Some(ConvertError::Unsupported(
            wcontainers_shaders::refusal::BINDINGS_BEYOND_LIMIT
        ))
    );
}

/// A texture both compared against and read plainly (`ps_shadow`: compared samples, a sample, a
/// sample at level 0, a load and a gather) is one depth texture by both routes, its plain reads
/// widened to (depth, 0, 0, 1), with no other texture declared.
#[test]
fn textures_compared_and_read_plainly_are_depth_textures() {
    let code = own_pair("ps_shadow");
    for (route, c) in ["dxbc", "dxil"]
        .into_iter()
        .zip(both(&code, &VariantKey::default()))
    {
        let text = wgsl(&c);
        assert_eq!(
            text.matches("texture_depth_2d;").count(),
            1,
            "{route}: {text}"
        );
        assert!(!text.contains("texture_2d<"), "{route}: {text}");
        assert!(text.contains("textureSampleCompare("), "{route}: {text}");
        assert!(text.contains("textureLoad("), "{route}: {text}");
        assert!(text.contains("textureGather("), "{route}: {text}");
    }
}

/// Shader model 4.0 loads of a multisampled texture (`ps_msloop`: the sample picked in an unrolled
/// loop, at `pos.xy`; `ps_msswap`: at `pos.yx`) read at the coordinates each names.
#[test]
fn shader_model_4_multisampled_loads_keep_their_coordinates() {
    let code = |name: &str| read(&format!("tests/own/{name}.dxbc"));
    let [straight, swapped] = ["ps_msloop", "ps_msswap"].map(|name| {
        let c = convert(Source::Dxbc(&code(name)), &VariantKey::default(), None).unwrap();
        let text = wgsl(&c);
        eprintln!("{name}:\n{text}");
        text
    });
    assert_ne!(straight, swapped);
}

/// A multisampled array texture is refused by name until the key gives its layer count; then each
/// layer after the first is an added texture binding, and loads switch on the layer, by both routes.
#[test]
fn multisampled_array_layers_are_a_texture_each() {
    let code = own_pair("ps_msarray");
    for (route, source) in [
        ("dxbc", Source::Dxbc(&code[0])),
        ("dxil", Source::Dxil(&code[1])),
    ] {
        assert_eq!(
            convert(source, &VariantKey::default(), None).unwrap_err(),
            ConvertError::Unsupported(wcontainers_shaders::refusal::MULTISAMPLED_ARRAY_TEXTURE),
            "{route}"
        );
        let key = VariantKey {
            texture_layers: vec![(0, 3)],
            ..VariantKey::default()
        };
        let c = convert(source, &key, None).unwrap();
        let mut textures: Vec<_> = c
            .reflection
            .bindings
            .iter()
            .filter(|b| b.kind == SlotKind::Texture)
            .map(|b| (b.binding, b.added))
            .collect();
        textures.sort_unstable_by_key(|t| t.0);
        let first = SLOT_KINDS[SlotKind::Texture as usize].first_binding;
        assert_eq!(
            textures,
            [
                (first, None),
                (first + 1, Some(AddedBinding::TextureLayer(0, 1))),
                (first + 2, Some(AddedBinding::TextureLayer(0, 2))),
            ],
            "{route}"
        );
        let text = wgsl(&c);
        assert_eq!(
            text.matches("texture_multisampled_2d<f32>;").count(),
            3,
            "{route}: {text}"
        );
        assert!(text.contains("switch"), "{route}: {text}");
    }
}

/// A view's component mapping: reads of the slot are composed from the mapping, by both routes; a
/// gather of a component gathers the one it maps to, or is the constant it maps to.
#[test]
fn swizzled_slots_compose_what_they_read() {
    use wcontainers_gpu::reflect::ViewComponent as C;
    for (name, map) in [
        ("ps_textured", [C::B, C::One, C::Zero, C::R]),
        ("ps_mingather", [C::G, C::R, C::Zero, C::A]),
        ("ps_mingather", [C::One, C::One, C::One, C::One]),
    ] {
        let code = own_pair(name);
        let key = VariantKey {
            swizzled: vec![(0, map)],
            ..VariantKey::default()
        };
        let plain = both(&code, &VariantKey::default());
        for (c, plain) in both(&code, &key).iter().zip(&plain) {
            assert_ne!(wgsl(c), wgsl(plain), "{name} {map:?}");
        }
    }
}

/// A mapped depth view read whole takes the mapping in the (depth, 0, 0, 1) it reads, by both routes;
/// with red moved off the first component to zero or one, comparisons convert too, to that
/// constant; through green, blue or alpha they are refused by name.
#[test]
fn mapped_depth_views_compose_what_they_read() {
    use wcontainers_gpu::reflect::ViewComponent as C;
    let key = |map| VariantKey {
        swizzled: vec![(0, map)],
        ..VariantKey::default()
    };
    let code = own_pair("ps_shadow_wide");
    let plain = both(&code, &VariantKey::default());
    for (c, plain) in both(&code, &key([C::R, C::A, C::One, C::G]))
        .iter()
        .zip(&plain)
    {
        assert_ne!(wgsl(c), wgsl(plain));
    }
    both(&own_pair("ps_shadow"), &key([C::R, C::R, C::R, C::One]));
    for name in ["ps_shadow", "ps_shadow_wide"] {
        let code = own_pair(name);
        let plain = both(&code, &VariantKey::default());
        for moved in [[C::Zero, C::R, C::A, C::G], [C::One, C::A, C::R, C::G]] {
            for (c, plain) in both(&code, &key(moved)).iter().zip(&plain) {
                assert_ne!(wgsl(c), wgsl(plain), "{name} {moved:?}");
            }
        }
        for source in [Source::Dxbc(&code[0]), Source::Dxil(&code[1])] {
            assert_eq!(
                convert(source, &key([C::G, C::R, C::One, C::R]), None).err(),
                Some(ConvertError::Unsupported(
                    wcontainers_shaders::refusal::SWIZZLED_DEPTH
                )),
                "{name}"
            );
        }
    }
}

/// Gathers of a depth texture's other components convert by both routes, plainly and, through a
/// mapping keeping red in the first and the gathered component, by comparison; a comparison gather
/// of another component through no mapping is refused by name on both, the DXIL one included,
/// whose channel dxil-spirv's SPIR-V drops.
#[test]
fn depth_gathers_of_other_components_convert_where_exact() {
    use wcontainers_gpu::reflect::ViewComponent as C;
    both(&own_pair("ps_shadow_gathers"), &VariantKey::default());
    let kept = VariantKey {
        swizzled: vec![(0, [C::R; 4])],
        ..VariantKey::default()
    };
    for name in [
        "ps_shadow_compared_green",
        "ps_shadow_compared_blue",
        "ps_shadow_compared_alpha",
    ] {
        let code = own_pair(name);
        for source in [Source::Dxbc(&code[0]), Source::Dxil(&code[1])] {
            assert_eq!(
                convert(source, &VariantKey::default(), None).err(),
                Some(ConvertError::Unsupported(
                    wcontainers_shaders::refusal::DEPTH_GATHER_COMPONENT
                )),
                "{name}"
            );
        }
        both(&code, &kept);
    }
}

/// Wave minimums and maximums of signed values the converted DXIL holds as unsigned words read them
/// as signed and give the result back as the words.
#[test]
fn wave_minimums_of_the_other_signedness_read_their_operands_as_named() {
    let code = read("tests/own/ps_wave_signed.dxil");
    let c = convert(Source::Dxil(&code), &VariantKey::default(), None).unwrap();
    let text = wgsl(&c);
    for op in ["subgroupMin(bitcast<i32>(", "subgroupMax(bitcast<i32>("] {
        assert!(text.contains(op), "{op}: {text}");
    }
}

/// Atomic minimums and maximums of the other signedness than their memory's other operations are
/// compare-exchange loops, reported as the program's own slow path, by both routes.
#[test]
fn atomics_of_the_other_signedness_are_exchange_loops() {
    for c in both(&own_pair("cs_atomics"), &VariantKey::default()) {
        assert_eq!(
            c.reflection.slow_paths,
            [wcontainers_gpu::slow::SlowPath::AtomicExchangeLoop]
        );
        assert!(wgsl(&c).contains("atomicCompareExchangeWeak"));
    }
    for name in ["ps_textured", "cs_shared"] {
        for c in both(&own_pair(name), &VariantKey::default()) {
            assert!(c.reflection.slow_paths.is_empty(), "{name}");
        }
    }
}

/// Raw and structured shader resource views are storage buffers at texture slots: by both routes
/// they give their element's size, and reading views from an offset gives each of them, and the
/// storage view, a helper value.
#[test]
fn shader_resource_buffers_give_their_stride_and_offsets() {
    let code = own_pair("cs_readonly");
    for c in both(&code, &VariantKey::default()) {
        let read: Vec<_> = c
            .reflection
            .bindings
            .iter()
            .filter(|b| b.kind == SlotKind::Texture)
            .collect();
        assert_eq!(read.len(), 2, "{:?}", c.reflection.bindings);
        let word = core::mem::size_of::<u32>() as u32;
        assert!(read.iter().all(|b| b.stride == word), "{read:?}");
    }
    let key = VariantKey {
        flags: VariantFlags::STORAGE_OFFSET,
        ..Default::default()
    };
    for c in both(&code, &key) {
        let mut offsets: Vec<_> = c
            .reflection
            .helpers
            .iter()
            .filter_map(|h| match h.value {
                HelperValue::StorageOffset { set, binding } => Some((set, binding)),
                _ => None,
            })
            .collect();
        offsets.sort();
        let mut moved: Vec<_> = c
            .reflection
            .bindings
            .iter()
            .filter(|b| b.stride != 0)
            .map(|b| (b.set, b.binding))
            .collect();
        moved.sort();
        assert_eq!(offsets.len(), 3, "{:?}", c.reflection.helpers);
        assert_eq!(offsets, moved, "{:?}", c.reflection.bindings);
    }
}

/// Every storage view (not the counters) gives its element's size, by both routes; reading views from
/// an offset (`STORAGE_OFFSET`) gives each of them a helper value and a valid module.
#[test]
fn storage_bindings_give_their_stride_and_offsets() {
    let code = own_pair("cs_atomics");
    for c in both(&code, &VariantKey::default()) {
        let storage: Vec<_> = c
            .reflection
            .bindings
            .iter()
            .filter(|b| b.kind == SlotKind::Storage)
            .collect();
        assert_eq!(storage.len(), 5, "{:?}", c.reflection.bindings);
        assert!(storage.iter().all(|b| b.stride == 4), "{storage:?}");
    }
    let key = VariantKey {
        flags: VariantFlags::STORAGE_OFFSET,
        ..Default::default()
    };
    for c in both(&code, &key) {
        let offsets: Vec<_> = c
            .reflection
            .helpers
            .iter()
            .filter_map(|h| match h.value {
                HelperValue::StorageOffset { set, binding } => Some((set, binding)),
                _ => None,
            })
            .collect();
        let mut storage: Vec<_> = c
            .reflection
            .bindings
            .iter()
            .filter(|b| b.kind == SlotKind::Storage && b.stride != 0)
            .map(|b| (b.set, b.binding))
            .collect();
        storage.sort();
        let mut sorted = offsets.clone();
        sorted.sort();
        assert_eq!(sorted, storage, "{:?}", c.reflection.helpers);
    }
}

/// 1D textures and arrays (`cs_one_d`: loads, samples with an offset and gradients, sizes and stores)
/// are 2D textures one texel high by both routes; atomic operations on one are refused by name. The
/// array's float layer is rounded (to the nearest, ties to even, as Direct3D does) before it becomes an
/// integer by both routes.
#[test]
fn one_d_textures_are_2d_textures_one_texel_high() {
    let key = VariantKey {
        storage_formats: vec![(0, Format::R32Float), (1, Format::R32Uint)],
        ..Default::default()
    };
    for (route, c) in ["dxbc", "dxil"]
        .into_iter()
        .zip(both(&own_pair("cs_one_d"), &key))
    {
        let text = wgsl(&c);
        assert!(!text.contains("_1d"), "{route}: {text}");
        assert!(text.contains("round("), "{route}: {text}");
        for declared in [
            "texture_2d<f32>",
            "texture_2d_array<f32>",
            "texture_storage_2d<r32float,write>",
            "texture_storage_2d_array<r32uint,write>",
        ] {
            assert!(text.contains(declared), "{route}: {declared}: {text}");
        }
    }
}

/// Textures bound through views of another component kind than declared (`texel_formats` at texture
/// slots): each such texture is declared in its view's kind and its loads read the view's values by
/// their bits; slots of the declared kind are left as they are; a sample through such a view is
/// refused by name.
#[test]
fn textures_of_another_kind_are_read_by_their_bits() {
    let code = own_pair("cs_view_kinds");
    let declared = VariantKey {
        storage_formats: vec![(0, Format::Rgba32Uint)],
        ..Default::default()
    };
    let plain = both(&code, &declared);
    let key = VariantKey {
        texel_formats: vec![
            (0, Format::Rgba8Uint),
            (1, Format::Rgba8Unorm),
            (2, Format::Rgba16Sint),
        ],
        ..declared.clone()
    };
    for (plain, viewed) in plain.iter().zip(both(&code, &key)) {
        let before = wgsl(plain);
        assert_eq!(before.matches("texture_2d<f32>").count(), 1, "{before}");
        let text = wgsl(&viewed);
        // The float declaration now holds unsigned texels and the unsigned one floats; the signed
        // one, bound in its own kind, is unchanged.
        for kind in ["u32", "f32", "i32"] {
            let declared = format!("texture_2d<{kind}>");
            assert_eq!(text.matches(&declared).count(), 1, "{kind}: {text}");
        }
        assert!(text.contains("bitcast<vec4<f32>>"), "{text}");
        assert!(text.contains("bitcast<vec4<u32>>"), "{text}");
    }
    let sampled = own_pair("cs_view_sampled");
    let uint_view = VariantKey {
        texel_formats: vec![(0, Format::Rgba8Uint)],
        storage_formats: vec![(0, Format::Rgba32Uint)],
        ..Default::default()
    };
    for source in [Source::Dxbc(&sampled[0]), Source::Dxil(&sampled[1])] {
        assert_eq!(
            convert(source, &uint_view, None).err(),
            Some(ConvertError::Unsupported(
                wcontainers_shaders::refusal::SAMPLED_VIEW_KIND
            ))
        );
        let float_view = VariantKey {
            texel_formats: vec![(0, Format::Rgba16Float)],
            ..uint_view.clone()
        };
        convert(source, &float_view, None).unwrap();
    }
}

/// A level-of-detail query reads its sampler's state and bias (and its texture's per-resource clamp
/// where the key asks for one) from the helper block, each once also where the variant filters
/// through the same sampler in the program; the GLSL ES 3.00 writer takes it with the level count
/// from the helpers (`TEXTURE_INFO`, as WebGL 2's fronts give it). Both routes alike, the DXIL
/// route's reader stand-ins gone.
#[test]
fn level_of_detail_queries_read_the_samplers_state_from_the_helpers() {
    let code = own_pair("ps_lod");
    let values = |c: &wcontainers_shaders::Converted| -> Vec<HelperValue> {
        c.reflection.helpers.iter().map(|h| h.value).collect()
    };
    for source in [Source::Dxbc(&code[0]), Source::Dxil(&code[1])] {
        let plain = convert(source, &VariantKey::default(), None).unwrap();
        assert_eq!(
            values(&plain),
            [
                HelperValue::SamplerState { sampler: 0 },
                HelperValue::LodBias { sampler: 0 }
            ]
        );
        let text = wgsl(&plain);
        assert_eq!(text.matches("fn level_of_detail(").count(), 1, "{text}");
        assert!(!text.contains("image_query_lod"), "{text}");
        let key = VariantKey {
            filter_in_shader: 1,
            lod_bias: 1,
            min_lod_clamped: 1,
            flags: VariantFlags::TEXTURE_INFO,
            ..Default::default()
        };
        let varied = convert(source, &key, None).unwrap();
        let mut found = values(&varied);
        found.sort_by_key(|v| format!("{v:?}"));
        let before = found.len();
        found.dedup();
        assert_eq!(found.len(), before, "{found:?}");
        assert!(
            found.contains(&HelperValue::MinLod { texture: 0 }),
            "{found:?}"
        );
        glsl(&varied).unwrap();
    }
    // One query a coordinate gives both values.
    let text = wgsl(&convert(Source::Dxbc(&code[0]), &VariantKey::default(), None).unwrap());
    assert_eq!(text.matches("level_of_detail(").count(), 3, "{text}");
}

/// Samples with Direct3D's per-sample clamp (implicit, biased and with gradients) take gradients from
/// the library's `clamped_gradients`, which reads the sampler's state and bias from the helper block;
/// both routes alike, the DXIL route's reader stand-ins gone, and the GLSL ES 3.00 writer takes them.
/// A sampler's bias applied by the variant (`lod_bias`) is read once.
#[test]
fn clamped_samples_take_their_gradients_from_the_library() {
    let code = own_pair("ps_clamp");
    for source in [Source::Dxbc(&code[0]), Source::Dxil(&code[1])] {
        let plain = convert(source, &VariantKey::default(), None).unwrap();
        assert_eq!(
            plain
                .reflection
                .helpers
                .iter()
                .map(|h| h.value)
                .collect::<Vec<_>>(),
            [
                HelperValue::SamplerState { sampler: 0 },
                HelperValue::LodBias { sampler: 0 }
            ]
        );
        let text = wgsl(&plain);
        assert_eq!(text.matches("fn clamped_gradients(").count(), 1, "{text}");
        assert_eq!(text.matches("textureSampleGrad(").count(), 3, "{text}");
        assert!(!text.contains("image_sample_clamp"), "{text}");
        glsl(&plain).unwrap();
        let key = VariantKey {
            lod_bias: 1,
            min_lod_clamped: 1,
            ..Default::default()
        };
        let varied = convert(source, &key, None).unwrap();
        let mut found: Vec<_> = varied.reflection.helpers.iter().map(|h| h.value).collect();
        found.sort_by_key(|v| format!("{v:?}"));
        let before = found.len();
        found.dedup();
        assert_eq!(found.len(), before, "{found:?}");
        glsl(&varied).unwrap();
    }
}

/// The constant floats `e` of `f` in `m` gives, component by component (`None` where one is not a
/// constant float).
fn constant_floats(
    m: &naga::Module,
    f: &naga::Function,
    e: naga::Handle<naga::Expression>,
) -> Option<Vec<f32>> {
    use naga::{Expression, Literal};
    fn global(m: &naga::Module, e: naga::Handle<Expression>) -> Option<Vec<f32>> {
        match m.global_expressions[e] {
            Expression::Literal(Literal::F32(v)) => Some(vec![v]),
            Expression::Constant(c) => global(m, m.constants[c].init),
            Expression::Compose { ref components, .. } => {
                let parts: Option<Vec<_>> = components.iter().map(|&c| global(m, c)).collect();
                Some(parts?.concat())
            }
            Expression::Splat { size, value } => Some(global(m, value)?.repeat(size as usize)),
            _ => None,
        }
    }
    match f.expressions[e] {
        Expression::Literal(Literal::F32(v)) => Some(vec![v]),
        Expression::Constant(c) => global(m, m.constants[c].init),
        Expression::Compose { ref components, .. } => {
            let parts: Option<Vec<_>> = components
                .iter()
                .map(|&c| constant_floats(m, f, c))
                .collect();
            Some(parts?.concat())
        }
        Expression::Splat { size, value } => {
            Some(constant_floats(m, f, value)?.repeat(size as usize))
        }
        _ => None,
    }
}

/// What each call of the level-of-detail library's `clamped_gradients` in `c`'s program passes as
/// its two gradients, its bias and its clamp (the constant floats of each, as `constant_floats`).
type ClampedCall = [Option<Vec<f32>>; 4];

fn clamped_calls(c: &wcontainers_shaders::Converted) -> Vec<ClampedCall> {
    let m = &c.modules[0].module;
    let functions = m.functions.iter().map(|(_, f)| f);
    let mut calls = Vec::new();
    for f in functions.chain(m.entry_points.iter().map(|e| &e.function)) {
        let mut stack: Vec<&naga::Block> = vec![&f.body];
        while let Some(block) = stack.pop() {
            for s in block.iter() {
                match *s {
                    naga::Statement::Call {
                        function,
                        ref arguments,
                        ..
                    } if m.functions[function].name.as_deref() == Some("clamped_gradients") => {
                        // size, x and y gradients, sampler state, sampler bias, the sample's bias, clamp
                        calls.push([1, 2, 5, 6].map(|i| constant_floats(m, f, arguments[i])));
                    }
                    naga::Statement::Block(ref b) => stack.push(b),
                    naga::Statement::If {
                        ref accept,
                        ref reject,
                        ..
                    } => stack.extend([accept, reject]),
                    naga::Statement::Loop {
                        ref body,
                        ref continuing,
                        ..
                    } => stack.extend([body, continuing]),
                    naga::Statement::Switch { ref cases, .. } => {
                        stack.extend(cases.iter().map(|c| &c.body))
                    }
                    _ => {}
                }
            }
        }
    }
    calls
}

/// A sample with a clamp passes its own operands to the library on the DXIL route: `ps_clamp_plain`
/// no bias (0) and its clamp 1.5, `ps_clamp_bias` its bias 0.75 and clamp 2 (the gradients of both
/// taken from the coordinate, so not constants), and `ps_clamp_gradients` its x gradient (0.25,
/// 0.125), its y gradient (0, 0.5), each made three wide with 0 as the library takes them, no bias
/// (0) and its clamp 3. A clamped sample of a cube is refused by that name (`ps_cube_clamp`).
/// A texture compared against (a depth texture) takes no clamp, which is taken through gradients:
/// a clamped plain sample of one is refused by the name of its kind of sample with gradients
/// (`ps_depth_clamp`, `ps_depth_bias_clamp`, `ps_depth_gradient_clamp`), and a clamped comparison
/// (`ps_depth_compare_clamp`) by naga's reader.
#[test]
fn a_clamped_sample_passes_its_own_operands_on_the_dxil_route() {
    let plain = VariantKey::default();
    let only = linux("ps_clamp_plain", &plain).unwrap_or_else(|e| panic!("ps_clamp_plain: {e}"));
    assert_eq!(
        clamped_calls(&only),
        [[None, None, Some(vec![0.0]), Some(vec![1.5])]],
        "{}",
        wgsl(&only)
    );
    let bias = linux("ps_clamp_bias", &plain).unwrap_or_else(|e| panic!("ps_clamp_bias: {e}"));
    assert_eq!(
        clamped_calls(&bias),
        [[None, None, Some(vec![0.75]), Some(vec![2.0])]],
        "{}",
        wgsl(&bias)
    );
    let gradients =
        linux("ps_clamp_gradients", &plain).unwrap_or_else(|e| panic!("ps_clamp_gradients: {e}"));
    assert_eq!(
        clamped_calls(&gradients),
        [[
            Some(vec![0.25, 0.125, 0.0]),
            Some(vec![0.0, 0.5, 0.0]),
            Some(vec![0.0]),
            Some(vec![3.0])
        ]],
        "{}",
        wgsl(&gradients)
    );
    use wcontainers_shaders::refusal;
    for (name, want) in [
        ("ps_cube_clamp", refusal::SAMPLE_CLAMP),
        ("ps_depth_clamp", refusal::DEPTH_SAMPLE_GRADIENT),
        ("ps_depth_bias_clamp", refusal::DEPTH_SAMPLE_GRADIENT),
        ("ps_depth_gradient_clamp", refusal::DEPTH_SAMPLE_GRADIENT),
    ] {
        assert_eq!(
            linux(name, &plain).err(),
            Some(ConvertError::Unsupported(want)),
            "{name}"
        );
    }
    let compared = linux("ps_depth_compare_clamp", &plain).err();
    assert!(
        matches!(compared, Some(ConvertError::Reader(_))),
        "{compared:?}"
    );
}

/// Every image store of `c`'s program, in every function: the image's dimension, and the second
/// component of its coordinate where the coordinate is a pair built with a literal (`None` otherwise).
fn image_stores(
    c: &wcontainers_shaders::Converted,
) -> Vec<(naga::ImageDimension, Option<naga::Literal>)> {
    use naga::{Expression, TypeInner};
    let m = &c.modules[0].module;
    let functions = m.functions.iter().map(|(_, f)| f);
    let mut stores = Vec::new();
    for f in functions.chain(m.entry_points.iter().map(|e| &e.function)) {
        let mut stack: Vec<&naga::Block> = vec![&f.body];
        while let Some(block) = stack.pop() {
            for s in block.iter() {
                match *s {
                    naga::Statement::ImageStore {
                        image, coordinate, ..
                    } => {
                        let Expression::GlobalVariable(g) = f.expressions[image] else {
                            panic!("a store of {:?}", f.expressions[image]);
                        };
                        let TypeInner::Image { dim, .. } = m.types[m.global_variables[g].ty].inner
                        else {
                            panic!("a store to {:?}", m.global_variables[g]);
                        };
                        let second = match f.expressions[coordinate] {
                            Expression::Compose { ref components, .. } if components.len() == 2 => {
                                match f.expressions[components[1]] {
                                    Expression::Literal(l) => Some(l),
                                    _ => None,
                                }
                            }
                            _ => None,
                        };
                        stores.push((dim, second));
                    }
                    naga::Statement::Block(ref b) => stack.push(b),
                    naga::Statement::If {
                        ref accept,
                        ref reject,
                        ..
                    } => stack.extend([accept, reject]),
                    naga::Statement::Loop {
                        ref body,
                        ref continuing,
                        ..
                    } => stack.extend([body, continuing]),
                    naga::Statement::Switch { ref cases, .. } => {
                        stack.extend(cases.iter().map(|c| &c.body))
                    }
                    _ => {}
                }
            }
        }
    }
    stores.sort_by_key(|s| format!("{s:?}"));
    stores
}

/// A 1D storage texture is stored as a 2D one at row 0 beside a 2D texture the same program stores
/// (`cs_line_store`, whose infinity takes a function of its own before the entry point): the 1D
/// store's coordinate becomes (x, 0), the 2D store's is kept, and the program is valid.
#[test]
fn a_one_d_store_takes_row_zero_beside_a_two_d_store() {
    let key = VariantKey {
        storage_formats: vec![(0, Format::Rgba32Float), (1, Format::Rgba32Float)],
        ..Default::default()
    };
    let c = linux("cs_line_store", &key).unwrap_or_else(|e| panic!("cs_line_store: {e}"));
    assert!(!c.modules[0].module.functions.is_empty(), "{}", wgsl(&c));
    assert_eq!(
        image_stores(&c),
        [
            (naga::ImageDimension::D2, None),
            (naga::ImageDimension::D2, Some(naga::Literal::U32(0))),
        ],
        "{}",
        wgsl(&c)
    );
}

/// Inputs evaluated elsewhere in the pixel convert on both routes at one and four samples: on DXIL the
/// reader's stand-ins take the slopes the entry point leaves, both routes reflect the same named
/// inputs, and DXIL's nothing unnamed (none of what the evaluations add). An input a program run per sample reads only at its own sample
/// is interpolated there on both routes (`ps_eval_exact`).
#[test]
fn inputs_evaluated_elsewhere_convert_on_both_routes() {
    let inputs = |c: &wcontainers_shaders::Converted| {
        let mut v: Vec<_> = c
            .reflection
            .inputs
            .iter()
            .filter(|v| !v.semantic.is_empty())
            .map(|v| format!("{} {} {:?}", v.semantic, v.semantic_index, v.system))
            .collect();
        v.sort();
        v
    };
    for samples in [1u8, 4] {
        let key = VariantKey {
            samples,
            ..Default::default()
        };
        let [dxbc, dxil] = both(&own_pair("ps_evaluate"), &key);
        let text = wgsl(&dxil);
        assert!(text.contains("dpdx("), "{text}");
        assert_eq!(inputs(&dxbc), inputs(&dxil));
        assert_eq!(inputs(&dxil).len(), dxil.reflection.inputs.len());
        let [dxbc, dxil] = both(&own_pair("ps_eval_exact"), &key);
        assert_eq!(inputs(&dxil).len(), dxil.reflection.inputs.len());
        let per_sample = |c: &wcontainers_shaders::Converted| {
            c.modules[0].module.entry_points[0]
                .function
                .arguments
                .iter()
                .filter(|a| {
                    matches!(
                        a.binding,
                        Some(naga::Binding::Location {
                            sampling: Some(naga::Sampling::Sample),
                            ..
                        })
                    )
                })
                .count()
        };
        assert_eq!((per_sample(&dxbc), per_sample(&dxil)), (2, 2));
    }
}

/// A position declared at the centroid: in a program run once a pixel into four samples both routes
/// move it by its slopes to Direct3D's centroid (from the coverage), into one sample neither moves
/// it; in a program run per sample both refuse it by name at four samples, and without a sample
/// count both refuse it as needing one.
#[test]
fn centroid_positions_move_or_are_refused_by_name_on_both_routes() {
    let moved = |c: &wcontainers_shaders::Converted| {
        let text = wgsl(c);
        text.contains("dpdx(") && text.contains("sample_mask")
    };
    for (samples, expected) in [(1u8, false), (4, true)] {
        let key = VariantKey {
            samples,
            ..Default::default()
        };
        let [dxbc, dxil] = both(&own_pair("ps_position_centroid"), &key);
        assert_eq!((moved(&dxbc), moved(&dxil)), (expected, expected));
        // The coverage the move reads is left out of the reflection.
        assert_eq!(dxbc.reflection.inputs.len(), dxil.reflection.inputs.len());
    }
    // Without the targets' sample count the centroid is not known.
    for code in [
        own_pair("ps_position_centroid"),
        own_pair("ps_position_centroid_sampled"),
    ] {
        let key = VariantKey::default();
        let refused = Err(ConvertError::Unsupported(
            wcontainers_shaders::refusal::SAMPLE_COUNT,
        ));
        assert_eq!(
            convert(Source::Dxbc(&code[0]), &key, None).map(|_| ()),
            refused
        );
        assert_eq!(
            convert(Source::Dxil(&code[1]), &key, None).map(|_| ()),
            refused
        );
    }
    let code = own_pair("ps_position_centroid_sampled");
    let key = VariantKey {
        samples: 4,
        ..Default::default()
    };
    let refused = Err(ConvertError::Unsupported(
        wcontainers_shaders::refusal::CENTROID_POSITION_PER_SAMPLE,
    ));
    assert_eq!(
        convert(Source::Dxbc(&code[0]), &key, None).map(|_| ()),
        refused
    );
    assert_eq!(
        convert(Source::Dxil(&code[1]), &key, None).map(|_| ()),
        refused
    );
    let key = VariantKey {
        samples: 1,
        ..Default::default()
    };
    both(&code, &key);
}

/// A pixel program's system values are where its signature has them, on both routes alike: the position at register 0, and
/// clip distances spread over two registers at each of them, by their names.
#[test]
fn system_values_are_at_their_signatures_registers() {
    let key = VariantKey {
        flags: VariantFlags::CLIP_DISTANCE,
        linked: LinkedValues {
            location: 5,
            clip_distances: 6,
        },
        samples: 1,
        ..Default::default()
    };
    for (name, semantic, places) in [
        ("ps_position_centroid", "SV_POSITION", vec![(0, 0, 0xf)]),
        (
            "ps_clip_read",
            "SV_CLIPDISTANCE",
            vec![(0, 3, 0xf), (1, 4, 0x3)],
        ),
    ] {
        for (c, route) in both(&own_pair(name), &key).iter().zip(["dxbc", "dxil"]) {
            let system = c.reflection.inputs.iter().filter(|v| v.system.is_some());
            let mut found: Vec<_> = system
                .filter(|v| v.semantic.to_uppercase() == semantic)
                .map(|v| (v.semantic_index, v.register, v.mask))
                .collect();
            found.sort_unstable();
            assert_eq!(found, places, "{name} {route}");
        }
    }
}

/// Depth and stencil tests run before a pixel program only where it forces them
/// (`[earlydepthstencil]`); conservative depth outputs (`SV_DepthGreaterEqual`,
/// `SV_DepthLessEqual`) are a hint and force nothing, on both routes.
#[test]
fn only_forced_early_tests_run_before_the_program() {
    use wcontainers_gpu::reflect::StageExtras;
    let early = |c: &wcontainers_shaders::Converted| match c.reflection.extras {
        StageExtras::Pixel { early_tests, .. } => early_tests,
        ref other => panic!("{other:?}"),
    };
    for (name, code, forced) in [
        (
            "depth.ps_greater",
            [
                rig("dxbc/depth.ps_greater.dxbc"),
                rig("dxil/depth.ps_greater.dxil"),
            ],
            false,
        ),
        (
            "depth.ps_less",
            [
                rig("dxbc/depth.ps_less.dxbc"),
                rig("dxil/depth.ps_less.dxil"),
            ],
            false,
        ),
        ("ps_early", own_pair("ps_early"), true),
    ] {
        let key = VariantKey {
            samples: 1,
            ..Default::default()
        };
        for (c, route) in both(&code, &key).iter().zip(["dxbc", "dxil"]) {
            assert_eq!(early(c), forced, "{name} {route}");
        }
    }
}

/// Only the constant buffer the key names is read another way: of fourteen buffers, with buffer 5
/// read as storage or through a texture, the other thirteen stay uniform buffers at their slots'
/// bindings, on both routes.
#[test]
fn the_named_constant_buffer_alone_is_read_another_way() {
    let code = [
        rig("dxbc/constants.ps_slots.dxbc"),
        rig("dxil/constants.ps_slots.dxil"),
    ];
    let first = SLOT_KINDS[SlotKind::Uniform as usize].first_binding;
    for key in [
        VariantKey {
            constants_as_storage: 1 << 5,
            ..Default::default()
        },
        VariantKey {
            constants_as_texture: 1 << 5,
            ..Default::default()
        },
    ] {
        for (c, route) in both(&code, &key).iter().zip(["dxbc", "dxil"]) {
            let m = &c.modules[0].module;
            let mut uniform: Vec<u32> = m
                .global_variables
                .iter()
                .filter(|(_, g)| g.space == naga::AddressSpace::Uniform)
                .filter_map(|(_, g)| g.binding)
                .filter(|b| b.group != wcontainers_gpu::reflect::HELPER_SET)
                .map(|b| b.binding - first)
                .collect();
            uniform.sort_unstable();
            let others: Vec<u32> = (0..14).filter(|&r| r != 5).collect();
            assert_eq!(uniform, others, "{route} {key:?}");
        }
    }
}

/// The components a program's `swizzled` read composes, in order: `c<i>` for the read's component
/// i, or the constant.
fn swizzled_components(c: &wcontainers_shaders::Converted) -> Vec<String> {
    use naga::{Expression, Literal, Statement};
    let m = &c.modules[0].module;
    let (_, f) = m
        .functions
        .iter()
        .find(|(_, f)| f.name.as_deref() == Some("swizzled"))
        .expect("a swizzled read");
    let returned = f
        .body
        .iter()
        .find_map(|s| match s {
            Statement::Return { value: Some(v) } => Some(*v),
            _ => None,
        })
        .expect("a returned value");
    let Expression::Compose { components, .. } = &f.expressions[returned] else {
        panic!("{:?}", f.expressions[returned]);
    };
    components
        .iter()
        .map(|&e| match f.expressions[e] {
            Expression::AccessIndex { index, .. } => format!("c{index}"),
            Expression::Literal(Literal::F32(x)) => format!("{x}"),
            ref other => format!("{other:?}"),
        })
        .collect()
}

/// A mapping that moves one component alone is applied: the read keeps the other three and gives
/// the constant in that one, on both routes.
#[test]
fn a_mapping_of_one_component_is_applied() {
    use wcontainers_gpu::reflect::ViewComponent as C;
    let code = own_pair("ps_textured");
    for (map, expected) in [
        ([C::Zero, C::G, C::B, C::A], ["0", "c1", "c2", "c3"]),
        ([C::R, C::Zero, C::B, C::A], ["c0", "0", "c2", "c3"]),
        ([C::R, C::G, C::One, C::A], ["c0", "c1", "1", "c3"]),
        ([C::R, C::G, C::B, C::One], ["c0", "c1", "c2", "1"]),
    ] {
        let key = VariantKey {
            swizzled: vec![(0, map)],
            ..VariantKey::default()
        };
        for (c, route) in both(&code, &key).iter().zip(["dxbc", "dxil"]) {
            assert_eq!(swizzled_components(c), expected, "{route} {map:?}");
        }
    }
}

/// A comparison gather of green through a mapping that differs from the identity in one component
/// alone is refused as a mapped depth view (`SwizzledDepth`), not as a gather of another component
/// through no mapping, on both routes.
#[test]
fn a_depth_view_mapped_in_one_component_is_refused_as_mapped() {
    use wcontainers_gpu::reflect::ViewComponent as C;
    let code = own_pair("ps_shadow_compared_green");
    for map in [
        [C::Zero, C::G, C::B, C::A],
        [C::R, C::One, C::B, C::A],
        [C::R, C::G, C::Zero, C::A],
        [C::R, C::G, C::B, C::One],
    ] {
        let key = VariantKey {
            swizzled: vec![(0, map)],
            ..VariantKey::default()
        };
        for (source, route) in [
            (Source::Dxbc(&code[0]), "dxbc"),
            (Source::Dxil(&code[1]), "dxil"),
        ] {
            assert_eq!(
                convert(source, &key, None).err(),
                Some(ConvertError::Unsupported(
                    wcontainers_shaders::refusal::SWIZZLED_DEPTH
                )),
                "{route} {map:?}"
            );
        }
    }
}

/// One of `linux/dxil.hlsl`'s programs, converted under `key`.
fn linux(name: &str, key: &VariantKey) -> Result<wcontainers_shaders::Converted, ConvertError> {
    convert(
        Source::Dxil(&read(&format!("tests/linux/{name}.dxil"))),
        key,
        None,
    )
}

/// A position read at its sample has no centroid to be moved to: it converts whatever the targets'
/// sample count, unknown (0) included, and nothing is added to the program's inputs to find one.
#[test]
fn a_position_read_at_its_sample_needs_no_centroid() {
    for samples in [0, 1, 4] {
        let key = VariantKey {
            samples,
            ..Default::default()
        };
        let c = linux("ps_sample_position", &key).unwrap_or_else(|e| panic!("{samples}: {e}"));
        let ep = &c.modules[0].module.entry_points[0];
        let inputs: Vec<_> = ep
            .function
            .arguments
            .iter()
            .map(|a| a.binding.clone())
            .collect();
        assert_eq!(
            inputs,
            [Some(naga::Binding::BuiltIn(naga::BuiltIn::Position {
                invariant: false
            }))],
            "{samples}"
        );
    }
}

/// A 16-bit float converted to an integer is refused by name.
#[test]
fn a_half_converted_to_an_integer_is_refused_by_name() {
    assert_eq!(
        linux("ps_half_to_int", &VariantKey::default()).err(),
        Some(ConvertError::Unsupported(
            wcontainers_shaders::refusal::FLOAT_TO_INT_WIDTH
        ))
    );
}

/// A program the SPIR-V reader does not take, and which declares no 64-bit type, is refused with the
/// reader's own words (a load with its residency status), not as a program of 64-bit types.
#[test]
fn a_program_the_reader_does_not_take_is_refused_with_its_words() {
    match linux("ps_sparse_load", &VariantKey::default()) {
        Err(ConvertError::Reader(words)) => {
            assert!(words.contains("ImageSparseFetch"), "{words}")
        }
        other => panic!("{:?}", other.map(|_| ())),
    }
}

/// A component of the second of two constant buffers picked at run time is read from that buffer:
/// a function reads the global at the second buffer's binding (the program reads the second buffer
/// only through that component).
#[test]
fn a_component_picked_at_run_time_is_read_from_its_own_buffer() {
    let c = linux("ps_component_of_second", &VariantKey::default()).unwrap();
    let m = &c.modules[0].module;
    let uniform = |binding: u32| {
        m.global_variables
            .iter()
            .find(|(_, g)| {
                g.space == naga::AddressSpace::Uniform
                    && g.binding.is_some_and(|b| b.binding == binding)
            })
            .map(|(h, _)| h)
            .unwrap_or_else(|| panic!("a uniform buffer at {binding}"))
    };
    let first = SLOT_KINDS[SlotKind::Uniform as usize].first_binding;
    let second = uniform(first + 1);
    uniform(first);
    let read: Vec<_> = m
        .functions
        .iter()
        .flat_map(|(_, f)| f.expressions.iter())
        .filter_map(|(_, e)| match *e {
            naga::Expression::GlobalVariable(g)
                if m.global_variables[g].space == naga::AddressSpace::Uniform =>
            {
                Some(g)
            }
            _ => None,
        })
        .collect();
    assert!(read.contains(&second), "{read:?}");
}

/// Each sample of a texture under a minimum level-of-detail clamp samples through the merged sampler
/// of its own texture and sampler pair, bound at `CLAMPED_SAMPLER_BINDING` plus the pair's place in
/// the reflection's sampled pairs: with two textures read through one sampler and one texture read
/// through two, the clamped texture's pairs alone.
#[test]
fn clamped_samples_take_the_merged_sampler_of_their_own_pair() {
    use wcontainers_gpu::reflect::{CLAMPED_SAMPLER_BINDING, HELPER_SET};
    for texture in [0u32, 1] {
        let key = VariantKey {
            min_lod_clamped: 1 << texture,
            ..Default::default()
        };
        let c = linux("ps_pairs", &key).unwrap();
        let pairs = &c.reflection.sampled_pairs;
        let mut expected: Vec<u32> = pairs
            .iter()
            .enumerate()
            .filter(|(_, p)| p.0 == texture)
            .map(|(i, _)| CLAMPED_SAMPLER_BINDING + i as u32)
            .collect();
        expected.sort_unstable();
        let m = &c.modules[0].module;
        let mut merged: Vec<u32> = m
            .global_variables
            .iter()
            .filter_map(|(_, g)| g.binding)
            .filter(|b| b.group == HELPER_SET && b.binding >= CLAMPED_SAMPLER_BINDING)
            .filter(|b| b.binding < CLAMPED_SAMPLER_BINDING + pairs.len() as u32)
            .map(|b| b.binding)
            .collect();
        merged.sort_unstable();
        assert_eq!(pairs.len(), 3, "{pairs:?}");
        assert_eq!(merged, expected, "texture {texture}: pairs {pairs:?}");
    }
}

/// Filtering in the program converts textures of several shapes in one program (2D, 3D and a 2D
/// array), and two 2D textures stored as integers of two kinds (a 16-bit unsigned and a signed
/// normalised format), each through its own library function.
#[test]
fn filtering_in_the_program_serves_each_texture_its_own_function() {
    let filtered = VariantKey {
        filter_in_shader: u128::MAX,
        ..Default::default()
    };
    linux("ps_shapes", &filtered).unwrap_or_else(|e| panic!("shapes: {e}"));
    let decoded = VariantKey {
        decoded: vec![(0, Format::Rgba16Unorm), (1, Format::Rgba16Snorm)],
        ..filtered
    };
    linux("ps_pairs", &decoded).unwrap_or_else(|e| panic!("decoded: {e}"));
}

/// Target 0 combined in the program beside an unsigned integer target 1 converts: target 1 is no
/// second source of blending for a float target.
#[test]
fn a_combined_target_beside_an_integer_target_converts() {
    let key = VariantKey {
        samples: 1,
        targets_in_shader: vec![TargetInShader {
            target: 0,
            format: Format::Rgba8Unorm,
            combine: true,
        }],
        ..Default::default()
    };
    linux("ps_float_and_uint", &key).unwrap_or_else(|e| panic!("{e}"));
}

/// A target written in another stored format takes that format's kind in the reflection; the
/// program's other outputs (here its depth) keep theirs.
#[test]
fn a_retyped_target_alone_takes_the_stored_kind() {
    let key = VariantKey {
        targets_in_shader: vec![TargetInShader {
            target: 0,
            format: Format::Rgba8Uint,
            combine: false,
        }],
        ..Default::default()
    };
    let c = linux("ps_colour_and_depth", &key).unwrap();
    let mut kinds: Vec<_> = c
        .reflection
        .outputs
        .iter()
        .map(|o| (format!("{:?}", o.system), o.scalar))
        .collect();
    kinds.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        kinds,
        [
            ("Some(Depth)".to_string(), ScalarKind::Float),
            ("Some(Target(0))".to_string(), ScalarKind::Uint)
        ]
    );
}

/// One of `linux/dxbc.hlsl`'s programs, converted under `key`.
fn linux_dxbc(
    name: &str,
    key: &VariantKey,
) -> Result<wcontainers_shaders::Converted, ConvertError> {
    convert(
        Source::Dxbc(&read(&format!("tests/linux/{name}.dxbc"))),
        key,
        None,
    )
}

/// Below shader model 5.1 a register is its slot (Direct3D 11's numbering, not 12's): shader model
/// 4.1's one texture, at register 3, is bound at slot 3 of the texture range.
#[test]
fn registers_below_shader_model_5_1_are_their_slots() {
    let c = linux_dxbc("ps_lone_texture", &VariantKey::default()).unwrap();
    let t = c
        .reflection
        .bindings
        .iter()
        .find(|b| b.kind == SlotKind::Texture)
        .expect("the texture's binding");
    assert_eq!(
        (t.register, t.binding),
        (3, SLOT_KINDS[SlotKind::Texture as usize].first_binding + 3)
    );
}

/// A pixel program reading the position and then two clip distances takes the distances from the
/// linked values: both are reflected as read.
#[test]
fn clip_distances_read_after_the_position_come_from_the_linked_values() {
    let key = VariantKey {
        flags: VariantFlags::CLIP_DISTANCE,
        linked: LinkedValues {
            location: 0,
            clip_distances: 2,
        },
        samples: 1,
        ..Default::default()
    };
    let c = linux_dxbc("ps_position_and_clip", &key).unwrap_or_else(|e| panic!("{e}"));
    let read: u32 = c
        .reflection
        .inputs
        .iter()
        .filter(|v| v.system == Some(SystemValue::ClipDistance))
        .map(|v| v.mask.count_ones())
        .sum();
    assert_eq!(read, 2);
}

/// The position read at the centroid after the front face converts where the targets' sample count
/// is known, and is refused by name where it is not, on both routes; the position read plainly
/// beside texture coordinates read at the centroid needs no sample count.
#[test]
fn a_centroid_position_after_another_system_value_converts() {
    type Route = fn(&str, &VariantKey) -> Result<wcontainers_shaders::Converted, ConvertError>;
    let routes: [Route; 2] = [linux_dxbc, linux];
    for route in routes {
        for samples in [1, 4] {
            let key = VariantKey {
                samples,
                ..Default::default()
            };
            route("ps_front_then_centroid", &key).unwrap_or_else(|e| panic!("{samples}: {e}"));
        }
        assert_eq!(
            route("ps_front_then_centroid", &VariantKey::default()).err(),
            Some(ConvertError::Unsupported(
                wcontainers_shaders::refusal::SAMPLE_COUNT
            ))
        );
    }
    linux("ps_centroid_uv", &VariantKey::default()).unwrap_or_else(|e| panic!("{e}"));
}

/// A vertex program choosing the viewport, which WebGPU lacks, is refused as that, not as one
/// choosing the layer.
#[test]
fn a_vertex_program_choosing_the_viewport_is_refused_by_that_name() {
    assert_eq!(
        linux("vs_viewport", &VariantKey::default()).err(),
        Some(ConvertError::Unsupported(
            wcontainers_shaders::refusal::VIEWPORT_ARRAY_INDEX
        ))
    );
}

/// A signed image's maximum, kept as a buffer of its texels, is an atomic of its own signedness: no
/// compare-exchange loop.
#[test]
fn a_signed_maximum_of_signed_texels_needs_no_exchange_loop() {
    let key = VariantKey {
        storage_formats: vec![(0, Format::R32Sint)],
        texels_through_buffer: u64::MAX,
        ..Default::default()
    };
    let c = linux("cs_signed_texel_max", &key).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        !c.reflection
            .slow_paths
            .contains(&wcontainers_gpu::slow::SlowPath::AtomicExchangeLoop),
        "{:?}",
        c.reflection.slow_paths
    );
}

/// The size of a texture at a level past its count, which Direct3D gives as zero (`ps_levels_past`
/// asks for level 5): the program compares the level with the texture's level count rather than
/// take the level as there, as it may for level 0.
#[test]
fn a_size_at_a_level_past_the_count_asks_for_the_count() {
    use naga::{BinaryOperator, Expression, ImageQuery};
    let c = convert(
        Source::Dxbc(&read("tests/own/ps_levels_past.dxbc")),
        &VariantKey::default(),
        None,
    )
    .unwrap();
    let m = &c.modules[0].module;
    let functions = m
        .functions
        .iter()
        .map(|(_, f)| f)
        .chain(m.entry_points.iter().map(|e| &e.function));
    let levels = |f: &naga::Function, e: naga::Handle<Expression>| {
        matches!(
            f.expressions[e],
            Expression::ImageQuery {
                query: ImageQuery::NumLevels,
                ..
            }
        )
    };
    let compared = functions.into_iter().any(|f| {
        f.expressions.iter().any(|(_, e)| match *e {
            Expression::Binary {
                op: BinaryOperator::Less | BinaryOperator::Greater,
                left,
                right,
            } => levels(f, left) || levels(f, right),
            _ => false,
        })
    });
    assert!(compared, "{}", wgsl(&c));
}

/// A structured buffer beside storage textures read through their texel buffers gives the size of
/// the program's element of it, as every raw or structured view does: the textures' places come from
/// their texel layouts, which name their own slots alone. (dxil-spirv declares this buffer twice at
/// its binding, as words and as `uint4`s, and writes it through its words, which the program keeps
/// alone: its element is a word, 4 bytes.)
#[test]
fn a_structured_buffer_beside_textures_through_buffers_gives_its_stride() {
    let key = VariantKey {
        storage_formats: vec![
            (0, Format::R32Uint),
            (1, Format::R32Uint),
            (2, Format::R32Sint),
        ],
        texels_through_buffer: 0b111,
        ..Default::default()
    };
    let c = linux("cs_texture_atomics", &key).unwrap_or_else(|e| panic!("{e}"));
    let seen: Vec<_> = c
        .reflection
        .bindings
        .iter()
        .filter(|b| b.kind == SlotKind::Storage && b.register == 3)
        .map(|b| b.stride)
        .collect();
    assert_eq!(seen, [4], "{:?}", c.reflection.bindings);
}

/// A typed buffer beside arrays of storage textures, at one register of two spaces and at two
/// registers of one space (`cs_texels_and_images`): each array's elements are declared as the array
/// was, never as the typed buffer, so the program converts with every view read through a buffer,
/// each reflected at its own space and register.
#[test]
fn arrays_of_storage_textures_beside_a_typed_buffer_keep_their_own_kind() {
    let key = VariantKey {
        texel_buffers: TexelBufferRoute::Storage,
        storage_formats: (0..8).map(|s| (s, Format::Rgba32Float)).collect(),
        texels_through_buffer: u64::MAX,
        ..Default::default()
    };
    let c = linux("cs_texels_and_images", &key).unwrap_or_else(|e| panic!("{e}"));
    let mut views: Vec<(u32, u32)> = c
        .reflection
        .bindings
        .iter()
        .filter(|b| b.kind == SlotKind::Storage)
        .map(|b| (b.space, b.register))
        .collect();
    views.sort();
    views.dedup();
    assert_eq!(views, [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1)]);
}

/// An array of 1D storage textures beside a typed buffer (which the reader also takes as a 1D image)
/// is refused as an array of a kind not split, as every array of 1D textures is: only typed buffers
/// are read as 1D images.
#[test]
fn an_array_of_1d_storage_textures_beside_a_typed_buffer_is_refused() {
    let key = VariantKey {
        texel_buffers: TexelBufferRoute::Storage,
        storage_formats: (0..8).map(|s| (s, Format::Rgba32Float)).collect(),
        texels_through_buffer: u64::MAX,
        ..Default::default()
    };
    assert_eq!(
        linux("cs_line_arrays", &key).err(),
        Some(ConvertError::Unsupported(
            wcontainers_shaders::refusal::RESOURCE_ARRAY
        ))
    );
}

/// `ps_pairs` samples texture 0 through samplers 0 and 1, and texture 1 through sampler 0, and dxc
/// loads texture 0 once for both of its samples: WebGL 2's GLSL ES pairs each texture with each of
/// its samplers, every pair naming its own slots.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn webgl_pairs_one_loaded_texture_with_each_of_its_samplers() {
    let c = linux("ps_pairs", &VariantKey::default()).unwrap_or_else(|e| panic!("{e}"));
    let text = wcontainers_gpu_webgl::glsl::write(&c.modules[0], Default::default())
        .unwrap_or_else(|e| panic!("{e:?}"));
    let slot = |kind: SlotKind, register: u32| {
        let b = c
            .reflection
            .bindings
            .iter()
            .find(|b| b.kind == kind && b.register == register)
            .unwrap_or_else(|| panic!("{kind:?} {register}: {:?}", c.reflection.bindings));
        (b.set, b.binding)
    };
    let mut pairs: Vec<_> = text
        .textures
        .iter()
        .map(|t| (t.texture, t.sampler))
        .collect();
    pairs.sort();
    pairs.dedup();
    let mut want = vec![
        (slot(SlotKind::Texture, 0), Some(slot(SlotKind::Sampler, 0))),
        (slot(SlotKind::Texture, 1), Some(slot(SlotKind::Sampler, 0))),
        (slot(SlotKind::Texture, 0), Some(slot(SlotKind::Sampler, 1))),
    ];
    want.sort();
    assert_eq!(pairs, want, "{}", text.source);
}

/// A vertex program's own output at or past the linked location is refused by name unless a flag
/// asks the stage to pass a named layer or primitive number on there: `vs_transform` writes its
/// texture coordinate at location 1 and its vertex number (not interpolated, so in its own register)
/// at 2; linked at 2 with no distances, the named layer and the primitive number would also sit at
/// 2, yet neither is asked, so location 2 is taken, on both routes.
#[test]
fn an_output_at_the_linked_location_is_taken_unless_passed_on() {
    let code = own_pair("vs_transform");
    let key = VariantKey {
        flags: VariantFlags::CLIP_DISTANCE,
        linked: LinkedValues {
            location: 2,
            clip_distances: 0,
        },
        ..Default::default()
    };
    for (source, route) in [
        (Source::Dxbc(&code[0]), "dxbc"),
        (Source::Dxil(&code[1]), "dxil"),
    ] {
        assert_eq!(
            convert(source, &key, None).map(|_| ()),
            Err(ConvertError::Unsupported(
                wcontainers_shaders::refusal::LINKED_LOCATION_TAKEN
            )),
            "{route}"
        );
    }
}

/// A pixel program reads clip distances from the linked values only when the key asks for them
/// (`CLIP_DISTANCE`) and names at least one: `ps_textured` keyed with two distances at location 3
/// but no flag, or with the flag and none, reads no input at location 3, on both routes.
#[test]
fn a_pixel_program_reads_linked_distances_only_when_asked_and_named() {
    let code = own_pair("ps_textured");
    let keys = [
        VariantKey {
            linked: LinkedValues {
                location: 3,
                clip_distances: 2,
            },
            ..Default::default()
        },
        VariantKey {
            flags: VariantFlags::CLIP_DISTANCE,
            linked: LinkedValues {
                location: 3,
                clip_distances: 0,
            },
            ..Default::default()
        },
    ];
    for key in keys {
        for (c, route) in both(&code, &key).iter().zip(["dxbc", "dxil"]) {
            let ep = &c.modules[0].module.entry_points[0].function;
            let at_three = ep
                .arguments
                .iter()
                .any(|a| matches!(a.binding, Some(naga::Binding::Location { location: 3, .. })));
            assert!(!at_three, "{route} {key:?}");
        }
    }
}

/// One named distance is enough: `ps_textured` keyed with `CLIP_DISTANCE`, one distance at location
/// 3 and one sample reads one four-float input at location 3 (the linked values, four to a location),
/// on both routes.
#[test]
fn a_pixel_program_reads_a_single_linked_distance() {
    let code = own_pair("ps_textured");
    let key = VariantKey {
        flags: VariantFlags::CLIP_DISTANCE,
        linked: LinkedValues {
            location: 3,
            clip_distances: 1,
        },
        samples: 1,
        ..Default::default()
    };
    for (c, route) in both(&code, &key).iter().zip(["dxbc", "dxil"]) {
        let module = &c.modules[0].module;
        let at_three: Vec<_> = module.entry_points[0]
            .function
            .arguments
            .iter()
            .filter(|a| matches!(a.binding, Some(naga::Binding::Location { location: 3, .. })))
            .map(|a| module.types[a.ty].inner.clone())
            .collect();
        assert_eq!(
            at_three,
            [naga::TypeInner::Vector {
                size: naga::VectorSize::Quad,
                scalar: naga::Scalar::F32,
            }],
            "{route}"
        );
    }
}

/// The plain reads of depth textures in `c`'s program (reads with no comparison and no gather): the
/// constant level each sample takes (`None` where it is not a constant whole level), and the three
/// components each read is widened with after the depth (`NaN` where one is not a constant).
type DepthReads = (Vec<Option<i32>>, Vec<[f32; 3]>);

fn plain_depth_reads(c: &wcontainers_shaders::Converted) -> DepthReads {
    use naga::{Expression, ImageClass, Literal, SampleLevel, TypeInner};
    let m = &c.modules[0].module;
    let functions = m.functions.iter().map(|(_, f)| f);
    let (mut levels, mut widened) = (Vec::new(), Vec::new());
    for f in functions.chain(m.entry_points.iter().map(|e| &e.function)) {
        let depth = |image| match f.expressions[image] {
            Expression::GlobalVariable(g) => matches!(
                m.types[m.global_variables[g].ty].inner,
                TypeInner::Image {
                    class: ImageClass::Depth { .. },
                    ..
                }
            ),
            _ => false,
        };
        let plain = |e| match f.expressions[e] {
            Expression::ImageSample {
                image,
                depth_ref: None,
                gather: None,
                ..
            }
            | Expression::ImageLoad { image, .. } => depth(image),
            _ => false,
        };
        let constant = |e| match f.expressions[e] {
            Expression::Literal(Literal::F32(v)) => v,
            _ => f32::NAN,
        };
        for (h, e) in f.expressions.iter() {
            match *e {
                Expression::ImageSample {
                    level: SampleLevel::Exact(l),
                    ..
                } if plain(h) => levels.push(match f.expressions[l] {
                    Expression::Literal(Literal::I32(v)) => Some(v),
                    _ => None,
                }),
                Expression::Compose { ref components, .. }
                    if components.len() == 4 && plain(components[0]) =>
                {
                    widened.push([1, 2, 3].map(|i| constant(components[i])));
                }
                _ => {}
            }
        }
    }
    (levels, widened)
}

/// WGSL samples a depth texture only at a whole constant level, without a bias or gradients, so a
/// texture the program compares against (read as a depth texture) and also samples plainly takes a
/// whole level and is refused by name otherwise, on both routes: `ps_depth_bias`,
/// `ps_depth_gradient`, `ps_depth_half_level` (level 0.5) and `ps_depth_negative_level` (level -1)
/// are refused; `ps_depth_whole_level` samples at level 1 and `ps_depth_zero_level` at level 0, each
/// read giving (depth, 0, 0, 1) as Direct3D reads a depth view.
/// On the DXIL route a 1D texture's level of detail (`ps_line_lod`, a scalar coordinate) converts,
/// the texture made 2D, one texel high, before its level is asked.
#[test]
fn a_depth_texture_sampled_plainly_takes_only_a_whole_level() {
    use wcontainers_shaders::refusal;
    let plain = VariantKey::default();
    let refused = [
        ("ps_depth_bias", refusal::DEPTH_SAMPLE_BIAS),
        ("ps_depth_gradient", refusal::DEPTH_SAMPLE_GRADIENT),
        ("ps_depth_half_level", refusal::DEPTH_SAMPLE_LEVEL),
        ("ps_depth_negative_level", refusal::DEPTH_SAMPLE_LEVEL),
    ];
    for (name, want) in refused {
        let want = Some(ConvertError::Unsupported(want));
        assert_eq!(linux_dxbc(name, &plain).err(), want, "{name} (DXBC)");
        assert_eq!(linux(name, &plain).err(), want, "{name} (DXIL)");
    }
    for (name, level) in [("ps_depth_whole_level", 1), ("ps_depth_zero_level", 0)] {
        for (route, c) in [
            ("DXBC", linux_dxbc(name, &plain)),
            ("DXIL", linux(name, &plain)),
        ] {
            let c = c.unwrap_or_else(|e| panic!("{name} ({route}): {e}"));
            assert_eq!(
                plain_depth_reads(&c),
                (vec![Some(level)], vec![[0.0, 0.0, 1.0]]),
                "{name} ({route}): {}",
                wgsl(&c)
            );
        }
    }
    let line = linux("ps_line_lod", &plain).unwrap_or_else(|e| panic!("ps_line_lod: {e}"));
    let m = &line.modules[0].module;
    let dimensions: Vec<_> = m
        .global_variables
        .iter()
        .filter_map(|(_, g)| match m.types[g.ty].inner {
            naga::TypeInner::Image { dim, .. } => Some(dim),
            _ => None,
        })
        .collect();
    assert_eq!(dimensions, [naga::ImageDimension::D2], "{}", wgsl(&line));
}

/// A level of detail is asked of the texture the program names, at its own slot: `ps_lod_second_slot`
/// samples the texture at t0 (slot 0) and asks the level of the one at t2 (slot 1, Direct3D 12's
/// numbering of the registers declared) through the sampler at s0 (slot 0), so with slot 1's lowest
/// level clamped (`min_lod_clamped`) its helper constants hold slot 1's lowest level alone.
/// A texture compared against (a depth texture) takes a level query (`ps_depth_lod`) and no clamped
/// sample, which is taken through gradients, which a depth texture does not take (`ps_depth_clamp`,
/// refused by that name).
/// A 3D texture takes a level query (`ps_volume_lod`); a cube does not (`ps_cube_lod`, refused by
/// name).
#[test]
fn a_level_of_detail_is_asked_of_the_texture_named() {
    use wcontainers_gpu::reflect::HelperValue;
    let key = VariantKey {
        min_lod_clamped: 1 << 1,
        ..Default::default()
    };
    let c = linux("ps_lod_second_slot", &key).unwrap_or_else(|e| panic!("{e}"));
    let min_lods: Vec<_> = c
        .reflection
        .helpers
        .iter()
        .filter_map(|h| match h.value {
            HelperValue::MinLod { texture } => Some(texture),
            _ => None,
        })
        .collect();
    assert_eq!(min_lods, [1], "{:?}", c.reflection.helpers);
    let plain = VariantKey::default();
    assert_eq!(linux("ps_depth_lod", &plain).err(), None, "ps_depth_lod");
    // A 3D texture's level is asked over its three axes; a cube's is refused by name.
    assert_eq!(linux("ps_volume_lod", &plain).err(), None, "ps_volume_lod");
    assert_eq!(
        linux("ps_cube_lod", &plain).err(),
        Some(ConvertError::Unsupported(
            wcontainers_shaders::refusal::CALCULATE_LEVEL_OF_DETAIL_CUBE
        )),
        "ps_cube_lod"
    );
    assert_eq!(
        linux("ps_depth_clamp", &plain).err(),
        Some(ConvertError::Unsupported(
            wcontainers_shaders::refusal::DEPTH_SAMPLE_GRADIENT
        )),
        "ps_depth_clamp"
    );
}

/// A storage texture whose bound view has a format no storage has is refused by name by both routes, as a texture and as a
/// buffer of its texels, whichever of the program's textures it is.
#[test]
fn a_storage_texture_of_a_format_no_storage_has_is_refused() {
    let code = own_pair("cs_one_d");
    let good = [Format::R32Float, Format::R32Uint];
    for through in [0, 0b11] {
        for wrong in [None, Some(0), Some(1)] {
            let mut formats = good;
            if let Some(slot) = wrong {
                formats[slot] = Format::Bc1RgbaUnorm;
            }
            let key = VariantKey {
                storage_formats: (0..).zip(formats).collect(),
                texels_through_buffer: through,
                ..Default::default()
            };
            let made = [
                convert(Source::Dxbc(&code[0]), &key, None),
                convert(Source::Dxil(&code[1]), &key, None),
            ];
            let refused =
                ConvertError::Unsupported(wcontainers_shaders::refusal::STORAGE_FORMAT_ABSENT);
            for (route, made) in ["dxbc", "dxil"].into_iter().zip(made) {
                assert_eq!(
                    made.err(),
                    wrong.map(|_| refused.clone()),
                    "{route} through {through}, {wrong:?}"
                );
            }
        }
    }
}
