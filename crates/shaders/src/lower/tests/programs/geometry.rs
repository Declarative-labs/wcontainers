//! Geometry programs run whole, in their compute form (`lower/geometry.rs`) and their replay form,
//! beside the records and strips Direct3D's rules give, worked out here from `stage.rs`'s layout.

use super::*;
use crate::ir::primitive;
use crate::stage::{self, word};

/// A geometry program: what it declares and its code.
fn geometry(
    (input, output): (u64, u64),
    (max, instances): (u64, u64),
    streams: u64,
    declared: &[Row],
    code: &[Row],
) -> Program {
    let mode = |code, lits: &[u64]| op("", code, VOID, &["main"], lits);
    let mut rows = vec![
        mode(code::SET_GS_INSTANCES, &[instances]),
        mode(code::SET_GS_INPUT_PRIMITIVE, &[input]),
        mode(code::SET_GS_OUTPUT_VERTICES, &[max]),
        mode(code::SET_GS_OUTPUT_PRIMITIVE, &[output, streams]),
    ];
    rows.extend_from_slice(declared);
    program(ir::stage::GEOMETRY, &rows, code)
}

fn declared(name: &str, code: u16, ty: Ty, lits: &[u64]) -> Row {
    op(name, code, ty, &["main"], lits)
}

/// The values block: every word 77, which nothing may read, but those given.
fn block(words: &[(u32, u32)]) -> Value {
    let held = (0..word::COUNT_OF).map(|at| {
        let given = words.iter().find(|(w, _)| *w == at);
        u(given.map_or(77, |&(_, v)| v))
    });
    Value::Parts(held.collect())
}

/// The variant whose form is a vertex program replaying one corner of one output primitive.
fn replayed() -> VariantKey {
    VariantKey {
        flags: VariantFlags::GEOMETRY_REPLAY,
        ..Default::default()
    }
}

/// What word `at` of the vertex records holds.
fn record_word(at: u32) -> u32 {
    50_000 + at
}

/// The words of slot `slot` of record `record`, of records of `slots` slots.
fn slot(record: u32, slots: u32, slot: u32) -> [u32; 4] {
    core::array::from_fn(|c| record_word((record * slots + slot) * 4 + c as u32))
}

/// The width of the texture the replay form reads its records from.
const RECORDS_WIDTH: u32 = 7;

fn captured(t: &Texture) -> Value {
    match t {
        Texture::Size { level, .. } => {
            assert_eq!(level, &Some(u(0)));
            parts(u, &[RECORDS_WIDTH, 99])
        }
        Texture::Load {
            coordinate, level, ..
        } => {
            assert_eq!(level, &Some(u(0)));
            let at = coordinate.words();
            assert!(at[0] < RECORDS_WIDTH);
            let at = (at[1] * RECORDS_WIDTH + at[0]) * 4;
            parts(|c| u(record_word(at + c)), &[0, 1, 2, 3])
        }
        other => panic!("{other:?}"),
    }
}

/// The input primitives with their vertices: Direct3D's five, and patches of 1 to 32 control points.
fn inputs() -> Vec<(u64, u32)> {
    let mut all = vec![
        (primitive::POINTS, 1),
        (primitive::LINES, 2),
        (primitive::LINES_ADJ, 4),
        (primitive::TRIANGLES, 3),
        (primitive::TRIANGLES_ADJ, 6),
    ];
    all.extend([1, 2, 9, 32].map(|n| (primitive::PATCH + u64::from(n), n)));
    all
}

/// A patch has 1 to 32 control points, and a quad is no geometry input: any other is malformed.
#[test]
fn a_geometry_input_is_a_primitive_or_a_patch_of_up_to_32_points() {
    let plain = VariantKey::default();
    let made = |input| {
        let sizes = (1, 1);
        geometry((input, primitive::POINTS), sizes, 1, &[], &[returns()]).refused(&plain)
    };
    for (input, _) in inputs() {
        assert_eq!(made(input), None, "{input}");
    }
    let wrong = [
        primitive::QUADS,
        primitive::PATCH,
        primitive::PATCH + 33,
        primitive::PATCH + 40,
        1 << 40,
    ];
    for input in wrong {
        assert_eq!(made(input), broken("geometry input primitive"), "{input}");
    }
}

/// The inputs a program below declares over `n` vertices: a position, three registers' values (one
/// packed beside another, one of two rows), clip distances in three declarations, cull distances in
/// one, and the three numbers as `kind`.
fn every_input(n: u32, kind: u8) -> Vec<Row> {
    let own = |ty: Ty| Ty {
        dims: ty.dims.iter().copied().chain([n]).collect(),
        ..ty
    };
    let located = |name, ty, at: [u64; 2]| declared(name, code::DCL_INPUT, own(ty), &at);
    let built = |name, ty, which| declared(name, code::DCL_INPUT_BUILT_IN, ty, &[which]);
    vec![
        located("rows", array(U32, 2, &[2]), [5, 1]),
        located("a", ty(F32, 3), [2, 1]),
        located("b", ty(I32, 1), [2, 0]),
        built("position", own(ty(F32, 4)), builtin::POSITION),
        built("clip0", own(array(F32, 1, &[3])), builtin::CLIP_DISTANCE),
        built("cull0", own(array(F32, 1, &[2])), builtin::CULL_DISTANCE),
        built("clip1", own(ty(F32, 1)), builtin::CLIP_DISTANCE),
        built("clip2", own(array(F32, 1, &[2])), builtin::CLIP_DISTANCE),
        built("primitive", ty(kind, 1), builtin::PRIMITIVE_ID),
        built("instance", ty(kind, 1), builtin::GS_INSTANCE_ID),
        built("count", ty(kind, 1), builtin::GS_VERTEX_COUNT_IN),
    ]
}

/// What the inputs above hold where the primitive's vertices are `records`: slots of the position, of
/// registers 2, 5 and 6, two of the six clip distances and one of the cull distances.
fn check_inputs(p: &Program, machine: &Machine, records: &[u32], numbers: [u32; 2]) {
    let held = |name: &str| machine.global(&p.variable(name)).words();
    let of =
        |f: &dyn Fn(u32) -> Vec<u32>| -> Vec<u32> { records.iter().flat_map(|&r| f(r)).collect() };
    let at = |r, s| slot(r, 7, s);
    assert_eq!(held("position"), of(&|r| at(r, 0).to_vec()));
    assert_eq!(held("a"), of(&|r| at(r, 1)[1..].to_vec()));
    assert_eq!(held("b"), of(&|r| at(r, 1)[..1].to_vec()));
    assert_eq!(
        held("rows"),
        of(&|r| [&at(r, 2)[1..3], &at(r, 3)[1..3]].concat())
    );
    assert_eq!(held("clip0"), of(&|r| at(r, 4)[..3].to_vec()));
    assert_eq!(held("clip1"), of(&|r| at(r, 4)[3..].to_vec()));
    assert_eq!(held("clip2"), of(&|r| at(r, 5)[..2].to_vec()));
    assert_eq!(held("cull0"), of(&|r| at(r, 6)[..2].to_vec()));
    assert_eq!(held("primitive"), [numbers[0]]);
    assert_eq!(held("instance"), [numbers[1]]);
    assert_eq!(held("count"), [records.len() as u32]);
}

/// Each input vertex's values come from its own record, whatever the primitive: a list's primitive p
/// takes records p * n on, a strip's p on (its odd triangles their last two swapped, which keeps the
/// winding), a tessellated one the records the list names; the primitive's number, a tessellated one's
/// being its patch's, the geometry instance's and the vertex count are those of the invocation, signed
/// or not. An indexed strip made a list has its total alone listed: neither its list nor its points, a stand-in of one, is
/// read further.
#[test]
fn a_geometry_programs_inputs_are_its_vertices_records() {
    let (primitives, instances, count) = (3, 2, 100);
    for (input, n) in inputs() {
        for kind in [U32, I32] {
            let p = geometry(
                (input, primitive::POINTS),
                (1, u64::from(instances)),
                1,
                &every_input(n, kind),
                &[returns()],
            );
            let (m, _) = p.lowered(&VariantKey::default());
            for (strip, listed, total) in [(0, 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1)] {
                for x in 0..primitives * instances {
                    for api in 0..2 {
                        let (prim, gi) = (x / instances, x % instances);
                        let mut machine = Machine::new(&m);
                        machine.set(
                            "stage_values",
                            block(&[
                                (word::COUNT, count),
                                (word::PRIMITIVES, primitives),
                                (word::STRIP, strip),
                                (word::LISTED, listed),
                                (word::LISTED_TOTAL, total),
                                (word::INSTANCES, 2),
                                (word::INDEX_BASE, 1000),
                            ]),
                        );
                        // The list: a total, three unused words, then record numbers.
                        let names = |at: u32| (at * 5 + 3) % 17;
                        let named = if total == 1 { 0 } else { primitives * n };
                        let listing: Vec<u32> = [primitives * n, 88, 88, 88]
                            .into_iter()
                            .chain((0..named).map(names))
                            .collect();
                        machine.set(stage::LIST_VARIABLE, parts(u, &listing));
                        let held = if total == 1 { 1 } else { 17 };
                        let points = (0..held).map(|r| parts(u, &[0, 0, 0, 600 + r]));
                        machine.set("stage_points", Value::Parts(points.collect()));
                        let words = (0..2 * count * 7).map(|s| parts(u, &slot(0, 0, s)));
                        machine.set(stage::VERTICES_VARIABLE, Value::Parts(words.collect()));
                        machine.set("stage_geometry", parts(u, &[0; 2000]));
                        machine.enter(vec![parts(u, &[x, api, 0])]);
                        let records: Vec<u32> = (0..n)
                            .map(|k| match (strip, listed) {
                                (_, 1) => names(prim * n + k),
                                (1, _) if n == 3 && prim % 2 == 1 && k > 0 => {
                                    api * count + prim + 3 - k
                                }
                                (1, _) => api * count + prim + k,
                                _ => api * count + prim * n + k,
                            })
                            .collect();
                        let number = match listed {
                            1 => 600 + records[0],
                            _ => prim,
                        };
                        check_inputs(&p, &machine, &records, [number, gi]);
                        assert_eq!(
                            machine.past, 0,
                            "{strip} {listed} {total}: loads past an end"
                        );
                    }
                }
            }
        }
    }
}

/// The replay form reads the same inputs from the texture its records are captured into, in list order.
#[test]
fn a_replayed_programs_inputs_are_the_captured_records() {
    let (primitives, instances, max) = (3, 2, 4);
    for (input, n) in inputs() {
        let p = geometry(
            (input, primitive::LINES),
            (u64::from(max), u64::from(instances)),
            1,
            &every_input(n, I32),
            &[returns()],
        );
        let (m, _) = p.lowered(&replayed());
        // Lines of up to four vertices: three slots of two corners an invocation.
        let per = (max - 1) * 2;
        for x in 0..primitives * instances {
            for api in 0..2 {
                let mut machine = Machine::new(&m).textured(captured);
                machine.set("stage_values", block(&[(word::PRIMITIVES, primitives)]));
                let vertex = x * per + (x * 5 + api) % per;
                machine.enter(vec![u(vertex), u(api)]);
                let prim = x / instances;
                let records: Vec<u32> = (0..n).map(|k| (api * primitives + prim) * n + k).collect();
                check_inputs(&p, &machine, &records, [prim, x % instances]);
            }
        }
    }
}

/// Clip and cull distance inputs are floats, up to eight of each a vertex, a value for each of the
/// primitive's vertices; the numbers are single integers, and a register's input no boolean.
#[test]
fn geometry_inputs_of_another_shape_are_refused() {
    let taken = |code: u16, which: &[u64], types: &[Ty]| {
        let rows: Vec<Row> = types
            .iter()
            .enumerate()
            .map(|(k, ty)| declared(&format!("v{k}"), code, ty.clone(), which))
            .collect();
        geometry(
            (primitive::LINES, primitive::POINTS),
            (1, 1),
            1,
            &rows,
            &[returns()],
        )
        .refused(&VariantKey::default())
    };
    let shape = refusal(crate::refusal::GEOMETRY_INPUT_SHAPE);
    let distances = refusal(CLIP_DISTANCE_TYPE);
    let built = code::DCL_INPUT_BUILT_IN;
    let several =
        |counts: &[u32]| -> Vec<Ty> { counts.iter().map(|&n| array(F32, 1, &[n, 2])).collect() };
    for which in [builtin::CLIP_DISTANCE, builtin::CULL_DISTANCE] {
        for (types, want) in [
            (several(&[8]), None),
            (several(&[3, 5]), None),
            (several(&[9]), distances.clone()),
            (several(&[8, 1]), distances.clone()),
            (several(&[4, 4, 1]), distances.clone()),
            (vec![array(F32, 1, &[2])], None),
            (vec![array(F32, 1, &[2, 2, 2])], distances.clone()),
            (vec![array(F32, 2, &[2])], distances.clone()),
            (vec![array(U32, 1, &[2])], distances.clone()),
            (vec![array(F32, 1, &[2, 3])], shape.clone()),
        ] {
            assert_eq!(taken(built, &[which], &types), want, "{which} {types:?}");
        }
    }
    let numbers = [
        builtin::PRIMITIVE_ID,
        builtin::GS_INSTANCE_ID,
        builtin::GS_VERTEX_COUNT_IN,
    ];
    for which in numbers {
        for (ty, want) in [
            (ty(U32, 1), None),
            (ty(I32, 1), None),
            (ty(BOOL, 1), shape.clone()),
            (ty(U32, 2), shape.clone()),
            (array(U32, 1, &[2]), shape.clone()),
        ] {
            assert_eq!(
                taken(built, &[which], std::slice::from_ref(&ty)),
                want,
                "{which} {ty:?}"
            );
        }
    }
    for (ty, want) in [
        (array(F32, 4, &[2]), None),
        (array(F32, 4, &[3, 2]), None),
        (array(F32, 4, &[3]), shape.clone()),
        (array(F32, 4, &[2, 3]), shape.clone()),
        (array(F32, 4, &[2, 2, 2]), shape.clone()),
        (array(BOOL, 1, &[2]), shape.clone()),
    ] {
        assert_eq!(
            taken(code::DCL_INPUT, &[0, 0], std::slice::from_ref(&ty)),
            want,
            "{ty:?}"
        );
    }
    assert_eq!(
        taken(built, &[builtin::POSITION], &[array(F32, 4, &[2])]),
        None
    );
    assert_eq!(
        taken(built, &[builtin::POSITION], &[array(F32, 4, &[2, 2])]),
        shape
    );
}

/// The reflection gives a stage's distances as values of up to four components each.
#[test]
fn distances_are_reflected_four_a_value() {
    let input = array(F32, 1, &[6, 2]);
    let output = array(F32, 1, &[7]);
    let p = geometry(
        (primitive::LINES, primitive::POINTS),
        (1, 1),
        1,
        &[
            declared(
                "i",
                code::DCL_INPUT_BUILT_IN,
                input,
                &[builtin::CULL_DISTANCE],
            ),
            declared(
                "o",
                code::DCL_OUTPUT_BUILT_IN,
                output,
                &[builtin::CLIP_DISTANCE],
            ),
        ],
        &[returns()],
    );
    let (_, reflection) = p.lowered(&VariantKey::default());
    let masks = |values: &[StageValue]| -> Vec<(Option<SystemValue>, u8)> {
        values.iter().map(|v| (v.system, v.mask)).collect()
    };
    let (clip, cull) = (
        Some(SystemValue::ClipDistance),
        Some(SystemValue::CullDistance),
    );
    assert_eq!(masks(&reflection.inputs), [(cull, 0b1111), (cull, 0b11)]);
    assert_eq!(masks(&reflection.outputs), [(clip, 0b1111), (clip, 0b111)]);
}

/// What a program below does, in order.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Emit,
    Cut,
}
use Step::{Cut, Emit};

/// The outputs of the programs below, and the slots of the record they make, each its words by the
/// number e of the vertex emitted.
struct Outputs {
    rows: Vec<Row>,
    /// The stores before vertex e is emitted.
    stores: fn(u32) -> Vec<Row>,
    record: fn(u32) -> Vec<[u32; 4]>,
}

fn emitted_f(e: u32, k: u32) -> f32 {
    (e * 16 + k) as f32 + 0.5
}

fn emitted_u(e: u32, k: u32) -> u32 {
    e * 256 + k + 1
}

fn put(to: &str, address: &str, value: String) -> Row {
    op("", code::OUTPUT_STORE, VOID, &[to, address, &value], &[])
}

/// `count` floats of vertex `e` from its `k`th, as a constant's name.
fn several(e: u32, k: u32, count: u32) -> String {
    let each: Vec<String> = (k..k + count)
        .map(|k| format!("{:?}f", emitted_f(e, k)))
        .collect();
    each.join(",")
}

/// Every kind of output: a position, registers holding one value, values of several types, and rows;
/// a layer and a viewport of either signedness, clip and cull distances and the primitive's number.
fn every_output(cull: bool) -> Outputs {
    let located = |name, ty, at: [u64; 2]| declared(name, code::DCL_OUTPUT, ty, &at);
    let built = |name, ty, which| declared(name, code::DCL_OUTPUT_BUILT_IN, ty, &[which]);
    let mut rows = vec![
        located("yes", ty(BOOL, 1), [1, 0]),
        located("whole", ty(I32, 1), [1, 1]),
        located("part", ty(F32, 1), [1, 3]),
        located("rows", array(F32, 2, &[2]), [3, 1]),
        located("uv", ty(F32, 2), [0, 0]),
        built("position", ty(F32, 4), builtin::POSITION),
        built("number", ty(I32, 1), builtin::PRIMITIVE_ID),
        built("layer", ty(I32, 1), builtin::LAYER_INDEX),
        built("viewport", ty(U32, 1), builtin::VIEWPORT_INDEX),
        built("clip0", array(F32, 1, &[4]), builtin::CLIP_DISTANCE),
        built("clip1", ty(F32, 1), builtin::CLIP_DISTANCE),
    ];
    if !cull {
        return Outputs {
            rows,
            stores: every_store,
            record: |e| every_slot(e)[..9].to_vec(),
        };
    }
    rows.push(built("cull0", array(F32, 1, &[2]), builtin::CULL_DISTANCE));
    Outputs {
        rows,
        stores: |e| {
            let mut rows = every_store(e);
            rows.extend([20, 21].map(|k| put("cull0", &format!("{}", k - 20), several(e, k, 1))));
            rows
        },
        record: every_slot,
    }
}

fn every_store(e: u32) -> Vec<Row> {
    let integer = |k| emitted_u(e, k);
    let mut rows = vec![
        op(
            "",
            code::OUTPUT_STORE,
            VOID,
            &["yes", "", ["no", "sure"][e as usize % 2]],
            &[],
        ),
        put("whole", "", format!("{}i", -(integer(1) as i32))),
        put("part", "", several(e, 2, 1)),
        put("rows", "0", several(e, 3, 2)),
        put("rows", "1", several(e, 5, 2)),
        put("uv", "", several(e, 7, 2)),
        put("position", "", several(e, 9, 4)),
        put("number", "", format!("{}i", -(integer(13) as i32))),
        put("layer", "", format!("{}i", integer(14))),
        put("viewport", "", format!("{}", integer(15))),
        put("clip1", "", several(e, 4 + 16, 1)),
    ];
    rows.extend((0..4).map(|k| put("clip0", &format!("{k}"), several(e, 16 + k, 1))));
    rows
}

fn every_slot(e: u32) -> Vec<[u32; 4]> {
    let v = |k| emitted_f(e, k).to_bits();
    let n = |k| emitted_u(e, k);
    vec![
        [v(9), v(10), v(11), v(12)],
        [v(7), v(8), 0, 0],
        [
            if e % 2 == 1 { u32::MAX } else { 0 },
            n(1).wrapping_neg(),
            0,
            v(2),
        ],
        [0, v(3), v(4), 0],
        [0, v(5), v(6), 0],
        [n(14), n(15), 0, 0],
        [v(16), v(17), v(18), v(19)],
        [v(20), 0, 0, 0],
        [n(13).wrapping_neg(), 0, 0, 0],
        [v(20), v(21), 0, 0],
    ]
}

/// A program giving nothing but a register, so its record has no position of its own: one that no clip
/// volume holds, (0, 0, 0, -1).
fn no_position() -> Outputs {
    Outputs {
        rows: vec![declared("uv", code::DCL_OUTPUT, ty(U32, 2), &[4, 2])],
        stores: |e| {
            vec![put(
                "uv",
                "",
                format!("{},{}", emitted_u(e, 0), emitted_u(e, 1)),
            )]
        },
        record: |e| {
            vec![
                [0, 0, 0, (-1.0f32).to_bits()],
                [0, 0, emitted_u(e, 0), emitted_u(e, 1)],
            ]
        },
    }
}

/// The program doing `steps` with `outputs`, for input points.
fn emitting(outputs: &Outputs, output: u64, max: u32, instances: u32, steps: &[Step]) -> Program {
    let mut rows = vec![
        op("no", code::CONSTANT, ty(BOOL, 1), &[], &[0]),
        op("sure", code::CONSTANT, ty(BOOL, 1), &[], &[1]),
    ];
    rows.extend_from_slice(&outputs.rows);
    let (mut code, mut e) = (Vec::new(), 0);
    for step in steps {
        match step {
            Emit => {
                code.extend((outputs.stores)(e));
                code.push(op("", code::EMIT_VERTEX, VOID, &[], &[0]));
                e += 1;
            }
            Cut => code.push(op("", code::EMIT_PRIMITIVE, VOID, &[], &[0])),
        }
    }
    code.push(returns());
    geometry(
        (primitive::POINTS, output),
        (max.into(), instances.into()),
        1,
        &rows,
        &code,
    )
}

/// Sequences of emits and cuts: strips of every length, cuts before any vertex, twice, and last, and
/// more vertices than the most declared (8).
const SEQUENCES: [&[Step]; 7] = [
    &[],
    &[Emit],
    &[Cut, Emit, Emit, Emit, Cut, Cut, Emit, Emit],
    &[Emit, Emit, Emit, Emit, Emit, Emit, Cut],
    &[Emit, Emit, Cut, Emit, Emit, Emit, Emit, Cut, Emit, Emit],
    &[Emit, Cut, Emit, Cut, Emit, Emit, Emit, Emit, Emit],
    &[
        Emit, Emit, Emit, Emit, Emit, Cut, Emit, Emit, Emit, Emit, Emit, Cut, Emit,
    ],
];
const MAX: u32 = 8;

/// The strips a sequence makes of its first [`MAX`] vertices, each a list of their numbers.
fn strips(steps: &[Step]) -> Vec<Vec<u32>> {
    let (mut strips, mut e) = (vec![Vec::new()], 0);
    for step in steps {
        match step {
            Emit if e < MAX => {
                strips.last_mut().expect("a strip").push(e);
                e += 1;
            }
            Emit => {}
            Cut => strips.push(Vec::new()),
        }
    }
    strips.retain(|s| !s.is_empty());
    strips
}

const OUTPUT_PRIMITIVES: [(u64, u32); 3] = [
    (primitive::POINTS, 1),
    (primitive::LINES, 2),
    (primitive::TRIANGLES, 3),
];

const UNTOUCHED: u32 = 0xdead_beef;

/// In the compute form each invocation writes the vertices it emits, no more than it declares, to
/// records of its own, and the strips joining them to index slots of its own, a restart between two
/// strips and in every slot left; a point left out lies outside the clip volume; an invocation past the
/// primitives does nothing, and one past those listed closes its slots without running.
#[test]
fn emitted_vertices_fill_the_invocations_own_slots() {
    let (primitives, instances, api_instances) = (2, 2, 2);
    for outputs in [every_output(true), every_output(false), no_position()] {
        let slots = (outputs.record)(0).len() as u32;
        for (output, corners) in OUTPUT_PRIMITIVES {
            for steps in SEQUENCES {
                let p = emitting(&outputs, output, MAX, instances, steps);
                let (m, _) = p.lowered(&VariantKey::default());
                let invocations = primitives * instances * api_instances;
                let vertex_words = invocations * MAX * slots * 4;
                let mut held = parts(
                    u,
                    &vec![UNTOUCHED; (vertex_words + invocations * 2 * MAX) as usize],
                );
                // Only the first of the two primitives is listed.
                for (listed_total, runs) in [(0, 2), (1, 1)] {
                    for (x, api) in (0..6).flat_map(|x| [(x, 0), (x, 1)]) {
                        let mut machine = Machine::new(&m);
                        machine.set(
                            "stage_values",
                            block(&[
                                (word::COUNT, 2),
                                (word::PRIMITIVES, primitives),
                                (word::STRIP, 0),
                                (word::LISTED, 0),
                                (word::LISTED_TOTAL, listed_total),
                                (word::INDEX_BASE, vertex_words),
                            ]),
                        );
                        machine.set(stage::LIST_VARIABLE, parts(u, &[1, 88, 88, 88, 0, 0]));
                        let records = vec![parts(u, &[0; 4]); 4];
                        machine.set(stage::VERTICES_VARIABLE, Value::Parts(records));
                        machine.set("stage_geometry", held);
                        machine.enter(vec![parts(u, &[x, api, 0])]);
                        held = machine.global("stage_geometry").clone();
                    }
                    let mut want = vec![UNTOUCHED; vertex_words as usize];
                    let mut indices = Vec::new();
                    for inv in 0..invocations {
                        let prim = inv % (primitives * instances) / instances;
                        let strips = if prim < runs || listed_total == 0 {
                            strips(steps)
                        } else {
                            Vec::new()
                        };
                        let emitted: Vec<u32> = strips.concat();
                        let first = inv * MAX;
                        for v in 0..MAX {
                            let at = ((first + v) * slots * 4) as usize;
                            let words = match emitted.contains(&v) {
                                true => (outputs.record)(v).concat(),
                                false if corners == 1 => {
                                    [2.0f32, 0.0, 0.0, 1.0].map(f32::to_bits).to_vec()
                                }
                                false => Vec::new(),
                            };
                            want[at..at + words.len()].copy_from_slice(&words);
                        }
                        let mut own: Vec<u32> = Vec::new();
                        // Points have no strips: a cut writes no restart.
                        let joined = if corners == 1 { vec![emitted] } else { strips };
                        for (k, strip) in joined.iter().enumerate() {
                            own.extend(strip.iter().map(|v| first + v));
                            let last = k + 1 == joined.len();
                            if !last {
                                own.push(u32::MAX);
                            }
                        }
                        own.resize(2 * MAX as usize, u32::MAX);
                        indices.extend(own);
                    }
                    want.extend(indices);
                    let got = held.words();
                    assert_eq!(got.len(), want.len());
                    for (at, (&got, want)) in got.iter().zip(want).enumerate() {
                        assert_eq!(
                            got, want,
                            "word {at}, {output}, {steps:?}, listed {listed_total}"
                        );
                    }
                    held = parts(u, &vec![UNTOUCHED; got.len()]);
                }
            }
        }
    }
}

/// In the replay form the vertex program's vertex v draws corner v % c of output primitive slot v / c:
/// the vertices from the slot's own on, whole where they lie in one strip, an odd triangle's last two
/// swapped; the corner's record is passed on flat, a slot a location, then whether the primitive is
/// whole, and the position is the vertex's, or outside every clip volume where it is not.
#[test]
fn a_replayed_corner_keeps_its_vertex_of_its_primitive() {
    let outside = [0, 0, 0, (-1.0f32).to_bits()];
    for outputs in [every_output(false), no_position()] {
        let slots = (outputs.record)(0).len();
        for (output, corners) in OUTPUT_PRIMITIVES {
            for steps in SEQUENCES {
                let p = emitting(&outputs, output, MAX, 1, steps);
                let (m, _) = p.lowered(&replayed());
                let strips = strips(steps);
                let units = MAX - corners + 1;
                for v in 0..units * corners {
                    let (first, corner) = (v / corners, v % corners);
                    let mut machine = Machine::new(&m).textured(captured);
                    // One stream: which is replayed is not asked.
                    machine.set("stage_values", block(&[(word::PRIMITIVES, 1)]));
                    let End::Returned(Some(out)) = machine.enter(vec![u(v), u(0)]) else {
                        panic!("a vertex program gives its outputs")
                    };
                    let strip = strips.iter().find(|s| s.contains(&first));
                    let whole = strip.filter(|s| s.contains(&(first + corners - 1)));
                    let out = out.list();
                    assert_eq!(out.len(), slots + 2);
                    let what = format!("{output} corner {corner} of slot {first}, {steps:?}");
                    assert_eq!(out[slots], u(whole.is_some().into()), "{what}");
                    let Some(strip) = whole else {
                        assert_eq!(out[slots + 1].words(), outside, "{what}");
                        assert_eq!(out[0].words(), outside, "{what}");
                        continue;
                    };
                    let odd = corners == 3 && (first - strip[0]) % 2 == 1;
                    let vertex = first + if odd { (3 - corner) % 3 } else { corner };
                    let record = (outputs.record)(vertex);
                    for (slot, words) in out.iter().zip(&record) {
                        assert_eq!(slot.words(), words, "{what}");
                    }
                    assert_eq!(out[slots + 1].words(), record[0], "{what}");
                }
            }
        }
    }
}

/// Points of three streams: each stream's vertices lie after those of every invocation of the streams
/// before it, holding that stream's outputs alone, the drawn stream's layer and distances zero in the
/// others; the replay form keeps the vertices of the stream it is asked for.
#[test]
fn each_stream_has_slots_of_its_own() {
    let built =
        |name, ty, which, stream| declared(name, code::DCL_OUTPUT_BUILT_IN, ty, &[which, stream]);
    let located = |name, at, stream| declared(name, code::DCL_OUTPUT, ty(U32, 1), &[at, 0, stream]);
    let rows = [
        built("p0", ty(F32, 4), builtin::POSITION, 0),
        built("p2", ty(F32, 4), builtin::POSITION, 2),
        built("layer", ty(U32, 1), builtin::LAYER_INDEX, 0),
        built("clip", array(F32, 1, &[2]), builtin::CLIP_DISTANCE, 0),
        built("number", ty(U32, 1), builtin::PRIMITIVE_ID, 0),
        located("a", 0, 0),
        located("b", 1, 1),
        located("c", 0, 2),
    ];
    // Vertex e of the program goes to stream STREAMS[e].
    const STREAMS: [u32; 7] = [2, 0, 1, 2, 2, 0, 2];
    const MOST: u32 = 3;
    let mut code = Vec::new();
    for (e, stream) in (0..).zip(STREAMS) {
        code.extend([
            put("p0", "", several(e, 0, 4)),
            put("p2", "", several(e, 4, 4)),
            put("layer", "", format!("{}", emitted_u(e, 0))),
            put("clip", "0", several(e, 8, 1)),
            put("clip", "1", several(e, 9, 1)),
            put("number", "", format!("{}", emitted_u(e, 1))),
            put("a", "", format!("{}", emitted_u(e, 2))),
            put("b", "", format!("{}", emitted_u(e, 3))),
            put("c", "", format!("{}", emitted_u(e, 4))),
            op("", code::EMIT_VERTEX, VOID, &[], &[stream.into()]),
        ]);
    }
    code.push(returns());
    let record = |e: u32, stream: u32| -> Vec<[u32; 4]> {
        let v = |k| emitted_f(e, k).to_bits();
        let one = |k| [emitted_u(e, k), 0, 0, 0];
        let zero = [0; 4];
        match stream {
            0 => vec![
                [v(0), v(1), v(2), v(3)],
                one(2),
                zero,
                one(0),
                [v(8), v(9), 0, 0],
                one(1),
            ],
            1 => vec![
                [0, 0, 0, (-1.0f32).to_bits()],
                zero,
                one(3),
                zero,
                zero,
                zero,
            ],
            _ => vec![[v(4), v(5), v(6), v(7)], one(4), zero, zero, zero, zero],
        }
    };
    // The numbers of the first vertices a stream takes.
    let of = |stream: u32| -> Vec<u32> {
        let own = (0..).zip(STREAMS).filter(|&(_, s)| s == stream);
        own.map(|(e, _)| e).take(MOST as usize).collect()
    };
    let (primitives, instances, api_instances) = (2, 2, 2);
    let p = geometry(
        (primitive::POINTS, primitive::POINTS),
        (MOST.into(), instances.into()),
        0b101,
        &rows,
        &code,
    );
    let (m, _) = p.lowered(&VariantKey::default());
    let invocations = primitives * instances * api_instances;
    let base = invocations * 3 * MOST * 6 * 4;
    let mut held = parts(
        u,
        &vec![UNTOUCHED; (base + invocations * 3 * 2 * MOST) as usize],
    );
    for (x, api) in (0..4).flat_map(|x| [(x, 0), (x, 1)]) {
        let mut machine = Machine::new(&m);
        machine.set(
            "stage_values",
            block(&[
                (word::COUNT, 9),
                (word::PRIMITIVES, primitives),
                (word::INSTANCES, api_instances),
                (word::STRIP, 0),
                (word::LISTED, 0),
                (word::LISTED_TOTAL, 0),
                (word::INDEX_BASE, base),
            ]),
        );
        machine.set(stage::LIST_VARIABLE, parts(u, &[0; 6]));
        machine.set(
            stage::VERTICES_VARIABLE,
            Value::Parts(vec![parts(u, &[0; 4]); 11]),
        );
        machine.set("stage_geometry", held);
        machine.enter(vec![parts(u, &[x, api, 0])]);
        held = machine.global("stage_geometry").clone();
    }
    let got = held.words();
    for stream in 0..3 {
        for inv in 0..invocations {
            let own = stream * invocations + inv;
            let vertices = of(stream);
            for v in 0..MOST {
                let at = ((own * MOST + v) * 24) as usize;
                let want = match vertices.get(v as usize) {
                    Some(&e) => record(e, stream).concat(),
                    None => [2.0f32, 0.0, 0.0, 1.0].map(f32::to_bits).to_vec(),
                };
                assert_eq!(
                    got[at..at + want.len()],
                    want,
                    "stream {stream}, {inv}, {v}"
                );
            }
            let indices = (0..2 * MOST).map(|v| match v < vertices.len() as u32 {
                true => own * MOST + v,
                false => u32::MAX,
            });
            let at = (base + own * 2 * MOST) as usize;
            let own = &got[at..at + 2 * MOST as usize];
            assert!(
                own.iter().copied().eq(indices),
                "stream {stream}, {inv}: {own:?}"
            );
        }
    }
    let (m, _) = p.lowered(&replayed());
    for stream in 0..3 {
        for v in 0..MOST {
            let mut machine = Machine::new(&m).textured(captured);
            machine.set(
                "stage_values",
                block(&[(word::PRIMITIVES, primitives), (word::STREAM, stream)]),
            );
            let End::Returned(Some(out)) = machine.enter(vec![u(v), u(0)]) else {
                panic!("a vertex program gives its outputs")
            };
            let vertex = of(stream).get(v as usize).copied();
            assert_eq!(out.list()[6], u(vertex.is_some().into()), "{stream} {v}");
            if let Some(e) = vertex {
                let got: Vec<_> = out.list()[..6].iter().map(Value::words).collect();
                assert_eq!(got, record(e, stream), "{stream} {v}");
            }
        }
    }
}

/// Distance outputs are floats, one or an array of them.
#[test]
fn geometry_distance_outputs_are_floats() {
    for which in [builtin::CLIP_DISTANCE, builtin::CULL_DISTANCE] {
        for (ty, want) in [
            (ty(F32, 1), None),
            (array(F32, 1, &[3]), None),
            (ty(U32, 1), refusal(CLIP_DISTANCE_TYPE)),
            (array(F32, 2, &[2]), refusal(CLIP_DISTANCE_TYPE)),
            (array(F32, 1, &[2, 2]), refusal(CLIP_DISTANCE_TYPE)),
        ] {
            let p = geometry(
                (primitive::POINTS, primitive::POINTS),
                (1, 1),
                1,
                &[declared(
                    "d",
                    code::DCL_OUTPUT_BUILT_IN,
                    ty.clone(),
                    &[which],
                )],
                &[returns()],
            );
            assert_eq!(p.refused(&VariantKey::default()), want, "{which} {ty:?}");
        }
    }
}

/// A geometry program's output is a value or rows of one; rows of rows are refused by name.
#[test]
fn a_geometry_output_of_rows_of_rows_is_refused() {
    for (ty, want) in [
        (array(F32, 4, &[2]), None),
        (
            array(F32, 4, &[2, 2]),
            refusal(crate::refusal::OUTPUT_ARRAY),
        ),
    ] {
        let p = geometry(
            (primitive::POINTS, primitive::POINTS),
            (1, 1),
            1,
            &[declared("d", code::DCL_OUTPUT, ty.clone(), &[1, 0, 0])],
            &[returns()],
        );
        assert_eq!(p.refused(&VariantKey::default()), want, "{ty:?}");
    }
}

/// A geometry program's reflection: each register of an input or output of rows at its own location, each
/// system value as its semantic; the numbers a record holds are not inputs of the stage before, but the
/// primitive's, and an output of a later stream only its position and its registers.
#[test]
fn a_geometry_programs_values_are_reflected_by_register_and_semantic() {
    let (i, o) = (code::DCL_INPUT_BUILT_IN, code::DCL_OUTPUT_BUILT_IN);
    let p = geometry(
        (primitive::LINES, primitive::POINTS),
        (1, 1),
        0b11,
        &[
            declared("a", code::DCL_INPUT, array(F32, 2, &[3, 2]), &[4, 1]),
            declared("b", i, array(F32, 4, &[2]), &[builtin::POSITION]),
            declared("c", i, ty(U32, 1), &[builtin::PRIMITIVE_ID]),
            declared("d", i, ty(U32, 1), &[builtin::GS_INSTANCE_ID]),
            declared("e", i, ty(U32, 1), &[builtin::GS_VERTEX_COUNT_IN]),
            declared("f", code::DCL_OUTPUT, array(U32, 1, &[2]), &[7, 3, 0]),
            declared("g", o, ty(F32, 4), &[builtin::POSITION, 0]),
            declared("h", o, ty(U32, 1), &[builtin::LAYER_INDEX, 0]),
            declared("j", o, ty(U32, 1), &[builtin::VIEWPORT_INDEX, 0]),
            declared("k", o, ty(U32, 1), &[builtin::PRIMITIVE_ID, 0]),
            declared("l", o, ty(F32, 4), &[builtin::POSITION, 1]),
            declared("m", o, ty(U32, 1), &[builtin::LAYER_INDEX, 1]),
            declared("n", code::DCL_OUTPUT, ty(F32, 3), &[2, 0, 1]),
            named("b", "B", 2),
            named("c", "C", 3),
            named("g", "G", 5),
            named("h", "H", 6),
            named("j", "J", 7),
            named("k", "K", 8),
            named("l", "L", 9),
        ],
        &[returns()],
    );
    let (_, reflection) = p.lowered(&VariantKey::default());
    let of = |values: &[StageValue]| -> Vec<(Option<SystemValue>, u32, u8, u8)> {
        let each = values.iter();
        each.map(|v| (v.system, v.location, v.mask, v.stream))
            .collect()
    };
    // Each system value has the name and the index the program gives it.
    let names = |values: &[StageValue]| -> Vec<(String, u32)> {
        let each = values.iter().filter(|v| v.system.is_some());
        each.map(|v| (v.semantic.clone(), v.semantic_index))
            .collect()
    };
    let given = |of: &[(&str, u32)]| -> Vec<(String, u32)> {
        of.iter()
            .map(|&(name, index)| (name.into(), index))
            .collect()
    };
    assert_eq!(names(&reflection.inputs), given(&[("B", 2), ("C", 3)]));
    let rows = [("G", 5), ("H", 6), ("J", 7), ("K", 8), ("L", 9)];
    assert_eq!(names(&reflection.outputs), given(&rows));
    use SystemValue as S;
    assert_eq!(
        of(&reflection.inputs),
        [
            (None, 4, 0b110, 0),
            (None, 5, 0b110, 0),
            (None, 6, 0b110, 0),
            (Some(S::Position), 0, 0b1111, 0),
            (Some(S::PrimitiveId), 0, 1, 0),
        ]
    );
    assert_eq!(
        of(&reflection.outputs),
        [
            (None, 7, 0b1000, 0),
            (None, 8, 0b1000, 0),
            (Some(S::Position), 0, 0b1111, 0),
            (Some(S::RenderTargetArrayIndex), 0, 1, 0),
            (Some(S::ViewportArrayIndex), 0, 1, 0),
            (Some(S::PrimitiveId), 0, 1, 0),
            (Some(S::Position), 0, 0b1111, 1),
            (None, 2, 0b111, 1),
        ]
    );
}

/// Direct3D has four streams, and several of points alone; the tessellator's points are bound only for a
/// program reading its primitive's number, which they hold.
#[test]
fn streams_past_the_first_are_of_points() {
    let several = |streams: u64, output: u64| {
        geometry(
            (primitive::POINTS, output),
            (1, 1),
            streams,
            &[],
            &[returns()],
        )
        .refused(&VariantKey::default())
    };
    for output in [primitive::POINTS, primitive::LINES, primitive::TRIANGLES] {
        assert_eq!(several(0b1, output), None);
        for streams in [0b10, 0b11, 0b1000] {
            let want = match output {
                primitive::POINTS => None,
                _ => refusal(crate::refusal::GEOMETRY_STREAMS),
            };
            assert_eq!(several(streams, output), want, "{streams:b} {output}");
        }
        let past = broken(crate::lower::geometry::STREAM_PAST_DIRECT3D);
        assert_eq!(several(0b1_0000, output), past);
    }
    for (which, bound) in [
        (builtin::PRIMITIVE_ID, true),
        (builtin::GS_INSTANCE_ID, false),
    ] {
        let number = declared("n", code::DCL_INPUT_BUILT_IN, ty(U32, 1), &[which]);
        let ends = (primitive::POINTS, primitive::POINTS);
        let p = geometry(ends, (1, 1), 1, &[number], &[returns()]);
        let (m, _) = p.lowered(&VariantKey::default());
        let mut globals = m.global_variables.iter();
        let found = globals.any(|(_, g)| g.name.as_deref() == Some("stage_points"));
        assert_eq!(found, bound, "{which}");
    }
}

/// The second of two streams is replayed alone, as the first is: its vertices, none of the other's.
#[test]
fn either_of_two_streams_is_replayed() {
    let located = |name, at, stream| declared(name, code::DCL_OUTPUT, ty(U32, 1), &[at, 0, stream]);
    // Vertex e of the program goes to stream STREAMS[e].
    const STREAMS: [u32; 5] = [1, 0, 1, 1, 0];
    let mut code = Vec::new();
    for (e, stream) in (0..).zip(STREAMS) {
        code.extend([
            put("a", "", format!("{}", emitted_u(e, 2))),
            put("b", "", format!("{}", emitted_u(e, 3))),
            op("", code::EMIT_VERTEX, VOID, &[], &[stream.into()]),
        ]);
    }
    code.push(returns());
    let points = (primitive::POINTS, primitive::POINTS);
    let p = geometry(
        points,
        (3, 1),
        0b11,
        &[located("a", 0, 0), located("b", 1, 1)],
        &code,
    );
    let (m, _) = p.lowered(&replayed());
    for (stream, own) in [(0, vec![1, 4]), (1, vec![0, 2, 3])] {
        for v in 0..3 {
            let mut machine = Machine::new(&m).textured(captured);
            let values = block(&[(word::PRIMITIVES, 1), (word::STREAM, stream)]);
            machine.set("stage_values", values);
            let End::Returned(Some(out)) = machine.enter(vec![u(v), u(0)]) else {
                panic!("a vertex program gives its outputs")
            };
            let vertex = own.get(v as usize).copied();
            assert_eq!(out.list()[3], u(vertex.is_some().into()), "{stream} {v}");
            if let Some(e) = vertex {
                let mut want = [[0, 0, 0, (-1.0f32).to_bits()], [0; 4], [0; 4]];
                want[1 + stream as usize][0] = emitted_u(e, 2 + stream);
                let got: Vec<_> = out.list()[..3].iter().map(Value::words).collect();
                assert_eq!(got, want, "{stream} {v}");
            }
        }
    }
}

/// A stage's outputs are reflected each as the scalars it holds, a register's interpolated as the key asks for its location
/// and every other plainly; its compute form runs 64 invocations a workgroup.
#[test]
fn a_geometry_programs_outputs_are_interpolated_as_asked() {
    use wcontainers_gpu::reflect::Interpolation as I;
    use wcontainers_gpu::reflect::ScalarKind as K;
    let o = code::DCL_OUTPUT_BUILT_IN;
    let p = geometry(
        (primitive::POINTS, primitive::POINTS),
        (1, 1),
        1,
        &[
            declared(
                "position_in",
                code::DCL_INPUT_BUILT_IN,
                array(F32, 4, &[1]),
                &[builtin::POSITION],
            ),
            declared("a", code::DCL_OUTPUT, array(F32, 2, &[3]), &[4, 1]),
            declared("b", code::DCL_OUTPUT, ty(I32, 1), &[2, 3]),
            declared("position", o, ty(F32, 4), &[builtin::POSITION]),
            declared("clip", o, array(F32, 1, &[5]), &[builtin::CLIP_DISTANCE]),
            declared("layer", o, ty(U32, 1), &[builtin::LAYER_INDEX]),
            declared("viewport", o, ty(U32, 1), &[builtin::VIEWPORT_INDEX]),
            declared("number", o, ty(U32, 1), &[builtin::PRIMITIVE_ID]),
        ],
        &[returns()],
    );
    let (m, reflection) = p.lowered(&VariantKey {
        output_interpolation: vec![(4, I::LinearSample), (6, I::PerspectiveCentroid)],
        ..Default::default()
    });
    assert_eq!(m.entry_points[0].workgroup_size, [64, 1, 1]);
    let of = |v: &StageValue| (v.system, v.location, v.component, v.scalar, v.interpolation);
    let values: Vec<_> = reflection
        .inputs
        .iter()
        .chain(&reflection.outputs)
        .map(of)
        .collect();
    use SystemValue as S;
    assert_eq!(
        values,
        [
            (Some(S::Position), 0, 0, K::Float, I::Perspective),
            (None, 4, 1, K::Float, I::LinearSample),
            (None, 5, 1, K::Float, I::Perspective),
            (None, 6, 1, K::Float, I::PerspectiveCentroid),
            (None, 2, 3, K::Sint, I::Flat),
            (Some(S::Position), 0, 0, K::Float, I::Perspective),
            (Some(S::ClipDistance), 0, 0, K::Float, I::Perspective),
            (Some(S::ClipDistance), 0, 0, K::Float, I::Perspective),
            (Some(S::RenderTargetArrayIndex), 0, 0, K::Uint, I::Flat),
            (Some(S::ViewportArrayIndex), 0, 0, K::Uint, I::Flat),
            (Some(S::PrimitiveId), 0, 0, K::Uint, I::Flat),
        ]
    );
}

/// A program declaring no vertices to emit is malformed, and one naming no stream has its first; a built-in is one value, no
/// array but of distances.
#[test]
fn a_geometry_programs_declarations_are_whole() {
    let points = (primitive::POINTS, primitive::POINTS);
    let none = geometry(points, (0, 1), 1, &[], &[returns()]);
    let plain = VariantKey::default();
    let refused = broken("a geometry shader without its vertex count");
    assert_eq!(none.refused(&plain), refused);
    let mut p = geometry(points, (1, 1), 1, &[], &[returns()]);
    let mut ops = p.ir.ops.iter_mut();
    let output = ops.find(|o| o.code == code::SET_GS_OUTPUT_PRIMITIVE);
    output.expect("declared").lits.truncate(1);
    let (_, reflection) = p.lowered(&plain);
    let StageExtras::Geometry { streams, .. } = reflection.extras else {
        panic!("a geometry program")
    };
    assert_eq!(streams, 1);
    for which in [
        builtin::LAYER_INDEX,
        builtin::VIEWPORT_INDEX,
        builtin::PRIMITIVE_ID,
    ] {
        let rows = [declared(
            "a",
            code::DCL_OUTPUT_BUILT_IN,
            array(U32, 1, &[1]),
            &[which],
        )];
        let refused = geometry(points, (1, 1), 1, &rows, &[returns()]).refused(&plain);
        assert_eq!(refused, refusal(crate::refusal::BUILT_IN_ARRAY), "{which}");
    }
}

/// A geometry program gives one position a vertex: one of two is refused by name.
#[test]
fn a_geometry_program_gives_one_position() {
    let made = |held| {
        geometry(
            (primitive::LINES, primitive::POINTS),
            (1, 1),
            1,
            &[declared(
                "p",
                code::DCL_OUTPUT_BUILT_IN,
                held,
                &[builtin::POSITION, 0],
            )],
            &[returns()],
        )
        .refused(&VariantKey::default())
    };
    assert_eq!(made(ty(F32, 4)), None);
    let two = made(array(F32, 4, &[2]));
    assert_eq!(two, refusal(crate::refusal::BUILT_IN_ARRAY));
}
