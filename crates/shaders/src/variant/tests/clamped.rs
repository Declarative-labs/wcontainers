//! Samples of textures under a minimum level-of-detail clamp (`min_lod_clamped`).

use super::*;

/// The pairs the programs below sample with; the pair of a sample is its place in this list.
const PAIRS: [(u32, u32); 4] = [(90, 1), (T, S), (LAYERED, S), (T, OTHER)];

fn clamping(value: &str, pairs: &[(u32, u32)]) -> Program {
    sampling(value, true, pairs)
}

fn key(textures: u128) -> VariantKey {
    VariantKey {
        min_lod_clamped: textures,
        ..Default::default()
    }
}

/// The binding of the sampler each sample `done` went through.
fn samplers(program: &Program, done: &[Texture]) -> Vec<naga::ResourceBinding> {
    let globals = &program.module.global_variables;
    done.iter()
        .map(|t| match t {
            Texture::Sample { sampler, .. } => globals[*sampler].binding.expect("a binding"),
            other => panic!("{other:?}"),
        })
        .collect()
}

/// The merged sampler of pair `pair`.
fn merged(pair: u32) -> naga::ResourceBinding {
    naga::ResourceBinding {
        group: HELPER_SET,
        binding: CLAMPED_SAMPLER_BINDING + pair,
    }
}

/// Every sample of a clamped texture goes through its pair's own merged sampler, one for a pair however
/// often it is sampled, with its level, layer and coordinate as they were; a sample of another texture and
/// a gather keep their sampler. Both read zero where the clamp is past the view's last level, a gather
/// (which reads level 0) where it leaves that level out too.
#[test]
fn clamped_samples_go_through_their_pairs_merged_sampler() {
    let own = |sampler: u32| naga::ResourceBinding {
        group: 1,
        binding: SLOT_KINDS[SlotKind::Sampler as usize].first_binding + sampler,
    };
    let xy = first(&coordinate(), 2);
    let named = "vec2<f32>(0.5, 0.25), vec2<f32>(-0.125, 1.5)";
    let gradients = Level::Gradient(parts(f, &[0.5, 0.25]), parts(f, &[-0.125, 1.5]));
    let gather = "textureGather(1, t, s, v.xy)";
    for (value, sampler, layer, level) in [
        ("textureSample(t, s, v.xy)", merged(1), None, Level::Auto),
        (
            "textureSampleBias(layered, s, v.xy, 6, 0.5)",
            merged(2),
            Some(6),
            Level::Bias(f(0.5)),
        ),
        (
            "textureSampleLevel(t, other, v.xy, 3.0)",
            merged(3),
            None,
            Level::Exact(f(3.0)),
        ),
        (
            &format!("textureSampleGrad(t, s, v.xy, {named})")[..],
            merged(1),
            None,
            gradients,
        ),
        ("textureSample(volume, s, v.xyz)", own(S), None, Level::Auto),
        (gather, own(S), None, Level::Zero),
    ] {
        let program = clamping(value, &PAIRS).rewritten(&key(1 << T | 1 << LAYERED | 1 << 90));
        let volume = value.contains("volume");
        let slot = if value.contains("layered") {
            LAYERED
        } else {
            T
        };
        let image = bound_texture(&program, if volume { VOLUME } else { slot });
        for (clamp, levels) in [(0.0, 4), (0.75, 4), (1.0, 4), (3.0, 4), (3.25, 4)] {
            let (done, out) = asked(&program, |value| match value {
                HelperValue::MinLod { texture } if texture == slot => {
                    parts(u, &[f32::to_bits(clamp), levels])
                }
                other => panic!("{other:?}"),
            });
            assert_eq!(samplers(&program, &done), [sampler], "{value}");
            let [
                Texture::Sample {
                    image: sampled,
                    coordinate: c,
                    layer: l,
                    level: taken,
                    ..
                },
            ] = &done[..]
            else {
                panic!("{done:?}")
            };
            assert_eq!(*sampled, image, "{value}");
            if !volume {
                assert_eq!(c, &xy, "{value}");
            }
            assert_eq!(l, &layer.map(i), "{value}");
            assert_eq!(taken, &level, "{value}");
            let last = levels as f32 - 1.0;
            let out_of_view = clamp > last || value == gather && clamp >= 1.0;
            let zero = out_of_view && !volume;
            let want = if zero { [0.0; 4] } else { [0.1, 0.2, 0.3, 0.4] };
            assert_eq!(out, vec4(want), "{value} under a clamp of {clamp}");
        }
    }
    let twice = "textureSample(t, s, v.xy) + textureSample(t, other, v.xy)
                 + textureSampleLevel(t, s, v.xy, 1.0)";
    let program = clamping(twice, &PAIRS).rewritten(&key(1 << T));
    let (done, _) = asked(&program, |_| parts(u, &[0, 4]));
    assert_eq!(samplers(&program, &done), [merged(1), merged(3), merged(1)]);
    let globals = program.module.global_variables.iter();
    let made = globals.filter(|(_, g)| {
        let binding = g.binding.as_ref();
        binding.is_some_and(|b| b.group == HELPER_SET && b.binding >= CLAMPED_SAMPLER_BINDING)
    });
    assert_eq!(made.count(), 2);
}

/// A clamped sample's coordinate is still mirrored and its level still biased, by its own sampler's state.
#[test]
fn a_clamped_sample_is_mirrored_and_biased() {
    for (value, slot, pair) in [
        ("textureSampleLevel(t, s, v.xy, 3.0)", T, 1),
        ("textureSampleLevel(volume, s, v.xyz, 3.0)", VOLUME, 0),
    ] {
        let pairs = [(VOLUME, S), (T, S)];
        let program = clamping(value, &pairs).rewritten(&VariantKey {
            mirror_once_in_shader: 1 << S,
            lod_bias: 1 << S,
            ..key(1 << slot)
        });
        // The first axis alone is mirrored once.
        let state = Value::Parts(alloc::vec![
            parts(u, &[2, 2, 2, 4]),
            parts(u, &[2, 2, 1, 0]),
            parts(u, &[0; 4]),
        ]);
        let (done, _) = asked(&program, |value| match value {
            HelperValue::MinLod { texture } if texture == slot => parts(u, &[0, 4]),
            HelperValue::LodBias { sampler: S } => f(0.5),
            HelperValue::SamplerState { sampler: S } => state.clone(),
            other => panic!("{other:?}"),
        });
        assert_eq!(samplers(&program, &done), [merged(pair)]);
        let [
            Texture::Sample {
                coordinate: c,
                level,
                ..
            },
        ] = &done[..]
        else {
            panic!("{done:?}")
        };
        let count = if slot == T { 2 } else { 3 };
        let mut folded = first(&coordinate(), count).floats();
        folded[0] = folded[0].abs();
        assert_eq!(c.floats(), folded);
        assert_eq!(level, &Level::Exact(f(3.5)));
    }
}

/// A comparison of a clamped depth texture is refused by name, its plain sample is not, and neither is a
/// comparison of a texture that is not clamped; a pair the reflection does not list is malformed.
#[test]
fn a_clamped_comparison_is_refused() {
    let compared = "vec4<f32>(textureSampleCompare(depth, compared, v.xy, 0.5))";
    let plain = "vec4<f32>(textureSample(depth, s, v.xy))";
    let pairs = [(DEPTH, 10), (DEPTH, S)];
    let refused = |value: &str, textures: u128| clamping(value, &pairs).refused(&key(textures));
    let name = crate::refusal::MIN_LOD_ON_COMPARISON;
    assert_eq!(
        refused(compared, 1 << DEPTH),
        Some(ConvertError::Unsupported(name))
    );
    assert_eq!(refused(compared, 1 << T), None);
    assert_eq!(refused(plain, 1 << DEPTH), None);
    let unlisted = clamping(plain, &pairs[..1]).refused(&key(1 << DEPTH));
    let Some(ConvertError::Malformed(reason)) = unlisted else {
        panic!("{unlisted:?}")
    };
    assert_eq!(reason, "a sampled pair missing from the reflection");
}

/// Each change of a sample alone reaches a program that asks for no other: a border's colour outside the
/// texture, and a texture stored as the integers of a normalised format.
#[test]
fn a_border_alone_and_a_stored_format_alone_change_the_samples() {
    let far = "textureSampleLevel(t, s, vec2<f32>(5.0, 0.5), 0.0)";
    let border = clamping(far, &[(T, S)]).rewritten(&VariantKey {
        border_in_shader: 1 << S,
        ..Default::default()
    });
    let stored = clamping(far, &[(T, S)]).rewritten(&VariantKey {
        decoded: alloc::vec![(T, Format::Rgba8Unorm)],
        ..Default::default()
    });
    for (program, mode, want) in [
        (border, 3, [0.25, 0.5, 0.75, 0.125]),
        (stored, 2, [1.0, 0.2, 0.0, 0.4]),
    ] {
        let mut machine = program
            .machine(|value| match value {
                HelperValue::SamplerState { sampler: S } => Value::Parts(alloc::vec![
                    parts(u, &[0, 0, 0, mode]),
                    parts(u, &[mode, mode, 1, 0]),
                    parts(u, &[f32::to_bits(100.0), 0, 0, 0]),
                ]),
                HelperValue::BorderColor { sampler: S } => vec4([0.25, 0.5, 0.75, 0.125]),
                HelperValue::TextureComponents { texture: T } => u(15),
                other => panic!("{other:?}"),
            })
            .textured(|t| match t {
                Texture::Size { .. } => parts(u, &[16, 8]),
                Texture::Levels(_) => u(1),
                Texture::Load { .. } => parts(u, &[255, 51, 0, 102]),
                other => panic!("{other:?}"),
            });
        let end = machine.enter(program.arguments(|_| coordinate()));
        assert_eq!(located(&program.outputs(end), 0), &vec4(want));
    }
}
