//! The values a vertex program passes its pixel program beside its own outputs
//! ([`wcontainers_gpu::reflect::LinkedValues`]), and the pixel program's reading of them.

use super::*;

/// Where the programs below declare what WGSL has no built-in for, which [`bound`] then gives its own.
const BUILT_INS: [(u32, BuiltIn); 3] = [
    (28, BuiltIn::ClipDistances),
    (29, BuiltIn::CullDistance),
    (30, BuiltIn::PrimitiveIndex),
];

/// `program` with the inputs and outputs at the locations of [`BUILT_INS`] bound to those built-ins.
fn bound(mut program: Program) -> Program {
    let own = |binding: &mut Option<Binding>| {
        if let Some(Binding::Location { location, .. }) = binding
            && let Some((_, b)) = BUILT_INS.iter().find(|(at, _)| at == location)
        {
            *binding = Some(Binding::BuiltIn(*b));
        }
    };
    let m = &mut program.module;
    let types: Vec<_> = m.types.iter().map(|(h, ty)| (h, ty.clone())).collect();
    for (h, was) in types {
        let mut ty = was.clone();
        if let TypeInner::Struct { members, .. } = &mut ty.inner {
            members.iter_mut().for_each(|m| own(&mut m.binding));
        }
        if ty != was {
            m.types.replace(h, ty);
        }
    }
    let entry = &mut m.entry_points[0].function;
    entry.arguments.iter_mut().for_each(|a| own(&mut a.binding));
    program
}

fn linked(location: u32, clip_distances: u8, on: VariantFlags) -> VariantKey {
    VariantKey {
        samples: 1,
        linked: LinkedValues {
            location,
            clip_distances,
        },
        ..flags(on)
    }
}

/// A vertex program of `clip` clip and `cull` cull distances with a value at location `at`.
fn passing(clip: u8, cull: u8, at: u32) -> Program {
    let array = |name: &str, location: u32, n: u8| match n {
        0 => String::new(),
        n => format!("@location({location}) {name}: array<f32, {n}>,"),
    };
    let fill = |name: &str, first: u32, n: u8| -> String {
        (0..n)
            .map(|k| format!("o.{name}[{k}] = {}.5;", first + u32::from(k)))
            .collect()
    };
    bound(program(
        ShaderStage::Vertex,
        &[],
        &format!(
            "struct Out {{ @builtin(position) p: vec4<f32>, {} {} @location({at}) c: vec4<f32> }}
             @vertex fn main(@location(0) p: vec4<f32>) -> Out {{
                 var o: Out;
                 o.p = p; o.c = vec4<f32>(9.0); {} {}
                 return o;
             }}",
            array("clip", 28, clip),
            array("cull", 29, cull),
            fill("clip", 10, clip),
            fill("cull", 20, cull),
        ),
    ))
}

/// The members bound to a stage value among the results of the functions the entry point calls.
fn bound_results(m: &Module) -> usize {
    let results = m.functions.iter().filter_map(|(_, f)| f.result.as_ref());
    results
        .map(|r| match &m.types[r.ty].inner {
            TypeInner::Struct { members, .. } => {
                members.iter().filter(|m| m.binding.is_some()).count()
            }
            _ => 0,
        })
        .sum()
}

/// The clip distances leave the built-in for the linked locations, four each, the unclamped z after them
/// and zeros after that; the cull distances keep their built-in and follow in locations of their own. The
/// program's other outputs stay, and no function but the entry point gives anything to the stage.
#[test]
fn distances_are_passed_four_a_location() {
    use VariantFlags as V;
    for clip in 0..=8u8 {
        for cull in [0, 1, 4, 5, 8] {
            let on = V::CLIP_DISTANCE | V::DEPTH_CLAMP | V::CULL_DISTANCE_LINKED;
            let program = passing(clip, cull, 1).rewritten(&linked(3, clip, on));
            assert_eq!(bound_results(&program.module), 0);
            let mut machine = program.machine(|v| panic!("{v:?}"));
            let end = machine.enter(program.arguments(|_| vec4([1.0, 2.0, 6.0, 4.0])));
            let out = program.outputs(end);
            let mut passed: Vec<f32> = (0..clip).map(|k| f32::from(10 + k) + 0.5).collect();
            passed.push(6.0);
            passed.resize(passed.len().next_multiple_of(4), 0.0);
            let culls: Vec<f32> = (0..cull).map(|k| f32::from(20 + k) + 0.5).collect();
            passed.extend(&culls);
            passed.resize(passed.len().next_multiple_of(4), 0.0);
            for (k, want) in passed.chunks(4).enumerate() {
                assert_eq!(located(&out, 3 + k as u32).floats(), want, "{clip} {cull}");
            }
            assert_eq!(built(&out, POSITION), Some(&vec4([1.0, 2.0, 4.0, 4.0])));
            assert_eq!(located(&out, 1), &vec4([9.0; 4]));
            assert_eq!(built(&out, BuiltIn::ClipDistances), None);
            let kept = built(&out, BuiltIn::CullDistance).map(Value::floats);
            assert_eq!(kept, (cull > 0).then_some(culls));
            assert_eq!(out.len(), 2 + passed.len() / 4 + usize::from(cull > 0));
        }
    }
}

/// A vertex program of another count of clip distances than the link's is refused by name, and so is one
/// whose own output is at the linked location or past it, but for the named layer and the primitive's
/// number, each at its own place under its own flag.
#[test]
fn an_output_among_the_linked_locations_is_refused() {
    use VariantFlags as V;
    let on = V::CLIP_DISTANCE | V::DEPTH_CLAMP;
    let count = Some(ConvertError::Unsupported(
        crate::refusal::LINKED_CLIP_DISTANCE_COUNT,
    ));
    for (held, asked) in [(2, 1), (2, 3), (0, 1), (1, 0)] {
        assert_eq!(passing(held, 0, 1).refused(&linked(3, asked, on)), count);
    }
    let taken = Some(ConvertError::Unsupported(
        crate::refusal::LINKED_LOCATION_TAKEN,
    ));
    // Five values from location 3: the layer follows at 5, and the number after the layer or in its place.
    let (layer, number) = (V::LAYER_FROM_STAGE, V::PRIMITIVE_ID_FROM_STAGE);
    for (more, free) in [
        (V::empty(), &[][..]),
        (layer, &[5]),
        (number, &[5]),
        (layer | number, &[5, 6]),
    ] {
        for at in 1..8 {
            let want = if at < 3 || free.contains(&at) {
                None
            } else {
                taken.clone()
            };
            let got = passing(4, 0, at).refused(&linked(3, 4, on | more));
            assert_eq!(got, want, "location {at}, {more:?}");
        }
    }
}

/// A pixel program reading its clip distances takes them from the linked values, which may hold more than
/// it reads; one reading more than they hold is refused by name.
#[test]
fn clip_distances_are_read_from_the_linked_values() {
    for (read, held) in [(1, 1), (1, 3), (5, 5), (5, 8), (2, 1), (8, 7)] {
        let program = bound(program(
            ShaderStage::Fragment,
            &[],
            &format!(
                "@fragment fn main(@location(28) d: array<f32, {read}>) -> @location(0) vec4<f32> {{
                     return vec4<f32>(d[0], d[{}], 0.0, 0.0);
                 }}",
                read - 1
            ),
        ));
        let key = linked(2, held, VariantFlags::CLIP_DISTANCE);
        if read > held {
            let name = crate::refusal::LINKED_CLIP_DISTANCE_COUNT;
            assert_eq!(program.refused(&key), Some(ConvertError::Unsupported(name)));
            continue;
        }
        let program = program.rewritten(&key);
        let mut machine = program.machine(|v| panic!("{v:?}"));
        let end = machine.enter(program.arguments(|binding| match binding {
            Binding::Location { location, .. } => {
                vec4([0, 1, 2, 3].map(|k| (4 * (location - 2) + k) as f32 + 0.5))
            }
            other => panic!("{other:?}"),
        }));
        let out = program.outputs(end);
        let last = f32::from(read) - 0.5;
        assert_eq!(located(&out, 0), &vec4([0.5, last, 0.0, 0.0]));
    }
}

/// The primitive's number comes from the location the stage passes it at in place of the built-in; one
/// read through a struct is refused by name, and a program reading none stays as it is.
#[test]
fn a_primitives_number_is_read_from_the_stage() {
    let key = linked(4, 0, VariantFlags::PRIMITIVE_ID_FROM_STAGE);
    let of = |arguments: &str, value: &str| {
        bound(program(
            ShaderStage::Fragment,
            &[],
            &format!(
                "struct In {{ @location(1) c: vec4<f32>, @location(2) @interpolate(flat) n: u32 }}
                 struct Numbered {{ @location(1) c: vec4<f32>, @location(30) @interpolate(flat) n: u32 }}
                 struct Outputs {{ @location(0) o: vec4<f32>, @location(1) p: vec4<f32> }}
                 @fragment fn main({arguments}) -> Outputs {{
                     var o: Outputs;
                     o.p = vec4<f32>(f32({value}));
                     return o;
                 }}"
            ),
        ))
    };
    let number = "@location(30) @interpolate(flat) n: u32";
    for (arguments, value, want) in [
        (&format!("{number}, a: In")[..], "n * 100u + a.n", 7708.0),
        ("a: In", "a.n", 8.0),
        ("", "3u", 3.0),
    ] {
        let program = of(arguments, value).rewritten(&key);
        let mut machine = program.machine(|v| panic!("{v:?}"));
        let end = machine.enter(program.arguments(|binding| match binding {
            Binding::Location { location: 4, .. } => parts(u, &[77, 78, 79, 80]),
            Binding::Location { location: 2, .. } => u(8),
            Binding::Location { location: 1, .. } => vec4([0.0; 4]),
            other => panic!("{other:?}"),
        }));
        assert_eq!(located(&program.outputs(end), 1), &vec4([want; 4]));
    }
    let name = crate::refusal::PRIMITIVE_ID_IN_STRUCT;
    for arguments in ["a: Numbered", "a: In, b: Numbered", "b: Numbered, a: In"] {
        assert_eq!(
            of(arguments, "a.n").refused(&key),
            Some(ConvertError::Unsupported(name)),
            "{arguments}"
        );
    }
}

/// Targets written in the shader are a pixel program's: the variant of another stage is refused by name.
#[test]
fn only_a_pixel_program_writes_targets_itself() {
    let key = VariantKey {
        targets_in_shader: alloc::vec![wcontainers_gpu::reflect::TargetInShader {
            target: 0,
            format: Format::Rgba8Unorm,
            combine: false,
        }],
        ..Default::default()
    };
    let name = crate::refusal::TARGETS_IN_SHADER;
    assert_eq!(
        passing(0, 0, 1).refused(&key),
        Some(ConvertError::Unsupported(name))
    );
    let pixel = program(
        ShaderStage::Fragment,
        &[],
        "@fragment fn main() -> @location(0) vec4<f32> { return vec4<f32>(1.0, 0.0, 0.25, 2.0); }",
    )
    .rewritten(&key);
    let end = pixel.machine(|v| panic!("{v:?}")).enter(Vec::new());
    // The bytes of the format, clamped and rounded to the nearest of 255 steps.
    assert_eq!(
        located(&pixel.outputs(end), 0).words(),
        [255, 0, 64, 255],
        "Rgba8Unorm stored as integers"
    );
}
