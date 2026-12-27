//! The variants' rewrites of programs written in WGSL, their results run on the CPU
//! ([`crate::evaluator`]) beside what each rewrite's rule gives, worked out here.

extern crate std;

use super::*;
use crate::evaluator::{End, Level, Machine, Texture, Value, b, f, i, parts, slope, u};
use wcontainers_gpu::reflect::SourceStage;

mod clamped;
mod combined;
mod constants;
mod diamonds;
mod early;
mod filtered;
mod outputs;
mod passed;
mod pulled;
mod refused;
mod several;
mod slots;
mod swizzled;
mod texels;

fn vec4(values: [f32; 4]) -> Value {
    parts(f, &values)
}

/// A stage's program in WGSL and what a front knows of it: each global of groups 0 and 1 is a
/// binding of the kind its number is in the range of, and `pairs` the texture and sampler slots it
/// samples with.
struct Program {
    module: Module,
    stage: ShaderStage,
    reflection: Reflection,
}

fn program(stage: ShaderStage, pairs: &[(u32, u32)], wgsl: &str) -> Program {
    let module = naga::front::wgsl::parse_str(wgsl).unwrap_or_else(|e| panic!("{e:?}"));
    let kinds = [
        SlotKind::Uniform,
        SlotKind::Sampler,
        SlotKind::Texture,
        SlotKind::Storage,
        SlotKind::Counter,
    ];
    let bindings = module
        .global_variables
        .iter()
        .filter_map(|(_, g)| g.binding)
        .filter(|rb| rb.group < 2)
        .map(|rb| {
            let kind = kinds
                .into_iter()
                .rfind(|&k| SLOT_KINDS[k as usize].first_binding <= rb.binding)
                .expect("a kind");
            ReflectedBinding {
                kind,
                space: 0,
                register: rb.binding - SLOT_KINDS[kind as usize].first_binding,
                count: 1,
                set: rb.group,
                binding: rb.binding,
                added: None,
                stride: 0,
            }
        })
        .collect();
    let (source, extras) = match stage {
        ShaderStage::Fragment => (
            SourceStage::Pixel,
            StageExtras::Pixel {
                early_tests: false,
                side_effects: true,
                discards: false,
                per_sample: false,
            },
        ),
        ShaderStage::Vertex => (SourceStage::Vertex, StageExtras::None),
        ShaderStage::Compute => (
            SourceStage::Compute,
            StageExtras::Compute {
                workgroup_size: [1; 3],
            },
        ),
    };
    Program {
        module,
        stage,
        reflection: Reflection {
            stage: source,
            inputs: Vec::new(),
            outputs: Vec::new(),
            bindings,
            helpers: Vec::new(),
            helper_size: 0,
            sampled_pairs: pairs.to_vec(),
            extras,
            slow_paths: Vec::new(),
        },
    }
}

fn valid(m: &Module) {
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(m)
    .unwrap_or_else(|e| panic!("{e:?}"));
}

/// The statements of `m`'s functions that emit no expression, which naga allows and its WGSL reader
/// makes.
fn emitting_nothing(m: &mut Module) -> usize {
    let mut count = 0;
    each_function(m, |f| {
        each_block(&mut f.body, &mut |block| {
            let nothing =
                |s: &&Statement| matches!(s, Statement::Emit(r) if r.clone().next().is_none());
            count += block.iter().filter(nothing).count();
        });
    });
    count
}

impl Program {
    /// The program rewritten for `variant`, which naga's validator takes. The rewrite makes no statement
    /// that emits nothing, but for the filter and combine libraries' functions and where naga's compaction
    /// drops what a statement emitted.
    fn rewritten(mut self, variant: &VariantKey) -> Program {
        let before = emitting_nothing(&mut self.module);
        apply(&mut self.module, self.stage, variant, &mut self.reflection)
            .unwrap_or_else(|e| panic!("{e}"));
        valid(&self.module);
        let kept = variant.constants_as_texture == 0;
        let filters = variant.filter_in_shader != 0 || variant.border_in_shader != 0;
        let combines = variant.targets_in_shader.iter().any(|t| t.combine);
        if !filters && !combines && variant.decoded.is_empty() && kept {
            let after = emitting_nothing(&mut self.module);
            assert!(after <= before, "{after} statements emit nothing");
        }
        // The helper block holds each value once, however many changes read it.
        let helpers = &self.reflection.helpers;
        for (k, h) in helpers.iter().enumerate() {
            assert!(
                helpers[..k].iter().all(|o| o.value != h.value),
                "{helpers:?}"
            );
        }
        self
    }

    /// The program with its first texture an array of multisampled ones, which WGSL cannot declare.
    fn arrayed_and_multisampled(mut self) -> Program {
        let m = &mut self.module;
        let g = m.global_variables.iter().next().expect("a texture").0;
        let inner = TypeInner::Image {
            dim: naga::ImageDimension::D2,
            arrayed: true,
            class: ImageClass::Sampled {
                kind: naga::ScalarKind::Float,
                multi: true,
            },
        };
        let ty = m.types.insert(Type { name: None, inner }, Span::UNDEFINED);
        m.global_variables[g].ty = ty;
        self
    }

    fn refused(mut self, variant: &VariantKey) -> Option<ConvertError> {
        let done = apply(&mut self.module, self.stage, variant, &mut self.reflection);
        done.err()
    }

    /// A machine whose helper block holds what `of` gives each of its values, in their order.
    fn machine(&self, of: impl Fn(HelperValue) -> Value) -> Machine<'_> {
        let mut machine = Machine::new(&self.module);
        let helpers: Vec<Value> = self
            .reflection
            .helpers
            .iter()
            .map(|h| of(h.value))
            .collect();
        if !helpers.is_empty() {
            machine.set(crate::build::HELPERS, Value::Parts(helpers));
        }
        machine
    }

    /// The entry point's arguments, each what `of` gives its binding.
    fn arguments(&self, of: impl Fn(&Binding) -> Value) -> Vec<Value> {
        let entry = &self.module.entry_points[0].function;
        let bound = |ty: Handle<Type>, binding: &Option<Binding>| match (
            binding,
            &self.module.types[ty].inner,
        ) {
            (Some(binding), _) => of(binding),
            (None, TypeInner::Struct { members, .. }) => Value::Parts(
                members
                    .iter()
                    .map(|m| of(m.binding.as_ref().expect("a bound member")))
                    .collect(),
            ),
            other => panic!("{other:?}"),
        };
        entry
            .arguments
            .iter()
            .map(|a| bound(a.ty, &a.binding))
            .collect()
    }

    /// The outputs the entry point ended with, each with its binding.
    fn outputs(&self, end: End) -> Vec<(Binding, Value)> {
        let End::Returned(Some(value)) = end else {
            panic!("{end:?} is no output")
        };
        let result = self.module.entry_points[0].function.result.as_ref();
        let result = result.expect("a result");
        match (&result.binding, &self.module.types[result.ty].inner) {
            (Some(binding), _) => alloc::vec![(binding.clone(), value)],
            (None, TypeInner::Struct { members, .. }) => members
                .iter()
                .zip(value.list())
                .map(|(m, v)| (m.binding.clone().expect("a bound output"), v.clone()))
                .collect(),
            other => panic!("{other:?}"),
        }
    }

    /// The name of every function but the entry point.
    fn functions(&self) -> Vec<&str> {
        self.module
            .functions
            .iter()
            .map(|(_, f)| f.name.as_deref().expect("a name"))
            .collect()
    }
}

/// The value among `outputs` at location `at`.
fn located(outputs: &[(Binding, Value)], at: u32) -> &Value {
    let found = outputs
        .iter()
        .find(|(b, _)| matches!(b, Binding::Location { location, .. } if *location == at));
    &found
        .unwrap_or_else(|| panic!("nothing at location {at}: {outputs:?}"))
        .1
}

/// The variable of the texture of slot `slot`.
fn bound_texture(program: &Program, slot: u32) -> Handle<GlobalVariable> {
    let binding = SLOT_KINDS[SlotKind::Texture as usize].first_binding + slot;
    let mut globals = program.module.global_variables.iter();
    let found = globals.find(|(_, g)| {
        let own = g.binding.as_ref();
        own.is_some_and(|b| b.group == 1 && b.binding == binding)
    });
    found.expect("a texture of the slot").0
}

fn built(outputs: &[(Binding, Value)], which: BuiltIn) -> Option<&Value> {
    let mut found = outputs
        .iter()
        .filter(|(b, _)| *b == Binding::BuiltIn(which));
    found.next().map(|(_, v)| v)
}

const POSITION: BuiltIn = BuiltIn::Position { invariant: false };

fn flags(flags: VariantFlags) -> VariantKey {
    VariantKey {
        flags,
        ..Default::default()
    }
}

/// Each change of the last vertex stage's position, alone and together: the viewport adjustment scales
/// clip x and y and moves them by its offsets times w, the depth clamp keeps z within 0 and w and
/// passes the z it had, a swapped depth range turns z into w - z, and the clip depth rewrite the z made
/// so far into 2z - w.
#[test]
fn each_position_rewrite_does_its_own_part() {
    use VariantFlags as V;
    let p = [0.5, -0.25, 3.0, 4.0];
    let past = [0.5, -0.25, 6.0, 4.0];
    let before = [0.5, -0.25, -1.0, 4.0];
    let adjusted = [0.5 * 2.0 + 5.0 * 4.0, -0.25 * 3.0 + 7.0 * 4.0, 3.0, 4.0];
    for (on, p, want) in [
        (V::VIEWPORT_ADJUST, p, adjusted),
        (V::VIEWPORT_DEPTH_FLIP, p, [0.5, -0.25, 1.0, 4.0]),
        (V::CLIP_DEPTH_REWRITE, p, [0.5, -0.25, 2.0, 4.0]),
        (
            V::VIEWPORT_DEPTH_FLIP | V::CLIP_DEPTH_REWRITE,
            p,
            [0.5, -0.25, -2.0, 4.0],
        ),
        (V::DEPTH_CLAMP, p, p),
        (V::DEPTH_CLAMP, past, [0.5, -0.25, 4.0, 4.0]),
        (V::DEPTH_CLAMP, before, [0.5, -0.25, 0.0, 4.0]),
        (
            V::DEPTH_CLAMP | V::VIEWPORT_DEPTH_FLIP | V::VIEWPORT_ADJUST,
            before,
            [adjusted[0], adjusted[1], 4.0, 4.0],
        ),
    ] {
        let program = program(
            ShaderStage::Vertex,
            &[],
            "@vertex fn main(@location(0) p: vec4<f32>) -> @builtin(position) vec4<f32> { return p; }",
        )
        .rewritten(&VariantKey {
            linked: LinkedValues {
                location: 3,
                clip_distances: 0,
            },
            ..flags(on)
        });
        let mut machine = program.machine(|value| match value {
            HelperValue::ViewportAdjust => vec4([2.0, 3.0, 5.0, 7.0]),
            other => panic!("{other:?}"),
        });
        let end = machine.enter(program.arguments(|_| vec4(p)));
        let out = program.outputs(end);
        assert_eq!(built(&out, POSITION), Some(&vec4(want)), "{on:?} of {p:?}");
        if on.contains(V::DEPTH_CLAMP) {
            assert_eq!(located(&out, 3), &vec4([p[2], 0.0, 0.0, 0.0]), "{on:?}");
        } else {
            assert_eq!(out.len(), 1, "{on:?}");
        }
    }
}

/// A pixel program under the depth clamp reads the unclamped clip z just after the clip distances,
/// four values a location, and writes the depth it makes: z over w (times the position's w, which is
/// one over it) mapped to the viewport's range and kept inside it. A negative clip distance discards
/// the pixel.
#[test]
fn the_unclamped_depth_follows_the_clip_distances() {
    let [near, far] = [0.25, 0.75];
    for distances in 0..=7u8 {
        let on = VariantFlags::DEPTH_CLAMP | VariantFlags::CLIP_DISTANCE;
        let program = program(
            ShaderStage::Fragment,
            &[],
            "@fragment fn main(@location(0) c: vec4<f32>) -> @location(0) vec4<f32> { return c; }",
        )
        .rewritten(&VariantKey {
            samples: 1,
            linked: LinkedValues {
                location: 5,
                clip_distances: distances,
            },
            ..flags(on)
        });
        let ran = |z: f32, outside: Option<u8>| {
            // The clip distances, then z, then values nothing reads.
            let mut values: Vec<f32> = (0..distances)
                .map(|k| if outside == Some(k) { -0.5 } else { 0.5 })
                .collect();
            values.push(z);
            values.resize(8, 77.0);
            let mut machine = program.machine(|value| match value {
                HelperValue::DepthRange => parts(f, &[near, far]),
                other => panic!("{other:?}"),
            });
            machine.enter(program.arguments(|binding| match binding {
                Binding::Location { location: 0, .. } => vec4([0.1; 4]),
                Binding::Location { location, .. } => {
                    parts(f, &values[4 * (*location as usize - 5)..][..4])
                }
                Binding::BuiltIn(BuiltIn::Position { .. }) => vec4([10.5, 20.5, 0.0, 0.5]),
                other => panic!("{other:?}"),
            }))
        };
        for (z, want) in [(1.0, 0.5), (1.5, 0.625), (4.0, 0.75), (-1.0, 0.25)] {
            let out = program.outputs(ran(z, None));
            assert_eq!(
                built(&out, BuiltIn::FragDepth),
                Some(&f(want)),
                "{distances} distances, z {z}"
            );
            assert_eq!(located(&out, 0), &vec4([0.1; 4]));
        }
        for k in 0..distances {
            assert_eq!(
                ran(1.0, Some(k)),
                End::Killed,
                "distance {k} of {distances}"
            );
        }
    }
}

/// A pixel program reading its cull distances takes them from the locations the vertex program passes
/// them in, four a location, however many there are.
#[test]
fn cull_distances_are_read_four_a_location() {
    let held = [0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5];
    for n in 1..=8usize {
        // WGSL has no cull distances: a program taking an array of them, made from one taking a
        // private array.
        let mut program = program(
            ShaderStage::Fragment,
            &[],
            &format!(
                "var<private> c: array<f32, {n}>;
                 @fragment fn main(@location(0) v: vec4<f32>) -> @location(0) vec4<f32> {{
                     return vec4<f32>(c[0], c[{}], v.x, 0.0);
                 }}",
                n - 1
            ),
        );
        let m = &mut program.module;
        let distances = m.global_variables.iter().next().expect("the array").0;
        let ty = m.global_variables[distances].ty;
        let entry = &mut m.entry_points[0].function;
        entry.arguments.push(FunctionArgument {
            name: None,
            ty,
            binding: Some(Binding::BuiltIn(BuiltIn::CullDistance)),
        });
        let mut body = Block::new();
        let value = push(entry, &mut body, Expression::FunctionArgument(1));
        let pointer = push(entry, &mut body, Expression::GlobalVariable(distances));
        body.push(Statement::Store { pointer, value }, Span::UNDEFINED);
        entry.body.splice(0..0, body);
        let program = program.rewritten(&VariantKey {
            linked: LinkedValues {
                location: 5,
                clip_distances: 0,
            },
            ..flags(VariantFlags::CULL_DISTANCE_LINKED)
        });
        let mut passed = [77.0; 8];
        passed[..n].copy_from_slice(&held[..n]);
        let end = program
            .machine(|v| panic!("{v:?}"))
            .enter(program.arguments(|binding| match binding {
                Binding::Location { location: 0, .. } => vec4([9.0; 4]),
                Binding::Location { location, .. } => {
                    parts(f, &passed[4 * (*location as usize - 5)..][..4])
                }
                other => panic!("{other:?}"),
            }));
        let out = program.outputs(end);
        assert_eq!(
            located(&out, 0),
            &vec4([held[0], held[n - 1], 9.0, 0.0]),
            "{n}"
        );
    }
}

/// Direct3D's standard places of four samples in the pixel, from its centre (`D3D11.3 functional
/// specification`, 19.2.4.1, in sixteenths: (-2, -6), (6, -2), (-6, 2), (2, 6)).
const SAMPLES: [[f32; 2]; 4] = [
    [-0.125, -0.375],
    [0.375, -0.125],
    [-0.375, 0.125],
    [0.125, 0.375],
];

/// With four samples, clip distances clear from the coverage each sample at whose place one of them is
/// negative, and discard the pixel where that leaves none: planes through the pixel at angles that part
/// the samples in every way, each interpolated with perspective (divided by a w that differs over the
/// screen), one and two at a time.
#[test]
fn clip_distances_clear_the_samples_outside_them() {
    let program = |distances: u8| {
        program(
            ShaderStage::Fragment,
            &[],
            "@fragment fn main(@location(0) c: vec4<f32>) -> @location(0) vec4<f32> { return c; }",
        )
        .rewritten(&VariantKey {
            samples: 4,
            linked: LinkedValues {
                location: 1,
                clip_distances: distances,
            },
            ..flags(VariantFlags::CLIP_DISTANCE)
        })
    };
    // Over w, a distance is `c + a x + b y` from the centre.
    let planes = [
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
        [0.25, 1.0, 0.0],
        [-0.25, 1.0, 0.0],
        [-0.25, 0.0, -1.0],
        [-0.25, 0.0, 1.0],
        [0.25, 0.0, 1.0],
        [0.5, 0.25, 0.25],
        [-0.5, 0.25, 0.25],
        [0.0, 1.0, 3.5],
    ];
    let at = |[c, a, b]: [f32; 3], [x, y]: [f32; 2]| c + a * x + b * y;
    let kept = |planes: &[[f32; 3]]| {
        (0..4u32)
            .filter(|&s| planes.iter().all(|&p| at(p, SAMPLES[s as usize]) >= 0.0))
            .fold(0, |mask, s| mask | 1 << s)
    };
    let lanes = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    let ran = |program: &Program, planes: &[[f32; 3]]| {
        // One over w, as the position's fourth component gives it; powers of two, so that the
        // products are exact.
        let inverse = [0.5, 0.25, 1.0];
        let passed = |p: [f32; 3]| slope(core::array::from_fn(|n| at(p, lanes[n]) / inverse[n]));
        let mut values: Vec<Value> = planes.iter().map(|&p| passed(p)).collect();
        values.resize(4, f(-7.0));
        program
            .machine(|v| panic!("{v:?}"))
            .enter(program.arguments(|binding| match binding {
                Binding::Location { location: 0, .. } => vec4([0.1; 4]),
                Binding::Location { location: 1, .. } => Value::Parts(values.clone()),
                Binding::BuiltIn(BuiltIn::Position { .. }) => Value::Parts(alloc::vec![
                    slope([10.5, 11.5, 10.5]),
                    slope([20.5, 20.5, 21.5]),
                    f(0.0),
                    slope(inverse),
                ]),
                other => panic!("{other:?}"),
            }))
    };
    let (one, two) = (program(1), program(2));
    let mut masks = Vec::new();
    for (k, &first) in planes.iter().enumerate() {
        for (program, planes) in [(&one, &[first][..]), (&two, &[first, planes[(k + 3) % 12]])] {
            let want = kept(planes);
            masks.push(want);
            let end = ran(program, planes);
            if want == 0 {
                assert_eq!(end, End::Killed, "{planes:?}");
                continue;
            }
            let out = program.outputs(end);
            let mask = built(&out, BuiltIn::SampleMask).expect("a sample mask");
            assert_eq!(mask.bits(), want, "{planes:?}");
        }
    }
    for s in 0..4 {
        assert!(
            masks.iter().any(|m| m & 1 << s == 0),
            "sample {s} is cleared"
        );
        assert!(masks.iter().any(|m| m & 1 << s != 0), "sample {s} is kept");
    }
}

/// Target 0's alpha under line coverage is multiplied by the area of the pixel-sized box at the pixel
/// that a line one pixel wide covers, worked out here from the distances to the line's axis and along
/// it; the helper's rectangle reaches as far as that area is not zero.
#[test]
fn line_coverage_is_the_area_of_the_line_in_the_pixels_box() {
    let program = program(
        ShaderStage::Fragment,
        &[],
        "@fragment fn main(@location(0) c: vec4<f32>) -> @location(0) vec4<f32> { return c; }",
    )
    .rewritten(&VariantKey {
        linked: LinkedValues {
            location: 1,
            clip_distances: 0,
        },
        ..flags(VariantFlags::LINE_COVERAGE)
    });
    let overlap = |[a, b]: [f32; 2], [c, d]: [f32; 2]| (b.min(d) - a.max(c)).max(0.0);
    let ran = |across: f32, along: f32, length: f32| {
        let end = program
            .machine(|v| panic!("{v:?}"))
            .enter(program.arguments(|binding| match binding {
                Binding::Location { location: 0, .. } => vec4([0.25, 0.5, 0.75, 0.5]),
                _ => vec4([across, along, length, 77.0]),
            }));
        let out = located(&program.outputs(end), 0).floats();
        assert_eq!(out[..3], [0.25, 0.5, 0.75]);
        out[3] / 0.5
    };
    for length in [0.25, 1.0, 8.0] {
        for across in [-1.25, -0.75, -0.5, -0.125, 0.0, 0.25, 0.5, 0.875, 1.0, 2.0] {
            for along in [
                -0.75, -0.5, -0.25, 0.0, 0.125, 0.5, 1.0, 4.0, 7.75, 8.25, 9.0,
            ] {
                let want = overlap([across - 0.5, across + 0.5], [-0.5, 0.5])
                    * overlap([along - 0.5, along + 0.5], [0.0, length]);
                let got = ran(across, along, length);
                assert_eq!(got, want, "{across} across, {along} of {length}");
            }
        }
    }
    let less = 1.0 / 64.0;
    assert_eq!(ran(LINE_REACH_ACROSS, 4.0, 8.0), 0.0);
    assert!(ran(LINE_REACH_ACROSS - less, 4.0, 8.0) > 0.0);
    assert_eq!(ran(0.0, -LINE_REACH_ALONG, 8.0), 0.0);
    assert!(ran(0.0, less - LINE_REACH_ALONG, 8.0) > 0.0);
    assert_eq!(ran(0.0, 8.0 + LINE_REACH_ALONG, 8.0), 0.0);
    assert!(ran(0.0, 8.0 + LINE_REACH_ALONG - less, 8.0) > 0.0);
}

/// Dual-source blending takes targets 0 and 1 as its two sources at location 0, drops the targets past
/// them, and keeps the depth.
#[test]
fn dual_source_blending_keeps_two_sources_and_the_depth() {
    let program = program(
        ShaderStage::Fragment,
        &[],
        "struct O {
             @location(2) third: vec4<f32>,
             @location(1) second: vec4<f32>,
             @builtin(frag_depth) depth: f32,
             @location(0) first: vec4<f32>,
         }
         @fragment fn main(@location(0) c: vec4<f32>) -> O {
             return O(c + 3.0, c + 2.0, 0.5, c + 1.0);
         }",
    )
    .rewritten(&flags(VariantFlags::DUAL_SOURCE));
    let end = program
        .machine(|v| panic!("{v:?}"))
        .enter(program.arguments(|_| vec4([0.0; 4])));
    let out: Vec<_> = program
        .outputs(end)
        .into_iter()
        .map(|(binding, value)| match binding {
            Binding::Location {
                location,
                blend_src,
                ..
            } => (Some((location, blend_src)), value),
            Binding::BuiltIn(BuiltIn::FragDepth) => (None, value),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        out,
        [
            (Some((0, Some(1))), vec4([2.0; 4])),
            (None, f(0.5)),
            (Some((0, Some(0))), vec4([1.0; 4])),
        ]
    );
}

/// The counting program writes nothing to storage: its stores, atomics and texture stores are gone, in
/// every kind of block, an atomic's result being the value it finds; its own variables still take their
/// stores.
#[test]
fn the_counting_program_leaves_storage_as_it_is() {
    let program = program(
        ShaderStage::Fragment,
        &[],
        "@group(1) @binding(160) var<storage, read_write> words: array<u32>;
         @group(1) @binding(161) var<storage, read_write> counts: array<atomic<u32>>;
         @group(1) @binding(162) var image: texture_storage_2d<rgba8unorm, write>;
         var<private> kept: u32;
         @fragment fn main(@location(0) c: vec4<f32>) -> @location(0) vec4<f32> {
             words[1] = 9u;
             atomicAdd(&counts[0], 5u);
             let old = atomicOr(&counts[1], 64u);
             textureStore(image, vec2<i32>(1, 2), c);
             switch old { case 20u: { words[0] = 5u; } default: { words[0] = 6u; } }
             if c.x < 1.0 { words[0] = 7u; } else { words[0] = 8u; }
             for (var k = 0; k < 2; k++) { words[2] = 9u; { words[2] = 10u; } }
             loop { continuing { words[2] = 11u; break if true; } }
             kept = old + words[1];
             return c;
         }",
    )
    .rewritten(&flags(VariantFlags::COUNTING));
    let mut machine = program.machine(|v| panic!("{v:?}"));
    machine.set("words", parts(u, &[1, 2, 3]));
    machine.set("counts", parts(u, &[10, 20]));
    let end = machine.enter(program.arguments(|_| vec4([0.1, 0.2, 0.3, 0.75])));
    assert_eq!(machine.global("words"), &parts(u, &[1, 2, 3]));
    assert_eq!(machine.global("counts"), &parts(u, &[10, 20]));
    assert_eq!(machine.global("kept"), &u(22));
    assert_eq!(machine.textures, []);
    let out = program.outputs(end);
    assert_eq!(located(&out, 0), &vec4([1.0, 1.0, 1.0, 0.75]));
    assert_eq!(out.len(), 1);
}

/// Bases read from an indirect draw's arguments: the base vertex is word 2 past the arguments' offset
/// and the first instance word 3, each one word on for an indexed draw (Direct3D's
/// `D3D11_DRAW_INSTANCED_INDIRECT_ARGS` and `D3D11_DRAW_INDEXED_INSTANCED_INDIRECT_ARGS`), read by
/// functions named for them; the draw's number stays in the helper block.
#[test]
fn draw_bases_are_read_from_the_draws_arguments() {
    let mut program = program(
        ShaderStage::Vertex,
        &[],
        "struct Helpers { base_vertex: i32, start_instance: u32, draw_number: u32 }
         @group(3) @binding(0) var<uniform> helpers: Helpers;
         @vertex fn main() -> @builtin(position) vec4<f32> {
             return vec4<f32>(f32(helpers.base_vertex), f32(helpers.start_instance),
                              f32(helpers.draw_number), 1.0);
         }",
    );
    program.reflection.helpers.push(HelperSlot {
        value: HelperValue::DrawBase,
        offset: 0,
    });
    let program = program.rewritten(&VariantKey {
        draw_base: DrawBaseSource::Arguments,
        ..Default::default()
    });
    assert_eq!(program.functions(), ["base_vertex", "start_instance"]);
    // The arguments from word 1: the base vertex is signed.
    let below = (-7i32).cast_unsigned();
    for (indexed, words, want) in [
        (0, [90, 91, 92, below, 94, 95], [-7.0, 94.0]),
        (1, [90, 91, 92, 93, below, 95], [-7.0, 95.0]),
    ] {
        let mut machine = Machine::new(&program.module);
        machine.set("helpers", parts(u, &[1, indexed, 6]));
        machine.set("draw_arguments", parts(u, &words));
        let out = program.outputs(machine.enter(Vec::new()));
        assert_eq!(
            built(&out, POSITION),
            Some(&vec4([want[0], want[1], 6.0, 1.0])),
            "{indexed}"
        );
    }
}

/// Texture slots 3 (2D), 4 (2D array), 5 (3D), 6 (cube), 7 and 8 (depth), 20 and 21 (multisampled), and
/// samplers 2, 9 and 10.
const TEXTURES: &str = "
    @group(1) @binding(35) var t: texture_2d<f32>;
    @group(1) @binding(36) var layered: texture_2d_array<f32>;
    @group(1) @binding(37) var volume: texture_3d<f32>;
    @group(1) @binding(38) var cube: texture_cube<f32>;
    @group(1) @binding(39) var depth: texture_depth_2d;
    @group(1) @binding(40) var depths: texture_depth_2d_array;
    @group(1) @binding(52) var several: texture_multisampled_2d<f32>;
    @group(1) @binding(53) var few: texture_multisampled_2d<f32>;
    @group(1) @binding(18) var s: sampler;
    @group(1) @binding(25) var other: sampler;
    @group(1) @binding(26) var compared: sampler_comparison;
";

/// The sampler and texture slots of [`TEXTURES`].
const S: u32 = 2;
const OTHER: u32 = 9;
const T: u32 = 3;
const LAYERED: u32 = 4;
const VOLUME: u32 = 5;
const CUBE: u32 = 6;
const DEPTH: u32 = 7;
const DEPTHS: u32 = 8;

/// A pixel program of [`TEXTURES`] giving `value`, an expression of its coordinate `v`, taken in a
/// function the entry point calls or in the entry point itself.
fn sampling(value: &str, called: bool, pairs: &[(u32, u32)]) -> Program {
    let entry = "@fragment fn main(@location(0) v: vec4<f32>) -> @location(0) vec4<f32> { return";
    let body = match called {
        true => format!(
            "fn taken(v: vec4<f32>) -> vec4<f32> {{ return {value}; }} {entry} taken(v); }}"
        ),
        false => format!("{entry} {value}; }}"),
    };
    program(ShaderStage::Fragment, pairs, &format!("{TEXTURES} {body}"))
}

/// The coordinate the programs below take, with its lanes: a step of (1/4, 1/8, 1/2, 0) to the right
/// and of (-1/8, 1/2, 0, 0) down.
fn coordinate() -> Value {
    Value::Parts(alloc::vec![
        slope([-0.25, 0.0, -0.375]),
        slope([0.5, 0.625, 1.0]),
        slope([-0.75, -0.25, -0.75]),
        f(1.0),
    ])
}

/// `count` components of a value.
fn first(value: &Value, count: usize) -> Value {
    Value::Parts(value.list()[..count].to_vec())
}

/// What `program`, run at [`coordinate`], asks of its textures, each sample giving `(0.1, 0.2, 0.3,
/// 0.4)`, and its output.
fn asked(program: &Program, helpers: impl Fn(HelperValue) -> Value) -> (Vec<Texture>, Value) {
    let mut machine = program
        .machine(helpers)
        .textured(|_| vec4([0.1, 0.2, 0.3, 0.4]));
    let end = machine.enter(program.arguments(|_| coordinate()));
    let out = located(&program.outputs(end), 0).clone();
    (machine.textures, out)
}

/// A sampler's level-of-detail bias from the helper block is added to the level each sample through it
/// names: an implicit level becomes that bias, a bias or a level grows by it, and gradients are scaled
/// by two to it; the coordinate, the layer and the sampler stay, a sample through another sampler takes
/// that one's bias or none, and so does a sample taken in the entry point itself.
#[test]
fn a_samplers_bias_is_added_to_every_kind_of_level() {
    let bias = |sampler: u32| if sampler == S { 1.0 } else { -2.0 };
    let xy = first(&coordinate(), 2);
    let gradients = |by: f32| {
        Level::Gradient(
            parts(f, &[0.5 * by, 0.25 * by]),
            parts(f, &[-0.125 * by, 1.5 * by]),
        )
    };
    let named = "vec2<f32>(0.5, 0.25), vec2<f32>(-0.125, 1.5)";
    for called in [true, false] {
        for (rest, plain) in [
            ("textureSample(@)", None),
            ("textureSampleBias(@, 0.5)", Some(0.5)),
            ("textureSampleLevel(@, 3.0)", Some(3.0)),
            ("textureSampleGrad(@, #)", None),
        ] {
            let level = |by: Option<f32>| match (rest, plain, by) {
                ("textureSampleGrad(@, #)", ..) => gradients(by.unwrap_or(0.0).exp2()),
                ("textureSample(@)", _, None) => Level::Auto,
                ("textureSample(@)", _, Some(by)) => Level::Bias(f(by)),
                ("textureSampleBias(@, 0.5)", Some(v), by) => Level::Bias(f(v + by.unwrap_or(0.0))),
                (_, v, by) => Level::Exact(f(v.expect("a level") + by.unwrap_or(0.0))),
            };
            for (texture, slot, layer, sampler, number) in [
                ("t", T, None, "s", S),
                ("layered", LAYERED, Some(6), "s", S),
                ("t", T, None, "other", OTHER),
                ("layered", LAYERED, Some(6), "other", OTHER),
            ] {
                let layered = if layer.is_some() { ", 6" } else { "" };
                let value = rest
                    .replace('@', &format!("{texture}, {sampler}, v.xy{layered}"))
                    .replace('#', named);
                let one = |biased: u16| {
                    sampling(&value, called, &[(slot, number)]).rewritten(&VariantKey {
                        lod_bias: biased,
                        ..Default::default()
                    })
                };
                for (biased, by) in [
                    (1 << S | 1 << OTHER, Some(bias(number))),
                    (1 << number, Some(bias(number))),
                    (1 << (S + OTHER - number), None),
                ] {
                    let program = one(biased);
                    let (done, out) = asked(&program, |value| match value {
                        HelperValue::LodBias { sampler } => f(bias(sampler)),
                        other => panic!("{other:?}"),
                    });
                    let machine = Machine::new(&program.module);
                    assert_eq!(
                        done,
                        [Texture::Sample {
                            image: machine.named(texture),
                            sampler: machine.named(sampler),
                            gather: None,
                            coordinate: xy.clone(),
                            layer: layer.map(i),
                            offset: None,
                            level: level(by),
                            compared: None,
                        }],
                        "{value}, samplers {biased:b}"
                    );
                    assert_eq!(out, vec4([0.1, 0.2, 0.3, 0.4]));
                    if by.is_some() && !called {
                        assert_eq!(program.functions(), [format!("sample_{number}")]);
                    }
                }
            }
        }
    }
}

/// Two samples through two samplers each take their own sampler's bias, and a bias is refused by name
/// on a depth texture's level alone: on a comparison too, but not on a colour texture's level.
#[test]
fn each_sampler_has_its_own_bias_and_depth_levels_none() {
    let program = sampling(
        "textureSample(t, s, v.xy) + textureSample(t, other, v.xy)",
        true,
        &[(T, S), (T, OTHER)],
    )
    .rewritten(&VariantKey {
        lod_bias: 1 << S | 1 << OTHER,
        ..Default::default()
    });
    let (done, _) = asked(&program, |value| match value {
        HelperValue::LodBias { sampler } => f(sampler as f32),
        other => panic!("{other:?}"),
    });
    let levels: Vec<_> = done
        .iter()
        .map(|t| match t {
            Texture::Sample { level, .. } => level.clone(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(levels, [Level::Bias(f(2.0)), Level::Bias(f(9.0))]);
    let key = VariantKey {
        lod_bias: 1 << S | 1 << 10,
        ..Default::default()
    };
    let refused = |value: &str| sampling(value, true, &[(DEPTH, S)]).refused(&key);
    assert_eq!(
        refused("vec4<f32>(textureSampleLevel(depth, s, v.xy, 1))"),
        Some(ConvertError::Unsupported(
            crate::refusal::LOD_BIAS_ON_DEPTH_LEVEL
        ))
    );
    assert_eq!(
        refused("vec4<f32>(textureSampleCompare(depth, compared, v.xy, 0.5))"),
        Some(ConvertError::Unsupported(
            crate::refusal::LOD_BIAS_ON_COMPARISON
        ))
    );
    assert_eq!(refused("vec4<f32>(textureSample(depth, s, v.xy))"), None);
}

/// Mirror-once addressing in the program takes the absolute value of each component whose own address
/// mode is mirror-once (the state's words 3, 4 and 5), and keeps the footprint of the coordinate as it
/// was: an implicit level becomes its derivatives, scaled by two to a bias, and a level named stays.
#[test]
fn mirror_once_folds_the_axes_that_ask_for_it() {
    let whole = coordinate();
    let modes = [
        [4, 2, 0],
        [2, 4, 0],
        [0, 1, 4],
        [4, 4, 4],
        [0, 1, 2],
        [3, 4, 4],
    ];
    let slopes = |count: usize, by: f32| {
        Level::Gradient(
            parts(f, &[0.25 * by, 0.125 * by, 0.5 * by][..count]),
            parts(f, &[-0.125 * by, 0.5 * by, 0.0][..count]),
        )
    };
    for (value, slot, count, level) in [
        ("textureSample(t, s, v.xy)", T, 2, slopes(2, 1.0)),
        ("textureSampleBias(t, s, v.xy, 2.0)", T, 2, slopes(2, 4.0)),
        (
            "textureSampleLevel(t, s, v.xy, 3.0)",
            T,
            2,
            Level::Exact(f(3.0)),
        ),
        (
            "textureSampleGrad(t, s, v.xy, vec2<f32>(0.5, 0.25), vec2<f32>(-0.125, 1.5))",
            T,
            2,
            Level::Gradient(parts(f, &[0.5, 0.25]), parts(f, &[-0.125, 1.5])),
        ),
        ("textureSample(volume, s, v.xyz)", VOLUME, 3, slopes(3, 1.0)),
    ] {
        let program = sampling(value, true, &[(slot, S)]).rewritten(&VariantKey {
            mirror_once_in_shader: 1 << S,
            ..Default::default()
        });
        for modes in modes {
            let [x, y, z] = modes;
            // The words beside the modes hold mirror-once's code too, which no axis may read.
            let state = Value::Parts(alloc::vec![
                parts(u, &[4, 4, 4, x]),
                parts(u, &[y, z, 4, 4]),
                parts(u, &[4; 4]),
            ]);
            let (done, _) = asked(&program, |value| match value {
                HelperValue::SamplerState { sampler: S } => state.clone(),
                other => panic!("{other:?}"),
            });
            let [
                Texture::Sample {
                    coordinate,
                    level: taken,
                    ..
                },
            ] = &done[..]
            else {
                panic!("{done:?}")
            };
            let want: Vec<f32> = first(&whole, count)
                .floats()
                .into_iter()
                .zip(modes)
                .map(|(c, mode)| if mode == 4 { c.abs() } else { c })
                .collect();
            assert_eq!(coordinate.floats(), want, "{value} {modes:?}");
            assert_eq!(taken, &level, "{value} {modes:?}");
        }
    }
}

/// A cube's coordinate is a direction, which no address mode changes, and its implicit level stays.
#[test]
fn a_cubes_coordinate_is_not_mirrored() {
    let program =
        sampling("textureSample(cube, s, v.xyz)", true, &[(CUBE, S)]).rewritten(&VariantKey {
            mirror_once_in_shader: 1 << S,
            ..Default::default()
        });
    let state = Value::Parts(alloc::vec![parts(u, &[4; 4]); 3]);
    let (done, _) = asked(&program, |_| state.clone());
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
    assert_eq!((c, level), (&first(&coordinate(), 3), &Level::Auto));
}

/// Loads of the textures under a minimum level-of-detail clamp, and only those, read zero where the
/// clamp is past the view's last level or its whole part past the level read (Direct3D's result
/// outside the resource).
#[test]
fn a_clamped_texture_loads_zero_below_its_clamp() {
    for (clamped, slot) in [(1u128 << T, T), (1 << LAYERED, LAYERED), (1 << 1, T)] {
        for level in 0..4 {
            let (name, layer) = match slot {
                T => ("t", ""),
                _ => ("layered", ", 2"),
            };
            let value = format!("textureLoad({name}, vec2<i32>(5, 6){layer}, {level})");
            let program = sampling(&value, true, &[]).rewritten(&VariantKey {
                min_lod_clamped: clamped,
                ..Default::default()
            });
            if clamped >> slot & 1 != 0 {
                assert!(program.functions().contains(&&format!("load_{slot}")[..]));
            }
            for (clamp, levels) in [(0.0, 4), (1.0, 4), (1.75, 4), (2.0, 4), (3.0, 4), (3.25, 4)] {
                let (done, out) = asked(&program, |value| match value {
                    HelperValue::MinLod { texture } if texture == slot => {
                        parts(u, &[f32::to_bits(clamp), levels])
                    }
                    other => panic!("{other:?}"),
                });
                let zero = clamped >> slot & 1 != 0
                    && (clamp > levels as f32 - 1.0 || (level as f32) < clamp.floor());
                let want = if zero { [0.0; 4] } else { [0.1, 0.2, 0.3, 0.4] };
                assert_eq!(
                    out,
                    vec4(want),
                    "level {level} of slot {slot}, clamp {clamp}"
                );
                let load = Texture::Load {
                    image: bound_texture(&program, slot),
                    coordinate: parts(i, &[5, 6]),
                    layer: (slot != T).then(|| i(2)),
                    sample: None,
                    level: Some(i(level)),
                };
                assert_eq!(done, [load]);
            }
        }
    }
}

/// A pair of texture and sampler stays among the pairs a program samples with while one of its samples
/// is the device's own, and leaves where every one is filtered in the program; a pair of which nothing
/// is known stays.
#[test]
fn a_pair_still_sampled_by_the_device_stays() {
    let pairs = |value: &str, pairs: &[(u32, u32)], filtered: u128| {
        sampling(value, true, pairs)
            .rewritten(&VariantKey {
                filter_in_shader: filtered,
                ..Default::default()
            })
            .reflection
            .sampled_pairs
    };
    let compared = "textureSampleCompare(depth, compared, v.xy, 0.5)";
    let both = format!(
        "vec4<f32>({compared}) + textureSampleLevel(depth, s, v.xy, 0)
         + textureSample(t, s, v.xy) + textureSample(t, other, v.xy)"
    );
    let all = [(DEPTH, 10), (DEPTH, S), (T, S), (T, OTHER), (90, 1)];
    assert_eq!(
        pairs(&both, &all, 1 << DEPTH),
        [(DEPTH, 10), (T, S), (T, OTHER), (90, 1)]
    );
    assert_eq!(
        pairs(&both, &all, 1 << T),
        [(DEPTH, 10), (DEPTH, S), (90, 1)]
    );
    // One pair sampled both ways: compared by the device, and read plainly in the program.
    let one = format!("vec4<f32>({compared}) + textureGather(depth, s, v.xy)");
    assert_eq!(
        pairs(&one, &[(DEPTH, 10), (DEPTH, S)], 1 << DEPTH),
        [(DEPTH, 10)]
    );
}

/// Texture level and sample counts under `TEXTURE_INFO` are the helper block's, and a size is the
/// texture's own at a level below that count and zero at or past it, a negative level too (Direct3D's
/// is unsigned); the functions giving them name what they give and its slot.
#[test]
fn texture_counts_are_the_helpers_and_sizes_end_with_them() {
    let info = |value: &str| {
        let value = value.replace("LEVEL", "i32(v.x * 8.0)");
        sampling(&value, false, &[]).rewritten(&flags(VariantFlags::TEXTURE_INFO))
    };
    let helpers = |levels: u32| {
        move |value| match value {
            HelperValue::TextureLevels { texture: T } => u(levels),
            HelperValue::TextureLevels { texture: LAYERED } => u(levels + 1),
            other => panic!("{other:?}"),
        }
    };
    let counts =
        info("vec4<f32>(f32(textureNumLevels(t)), f32(textureNumLevels(layered)), 0.0, 0.0)");
    assert_eq!(counts.functions(), ["levels_3", "levels_4"]);
    let (done, out) = asked(&counts, helpers(5));
    assert_eq!((done, out), (Vec::new(), vec4([5.0, 6.0, 0.0, 0.0])));
    let samples =
        info("vec4<f32>(f32(textureNumSamples(several)), f32(textureNumSamples(few)), 0.0, 0.0)");
    assert_eq!(samples.functions(), ["samples_20", "samples_21"]);
    let (done, out) = asked(&samples, |value| match value {
        HelperValue::TextureSamples { texture: 20 } => u(4),
        HelperValue::TextureSamples { texture: 21 } => u(8),
        other => panic!("{other:?}"),
    });
    assert_eq!((done, out), (Vec::new(), vec4([4.0, 8.0, 0.0, 0.0])));
    let size = info("vec4<f32>(vec2<f32>(textureDimensions(t, LEVEL)), 0.0, 0.0)");
    assert_eq!(size.functions(), ["texture_size_3"]);
    for level in [-1, 0, 1, 2, 3] {
        for levels in 0..4 {
            let mut machine = size.machine(helpers(levels)).textured(|t| match t {
                Texture::Size {
                    level: Some(of), ..
                } => {
                    // Asked of a level the view has, whatever the program named.
                    assert!(level < 0 || level as u32 >= levels || of == &i(level));
                    parts(u, &[8, 4])
                }
                other => panic!("{other:?}"),
            });
            let v = vec4([level as f32 / 8.0, 0.0, 0.0, 0.0]);
            let end = machine.enter(size.arguments(|_| v.clone()));
            let there = level >= 0 && (level as u32) < levels;
            let want = if there {
                [8.0, 4.0, 0.0, 0.0]
            } else {
                [0.0; 4]
            };
            let out = size.outputs(end);
            assert_eq!(located(&out, 0), &vec4(want), "level {level} of {levels}");
        }
    }
}

/// A pixel program that writes nothing still discards a pixel outside its clip distances, and still
/// writes nothing.
#[test]
fn a_program_without_outputs_is_still_clipped() {
    let program =
        program(ShaderStage::Fragment, &[], "@fragment fn main() {}").rewritten(&VariantKey {
            samples: 1,
            linked: LinkedValues {
                location: 0,
                clip_distances: 1,
            },
            ..flags(VariantFlags::CLIP_DISTANCE)
        });
    assert!(program.module.entry_points[0].function.result.is_none());
    for (d, end) in [(0.5, End::Returned(None)), (-0.5, End::Killed)] {
        let mut machine = program.machine(|v| panic!("{v:?}"));
        assert_eq!(
            machine.enter(program.arguments(|_| vec4([d; 4]))),
            end,
            "{d}"
        );
    }
}

/// A store into a storage view of `A8Unorm` keeps its value's alpha and writes zero colours, through
/// an array of textures too, and a store into another view writes its value.
#[test]
fn stores_into_alpha_views_keep_alpha_alone() {
    let stored = |declared: &str, image: &str, formats: &[(u32, Format)]| {
        let program = program(
            ShaderStage::Compute,
            &[],
            &format!(
                "enable wgpu_binding_array;
                 @group(0) @binding(160) var a: {declared};
                 @group(0) @binding(161) var b: texture_storage_2d<rgba8unorm, write>;
                 @compute @workgroup_size(1) fn main() {{
                     textureStore({image}, vec2<i32>(1, 2), vec4<f32>(0.1, 0.2, 0.3, 0.4));
                     textureStore(b, vec2<i32>(3, 4), vec4<f32>(0.5, 0.6, 0.7, 0.8));
                 }}"
            ),
        )
        .rewritten(&VariantKey {
            storage_formats: formats.to_vec(),
            ..Default::default()
        });
        let mut machine = program.machine(|v| panic!("{v:?}"));
        machine.enter(Vec::new());
        let values = machine.textures.iter().map(|t| match t {
            Texture::Store { value, .. } => value.clone(),
            other => panic!("{other:?}"),
        });
        values.collect::<Vec<_>>()
    };
    let one = "texture_storage_2d<rgba8unorm, write>";
    let several = "binding_array<texture_storage_2d<rgba8unorm, write>, 2>";
    let (a8, rgba8) = (Format::A8Unorm, Format::Rgba8Unorm);
    let own = [[0.1, 0.2, 0.3, 0.4], [0.5, 0.6, 0.7, 0.8]].map(vec4);
    let alpha = [[0.0, 0.0, 0.0, 0.4], [0.0, 0.0, 0.0, 0.8]].map(vec4);
    for (declared, image) in [(one, "a"), (several, "a[1]")] {
        for (formats, want) in [
            (&[(0, a8)][..], [&alpha[0], &own[1]]),
            (&[(0, a8), (1, a8)], [&alpha[0], &alpha[1]]),
            (&[(0, rgba8), (1, a8)], [&own[0], &alpha[1]]),
            (&[(0, rgba8)], [&own[0], &own[1]]),
        ] {
            let got = stored(declared, image, formats);
            assert!(got.iter().eq(want), "{image} {formats:?}: {got:?}");
        }
    }
}

/// A texture stored as the integers of a normalised format reads as Direct3D converts the format
/// (`c / (2^n - 1)` unsigned, `c / (2^(n - 1) - 1)` signed and no less than -1), zero in a colour it
/// lacks and one in alpha it lacks.
#[test]
fn stored_integers_read_as_their_normalised_format() {
    use Format as F;
    for (format, texel) in [
        (F::R8Unorm, &[51][..]),
        (F::R8Unorm, &[255]),
        (F::Rg8Unorm, &[0, 128]),
        (F::Rgba8Unorm, &[1, 2, 254, 255]),
        (F::Rgba16Unorm, &[1, 2, 32768, 65535]),
        (F::Rgb10a2Unorm, &[1, 512, 1023, 2]),
        (F::R8Snorm, &[-128]),
        (F::R8Snorm, &[-127]),
        (F::Rg8Snorm, &[-1, 126]),
        (F::Rgba8Snorm, &[1, -64, 127, -2]),
        (F::Rgba16Snorm, &[-32768, -32767, 32767, -5]),
    ] {
        let signed = matches!(
            format,
            F::R8Snorm | F::Rg8Snorm | F::Rgba8Snorm | F::Rgba16Snorm
        );
        let bits = |at: usize| match format {
            F::Rgb10a2Unorm => [10, 10, 10, 2][at],
            F::Rgba16Unorm | F::Rgba16Snorm => 16,
            _ => 8,
        };
        let program =
            sampling("textureLoad(t, vec2<i32>(5, 6), 0)", true, &[]).rewritten(&VariantKey {
                decoded: alloc::vec![(T, format)],
                ..Default::default()
            });
        let m = &program.module;
        let ty = m.global_variables[Machine::new(m).named("t")].ty;
        let TypeInner::Image {
            class: ImageClass::Sampled { kind, .. },
            ..
        } = m.types[ty].inner
        else {
            panic!("{:?}", m.types[ty])
        };
        let integers = match signed {
            true => naga::ScalarKind::Sint,
            false => naga::ScalarKind::Uint,
        };
        assert_eq!(kind, integers, "{format:?}");
        // The components the stored format lacks read zero and one, of the integer kind.
        let mut held: Vec<i32> = texel.to_vec();
        held.extend_from_slice(&[0, 0, 0, 1][texel.len()..]);
        let stored = match signed {
            true => parts(i, &held),
            false => parts(|v: i32| u(v.cast_unsigned()), &held),
        };
        let mut machine = program
            .machine(|v| panic!("{v:?}"))
            .textured(|_| stored.clone());
        let end = machine.enter(program.arguments(|_| coordinate()));
        let got = located(&program.outputs(end), 0).floats();
        for (at, got) in got.into_iter().enumerate() {
            let want = match texel.get(at) {
                Some(&c) => {
                    let n = if signed { bits(at) - 1 } else { bits(at) };
                    (c as f32 / ((1 << n) - 1) as f32).max(-1.0)
                }
                None => [0.0, 0.0, 0.0, 1.0][at],
            };
            assert_eq!(got, want, "component {at} of {texel:?} in {format:?}");
        }
    }
}

/// Textures bound through views of other kinds are each declared in their own view's kind and read by
/// its bits; one stored as integers is not among them, whatever its view's format says.
#[test]
fn each_viewed_texture_takes_its_own_views_kind() {
    let program = sampling(
        "textureLoad(t, vec2<i32>(5, 6), 0) + textureLoad(layered, vec2<i32>(5, 6), 1, 0)
         + textureLoad(volume, vec3<i32>(5, 6, 7), 0)",
        true,
        &[],
    )
    .rewritten(&VariantKey {
        texel_formats: alloc::vec![
            (T, Format::Rgba32Uint),
            (LAYERED, Format::Rgba32Sint),
            (VOLUME, Format::Rgba8Sint),
        ],
        decoded: alloc::vec![(VOLUME, Format::Rgba8Unorm)],
        ..Default::default()
    });
    let m = &program.module;
    let kinds: Vec<_> = ["t", "layered", "volume"]
        .into_iter()
        .map(|name| {
            let g = Machine::new(m).named(name);
            match m.types[m.global_variables[g].ty].inner {
                TypeInner::Image {
                    class: ImageClass::Sampled { kind, .. },
                    ..
                } => kind,
                ref other => panic!("{other:?}"),
            }
        })
        .collect();
    use naga::ScalarKind::{Sint, Uint};
    assert_eq!(kinds, [Uint, Sint, Uint]);
    let bits = |v: f32| v.to_bits();
    let named = |name: &str| Machine::new(m).named(name);
    let [t, layered] = ["t", "layered"].map(named);
    let mut machine = program
        .machine(|v| panic!("{v:?}"))
        .textured(|texture| match texture {
            Texture::Load { image, .. } if *image == t => {
                parts(|v| u(bits(v)), &[1.0, 2.0, 3.0, 4.0])
            }
            Texture::Load { image, .. } if *image == layered => {
                parts(|v| i(bits(v).cast_signed()), &[-0.5, 0.25, 0.0, 8.0])
            }
            _ => parts(u, &[255, 0, 0, 0]),
        });
    let end = machine.enter(program.arguments(|_| coordinate()));
    let out = located(&program.outputs(end), 0).clone();
    assert_eq!(out, vec4([1.5, 2.25, 3.0, 12.0]));
}

/// A texture viewed as integers is loaded alone: a sample of it is refused by name, while a texture of
/// another slot in the same program is loaded and sampled as it is declared.
#[test]
fn a_texture_viewed_as_integers_is_not_sampled() {
    let program = || {
        let value = "textureLoad(layered, vec2<i32>(5, 6), 1, 0) + textureSample(t, s, v.xy)
                     + textureLoad(t, vec2<i32>(5, 6), 0)";
        sampling(value, true, &[(T, S)])
    };
    let key = |viewed: u32| VariantKey {
        texel_formats: alloc::vec![(viewed, Format::Rgba32Uint)],
        ..Default::default()
    };
    let refused = |viewed: u32| program().refused(&key(viewed));
    assert_eq!(
        program().rewritten(&key(LAYERED)).functions(),
        ["load_4", "taken"]
    );
    let name = crate::refusal::SAMPLED_VIEW_KIND;
    assert_eq!(refused(T), Some(ConvertError::Unsupported(name)));
}

/// Storage buffers read from an offset into their binding: every index into a raw or structured view's
/// array, in a block or not, moves by the offset in whole elements, and its length is that many less.
/// Counters, typed views and storage textures' texels, which carry their own place, and buffers of
/// another set or kind at the same number do not take theirs; each moved buffer gives its element's
/// stride.
#[test]
fn storage_offsets_move_the_programs_own_views_alone() {
    let mut program = program(
        ShaderStage::Compute,
        &[],
        "struct Item { a: u32, b: vec2<u32> }
         struct Block { items: array<vec4<u32>> }
         @group(0) @binding(160) var<storage, read_write> plain: array<u32>;
         @group(0) @binding(161) var<storage, read_write> items: array<Item>;
         @group(0) @binding(162) var<storage, read_write> block: Block;
         @group(0) @binding(163) var<storage, read_write> typed: array<u32>;
         @group(0) @binding(164) var<storage, read_write> texels: array<u32>;
         @group(0) @binding(36) var<storage, read> view: array<vec4<u32>>;
         @group(1) @binding(163) var<storage, read> far: array<vec2<u32>>;
         @group(0) @binding(224) var<storage, read_write> counter: atomic<u32>;
         @group(1) @binding(160) var<storage, read> added: array<u32>;
         var<workgroup> at: u32;
         var<workgroup> o: array<u32, 14>;
         fn last() -> u32 { return items[at].b.y; }
         @compute @workgroup_size(1) fn main() {
             o[0] = plain[2];
             o[1] = plain[at];
             o[2] = items[1].b.x;
             o[3] = last();
             o[4] = block.items[1].z;
             o[5] = block.items[at][at];
             o[6] = view[1].x;
             o[7] = typed[1];
             o[8] = texels[1];
             o[9] = far[1].y;
             o[10] = arrayLength(&plain) * 100u + arrayLength(&block.items);
             o[11] = arrayLength(&typed) * 100u + arrayLength(&items);
             o[12] = added[1];
             o[13] = atomicLoad(&counter);
             plain[3] = 7u;
             items[0].a = 8u;
         }",
    );
    let reflection = &mut program.reflection;
    for (value, offset) in [
        (
            HelperValue::TexelBufferView {
                set: 0,
                binding: 163,
            },
            0,
        ),
        (HelperValue::TexelLayout { slot: 4 }, 16),
    ] {
        reflection.helpers.push(HelperSlot { value, offset });
    }
    let bound = reflection
        .bindings
        .iter_mut()
        .find(|b| (b.set, b.binding) == (1, 160));
    bound.expect("the added buffer").added = Some(AddedBinding::PulledStream(0));
    offset::strides(&program.module, &mut program.reflection);
    let mut strides: Vec<_> = program
        .reflection
        .bindings
        .iter()
        .map(|b| ((b.set, b.binding), b.stride))
        .collect();
    strides.sort_unstable();
    assert_eq!(
        strides,
        [
            ((0, 36), 16),
            ((0, 160), 4),
            ((0, 161), 16),
            ((0, 162), 16),
            ((0, 163), 0),
            ((0, 164), 0),
            ((0, 224), 0),
            ((1, 160), 0),
            ((1, 163), 8),
        ]
    );
    // The program has no helper block of its own, so the block holds what the rewrite adds.
    let program = program.rewritten(&flags(VariantFlags::STORAGE_OFFSET));
    // Bytes: elements of 4, 16, 16, 16 and 8.
    let offsets = [
        ((0, 160), 8),
        ((0, 161), 32),
        ((0, 162), 16),
        ((0, 36), 48),
        ((1, 163), 8),
    ];
    let named: Vec<_> = program.reflection.helpers[2..]
        .iter()
        .map(|h| match h.value {
            HelperValue::StorageOffset { set, binding } => (set, binding),
            other => panic!("{other:?}"),
        })
        .collect();
    let mut sorted = named.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, [(0, 36), (0, 160), (0, 161), (0, 162), (1, 163)]);
    let mut machine = Machine::new(&program.module);
    let block = named.iter().map(|at| {
        let found = offsets.iter().find(|(binding, _)| binding == at);
        u(found.expect("an offset").1)
    });
    machine.set(crate::build::HELPERS, Value::Parts(block.collect()));
    // Each buffer's words from a hundred of its own.
    let words = |from: u32, count: u32| Value::Parts((from..from + count).map(u).collect());
    let rows = |from: u32, count: u32, width: u32| {
        Value::Parts((0..count).map(|k| words(from + k * width, width)).collect())
    };
    let item = |k: u32| Value::Parts(alloc::vec![u(200 + 10 * k), words(201 + 10 * k, 2)]);
    machine.set("plain", words(100, 9));
    machine.set("items", Value::Parts((0..6).map(item).collect()));
    machine.set("block", Value::Parts(alloc::vec![rows(300, 4, 4)]));
    machine.set("typed", words(400, 5));
    machine.set("texels", words(500, 5));
    machine.set("view", rows(600, 6, 4));
    machine.set("far", rows(700, 6, 2));
    machine.set("counter", u(800));
    machine.set("added", words(900, 5));
    machine.set("at", u(1));
    machine.enter(Vec::new());
    assert_eq!(
        machine.global("o").words(),
        [
            104,
            103,
            231,
            232,
            300 + 2 * 4 + 2,
            300 + 2 * 4 + 1,
            600 + 4 * 4,
            401,
            501,
            700 + 2 * 2 + 1,
            7 * 100 + 3,
            5 * 100 + 4,
            901,
            800,
        ]
    );
    let mut plain: Vec<u32> = (100..109).collect();
    plain[5] = 7;
    assert_eq!(machine.global("plain").words(), plain);
    assert_eq!(machine.global("items").list()[2].words(), [8, 221, 222]);
    assert_eq!(machine.global("items").list()[0].words(), [200, 201, 202]);
}

/// Clip distances take one sample or four, and a program run once a pixel into four: another count, none
/// known, and one run per sample are each refused by name.
#[test]
fn clip_distances_take_one_sample_or_four() {
    let refused = |samples: u8, per_sample: bool| {
        let mut program = program(ShaderStage::Fragment, &[], "@fragment fn main() {}");
        if let StageExtras::Pixel {
            per_sample: own, ..
        } = &mut program.reflection.extras
        {
            *own = per_sample;
        }
        program.refused(&VariantKey {
            samples,
            linked: LinkedValues {
                location: 0,
                clip_distances: 1,
            },
            ..flags(VariantFlags::CLIP_DISTANCE)
        })
    };
    let name = |name| Some(ConvertError::Unsupported(name));
    for per_sample in [false, true] {
        assert_eq!(refused(0, per_sample), name(crate::refusal::SAMPLE_COUNT));
        assert_eq!(refused(1, per_sample), None);
        let other = name(crate::refusal::CLIP_DISTANCE_SAMPLES);
        assert_eq!(refused(2, per_sample), other);
    }
    assert_eq!(refused(4, false), None);
    assert_eq!(
        refused(4, true),
        name(crate::refusal::CLIP_DISTANCE_PER_SAMPLE)
    );
}

/// Constant buffers read as storage buffers take the storage bindings past the highest the program uses,
/// up to the last of the kind's, each saying which slot it was; a value past the array the program declares
/// reads the buffer bound, and one past the kind's bindings is refused by name.
#[test]
fn constant_storage_takes_the_storage_bindings_left() {
    let beside = |storage: u32| {
        program(
            ShaderStage::Compute,
            &[],
            &format!(
                "struct Block {{ first: vec4<f32>, rows: array<vec4<f32>, 2> }}
                 @group(0) @binding({storage}) var<storage, read> own: array<u32>;
                 @group(0) @binding(2) var<uniform> a: array<vec4<f32>, 3>;
                 @group(0) @binding(5) var<uniform> b: Block;
                 @group(0) @binding(6) var<uniform> c: vec4<f32>;
                 var<workgroup> at: u32;
                 var<workgroup> o: array<vec4<f32>, 3>;
                 @compute @workgroup_size(1) fn main() {{
                     o[0] = a[at];
                     o[1] = b.rows[at];
                     o[2] = b.first + c + f32(own[0]);
                 }}"
            ),
        )
    };
    let key = VariantKey {
        constants_as_storage: 1 << 2 | 1 << 5,
        ..Default::default()
    };
    for at in [160, 162, 221] {
        let program = beside(at).rewritten(&key);
        let bindings = program.reflection.bindings.iter();
        let got: Vec<_> = bindings.map(|b| (b.kind, b.binding, b.added)).collect();
        let moved = |at: u32, slot: u32| {
            let added = Some(AddedBinding::ConstantsAsStorage(slot));
            (SlotKind::Storage, at, added)
        };
        let want = [
            (SlotKind::Storage, at, None),
            moved(at + 1, 2),
            moved(at + 2, 5),
            (SlotKind::Uniform, 6, None),
        ];
        assert_eq!(got, want);
        // The rows of a and b hold 10 and 20 on; both arrays are read at element 6.
        let mut machine = Machine::new(&program.module);
        let row = |v: u32| vec4([v as f32; 4]);
        let rows = |first: u32| Value::Parts((first..first + 9).map(row).collect());
        machine.set("a", rows(10));
        machine.set("b", Value::Parts(alloc::vec![row(1), rows(20)]));
        machine.set("c", row(2));
        machine.set("own", parts(u, &[4]));
        machine.set("at", u(6));
        machine.enter(Vec::new());
        let want = Value::Parts([16, 26, 7].map(row).to_vec());
        assert_eq!(machine.global("o"), &want);
    }
    let beyond = Some(ConvertError::Unsupported(
        crate::refusal::BINDINGS_BEYOND_LIMIT,
    ));
    for at in [222, 223] {
        assert_eq!(beside(at).refused(&key), beyond, "{at}");
    }
}

/// The counting program keeps target 0's alpha, for alpha to coverage, only of a target of four floats: one of
/// another shape has none, and counts as one.
#[test]
fn a_counted_target_without_alpha_counts_as_one() {
    for (ty, value, alpha) in [
        ("vec4<f32>", "vec4<f32>(0.1, 0.2, 0.3, 0.5)", 0.5),
        ("vec2<f32>", "vec2<f32>(0.1, 0.2)", 1.0),
        ("vec4<u32>", "vec4<u32>(4u)", 1.0),
        ("f32", "0.25", 1.0),
    ] {
        let program = program(
            ShaderStage::Fragment,
            &[],
            &format!("@fragment fn main() -> @location(0) {ty} {{ return {value}; }}"),
        )
        .rewritten(&flags(VariantFlags::COUNTING));
        let end = program.machine(|v| panic!("{v:?}")).enter(Vec::new());
        let out = program.outputs(end);
        assert_eq!(located(&out, 0), &vec4([1.0, 1.0, 1.0, alpha]), "{ty}");
    }
}

/// A depth texture sampled at an implicit level cannot be mirrored in the program, as WGSL gives it no
/// gradients, and is refused by name; at a level named it is mirrored.
#[test]
fn a_depth_texture_is_mirrored_at_a_named_level_alone() {
    let key = VariantKey {
        mirror_once_in_shader: 1 << S,
        ..Default::default()
    };
    let refused =
        |value: &str| sampling(&format!("vec4<f32>({value})"), true, &[(DEPTH, S)]).refused(&key);
    let name = crate::refusal::MIRROR_ONCE_ON_DEPTH;
    assert_eq!(
        refused("textureSample(depth, s, v.xy)"),
        Some(ConvertError::Unsupported(name))
    );
    assert_eq!(refused("textureSampleLevel(depth, s, v.xy, 1)"), None);
}

/// A storage block with members before its array of no length cannot be read from an offset, which would move
/// the array alone, and is refused by name; a block of sized members alone stays where it is.
#[test]
fn a_block_with_a_header_takes_no_offset() {
    let of = |block: &str, value: &str| {
        program(
            ShaderStage::Fragment,
            &[],
            &format!(
                "struct Block {{ {block} }}
                 @group(1) @binding(160) var<storage, read> b: Block;
                 @fragment fn main() -> @location(0) vec4<f32> {{ return vec4<f32>(f32({value})); }}"
            ),
        )
    };
    let key = flags(VariantFlags::STORAGE_OFFSET);
    let name = crate::refusal::STORAGE_OFFSET_OF_BLOCK;
    assert_eq!(
        of("count: u32, rows: array<u32>", "b.rows[1]").refused(&key),
        Some(ConvertError::Unsupported(name))
    );
    let sized = of("count: u32, first: u32", "b.first").rewritten(&key);
    assert!(sized.reflection.helpers.is_empty());
}

/// A colour texture gathered under no mapping is left as it is.
#[test]
fn a_colour_gather_without_a_mapping_stays() {
    let program =
        sampling("textureGather(1, t, s, v.xy)", true, &[(T, S)]).rewritten(&VariantKey::default());
    assert_eq!(program.functions(), ["taken"]);
}

/// An array of multisampled textures is split into as many textures as its key says it has layers; one the key
/// gives none, or does not name, is refused by name.
#[test]
fn a_multisampled_array_of_no_layers_is_refused() {
    let refused = |layers: &[(u32, u32)]| {
        program(
            ShaderStage::Fragment,
            &[],
            "@group(1) @binding(35) var t: texture_2d<f32>;
             @fragment fn main() -> @location(0) vec4<f32> { return textureLoad(t, vec2<i32>(1), 0); }",
        )
        .arrayed_and_multisampled()
        .refused(&VariantKey {
            texture_layers: layers.to_vec(),
            ..Default::default()
        })
    };
    let name = crate::refusal::MULTISAMPLED_ARRAY_TEXTURE;
    assert_eq!(refused(&[(T, 0)]), Some(ConvertError::Unsupported(name)));
    assert_eq!(refused(&[(T, 1)]), None);
    assert_eq!(refused(&[]), Some(ConvertError::Unsupported(name)));
    assert_eq!(
        refused(&[(T + 1, 1)]),
        Some(ConvertError::Unsupported(name))
    );
}

/// An array of multisampled textures is split into as many textures as its key gives its own slot, whatever slots the
/// key names before it.
#[test]
fn a_multisampled_array_takes_the_layers_of_its_slot() {
    for layers in 1..4 {
        // The load names no sample, so only what the key does to the declarations is looked at.
        let mut split = program(
            ShaderStage::Fragment,
            &[],
            "@group(1) @binding(35) var t: texture_2d<f32>;
             @fragment fn main() -> @location(0) vec4<f32> { return textureLoad(t, vec2<i32>(1), 0); }",
        )
        .arrayed_and_multisampled();
        let key = VariantKey {
            texture_layers: alloc::vec![(T + 1, 5), (T, layers), (T - 1, 6)],
            ..Default::default()
        };
        let done = apply(&mut split.module, split.stage, &key, &mut split.reflection);
        assert_eq!(done, Ok(()));
        assert_eq!(split.module.global_variables.len(), layers as usize);
    }
}

/// Under a minimum level-of-detail clamp a multisampled texture, whose one level is level 0, loads zero where the
/// clamp leaves that level out.
#[test]
fn a_clamped_multisampled_texture_loads_its_only_level() {
    let program =
        sampling("textureLoad(several, vec2<i32>(5, 6), 3)", true, &[]).rewritten(&VariantKey {
            min_lod_clamped: 1 << 20,
            ..Default::default()
        });
    for (clamp, want) in [
        (0.0, [0.1, 0.2, 0.3, 0.4]),
        (0.75, [0.0; 4]),
        (1.0, [0.0; 4]),
    ] {
        let (done, out) = asked(&program, |value| match value {
            HelperValue::MinLod { texture: 20 } => parts(u, &[f32::to_bits(clamp), 1]),
            other => panic!("{other:?}"),
        });
        assert_eq!(out, vec4(want), "{clamp}");
        let load = Texture::Load {
            image: bound_texture(&program, 20),
            coordinate: parts(i, &[5, 6]),
            layer: None,
            sample: Some(i(3)),
            level: None,
        };
        assert_eq!(done, [load]);
    }
}

/// A sample whose level comes from slopes, in a program with none, is malformed, whatever changes it: a bias, a
/// border or a filter.
#[test]
fn a_level_from_slopes_outside_a_pixel_program_is_malformed() {
    let malformed = Some(ConvertError::Malformed(
        "an implicit level outside a pixel shader".into(),
    ));
    for value in [
        "textureSample(t, s, vec2<f32>())",
        "textureSampleBias(t, s, vec2<f32>(), 1.0)",
    ] {
        let refused = |key: &VariantKey| {
            program(
                ShaderStage::Compute,
                &[(T, S)],
                &format!(
                    "{TEXTURES} var<workgroup> o: vec4<f32>;
                     @compute @workgroup_size(1) fn main() {{ o = {value}; }}"
                ),
            )
            .refused(key)
        };
        assert_eq!(
            refused(&VariantKey {
                lod_bias: 1 << S,
                ..Default::default()
            }),
            malformed
        );
        assert_eq!(
            refused(&VariantKey {
                border_in_shader: 1 << S,
                ..Default::default()
            }),
            malformed
        );
        assert_eq!(
            refused(&VariantKey {
                filter_in_shader: 1 << T,
                ..Default::default()
            }),
            malformed
        );
    }
}

/// A texture of one axis is mirrored along it by the sampler's first address mode.
#[test]
fn a_texture_of_one_axis_is_mirrored_along_it() {
    let program = program(
        ShaderStage::Fragment,
        &[(T, S)],
        "@group(1) @binding(35) var t: texture_1d<f32>;
         @group(1) @binding(18) var s: sampler;
         @fragment fn main(@location(0) v: vec4<f32>) -> @location(0) vec4<f32> {
             return textureSampleLevel(t, s, v.x, 2.0);
         }",
    )
    .rewritten(&VariantKey {
        mirror_once_in_shader: 1 << S,
        ..Default::default()
    });
    for (modes, want) in [([4, 2, 2], 0.25), ([2, 4, 4], -0.25)] {
        let [x, y, z] = modes;
        let (done, _) = asked(&program, |value| match value {
            HelperValue::SamplerState { sampler: S } => Value::Parts(alloc::vec![
                parts(u, &[4, 4, 4, x]),
                parts(u, &[y, z, 4, 4]),
                parts(u, &[4; 4]),
            ]),
            other => panic!("{other:?}"),
        });
        let [Texture::Sample { coordinate, .. }] = &done[..] else {
            panic!("{done:?}")
        };
        assert_eq!(coordinate.floats(), [want], "{modes:?}");
    }
}

/// A pixel program's constants, in the second binding set, are read as storage there, in rows of 16 bytes.
#[test]
fn a_pixel_programs_constants_become_storage_of_its_own_set() {
    let program = program(
        ShaderStage::Fragment,
        &[],
        "@group(1) @binding(3) var<uniform> a: array<vec4<f32>, 2>;
         @fragment fn main() -> @location(0) vec4<f32> { return a[1]; }",
    )
    .rewritten(&VariantKey {
        constants_as_storage: 1 << 3,
        ..Default::default()
    });
    let m = &program.module;
    let (_, a) = m.global_variables.iter().next().expect("the constants");
    let binding = naga::ResourceBinding {
        group: 1,
        binding: SLOT_KINDS[SlotKind::Storage as usize].first_binding,
    };
    assert_eq!(a.binding, Some(binding));
    let TypeInner::Array { size, stride, .. } = m.types[a.ty].inner else {
        panic!("{:?}", m.types[a.ty])
    };
    assert_eq!((size, stride), (naga::ArraySize::Dynamic, 16));
}

/// Each layer past the first of a multisampled array is a texture of its own: an added binding of the array's set,
/// no slot of the API's.
#[test]
fn each_layer_of_a_multisampled_array_is_a_binding_of_its_set() {
    let mut program = program(
        ShaderStage::Fragment,
        &[],
        "@group(1) @binding(35) var t: texture_2d<f32>;
         @fragment fn main() -> @location(0) vec4<f32> { return vec4<f32>(0.5); }",
    )
    .arrayed_and_multisampled();
    let own = program.reflection.bindings[0].clone();
    let key = VariantKey {
        texture_layers: alloc::vec![(T, 3)],
        ..Default::default()
    };
    let done = apply(
        &mut program.module,
        program.stage,
        &key,
        &mut program.reflection,
    );
    done.unwrap_or_else(|e| panic!("{e}"));
    let layer = |layer: u32, binding: u32| ReflectedBinding {
        kind: SlotKind::Texture,
        space: 0,
        register: 0,
        count: 1,
        set: 1,
        binding,
        added: Some(AddedBinding::TextureLayer(T, layer)),
        stride: 0,
    };
    assert_eq!(
        program.reflection.bindings,
        [own, layer(1, 36), layer(2, 37)]
    );
    let bound = program.module.global_variables.iter().map(|(_, g)| {
        let at = g.binding.expect("a binding");
        (at.group, at.binding)
    });
    assert_eq!(bound.collect::<Vec<_>>(), [(1, 35), (1, 36), (1, 37)]);
}

/// Each axis is mirrored by its own address mode alone, its coordinate below zero as the others' are.
#[test]
fn an_axis_below_zero_is_mirrored_by_its_own_mode() {
    let value = "textureSampleLevel(volume, s, vec3<f32>(-0.25, -0.5, -0.75), 1.0)";
    let program = sampling(value, true, &[(VOLUME, S)]).rewritten(&VariantKey {
        mirror_once_in_shader: 1 << S,
        ..Default::default()
    });
    for mirrored in 0..8u32 {
        let mode = |axis: u32| if mirrored >> axis & 1 != 0 { 4 } else { 2 };
        // The words that are no address mode hold mirror-once's code too.
        let (done, _) = asked(&program, |value| match value {
            HelperValue::SamplerState { sampler: S } => Value::Parts(alloc::vec![
                parts(u, &[4, 4, 4, mode(0)]),
                parts(u, &[mode(1), mode(2), 4, 4]),
                parts(u, &[4; 4]),
            ]),
            other => panic!("{other:?}"),
        });
        let [Texture::Sample { coordinate, .. }] = &done[..] else {
            panic!("{done:?}")
        };
        let want = [0.25f32, 0.5, 0.75].iter().zip(0..);
        let want: Vec<f32> = want
            .map(|(c, axis)| if mode(axis) == 4 { *c } else { -c })
            .collect();
        assert_eq!(coordinate.floats(), want, "{mirrored:03b}");
    }
}

/// A multisampled array split into its layers, its loads clamped, reads the layer and sample each load names, at
/// whichever slot it has, and nothing below its clamp.
#[test]
fn a_clamped_load_of_a_split_texture_is_a_program_at_any_slot() {
    for slot in [0u32, 3, 40, 100] {
        let first = SLOT_KINDS[SlotKind::Texture as usize].first_binding;
        let text = format!(
            "@group(1) @binding({}) var t: texture_multisampled_2d<f32>;
             @fragment fn main() -> @location(0) vec4<f32> {{ return textureLoad(t, vec2<i32>(1), 1); }}",
            first + slot
        );
        let mut program = program(ShaderStage::Fragment, &[], &text).arrayed_and_multisampled();
        // Its layer is the number its sample is.
        let loads = &mut program.module.entry_points[0].function.expressions;
        for (_, e) in loads.iter_mut() {
            if let Expression::ImageLoad {
                array_index,
                sample,
                ..
            } = e
            {
                *array_index = *sample;
            }
        }
        let program = program.rewritten(&VariantKey {
            texture_layers: alloc::vec![(slot, 2)],
            min_lod_clamped: 1 << slot,
            ..Default::default()
        });
        crate::validate(&program.module).unwrap_or_else(|e| panic!("slot {slot}: {e}"));
        let mut globals = program.module.global_variables.iter();
        let layers = globals.by_ref().filter(|(_, g)| {
            matches!(
                program.module.types[g.ty].inner,
                TypeInner::Image { arrayed: false, .. }
            )
        });
        assert_eq!(layers.count(), 2, "slot {slot}: a variable a layer");
    }
}
