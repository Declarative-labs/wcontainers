//! What holds of the first two of a series holds of the third and later ones: the targets of a pass, the streams of a draw, the attributes of a
//! stream, the pages of a query set and the pieces of a long copy; and what is made or written once is as right the second time.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;
use super::several::*;
use super::writes::{buffer, device, finish, read_buffer_back};
use crate::WebGpu;
use core::array::from_fn;
use vstd::prelude::Ghost;
use wcontainers_gpu::HeldBytes;
use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS, MAX_COLOR_TARGETS, MAX_VERTEX_STREAMS, Object, PrepareDesc, draw::*,
    error::DeviceStatus, format::Format, resource::*, shader::Program, shader::ShaderModule,
    shader::ShaderStage, slow::SlowPath, state::*,
};
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

const ADD: BlendComponent = BlendComponent {
    src: BlendFactor::One,
    dst: BlendFactor::One,
    op: BlendOp::Add,
};

/// The device a test runs on, with what `change` asks of its limits.
fn limited(change: impl Fn(&mut wgpu::Limits)) -> WebGpu {
    asked(|desc| change(&mut desc.required_limits))
}

/// The device a test runs on, asked for as `change` says.
fn asked(change: impl Fn(&mut wgpu::DeviceDescriptor<'_>)) -> WebGpu {
    let instance = draw::instance(wgpu::Backends::all());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()));
    let adapter = adapter.expect("an adapter");
    let mut desc = WebGpu::device_descriptor(&adapter);
    change(&mut desc);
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

/// One program prepared for a texture that can be filtered and for one that cannot is there at the draw of each, which builds none.
#[test]
fn each_layout_prepared_is_the_one_of_its_draw() {
    let source = format!(
        "{COVER}
@group(0) @binding(16) var s: sampler;
@group(0) @binding(32) var t: texture_2d<f32>;
@fragment fn ps() -> @location(0) vec4f {{ return vec4f(textureSampleLevel(t, s, vec2f(0.5), 0.0).x, 0.0, 0.0, 1.0); }}"
    );
    let mut b = asked(|desc| {
        desc.required_features
            .remove(wgpu::Features::FLOAT32_FILTERABLE);
    });
    let k = kit(&mut b, &source);
    let nearest = sampler(&mut b, Filter::Nearest);
    let formats = [Format::Rgba8Unorm, Format::R32Float];
    let mut targets = TargetLayout {
        colors: [None; MAX_COLOR_TARGETS],
        depth_stencil: None,
        samples: 1,
    };
    targets.colors[0] = Some(Format::Rgba8Unorm);
    for format in formats {
        let mut layouts = [BindingLayoutKey::default(); MAX_BINDING_SETS];
        layouts[0].unfilterable_textures = u128::from(format == Format::R32Float);
        b.prepare(&PrepareDesc {
            program: &k.program,
            blend: &k.blend,
            depth_stencil: &k.depth_stencil,
            raster: &k.raster,
            vertex_layout: &k.layout,
            targets,
            topology: Topology::TriangleList,
            layouts,
        });
    }
    let built = b.counters().pipelines;
    let (out, view) = target(&mut b, Format::Rgba8Unorm);
    for format in formats {
        let (_held, read) = holding(&mut b, format, 102);
        let entries = [
            (16, BindingResource::Sampler(&nearest)),
            (32, BindingResource::Texture(&read)),
        ];
        let set = set(&mut b, entries).unwrap();
        b.begin_pass(&pass([(0, &view)]));
        b.draw(&DrawCall {
            bindings: [Some(&set), None, None, None],
            ..triangle(&k)
        });
        b.end_pass();
        assert_eq!(b.counters().pipelines, built, "{format:?}");
        assert_eq!(
            texels(&mut b, &out, 4),
            [102, 0, 0, 255].repeat(16),
            "{format:?}"
        );
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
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

/// A sampler of `filter`, clamped to the edge.
fn sampler(b: &mut WebGpu, filter: Filter) -> <WebGpu as Gpu>::Sampler {
    b.create_sampler(&SamplerDesc {
        min: filter,
        mag: filter,
        mip: Filter::Nearest,
        address: [AddressMode::Clamp; 3],
        lod_range: [0, 0],
        anisotropy: 1,
        compare: None,
        border: BorderColor::TransparentBlack,
    })
    .unwrap()
}

/// A texture of `format` whose every texel gives `value` of 255 in red, or in each of four channels.
fn holding(b: &mut WebGpu, format: Format, value: u8) -> (Texture, TextureView) {
    let texel = match format {
        Format::R32Float => (f32::from(value) / 255.0).to_le_bytes(),
        _ => [value; 4],
    };
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let (held, view) = draw::texture_2d(b, format, SIDE, SIDE, usage).unwrap();
    let texels = texel.repeat((SIDE * SIDE) as usize);
    let write = WriteMode::Ordered;
    b.write_texture(
        &region(&held),
        extent(SIDE, SIDE),
        &texels,
        4 * SIDE,
        SIDE,
        write,
    );
    (held, view)
}

/// Of three textures one alone cannot be filtered: a program samples each through a sampler of its own, the one that is not filtered
/// beside the one that cannot be, whichever that is, by sets drawn one after another.
#[test]
fn a_texture_the_device_cannot_filter_may_be_any_of_three() {
    let source = format!(
        "{COVER}
@group(0) @binding(16) var r: sampler;
@group(0) @binding(17) var s: sampler;
@group(0) @binding(18) var t: sampler;
@group(0) @binding(32) var x: texture_2d<f32>;
@group(0) @binding(33) var y: texture_2d<f32>;
@group(0) @binding(34) var z: texture_2d<f32>;
@fragment fn ps() -> @location(0) vec4f {{
    let at = vec2f(0.5);
    let a = textureSampleLevel(x, r, at, 0.0).x;
    let b = textureSampleLevel(y, s, at, 0.0).x;
    return vec4f(a, b, textureSampleLevel(z, t, at, 0.0).x, 1.0);
}}"
    );
    let mut b = asked(|desc| {
        desc.required_features
            .remove(wgpu::Features::FLOAT32_FILTERABLE);
    });
    let uses = &b.caps().formats.uses;
    assert!(!uses[Format::R32Float as usize].contains(wcontainers_gpu::caps::FormatUse::FILTER));
    let k = kit(&mut b, &source);
    let (nearest, linear) = (
        sampler(&mut b, Filter::Nearest),
        sampler(&mut b, Filter::Linear),
    );
    let (t, view) = target(&mut b, Format::Rgba8Unorm);
    for turn in 0..2 {
        for alone in [2, 0, 1, 2] {
            let held: [_; 3] = from_fn(|n| {
                let format = if n == alone {
                    Format::R32Float
                } else {
                    Format::Rgba8Unorm
                };
                holding(&mut b, format, 51 * (n as u8 + 1))
            });
            let textures = (32..)
                .zip(&held)
                .map(|(at, (_, view))| (at, BindingResource::Texture(view)));
            let samplers = (0..3).map(|n| {
                let sampler = if n == alone { &nearest } else { &linear };
                (16 + n as u32, BindingResource::Sampler(sampler))
            });
            let entries: Vec<_> = samplers.chain(textures).collect();
            let set = set(&mut b, entries).unwrap();
            b.begin_pass(&pass([(0, &view)]));
            b.draw(&DrawCall {
                bindings: [Some(&set), None, None, None],
                ..triangle(&k)
            });
            b.end_pass();
            let got = texels(&mut b, &t, 4);
            assert_eq!(
                got,
                [51, 102, 153, 255].repeat(16),
                "turn {turn}, {alone} alone"
            );
            assert_eq!(b.status(), DeviceStatus::Ok);
        }
    }
}

/// A sampler that filters is refused beside a texture the device cannot filter, and one that does not filter is taken, whichever was made
/// first.
#[test]
fn each_sampler_filters_or_does_not() {
    let source = format!(
        "{COVER}
@group(0) @binding(16) var s: sampler;
@group(0) @binding(32) var t: texture_2d<f32>;
@fragment fn ps() -> @location(0) vec4f {{ return vec4f(textureSampleLevel(t, s, vec2f(0.5), 0.0).x, 0.0, 0.0, 1.0); }}"
    );
    for order in [
        [Filter::Nearest, Filter::Linear],
        [Filter::Linear, Filter::Nearest],
    ] {
        let mut b = asked(|desc| {
            desc.required_features
                .remove(wgpu::Features::FLOAT32_FILTERABLE);
        });
        let samplers = order.map(|filter| sampler(&mut b, filter));
        let k = kit(&mut b, &source);
        let textures = [Format::Rgba8Unorm, Format::R32Float].map(|f| holding(&mut b, f, 102));
        let (out, view) = target(&mut b, Format::Rgba8Unorm);
        // The pair that is refused last: it loses the device.
        for (filter, texture) in [
            (Filter::Nearest, 0),
            (Filter::Linear, 0),
            (Filter::Nearest, 1),
            (Filter::Linear, 1),
        ] {
            let own = usize::from(order[1] == filter);
            let entries = [
                (16, BindingResource::Sampler(&samplers[own])),
                (32, BindingResource::Texture(&textures[texture].1)),
            ];
            let set = set(&mut b, entries).unwrap();
            b.begin_pass(&pass([(0, &view)]));
            let before = b.counters().bind_groups;
            b.draw(&DrawCall {
                bindings: [Some(&set), None, None, None],
                ..triangle(&k)
            });
            let what = format!("{filter:?} of {order:?}, texture {texture}");
            if (filter, texture) == (Filter::Linear, 1) {
                // By the back end itself, before the device is asked for anything.
                assert_eq!(b.counters().bind_groups, before, "{what}");
                assert!(b.status() != DeviceStatus::Ok, "{what}");
                break;
            }
            b.end_pass();
            let got = texels(&mut b, &out, 4);
            assert_eq!(got, [102, 0, 0, 255].repeat(16), "{what}");
            assert_eq!(b.status(), DeviceStatus::Ok, "{what}");
        }
    }
}

/// A packed target among whole ones is rounded after each of two draws of a pass that blend into it alone, wherever among them it is.
#[test]
fn a_packed_target_among_others_is_rounded_after_each_draw() {
    let source = format!(
        "{COVER}
struct Out {{ @location(0) a: vec4f, @location(1) b: vec4f, @location(2) c: vec4f, @location(3) d: vec4f }}
@fragment fn ps() -> Out {{
    let step = vec4f(0.7 / 31.0, 0.0, 0.7 / 31.0, 1.0);
    return Out(step, step, step, step);
}}"
    );
    for packed in 0..4 {
        let mut b = device();
        let mut k = kit(&mut b, &source);
        let mut desc = draw::opaque();
        desc.same_for_all = false;
        desc.targets[packed].blend = Some((ADD, ADD));
        k.blend = b.create_blend(&desc).unwrap();
        let targets: [_; 4] = from_fn(|n| match n == packed {
            true => target(&mut b, Format::B5g6r5Unorm),
            false => target(&mut b, Format::Rgba8Unorm),
        });
        b.begin_pass(&pass(targets.iter().map(|t| &t.1).enumerate()));
        b.draw(&triangle(&k));
        b.draw(&triangle(&k));
        b.end_pass();
        let word: u16 = 2 << 11 | 2;
        let got = texels(&mut b, &targets[packed].0, 2);
        assert_eq!(got, word.to_le_bytes().repeat(16), "target {packed}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Four packed targets of a pass that a write between two of its draws cuts in two are each rounded where it is cut.
#[test]
fn each_of_four_packed_targets_is_rounded_where_its_pass_is_cut() {
    let source = format!(
        "{COVER}
struct Out {{ @location(0) a: vec4f, @location(1) b: vec4f, @location(2) c: vec4f, @location(3) d: vec4f }}
@group(0) @binding(0) var<uniform> step: vec4f;
@fragment fn ps() -> Out {{
    return Out(step, step, step, step);
}}"
    );
    let mut b = device();
    let mut k = kit(&mut b, &source);
    let mut desc = draw::opaque();
    desc.targets[0].blend = Some((ADD, ADD));
    k.blend = b.create_blend(&desc).unwrap();
    let targets: [_; 4] = from_fn(|_| target(&mut b, Format::B5g6r5Unorm));
    let step: Vec<u8> = [0.7f32 / 31.0, 0.0, 0.7 / 31.0, 1.0]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    let held = buffer(&mut b, 16, BufferUsage::UNIFORM, MapIntent::Rarely);
    b.write_buffer(&held, 0, &step, WriteMode::Ordered);
    let set = set(&mut b, [(0, uniform(&held, 0))]).unwrap();
    let call = || DrawCall {
        bindings: [Some(&set), None, None, None],
        ..triangle(&k)
    };
    b.begin_pass(&pass(targets.iter().map(|t| &t.1).enumerate()));
    b.draw(&call());
    // Of a buffer the open pass reads.
    b.write_buffer(&held, 0, &step, WriteMode::Ordered);
    b.draw(&call());
    b.end_pass();
    let word: u16 = 2 << 11 | 2;
    for (n, (t, _)) in targets.iter().enumerate() {
        let got = texels(&mut b, t, 2);
        assert_eq!(got, word.to_le_bytes().repeat(16), "target {n}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Four targets of whole numbers are each cleared to a number of their own that no float holds, by a draw where the device takes a clear's
/// numbers through floats.
#[test]
fn each_of_four_targets_is_cleared_to_its_own_whole_number() {
    for float_clears in [false, true] {
        cleared_to_its_own(float_clears);
    }
}

fn cleared_to_its_own(float_clears: bool) {
    let mut b = device();
    b.float_clears = float_clears;
    let targets: [_; 4] = from_fn(|_| target(&mut b, Format::R32Uint));
    let value = |n: usize| 0x0100_0001 + 2 * n as u32;
    let mut pass = pass(targets.iter().map(|t| &t.1).enumerate());
    for (n, color) in pass.colors.iter_mut().flatten().enumerate() {
        color.load = LoadOp::Clear([value(n); 4]);
    }
    b.begin_pass(&pass);
    b.end_pass();
    for (n, (t, _)) in targets.iter().enumerate() {
        let want = value(n).to_le_bytes().repeat(16);
        assert_eq!(texels(&mut b, t, 4), want, "target {n}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A part of three layers of depth and stencil is copied from three others and read back, each layer its own.
#[test]
fn a_part_of_three_layers_of_stencil_is_copied_and_read() {
    let mut b = device();
    let format = Format::Depth24PlusStencil8;
    let desc = TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: SIDE,
        height: SIDE,
        depth_or_layers: 5,
        mip_levels: 1,
        samples: 1,
        usage: TextureUsage::COPY_SRC
            | TextureUsage::COPY_DST
            | TextureUsage::SAMPLE
            | TextureUsage::RENDER,
        cube: false,
        reinterpret: false,
    };
    let [from, into] = [(); 2].map(|()| b.create_texture(&desc).unwrap());
    let at = |texture, layer, corner| TextureRegion {
        texture,
        mip: 0,
        layer,
        origin: Origin {
            x: corner,
            y: corner,
            z: 0,
        },
        stencil: true,
    };
    let five = Extent {
        depth_or_layers: 5,
        ..extent(SIDE, SIDE)
    };
    // Texel (x, y) of layer z.
    let own = |x: u32, y: u32, z: u32| (40 * z + 4 * y + x + 1) as u8;
    let each = |of: &dyn Fn(u32, u32, u32) -> u8| -> Vec<u8> {
        let all =
            (0..5).flat_map(|z| (0..SIDE).flat_map(move |y| (0..SIDE).map(move |x| (x, y, z))));
        all.map(|(x, y, z)| of(x, y, z)).collect()
    };
    for (texture, bytes) in [(&from, each(&own)), (&into, each(&|_, _, _| 0))] {
        let write = WriteMode::Ordered;
        b.write_texture(&at(texture, 0, 0), five, &bytes, SIDE, SIDE, write);
    }
    let part = Extent {
        depth_or_layers: 3,
        ..extent(2, 2)
    };
    b.copy_texture(&at(&from, 2, 1), &at(&into, 1, 1), part);
    let read = |b: &mut WebGpu, region, extent: Extent| {
        let size = extent.width * extent.height * extent.depth_or_layers;
        let read = b
            .read_back(&ReadSource::Texture { region, extent })
            .unwrap();
        b.submit();
        finish(b, read, size as usize)
    };
    let held = |x: u32, y: u32, z: u32| match (1..3).contains(&x)
        && (1..3).contains(&y)
        && (1..4).contains(&z)
    {
        true => own(x, y, z + 1),
        false => 0,
    };
    let parts: Vec<u8> = (1..4)
        .flat_map(|z| [(1, 1), (2, 1), (1, 2), (2, 2)].map(|(x, y)| held(x, y, z)))
        .collect();
    assert_eq!(read(&mut b, at(&into, 1, 1), part), parts, "the part alone");
    assert_eq!(read(&mut b, at(&into, 0, 0), five), each(&held));
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A program takes as many immediate bytes as the stage with the most of them reads, whichever stage that is.
#[test]
fn a_program_takes_the_immediates_of_either_stage() {
    let small = "struct Few { x: f32, y: f32 } var<immediate> few: Few;";
    let large =
        "struct Many { x: f32, y: f32, z: f32, w: f32, more: vec4f } var<immediate> many: Many;";
    let vertex = |declared: &str, read: &str| {
        format!(
            "{declared}
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {{
    return vec4f(f32(i % 2) * 4.0 - 1.0 + {read}, f32(i / 2) * 4.0 - 1.0, 0.5, 1.0);
}}"
        )
    };
    let fragment = |declared: &str, read: &str| {
        format!(
            "{declared}\n@fragment fn ps() -> @location(0) vec4f {{ return vec4f({read}, 0.0, 1.0); }}"
        )
    };
    let immediates: Vec<u8> = [0.2f32, 0.4, 0.6, 0.8, 0.0, 0.0, 0.0, 1.0]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    for (vertex, fragment, want) in [
        (
            vertex(small, "few.x * 0.0"),
            fragment(large, "many.z * many.more.w, many.w"),
            [153, 204, 0, 255],
        ),
        (
            vertex(large, "many.more.x"),
            fragment(small, "few.x, few.y"),
            [51, 102, 0, 255],
        ),
    ] {
        let mut b = device();
        let mut k = kit(&mut b, COVER_WHITE);
        let [vertex, fragment] = [
            (&vertex, "vs", ShaderStage::Vertex),
            (&fragment, "ps", ShaderStage::Fragment),
        ]
        .map(|(source, entry, stage)| {
            let module = naga::front::wgsl::parse_str(source).unwrap();
            let flags = naga::valid::ValidationFlags::all();
            let allowed = naga::valid::Capabilities::IMMEDIATES;
            let info = naga::valid::Validator::new(flags, allowed).validate(&module);
            b.create_shader(&ShaderModule {
                module,
                info: info.unwrap(),
                entry_point: entry.into(),
                stage,
                key: [0; 32],
            })
            .unwrap()
        });
        let program = Program::Render {
            vertex: &vertex,
            fragment: Some(&fragment),
        };
        k.program = b.create_program(&program).unwrap();
        let (t, view) = target(&mut b, Format::Rgba8Unorm);
        b.begin_pass(&pass([(0, &view)]));
        b.draw(&DrawCall {
            immediates: &immediates,
            ..triangle(&k)
        });
        b.end_pass();
        assert_eq!(texels(&mut b, &t, 4), want.repeat(16));
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

const COVER_WHITE: &str = "
@vertex fn vs() -> @builtin(position) vec4f { return vec4f(0.0); }
@fragment fn ps() -> @location(0) vec4f { return vec4f(1.0); }";

/// Buffers of unlike uses given new storage by a write that keeps nothing are each still what they were made to be.
#[test]
fn each_buffer_given_new_storage_keeps_its_uses() {
    let mut b = device();
    let source = "
@vertex fn vs(@location(0) p: vec2f) -> @builtin(position) vec4f { return vec4f(p, 0.5, 1.0); }
@group(0) @binding(0) var<uniform> c: vec4f;
@fragment fn ps() -> @location(0) vec4f { return c; }";
    let mut k = kit(&mut b, source);
    let streams = [(8, StepMode::Vertex)];
    let layout = draw::layout(&streams, &[(0, 0, VertexFormat::Float32x2)]);
    k.layout = b.create_vertex_layout(&layout).unwrap();
    let corners: Vec<u8> = CORNERS
        .iter()
        .flatten()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    let indices: Vec<u8> = [0u16, 1, 2, 0]
        .iter()
        .flat_map(|i| i.to_le_bytes())
        .collect();
    let colour: Vec<u8> = [0.2f32, 0.4, 0.6, 1.0]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    let made = [
        (&corners, BufferUsage::VERTEX),
        (&indices, BufferUsage::INDEX),
        (&colour, BufferUsage::UNIFORM),
    ]
    .map(|(bytes, usage)| {
        let held = buffer(&mut b, bytes.len() as u64, usage, MapIntent::Often);
        b.write_buffer(&held, 0, bytes, WriteMode::Discard);
        (held, bytes)
    });
    let (t, view) = target(&mut b, Format::Rgba8Unorm);
    for turn in 0..3 {
        let entries = [(0, uniform(&made[2].0, 0))];
        let set = set(&mut b, entries).unwrap();
        let bound = [Some(VertexBinding {
            buffer: &made[0].0,
            offset: 0,
        })];
        b.begin_pass(&pass([(0, &view)]));
        b.draw(&DrawCall {
            bindings: [Some(&set), None, None, None],
            vertex_buffers: &bound,
            index: Some(IndexBinding {
                buffer: &made[1].0,
                offset: 0,
                format: IndexFormat::U16,
            }),
            range: DrawRange::Indexed {
                first: 0,
                count: 3,
                base_vertex: 0,
                first_instance: 0,
                instances: 1,
            },
            ..triangle(&k)
        });
        // Read by the draw just recorded: each write gives new storage.
        for (held, bytes) in &made {
            b.write_buffer(held, 0, bytes, WriteMode::Discard);
        }
        b.end_pass();
        assert_eq!(
            texels(&mut b, &t, 4),
            [51, 102, 153, 255].repeat(16),
            "turn {turn}"
        );
        assert_eq!(b.status(), DeviceStatus::Ok, "turn {turn}");
    }
}

/// A shader is of the stage of the entry point it names, the third of its module as the first.
#[test]
fn a_shader_may_be_the_third_of_its_module() {
    let colour = |name: &str, colour: &str| {
        format!("@fragment fn {name}() -> @location(0) vec4f {{ return vec4f({colour}); }}\n")
    };
    let source = [
        &colour("first", "1.0, 0.0, 0.0, 1.0"),
        COVER,
        &colour("second", "0.0, 1.0, 0.0, 1.0"),
        "@group(0) @binding(0) var<uniform> own: vec4f;\n",
        &colour("third", "own"),
    ]
    .concat();
    let mut b = device();
    let mut k = kit(&mut b, COVER_WHITE);
    let vertex = draw::shader(&mut b, &source, "vs", ShaderStage::Vertex).unwrap();
    let (t, view) = target(&mut b, Format::Rgba8Unorm);
    let held = blocks_of(&mut b, &[0.6]);
    let set = set(&mut b, [(0, uniform(&held, 0))]).unwrap();
    for (name, want) in [
        ("first", [255, 0, 0, 255]),
        ("second", [0, 255, 0, 255]),
        ("third", [153; 4]),
    ] {
        let fragment = draw::shader(&mut b, &source, name, ShaderStage::Fragment).unwrap();
        let fragment = Some(&fragment);
        let program = Program::Render {
            vertex: &vertex,
            fragment,
        };
        k.program = b.create_program(&program).unwrap();
        b.begin_pass(&pass([(0, &view)]));
        b.draw(&DrawCall {
            bindings: [Some(&set), None, None, None],
            ..triangle(&k)
        });
        b.end_pass();
        assert_eq!(texels(&mut b, &t, 4), want.repeat(16), "{name}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Sets of one page of queries and of three, made one after another, each answer for the last of their own.
#[test]
fn sets_of_unlike_sizes_each_answer_for_their_last() {
    let most = wgpu::QUERY_SET_MAX_QUERIES;
    let mut b = device();
    let source = format!("{COVER}@fragment fn ps() -> @location(0) vec4f {{ return vec4f(1.0); }}");
    let k = kit(&mut b, &source);
    let (_t, view) = target(&mut b, Format::Rgba8Unorm);
    let counts = [5, 2 * most + 7, most + 3, 9];
    let sets = counts.map(|count| b.create_query_set(QueryKind::OcclusionAny, count).unwrap());
    for (count, set) in counts.into_iter().zip(&sets) {
        let mut desc = pass([(0, &view)]);
        desc.occlusion = Some(set);
        b.begin_pass(&desc);
        // One that sees the draw between two that see none.
        for query in [count - 3, count - 2, count - 1] {
            b.begin_query(query);
            if query == count - 2 {
                b.draw(&triangle(&k));
            }
            b.end_query();
        }
        b.end_pass();
        let read = b.read_queries(set, count - 3, 3).unwrap();
        b.submit();
        let read = finish(&mut b, read, 24);
        let seen: Vec<bool> = read
            .as_chunks::<8>()
            .0
            .iter()
            .map(|w| *w != [0; 8])
            .collect();
        assert_eq!(seen, [false, true, false], "of {count}");
        assert_eq!(b.status(), DeviceStatus::Ok, "of {count}");
    }
}

/// A write of a texture the queue takes comes after one recorded before it in the same submission, in the first submission and in later
/// ones.
#[test]
fn a_write_follows_the_one_recorded_before_it_in_every_submission() {
    let mut b = device();
    let usage = TextureUsage::COPY_DST | TextureUsage::COPY_SRC;
    let (t, _view) = draw::texture_2d(&mut b, Format::Rgba8Unorm, SIDE, SIDE, usage).unwrap();
    for turn in 0..3u8 {
        // Bytes a guest holds, which go through staging memory, and then the program's own.
        let mut guest = vec![100 + turn; (4 * SIDE * SIDE) as usize];
        let mut writer = MemoryWriter::new();
        let bytes = ExclusiveSlice::new(guest.as_mut_slice(), Ghost::assume_new(), &mut writer);
        let write = WriteMode::Ordered;
        b.write_texture_from(
            &region(&t),
            extent(SIDE, SIDE),
            HeldBytes {
                bytes: &bytes,
                memory_writer: &mut writer,
            },
            4 * SIDE,
            SIDE,
            write,
        );
        let queued = vec![10 + turn; (4 * SIDE * SIDE) as usize];
        b.write_texture(
            &region(&t),
            extent(SIDE, SIDE),
            &queued,
            4 * SIDE,
            SIDE,
            write,
        );
        assert_eq!(texels(&mut b, &t, 4), queued, "submission {turn}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// A query whose passes are cut into more parts than two pages of slots hold answers for its last part as for its first.
#[test]
fn a_query_of_more_parts_than_two_pages_hold_counts_the_last() {
    let most = wgpu::QUERY_SET_MAX_QUERIES;
    let source = format!(
        "{COVER}
@group(0) @binding(0) var<uniform> c: vec4f;
@fragment fn ps() -> @location(0) vec4f {{ return c; }}"
    );
    let mut b = device();
    let mut k = kit(&mut b, &source);
    let mut raster = draw::solid();
    raster.scissor = true;
    k.raster = b.create_raster(&raster).unwrap();
    let held = buffer(&mut b, 16, BufferUsage::UNIFORM, MapIntent::Rarely);
    let set = set(&mut b, [(0, uniform(&held, 0))]).unwrap();
    let (_t, view) = target(&mut b, Format::Rgba8Unorm);
    // One slot beside its own on its first page, a page of them after that, and one more.
    let queries = b
        .create_query_set(QueryKind::OcclusionAny, most - 1)
        .unwrap();
    for seen in [false, true] {
        let mut desc = pass([(0, &view)]);
        desc.occlusion = Some(&queries);
        b.begin_pass(&desc);
        b.begin_query(3);
        let [nowhere, whole] = [0, SIDE].map(|side| {
            [ScissorRect {
                x: 0,
                y: 0,
                width: side,
                height: side,
            }]
        });
        let call = |scissors| DrawCall {
            bindings: [Some(&set), None, None, None],
            scissors,
            ..triangle(&k)
        };
        for _ in 0..most + 4 {
            b.draw(&call(&nowhere));
            // Of a buffer the open pass reads: it is cut in two.
            b.write_buffer(&held, 0, &[0; 16], WriteMode::Ordered);
        }
        if seen {
            b.draw(&call(&whole));
        }
        b.end_query();
        b.end_pass();
        let read = b.read_queries(&queries, 3, 1).unwrap();
        b.submit();
        let read = finish(&mut b, read, 8);
        assert_eq!(read != [0; 8], seen, "seen {seen}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}
