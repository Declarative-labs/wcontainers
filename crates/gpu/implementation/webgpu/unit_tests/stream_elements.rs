//! Which elements a converted vertex stream has, and when its bytes are read.
//!
//! A stream of a format WebGPU lacks (`uint8x3`) is read through a shadow (`VertexFormatConverted`), which must hold what the
//! stream itself would give: the one element of a stream that does not move between vertices, every element that ends
//! inside the buffer and none that does not, and the bytes as they were at the draw.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;
use super::writes::{device, finish};

use wcontainers_gpu::{
    Gpu,
    draw::{
        ColorAttachment, DrawCall, DrawRange, IndexBinding, LoadOp, PassDesc, StoreOp,
        VertexBinding,
    },
    error::{DeviceStatus, LossReason},
    format::Format,
    resource::{BufferUsage, Extent, Origin, ReadSource, TextureRegion, TextureUsage, WriteMode},
    state::{IndexFormat, StepMode, Topology, VertexFormat},
};
use wcontainers_gpu_webgpu::WebGpu;

type Buffer = <WebGpu as Gpu>::Buffer;

/// The points a target has room for.
const POINTS: u32 = 4;

/// Point `i` carries its element's attribute into texel `i`.
const POINTS_WGSL: &str = "
struct O { @builtin(position) p: vec4f, @location(0) @interpolate(flat) v: vec4u }
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) v: vec4u) -> O {
    return O(vec4f(f32(i) * 0.5 - 0.75, 0.0, 0.0, 1.0), v);
}
@fragment fn ps(i: O) -> @location(0) vec4u { return i.v; }
";

/// Draws points, each run of `draws` from a stream of `format` with this stride at this offset of the buffer, `between` called
/// after each; answers the texels, none where the device is lost.
fn drawn(
    b: &mut WebGpu,
    stream: (VertexFormat, u32),
    bound: (&Buffer, u64),
    draws: &[(u32, u32)],
    between: impl Fn(&mut WebGpu),
) -> Option<Vec<[u8; 4]>> {
    drawn_by(b, stream, bound, None, draws, between)
}

/// As [`drawn`], through the 32-bit indices of `index` where it is given.
fn drawn_by(
    b: &mut WebGpu,
    (format, stride): (VertexFormat, u32),
    (buffer, offset): (&Buffer, u64),
    index: Option<&Buffer>,
    draws: &[(u32, u32)],
    between: impl Fn(&mut WebGpu),
) -> Option<Vec<[u8; 4]>> {
    let program = draw::program(b, POINTS_WGSL).unwrap();
    let blend = b.create_blend(&draw::opaque()).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let streams = draw::layout(&[(stride, StepMode::Vertex)], &[(0, 0, format)]);
    let layout = b.create_vertex_layout(&streams).unwrap();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (target, view) = draw::texture_2d(b, Format::Rgba8Uint, POINTS, 1, usage).unwrap();
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear([0; 4]),
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
    for &(first, count) in draws {
        b.draw(&DrawCall {
            program: &program,
            blend: &blend,
            depth_stencil: &depth_stencil,
            raster: &raster,
            vertex_layout: &layout,
            bindings: [None; 4],
            vertex_buffers: &[Some(VertexBinding { buffer, offset })],
            index: index.map(|buffer| IndexBinding {
                buffer,
                offset: 0,
                format: IndexFormat::U32,
            }),
            topology: Topology::PointList,
            restart: false,
            viewports: &[],
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: match index {
                Some(_) => DrawRange::Indexed {
                    first,
                    count,
                    base_vertex: 0,
                    first_instance: 0,
                    instances: 1,
                },
                None => DrawRange::Vertices {
                    first,
                    count,
                    first_instance: 0,
                    instances: 1,
                },
            },
        });
        between(b);
    }
    b.end_pass();
    b.submit();
    if b.status() != DeviceStatus::Ok {
        return None;
    }
    let source = ReadSource::Texture {
        region: TextureRegion {
            texture: &target,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        },
        extent: Extent {
            width: POINTS,
            height: 1,
            depth_or_layers: 1,
        },
    };
    let held = b.read_back(&source).unwrap();
    b.submit();
    let texels = finish(b, held, 4 * POINTS as usize);
    Some(texels.as_chunks::<4>().0.to_vec())
}

/// Every vertex reads the one element of a stream with no stride.
#[test]
fn a_converted_stream_with_no_stride_gives_every_vertex_its_element() {
    let mut b = device();
    let buffer = draw::buffer(&mut b, &[9, 8, 7, 200], BufferUsage::VERTEX).unwrap();
    let stream = (VertexFormat::Uint8x3, 0);
    let got = drawn(&mut b, stream, (&buffer, 0), &[(0, POINTS)], |_| {});
    assert_eq!(got, Some(vec![[9, 8, 7, 1]; POINTS as usize]));
}

/// The one element of a buffer that holds one is converted, and the last of a buffer that ends inside its stride.
#[test]
fn the_last_element_that_ends_inside_its_buffer_is_converted() {
    let mut b = device();
    let one = draw::buffer(&mut b, &[1, 2, 3, 200], BufferUsage::VERTEX).unwrap();
    let stream = (VertexFormat::Uint8x3, 4);
    let got = drawn(&mut b, stream, (&one, 0), &[(0, 1)], |_| {});
    assert_eq!(got.unwrap()[0], [1, 2, 3, 1]);
    let bytes = [1, 2, 3, 200, 200, 200, 200, 200, 4, 5, 6, 200];
    let two = draw::buffer(&mut b, &bytes, BufferUsage::VERTEX).unwrap();
    let stream = (VertexFormat::Uint8x3, 8);
    let got = drawn(&mut b, stream, (&two, 0), &[(0, 2)], |_| {});
    assert_eq!(got.unwrap()[..2], [[1, 2, 3, 1], [4, 5, 6, 1]]);
}

/// A draw is refused where it reads a vertex or an instance past its stream's last element, whether the stream is converted or
/// read as it is: one past two elements, and one of a stream that holds part of an element, from its buffer's start or
/// further in, or is bound at its buffer's end. A stream that ends with its element holds it.
#[test]
fn an_element_past_a_streams_last_is_refused() {
    let lost = DeviceStatus::Lost(LossReason::Error);
    for format in [VertexFormat::Uint8x3, VertexFormat::Uint8x4] {
        // The API's buffer is whole words, so two bytes of one read as it is are an element of it.
        let as_it_is = format == VertexFormat::Uint8x4;
        for (len, offset, count, taken) in [
            (8, 0, 3, false),
            (4, 4, 1, false),
            (2, 0, 1, as_it_is),
            (6, 4, 1, as_it_is),
            (3, 0, 1, true),
            (7, 4, 1, true),
        ] {
            let mut b = device();
            let buffer = draw::buffer(&mut b, &vec![5; len], BufferUsage::VERTEX).unwrap();
            let got = drawn(
                &mut b,
                (format, 4),
                (&buffer, offset),
                &[(0, count)],
                |_| {},
            );
            let name = format!("{format:?}: {count} from {offset} of {len} bytes");
            assert_eq!(got.is_some(), taken, "{name}");
            assert_eq!(b.status() == lost, !taken, "{name}");
        }
    }
    use StepMode::{Instance, Vertex};
    let mut b = device();
    let args = &draw::buffer(&mut b, &[0; 20], BufferUsage::INDIRECT).unwrap();
    let vertices = DrawRange::Vertices {
        first: 0,
        count: 1,
        first_instance: 0,
        instances: 1,
    };
    let indexed = DrawRange::Indexed {
        first: 0,
        count: 1,
        base_vertex: 0,
        first_instance: 0,
        instances: 1,
    };
    let cases = [
        (vertices, true, true),
        (indexed, false, true),
        (DrawRange::Indirect { args, offset: 0 }, false, false),
        (DrawRange::IndexedIndirect { args, offset: 0 }, false, false),
    ];
    for (n, (range, by_vertex, by_instance)) in cases.into_iter().enumerate() {
        let reads = [Vertex, Instance(1)].map(|step| crate::draw::reads_elements(&range, step));
        assert_eq!(reads, [by_vertex, by_instance], "range {n}");
    }
}

/// A converted stream bound at its buffer's end is taken by a draw of no vertices.
#[test]
fn a_converted_stream_of_no_element_is_taken_by_a_draw_of_none() {
    let mut b = device();
    let buffer = draw::buffer(&mut b, &[5; 8], BufferUsage::VERTEX).unwrap();
    let stream = (VertexFormat::Uint8x3, 4);
    let got = drawn(&mut b, stream, (&buffer, 8), &[(0, 0)], |_| {});
    assert_eq!(got, Some(vec![[0; 4]; POINTS as usize]));
}

/// Each draw reads the elements as they were when it was recorded: a write after it lands after its conversion.
#[test]
fn a_write_after_a_draw_lands_after_its_streams_conversion() {
    let mut b = device();
    let buffer = draw::buffer(&mut b, &[1; 16], BufferUsage::VERTEX).unwrap();
    let write = |b: &mut WebGpu| b.write_buffer(&buffer, 0, &[2; 16], WriteMode::Ordered);
    let stream = (VertexFormat::Uint8x3, 4);
    let draws = [(0, 2), (2, 2)];
    let got = drawn(&mut b, stream, (&buffer, 0), &draws, write);
    let want = vec![[1, 1, 1, 1], [1, 1, 1, 1], [2, 2, 2, 1], [2, 2, 2, 1]];
    assert_eq!(got, Some(want));
}

/// The program converting streams, two pipelines, is made at the first stream that needs it and never again.
#[test]
fn the_program_converting_streams_is_made_once() {
    let mut b = device();
    let mut made = |bytes: [u8; 4]| {
        let buffer = draw::buffer(&mut b, &bytes, BufferUsage::VERTEX).unwrap();
        let before = b.counters().pipelines;
        let got = drawn(
            &mut b,
            (VertexFormat::Uint8x3, 4),
            (&buffer, 0),
            &[(0, 1)],
            |_| {},
        );
        assert_eq!(got.unwrap()[0], [bytes[0], bytes[1], bytes[2], 1]);
        b.counters().pipelines - before
    };
    let [first, second] = [made([1, 2, 3, 0]), made([4, 5, 6, 0])];
    // Each draws with a program of its own.
    assert_eq!((first, second), (3, 1));
}

/// A converted stream that ends within its first element is taken by an indexed draw, whose vertices may lie past it: the
/// device goes on, whatever the vertex reads.
#[test]
fn a_converted_stream_short_of_an_element_is_taken_by_an_indexed_draw() {
    let mut b = device();
    let buffer = draw::buffer(&mut b, &[5; 8], BufferUsage::VERTEX).unwrap();
    let index = draw::buffer(&mut b, &[0; 4], BufferUsage::INDEX).unwrap();
    // The attribute lies past the first two bytes of a stream of four.
    let stream = (VertexFormat::Uint16x3, 8);
    let got = drawn_by(
        &mut b,
        stream,
        (&buffer, 4),
        Some(&index),
        &[(0, 1)],
        |_| {},
    );
    assert!(got.is_some());
}

/// A stream holds as many elements as lie whole in it, the last without the bytes to the next; one that does not move holds
/// its element for every vertex, and one of nothing any number.
#[test]
fn a_streams_elements_are_those_that_lie_whole_in_it() {
    use crate::vertex::elements;
    let desc = draw::layout(
        &[
            (12, StepMode::Vertex),
            (0, StepMode::Vertex),
            (4, StepMode::Vertex),
        ],
        &[
            (0, 4, VertexFormat::Float32x1),
            (1, 2, VertexFormat::Uint8x3),
        ],
    );
    let held = |slot, lefts: [u64; 4]| lefts.map(|left| elements(&desc, slot, left));
    assert_eq!(held(0, [0, 7, 8, 19]), [0, 0, 1, 1]);
    assert_eq!(held(0, [20, 31, 32, 44]), [2, 2, 3, 4]);
    assert_eq!(held(1, [0, 4, 5, 60]), [0, 0, u64::MAX, u64::MAX]);
    assert_eq!(held(2, [0, 3, 4, 8]), [1, 1, 2, 3]);
    assert_eq!(held(3, [0, 1, 2, 3]), [u64::MAX; 4]);
}
