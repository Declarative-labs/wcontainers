//! What holds of the first two of a series holds of the third and later ones: the targets of a pass, the streams of a draw, the attributes of a
//! stream, the pages of a query set and the pieces of a long copy; and what is made or written once is as right the second time.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;
use super::several::*;
use super::writes::{buffer, device, finish, read_buffer_back};
use crate::WebGpu;
use core::array::from_fn;
use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS, MAX_COLOR_TARGETS, MAX_VERTEX_STREAMS, Object, PrepareDesc, draw::*,
    error::DeviceStatus, format::Format, resource::*, slow::SlowPath, state::*,
};

const ADD: BlendComponent = BlendComponent {
    src: BlendFactor::One,
    dst: BlendFactor::One,
    op: BlendOp::Add,
};

/// The device a test runs on, with what `change` asks of its limits.
fn limited(change: impl Fn(&mut wgpu::Limits)) -> WebGpu {
    let instance = draw::instance(wgpu::Backends::all());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()));
    let adapter = adapter.expect("an adapter");
    let mut desc = WebGpu::device_descriptor(&adapter);
    change(&mut desc.required_limits);
    let made = pollster::block_on(adapter.request_device(&desc));
    let (device, queue) = made.expect("a device");
    WebGpu::new(&adapter, device, queue).expect("the back end")
}

/// A blend reads what a target holds by any factor or operation that names it, in the colour's half or the alpha's, whichever slot the target is
/// in, and by no other: WebGPU's equation with the source and the destination told apart.
#[test]
fn a_blend_reads_its_target_by_each_part_that_names_it() {
    use BlendFactor as F;
    let plain = BlendComponent {
        src: F::One,
        dst: F::Zero,
        op: BlendOp::Add,
    };
    let of_source = [
        F::Zero,
        F::One,
        F::Src,
        F::OneMinusSrc,
        F::SrcAlpha,
        F::OneMinusSrcAlpha,
        F::Constant,
        F::OneMinusConstant,
        F::Src1,
    ];
    let of_target = [
        F::Dst,
        F::OneMinusDst,
        F::DstAlpha,
        F::OneMinusDstAlpha,
        F::SrcAlphaSaturated,
    ];
    let mut parts = Vec::new();
    parts.extend(of_source.map(|src| (BlendComponent { src, ..plain }, false)));
    parts.extend(of_target.map(|src| (BlendComponent { src, ..plain }, true)));
    let weighed = of_source[1..].iter().chain(&of_target);
    parts.extend(weighed.map(|&dst| (BlendComponent { dst, ..plain }, true)));
    for (op, reads) in [
        (BlendOp::Subtract, false),
        (BlendOp::ReverseSubtract, false),
        (BlendOp::Min, true),
        (BlendOp::Max, true),
    ] {
        parts.push((BlendComponent { op, ..plain }, reads));
    }
    for (part, reads) in parts {
        for (slot, halves) in
            (0..MAX_COLOR_TARGETS).flat_map(|s| [(s, (part, plain)), (s, (plain, part))])
        {
            let mut desc = draw::opaque();
            desc.same_for_all = false;
            desc.targets[slot].blend = Some(halves);
            for slots in [1u32 << slot, 0xff, 0xff ^ 1 << slot] {
                let want = reads && slots >> slot & 1 == 1;
                let got = crate::draw::reads_target(&desc, slots);
                assert_eq!(got, want, "{halves:?} in {slot} of {slots:b}");
            }
        }
    }
}

/// Each of three sets destroyed and made again while the open pass holds it is given out again as itself, whichever is made first.
#[test]
fn sets_made_again_are_each_given_out_as_themselves() {
    let source = format!(
        "{COVER}
@group(0) @binding(0) var<uniform> x: vec4f;
@group(1) @binding(0) var<uniform> y: vec4f;
@group(2) @binding(0) var<uniform> z: vec4f;
@fragment fn ps() -> @location(0) vec4f {{ return vec4f(x.x, y.x, z.x, 1.0); }}"
    );
    let mut b = device();
    let k = kit(&mut b, &source);
    let held = blocks_of(&mut b, &[0.2, 0.4, 0.6]);
    let sets: [BindingSet; 3] =
        from_fn(|n| set(&mut b, [(0, uniform(&held, 256 * n as u64))]).unwrap());
    let numbers = sets.each_ref().map(|s| s.0);
    let (t, view) = target(&mut b, Format::Rgba8Unorm);
    b.begin_pass(&pass([(0, &view)]));
    b.draw(&DrawCall {
        bindings: [Some(&sets[0]), Some(&sets[1]), Some(&sets[2]), None],
        ..triangle(&k)
    });
    for set in sets {
        b.destroy(Object::BindingSet(set));
    }
    let order = [1, 2, 0];
    let again = order.map(|n| set(&mut b, [(0, uniform(&held, 256 * n as u64))]).unwrap());
    assert_eq!(again.each_ref().map(|s| s.0), order.map(|n| numbers[n]));
    b.draw(&DrawCall {
        bindings: [Some(&again[0]), Some(&again[1]), Some(&again[2]), None],
        ..triangle(&k)
    });
    b.end_pass();
    assert_eq!(texels(&mut b, &t, 4), [102, 153, 51, 255].repeat(16));
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Each of four packed targets of a pass holds, once the pass ends, the bits its format keeps of what was blended into it, so that a second pass adds
/// to those: 0.7 of a step drawn in each of two passes makes two steps in every channel, where sums kept whole would make one.
#[test]
fn each_of_four_packed_targets_is_rounded_as_its_pass_ends() {
    let source = format!(
        "{COVER}
struct Out {{ @location(0) a: vec4f, @location(1) b: vec4f, @location(2) c: vec4f, @location(3) d: vec4f }}
@fragment fn ps() -> Out {{
    let step = vec4f(0.7 / 31.0, 0.0, 0.7 / 31.0, 1.0);
    return Out(step, step, step, step);
}}"
    );
    for turn in 0..2 {
        let mut b = device();
        let mut k = kit(&mut b, &source);
        let mut desc = draw::opaque();
        desc.targets[0].blend = Some((ADD, ADD));
        k.blend = b.create_blend(&desc).unwrap();
        let formats: [Format; 4] =
            from_fn(|n| [Format::B5g6r5Unorm, Format::Bgr5a1Unorm][(n + turn) % 2]);
        let targets = formats.map(|f| target(&mut b, f));
        for loaded in [false, true] {
            let mut pass = pass(targets.iter().map(|t| &t.1).enumerate());
            for color in pass.colors.iter_mut().flatten().filter(|_| loaded) {
                color.load = LoadOp::Load;
            }
            b.begin_pass(&pass);
            b.draw(&triangle(&k));
            b.end_pass();
        }
        for (n, (format, (t, _))) in formats.iter().zip(&targets).enumerate() {
            let word: u16 = match format {
                Format::B5g6r5Unorm => 2 << 11 | 2,
                _ => 1 << 15 | 2 << 10 | 2,
            };
            let want = word.to_le_bytes().repeat(16);
            assert_eq!(texels(&mut b, t, 2), want, "target {n} of {formats:?}");
        }
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// A program whose vertices come from three streams: corners, a shift of each instance, and a number of each vertex.
const THREE_STREAMS: &str = "
@vertex fn vs(@location(0) p: vec2f, @location(1) by: vec2f, @location(2) n: f32) -> @builtin(position) vec4f {
    return vec4f(p + by + vec2f(n * 0.0), 0.5, 1.0);
}
@fragment fn ps() -> @location(0) vec4f { return vec4f(1.0 / 31.0, 1.0 / 63.0, 1.0 / 31.0, 1.0); }";

/// [`THREE_STREAMS`]' kit and its buffers of `corners` vertices, `shifts` instances and `numbers`.
fn three_streams(
    b: &mut WebGpu,
    corners: &[[f32; 2]],
    shifts: usize,
    numbers: usize,
) -> (Kit, [Buffer; 3]) {
    let mut k = kit(b, THREE_STREAMS);
    let mut desc = draw::opaque();
    desc.targets[0].blend = Some((ADD, ADD));
    k.blend = b.create_blend(&desc).unwrap();
    let mut layout = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    let (two, one) = (VertexFormat::Float32x2, VertexFormat::Float32x1);
    for (n, (stride, step, format)) in [
        (8, StepMode::Vertex, two),
        (8, StepMode::Instance(1), two),
        (4, StepMode::Vertex, one),
    ]
    .into_iter()
    .enumerate()
    {
        layout.streams[n] = Some(VertexStream { stride, step });
        layout.attributes[n] = Some(VertexAttribute {
            location: n as u32,
            stream: n as u8,
            offset: 0,
            format,
        });
    }
    k.layout = b.create_vertex_layout(&layout).unwrap();
    let corners: Vec<u8> = corners
        .as_flattened()
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    let held = [corners, vec![0; 8 * shifts], vec![0; 4 * numbers]];
    let buffers = held.map(|bytes| draw::buffer(b, &bytes, BufferUsage::VERTEX).unwrap());
    (k, buffers)
}

const CORNERS: [[f32; 2]; 3] = [[-1.0, -1.0], [3.0, -1.0], [-1.0, 3.0]];

/// Any of three streams bound past its buffer's end is refused, whichever it is, and none bound at it by a draw of nothing.
#[test]
fn any_of_three_streams_bound_past_its_end_is_refused() {
    for past in 0..4 {
        let mut b = device();
        let (k, held) = three_streams(&mut b, &CORNERS, 1, 3);
        let (_t, view) = target(&mut b, Format::Rgba8Unorm);
        let ends = [24, 8, 12];
        let bound: [_; 3] = from_fn(|n| {
            Some(VertexBinding {
                buffer: &held[n],
                offset: ends[n] + if n == past { 4 } else { 0 },
            })
        });
        b.begin_pass(&pass([(0, &view)]));
        b.draw(&DrawCall {
            vertex_buffers: &bound,
            range: DrawRange::Vertices {
                first: 0,
                count: 0,
                first_instance: 0,
                instances: 1,
            },
            ..triangle(&k)
        });
        assert_eq!(b.status() == DeviceStatus::Ok, past == 3, "stream {past}");
    }
}

/// An indirect draw that blends into a packed target draws nothing where any of its three streams, or its 32-bit indices, end before what it
/// reads, and reads its vertices from its base vertex on.
#[test]
fn an_indirect_draw_is_within_each_stream_and_its_wide_indices() {
    // Corners of no triangle come first: the base vertex passes them by.
    let corners = [[[9.0; 2]; 3], CORNERS].concat();
    for (short, instances, more, base, drawn) in [
        (3, 1, 0, 3, true),
        (0, 1, 0, 3, true),
        (1, 1, 0, 3, false),
        (2, 1, 0, 3, true),
        (3, 1, 1, 3, false),
        (3, 1, 0, 0, false),
    ] {
        for indexed in [true, false] {
            let mut b = device();
            let sizes: [usize; 3] = from_fn(|n| match (n == short, n) {
                (true, 1) => 0,
                (_, 1) => 1,
                (false, _) => 6,
                (true, _) => 5,
            });
            let (k, held) = three_streams(&mut b, &corners[..sizes[0]], sizes[1].max(1), sizes[2]);
            let indices: Vec<u8> = [0u32, 1, 2].iter().flat_map(|i| i.to_le_bytes()).collect();
            let indices = draw::buffer(&mut b, &indices, BufferUsage::INDEX).unwrap();
            let first_instance = u32::from(short == 1);
            let words = match indexed {
                true => vec![3 + more, instances, 0, base, first_instance],
                false => vec![3 + more, instances, base, first_instance],
            };
            let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
            let args = draw::buffer(&mut b, &bytes, BufferUsage::INDIRECT).unwrap();
            let args = &args;
            let (t, view) = target(&mut b, Format::B5g6r5Unorm);
            let bound = held
                .each_ref()
                .map(|buffer| Some(VertexBinding { buffer, offset: 0 }));
            b.begin_pass(&pass([(0, &view)]));
            b.draw(&DrawCall {
                vertex_buffers: &bound,
                index: indexed.then_some(IndexBinding {
                    buffer: &indices,
                    offset: 0,
                    format: IndexFormat::U32,
                }),
                range: match indexed {
                    true => DrawRange::IndexedIndirect { args, offset: 0 },
                    false => DrawRange::Indirect { args, offset: 0 },
                },
                ..triangle(&k)
            });
            b.end_pass();
            // Without indices the last vertex is the stream's own to hold; with them a vertex past a stream is the device's.
            let whole = drawn && (indexed || !matches!(short, 0 | 2));
            let what = format!("stream {short}, {more} more, from {base}, indexed {indexed}");
            if indexed && matches!(short, 0 | 2) {
                assert_eq!(b.status(), DeviceStatus::Ok, "{what}");
                continue;
            }
            let word: u16 = if whole { 1 << 11 | 1 << 5 | 1 } else { 0 };
            assert_eq!(
                texels(&mut b, &t, 2),
                word.to_le_bytes().repeat(16),
                "{what}"
            );
            assert_eq!(b.status(), DeviceStatus::Ok, "{what}");
        }
    }
}

/// A strip of lines blended into a packed target is drawn a line at a time, from one end of each piece between its restarts to the other: each of the
/// two pieces adds a step to the texels it crosses.
#[test]
fn a_strip_of_lines_is_drawn_in_its_pieces() {
    let source = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let y = f32(i / 2u) * 0.5 - 0.75;
    return vec4f(f32(i & 1u) * 2.5 - 1.25, y, 0.5, 1.0);
}
@fragment fn ps() -> @location(0) vec4f { return vec4f(1.0 / 31.0, 1.0 / 63.0, 1.0 / 31.0, 1.0); }";
    let mut b = device();
    let mut k = kit(&mut b, source);
    let mut desc = draw::opaque();
    desc.targets[0].blend = Some((ADD, ADD));
    k.blend = b.create_blend(&desc).unwrap();
    // The lowest row twice, there and back, and the third row once: no line joins the two.
    let indices: Vec<u8> = [0u16, 1, 0, 0xffff, 4, 5]
        .iter()
        .flat_map(|i| i.to_le_bytes())
        .collect();
    let indices =
        draw::buffer(&mut b, &indices, BufferUsage::INDEX | BufferUsage::COPY_SRC).unwrap();
    let (t, view) = target(&mut b, Format::B5g6r5Unorm);
    let before = b.slow_paths().counts[SlowPath::PackedTargetReadByBlend as usize];
    b.begin_pass(&pass([(0, &view)]));
    b.draw(&DrawCall {
        index: Some(IndexBinding {
            buffer: &indices,
            offset: 0,
            format: IndexFormat::U16,
        }),
        topology: Topology::LineStrip,
        restart: true,
        range: DrawRange::Indexed {
            first: 0,
            count: 6,
            base_vertex: 0,
            first_instance: 0,
            instances: 1,
        },
        ..triangle(&k)
    });
    b.end_pass();
    let split = b.slow_paths().counts[SlowPath::PackedTargetReadByBlend as usize] - before;
    // The indices are read, and the second and third lines each begin a part.
    assert_eq!(split, 3);
    let steps = |n: u16| (n << 11 | n << 5 | n).to_le_bytes().repeat(4);
    let want = [steps(0), steps(1), steps(0), steps(2)].concat();
    assert_eq!(texels(&mut b, &t, 2), want);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// The queries of each of three pages of a set are read, and resolved into a buffer, each to its own place.
#[test]
fn queries_of_three_pages_are_each_in_their_place() {
    let most = wgpu::QUERY_SET_MAX_QUERIES;
    let mut b = device();
    let source = format!("{COVER}@fragment fn ps() -> @location(0) vec4f {{ return vec4f(1.0); }}");
    let k = kit(&mut b, &source);
    let (_t, view) = target(&mut b, Format::Rgba8Unorm);
    let set = b
        .create_query_set(QueryKind::OcclusionAny, 2 * most + 8)
        .unwrap();
    let mut desc = pass([(0, &view)]);
    desc.occlusion = Some(&set);
    b.begin_pass(&desc);
    // The last query of the first page, the ends of the second and the first of the third.
    let asked = [
        most - 2,
        most - 1,
        most,
        2 * most - 1,
        2 * most,
        2 * most + 1,
    ];
    for (n, &query) in asked.iter().enumerate() {
        b.begin_query(query);
        if n % 2 == 1 {
            b.draw(&triangle(&k));
        }
        b.end_query();
    }
    b.end_pass();
    let (first, count) = (most - 2, most + 4);
    let size = 8 * u64::from(count);
    let into = buffer(&mut b, size + 16, BufferUsage::empty(), MapIntent::Rarely);
    b.resolve_queries(&set, first, count, &into, 8).unwrap();
    let resolved = read_buffer_back(&mut b, &into, size + 16);
    let read = b.read_queries(&set, first, count).unwrap();
    b.submit();
    let resolved = finish(&mut b, resolved, size as usize + 16);
    let read = finish(&mut b, read, size as usize);
    assert_eq!(resolved[8..size as usize + 8], read[..]);
    let words = read.as_chunks::<8>().0;
    for (n, &query) in asked.iter().enumerate() {
        let held = words[(query - first) as usize];
        assert_eq!(held != [0; 8], n % 2 == 1, "query {query}");
    }
    let passed = words.iter().filter(|w| **w != [0; 8]).count();
    assert_eq!(passed, 3);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Each page of spare slots made for a set is a query set of its own, and a slot given back is one of the page it is of.
#[test]
fn slots_given_back_are_of_their_own_page() {
    let mut b = device();
    let most = wgpu::QUERY_SET_MAX_QUERIES;
    let set = b.create_query_set(QueryKind::OcclusionAny, most).unwrap();
    let set = b.objects.query_sets[&set.0].0.clone();
    // Three pages of spare slots, each emptied for the next to be made.
    for page in 1..4 {
        assert_eq!(set.page_with_room(&b.device), page);
        while set.take(page).is_some() {}
    }
    let pages = set.pages.borrow();
    for (a, b) in (0..4).flat_map(|a| (0..a).map(move |b| (a, b))) {
        assert!(pages[a] != pages[b], "pages {a} and {b} are one");
    }
    let given = [(3, 7), (1, 9), (2, 11), (3, 13)];
    set.released.borrow_mut().extend(given);
    set.settle();
    let held: Vec<Vec<u32>> = set.free.borrow().clone();
    assert_eq!(held, [vec![], vec![9], vec![11], vec![7, 13]]);
}

/// A stream's element ends with whichever of its four attributes reaches farthest, wherever among them it is declared; and a draw of one element is
/// refused where that attribute's last word lies past the stream, a converted attribute beside it or not.
#[test]
fn an_element_ends_with_the_farthest_of_four_attributes() {
    use crate::vertex::elements;
    use VertexFormat as F;
    let source = "
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) a: f32, @location(1) b: f32, @location(2) c: vec2f, @location(3) d: vec4u)
    -> @builtin(position) vec4f {
    return vec4f(f32(i % 2) * 4.0 - 1.0, f32(i / 2) * 4.0 - 1.0, 0.5, 1.0) + (vec4f(a, b, c) + vec4f(d)) * 0.0;
}
@fragment fn ps() -> @location(0) vec4f { return vec4f(1.0); }";
    for turn in 0..4 {
        for (last, offset) in [(F::Uint8x3, 20), (F::Uint8x4, 0)] {
            // The farthest ends at 20, or at 23 with three bytes that WebGPU has no format of.
            let mut attributes = [
                (0, 0, 4, F::Float32x1),
                (1, 0, 8, F::Float32x1),
                (2, 0, 12, F::Float32x2),
                (3, 0, offset, last),
            ];
            attributes.rotate_left(turn);
            let mut desc = VertexLayoutDesc {
                streams: [None; MAX_VERTEX_STREAMS],
                attributes: [None; MAX_VERTEX_STREAMS],
            };
            desc.streams[0] = Some(VertexStream {
                stride: 24,
                step: StepMode::Vertex,
            });
            for (slot, (location, stream, offset, format)) in
                desc.attributes.iter_mut().zip(attributes)
            {
                *slot = Some(VertexAttribute {
                    location,
                    stream,
                    offset,
                    format,
                });
            }
            let end = if offset == 20 { 23 } else { 20 };
            let held = [end - 1, end, end + 23, end + 24].map(|left| elements(&desc, 0, left));
            assert_eq!(held, [0, 1, 1, 2], "turn {turn} of {last:?}");
            if offset == 0 {
                continue;
            }
            // Of a stream of three bytes less than two elements and a half the second is whole, and of one that ends in a third it is not.
            for (size, taken) in [(24 + 24, true), (24 + 20, false)] {
                let mut b = device();
                let mut k = kit(&mut b, source);
                k.layout = b.create_vertex_layout(&desc).unwrap();
                let held = draw::buffer(&mut b, &vec![0; size], BufferUsage::VERTEX).unwrap();
                let (_t, view) = target(&mut b, Format::Rgba8Unorm);
                b.begin_pass(&pass([(0, &view)]));
                let bound = [Some(VertexBinding {
                    buffer: &held,
                    offset: 24,
                })];
                b.draw(&DrawCall {
                    vertex_buffers: &bound,
                    range: DrawRange::Vertices {
                        first: 0,
                        count: 1,
                        first_instance: 0,
                        instances: 1,
                    },
                    ..triangle(&k)
                });
                let took = b.status() == DeviceStatus::Ok;
                assert_eq!(took, taken, "turn {turn}, {size} bytes");
            }
        }
    }
}

/// A stream of more elements than a dispatch of the least groups takes is converted in as many as it needs: the last element of each of four, and the
/// first of the next, are as given.
#[test]
fn a_long_stream_is_converted_in_each_of_its_pieces() {
    // The groups of a dispatch: as many as the elements past the last whole group, each of which has one of its own.
    const MOST: u32 = 64;
    let source = "
struct O { @builtin(position) p: vec4f, @location(0) @interpolate(flat) v: vec4u }
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) v: vec4u) -> O {
    return O(vec4f(f32(i & 1u) * 4.0 - 1.0, f32((i / 2u) & 1u) * 4.0 - 1.0, 0.5, 1.0), v);
}
@fragment fn ps(i: O) -> @location(0) vec4u { return i.v; }";
    let mut b = limited(|l| l.max_compute_workgroups_per_dimension = MOST);
    assert_eq!(b.device.limits().max_compute_workgroups_per_dimension, MOST);
    let mut k = kit(&mut b, source);
    k.layout = b
        .create_vertex_layout(&draw::layout(
            &[(4, StepMode::Vertex)],
            &[(0, 0, VertexFormat::Uint8x3)],
        ))
        .unwrap();
    let piece = MOST * crate::GROUP as u32;
    let count = 4 * piece + 8;
    let texel = |n: u32| [n as u8, (n >> 8) as u8, 7];
    let bytes: Vec<u8> = (0..count)
        .flat_map(|n| [&texel(n)[..], &[0xee]].concat())
        .collect();
    let held = draw::buffer(&mut b, &bytes, BufferUsage::VERTEX).unwrap();
    for piece in (1..5).map(|n| n * piece) {
        // A triangle that covers the target takes the value of its first vertex, a multiple of four.
        for first in [piece - 4, piece] {
            let (t, view) = target(&mut b, Format::Rgba8Uint);
            b.begin_pass(&pass([(0, &view)]));
            let bound = [Some(VertexBinding {
                buffer: &held,
                offset: 0,
            })];
            b.draw(&DrawCall {
                vertex_buffers: &bound,
                range: DrawRange::Vertices {
                    first,
                    count: 3,
                    first_instance: 0,
                    instances: 1,
                },
                ..triangle(&k)
            });
            b.end_pass();
            assert_eq!(b.status(), DeviceStatus::Ok, "vertex {first}");
            let want = [&texel(first)[..], &[1]].concat().repeat(16);
            assert_eq!(texels(&mut b, &t, 4), want, "vertex {first}");
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A texture written and destroyed at once lives until its write is submitted, in the first submission and in later ones.
#[test]
fn a_texture_the_lead_encoder_writes_lives_until_the_submit() {
    let mut b = device();
    for turn in 0..3 {
        for format in [Format::Rgba8Unorm, Format::Rgba32Float] {
            let texel = if format == Format::Rgba8Unorm { 4 } else { 16 };
            let usage = TextureUsage::COPY_DST | TextureUsage::COPY_SRC;
            let (t, view) = draw::texture_2d(&mut b, format, SIDE, SIDE, usage).unwrap();
            // Rows of a pitch the queue's own write does not take, as those of one part of the texture.
            let bytes = vec![1; ((texel * SIDE + 4) * SIDE) as usize];
            let mode = WriteMode::Ordered;
            let pitch = texel * SIDE + 4;
            b.write_texture(&region(&t), extent(SIDE, SIDE), &bytes, pitch, SIDE, mode);
            b.destroy(Object::TextureView(view));
            b.destroy(Object::Texture(t));
        }
        let fence = b.submit();
        b.wait_fence(&fence);
        assert_eq!(b.status(), DeviceStatus::Ok, "submission {turn}");
    }
}

/// Each of three combinations prepared at once, unlike in everything they are of, is there at its draw, which builds none.
#[test]
fn each_combination_prepared_is_the_one_of_its_draw() {
    let mut b = device();
    let made: Vec<_> = (0..3u32)
        .map(|n| {
            let source = format!(
                "@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) a: vec{}f) -> @builtin(position) vec4f {{
    return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5 + a.x * 0.0, 1.0);
}}
@fragment fn ps() -> @location(0) vec4f {{ return vec4f(0.{}); }}",
                n + 2,
                n + 2
            );
            let mut k = kit(&mut b, &source);
            let mut desc = draw::opaque();
            desc.targets[0].writes = [ColorWrites::all(), ColorWrites::R, ColorWrites::G][n as usize];
            k.blend = b.create_blend(&desc).unwrap();
            let mut tests = draw::no_depth();
            tests.stencil_read_mask = [n as u8 + 1; 2];
            tests.stencil_write_mask = [n as u8 + 1; 2];
            k.depth_stencil = b.create_depth_stencil(&tests).unwrap();
            let mut raster = draw::solid();
            raster.cull = [CullMode::None, CullMode::Front, CullMode::None][n as usize];
            raster.front = [FrontFace::Clockwise, FrontFace::CounterClockwise][n as usize % 2];
            k.raster = b.create_raster(&raster).unwrap();
            let format = [VertexFormat::Float32x2, VertexFormat::Float32x3, VertexFormat::Float32x4];
            let streams = [(16, StepMode::Vertex)];
            let layout = draw::layout(&streams, &[(0, 0, format[n as usize])]);
            k.layout = b.create_vertex_layout(&layout).unwrap();
            let format = [Format::Rgba8Unorm, Format::Bgra8Unorm, Format::Rgba16Float][n as usize];
            let topology = [Topology::TriangleList, Topology::LineList, Topology::PointList][n as usize];
            (k, format, topology)
        })
        .collect();
    for (k, format, topology) in &made {
        let mut targets = TargetLayout {
            colors: [None; MAX_COLOR_TARGETS],
            depth_stencil: None,
            samples: 1,
        };
        targets.colors[0] = Some(*format);
        b.prepare(&PrepareDesc {
            program: &k.program,
            blend: &k.blend,
            depth_stencil: &k.depth_stencil,
            raster: &k.raster,
            vertex_layout: &k.layout,
            targets,
            topology: *topology,
            layouts: [BindingLayoutKey::default(); MAX_BINDING_SETS],
        });
    }
    let built = b.counters().pipelines;
    let held = draw::buffer(&mut b, &[0; 64], BufferUsage::VERTEX).unwrap();
    for (n, (k, format, topology)) in made.iter().enumerate() {
        let (_t, view) = target(&mut b, *format);
        b.begin_pass(&pass([(0, &view)]));
        let bound = [Some(VertexBinding {
            buffer: &held,
            offset: 0,
        })];
        b.draw(&DrawCall {
            topology: *topology,
            vertex_buffers: &bound,
            ..triangle(k)
        });
        b.end_pass();
        assert_eq!(b.counters().pipelines, built, "combination {n}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A device whose frames each stage writes and take query results keeps one ring of each: both start again at a submit.
#[test]
fn both_rings_start_again_at_each_submit() {
    let mut b = device();
    let held = buffer(&mut b, 256, BufferUsage::empty(), MapIntent::Rarely);
    let set = b.create_query_set(QueryKind::OcclusionAny, 4).unwrap();
    let mut rings = Vec::new();
    for _ in 0..3 {
        // More of each than half a ring holds.
        let part = crate::memory::RING_SIZE / 2 + 256;
        for _ in 0..part / 256 {
            let read = read_buffer_back(&mut b, &held, 4);
            drop(read);
            b.write_buffer(&held, 0, &[1; 256], WriteMode::Ordered);
            b.resolve_queries(&set, 0, 4, &held, 0).unwrap();
        }
        b.submit();
        rings.push((b.counters().staging_rings, b.counters().query_rings));
    }
    assert_eq!(rings[1], rings[0]);
    assert_eq!(rings[2], rings[0]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}
