//! What a pass of the DXIL route does it does in every function and entry point, to each of several of what it changes:
//! programs of three functions and two entry points, each at the same work with numbers of its own, run on the CPU
//! ([`crate::evaluator`]) after the pass and beside what they give, worked out here.

use super::*;
use crate::evaluator::{Machine, Texture, Value, f, i, parts, u};
use alloc::format;
use alloc::vec;
use naga::{ArraySize, Literal, ResourceBinding, TypeInner};

/// The places the work stands in: three functions, then two entry points.
pub(super) const PLACES: usize = 5;
/// What each entry point runs: the first the first two functions, the second the third, each its own work last.
const RUN: [&[usize]; 2] = [&[0, 1, 3], &[2, 4]];
/// The index every place is given.
const I: u32 = 1;

/// The program whose variables are `held` and whose place n does `work(n)`, which may read `i`, an index known as it runs,
/// and writes element n of `o`.
pub(super) fn program(held: &str, work: impl Fn(usize) -> String) -> Module {
    let [one, two, three, a, b] = core::array::from_fn(work);
    let text = format!(
        "{held}
         var<workgroup> o: array<vec4<f32>, {PLACES}>;
         fn one(i: u32) {{ {one} }}
         fn two(i: u32) {{ {two} }}
         fn three(i: u32) {{ {three} }}
         @compute @workgroup_size(1) fn first_run(@builtin(local_invocation_index) i: u32) {{ one(i); two(i); {a} }}
         @compute @workgroup_size(1) fn second_run(@builtin(local_invocation_index) i: u32) {{
             // What stands here is numbered otherwise than in the first.
             let more = i ^ 3u;
             if more > 100u {{ return; }}
             three(i);
             {b}
         }}"
    );
    naga::front::wgsl::parse_str(&text).unwrap_or_else(|e| panic!("{e}: {text}"))
}

/// The binding of `image`.
fn at(m: &Module, image: Handle<GlobalVariable>) -> u32 {
    m.global_variables[image]
        .binding
        .expect("a binding")
        .binding
}

/// Runs each entry point of `m`, its variables set by `set` and its textures answered by `answer`; what each place left in
/// `o` is `want`, and each run's texture operations and machine are looked at by `seen`.
pub(super) fn run(
    m: &Module,
    set: impl Fn(&mut Machine),
    answer: impl Fn(&Module, &Texture) -> Value,
    want: impl Fn(usize) -> [f32; 4],
    seen: impl Fn(&[usize], &Machine),
) {
    crate::validate(m).unwrap_or_else(|e| panic!("{e}"));
    for (n, places) in RUN.into_iter().enumerate() {
        let mut first = m.clone();
        first.entry_points.swap(0, n);
        let mut machine = Machine::new(&first).textured(|t| answer(&first, t));
        set(&mut machine);
        machine.enter(vec![u(I)]);
        let left = machine.global("o").list();
        for (place, left) in left.iter().enumerate() {
            let own = if places.contains(&place) {
                want(place)
            } else {
                [0.0; 4]
            };
            assert_eq!(left, &parts(f, &own), "place {place} of entry {n}");
        }
        seen(places, &machine);
    }
}

/// Every plain expression `change` takes, in every function and entry point.
fn each_expression(m: &mut Module, mut change: impl FnMut(&mut Expression)) {
    let mut of = |f: &mut Function| f.expressions.iter_mut().for_each(|(_, e)| change(e));
    m.functions.iter_mut().for_each(|(_, f)| of(f));
    m.entry_points
        .iter_mut()
        .for_each(|ep| of(&mut ep.function));
}

/// Every read of a texture of one axis and every store to one takes row 0 of it.
#[test]
fn every_places_lines_are_read_and_written_in_row_zero() {
    let mut m = program(
        "@group(0) @binding(0) var line: texture_1d<f32>;
         @group(0) @binding(1) var kept: texture_storage_1d<r32float, write>;",
        |n| {
            format!(
                "o[{n}] = textureLoad(line, i32(i) + {n}, 0) + 100.0 * textureLoad(line, {n} + 10, 0);
                 textureStore(kept, {n}, vec4<f32>({n}.0));
                 textureStore(kept, i32(i) + {n} + 20, vec4<f32>({n}.5));"
            )
        },
    );
    assert_eq!(one_d::as_two_d(&mut m, &[]), Ok(()));
    let place = |coordinate: &Value| {
        let [x, 0] = coordinate.words()[..] else {
            panic!("{coordinate:?}")
        };
        x as f32
    };
    run(
        &m,
        |_| {},
        |_, t| match t {
            Texture::Load { coordinate, .. } => parts(f, &[place(coordinate); 4]),
            _ => Value::Parts(Vec::new()),
        },
        |n| [(1 + n) as f32 + 100.0 * (n + 10) as f32; 4],
        |places, machine| {
            let stored = machine.textures.iter().filter_map(|t| match t {
                Texture::Store {
                    coordinate, value, ..
                } => Some((place(coordinate), value.floats()[0])),
                _ => None,
            });
            let want = places.iter().flat_map(|&n| {
                let n = n as f32;
                [(n, n), (n + 21.0, n + 0.5)]
            });
            assert!(stored.eq(want), "{places:?}");
        },
    );
}

/// Every gather moved by texels known as the program runs is of the place moved by them, in the size of level 0.
#[test]
fn every_places_gather_is_moved_by_its_own_texels() {
    let mut m = program(
        "@group(0) @binding(0) var t: texture_2d<f32>;
         @group(0) @binding(1) var s: sampler;",
        |n| {
            format!(
                "let by = vec2<i32>(i32(i), {n} - 2);
                 let far = vec2<i32>({n}, i32(i) - 4);
                 let at = vec2<f32>(f32(i), {n}.0);
                 o[{n}] = textureGather(1, t, s, at + vec2<f32>(vec2<i32>(0) * by))
                     + textureGather(2, t, s, at + vec2<f32>(vec2<i32>(0) * far));"
            )
        },
    );
    // WGSL takes no such offset: each gather is given the vector its place multiplies by nothing, in their order.
    let moved = |f: &mut Function| {
        let nothings: Vec<_> = f
            .expressions
            .iter()
            .filter_map(|(_, e)| match *e {
                Expression::Binary {
                    op: naga::BinaryOperator::Multiply,
                    right,
                    ..
                } => Some(right),
                _ => None,
            })
            .collect();
        let gathers = f.expressions.iter_mut().filter_map(|(_, e)| match e {
            Expression::ImageSample { offset, .. } => Some(offset),
            _ => None,
        });
        for (offset, by) in gathers.zip(nothings) {
            *offset = Some(by);
        }
    };
    m.functions.iter_mut().for_each(|(_, f)| moved(f));
    m.entry_points
        .iter_mut()
        .for_each(|ep| moved(&mut ep.function));
    assert_eq!(crate::common::gather_offsets(&mut m), Ok(()));
    let place = |n: usize, by: [f32; 2]| [1.0 + by[0] / 4.0, n as f32 + by[1] / 8.0];
    run(
        &m,
        |_| {},
        |_, t| match t {
            Texture::Size { .. } => parts(u, &[4, 8]),
            _ => parts(f, &[1.0; 4]),
        },
        |_| [2.0; 4],
        |places, machine| {
            let gathered: Vec<_> = machine
                .textures
                .iter()
                .filter_map(|t| match t {
                    Texture::Sample {
                        gather,
                        coordinate,
                        offset,
                        ..
                    } => {
                        assert_eq!(offset, &None);
                        let channel = gather.expect("a gather") as u32;
                        Some((channel, coordinate.floats()))
                    }
                    _ => None,
                })
                .collect();
            let want: Vec<_> = places
                .iter()
                .flat_map(|&n| {
                    let by = place(n, [1.0, n as f32 - 2.0]);
                    let far = place(n, [n as f32, -3.0]);
                    [(1, by.to_vec()), (2, far.to_vec())]
                })
                .collect();
            assert_eq!(gathered, want);
        },
    );
}

/// The numbers a program writes for an infinity and for the one below zero, which WGSL has no number for.
const INFINITY: f32 = 1234.0;
const BELOW: f32 = 4321.0;

fn infinite(e: &mut Expression) {
    if let Expression::Literal(Literal::F32(v)) = e {
        *v = match *v {
            INFINITY => f32::INFINITY,
            BELOW => f32::NEG_INFINITY,
            v => v,
        };
    }
}

/// Every infinity a function names is read from its bits, by one function a value however many name it, and stored in the
/// variables that take it; a variable starting at nothing keeps its own.
#[test]
fn every_places_infinities_are_read_from_their_bits() {
    let mut m = program("", |n| {
        format!(
            "var held: f32 = 1234.0;
             var kept: f32;
             if i > 0u {{ kept = {n}.0; }}
             o[{n}] = vec4<f32>(1234.0, 4321.0, held, kept);
             if i > 1u {{ o[{n}].x = 4321.0; }}"
        )
    });
    each_expression(&mut m, infinite);
    assert_eq!(nonfinite::calls(&mut m), Ok(()));
    assert_eq!(m.functions.len(), 3 + 2, "a function a value");
    run(
        &m,
        |_| {},
        |_, t| panic!("{t:?}"),
        |n| [f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, n as f32],
        |_, _| {},
    );
}

/// Every private variable starting at an infinity is given it as the program starts, and the others keep what they start at;
/// one infinite variable of memory shared with others is refused by name, whichever of the variables it is.
#[test]
fn every_variable_starting_at_an_infinity_is_given_it() {
    let started = |shared: Option<&str>| {
        let mut m = naga::front::wgsl::parse_str(
            "var<private> p: f32 = 1234.0;
             var<private> q: f32 = 2.0;
             var<private> r: f32 = 4321.0;
             @fragment fn main() -> @location(0) vec4<f32> { return vec4<f32>(p, q, r, 1.0); }",
        )
        .expect("parses");
        m.global_expressions
            .iter_mut()
            .for_each(|(_, e)| infinite(e));
        for (_, v) in m.global_variables.iter_mut() {
            if v.name.as_deref() == shared {
                v.space = AddressSpace::WorkGroup;
            }
        }
        nonfinite::calls(&mut m).map(|()| m)
    };
    let m = started(None).expect("taken");
    let starts = m.global_variables.iter().map(|(_, v)| v.init.is_some());
    assert_eq!(starts.collect::<Vec<_>>(), [false, true, false]);
    let end = Machine::new(&m).enter(Vec::new());
    let want = parts(f, &[f32::INFINITY, 2.0, f32::NEG_INFINITY, 1.0]);
    assert_eq!(end, crate::evaluator::End::Returned(Some(want)));
    let refused = ConvertError::Unsupported(crate::refusal::NON_FINITE_CONSTANT);
    for shared in ["p", "r"] {
        assert_eq!(
            started(Some(shared)).err(),
            Some(refused.clone()),
            "{shared}"
        );
    }
    assert!(started(Some("q")).is_ok());
}

/// Every element of two constant buffers' views of pairs and of words is read from its own bytes, through the view of rows
/// at the buffer's binding, wherever among the views that one is declared.
#[test]
fn every_places_components_are_read_through_their_own_rows() {
    let rows = "@group(0) @binding(0) var<uniform> rows: Rows;
                @group(0) @binding(1) var<uniform> whole: Whole;";
    let views = "@group(0) @binding(1) var<uniform> words: Words;
                 @group(0) @binding(0) var<uniform> pairs: Pairs;";
    for (before, after) in [(rows, views), (views, rows)] {
        let mut m = program(
            &format!(
                "struct Pairs {{ v: array<vec2<f32>, 8> }}
                 struct Rows {{ v: array<vec4<f32>, 4> }}
                 struct Words {{ v: array<u32, 16> }}
                 struct Whole {{ v: array<vec4<u32>, 4> }}
                 struct Plain {{ v: vec4<f32> }}
                 @group(0) @binding(0) var<uniform> plain: Plain;
                 {before} {after}"
            ),
            |n| {
                format!(
                    "o[{n}] = vec4<f32>(pairs.v[i + {n}u], f32(words.v[i + {n}u]), f32(words.v[{n}u]));"
                )
            },
        );
        assert_eq!(components::rows(&mut m), Ok(()));
        run(
            &m,
            |machine| {
                let of = |first: u32| [0, 1, 2, 3].map(|r| [0, 1, 2, 3].map(|c| first + 4 * r + c));
                let held = of(100).map(|row| parts(f, &row.map(|w| w as f32)));
                machine.set("rows", Value::Parts(vec![Value::Parts(held.to_vec())]));
                let held = of(200).map(|row| parts(u, &row));
                machine.set("whole", Value::Parts(vec![Value::Parts(held.to_vec())]));
            },
            |_, t| panic!("{t:?}"),
            |n| {
                let n = n as f32;
                [102.0 + 2.0 * n, 103.0 + 2.0 * n, 201.0 + n, 200.0 + n]
            },
            |_, _| {},
        );
    }
}

/// Every plain read of a depth texture gives the depth, two zeros and one, at the place, layer and level it names.
#[test]
fn every_places_depth_is_four_floats() {
    let mut m = program(
        "@group(0) @binding(0) var d: texture_2d_array<f32>;
         @group(0) @binding(1) var s: sampler;",
        |n| {
            format!(
                "o[{n}] = 100.0 * textureLoad(d, vec2<i32>(i32(i), {n}), i32(i) + 1, 0)
                     + textureSampleLevel(d, s, vec2<f32>(f32(i), {n}.0), i32(i) + 3, 0.0);"
            )
        },
    );
    // As the reader leaves a depth texture: read as four floats, declared as a depth.
    for (h, v) in m.global_variables.iter_mut() {
        if h.index() == 0 {
            let depth = TypeInner::Image {
                dim: naga::ImageDimension::D2,
                arrayed: true,
                class: naga::ImageClass::Depth { multi: false },
            };
            v.ty = m.types.insert(
                Type {
                    name: None,
                    inner: depth,
                },
                Span::UNDEFINED,
            );
        }
    }
    assert_eq!(depth::widen(&mut m), Ok(()));
    run(
        &m,
        |_| {},
        |_, t| match t {
            Texture::Load {
                coordinate, layer, ..
            } => {
                let [x, y] = coordinate.words()[..] else {
                    panic!("{coordinate:?}")
                };
                assert_eq!((x, layer), (I, &Some(i(2))));
                f(y as f32)
            }
            Texture::Sample {
                coordinate, layer, ..
            } => {
                let [x, y] = coordinate.floats()[..] else {
                    panic!("{coordinate:?}")
                };
                assert_eq!((x, layer), (I as f32, &Some(i(4))));
                f(y + 0.5)
            }
            other => panic!("{other:?}"),
        },
        |n| [101.0 * n as f32 + 0.5, 0.0, 0.0, 101.0],
        |_, _| {},
    );
}

/// Every comparing gather takes the channel the program's gathers name.
#[test]
fn every_comparing_gather_takes_the_channel_named() {
    let mut m = program(
        "@group(0) @binding(0) var d: texture_depth_2d;
         @group(0) @binding(1) var s: sampler_comparison;",
        |n| {
            format!(
                "o[{n}] = textureGatherCompare(d, s, vec2<f32>(f32(i)), 0.5)
                     + textureGatherCompare(d, s, vec2<f32>({n}.0), 0.25);"
            )
        },
    );
    assert_eq!(depth::compared_gathers(&mut m, &[2, 2]), Ok(()));
    let mut channels = Vec::new();
    each_expression(&mut m, |e| {
        if let Expression::ImageSample { gather, .. } = e {
            channels.push(*gather);
        }
    });
    assert_eq!(channels, [Some(naga::SwizzleComponent::Z); 2 * PLACES]);
}

/// Every element of several arrays of textures, samplers and storage textures, picked by a constant or as the program runs,
/// is that element of its own array.
#[test]
fn every_places_picks_are_of_their_own_array() {
    let mut m = program(
        "enable wgpu_binding_array;
         @group(0) @binding(0) var few: binding_array<texture_2d<f32>, 2>;
         @group(0) @binding(1) var many: binding_array<texture_2d<f32>, 4>;
         @group(0) @binding(2) var kept: binding_array<texture_storage_2d<r32float, write>, 3>;
         @group(0) @binding(3) var ways: binding_array<sampler, 4>;",
        |n| {
            format!(
                "o[{n}] = textureLoad(many[3], vec2<i32>({n}, 5), 0)
                     + 100.0 * textureLoad(few[1], vec2<i32>({n}, 5), 0)
                     + 1000.0 * textureLoad(many[i + 1u], vec2<i32>({n}, 5), 0)
                     + 10000.0 * textureLoad(few[i], vec2<i32>({n}, 5), 0)
                     + 0.5 * textureSampleLevel(many[i], ways[i], vec2<f32>({n}.0), 0.0)
                     + 0.5 * textureSampleLevel(many[2], ways[i], vec2<f32>({n}.0), 0.0);
                 textureStore(kept[i], vec2<i32>({n}, 6), vec4<f32>({n}.0));
                 textureStore(kept[2], vec2<i32>({n}, 7), vec4<f32>({n}.5));
                 textureStore(kept[0], vec2<i32>({n}, 8), vec4<f32>({n}.25));"
            )
        },
    );
    // Element k of the array at binding b is bound at 10 (b + 1) + k.
    let elements = |_: &Module, array: ResourceBinding, _, size: ArraySize| {
        let ArraySize::Constant(count) = size else {
            panic!("{size:?}")
        };
        let of = |k| ResourceBinding {
            group: array.group,
            binding: 10 * (array.binding + 1) + k,
        };
        Ok((0..count.get()).map(of).collect())
    };
    let split = arrays::split_with(&mut m, elements, |_, f| Ok(f.clone()));
    assert_eq!(split, Ok(true));
    run(
        &m,
        |_| {},
        |m, t| match t {
            Texture::Load { image, .. } => parts(f, &[at(m, *image) as f32; 4]),
            Texture::Sample { image, sampler, .. } => {
                assert_eq!(at(m, *sampler), 41);
                parts(f, &[at(m, *image) as f32; 4])
            }
            _ => Value::Parts(Vec::new()),
        },
        |_| [23.0 + 1100.0 + 22000.0 + 110000.0 + 10.5 + 11.0; 4],
        |places, machine| {
            let stored = machine.textures.iter().filter_map(|t| match t {
                Texture::Store {
                    image,
                    coordinate,
                    value,
                    ..
                } => Some((at(&m, *image), coordinate.words(), value.floats()[0])),
                _ => None,
            });
            let want = places.iter().flat_map(|&n| {
                let of = |binding, y, more| (binding, vec![n as u32, y], n as f32 + more);
                [of(31, 6, 0.0), of(32, 7, 0.5), of(30, 8, 0.25)]
            });
            assert_eq!(stored.collect::<Vec<_>>(), want.collect::<Vec<_>>());
            // Every read is at its place's own coordinate, a constant that a function made for it holds.
            let read = machine.textures.iter().filter_map(|t| match t {
                Texture::Load { coordinate, .. } => Some(coordinate.words()),
                Texture::Sample { coordinate, .. } => {
                    Some(coordinate.floats().into_iter().map(|c| c as u32).collect())
                }
                _ => None,
            });
            let want = places.iter().flat_map(|&n| {
                let n = n as u32;
                [[n, 5], [n, 5], [n, 5], [n, 5], [n, n], [n, n]].map(|at| at.to_vec())
            });
            assert_eq!(read.collect::<Vec<_>>(), want.collect::<Vec<_>>());
        },
    );
}

/// An element picked as the program runs that is passed to a function is refused by name: whichever of the picks and whichever
/// of the arguments it is, and wherever the call stands, in a list of statements or in a switch.
#[test]
fn a_pick_passed_to_a_function_is_refused_wherever_it_is() {
    let split = |body: &str| {
        let mut m = naga::front::wgsl::parse_str(&format!(
            "enable wgpu_binding_array;
             @group(0) @binding(0) var few: binding_array<texture_2d<f32>, 2>;
             @group(0) @binding(1) var one: texture_2d<f32>;
             var<workgroup> o: vec4<f32>;
             fn take(t: texture_2d<f32>, x: u32, w: texture_2d<f32>) {{}}
             fn none() {{}}
             @compute @workgroup_size(1) fn main(@builtin(local_invocation_index) i: u32) {{
                 {body}
             }}"
        ))
        .unwrap_or_else(|e| panic!("{e}: {body}"));
        let elements = |_: &Module, array: ResourceBinding, _, _| {
            let of = |k| ResourceBinding {
                group: array.group,
                binding: 10 + k,
            };
            Ok((0..2u32).map(of).collect())
        };
        arrays::split_with(&mut m, elements, |_, f| Ok(f.clone())).map(|_| ())
    };
    let reads = "o += textureLoad(few[i + 1u], vec2<i32>(1), 0);";
    let refused = Err(arrays::refused());
    for call in ["take(few[i], 1u, one);", "take(one, 1u, few[i]);"] {
        for body in [
            format!("{call} {reads} none(); none();"),
            format!("{reads} none(); {call} none();"),
            format!("{reads} none(); none(); {call}"),
        ] {
            assert_eq!(split(&body), refused, "{body}");
        }
        for case in 0..3 {
            let of = |n: usize| if n == case { call } else { "none();" };
            let body = format!(
                "{reads} switch i {{
                     case 0u: {{ {} }} case 1u: {{ {} }} default: {{ {} }}
                 }}",
                of(0),
                of(1),
                of(2)
            );
            assert_eq!(split(&body), refused, "{body}");
        }
    }
    assert_eq!(split(&format!("{reads} take(one, i, one);")), Ok(()));
}

/// The blocks of two arrays of buffers, the first of four of four words and the second of two of two counters.
type Blocks = ([[u32; 4]; 4], [[u32; 2]; 2]);

const HELD: Blocks = (
    [
        [10, 11, 12, 13],
        [20, 21, 22, 23],
        [30, 31, 32, 33],
        [40, 41, 42, 43],
    ],
    [[50, 51], [60, 61]],
);

/// Every word of several arrays of buffers, reached by a constant or as the program runs, is its own buffer's: loaded, stored,
/// and counted in, each count giving what was there.
#[test]
fn every_places_buffers_are_of_their_own_array() {
    let mut m = program(
        "struct Block { v: array<u32, 4> }
         struct Count { v: array<atomic<u32>, 2> }
         @group(0) @binding(0) var<storage, read_write> b: array<Block, 4>;
         @group(0) @binding(1) var<storage, read_write> c: array<Count, 2>;",
        |n| {
            format!(
                "let x = atomicAdd(&c[i].v[0], {n}u + 1u);
                 let y = atomicOr(&c[i].v[1], 64u << {n}u);
                 b[3].v[1] += 100u;
                 b[1].v[2] += {n}u;
                 b[i + 1u].v[0] += x;
                 o[{n}] = vec4<f32>(f32(x), f32(y), f32(b[3].v[1]), f32(b[1].v[2]) + 1000.0 * f32(b[i + 1u].v[0]));"
            )
        },
    );
    let mut resources: Resources = vec![[STORAGE, 0, 0], [STORAGE, 0, 4]];
    let split = buffer_arrays::split(&mut m, &mut resources, &VariantKey::default(), |_, f| {
        Ok(f.clone())
    });
    assert_eq!(split, Ok(()));
    // The buffers of the first array are bound after the list's two, those of the second after them.
    let element = |b: &Module, binding: u32| {
        let mut all = b.global_variables.iter();
        let found = all.find(|(_, v)| v.binding.is_some_and(|at| at.binding == binding));
        found.expect("a buffer").0
    };
    // The same work done by hand, from the start of a run.
    let worked = |places: &[usize]| {
        let ((mut b, mut c), mut o) = (HELD, vec![[0.0; 4]; PLACES]);
        for &n in places {
            let (x, y) = (c[1][0], c[1][1]);
            c[1][0] += n as u32 + 1;
            c[1][1] |= 64 << n;
            b[3][1] += 100;
            b[1][2] += n as u32;
            b[2][0] += x;
            let both = b[1][2] as f32 + 1000.0 * b[2][0] as f32;
            o[n] = [x as f32, y as f32, b[3][1] as f32, both];
        }
        ((b, c), o)
    };
    let of_place = |n: usize| {
        let run = RUN.iter().find(|places| places.contains(&n));
        worked(run.expect("a run")).1[n]
    };
    run(
        &m,
        |machine| {
            for (binding, words) in (2..).zip(HELD.0) {
                let held = Value::Parts(vec![parts(u, &words)]);
                machine.globals.insert(element(&m, binding), held);
            }
            for (binding, words) in (6..).zip(HELD.1) {
                let held = Value::Parts(vec![parts(u, &words)]);
                machine.globals.insert(element(&m, binding), held);
            }
        },
        |_, t| panic!("{t:?}"),
        of_place,
        |places, machine| {
            let words = |binding| machine.globals[&element(&m, binding)].words();
            let (b, c) = worked(places).0;
            for (binding, want) in (2..).zip(b) {
                assert_eq!(words(binding), want, "{places:?}: {binding}");
            }
            for (binding, want) in (6..).zip(c) {
                assert_eq!(words(binding), want, "{places:?}: {binding}");
            }
        },
    );
}

/// A pointer into a buffer picked as the program runs is passed to no function, whichever argument it is.
#[test]
fn a_pointer_into_a_picked_buffer_is_refused_as_any_argument() {
    for given in 0..3 {
        let mut m = naga::front::wgsl::parse_str(
            "struct Block { v: array<u32, 4> }
             @group(0) @binding(0) var<storage, read_write> b: array<Block, 4>;
             fn take(x: u32, y: u32, z: u32) {}
             @compute @workgroup_size(1) fn main(@builtin(local_invocation_index) i: u32) {
                 let w = b[i].v[1];
                 take(w, w, w);
             }",
        )
        .expect("parses");
        let main = &mut m.entry_points[0].function;
        let pointer = main.expressions.iter().find_map(|(_, e)| match *e {
            Expression::Load { pointer } => Some(pointer),
            _ => None,
        });
        let call = main.body.iter_mut().find_map(|s| match s {
            Statement::Call { arguments, .. } => Some(arguments),
            _ => None,
        });
        call.expect("a call")[given] = pointer.expect("a load");
        let mut resources: Resources = vec![[STORAGE, 0, 0]];
        let split = buffer_arrays::split(&mut m, &mut resources, &VariantKey::default(), |_, f| {
            Ok(f.clone())
        });
        assert_eq!(split, Err(arrays::refused()), "argument {given}");
    }
}

/// Every function's discards make its pixel a helper from there on, not those of one function alone.
#[test]
fn every_functions_discard_makes_a_helper() {
    let flag = naga::front::spv::HELPER_INVOCATION;
    let asking = |name: &str, most: u32| {
        format!(
            "fn {name}() -> f32 {{ if x == {most}.0 {{ discard; }} return select(0.0, 1.0, {flag}); }}"
        )
    };
    let mut m = naga::front::wgsl::parse_str(&format!(
        "var<private> {flag}: bool;
         var<private> x: f32;
         {} {} {}
         @fragment fn main(@location(0) v: f32) -> @location(0) vec4<f32> {{
             x = v;
             return vec4<f32>(one(), two(), three(), 0.0);
         }}",
        asking("one", 1),
        asking("two", 2),
        asking("three", 3)
    ))
    .expect("parses");
    helper_invocations(&mut m);
    crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
    for (v, want) in [
        (1.0, [1.0, 1.0, 1.0, 0.0]),
        (2.0, [0.0, 1.0, 1.0, 0.0]),
        (3.0, [0.0, 0.0, 1.0, 0.0]),
        (4.0, [0.0; 4]),
    ] {
        let mut machine = Machine::new(&m);
        machine.demotes = true;
        let end = machine.enter(vec![f(v), u(1)]);
        let want = crate::evaluator::End::Returned(Some(parts(f, &want)));
        assert_eq!(end, want, "{v}");
    }
}

/// Every place's conversions of floats to integers are Direct3D's, by one function a size and kind however many ask for it,
/// and every place still calls the functions it called.
#[test]
fn every_places_conversions_are_direct3ds() {
    let mut m = program("", |n| {
        format!(
            "let far = 1e20 * f32(i);
             let a = vec2<i32>(vec2<f32>(far, -{n}.5));
             let b = vec2<i32>(vec2<f32>(-far, {n}.5));
             let c = u32(-far);
             let d = u32(far);
             o[{n}] = vec4<f32>(f32(a.x) / 65536.0, f32(b.x) / 65536.0 + f32(a.y + b.y), f32(c), f32(d >> 16u));"
        )
    });
    direct3d_conversions(&mut m).expect("converted");
    assert_eq!(m.functions.len(), 3 + 2, "a function a size and kind");
    let own = m.functions.iter().map(|(_, f)| f).filter(|f| {
        let name = f.name.as_deref();
        name.is_some_and(|name| ["one", "two", "three"].contains(&name))
    });
    for f in own.chain(m.entry_points.iter().map(|ep| &ep.function)) {
        let mut all = f.expressions.iter();
        let left = all.any(|(_, e)| {
            let Expression::As {
                kind,
                convert,
                expr,
            } = e
            else {
                return false;
            };
            let from = matches!(
                f.expressions[*expr],
                Expression::Compose { .. }
                    | Expression::Unary { .. }
                    | Expression::Binary {
                        op: naga::BinaryOperator::Multiply,
                        ..
                    }
            );
            *kind != ScalarKind::Float && convert.is_some() && from
        });
        assert!(!left, "{:?}", f.name);
    }
    run(
        &m,
        |_| {},
        |_, t| panic!("{t:?}"),
        // Past the range is the range's end on its side.
        |_| [32768.0, -32768.0, 0.0, 65535.0],
        |_, _| {},
    );
}

/// A built-in the common form does not have is refused by its name wherever the program reads or writes it: among its
/// arguments, or the members of one.
#[test]
fn a_refused_built_in_is_found_wherever_it_is() {
    use naga::ShaderStage as S;
    let program = |stage: S, structure: bool| {
        let (attribute, ends) = match stage {
            S::Vertex => (
                "@vertex",
                "-> @builtin(position) vec4<f32> { return vec4<f32>(); }",
            ),
            S::Fragment => (
                "@fragment",
                "-> @location(0) vec4<f32> { return vec4<f32>(); }",
            ),
            _ => ("@compute @workgroup_size(1)", "{}"),
        };
        let own = match stage {
            S::Vertex => "vertex_index",
            S::Fragment => "sample_index",
            _ => "local_invocation_index",
        };
        let inputs = ["a", "b", "c"].map(|name| format!("@builtin({own}) {name}: u32"));
        let inputs = inputs.join(", ");
        let text = match structure {
            true => format!("struct I {{ {inputs} }} {attribute} fn main(i: I) {ends}"),
            false => format!("{attribute} fn main({inputs}) {ends}"),
        };
        naga::front::wgsl::parse_str(&text).expect("parses")
    };
    for (stage, built_in, refusal) in [
        (
            S::Vertex,
            BuiltIn::PrimitiveIndex,
            crate::refusal::PRIMITIVE_ID,
        ),
        (
            S::Compute,
            BuiltIn::CullDistance,
            crate::refusal::CULL_DISTANCE,
        ),
        (
            S::Fragment,
            BuiltIn::ClipDistances,
            crate::refusal::CLIP_DISTANCE,
        ),
    ] {
        for structure in [false, true] {
            assert_eq!(
                unconverted(&program(stage, structure), &VariantKey::default()),
                Ok(())
            );
            for place in 0..3 {
                let mut m = program(stage, structure);
                let bound = Some(Binding::BuiltIn(built_in));
                let main = &mut m.entry_points[0].function;
                if structure {
                    let ty = main.arguments[0].ty;
                    let mut own = m.types[ty].clone();
                    let TypeInner::Struct { members, .. } = &mut own.inner else {
                        panic!("no struct of inputs")
                    };
                    members[place].binding = bound;
                    m.types.replace(ty, own);
                } else {
                    main.arguments[place].binding = bound;
                }
                assert_eq!(
                    unconverted(&m, &VariantKey::default()),
                    Err(ConvertError::Unsupported(refusal)),
                    "{built_in:?} {place}, in a struct {structure}"
                );
            }
        }
    }
}

/// A barrier among subgroups is refused by name wherever it stands among a function's statements.
#[test]
fn a_subgroup_barrier_is_found_among_other_statements() {
    let plain = naga::front::wgsl::parse_str(
        "var<workgroup> o: u32;
         @compute @workgroup_size(1) fn main() { o = 1u; o = 2u; o = 3u; }",
    )
    .expect("parses");
    let count = plain.entry_points[0].function.body.len();
    for place in 0..=count {
        let mut m = plain.clone();
        let mut barrier = naga::Block::new();
        barrier.push(
            Statement::ControlBarrier(naga::Barrier::SUB_GROUP),
            Span::UNDEFINED,
        );
        let body = &mut m.entry_points[0].function.body;
        body.splice(place..place, barrier);
        assert_eq!(
            unconverted(&m, &VariantKey::default()),
            Err(ConvertError::Unsupported(crate::refusal::SUBGROUP_BARRIER)),
            "{place}"
        );
    }
}

/// `m`'s type of an array of one word.
fn array_of_one(m: &mut Module) -> Handle<Type> {
    let word = m.types.insert(
        Type {
            name: None,
            inner: TypeInner::Scalar(Scalar::U32),
        },
        Span::UNDEFINED,
    );
    m.types.insert(
        Type {
            name: None,
            inner: TypeInner::Array {
                base: word,
                size: ArraySize::Constant(core::num::NonZeroU32::MIN),
                stride: 4,
            },
        },
        Span::UNDEFINED,
    )
}

/// The coverage a pixel program writes from an array of one word is that word, from whichever of its ends and whichever of
/// its variables, which start at what they started at; an array left among the outputs is refused, whichever output it is.
#[test]
fn a_coverage_is_one_word_at_every_end() {
    use crate::evaluator::End;
    let program = |outputs: &str, coverage: usize| {
        let mut m = naga::front::wgsl::parse_str(&format!(
            "struct O {{ {outputs} }}
             var<private> covered: u32 = 5u;
             var<private> other: u32 = 6u;
             @fragment fn main(@location(0) v: f32) -> O {{
                 if v > 1.0 {{ return O({}); }}
                 return O({});
             }}",
            match coverage {
                0 => "covered, vec4<f32>(v), 0.5",
                _ => "0.5, vec4<f32>(v), covered",
            },
            match coverage {
                0 => "other, vec4<f32>(-v), 0.5",
                _ => "0.5, vec4<f32>(-v), other",
            },
        ))
        .expect("parses");
        // As the reader leaves them: the coverage and the variables it comes from are arrays of one word.
        let array = array_of_one(&mut m);
        for (_, v) in m.global_variables.iter_mut() {
            v.ty = array;
        }
        let result = m.entry_points[0].function.result.as_ref();
        let result = result.expect("outputs").ty;
        let mut own = m.types[result].clone();
        let TypeInner::Struct { members, .. } = &mut own.inner else {
            panic!("no struct of outputs")
        };
        members[coverage].ty = array;
        let own = m.types.insert(own, Span::UNDEFINED);
        let main = &mut m.entry_points[0].function;
        main.result.as_mut().expect("outputs").ty = own;
        for (_, e) in main.expressions.iter_mut() {
            if let Expression::Compose { ty, .. } = e
                && *ty == result
            {
                *ty = own;
            }
        }
        m
    };
    for (outputs, coverage) in [
        (
            "@builtin(sample_mask) m: u32, @location(0) c: vec4<f32>, @builtin(frag_depth) d: f32",
            0,
        ),
        (
            "@builtin(frag_depth) d: f32, @location(0) c: vec4<f32>, @builtin(sample_mask) m: u32",
            2,
        ),
    ] {
        let mut m = program(outputs, coverage);
        assert_eq!(
            unconverted(&m, &VariantKey::default()),
            Err(ConvertError::Reader(
                "the sample mask stays an array".into()
            )),
            "output {coverage}"
        );
        sample_mask_output(&mut m);
        assert_eq!(unconverted(&m, &VariantKey::default()), Ok(()));
        crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
        for (v, mask) in [(2.0, 5), (0.5, 6)] {
            let End::Returned(Some(out)) = Machine::new(&m).enter(vec![f(v)]) else {
                panic!("no outputs")
            };
            assert_eq!(out.list()[coverage], u(mask), "{v}");
            let colour = if v > 1.0 { v } else { -v };
            assert_eq!(out.list()[1], parts(f, &[colour; 4]));
            assert_eq!(out.list()[2 - coverage], f(0.5));
        }
    }
}

/// What is known of a vertex program before anything is.
fn bare() -> Reflection {
    Reflection {
        stage: SourceStage::Vertex,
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

/// The bases no draw gives are zero, whichever of the program's inputs each is.
#[test]
fn each_base_no_draw_gives_is_zero_among_other_inputs() {
    for bases in [[0, 2], [1, 2], [0, 1]] {
        let mut m = naga::front::wgsl::parse_str(
            "@vertex fn main(@location(0) a: i32, @location(1) b: i32, @location(2) c: i32)
                 -> @builtin(position) vec4<f32> {
                 return vec4<f32>(f32(a), f32(b), f32(c), 1.0);
             }",
        )
        .expect("parses");
        let arguments = &mut m.entry_points[0].function.arguments;
        for (base, built_in) in bases
            .into_iter()
            .zip([BuiltIn::BaseVertex, BuiltIn::BaseInstance])
        {
            arguments[base].binding = Some(Binding::BuiltIn(built_in));
        }
        let mut reflection = bare();
        draw_bases(&mut m, &VariantKey::default(), &mut reflection).expect("taken");
        crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
        let end = Machine::new(&m).enter(vec![i(7)]);
        let mut want = [7.0; 4];
        for base in bases {
            want[base] = 0.0;
        }
        want[3] = 1.0;
        let want = crate::evaluator::End::Returned(Some(parts(f, &want)));
        assert_eq!(end, want, "{bases:?}");
    }
}

/// What a program asks for by an extension or by a built-in is found among others of its own, before and after it.
#[test]
fn an_absent_feature_is_found_among_others() {
    use rspirv::dr::Operand;
    use spirv::{BuiltIn as Told, Decoration};
    let asked = |extensions: &[&str], built_ins: &[Told]| {
        let mut b = rspirv::dr::Builder::new();
        for extension in extensions {
            b.extension(*extension);
        }
        for &told in built_ins {
            let id = b.id();
            b.decorate(id, Decoration::BuiltIn, [Operand::BuiltIn(told)]);
        }
        absent_extension(&b.module())
    };
    let (plain, chosen) = (
        "SPV_KHR_storage_buffer_storage_class",
        "SPV_EXT_shader_viewport_index_layer",
    );
    for extensions in [[plain, chosen, plain], [chosen, plain, plain]] {
        for built_ins in [
            [Told::Position, Told::Layer, Told::PointSize],
            [Told::Layer, Told::Position, Told::PointSize],
        ] {
            let layer = Some(crate::refusal::RENDER_TARGET_ARRAY_INDEX);
            assert_eq!(asked(&extensions, &built_ins), layer, "{built_ins:?}");
        }
        let viewport = [Told::Position, Told::ViewportIndex];
        let name = Some(crate::refusal::VIEWPORT_ARRAY_INDEX);
        assert_eq!(asked(&extensions, &viewport), name);
    }
    assert_eq!(asked(&[plain, plain], &[Told::Layer]), None);
}

/// The outputs asked for with another interpolation have it at every end of the program.
#[test]
fn every_end_gives_the_outputs_as_they_are_asked_for() {
    let mut m = naga::front::wgsl::parse_str(
        "struct O { @builtin(position) p: vec4<f32>, @location(1) a: vec4<f32>, @location(2) b: vec4<f32> }
         @vertex fn main(@builtin(vertex_index) i: u32) -> O {
             if i > 1u { return O(vec4<f32>(1.0), vec4<f32>(2.0), vec4<f32>(3.0)); }
             if i > 0u { return O(); }
             return O(vec4<f32>(4.0), vec4<f32>(5.0), vec4<f32>(6.0));
         }",
    )
    .expect("parses");
    output_interpolation(&mut m, &[(2, Interpolation::Linear)]);
    crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
    let result = m.entry_points[0].function.result.as_ref();
    let TypeInner::Struct { members, .. } = &m.types[result.expect("outputs").ty].inner else {
        panic!("no struct of outputs")
    };
    let asked = members.iter().filter_map(|member| match member.binding {
        Some(Binding::Location { interpolation, .. }) => Some(interpolation),
        _ => None,
    });
    use naga::Interpolation as I;
    assert_eq!(
        asked.collect::<Vec<_>>(),
        [Some(I::Perspective), Some(I::Linear)]
    );
}
