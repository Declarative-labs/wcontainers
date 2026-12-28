//! What a rewrite does to one of a thing it does to each of several, wherever among the others each stands:
//! outputs, inputs, functions, bindings, textures, buffers and targets.

use super::*;
use wcontainers_gpu::reflect::{
    Interpolation, ScalarKind, StageValue, SystemValue, TargetInShader, TexelBufferRoute,
    ViewComponent as C,
};
use wcontainers_gpu::state::VertexFormat;

fn pixel(wgsl: &str) -> Program {
    program(ShaderStage::Fragment, &[], wgsl)
}

/// The variant `on` whose linked values start at `location`, for one sample.
fn linked(location: u32, on: VariantFlags) -> VariantKey {
    VariantKey {
        samples: 1,
        linked: LinkedValues {
            location,
            clip_distances: 0,
        },
        ..flags(on)
    }
}

/// What `program` ends with, each of its inputs being `input`.
fn ended(program: &Program, input: [f32; 4]) -> Vec<(Binding, Value)> {
    let mut machine = program.machine(|value| match value {
        HelperValue::DepthRange => parts(f, &[0.25, 0.75]),
        other => panic!("{other:?}"),
    });
    let end = machine.enter(program.arguments(|_| vec4(input)));
    program.outputs(end)
}

/// Target 0's alpha under a line's coverage or a count, and a depth of the program's own kept in its range, are the outputs
/// bound so, whichever member of the program's outputs each is.
#[test]
fn an_output_is_changed_wherever_it_stands() {
    let text = "struct O { @location(1) other: vec2<f32>, @location(0) own: vec4<f32> }
                @fragment fn main() -> O {
                    return O(vec2<f32>(0.25, 0.75), vec4<f32>(0.1, 0.2, 0.3, 0.5));
                }";
    // Half of the pixel's box is within half a pixel of the line, far from its ends.
    let covered = pixel(text).rewritten(&linked(1, VariantFlags::LINE_COVERAGE));
    let out = ended(&covered, [0.5, 1.0, 8.0, 77.0]);
    assert_eq!(located(&out, 1), &parts(f, &[0.25, 0.75]));
    assert_eq!(located(&out, 0), &vec4([0.1, 0.2, 0.3, 0.25]));
    let counted = pixel(text).rewritten(&flags(VariantFlags::COUNTING));
    let out = ended(&counted, [0.0; 4]);
    assert_eq!(out.len(), 1);
    assert_eq!(located(&out, 0), &vec4([1.0, 1.0, 1.0, 0.5]));
    let deep = pixel(
        "struct O { @location(0) c: vec4<f32>, @builtin(frag_depth) z: f32 }
         @fragment fn main() -> O { return O(vec4<f32>(0.5), 5.0); }",
    )
    .rewritten(&linked(2, VariantFlags::DEPTH_CLAMP));
    let out = ended(&deep, [0.5; 4]);
    assert_eq!(built(&out, BuiltIn::FragDepth), Some(&f(0.75)));
    assert_eq!(located(&out, 0), &vec4([0.5; 4]));
}

/// A blend's second source is no target of its own: the count keeps the alpha of the first source, whichever of the two the
/// program declares first.
#[test]
fn a_count_of_two_sources_keeps_the_firsts_alpha() {
    for (first, second) in [("a", "b"), ("b", "a")] {
        let program = pixel(&format!(
            "struct O {{ @location({}) a: vec4<f32>, @location({}) b: vec4<f32> }}
             @fragment fn main() -> O {{
                 var o: O;
                 o.{first} = vec4<f32>(0.25);
                 o.{second} = vec4<f32>(0.75);
                 return o;
             }}",
            u32::from(first == "b"),
            u32::from(first == "a"),
        ))
        .rewritten(&flags(VariantFlags::DUAL_SOURCE | VariantFlags::COUNTING));
        let out = ended(&program, [0.0; 4]);
        assert_eq!(located(&out, 0), &vec4([1.0, 1.0, 1.0, 0.25]), "{first}");
    }
}

/// A result with a member bound to nothing is malformed, whichever member it is.
#[test]
fn any_unbound_member_of_the_outputs_is_malformed() {
    for unbound in 0..3 {
        let mut program = pixel(
            "struct O { @location(0) a: vec4<f32>, @location(1) b: vec4<f32>, @location(2) c: vec4<f32> }
             @fragment fn main() -> O { return O(); }",
        );
        let m = &mut program.module;
        let result = m.entry_points[0].function.result.as_ref();
        let result = result.expect("outputs").ty;
        let mut ty = m.types[result].clone();
        let TypeInner::Struct { members, .. } = &mut ty.inner else {
            panic!("no struct of outputs")
        };
        members[unbound].binding = None;
        m.types.replace(result, ty);
        assert_eq!(
            program.refused(&flags(VariantFlags::SAMPLE_MASK)),
            Some(ConvertError::Malformed(UNBOUND_RESULT.into())),
            "member {unbound}"
        );
    }
}

/// The counting program writes to no buffer from any of its functions, whichever buffer each writes.
#[test]
fn a_counting_program_writes_from_no_function() {
    let program = pixel(
        "@group(1) @binding(160) var<storage, read_write> a: array<u32>;
         @group(1) @binding(161) var<storage, read_write> b: array<u32>;
         @group(1) @binding(162) var<storage, read_write> c: array<u32>;
         fn one() { a[0] = 9u; }
         fn two() { b[0] = 9u; }
         fn three() { c[0] = 9u; }
         @fragment fn main() -> @location(0) vec4<f32> {
             one(); two(); three();
             a[1] = 9u; b[1] = 9u; c[1] = 9u;
             return vec4<f32>(0.5);
         }",
    )
    .rewritten(&flags(VariantFlags::COUNTING));
    let mut machine = program.machine(|v| panic!("{v:?}"));
    let held = [("a", [1, 2]), ("b", [3, 4]), ("c", [5, 6])];
    for (name, words) in held {
        machine.set(name, parts(u, &words));
    }
    machine.enter(Vec::new());
    for (name, words) in held {
        assert_eq!(machine.global(name).words(), words, "{name}");
    }
}

/// The orders three bindings of a kind may be declared in: the highest first, between the others and last.
const ORDERS: [[u32; 3]; 3] = [[4, 0, 2], [0, 4, 2], [0, 2, 4]];

/// `program`'s first binding the program itself did not have.
fn first_added(program: &Program) -> u32 {
    let mut bindings = program.reflection.bindings.iter();
    let added = bindings.find(|b| b.added.is_some());
    added.expect("an added binding").binding
}

/// A binding a rewrite adds is the one past the highest of its kind the program has, wherever among the program's that one
/// is declared: for constants read as storage or through a texture, for a stream fetched, and for the layers of an array.
#[test]
fn an_added_binding_follows_the_highest_wherever_it_is_declared() {
    let storage = SLOT_KINDS[SlotKind::Storage as usize].first_binding;
    let texture = SLOT_KINDS[SlotKind::Texture as usize].first_binding + T + 1;
    for order in ORDERS {
        let each = |of: &dyn Fn(usize, u32) -> String| -> String {
            (0..).zip(order).map(|(n, at)| of(n, at)).collect()
        };
        let buffers = each(&|n, at| {
            format!(
                "@group(0) @binding({}) var<storage, read> b{n}: array<u32>;",
                storage + at
            )
        });
        let textures = |group: u32| {
            each(&|n, at| {
                format!(
                    "@group({group}) @binding({}) var t{n}: texture_2d<f32>;",
                    texture + at
                )
            })
        };
        let constant = |beside: &str| {
            program(
                ShaderStage::Compute,
                &[],
                &format!(
                    "{beside} @group(0) @binding(2) var<uniform> c: vec4<f32>;
                     var<workgroup> o: vec4<f32>;
                     @compute @workgroup_size(1) fn main() {{ o = c; }}"
                ),
            )
        };
        let as_storage = constant(&buffers).rewritten(&VariantKey {
            constants_as_storage: 1 << 2,
            ..Default::default()
        });
        assert_eq!(first_added(&as_storage), storage + 5, "{order:?}");
        let as_texture = constant(&textures(0)).rewritten(&VariantKey {
            constants_as_texture: 1 << 2,
            ..Default::default()
        });
        assert_eq!(first_added(&as_texture), texture + 5, "{order:?}");
        let pulled = program(
            ShaderStage::Vertex,
            &[],
            &format!(
                "{buffers} @vertex fn main(@location(0) p: vec4<f32>) -> @builtin(position) vec4<f32> {{
                     return p;
                 }}"
            ),
        )
        .rewritten(&VariantKey {
            pulled: alloc::vec![(0, VertexFormat::Float32x4)],
            ..Default::default()
        });
        assert_eq!(first_added(&pulled), storage + 5, "{order:?}");
        let layers = pixel(&format!(
            "@group(1) @binding({}) var t: texture_2d<f32>; {}
             @fragment fn main() -> @location(0) vec4<f32> {{ return vec4<f32>(0.5); }}",
            texture - 1,
            textures(1)
        ))
        .arrayed_and_multisampled()
        .rewritten(&VariantKey {
            texture_layers: alloc::vec![(T, 2)],
            ..Default::default()
        });
        assert_eq!(first_added(&layers), texture + 5, "{order:?}");
    }
}

/// Each of several constant buffers read through textures is read from its own.
#[test]
fn each_constant_buffer_is_read_from_its_own_texture() {
    let program = program(
        ShaderStage::Compute,
        &[],
        "@group(0) @binding(2) var<uniform> a: array<vec4<f32>, 2>;
         @group(0) @binding(5) var<uniform> b: array<vec4<f32>, 3>;
         @group(0) @binding(7) var<uniform> c: vec4<f32>;
         var<workgroup> o: array<vec4<f32>, 3>;
         @compute @workgroup_size(1) fn main() { o[0] = a[1]; o[1] = b[2]; o[2] = c; }",
    )
    .rewritten(&VariantKey {
        constants_as_texture: 1 << 2 | 1 << 5 | 1 << 7,
        ..Default::default()
    });
    let names = Machine::new(&program.module);
    let textures = [2u32, 5, 7].map(|slot| (names.named(&format!("constants_{slot}")), slot));
    let row = |v: u32| [v as f32; 4];
    let mut machine = program.machine(|v| panic!("{v:?}")).textured(|t| {
        let Texture::Load {
            image, coordinate, ..
        } = t
        else {
            panic!("{t:?}")
        };
        let slot = textures.iter().find(|(g, _)| g == image);
        let held = row(100 * slot.expect("a buffer's texture").1 + coordinate.words()[0]);
        parts(u, &held.map(f32::to_bits))
    });
    machine.enter(Vec::new());
    let want = Value::Parts([201, 502, 700].map(|v| vec4(row(v))).to_vec());
    assert_eq!(machine.global("o"), &want);
}

/// Each pair of a clamped texture and a sampler has one merged sampler, however many pairs there are and however often each
/// is sampled.
#[test]
fn each_clamped_pair_has_one_merged_sampler() {
    let once = "textureSample(t, s, v.xy) + textureSample(t, other, v.xy)
                + textureSample(layered, s, v.xy, 1)";
    let pairs = [(T, S), (T, OTHER), (LAYERED, S)];
    let program = sampling(&format!("{once} + {once}"), true, &pairs).rewritten(&VariantKey {
        min_lod_clamped: 1 << T | 1 << LAYERED,
        ..Default::default()
    });
    let globals = program.module.global_variables.iter();
    let mut made: Vec<_> = globals
        .filter_map(|(_, g)| g.binding)
        .filter(|b| b.group == HELPER_SET && b.binding >= CLAMPED_SAMPLER_BINDING)
        .map(|b| b.binding - CLAMPED_SAMPLER_BINDING)
        .collect();
    made.sort_unstable();
    assert_eq!(made, [0, 1, 2]);
    let (done, _) = asked(&program, |_| parts(u, &[0, 4]));
    let through: Vec<_> = done
        .iter()
        .map(|t| {
            let Texture::Sample { sampler, .. } = t else {
                panic!("{t:?}")
            };
            let binding = program.module.global_variables[*sampler].binding;
            binding.expect("a binding").binding - CLAMPED_SAMPLER_BINDING
        })
        .collect();
    assert_eq!(through, [0, 1, 2, 0, 1, 2]);
}

/// The bases of an indirect draw are read from its arguments in every function that reads one, by one function a base, with
/// other values in the helper block before them and other variables after it.
#[test]
fn every_functions_draw_bases_are_read_from_the_arguments() {
    let mut program = program(
        ShaderStage::Vertex,
        &[],
        "struct Helpers { base_vertex: i32, start_instance: u32, draw_number: u32 }
         @group(3) @binding(0) var<uniform> helpers: Helpers;
         @group(0) @binding(160) var<storage, read> after: array<u32>;
         fn one() -> f32 { return f32(helpers.base_vertex) + f32(helpers.start_instance); }
         fn two() -> f32 { return 2.0 * f32(helpers.start_instance); }
         fn three() -> f32 { return 4.0 * f32(helpers.base_vertex); }
         @vertex fn main() -> @builtin(position) vec4<f32> {
             return vec4<f32>(one(), two(), three(), f32(helpers.base_vertex) + f32(after[0]));
         }",
    );
    program.reflection.helpers = [
        (HelperValue::ViewportAdjust, 16),
        (HelperValue::DrawBase, 0),
    ]
    .map(|(value, offset)| HelperSlot { value, offset })
    .to_vec();
    let program = program.rewritten(&VariantKey {
        draw_base: DrawBaseSource::Arguments,
        ..Default::default()
    });
    let values: Vec<_> = program.reflection.helpers.iter().map(|h| h.value).collect();
    let want = [HelperValue::ViewportAdjust, HelperValue::DrawArguments];
    assert_eq!(values, want);
    let mut functions = program.functions();
    functions.sort_unstable();
    assert_eq!(
        functions,
        ["base_vertex", "one", "start_instance", "three", "two"]
    );
    // The arguments from word 1: the base vertex is word 3 and the first instance word 4.
    let mut machine = Machine::new(&program.module);
    machine.set("helpers", parts(u, &[1, 0, 6]));
    let below = (-7i32).cast_unsigned();
    machine.set("draw_arguments", parts(u, &[90, 91, 92, below, 94, 95]));
    machine.set("after", parts(u, &[5]));
    let out = program.outputs(machine.enter(Vec::new()));
    let want = vec4([87.0, 188.0, -28.0, -2.0]);
    assert_eq!(built(&out, POSITION), Some(&want));
}

/// Each read of a mapped view takes that view's own mapping, whichever place the view has among the key's, of several views
/// and of several reads of one: loads, gathers and reads of a depth.
#[test]
fn each_read_takes_its_own_views_mapping() {
    let key = VariantKey {
        swizzled: alloc::vec![
            (T, [C::G, C::B, C::A, C::R]),
            (LAYERED, [C::B, C::A, C::R, C::G]),
            (DEPTH, [C::Zero, C::One, C::R, C::R]),
            (90, [C::Zero; 4]),
        ],
        ..Default::default()
    };
    let deep = |place: &str| format!("vec4<f32>(textureLoad(depth, {place}), 0.0, 0.0, 1.0)");
    let depths = format!(
        "{} + 10.0 * {}",
        deep("vec2<i32>(3, 4), 0"),
        deep("vec2<i32>(5, 6), 0")
    );
    for called in [true, false] {
        for (value, want) in [
            (
                "100.0 * textureLoad(t, vec2<i32>(3, 4), 0) + textureLoad(layered, vec2<i32>(3, 4), 1, 0)",
                [207.0, 308.0, 405.0, 106.0],
            ),
            // Components 0, 1 and 2 of the view are 1, 2 and 3 of the texture.
            (
                "textureGather(0, t, s, v.xy) + 10.0 * textureGather(1, t, s, v.xy)
                 + 100.0 * textureGather(2, t, s, v.xy)",
                [321.0; 4],
            ),
            (&depths, [0.0, 11.0, 3.0, 3.0]),
        ] {
            let program = sampling(value, called, &[(T, S)]).rewritten(&key);
            let names = Machine::new(&program.module);
            let [t, depth] = ["t", "depth"].map(|name| names.named(name));
            let mut machine = program
                .machine(|v| panic!("{v:?}"))
                .textured(|asked| match asked {
                    Texture::Sample {
                        gather: Some(component),
                        ..
                    } => vec4([*component as u32 as f32; 4]),
                    Texture::Load {
                        image, coordinate, ..
                    } if *image == depth => f(if coordinate.words()[0] == 3 {
                        0.5
                    } else {
                        0.25
                    }),
                    Texture::Load { image, .. } if *image == t => vec4([1.0, 2.0, 3.0, 4.0]),
                    Texture::Load { .. } => vec4([5.0, 6.0, 7.0, 8.0]),
                    other => panic!("{other:?}"),
                });
            let end = machine.enter(program.arguments(|_| coordinate()));
            let out = program.outputs(end);
            assert_eq!(located(&out, 0), &vec4(want), "{value}, called {called}");
        }
    }
}

/// A read moved into a function keeps the place it named, one of whose parts is a constant and the other known as the
/// program runs, in either order.
#[test]
fn a_moved_read_keeps_a_place_of_mixed_parts() {
    let known = "i32(v.z * -4.0)";
    let value = format!(
        "textureLoad(t, vec2<i32>(1, {known}), 0) + textureLoad(t, vec2<i32>({known}, 2), 0)"
    );
    let program = sampling(&value, true, &[]).rewritten(&VariantKey {
        swizzled: alloc::vec![(T, [C::G, C::B, C::A, C::R])],
        ..Default::default()
    });
    let (done, out) = asked(&program, |v| panic!("{v:?}"));
    let places: Vec<_> = done
        .iter()
        .map(|t| match t {
            Texture::Load { coordinate, .. } => coordinate.words(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(places, [[1, 3], [3, 2]]);
    assert_eq!(out, vec4([0.4, 0.6, 0.8, 0.2]));
}

/// Each target the key names is written in its own format, whichever of the program's outputs it is and wherever the key
/// names it, and is reflected so.
#[test]
fn each_target_is_written_in_its_own_format() {
    let named = |target: u8, format: Format| TargetInShader {
        target,
        format,
        combine: false,
    };
    // The third is of the format its output has: nothing changes for it.
    let targets = [
        named(0, Format::Rgba32Uint),
        named(1, Format::Rg32Sint),
        named(2, Format::Rgba32Float),
    ];
    for order in [[0, 1, 2], [2, 1, 0], [1, 2, 0], [2, 0, 1]] {
        let mut program = pixel(
            "struct O { @location(2) c: vec4<f32>, @location(1) b: vec2<f32>, @location(0) a: vec4<f32> }
             @fragment fn main() -> O {
                 return O(vec4<f32>(3.0), vec2<f32>(-1.0, 2.0), vec4<f32>(0.5, 1.5, 2.5, 3.5));
             }",
        );
        program.reflection.outputs = (0..3u8)
            .map(|target| StageValue {
                semantic: "SV_Target".into(),
                semantic_index: target.into(),
                register: target.into(),
                mask: 0b1111,
                scalar: ScalarKind::Float,
                interpolation: Interpolation::Perspective,
                system: Some(SystemValue::Target(target)),
                location: target.into(),
                component: 0,
                stream: 0,
            })
            .collect();
        let program = program.rewritten(&VariantKey {
            targets_in_shader: order.map(|n: usize| targets[n]).to_vec(),
            ..Default::default()
        });
        let out = ended(&program, [0.0; 4]);
        let a = parts(|v: f32| u(v.to_bits()), &[0.5, 1.5, 2.5, 3.5]);
        let b = parts(|v: f32| i(v.to_bits().cast_signed()), &[-1.0, 2.0]);
        assert_eq!(located(&out, 0), &a, "{order:?}");
        assert_eq!(located(&out, 1), &b, "{order:?}");
        assert_eq!(located(&out, 2), &vec4([3.0; 4]), "{order:?}");
        let kinds: Vec<_> = program
            .reflection
            .outputs
            .iter()
            .map(|o| o.scalar)
            .collect();
        let want = [ScalarKind::Uint, ScalarKind::Sint, ScalarKind::Float];
        assert_eq!(kinds, want, "{order:?}");
    }
}

/// Of several textures, those stored as integers keep that kind whatever their views' formats say, and the one that is only
/// viewed takes its view's.
#[test]
fn each_stored_texture_keeps_the_kind_it_is_stored_in() {
    let program = sampling(
        "textureLoad(t, vec2<i32>(5, 6), 0) + textureLoad(layered, vec2<i32>(5, 6), 1, 0)
         + textureLoad(volume, vec3<i32>(5, 6, 7), 0)",
        true,
        &[],
    )
    .rewritten(&VariantKey {
        texel_formats: [T, LAYERED, VOLUME]
            .map(|slot| (slot, Format::Rgba32Sint))
            .to_vec(),
        decoded: alloc::vec![(T, Format::Rgba8Unorm), (VOLUME, Format::Rgba8Unorm)],
        ..Default::default()
    });
    let m = &program.module;
    let kinds = ["t", "layered", "volume"].map(|name| {
        let g = Machine::new(m).named(name);
        match m.types[m.global_variables[g].ty].inner {
            TypeInner::Image {
                class: ImageClass::Sampled { kind, .. },
                ..
            } => kind,
            ref other => panic!("{other:?}"),
        }
    });
    use naga::ScalarKind::{Sint, Uint};
    assert_eq!(kinds, [Uint, Sint, Uint]);
}

/// A texture viewed as integers is not sampled: whichever of several it is, and whichever function samples it.
#[test]
fn a_sample_of_any_viewed_texture_in_any_function_is_refused() {
    let load = "textureLoad(t, vec2<i32>(1, 2), 0)";
    let key = VariantKey {
        texel_formats: alloc::vec![(T, Format::Rgba32Uint), (LAYERED, Format::Rgba32Uint)],
        ..Default::default()
    };
    for sample in [
        "textureSample(t, s, v.xy)",
        "textureSample(layered, s, v.xy, 1)",
    ] {
        for place in 0..3 {
            let value = |n: usize| if n == place { sample } else { load };
            let text = format!(
                "{TEXTURES}
                 fn one(v: vec4<f32>) -> vec4<f32> {{ return {}; }}
                 fn two(v: vec4<f32>) -> vec4<f32> {{ return {}; }}
                 @fragment fn main(@location(0) v: vec4<f32>) -> @location(0) vec4<f32> {{
                     return one(v) + two(v) + {};
                 }}",
                value(0),
                value(1),
                value(2)
            );
            let refused = program(ShaderStage::Fragment, &[(T, S), (LAYERED, S)], &text);
            assert_eq!(
                refused.refused(&key),
                Some(ConvertError::Unsupported(crate::refusal::SAMPLED_VIEW_KIND)),
                "{sample} in {place}"
            );
        }
    }
}

/// `program` with its textures `names` arrays of multisampled ones, each load naming its sample's number as its layer too.
fn layered(mut program: Program, names: &[&str]) -> Program {
    let m = &mut program.module;
    let inner = TypeInner::Image {
        dim: naga::ImageDimension::D2,
        arrayed: true,
        class: ImageClass::Sampled {
            kind: naga::ScalarKind::Float,
            multi: true,
        },
    };
    let ty = m.types.insert(Type { name: None, inner }, Span::UNDEFINED);
    for (_, g) in m.global_variables.iter_mut() {
        if names.contains(&g.name.as_deref().expect("a name")) {
            g.ty = ty;
        }
    }
    for (_, e) in m.entry_points[0].function.expressions.iter_mut() {
        if let Expression::ImageLoad {
            array_index,
            sample,
            ..
        } = e
        {
            *array_index = *sample;
        }
    }
    program
}

/// Each of several multisampled arrays is split into its own layers, and each load reads the layer it names of its own
/// array, its samples being kept.
#[test]
fn each_multisampled_array_is_split_into_its_own_layers() {
    let first = SLOT_KINDS[SlotKind::Texture as usize].first_binding;
    let program = pixel(
        "@group(1) @binding(37) var b: texture_multisampled_2d<f32>;
         @group(1) @binding(41) var far: texture_2d<f32>;
         @group(1) @binding(35) var a: texture_multisampled_2d<f32>;
         @fragment fn main() -> @location(0) vec4<f32> {
             return 100.0 * textureLoad(a, vec2<i32>(1), 1) + textureLoad(b, vec2<i32>(1), 1)
                 + 0.0 * textureLoad(b, vec2<i32>(1), 2);
         }",
    );
    let program = layered(program, &["a", "b"]).rewritten(&VariantKey {
        texture_layers: alloc::vec![(5, 3), (3, 2)],
        ..Default::default()
    });
    let added: Vec<_> = program
        .reflection
        .bindings
        .iter()
        .filter_map(|b| Some((b.binding, b.added?)))
        .collect();
    let layer = |at: u32, slot: u32, layer: u32| (at, AddedBinding::TextureLayer(slot, layer));
    let past = first + 10;
    assert_eq!(
        added,
        [
            layer(past, 5, 1),
            layer(past + 1, 5, 2),
            layer(past + 2, 3, 1)
        ]
    );
    let globals = &program.module.global_variables;
    let mut machine = program.machine(|v| panic!("{v:?}")).textured(|t| match t {
        Texture::Load { image, .. } => {
            let binding = globals[*image].binding.expect("a binding").binding;
            vec4([(binding - first) as f32; 4])
        }
        other => panic!("{other:?}"),
    });
    let out = program.outputs(machine.enter(Vec::new()));
    // Layer 1 of a is the last added and layer 1 of b the first.
    assert_eq!(located(&out, 0), &vec4([1210.0; 4]));
}

/// A texture the program's reflection does not have is no slot of the API's: it is sampled and stored to as it is, whatever
/// the key asks of the slots.
#[test]
fn a_texture_that_is_no_slot_is_left_as_it_is() {
    let program = program(
        ShaderStage::Fragment,
        &[],
        "@group(2) @binding(35) var held: texture_2d<f32>;
         @group(1) @binding(18) var s: sampler;
         @group(2) @binding(160) var made: texture_storage_2d<rgba8unorm, write>;
         @fragment fn main(@location(0) v: vec4<f32>) -> @location(0) vec4<f32> {
             textureStore(made, vec2<i32>(1, 2), vec4<f32>(0.5, 0.25, 0.75, 1.0));
             return textureSample(held, s, v.xy);
         }",
    )
    .rewritten(&VariantKey {
        filter_in_shader: u128::MAX,
        storage_formats: (0..64).map(|slot| (slot, Format::A8Unorm)).collect(),
        texel_buffers: TexelBufferRoute::Storage,
        ..Default::default()
    });
    let (done, _) = asked(&program, |v| panic!("{v:?}"));
    let named = |name: &str| Machine::new(&program.module).named(name);
    let [
        Texture::Store { value, .. },
        Texture::Sample { image, sampler, .. },
    ] = &done[..]
    else {
        panic!("{done:?}")
    };
    assert_eq!(value, &vec4([0.5, 0.25, 0.75, 1.0]));
    assert_eq!((*image, *sampler), (named("held"), named("s")));
}

/// A sampler whose border the program applies filters each texture by the texture's own helper values: one that is no slot
/// has none, and is refused by name, first or second of those sampled.
#[test]
fn a_border_beside_a_texture_that_is_no_slot_is_refused() {
    let of = |first: &str, second: &str| {
        pixel(&format!(
            "@group(1) @binding(33) var own: texture_2d<f32>;
             @group(2) @binding(35) var held: texture_2d<f32>;
             @group(1) @binding(18) var s: sampler;
             @fragment fn main(@location(0) v: vec4<f32>) -> @location(0) vec4<f32> {{
                 return textureSample({first}, s, v.xy) + textureSample({second}, s, v.xy);
             }}"
        ))
        .refused(&VariantKey {
            border_in_shader: u16::MAX,
            ..Default::default()
        })
    };
    let refused = Some(ConvertError::Unsupported(crate::refusal::TEXTURE_ARGUMENT));
    assert_eq!(of("own", "own"), None);
    assert_eq!(of("own", "held"), refused);
    assert_eq!(of("held", "own"), refused);
}
