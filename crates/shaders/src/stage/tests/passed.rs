//! The vertex programs the helper makes around an API's: the pass-through that draws records ([`passthrough_of`]), run on
//! the CPU, and the forms of a vertex program that write them, with the keys all of them are known by.

use super::routes::given_as;
use super::*;
use crate::evaluator::End;
use naga::{Interpolation as I, Sampling as S};
use wcontainers_gpu::{format::Format, reflect::LinkedValues, resource::ViewDimension};

/// The outputs of `module`'s vertex program run with `arguments`, by their bindings, its run's layer, viewport and
/// layer count `run` where it takes one.
fn outputs(module: &Module, arguments: Vec<Value>, run: Option<[u32; 3]>) -> Vec<(Binding, Value)> {
    let mut machine = Machine::new(module);
    if let Some(run) = run {
        machine.set(RUN_VARIABLE, parts(u, &run));
    }
    let End::Returned(Some(given)) = machine.enter(arguments) else {
        panic!("no outputs")
    };
    let result = module.entry_points[0].function.result.as_ref();
    let TypeInner::Struct { members, .. } = &module.types[result.expect("a result").ty].inner
    else {
        panic!("no structure")
    };
    // Each value starts at a whole four-word slot after the one before, and a scalar may end the last.
    let offsets: Vec<u32> = members.iter().map(|m| m.offset).collect();
    assert!(offsets.is_sorted_by(|a, b| a < b), "{offsets:?}");
    assert!(offsets.iter().all(|o| o % 16 == 0), "{offsets:?}");
    let bindings = members
        .iter()
        .map(|m| m.binding.clone().expect("a binding"));
    bindings.zip(given.list().iter().cloned()).collect()
}

/// Slot `n` of a record: words that say where they are from.
fn slot(n: u32) -> Value {
    parts(u, &[0, 1, 2, 3].map(|c| 0x100 * (n + 1) + c))
}

/// The words `of` of slot `n`.
fn from(n: u32, of: core::ops::Range<u32>) -> Vec<u32> {
    let words = slot(n).words();
    words[of.start as usize..of.end as usize].to_vec()
}

fn at(location: u32, interpolation: I, sampling: Option<S>) -> Binding {
    Binding::Location {
        location,
        interpolation: Some(interpolation),
        sampling,
        blend_src: None,
        per_primitive: false,
    }
}

/// A record's position, values (each its width's first components), layer and viewport, clip distances and last slot are
/// passed on as they are, at the bindings asked. The position is kept in the run of the layer and the viewport it
/// names, or in the first layer's of a layer past the run's where the pixel program reads the layer; elsewhere
/// it is outside every clip volume.
#[test]
fn a_record_is_passed_on_in_the_run_it_names() {
    let flat = |l| at(l, I::Flat, None);
    let passed = [
        (
            ScalarKind::Float,
            None,
            at(2, I::Perspective, Some(S::Center)),
        ),
        (ScalarKind::Sint, Some(VectorSize::Bi), flat(4)),
        (ScalarKind::Uint, Some(VectorSize::Quad), flat(7)),
        (
            ScalarKind::Float,
            Some(VectorSize::Tri),
            at(8, I::Linear, Some(S::Center)),
        ),
    ];
    // Slot 0 is the position, 1 to 4 the values, 5 the layer and viewport, 6 and 7 five clip distances, 8 the last.
    let extras = [
        (ExtraSlot::PrimitiveId(12), flat(12)),
        (ExtraSlot::LineEnds(13), flat(13)),
        (
            ExtraSlot::LineCoverage(14),
            at(14, I::Linear, Some(S::Center)),
        ),
    ];
    for (extra, extra_at) in extras {
        for named in [None, Some(9)] {
            let made = passthrough_of(&passed, true, 5, named, Some(extra)).expect("a program");
            crate::validate(&made).expect("validates");
            for (layer, viewport) in [(0, 0), (1, 0), (0, 2), (3, 2), (4, 2), (7, 2), (7, 0)] {
                for run in [
                    [0, 0, 4],
                    [1, 0, 4],
                    [0, 2, 4],
                    [3, 2, 4],
                    [4, 2, 4],
                    [0, 2, 9],
                ] {
                    let mut arguments: Vec<Value> = (0..9).map(slot).collect();
                    arguments[5] = parts(u, &[layer, viewport, 77, 78]);
                    let got = outputs(&made, arguments, Some(run));
                    let [run_layer, run_viewport, layers] = run;
                    let first = named.is_some() && layer >= layers && run_layer == 0;
                    let kept = viewport == run_viewport && (layer == run_layer || first);
                    let position = match kept {
                        true => from(0, 0..4),
                        false => alloc::vec![0, 0, 0, (-1.0f32).to_bits()],
                    };
                    let mut want = alloc::vec![
                        (
                            Binding::BuiltIn(BuiltIn::Position { invariant: false }),
                            position
                        ),
                        (passed[0].2.clone(), from(1, 0..1)),
                        (passed[1].2.clone(), from(2, 0..2)),
                        (passed[2].2.clone(), from(3, 0..4)),
                        (passed[3].2.clone(), from(4, 0..3)),
                        (
                            Binding::BuiltIn(BuiltIn::ClipDistances),
                            [from(6, 0..4), from(7, 0..1)].concat(),
                        ),
                        (extra_at.clone(), from(8, 0..4)),
                    ];
                    if let Some(at) = named {
                        want.push((flat(at), alloc::vec![layer]));
                    }
                    let got: Vec<_> = got.into_iter().map(|(b, v)| (b, v.words())).collect();
                    assert_eq!(got, want, "{layer} and {viewport} in {run:?}, {named:?}");
                }
            }
        }
    }
}

/// A vertex program with outputs of every width, in no order of their locations.
const WIDTHS: &str = "
    enable clip_distances;
    struct Out {
        @location(6) @interpolate(flat) c: vec3<u32>,
        @location(1) a: f32,
        @builtin(position) p: vec4<f32>,
        @builtin(clip_distances) d: array<f32, 5>,
        @location(4) @interpolate(flat) b: vec2<i32>,
    }
    @vertex fn main(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> Out {
        let v = f32(i);
        return Out(
            vec3<u32>(i, n, 8u), v + 0.5, vec4<f32>(v, 1.0, 2.0, 3.0),
            array<f32, 5>(v, 11.0, 12.0, 13.0, 14.0), vec2<i32>(-3, i32(n)),
        );
    }";

/// The record of vertex `i` of instance `n` of [`WIDTHS`]: a slot for each value in order of location, and the clip
/// distances four a slot, what no value fills zero.
fn record(i: u32, n: u32) -> Vec<u32> {
    let v = i as f32;
    let f = |values: [f32; 4]| values.map(f32::to_bits);
    let minus_three = (-3i32).cast_unsigned();
    [
        f([v, 1.0, 2.0, 3.0]),
        f([v + 0.5, 0.0, 0.0, 0.0]),
        [minus_three, n, 0, 0],
        [i, n, 8, 0],
        f([v, 11.0, 12.0, 13.0]),
        f([14.0, 0.0, 0.0, 0.0]),
    ]
    .concat()
}

/// Both forms of a vertex program write each output into its own slot: as compute, one workgroup of 64 along x for each
/// 64 vertices and an instance a row, the record of each place; for capture, flat values from location 0, then the
/// position they are drawn at. What draws them gives each output its own width and binding again.
#[test]
fn both_forms_write_each_output_into_its_slot() {
    let vs = given_as(WIDTHS);
    let source = &vs.modules[0];
    let drawn = drawn_outputs(source).expect("its outputs");
    assert_eq!(drawn.locations, [1, 4, 6]);
    assert_eq!((drawn.clip, drawn.cull), (5, 0));

    let made = vertex_as_compute(&source.module, &drawn.locations, Some((5, 0))).expect("made");
    crate::validate(&made).expect("validates");
    assert_eq!(made.entry_points[0].workgroup_size, [64, 1, 1]);
    let (count, instances) = (3, 2);
    let mut values = [0; word::COUNT_OF as usize];
    values[word::COUNT as usize] = count;
    values[word::FIRST as usize] = 10;
    values[word::FIRST_INSTANCE as usize] = 20;
    let slots = Value::Parts(alloc::vec![parts(u, &[9; 4]); 36]);
    let mut machine = Machine::new(&made);
    machine.set(VALUES_VARIABLE, parts(u, &values));
    machine.set(INDICES_VARIABLE, parts(u, &[0]));
    machine.set(VERTICES_VARIABLE, slots);
    let mut want = Vec::new();
    for n in 0..instances {
        for x in 0..count + 1 {
            machine.enter(alloc::vec![parts(u, &[x, n, 0])]);
        }
        want.extend((0..count).flat_map(|x| record(10 + x, 20 + n)));
    }
    assert_eq!(machine.global(VERTICES_VARIABLE).words(), want);

    let made = capture_program_for(&vs, &drawn.locations, (5, 0)).expect("made");
    let got = outputs(&made.module, alloc::vec![u(7), u(9)], None);
    let mut want: Vec<(Binding, Vec<u32>)> = record(7, 9)
        .chunks(4)
        .enumerate()
        .map(|(l, slot)| (at(l as u32, I::Flat, None), slot.to_vec()))
        .collect();
    let position = Binding::BuiltIn(BuiltIn::Position { invariant: false });
    want.push((position, record(7, 9)[..4].to_vec()));
    let got: Vec<_> = got.into_iter().map(|(b, v)| (b, v.words())).collect();
    assert_eq!(got, want);

    let passed = drawn.passthrough_values();
    let made = passthrough_of(&passed, false, 5, None, None).expect("made");
    let slots = record(7, 9);
    let slots = slots.chunks(4).map(|slot| parts(u, slot)).collect();
    let got: Vec<_> = outputs(&made, slots, None)
        .into_iter()
        .map(|(b, v)| (b, v.words()))
        .collect();
    let r = record(7, 9);
    let want = [
        (
            Binding::BuiltIn(BuiltIn::Position { invariant: false }),
            &r[..4],
        ),
        (at(1, I::Perspective, Some(S::Center)), &r[4..5]),
        (at(4, I::Flat, None), &r[8..10]),
        (at(6, I::Flat, None), &r[12..15]),
        (Binding::BuiltIn(BuiltIn::ClipDistances), &r[16..21]),
    ]
    .map(|(b, words)| (b, words.to_vec()));
    assert_eq!(got, want);

    // The programs of streamed vertices and of numbered ones pass on the same; the second the number too.
    let mut slots: Vec<Value> = record(7, 9).chunks(4).map(|slot| parts(u, slot)).collect();
    let of = |module: &Module, slots: Vec<Value>| -> Vec<_> {
        let got = outputs(module, slots, None).into_iter();
        got.map(|(b, v)| (b, v.words())).collect()
    };
    let streamed = streamed_programs(&vs).expect("made");
    assert_eq!(of(&streamed.passthrough.module, slots.clone()), want);
    let number = VariantKey {
        flags: VariantFlags::PRIMITIVE_ID_FROM_STAGE,
        linked: LinkedValues {
            location: 7,
            clip_distances: 5,
        },
        ..Default::default()
    };
    let at_number = primitive_id_location(&number);
    let numbered = primitive_programs(&vs, &number).expect("made");
    slots.push(parts(u, &[1234, 0, 0, 0]));
    let mut want = want.to_vec();
    want.push((at(at_number, I::Flat, None), alloc::vec![1234, 0, 0, 0]));
    assert_eq!(of(&numbered.passthrough.module, slots.clone()), want);
    let numbered = primitive_capture_programs(&vs, &number).expect("made");
    assert_eq!(of(&numbered.passthrough.module, slots), want);
}

/// The line route interpolates the slots of its float values and of the clip distances after them, in the plane of the
/// target those the program gives so, and none a whole number's or a flat one's.
#[test]
fn a_lines_slots_are_interpolated_as_their_values_are() {
    let vs = given_as(
        "enable clip_distances;
         struct Out {
             @builtin(position) p: vec4<f32>,
             @location(0) @interpolate(flat) a: u32,
             @location(2) @interpolate(linear) b: vec2<f32>,
             @location(3) @interpolate(flat) c: vec2<f32>,
             @location(5) d: vec3<f32>,
             @builtin(clip_distances) e: array<f32, 5>,
         }
         @vertex fn main() -> Out { var o: Out; return o; }",
    );
    let pixel = VariantKey {
        flags: VariantFlags::LINE_COVERAGE,
        linked: LinkedValues {
            location: 6,
            clip_distances: 5,
        },
        ..Default::default()
    };
    let made = line_programs(&vs, &pixel).expect("made");
    assert_eq!((made.interpolated, made.linear), (0b11_1010, 0b00_0010));
}

/// What a back end builds is kept by the program's key, which is of the converters' version and of all the program holds:
/// two programs that differ in the vertex program they are made of, in what they are, in the distances they write or in
/// where they write a value have two keys, and the same program has one, made again or for another route.
#[test]
fn a_program_made_here_is_known_by_its_key() {
    let other = given_as(&WIDTHS.replace("location(6)", "location(5)"));
    let pixel = |flags, location| VariantKey {
        flags,
        linked: LinkedValues {
            location,
            clip_distances: 0,
        },
        ..Default::default()
    };
    let made = || {
        let mut made = Vec::new();
        for vs in [&given_as(WIDTHS), &other] {
            for inputs in [&[][..], &[1], &[4], &[1, 4], &[4, 1]] {
                for distances in [(0, 0), (5, 0)] {
                    made.push(vertex_program_for(vs, inputs, distances).expect("made"));
                    made.push(domain_program_for(vs, inputs, distances).expect("made"));
                    made.push(capture_program_for(vs, inputs, distances).expect("made"));
                }
            }
            let streamed = streamed_programs(vs).expect("made");
            made.extend([streamed.capture, streamed.passthrough]);
            for location in [7, 8] {
                for flags in [VariantFlags::LINE_COVERAGE, VariantFlags::LINE_DIAMOND] {
                    let drawn = line_programs(vs, &pixel(flags, location)).expect("made");
                    made.extend([drawn.records, drawn.passthrough]);
                }
                let numbered = pixel(VariantFlags::PRIMITIVE_ID_FROM_STAGE, location);
                let drawn = primitive_programs(vs, &numbered).expect("made");
                made.extend([drawn.compute, drawn.passthrough]);
                let drawn = primitive_capture_programs(vs, &numbered).expect("made");
                made.extend([drawn.capture, drawn.passthrough]);
            }
            let drawn = record_programs(vs).expect("made");
            made.extend([drawn.compute, drawn.passthrough]);
        }
        let clear = |d| crate::builtin::storage_clear(Format::Rgba8Unorm, d).expect("made");
        made.extend([
            stream_program().expect("made"),
            strip_program().expect("made"),
            cull_program().expect("made"),
            geometry_cull_program().expect("made"),
            primitive_program().expect("made"),
            line_program().expect("made"),
            tessellator_program().expect("made"),
            line_replay_program(3).expect("made"),
            line_replay_program(4).expect("made"),
            primitive_replay_program(3, 2).expect("made"),
            primitive_replay_program(3, 3).expect("made"),
            clear(ViewDimension::D2),
            clear(ViewDimension::D3),
        ]);
        made.into_iter()
            .map(|m| {
                let held = postcard::to_allocvec(&(crate::CONVERTER_VERSION, &m.module)).unwrap();
                assert_eq!(m.key, *blake3::hash(&held).as_bytes());
                m.key
            })
            .collect::<Vec<_>>()
    };
    let keys = made();
    assert_eq!(keys, made());
    // Each vertex program's records and captures of five lists of locations, with and without distances; those of all its
    // outputs, and the program passing them on, which its routes share; and what passes on a line's or a number too.
    let of_a_vertex_program = 5 * 2 * 2 + 2 + 1 + 2 * 2 + 2;
    let mut distinct = keys.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), 2 * of_a_vertex_program + 13);
}

/// A domain program's patches and points, which its drawn form reads from its helper set, are read from the helper's own
/// set as compute: its other resources stay where they are, one at the same number of another set among them.
#[test]
fn a_domain_programs_patches_and_points_alone_move() {
    use wcontainers_gpu::reflect::{DOMAIN_PATCHES_BINDING, DOMAIN_POINTS_BINDING, HELPER_SET};
    let text = format!(
        "@group({HELPER_SET}) @binding({DOMAIN_PATCHES_BINDING}) var<storage, read> patches: array<u32>;
         @group({HELPER_SET}) @binding({DOMAIN_POINTS_BINDING}) var<storage, read> points: array<u32>;
         @group({HELPER_SET}) @binding(2) var<uniform> constants: vec4<u32>;
         @group(0) @binding({DOMAIN_PATCHES_BINDING}) var<storage, read> own: array<u32>;
         @group(0) @binding({DOMAIN_POINTS_BINDING}) var<storage, read> other: array<u32>;
         @vertex fn main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{
             return vec4<f32>(f32(patches[i] + points[i] + constants.x + own[i] + other[i]));
         }}"
    );
    let made = domain_module(&given_as(&text).modules[0]);
    let bound: Vec<(&str, u32, u32)> = made
        .global_variables
        .iter()
        .map(|(_, g)| {
            let at = g.binding.as_ref().expect("a binding");
            (g.name.as_deref().expect("a name"), at.group, at.binding)
        })
        .collect();
    assert_eq!(
        bound,
        [
            ("patches", STAGE_SET, PATCHES_BINDING),
            ("points", STAGE_SET, POINTS_BINDING),
            ("constants", HELPER_SET, 2),
            ("own", 0, DOMAIN_PATCHES_BINDING),
            ("other", 0, DOMAIN_POINTS_BINDING),
        ]
    );
}

/// A run of a geometry shader writing at most `max` vertices has a slot for each that can begin a primitive, and at
/// least one.
#[test]
fn a_replay_has_a_slot_for_each_primitive_a_run_can_make() {
    for (max, corners, slots) in [
        (0, 1, 1),
        (1, 1, 1),
        (5, 1, 5),
        (1, 2, 1),
        (2, 2, 1),
        (5, 2, 4),
        (1, 3, 1),
        (3, 3, 1),
        (4, 3, 2),
        (9, 3, 7),
    ] {
        assert_eq!(replay_slots(max, corners), slots, "{max} of {corners}");
    }
}

/// A vertex program without a position gives its one value unbound to the entry point placed around it, which writes it
/// where it was asked beside the position.
#[test]
fn a_value_beside_an_added_position_keeps_its_place() {
    let mut module = naga::front::wgsl::parse_str(
        "@vertex fn main(@builtin(vertex_index) i: u32) -> @location(3) @interpolate(flat) vec2<u32> {
             return vec2<u32>(i, 5u);
         }",
    )
    .expect("parses");
    clip_unpositioned(&mut module).expect("positioned");
    let (_, inner) = module.functions.iter().next().expect("the program itself");
    assert_eq!(inner.result.as_ref().expect("a value").binding, None);
    let got = outputs(&module, alloc::vec![u(6)], None);
    let got: Vec<_> = got.into_iter().map(|(b, v)| (b, v.words())).collect();
    let outside = alloc::vec![0, 0, 0, (-1.0f32).to_bits()];
    let want = [
        (at(3, I::Flat, None), alloc::vec![6, 5]),
        (
            Binding::BuiltIn(BuiltIn::Position { invariant: false }),
            outside,
        ),
    ];
    assert_eq!(got, want);
}

/// Each of several values of a program without a position is written where it was asked, the position after them.
#[test]
fn values_beside_an_added_position_keep_their_places() {
    let mut module = naga::front::wgsl::parse_str(
        "struct O { @location(3) @interpolate(flat) a: u32, @location(0) @interpolate(flat) b: vec2<u32>,
                    @location(7) @interpolate(flat) c: u32 }
         @vertex fn main(@builtin(vertex_index) i: u32) -> O { return O(i, vec2<u32>(i, 5u), 9u); }",
    )
    .expect("parses");
    clip_unpositioned(&mut module).expect("positioned");
    let got = outputs(&module, alloc::vec![u(6)], None);
    let got: Vec<_> = got.into_iter().map(|(b, v)| (b, v.words())).collect();
    let want = [
        (at(3, I::Flat, None), alloc::vec![6]),
        (at(0, I::Flat, None), alloc::vec![6, 5]),
        (at(7, I::Flat, None), alloc::vec![9]),
        (
            Binding::BuiltIn(BuiltIn::Position { invariant: false }),
            alloc::vec![0, 0, 0, (-1.0f32).to_bits()],
        ),
    ];
    assert_eq!(got, want);
}

/// A vertex program whose whole result is its position: as compute each record is that position, a slot, an instance's
/// after another's.
#[test]
fn a_position_alone_is_a_record() {
    let module = naga::front::wgsl::parse_str(
        "@vertex fn main(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> @builtin(position) vec4<f32> {
             return vec4<f32>(f32(v), f32(i), 0.25, 2.0);
         }",
    )
    .expect("parses");
    let made = vertex_as_compute(&module, &[], None).expect("made");
    crate::validate(&made).expect("validates");
    let mut values = [77; word::COUNT_OF as usize];
    values[word::COUNT as usize] = 2;
    values[word::FIRST as usize] = 5;
    values[word::FIRST_INSTANCE as usize] = 7;
    values[word::INDEX_BYTES as usize] = 0;
    values[word::LISTED_TOTAL as usize] = 0;
    let mut machine = Machine::new(&made);
    machine.set(VALUES_VARIABLE, parts(u, &values));
    machine.set(INDICES_VARIABLE, parts(u, &[0]));
    let slots = Value::Parts(alloc::vec![parts(u, &[9; 4]); 5]);
    machine.set(VERTICES_VARIABLE, slots);
    for n in 0..2 {
        for x in 0..3 {
            machine.enter(alloc::vec![parts(u, &[x, n, 0])]);
        }
    }
    let places = [[5.0f32, 7.0], [6.0, 7.0], [5.0, 8.0], [6.0, 8.0]];
    let mut want: Vec<u32> = places
        .iter()
        .flat_map(|&[v, i]| [v, i, 0.25, 2.0].map(f32::to_bits))
        .collect();
    want.extend([9; 4]);
    assert_eq!(machine.global(VERTICES_VARIABLE).words(), want);
}
