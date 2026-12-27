//! Hull and domain programs handed over as modules, made into the stage helper's forms and run on the CPU
//! ([`crate::evaluator`]): the patches a hull program leaves are the ones `stage.rs` lays out (`tess`), and a
//! domain program's inputs the values of the patch its point names, both worked out here.

extern crate std;

use super::*;
use crate::evaluator::{Machine, Value, parts, u};
use crate::stage::word;
use alloc::collections::BTreeMap;
use alloc::vec;
use wcontainers_gpu::reflect::{StageExtras, StageValue, SystemValue, VariantFlags};

/// The compute form's variables: its values block, the vertex records and the patches it writes.
const VALUES: &str = "stage_values";
const RECORDS: &str = "stage_vertices";
const PATCHES: &str = "stage_patches";
const POINTS: &str = "stage_points";
/// What nothing writes.
const UNTOUCHED: u32 = 0xdead_beef;

fn variable(m: &Module, name: &str) -> Handle<GlobalVariable> {
    let mut all = m.global_variables.iter();
    let found = all.find(|(_, g)| g.name.as_deref() == Some(name));
    found.unwrap_or_else(|| panic!("no variable {name}")).0
}

fn function(m: &Module, name: &str) -> Handle<Function> {
    let mut all = m.functions.iter();
    let found = all.find(|(_, f)| f.name.as_deref() == Some(name));
    found.unwrap_or_else(|| panic!("no function {name}")).0
}

/// Stage values of `m` by the names of their variables: inputs, or outputs, at a location and component, or a built-in;
/// one a control point or, of `patch`, one of the patch.
struct Values<'m>(&'m Module, Vec<StageVariable>);

impl Values<'_> {
    fn at(mut self, output: bool, patch: bool, named: &[(&str, u32, u32)]) -> Self {
        self.1.extend(
            named
                .iter()
                .map(|&(name, location, component)| StageVariable {
                    variable: variable(self.0, name),
                    output,
                    place: Place::Location {
                        location,
                        component,
                    },
                    stream: 0,
                    patch,
                }),
        );
        self
    }

    fn built(mut self, output: bool, patch: bool, named: &[(&str, BuiltIn)]) -> Self {
        self.1.extend(named.iter().map(|&(name, b)| StageVariable {
            variable: variable(self.0, name),
            output,
            place: Place::BuiltIn(b),
            stream: 0,
            patch,
        }));
        self
    }
}

fn bare(stage: SourceStage) -> Reflection {
    Reflection {
        stage,
        inputs: Vec::new(),
        outputs: Vec::new(),
        bindings: Vec::new(),
        helpers: Vec::new(),
        helper_size: 0,
        sampled_pairs: Vec::new(),
        extras: StageExtras::None,
        slow_paths: Vec::new(),
    }
}

/// What a route reflects before the stage's form is made: another stage, with a value read and one written.
fn other_stages() -> Reflection {
    let value = crate::lower::stage_value(
        Default::default(),
        0,
        &crate::lower::Placed {
            location: Some(1),
            component: 0,
            member: crate::ir::Basic {
                scalar: crate::ir::scalar::F32,
                size: 1,
            },
            modes: 0,
            system: None,
            stream: 0,
        },
        false,
    );
    Reflection {
        inputs: vec![value.clone()],
        outputs: vec![value],
        ..bare(SourceStage::Compute)
    }
}

/// A hull program of three control points in and two out: values packed in a register, of rows, of every scalar type and
/// the position, for the control points and for the patch, and the factors as `outer` and `inner` declare them.
fn hull_text(outer: &str, inner: &str, given: &str) -> alloc::string::String {
    alloc::format!(
        "var<private> position_in: array<vec4<f32>, 3>;
         var<private> a_in: array<vec2<i32>, 3>;
         var<private> u_in: array<u32, 3>;
         var<private> rows_in: array<array<vec3<f32>, 2>, 3>;
         var<private> point: u32;
         var<private> primitive: i32;
         var<private> count: u32;
         var<private> position_out: array<vec4<f32>, 2>;
         var<private> c_out: array<vec2<f32>, 2>;
         var<private> d_out: array<i32, 2>;
         var<private> flag_out: array<bool, 2>;
         var<private> rows_out: array<array<vec3<u32>, 2>, 2>;
         var<private> sum: f32;
         var<private> chosen: bool;
         var<private> pair: vec2<u32>;
         var<private> rows_patch: array<vec2<i32>, 2>;
         var<private> outer: {outer};
         var<private> inner: {inner};
         @compute @workgroup_size(1) fn own() {{}}
         fn control_point() {{
             let p = point;
             position_out[p] = position_in[p + 1u] * 2.0 - position_in[0];
             c_out[p] = rows_in[p][1].xy + vec2<f32>(f32(primitive), f32(count));
             d_out[p] = a_in[p].x - a_in[2].y;
             flag_out[p] = (u_in[p] & 1u) == 1u;
             rows_out[p][0] = vec3<u32>(u_in[0], u_in[1], u_in[2]);
             rows_out[p][1] = vec3<u32>(p, u32(primitive), u32(rows_in[p][0].z));
         }}
         fn constants() {{
             sum = position_out[0].x + position_out[1].y;
             chosen = primitive == 1;
             pair = vec2<u32>(u32(d_out[0]), rows_out[1][1].x + 40u);
             rows_patch[0] = vec2<i32>(d_out[1], -3);
             rows_patch[1] = vec2<i32>(7, primitive);
             {given}
         }}"
    )
}

/// Word `c` of slot `slot` of vertex record `record`: small whole numbers, floats in the slots read as floats.
fn record_word(record: u32, slot: u32, c: u32) -> u32 {
    let n = 1000 * slot + 10 * record + c;
    match slot {
        // The position and the two rows.
        0 | 2 | 3 => (n as f32 + 0.5).to_bits(),
        _ => n,
    }
}

/// What a patch's record holds, the shader's code worked out for primitive `primitive` whose control points are the
/// records from `first` on: two control points' slots, those of locations 3, 9 and 10 and the position's, then the
/// patch's, those of locations 0, 1, 5 and 6.
fn patch(first: u32, primitive: u32) -> Vec<u32> {
    let word = |k: u32, slot, c| record_word(first + k, slot, c);
    let float = |k, slot, c| f32::from_bits(word(k, slot, c));
    let d = |p: u32| word(p, 1, 1).wrapping_sub(word(2, 1, 2));
    let position = |p: u32, c| (float(p + 1, 0, c) * 2.0 - float(0, 0, c)).to_bits();
    let mut out = Vec::new();
    for p in 0..2 {
        out.extend([
            d(p),
            word(p, 1, 3) & 1,
            (float(p, 3, 0) + primitive as f32).to_bits(),
            (float(p, 3, 1) + 3.0).to_bits(),
        ]);
        out.extend([word(0, 1, 3), word(1, 1, 3), word(2, 1, 3), 0]);
        out.extend([p, primitive, float(p, 2, 2) as u32, 0]);
        out.extend([0, 1, 2, 3].map(|c| position(p, c)));
    }
    let sum = f32::from_bits(position(0, 0)) + f32::from_bits(position(1, 1));
    out.extend([d(0), 41, 0, 0]);
    out.extend([0, 0, u32::from(primitive == 1), sum.to_bits()]);
    out.extend([0, d(1), (-3i32).cast_unsigned(), 0]);
    out.extend([0, 7, primitive, 0]);
    out
}

/// The hull program's values, as another route names them.
fn hull_values(m: &Module) -> Vec<StageVariable> {
    let values = Values(m, Vec::new())
        .built(
            true,
            true,
            &[
                ("inner", BuiltIn::InnerFactors),
                ("outer", BuiltIn::OuterFactors),
            ],
        )
        .at(
            false,
            false,
            &[("rows_in", 7, 0), ("a_in", 4, 1), ("u_in", 4, 3)],
        )
        .built(
            false,
            false,
            &[
                ("position_in", BuiltIn::Position),
                ("point", BuiltIn::ControlPointId),
                ("primitive", BuiltIn::PrimitiveId),
                ("count", BuiltIn::ControlPointCount),
            ],
        )
        .at(
            true,
            false,
            &[
                ("rows_out", 9, 0),
                ("c_out", 3, 2),
                ("d_out", 3, 0),
                ("flag_out", 3, 1),
            ],
        )
        .built(true, false, &[("position_out", BuiltIn::Position)])
        .at(
            true,
            true,
            &[
                ("rows_patch", 5, 1),
                ("sum", 1, 3),
                ("chosen", 1, 2),
                ("pair", 0, 0),
            ],
        );
    values.1
}

fn hull_made(text: &str) -> Converted {
    let m = naga::front::wgsl::parse_str(text).unwrap_or_else(|e| panic!("{e}: {text}"));
    let program = HullProgram {
        control_point: function(&m, "control_point"),
        patch_constant: Some(function(&m, "constants")),
        domain: TessellationDomain::Quad,
        partitioning: Partitioning::FractionalEven,
        output: TessellatorOutput::Lines,
        input_points: 3,
        output_points: 2,
        values: hull_values(&m),
    };
    hull(
        m,
        &program,
        other_stages(),
        &VariantKey::default(),
        &[1; 32],
    )
    .expect("made")
}

/// The patches' header: the words of a patch, of a control point, where the patch's own slots and its factors start; for
/// each location its slot, all ones where there is none, and the position's.
fn header(sizes: [u32; 4], point: &[(u32, u32)], own: &[(u32, u32)], position: u32) -> Vec<u32> {
    let mut header = vec![u32::MAX; 72];
    header[..4].copy_from_slice(&sizes);
    for &(location, slot) in point {
        header[4 + location as usize] = slot;
    }
    for &(location, slot) in own {
        header[4 + 32 + location as usize] = slot;
    }
    header[68] = position;
    header
}

/// Each place of a hull program's dispatch writes its patch: a draw's patches of five control points, of which the program
/// takes the first three, an API instance after another; the first also what the patches hold, and a place past the patches
/// nothing. Factors fewer than the most are written where they belong, the others left.
#[test]
fn a_hull_program_writes_its_patches_as_they_are_laid_out() {
    let (primitives, instances, count, points) = (3, 2, 17, 5);
    // The factors as declared, given, and their words.
    type Factors = (
        &'static str,
        &'static str,
        &'static str,
        fn(f32) -> [Option<f32>; 8],
    );
    let cases: [Factors; 2] = [
        (
            "array<f32, 4>",
            "array<f32, 2>",
            "let p = f32(primitive); outer = array<f32, 4>(1.5 + p, 2.5, 3.5, 4.5); inner = array<f32, 2>(5.5, 6.5 + p);",
            |p| [1.5 + p, 2.5, 3.5, 4.5, 5.5, 6.5 + p, 0.0, 0.0].map(|v| (v != 0.0).then_some(v)),
        ),
        (
            "array<f32, 3>",
            "f32",
            "let p = f32(primitive); outer = array<f32, 3>(1.5, 2.5 + p, 3.5); inner = 5.5 + p;",
            |p| [1.5, 2.5 + p, 3.5, 0.0, 5.5 + p, 0.0, 0.0, 0.0].map(|v| (v != 0.0).then_some(v)),
        ),
    ];
    for (outer, inner, given, factors) in cases {
        let made = hull_made(&hull_text(outer, inner, given));
        let m = &made.modules[0].module;
        let (point_words, own_words) = (4 * 4, 4 * 4);
        let factor_base = 2 * point_words + own_words;
        let patch_words = factor_base + 8;
        let words = 72 + primitives * instances * patch_words;
        let mut values = [77; word::COUNT_OF as usize];
        values[word::PRIMITIVES as usize] = primitives;
        values[word::COUNT as usize] = count;
        values[word::PATCH_POINTS as usize] = points;
        let slots = (0..instances * count).flat_map(|r| {
            (0..4).map(move |s| parts(u, &[0, 1, 2, 3].map(|c| record_word(r, s, c))))
        });
        let slots = Value::Parts(slots.collect());
        let mut left = parts(u, &vec![UNTOUCHED; words as usize]);
        // From the draw's last patch to its first: any may run first, and a draw may have one alone.
        for instance in (0..instances).rev() {
            for x in (0..primitives + 2).rev() {
                let mut machine = Machine::new(m);
                machine.set(VALUES, parts(u, &values));
                machine.set(RECORDS, slots.clone());
                machine.set(PATCHES, left);
                machine.enter(vec![parts(u, &[x, instance, 0])]);
                left = machine.global(PATCHES).clone();
                let headed = left.words()[..72] != [UNTOUCHED; 72];
                let first = (x, instance) == (0, 0);
                assert_eq!(headed, first, "the first patch alone writes the header");
            }
        }
        let mut want = header(
            [patch_words, point_words, 2 * point_words, factor_base],
            &[(3, 0), (9, 1), (10, 2)],
            &[(0, 0), (1, 1), (5, 2), (6, 3)],
            3,
        );
        for instance in 0..instances {
            for primitive in 0..primitives {
                want.extend(patch(instance * count + primitive * points, primitive));
                let factors = factors(primitive as f32).into_iter();
                want.extend(factors.map(|v| v.map_or(UNTOUCHED, f32::to_bits)));
            }
        }
        assert_eq!(left.words(), want, "{outer} and {inner}");
        assert_eq!(m.entry_points.len(), 1);
        assert_eq!(m.entry_points[0].workgroup_size, [64, 1, 1]);
    }
}

/// A hull program reflects the values it reads, each row at its own location, and what its patches hold; its outputs it
/// keeps to itself.
#[test]
fn a_hull_program_reflects_its_inputs_and_its_patches() {
    let given = "outer = array<f32, 4>(1.0, 1.0, 1.0, 1.0); inner = array<f32, 2>(1.0, 1.0);";
    let made = hull_made(&hull_text("array<f32, 4>", "array<f32, 2>", given));
    let r = &made.reflection;
    assert_eq!(r.stage, SourceStage::Hull);
    let of = |v: &StageValue| {
        (
            v.system,
            v.location,
            v.component,
            v.mask,
            v.scalar,
            v.stream,
        )
    };
    use wcontainers_gpu::reflect::ScalarKind::{Float, Sint, Uint};
    let inputs: Vec<_> = r.inputs.iter().map(of).collect();
    assert_eq!(
        inputs,
        [
            (None, 7, 0, 0b0111, Float, 0),
            (None, 8, 0, 0b0111, Float, 0),
            (None, 4, 1, 0b0110, Sint, 0),
            (None, 4, 3, 0b1000, Uint, 0),
            (Some(SystemValue::Position), 0, 0, 0b1111, Float, 0),
            (Some(SystemValue::PrimitiveId), 0, 0, 0b0001, Sint, 0),
        ]
    );
    assert_eq!(r.outputs, []);
    assert_eq!(
        r.extras,
        StageExtras::Hull {
            input_control_points: 3,
            output_control_points: 2,
            domain: 1,
            partitioning: 3,
            output_primitive: 1,
            point_locations: 4,
            constant_locations: 4,
        }
    );
}

/// Each declaration of the tessellator is the code its program takes, and of a geometry program each primitive its
/// vertices.
#[test]
fn each_declaration_has_its_own_code() {
    use {Partitioning as P, TessellationDomain as D, TessellatorOutput as O};
    let text = hull_text("array<f32, 4>", "array<f32, 2>", "");
    for (domain, code) in [(D::Triangle, 0), (D::Quad, 1), (D::Isoline, 2)] {
        for (partitioning, spaced) in [
            (P::Integer, 0),
            (P::FractionalOdd, 2),
            (P::FractionalEven, 3),
        ] {
            for (output, primitives) in [
                (O::Points, 0),
                (O::Lines, 1),
                (O::TrianglesClockwise, 2),
                (O::TrianglesCounterClockwise, 3),
            ] {
                let m = naga::front::wgsl::parse_str(&text).expect("parses");
                let program = HullProgram {
                    control_point: function(&m, "control_point"),
                    patch_constant: Some(function(&m, "constants")),
                    domain,
                    partitioning,
                    output,
                    input_points: 3,
                    output_points: 2,
                    values: hull_values(&m),
                };
                let plain = VariantKey::default();
                let made = hull(m, &program, bare(SourceStage::Hull), &plain, &[1; 32]);
                let StageExtras::Hull {
                    domain: d,
                    partitioning: p,
                    output_primitive: o,
                    ..
                } = made.expect("made").reflection.extras
                else {
                    panic!("a hull program")
                };
                assert_eq!((d, p, o), (code, spaced, primitives));
            }
        }
    }
    let inputs = [
        (GeometryInput::Points, 1),
        (GeometryInput::Lines, 2),
        (GeometryInput::LinesAdjacency, 4),
        (GeometryInput::Triangles, 3),
        (GeometryInput::TrianglesAdjacency, 6),
    ];
    let outputs = [
        (GeometryOutput::Points, 1),
        (GeometryOutput::LineStrip, 2),
        (GeometryOutput::TriangleStrip, 3),
    ];
    for (input, taken) in inputs {
        for (output, given) in outputs {
            let m = naga::front::wgsl::parse_str(
                "var<private> place: vec4<f32>; fn emit() {} fn cut() {} fn main() { emit(); }",
            )
            .expect("parses");
            let program = GeometryProgram {
                main: function(&m, "main"),
                emit: vec![function(&m, "emit")],
                cut: function(&m, "cut"),
                input,
                output,
                max_vertices: 9,
                instances: 5,
                values: Values(&m, Vec::new())
                    .built(true, false, &[("place", BuiltIn::Position)])
                    .1,
            };
            let plain = VariantKey::default();
            let made = geometry(m, &program, bare(SourceStage::Geometry), &plain, &[1; 32]);
            let made = made.expect("made").reflection;
            assert_eq!(made.stage, SourceStage::Geometry);
            assert_eq!(
                made.extras,
                StageExtras::Geometry {
                    input_vertices: taken,
                    max_output_vertices: 9,
                    output_vertices: given,
                    instances: 5,
                    streams: 1,
                }
            );
        }
    }
}

/// A geometry program's built-ins are its own: the instance it runs as, and the layer, the viewport and the clip
/// distances of the vertices it emits, which its records hold after its values; an output of its second stream is that
/// stream's.
#[test]
fn a_geometry_programs_built_ins_are_read_and_written() {
    let m = naga::front::wgsl::parse_str(
        "var<private> instance: i32;
         var<private> primitive: u32;
         var<private> place: vec4<f32>;
         var<private> second_place: vec4<f32>;
         var<private> colour: vec3<f32>;
         var<private> second: vec2<u32>;
         var<private> layer: u32;
         var<private> viewport: i32;
         var<private> clip: array<f32, 5>;
         @compute @workgroup_size(1) fn own() {}
         fn emit_first() {}
         fn emit_second() {}
         fn cut() {}
         fn main() {
             place = vec4<f32>(1.0, 2.0, f32(primitive), f32(instance));
             second_place = place + 8.0;
             colour = vec3<f32>(3.0, 4.0, 5.0);
             second = vec2<u32>(primitive, 60u);
             layer = u32(instance) + 20u;
             viewport = instance + 30;
             clip = array<f32, 5>(0.5, 1.5, 2.5, 3.5, 4.5);
             emit_first();
             emit_second();
         }",
    )
    .expect("parses");
    let mut values = Values(&m, Vec::new())
        .at(true, false, &[("colour", 3, 0), ("second", 2, 1)])
        .built(
            true,
            false,
            &[
                ("layer", BuiltIn::Layer),
                ("viewport", BuiltIn::ViewportIndex),
                ("clip", BuiltIn::ClipDistance),
                ("place", BuiltIn::Position),
                ("second_place", BuiltIn::Position),
            ],
        )
        .built(
            false,
            false,
            &[
                ("instance", BuiltIn::GeometryInstance),
                ("primitive", BuiltIn::PrimitiveId),
            ],
        )
        .1;
    for name in ["second", "second_place"] {
        let of = variable(&m, name);
        let mut own = values.iter_mut().filter(|v| v.variable == of);
        own.next().expect("a value").stream = 1;
    }
    let program = GeometryProgram {
        main: function(&m, "main"),
        emit: vec![function(&m, "emit_first"), function(&m, "emit_second")],
        cut: function(&m, "cut"),
        input: GeometryInput::Points,
        output: GeometryOutput::Points,
        max_vertices: 1,
        instances: 2,
        values,
    };
    let plain = VariantKey::default();
    let made = geometry(m, &program, other_stages(), &plain, &[1; 32]).expect("made");
    assert_eq!(made.reflection.stage, SourceStage::Geometry);
    let m = &made.modules[0].module;
    assert_eq!(m.entry_points.len(), 1);
    let (primitives, instances, runs) = (3, 2, 2);
    // Of each stream: a vertex's slots for each run, the position, locations 2 and 3, the layer and viewport, and two
    // of clip distances.
    let words = 2 * primitives * instances * runs * 6 * 4;
    let mut block = [77; word::COUNT_OF as usize];
    for (w, v) in [
        (word::PRIMITIVES, primitives),
        (word::INSTANCES, instances),
        (word::COUNT, 19),
        (word::STRIP, 0),
        (word::LISTED, 0),
        (word::LISTED_TOTAL, 0),
        (word::INDEX_BASE, words),
    ] {
        block[w as usize] = v;
    }
    let mut left = parts(u, &vec![UNTOUCHED; words as usize + 100]);
    let mut want = [Vec::new(), Vec::new()];
    for instance in 0..instances {
        for x in 0..primitives * runs {
            let mut machine = Machine::new(m);
            machine.set(VALUES, parts(u, &block));
            machine.set(crate::stage::LIST_VARIABLE, parts(u, &[0; 8]));
            machine.set(POINTS, Value::Parts(vec![parts(u, &[0; 4]); 8]));
            machine.set(RECORDS, Value::Parts(vec![parts(u, &[0; 4]); 40]));
            machine.set("stage_geometry", left);
            machine.enter(vec![parts(u, &[x, instance, 0])]);
            left = machine.global("stage_geometry").clone();
            let (primitive, run) = (x / runs, x % runs);
            let f = |v: [f32; 4]| v.map(f32::to_bits);
            let place = [1.0, 2.0, primitive as f32, run as f32];
            want[0].push([
                f(place),
                [0; 4],
                f([3.0, 4.0, 5.0, 0.0]),
                [run + 20, run + 30, 0, 0],
                f([0.5, 1.5, 2.5, 3.5]),
                f([4.5, 0.0, 0.0, 0.0]),
            ]);
            want[1].push([
                f(place.map(|v| v + 8.0)),
                [0, primitive, 60, 0],
                [0; 4],
                [0; 4],
                [0; 4],
                [0; 4],
            ]);
        }
    }
    let got = left.words();
    let want: Vec<u32> = want.concat().concat().concat();
    assert_eq!(got[..words as usize], want);
    let outputs = made.reflection.outputs.iter();
    let outputs: Vec<_> = outputs
        .map(|v| (v.system, v.location, v.mask, v.stream))
        .collect();
    use SystemValue as S;
    assert_eq!(
        outputs,
        [
            (None, 3, 0b0111, 0),
            (None, 2, 0b0110, 1),
            (Some(S::RenderTargetArrayIndex), 0, 1, 0),
            (Some(S::ViewportArrayIndex), 0, 1, 0),
            (Some(S::ClipDistance), 0, 0b1111, 0),
            (Some(S::ClipDistance), 0, 0b0001, 0),
            (Some(S::Position), 0, 0b1111, 0),
            (Some(S::Position), 0, 0b1111, 1),
        ]
    );
}

/// A domain program after [`hull_text`]'s, reading everything it can.
const DOMAIN: &str = "
    var<private> position_in: array<vec4<f32>, 2>;
    var<private> c_in: array<vec2<f32>, 2>;
    var<private> d_in: array<i32, 2>;
    var<private> rows_in: array<array<vec3<u32>, 2>, 2>;
    var<private> missing: array<vec2<f32>, 2>;
    var<private> sum: f32;
    var<private> pair: vec2<u32>;
    var<private> rows_patch: array<vec2<i32>, 2>;
    var<private> missing_patch: vec4<u32>;
    var<private> outer: array<f32, 4>;
    var<private> inner: f32;
    var<private> coordinate: vec3<f32>;
    var<private> primitive: i32;
    var<private> count: i32;
    @vertex fn own() -> @builtin(position) vec4<f32> { return vec4<f32>(coordinate, inner); }";

/// A domain program's inputs, for each point the tessellator made: the location the point has, its third component what is
/// left of one in a triangle and zero in a quad; the number of its primitive; and of the patch it names the control
/// points' values, the patch's own and the factors, zero where the hull program writes none.
#[test]
fn a_domain_programs_inputs_are_its_points_and_its_patchs() {
    for (domain_of, triangle) in [
        (TessellationDomain::Triangle, true),
        (TessellationDomain::Quad, false),
        (TessellationDomain::Isoline, false),
    ] {
        let m = naga::front::wgsl::parse_str(DOMAIN).expect("parses");
        let values = Values(&m, Vec::new())
            .built(
                false,
                true,
                &[
                    ("outer", BuiltIn::OuterFactors),
                    ("inner", BuiltIn::InnerFactors),
                ],
            )
            .built(
                false,
                false,
                &[
                    ("coordinate", BuiltIn::TessellationCoordinate),
                    ("position_in", BuiltIn::Position),
                    ("primitive", BuiltIn::PrimitiveId),
                    ("count", BuiltIn::ControlPointCount),
                ],
            )
            .at(
                false,
                false,
                &[
                    ("rows_in", 9, 0),
                    ("c_in", 3, 2),
                    ("d_in", 3, 0),
                    ("missing", 11, 1),
                ],
            )
            .at(
                false,
                true,
                &[
                    ("rows_patch", 5, 1),
                    ("sum", 1, 3),
                    ("pair", 0, 0),
                    ("missing_patch", 7, 0),
                ],
            )
            .1;
        let program = DomainProgram {
            domain: domain_of,
            input_points: 2,
            values,
        };
        let plain = VariantKey::default();
        let made = domain(m, &program, other_stages(), &plain, &[1; 32]).expect("made");
        // What it reads is the helper's, not a stage's before it.
        assert_eq!(made.reflection.stage, SourceStage::Domain);
        assert_eq!(made.reflection.inputs, []);
        // Its outputs are its entry point's, as its route reflected them.
        assert_eq!(made.reflection.outputs, other_stages().outputs);
        let extras = StageExtras::Domain {
            domain: domain_code(domain_of),
            input_control_points: 2,
        };
        assert_eq!(made.reflection.extras, extras);
        let m = &made.modules[0].module;
        assert_eq!(m.entry_points[0].name, crate::ENTRY_POINT);
        crate::validate(m).expect("validates");

        let (point_words, own) = (16, 32);
        let factor_base = own + 16;
        let patch_words = factor_base + 8;
        let mut patches = header(
            [patch_words, point_words, own, factor_base],
            &[(3, 0), (9, 1), (10, 2)],
            &[(0, 0), (1, 1), (5, 2), (6, 3)],
            3,
        );
        patches.extend((0..3 * patch_words).map(|w| 40_000 + w));
        // Points of patches 2, 0 and 1, numbered 5, 6 and 7 in their instance.
        let points = [
            (0.25f32, 0.5f32, 2, 5),
            (0.75, 0.125, 0, 6),
            (1.0, 0.0, 1, 7),
        ];
        let slots = points.map(|(x, y, patch, n)| parts(u, &[x.to_bits(), y.to_bits(), patch, n]));
        for (vertex, (x, y, patch, n)) in points.into_iter().enumerate() {
            let mut machine = Machine::new(m);
            machine.set(PATCHES, parts(u, &patches));
            machine.set(POINTS, Value::Parts(slots.to_vec()));
            machine.enter(vec![u(vertex as u32)]);
            let word = |w: u32| 40_000 + patch * patch_words + w;
            let slot = |p: u32, s: u32, c: core::ops::Range<u32>| -> Vec<u32> {
                c.map(|c| word(p * point_words + 4 * s + c)).collect()
            };
            let own = |s: u32, c: core::ops::Range<u32>| -> Vec<u32> {
                c.map(|c| word(own + 4 * s + c)).collect()
            };
            let z = if triangle { 1.0 - x - y } else { 0.0 };
            let want = BTreeMap::from([
                ("coordinate", [x, y, z].map(f32::to_bits).to_vec()),
                ("primitive", vec![n]),
                ("count", vec![2]),
                ("position_in", [slot(0, 3, 0..4), slot(1, 3, 0..4)].concat()),
                ("c_in", [slot(0, 0, 2..4), slot(1, 0, 2..4)].concat()),
                ("d_in", [slot(0, 0, 0..1), slot(1, 0, 0..1)].concat()),
                (
                    "rows_in",
                    [(0, 1), (0, 2), (1, 1), (1, 2)]
                        .map(|(p, s)| slot(p, s, 0..3))
                        .concat(),
                ),
                ("missing", vec![0; 4]),
                ("sum", own(1, 3..4)),
                ("pair", own(0, 0..2)),
                ("rows_patch", [own(2, 1..3), own(3, 1..3)].concat()),
                ("missing_patch", vec![0; 4]),
                ("outer", (0..4).map(|f| word(factor_base + f)).collect()),
                ("inner", vec![word(factor_base + 4)]),
            ]);
            for (name, want) in want {
                let got = machine.global(name).words();
                assert_eq!(got, want, "{name} of point {vertex}, {domain_of:?}");
            }
        }
    }
}

/// What a domain program hands over that it cannot have is refused: an output among the values, which its entry point gives.
#[test]
fn a_domain_programs_outputs_are_its_entry_points() {
    let m = naga::front::wgsl::parse_str(DOMAIN).expect("parses");
    let value = |output| {
        Values(&m, Vec::new())
            .at(output, false, &[("c_in", 3, 2)])
            .1
            .remove(0)
    };
    let made = |outputs: &[bool]| {
        let program = DomainProgram {
            domain: TessellationDomain::Triangle,
            input_points: 2,
            values: outputs.iter().map(|&output| value(output)).collect(),
        };
        let (variant, bare) = (VariantKey::default(), bare(SourceStage::Domain));
        domain(m.clone(), &program, bare, &variant, &[1; 32]).map(|_| ())
    };
    let refused = Err(ConvertError::Unsupported(crate::refusal::DOMAIN_INPUT));
    for outputs in [&[true][..], &[true, false], &[false, true]] {
        assert_eq!(made(outputs), refused, "{outputs:?}");
    }
}

/// A program of each stage made as `variant` asks: its module, or why not. It samples one of two pictures.
fn made(
    stage: SourceStage,
    variant: &VariantKey,
    stream: u32,
    emits: usize,
) -> Result<Module, ConvertError> {
    use wcontainers_gpu::reflect::{SLOT_KINDS, SlotKind};
    let [pictures, filtering] =
        [SlotKind::Texture, SlotKind::Sampler].map(|k| SLOT_KINDS[k as usize].first_binding);
    let mut m = naga::front::wgsl::parse_str(&alloc::format!(
        "enable wgpu_binding_array;
         @group(0) @binding({pictures}) var pictures: binding_array<texture_2d<f32>, 2>;
         @group(0) @binding({filtering}) var filtering: sampler;
         var<private> place: vec4<f32>;
         var<private> factors: array<f32, 4>;
         fn picked() -> vec4<f32> {{
             return textureSampleLevel(pictures[u32(place.x)], filtering, place.yz, 0.0);
         }}
         fn main() {{ place = picked(); }}
         fn nothing() {{}}
         @vertex fn own() -> @builtin(position) vec4<f32> {{ return picked(); }}",
    ))
    .expect("parses");
    if stage != SourceStage::Domain {
        m.entry_points.clear();
    }
    let key = &[1; 32];
    let (main, nothing) = (function(&m, "main"), function(&m, "nothing"));
    let made = match stage {
        SourceStage::Geometry => {
            let place = [("place", BuiltIn::Position)];
            let mut values = Values(&m, Vec::new()).built(true, false, &place).1;
            values[0].stream = stream;
            let program = GeometryProgram {
                main,
                emit: vec![nothing; emits],
                cut: nothing,
                input: GeometryInput::Points,
                output: GeometryOutput::Points,
                max_vertices: 1,
                instances: 1,
                values,
            };
            geometry(m, &program, bare(stage), variant, key)
        }
        SourceStage::Hull => {
            let factors = [("factors", BuiltIn::OuterFactors)];
            let program = HullProgram {
                control_point: main,
                patch_constant: None,
                domain: TessellationDomain::Quad,
                partitioning: Partitioning::Integer,
                output: TessellatorOutput::Points,
                input_points: 1,
                output_points: 1,
                values: Values(&m, Vec::new()).built(true, true, &factors).1,
            };
            hull(m, &program, bare(stage), variant, key)
        }
        _ => {
            let program = DomainProgram {
                domain: TessellationDomain::Quad,
                input_points: 1,
                values: Vec::new(),
            };
            domain(m, &program, bare(stage), variant, key)
        }
    };
    made.map(|c| c.modules.into_iter().next().expect("a module").module)
}

/// Each stage's form takes the rewrites every converted program takes: an array of textures becomes a texture an element,
/// and what the converter does not build, or a stage does not have, is refused by name.
#[test]
fn each_stages_form_is_rewritten_as_every_program_is() {
    use crate::refusal::{GEOMETRY_VARIANT, PROVOKING_REWRITE};
    let asked = |flags| VariantKey {
        flags,
        ..VariantKey::default()
    };
    let unsupported = |name| Some(ConvertError::Unsupported(name));
    let outside = ConvertError::Malformed(crate::REPLAY_OUTSIDE_GEOMETRY.into());
    for (stage, flag, refused) in [
        (
            SourceStage::Geometry,
            VariantFlags::VIEWPORT_ADJUST,
            unsupported(GEOMETRY_VARIANT),
        ),
        (
            SourceStage::Hull,
            VariantFlags::GEOMETRY_REPLAY,
            Some(outside.clone()),
        ),
        (
            SourceStage::Domain,
            VariantFlags::GEOMETRY_REPLAY,
            Some(outside),
        ),
    ] {
        let m = made(stage, &VariantKey::default(), 0, 1).unwrap_or_else(|e| panic!("{e}"));
        let of = |g: &GlobalVariable| m.types[g.ty].inner.clone();
        let images = m
            .global_variables
            .iter()
            .filter(|(_, g)| matches!(of(g), naga::TypeInner::Image { .. }));
        assert_eq!(images.count(), 2, "{stage:?}");
        let last = asked(VariantFlags::PROVOKING_LAST);
        let got = made(stage, &last, 0, 1).err();
        assert_eq!(got, unsupported(PROVOKING_REWRITE), "{stage:?}");
        assert_eq!(made(stage, &asked(flag), 0, 1).err(), refused, "{stage:?}");
    }
}

/// A stream past Direct3D's four, named by an output or by the emit functions there are, is malformed however far past.
#[test]
fn a_stream_past_the_fourth_is_malformed() {
    let of = |stream, emits| {
        let made = made(SourceStage::Geometry, &VariantKey::default(), stream, emits);
        made.map(|_| ()).err()
    };
    let past = ConvertError::Malformed(crate::lower::geometry::STREAM_PAST_DIRECT3D.into());
    assert_eq!(of(3, 4), None);
    for (stream, emits) in [
        (4, 4),
        (63, 4),
        (64, 4),
        (u32::MAX, 4),
        (0, 5),
        (0, 64),
        (0, 65),
    ] {
        assert_eq!(of(stream, emits), Some(past.clone()), "{stream} of {emits}");
    }
}

/// A patch's header names a slot for 32 locations of its control points and 32 of its own: a hull program writing past
/// them is refused by name, for either, and one writing the last is made. What it reads is in no patch, wherever it is.
#[test]
fn a_hull_program_writes_no_location_past_the_headers() {
    let given = "outer = array<f32, 4>(1.0, 1.0, 1.0, 1.0); inner = array<f32, 2>(1.0, 1.0);";
    let text = hull_text("array<f32, 4>", "array<f32, 2>", given);
    let refused = ConvertError::Unsupported(crate::refusal::HULL_OUTPUT_LOCATION);
    for (name, last) in [
        ("c_out", 31),
        ("rows_out", 30),
        ("pair", 31),
        ("rows_patch", 30),
        ("rows_in", u32::MAX),
        ("u_in", u32::MAX),
    ] {
        let places = match last {
            u32::MAX => [(31, None), (32, None)],
            last => [(last, None), (last + 1, Some(refused.clone()))],
        };
        for (location, want) in places {
            let m = naga::front::wgsl::parse_str(&text).expect("parses");
            let mut values = hull_values(&m);
            let of = variable(&m, name);
            let value = values.iter_mut().find(|v| v.variable == of);
            value.expect("a value").place = Place::Location {
                location,
                component: 0,
            };
            let program = HullProgram {
                control_point: function(&m, "control_point"),
                patch_constant: Some(function(&m, "constants")),
                domain: TessellationDomain::Quad,
                partitioning: Partitioning::Integer,
                output: TessellatorOutput::Lines,
                input_points: 3,
                output_points: 2,
                values,
            };
            let plain = VariantKey::default();
            let made = hull(m, &program, bare(SourceStage::Hull), &plain, &[1; 32]);
            assert_eq!(made.err(), want, "{name} at {location}");
        }
    }
}

/// A value of a type no register holds, or of a kind its stage does not have, is refused by the stage's own name for it,
/// before or after one that is taken.
#[test]
fn a_value_its_stage_does_not_have_is_refused_by_name() {
    use crate::refusal::*;
    let text = "var<private> good: array<vec4<f32>, 3>;
         var<private> squares: array<mat2x2<f32>, 3>;
         var<private> flags: array<bool, 3>;
         var<private> grids: array<array<array<f32, 2>, 2>, 3>;
         var<private> number: u32;
         var<private> spot: vec4<f32>;
         fn main() {}
         fn emit() {}
         fn cut() {}
         @vertex fn own() -> @builtin(position) vec4<f32> { return vec4<f32>(0.0); }";
    let made = |stage: SourceStage, wrong: Option<(&str, bool, Place)>, last: bool| {
        let mut m = naga::front::wgsl::parse_str(text).expect("parses");
        let mut values = Values(&m, Vec::new()).at(false, false, &[("good", 1, 0)]).1;
        if let Some((name, output, place)) = wrong {
            let value = StageVariable {
                variable: variable(&m, name),
                output,
                place,
                stream: 0,
                patch: ["number", "spot"].contains(&name),
            };
            values.insert(usize::from(last), value);
        }
        let (route, plain, key) = (bare(stage), VariantKey::default(), [1; 32]);
        let main = function(&m, "main");
        let done = match stage {
            SourceStage::Geometry => {
                let program = GeometryProgram {
                    main,
                    emit: vec![function(&m, "emit")],
                    cut: function(&m, "cut"),
                    input: GeometryInput::Triangles,
                    output: GeometryOutput::Points,
                    max_vertices: 1,
                    instances: 1,
                    values,
                };
                m.entry_points.clear();
                geometry(m, &program, route, &plain, &key)
            }
            SourceStage::Hull => {
                let program = HullProgram {
                    control_point: main,
                    patch_constant: None,
                    domain: TessellationDomain::Triangle,
                    partitioning: Partitioning::Integer,
                    output: TessellatorOutput::Points,
                    input_points: 3,
                    output_points: 3,
                    values,
                };
                m.entry_points.clear();
                hull(m, &program, route, &plain, &key)
            }
            _ => {
                let program = DomainProgram {
                    domain: TessellationDomain::Triangle,
                    input_points: 3,
                    values,
                };
                domain(m, &program, route, &plain, &key)
            }
        };
        done.map(|_| ())
    };
    use SourceStage::{Domain, Geometry, Hull};
    let at = Place::Location {
        location: 2,
        component: 0,
    };
    let (layer, corner) = (
        Place::BuiltIn(BuiltIn::Layer),
        Place::BuiltIn(BuiltIn::TessellationCoordinate),
    );
    let position = Place::BuiltIn(BuiltIn::Position);
    for stage in [Geometry, Hull, Domain] {
        assert_eq!(made(stage, None, true), Ok(()), "{stage:?}");
    }
    for (stage, name, output, place, refused) in [
        (Geometry, "squares", false, at, GEOMETRY_INPUT_SHAPE),
        (Geometry, "flags", false, at, GEOMETRY_INPUT_SHAPE),
        (Geometry, "number", false, corner, GEOMETRY_INPUT),
        (Hull, "squares", false, at, HULL_INPUT_SHAPE),
        (Hull, "spot", false, at, HULL_INPUT_SHAPE),
        (Hull, "spot", false, position, HULL_INPUT_SHAPE),
        (Hull, "number", false, layer, HULL_INPUT),
        (Hull, "number", true, layer, HULL_OUTPUT),
        (Domain, "squares", false, at, DOMAIN_INPUT_SHAPE),
        (Domain, "flags", false, at, DOMAIN_INPUT_SHAPE),
        (Domain, "grids", false, at, DOMAIN_INPUT_SHAPE),
        (Domain, "number", false, layer, DOMAIN_INPUT),
    ] {
        for last in [false, true] {
            assert_eq!(
                made(stage, Some((name, output, place)), last),
                Err(ConvertError::Unsupported(refused)),
                "{stage:?} {name}, last {last}"
            );
        }
    }
}
