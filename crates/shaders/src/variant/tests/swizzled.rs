//! Views' component mappings applied in the program (`VariantKey::swizzled`), beside what the mapped
//! view gives by its definition: component i of a value read is the texel's component, or the
//! constant, that entry i names.

use super::*;
use wcontainers_gpu::reflect::ViewComponent as C;

const TEXEL: [f32; 4] = [0.1, 0.2, 0.3, 0.4];
const IDENTITY: [C; 4] = [C::R, C::G, C::B, C::A];

/// Mappings that between them send every component and constant to every place.
const MAPPINGS: [[C; 4]; 8] = [
    [C::G, C::B, C::A, C::R],
    [C::B, C::A, C::R, C::G],
    [C::A, C::R, C::G, C::B],
    [C::Zero, C::One, C::R, C::R],
    [C::One, C::Zero, C::Zero, C::G],
    [C::R, C::R, C::One, C::Zero],
    [C::R, C::Zero, C::Zero, C::One],
    IDENTITY,
];

fn picked(texel: [f32; 4], from: C) -> f32 {
    match from {
        C::R => texel[0],
        C::G => texel[1],
        C::B => texel[2],
        C::A => texel[3],
        C::Zero => 0.0,
        C::One => 1.0,
    }
}

fn mapped(texel: [f32; 4], map: [C; 4]) -> [f32; 4] {
    map.map(|from| picked(texel, from))
}

/// `program` with the view at slot `slot` mapped by `map`, and another at slot 90.
fn key(slot: u32, map: [C; 4]) -> VariantKey {
    VariantKey {
        swizzled: alloc::vec![(90, [C::Zero; 4]), (slot, map)],
        ..Default::default()
    }
}

/// The one texture operation `program` does, answered by `answer`, and its output.
fn done(program: &Program, answer: impl Fn(&Texture) -> Value) -> (Texture, [f32; 4]) {
    let mut machine = program.machine(|v| panic!("{v:?}")).textured(answer);
    let end = machine.enter(program.arguments(|_| coordinate()));
    let out = located(&program.outputs(end), 0).floats();
    let [t] = &machine.textures[..] else {
        panic!("{:?}", machine.textures)
    };
    (t.clone(), [out[0], out[1], out[2], out[3]])
}

/// Every read of a mapped colour view gives the mapped components, and asks of the texture what it asked
/// before: its place, layer, level, gradients and texel offset; a view that is not mapped gives its
/// own.
#[test]
fn every_read_of_a_mapped_view_gives_its_mapping() {
    for value in [
        "textureLoad(t, vec2<i32>(3, 4), 2)",
        "textureSample(t, s, v.xy)",
        "textureSample(t, s, v.xy, vec2<i32>(1, -2))",
        "textureSample(t, s, v.xy, vec2<i32>(3))",
        "textureSampleBias(t, s, v.xy, v.z)",
        "textureSampleLevel(t, s, v.xy, v.z)",
        "textureSampleGrad(t, s, v.xy, v.zw, v.yx)",
    ] {
        for called in [true, false] {
            let plain = sampling(value, called, &[]);
            let (asked, own) = done(&plain, |_| vec4(TEXEL));
            assert_eq!(own, TEXEL);
            for map in MAPPINGS {
                let program = sampling(value, called, &[]).rewritten(&key(T, map));
                let (t, out) = done(&program, |_| vec4(TEXEL));
                assert_eq!(t, asked, "{value} {map:?}");
                assert_eq!(out, mapped(TEXEL, map), "{value} {map:?}");
                let name = if called { 1 } else { 0 };
                if map != IDENTITY {
                    assert_eq!(program.functions().len(), name + 1);
                    assert_eq!(program.functions()[0], "swizzled");
                }
            }
            let other = sampling(value, called, &[]).rewritten(&key(LAYERED, MAPPINGS[0]));
            assert_eq!(done(&other, |_| vec4(TEXEL)), (asked, TEXEL), "{value}");
        }
    }
}

/// A mapping's constant one is the integer 1 to a program reading integers.
#[test]
fn a_mapped_one_is_an_integer_one_to_integers() {
    for (kind, of) in [
        ("u32", u as fn(u32) -> Value),
        ("i32", |v: u32| i(v.cast_signed())),
    ] {
        let program = program(
            ShaderStage::Compute,
            &[],
            &format!(
                "@group(0) @binding(35) var t: texture_2d<{kind}>;
                 var<workgroup> o: vec4<{kind}>;
                 @compute @workgroup_size(1) fn main() {{ o = textureLoad(t, vec2<i32>(3, 4), 0); }}"
            ),
        )
        .rewritten(&key(T, [C::One, C::A, C::Zero, C::R]));
        let mut machine = program
            .machine(|v| panic!("{v:?}"))
            .textured(|_| parts(of, &[5, 6, 7, 8]));
        machine.enter(Vec::new());
        assert_eq!(machine.global("o"), &parts(of, &[1, 8, 0, 5]), "{kind}");
    }
}

/// A gather of component c through a mapped view gathers the component c names, or gives the constant
/// it names four times.
#[test]
fn a_gather_takes_the_component_its_own_names() {
    use naga::SwizzleComponent as S;
    for map in MAPPINGS {
        for (c, own) in map.into_iter().enumerate() {
            for called in [true, false] {
                let value = format!("textureGather({c}, t, s, v.xy)");
                let program = sampling(&value, called, &[]).rewritten(&key(T, map));
                let (t, out) = done(&program, |_| vec4(TEXEL));
                let Texture::Sample { gather, .. } = t else {
                    panic!("{t:?}")
                };
                let component = match own {
                    C::R => S::X,
                    C::G => S::Y,
                    C::B => S::Z,
                    C::A => S::W,
                    C::Zero | C::One => {
                        assert_eq!(out, [picked(TEXEL, own); 4], "{c} of {map:?}");
                        continue;
                    }
                };
                assert_eq!((gather, out), (Some(component), TEXEL), "{c} of {map:?}");
            }
        }
    }
}

/// A program reading the depth texture by `value`, its gathers made ones of component `component`,
/// which WGSL cannot write but Direct3D's programs do.
fn depth_read(value: &str, called: bool, component: usize) -> Program {
    let mut program = sampling(value, called, &[]);
    each_function(&mut program.module, |f| {
        for (_, e) in f.expressions.iter_mut() {
            if let Expression::ImageSample {
                gather: Some(gather),
                ..
            } = e
            {
                *gather = naga::SwizzleComponent::XYZW[component];
            }
        }
    });
    program
}

/// A depth view reads as (depth, 0, 0, 1), and a mapping maps that: a plain read widened so, one used as
/// its depth alone, and a gather of any component, unmapped too. A program's own vector around a
/// comparison is not such a read.
#[test]
fn a_mapped_depth_view_maps_the_depth_and_its_constants() {
    let depth = 0.625;
    let whole = [depth, 0.0, 0.0, 1.0];
    for called in [true, false] {
        for map in MAPPINGS {
            for read in [
                "textureLoad(depth, vec2<i32>(3, 4), 2)",
                "textureSample(depth, s, v.xy)",
                "textureSampleLevel(depth, s, v.xy, 1)",
            ] {
                // Beside a vector of the program's own, whose components are all one.
                let own = "vec4<f32>(1.0, v.w, 1.0, 1.0)";
                let wide = format!("{own} * vec4<f32>({read}, 0.0, 0.0, 1.0)");
                let program = sampling(&wide, called, &[]).rewritten(&key(DEPTH, map));
                let (_, out) = done(&program, |_| f(depth));
                assert_eq!(out, mapped(whole, map), "{read} {map:?}");
                let alone = format!("vec4<f32>({read})");
                let program = sampling(&alone, called, &[]).rewritten(&key(DEPTH, map));
                let (_, out) = done(&program, |_| f(depth));
                assert_eq!(out, [picked(whole, map[0]); 4], "{read} {map:?}");
            }
            for (c, own) in map.into_iter().enumerate() {
                let gather = depth_read("textureGather(depth, s, v.xy)", called, c);
                let program = gather.rewritten(&key(DEPTH, map));
                let four = [0.5, 0.25, 0.75, 1.0];
                let (t, out) = done(&program, |_| vec4(four));
                let Texture::Sample { gather, .. } = t else {
                    panic!("{t:?}")
                };
                assert_eq!(gather, Some(naga::SwizzleComponent::X));
                let want = match own {
                    C::R => four,
                    other => [picked(whole, other); 4],
                };
                assert_eq!(out, want, "component {c} of {map:?}");
            }
        }
        for c in 0..4 {
            let gather = depth_read("textureGather(depth, s, v.xy)", called, c);
            let program = gather.rewritten(&VariantKey::default());
            let (_, out) = done(&program, |_| vec4([0.5, 0.25, 0.75, 1.0]));
            let want = match c {
                0 => [0.5, 0.25, 0.75, 1.0],
                3 => [1.0; 4],
                _ => [0.0; 4],
            };
            assert_eq!(out, want, "component {c}");
        }
    }
}

/// A comparison through a mapped depth view gives its own result where the first component is red, the
/// constant it names where that is zero or one, and is refused by name otherwise, where devices
/// disagree; a comparison gather is taken only where red stays both first and in its own component.
#[test]
fn a_comparison_is_taken_where_devices_agree() {
    let compared = "vec4<f32>(textureSampleCompare(depth, compared, v.xy, 0.5), 0.25, 0.5, 0.75)";
    let refused = |name| Some(ConvertError::Unsupported(name));
    for map in MAPPINGS {
        let program = || sampling(compared, true, &[]);
        let key = key(DEPTH, map);
        let own = match map[0] {
            C::G | C::B | C::A => {
                let got = program().refused(&key);
                assert_eq!(got, refused(crate::refusal::SWIZZLED_DEPTH), "{map:?}");
                None
            }
            C::R => Some(0.125),
            other => Some(picked([0.0; 4], other)),
        };
        if let Some(own) = own {
            let (_, out) = done(&program().rewritten(&key), |_| f(0.125));
            assert_eq!(out, [own, 0.25, 0.5, 0.75], "{map:?}");
        }
        for (c, own) in map.into_iter().enumerate() {
            let gather = || depth_read("textureGatherCompare(depth, compared, v.xy, 0.5)", true, c);
            if map[0] == C::R && own == C::R {
                let (_, out) = done(&gather().rewritten(&key), |_| vec4(TEXEL));
                assert_eq!(out, TEXEL, "component {c} of {map:?}");
            } else {
                let name = match map == IDENTITY {
                    true => crate::refusal::DEPTH_GATHER_COMPONENT,
                    false => crate::refusal::SWIZZLED_DEPTH,
                };
                assert_eq!(
                    gather().refused(&key),
                    refused(name),
                    "component {c} of {map:?}"
                );
            }
        }
    }
}

/// A texture a function takes as its argument may be any slot's: with views mapped such a read is refused
/// by name; with none mapped it is left as it is, beside a depth gather that is resolved.
#[test]
fn a_texture_argument_is_refused_only_where_views_are_mapped() {
    let program = || {
        let wgsl = format!(
            "{TEXTURES} fn read(view: texture_2d<f32>) -> vec4<f32> {{
                 return textureLoad(view, vec2<i32>(1, 2), 0);
             }}
             @fragment fn main(@location(0) v: vec4<f32>) -> @location(0) vec4<f32> {{
                 return read(t) + textureGather(depth, s, v.xy);
             }}"
        );
        let mut program = program(ShaderStage::Fragment, &[], &wgsl);
        for (_, e) in program.module.entry_points[0]
            .function
            .expressions
            .iter_mut()
        {
            if let Expression::ImageSample { gather, .. } = e {
                *gather = Some(naga::SwizzleComponent::W);
            }
        }
        program
    };
    let argument = Some(ConvertError::Unsupported(crate::refusal::TEXTURE_ARGUMENT));
    assert_eq!(program().refused(&key(T, MAPPINGS[0])), argument);
    let program = program().rewritten(&VariantKey::default());
    let mut machine = program
        .machine(|v| panic!("{v:?}"))
        .textured(|_| vec4(TEXEL));
    let end = machine.enter(program.arguments(|_| coordinate()));
    let out = located(&program.outputs(end), 0).floats();
    assert_eq!(out, TEXEL.map(|c| c + 1.0));
}
