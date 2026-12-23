//! What a variant changes of a pixel program's outputs and of what is known of it, worked out here.

use super::*;

/// A pixel program of `wgsl`, whose entry point is `main`.
fn pixel(wgsl: &str) -> Program {
    program(ShaderStage::Fragment, &[], wgsl)
}

/// The depth at the pixel, to its right and below it, and the rest of its position.
fn placed(z: [f32; 3]) -> Value {
    Value::Parts(alloc::vec![
        slope([10.5, 11.5, 10.5]),
        slope([20.5, 20.5, 21.5]),
        slope(z),
        f(1.0),
    ])
}

/// The counting program draws nothing the program's own side effects would: they are said to be gone, and what
/// else is known of the program stays.
#[test]
fn a_counting_program_has_no_side_effects() {
    let program = pixel(
        "@group(1) @binding(160) var<storage, read_write> b: array<u32>;
         @fragment fn main() -> @location(0) vec4<f32> { b[1] = 5u; return vec4<f32>(0.5); }",
    )
    .rewritten(&flags(VariantFlags::COUNTING));
    let extras = StageExtras::Pixel {
        early_tests: false,
        side_effects: false,
        discards: false,
        per_sample: false,
    };
    assert_eq!(program.reflection.extras, extras);
    let mut machine = program.machine(|v| panic!("{v:?}"));
    machine.set("b", parts(u, &[1, 2]));
    machine.enter(Vec::new());
    assert_eq!(machine.global("b").words(), [1, 2]);
}

/// Direct3D's depth bias (functional specification, 15.10): the constant bias in the format's smallest steps
/// plus the slope scale times the larger of the depth's two slopes, held by a clamp above zero from above and
/// one below zero from below, and added to the depth; under a depth clamp the sum is then kept in the range.
#[test]
fn a_depth_bias_is_its_units_and_its_slope_within_its_clamp() {
    let z = 0.5;
    for [dx, dy] in [[0.125, -0.0625], [0.03125, -0.25], [0.0, 0.0]] {
        for [units, scale] in [[3.0, 2.0], [-3.0, -2.0], [16.0, 0.0], [0.0, 1.0]] {
            for clamp in [0.0, 0.125, -0.125, 8.0, -8.0] {
                let step = 1.0 / 64.0;
                let slope_of: f32 = f32::max(f32::abs(dx), f32::abs(dy));
                let raw = units * step + scale * slope_of;
                let bias = match clamp {
                    c if c > 0.0 => f32::min(raw, c),
                    c if c < 0.0 => f32::max(raw, c),
                    _ => raw,
                };
                for clamped in [false, true] {
                    let on = VariantFlags::DEPTH_BIAS
                        | match clamped {
                            true => VariantFlags::DEPTH_CLAMP,
                            false => VariantFlags::empty(),
                        };
                    let program = pixel(
                        "@fragment fn main() -> @location(0) vec4<f32> { return vec4<f32>(0.5); }",
                    )
                    .rewritten(&VariantKey {
                        samples: 1,
                        linked: LinkedValues {
                            location: 2,
                            clip_distances: 0,
                        },
                        ..flags(on)
                    });
                    let mut machine = program.machine(|value| match value {
                        HelperValue::DepthBias => vec4([units, scale, clamp, step]),
                        HelperValue::DepthRange => parts(f, &[0.25, 0.625]),
                        other => panic!("{other:?}"),
                    });
                    let depths = [z, z + dx, z + dy];
                    let end = machine.enter(program.arguments(|binding| match binding {
                        Binding::BuiltIn(BuiltIn::Position { .. }) => placed(depths),
                        // The unclamped z of a w of one, whose window depth in the range is `depths`.
                        Binding::Location { location: 2, .. } => Value::Parts(alloc::vec![
                            slope(depths.map(|z| (z - 0.25) / 0.375)),
                            f(77.0),
                            f(77.0),
                            f(77.0),
                        ]),
                        other => panic!("{other:?}"),
                    }));
                    let out = program.outputs(end);
                    let got = built(&out, BuiltIn::FragDepth).expect("a depth").floats()[0];
                    let want = match clamped {
                        true => (z + bias).clamp(0.25, 0.625),
                        false => z + bias,
                    };
                    let what = format!("{dx} {dy}: {units} {scale} {clamp}, clamped {clamped}");
                    assert!((got - want).abs() < 1e-6, "{got} of {want}: {what}");
                }
            }
        }
    }
}

/// A depth the program writes itself takes no bias (Direct3D biases the rasterised depth alone), and under a
/// depth clamp is kept in the viewport's range, whichever end of it is nearer.
#[test]
fn a_depth_the_program_writes_is_kept_in_the_range() {
    for (on, ranged) in [
        (VariantFlags::DEPTH_BIAS, false),
        (VariantFlags::DEPTH_CLAMP, true),
        (VariantFlags::DEPTH_BIAS | VariantFlags::DEPTH_CLAMP, true),
    ] {
        let program = pixel(
            "@fragment fn main(@location(0) @interpolate(flat) z: f32) -> @builtin(frag_depth) f32 {
                 return z;
             }",
        )
        .rewritten(&VariantKey {
            samples: 1,
            linked: LinkedValues {
                location: 2,
                clip_distances: 0,
            },
            ..flags(on)
        });
        for range in [[0.25, 0.75], [0.75, 0.25]] {
            for (z, within) in [(-1.0, 0.25), (0.25, 0.25), (0.5, 0.5), (0.875, 0.75)] {
                let mut machine = program.machine(|value| match value {
                    HelperValue::DepthBias => vec4([9.0; 4]),
                    HelperValue::DepthRange => parts(f, &range),
                    other => panic!("{other:?}"),
                });
                let end = machine.enter(program.arguments(|binding| match binding {
                    Binding::Location { location: 0, .. } => f(z),
                    Binding::Location { .. } => vec4([0.5; 4]),
                    other => panic!("{other:?}"),
                }));
                let out = program.outputs(end);
                let want = if ranged { within } else { z };
                assert_eq!(built(&out, BuiltIn::FragDepth), Some(&f(want)), "{on:?}");
            }
        }
    }
}

/// The sample mask of the state is written where the program writes none, and clears the samples it leaves out
/// from the one the program writes.
#[test]
fn a_sample_mask_joins_the_programs_own() {
    let own = "struct O { @location(0) c: vec4<f32>, @builtin(sample_mask) m: u32 }
               @fragment fn main() -> O { return O(vec4<f32>(0.5), 6u); }";
    let none = "@fragment fn main() -> @location(0) vec4<f32> { return vec4<f32>(0.5); }";
    for (wgsl, want) in [(none, 0b0011), (own, 0b0010)] {
        let program = pixel(wgsl).rewritten(&flags(VariantFlags::SAMPLE_MASK));
        let mut machine = program.machine(|value| match value {
            HelperValue::SampleMask => u(0b0011),
            other => panic!("{other:?}"),
        });
        let out = program.outputs(machine.enter(Vec::new()));
        assert_eq!(built(&out, BuiltIn::SampleMask), Some(&u(want)));
        assert_eq!(located(&out, 0), &vec4([0.5; 4]));
    }
}

/// Line coverage multiplies the alpha of a target 0 of four floats: one of another shape is refused by name, and
/// a program without target 0 stays as it is.
#[test]
fn line_coverage_takes_a_target_of_four_floats() {
    let refused = |outputs: &str, value: &str| {
        pixel(&format!(
            "@fragment fn main() -> {outputs} {{ return {value}; }}"
        ))
        .refused(&flags(VariantFlags::LINE_COVERAGE))
    };
    let name = Some(ConvertError::Unsupported(
        crate::refusal::LINE_COVERAGE_TARGET,
    ));
    assert_eq!(refused("@location(0) vec2<f32>", "vec2<f32>()"), name);
    assert_eq!(refused("@location(0) vec4<u32>", "vec4<u32>()"), name);
    assert_eq!(refused("@location(1) vec2<f32>", "vec2<f32>()"), None);
}

/// A value the variant reads that the program already takes, in a struct of its inputs, is that one; and the outputs
/// it adds to are laid out as WGSL lays a struct's members.
#[test]
fn a_rewrite_reads_the_programs_own_inputs() {
    let program = pixel(
        "struct I { @location(0) @interpolate(flat) c: f32, @builtin(position) p: vec4<f32> }
         struct O { @location(1) x: f32, @location(0) c: vec4<f32> }
         @fragment fn main(i: I) -> O { return O(i.c, i.p); }",
    )
    .rewritten(&flags(VariantFlags::DEPTH_BIAS));
    let entry = &program.module.entry_points[0].function;
    assert_eq!(entry.arguments.len(), 1, "the position is taken once");
    let result = entry.result.as_ref().expect("outputs").ty;
    let TypeInner::Struct { members, span } = &program.module.types[result].inner else {
        panic!("no struct of outputs")
    };
    let offsets: Vec<u32> = members.iter().map(|m| m.offset).collect();
    assert_eq!((offsets, *span), (alloc::vec![0, 16, 32], 48));
    let mut machine = program.machine(|value| match value {
        HelperValue::DepthBias => vec4([1.0, 0.0, 0.0, 0.25]),
        other => panic!("{other:?}"),
    });
    let end = machine.enter(program.arguments(|binding| match binding {
        Binding::Location { location: 0, .. } => f(3.0),
        Binding::BuiltIn(BuiltIn::Position { .. }) => vec4([10.5, 20.5, 0.5, 1.0]),
        other => panic!("{other:?}"),
    }));
    let out = program.outputs(end);
    assert_eq!(located(&out, 1), &f(3.0));
    assert_eq!(located(&out, 0), &vec4([10.5, 20.5, 0.5, 1.0]));
    assert_eq!(built(&out, BuiltIn::FragDepth), Some(&f(0.75)));
}
