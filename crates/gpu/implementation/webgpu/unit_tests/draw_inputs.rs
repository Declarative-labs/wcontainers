//! What a draw hands its program when only one of its vertex or index bindings changed.
//!
//! Each draw reads its own offset, format and storage, whatever the draw before it in the same pass
//! bound. Every draw here covers one pixel of a one-row target (its viewport), so each pixel shows what one
//! draw read. Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;
use super::renames::{Kit, begin, finish, kit};
use super::writes::device;

use wcontainers_gpu::{
    Gpu,
    draw::{DrawCall, DrawRange, IndexBinding, VertexBinding, Viewport},
    error::DeviceStatus,
    format::Format,
    resource::{BufferDesc, BufferUsage, MapIntent, WriteMode},
    slow::SlowPath,
    state::{IndexFormat, StepMode, Topology, VertexFormat},
};
use wcontainers_gpu_webgpu::WebGpu;

/// A triangle covering the viewport, writing its first vertex's index and instance.
///
/// It covers the viewport whatever its vertices' numbers (corner `vertex_index % 3`), and writes
/// `vertex_index` and `instance_index` as they reach the program.
const IDS_WGSL: &str = "
struct O { @builtin(position) p: vec4f, @location(0) @interpolate(flat) id: vec4u }
@vertex fn vs(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> O {
    let corner = v % 3u;
    let p = vec2f(f32((corner << 1u) & 2u), f32(corner & 2u));
    return O(vec4f(p * 2.0 - 1.0, 0.0, 1.0), vec4u(v, i, 0u, 1u));
}
@fragment fn ps(o: O) -> @location(0) vec4u { return o.id; }
";

/// A triangle covering the viewport, in the colour its first vertex's attribute 0 holds.
const STREAM_COLOUR_WGSL: &str = "
struct O { @builtin(position) p: vec4f, @location(0) @interpolate(flat) c: vec4f }
@vertex fn vs(@builtin(vertex_index) v: u32, @location(0) c: vec4f) -> O {
    let corner = v % 3u;
    let p = vec2f(f32((corner << 1u) & 2u), f32(corner & 2u));
    return O(vec4f(p * 2.0 - 1.0, 0.0, 1.0), c);
}
@fragment fn ps(o: O) -> @location(0) vec4f { return o.c; }
";

/// The viewport of pixel `x` alone.
fn pixel(x: u32) -> [Viewport; 1] {
    [Viewport {
        x: (x as f32).to_bits(),
        y: 0,
        width: 1.0f32.to_bits(),
        height: 1.0f32.to_bits(),
        min_depth: 0,
        max_depth: 1.0f32.to_bits(),
    }]
}

/// A draw of `k` into pixel `x` with no binding set.
fn call<'a>(
    k: &'a Kit,
    viewport: &'a [Viewport],
    vertex_buffers: &'a [Option<VertexBinding<'a, WebGpu>>],
    index: Option<IndexBinding<'a, WebGpu>>,
    range: DrawRange<'a, WebGpu>,
) -> DrawCall<'a, WebGpu> {
    DrawCall {
        program: &k.program,
        blend: &k.blend,
        depth_stencil: &k.depth_stencil,
        raster: &k.raster,
        vertex_layout: &k.vertex_layout,
        bindings: [None; 4],
        vertex_buffers,
        index,
        topology: Topology::TriangleList,
        restart: false,
        viewports: viewport,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range,
    }
}

fn u16_bytes(v: &[u16]) -> Vec<u8> {
    v.iter().flat_map(|i| i.to_le_bytes()).collect()
}

/// Each indexed draw of one pass reads its own index buffer's offset, format and storage.
///
/// Its program sees index plus base vertex and first instance plus the instance's place
/// ([`DrawRange`]'s rule), here for the first vertex of each draw's one triangle:
///
/// - pixel 0: 16-bit indices 0, 1, 2 at byte 0 of buffer X: vertex 0, instance 0;
/// - pixel 1: the same buffer at byte 6, indices 6, 7, 8: vertex 6;
/// - pixel 2: buffer Y's bytes as 16-bit indices 3, 1, 2: vertex 3;
/// - pixel 3: the same bytes at the same offset as 32-bit indices (3 + 1 * 65536 = 65539, 2, 0),
///   first instance 5: vertex 65539, instance 5;
/// - pixel 4: buffer Z, indices 9, 10, 11: vertex 9; then Z is rewritten with `Discard`, which gives it
///   new storage behind the recorded draw;
/// - pixel 5: Z again, now 12, 13, 14: vertex 12.
#[test]
fn each_indexed_draw_reads_its_own_index_offset_format_and_storage() {
    let mut b = device();
    let module = draw::program(&mut b, IDS_WGSL).unwrap();
    let k = Kit {
        program: module,
        ..kit(&mut b, Format::Rgba32Uint, 6, &draw::opaque())
    };
    let x = draw::buffer(&mut b, &u16_bytes(&[0, 1, 2, 6, 7, 8]), BufferUsage::INDEX).unwrap();
    let y = draw::buffer(&mut b, &u16_bytes(&[3, 1, 2, 0, 0, 0]), BufferUsage::INDEX).unwrap();
    let z = b
        .create_buffer(&BufferDesc {
            size: 8,
            usage: BufferUsage::INDEX | BufferUsage::COPY_DST,
            intent: MapIntent::Often,
        })
        .unwrap();
    b.write_buffer(&z, 0, &u16_bytes(&[9, 10, 11, 0]), WriteMode::Ordered);
    let one = |first_instance| DrawRange::Indexed {
        first: 0,
        count: 3,
        base_vertex: 0,
        first_instance,
        instances: 1,
    };
    let index = |buffer, offset, format| {
        Some(IndexBinding {
            buffer,
            offset,
            format,
        })
    };
    let renames = b.counters().renames;
    begin(&mut b, &k, [0.0; 4]);
    let draws = [
        (&x, 0, IndexFormat::U16, 0),
        (&x, 6, IndexFormat::U16, 0),
        (&y, 0, IndexFormat::U16, 0),
        (&y, 0, IndexFormat::U32, 5),
    ];
    for (at, (buffer, offset, format, first_instance)) in draws.into_iter().enumerate() {
        let viewport = pixel(at as u32);
        b.draw(&call(
            &k,
            &viewport,
            &[],
            index(buffer, offset, format),
            one(first_instance),
        ));
    }
    let viewport = pixel(4);
    b.draw(&call(
        &k,
        &viewport,
        &[],
        index(&z, 0, IndexFormat::U16),
        one(0),
    ));
    b.write_buffer(&z, 0, &u16_bytes(&[12, 13, 14, 0]), WriteMode::Discard);
    let viewport = pixel(5);
    b.draw(&call(
        &k,
        &viewport,
        &[],
        index(&z, 0, IndexFormat::U16),
        one(0),
    ));
    let got: Vec<u32> = finish(&mut b, &k, 16)
        .chunks(4)
        .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
        .collect();
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(b.counters().renames - renames, 1, "Z's rewrite renamed it");
    let want: Vec<u32> = [(0, 0), (6, 0), (3, 0), (65539, 5), (9, 0), (12, 0)]
        .iter()
        .flat_map(|&(v, i)| [v, i, 0, 1])
        .collect();
    assert_eq!(got, want);
}

/// Each draw of one pass reads its vertex stream at its own offset, directly or through a shadow.
///
/// One buffer holds the colour (10, 20, 30, 255) for vertices 0 to 2 and (200, 100, 50, 255) for 3
/// to 5, 4 bytes each. Read as `Unorm8x4` from byte 0 and from byte 12, and as `Unorm8x3` (which
/// WebGPU lacks, so a shadow is converted for each offset: alpha reads as one) from byte 0 and byte 12,
/// the four pixels show (10, 20, 30, 255), (200, 100, 50, 255), (10, 20, 30, 255) and
/// (200, 100, 50, 255). A first pass makes both shadows, so the checked pass makes none and binds
/// the two shadows one after the other in one pass.
#[test]
fn each_draw_reads_its_own_vertex_offset_directly_and_through_shadows() {
    let mut b = device();
    let program = draw::program(&mut b, STREAM_COLOUR_WGSL).unwrap();
    let layout_of = |b: &mut WebGpu, format| {
        b.create_vertex_layout(&draw::layout(&[(4, StepMode::Vertex)], &[(0, 0, format)]))
            .unwrap()
    };
    let direct = Kit {
        program,
        vertex_layout: layout_of(&mut b, VertexFormat::Unorm8x4),
        ..kit(&mut b, Format::Rgba8Unorm, 4, &draw::opaque())
    };
    let converted = Kit {
        program: draw::program(&mut b, STREAM_COLOUR_WGSL).unwrap(),
        vertex_layout: layout_of(&mut b, VertexFormat::Unorm8x3),
        ..kit(&mut b, Format::Rgba8Unorm, 4, &draw::opaque())
    };
    let (first, second) = ([10u8, 20, 30, 255], [200u8, 100, 50, 255]);
    let bytes: Vec<u8> = [first; 3]
        .into_iter()
        .chain([second; 3])
        .flatten()
        .collect();
    let colours = draw::buffer(&mut b, &bytes, BufferUsage::VERTEX).unwrap();
    let at = |b: &mut WebGpu, k: &Kit, x: u32, offset| {
        let viewport = pixel(x);
        let streams = [Some(VertexBinding {
            buffer: &colours,
            offset,
        })];
        let range = DrawRange::Vertices {
            first: 0,
            count: 3,
            first_instance: 0,
            instances: 1,
        };
        b.draw(&call(k, &viewport, &streams, None, range));
    };
    // The shadows of both offsets, made outside the checked pass (into the converted kit's target).
    begin(&mut b, &converted, [0.0; 4]);
    at(&mut b, &converted, 0, 0);
    at(&mut b, &converted, 1, 12);
    let made = finish(&mut b, &converted, 4);
    assert_eq!(
        made[..8],
        [first, second].concat(),
        "the shadows' first pass"
    );
    let converted_before = b.slow_paths().counts[SlowPath::VertexFormatConverted as usize];
    begin(&mut b, &direct, [0.0; 4]);
    at(&mut b, &direct, 0, 0);
    at(&mut b, &direct, 1, 12);
    at(&mut b, &converted, 2, 0);
    at(&mut b, &converted, 3, 12);
    let got = finish(&mut b, &direct, 4);
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(
        b.slow_paths().counts[SlowPath::VertexFormatConverted as usize],
        converted_before,
        "no shadow made again"
    );
    assert_eq!(got, [first, second, first, second].concat());
}
