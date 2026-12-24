//! What is recorded first happens first, where the back end has to see to it itself.
//!
//! A write goes ahead of the recorded commands unless what it writes is marked as used by them: by a copy that reads its
//! source through a draw, by a conversion of vertices, by the results of queries. A wait returns once its work is done.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;
use super::writes::{buffer, device, finish, read_buffer_back};

use wcontainers_gpu::{
    Gpu,
    caps::Features,
    draw::{AspectOps, DepthAttachment, DrawCall, DrawRange, LoadOp, PassDesc, StoreOp},
    error::{DeviceStatus, GpuError},
    format::Format,
    resource::{
        BufferUsage, CompareFn, CopyBufferTexture, Extent, MapIntent, Origin, QueryKind,
        ReadSource, TextureDesc, TextureDimension, TextureRegion, TextureUsage, TextureViewDesc,
        ViewDimension, WriteMode,
    },
    shader::{Program, ShaderStage},
    state::{DepthStencilDesc, Topology},
};
use wcontainers_gpu_webgpu::WebGpu;

/// The side of the textures here.
const SIDE: u32 = 4;

fn texture(b: &mut WebGpu, format: Format, usage: TextureUsage) -> <WebGpu as Gpu>::Texture {
    let desc = TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: SIDE,
        height: SIDE,
        depth_or_layers: 1,
        mip_levels: 1,
        samples: 1,
        usage,
        cube: false,
        reinterpret: false,
    };
    b.create_texture(&desc).unwrap()
}

fn whole(texture: &<WebGpu as Gpu>::Texture) -> TextureRegion<'_, WebGpu> {
    TextureRegion {
        texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    }
}

/// The square of `side` texels.
fn square(side: u32) -> Extent {
    Extent {
        width: side,
        height: side,
        depth_or_layers: 1,
    }
}

/// A pass into `depth` alone that loads it, or clears it to `clear`.
fn depth_pass(depth: &<WebGpu as Gpu>::TextureView, clear: Option<f32>) -> PassDesc<'_, WebGpu> {
    PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view: depth,
            depth: Some(AspectOps {
                load: clear.map_or(LoadOp::Load, |c| LoadOp::Clear(c.to_bits())),
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: None,
        }),
        empty: None,
        occlusion: None,
    }
}

fn depth_view(b: &mut WebGpu, texture: &<WebGpu as Gpu>::Texture) -> <WebGpu as Gpu>::TextureView {
    let desc = TextureViewDesc {
        format: Format::Depth32Float,
        dimension: ViewDimension::D2,
        base_mip: 0,
        mip_count: 1,
        base_layer: 0,
        layer_count: 1,
        stencil: false,
    };
    b.create_view(texture, &desc).unwrap()
}

/// Texels copied out are those before a write that follows, which the texture then holds: of a colour and of a 4-bit
/// format, and part of a depth level, which a draw reads.
#[test]
fn a_write_after_a_copy_out_lands_after_it() {
    let depth = |d: f32| d.to_le_bytes().to_vec();
    for (format, first, then) in [
        (Format::Rgba8Unorm, vec![1, 2, 3, 4], vec![5, 6, 7, 8]),
        (Format::Bgra4Unorm, vec![0x12, 0x34], vec![0x56, 0x78]),
        (Format::Depth32Float, depth(0.25), depth(0.75)),
    ] {
        let mut b = device();
        let texel = first.len();
        let both = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
        let drawn = match format {
            Format::Depth32Float => TextureUsage::RENDER,
            _ => TextureUsage::empty(),
        };
        let t = texture(&mut b, format, both | TextureUsage::SAMPLE | drawn);
        let out = buffer(&mut b, 512, BufferUsage::empty(), MapIntent::Rarely);
        let count = (SIDE * SIDE) as usize;
        let pitch = SIDE * texel as u32;
        let write = |b: &mut WebGpu, of: &[u8]| {
            let texels = of.repeat(count);
            let all = square(SIDE);
            b.write_texture(&whole(&t), all, &texels, pitch, SIDE, WriteMode::Ordered);
        };
        write(&mut b, &first);
        let place = CopyBufferTexture {
            buffer: &out,
            offset: 0,
            row_pitch: 256,
            rows_per_layer: 2,
        };
        b.copy_texture_to_buffer(&whole(&t), &place, square(2));
        write(&mut b, &then);
        let copied = read_buffer_back(&mut b, &out, 512);
        let source = ReadSource::Texture {
            region: whole(&t),
            extent: square(SIDE),
        };
        let held = b.read_back(&source).unwrap();
        b.submit();
        let copied = finish(&mut b, copied, 512);
        for row in copied.chunks(256) {
            assert_eq!(row[..2 * texel], first.repeat(2), "{format:?}");
        }
        let held = finish(&mut b, held, count * texel);
        assert_eq!(held, then.repeat(count), "{format:?}");
        assert_eq!(b.status(), DeviceStatus::Ok, "{format:?}");
    }
}

/// The results of queries reach their buffer before a write that follows; they go to multiples of eight bytes, and are
/// taken outside a pass, as timestamps are written.
#[test]
fn query_results_come_before_a_later_write() {
    let mut b = device();
    let set = b.create_query_set(QueryKind::OcclusionAny, 1).unwrap();
    let out = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    b.write_buffer(&out, 0, &[0xee; 16], WriteMode::Ordered);
    b.resolve_queries(&set, 0, 1, &out, 0).unwrap();
    b.write_buffer(&out, 0, &[9; 4], WriteMode::Ordered);
    let got = read_buffer_back(&mut b, &out, 16);
    b.submit();
    let got = finish(&mut b, got, 16);
    assert_eq!(got, [[9u8; 4], [0; 4], [0xee; 4], [0xee; 4]].concat());
    let unaligned = GpuError::Invalid("query results go to multiples of 8 bytes");
    assert_eq!(b.resolve_queries(&set, 0, 1, &out, 4), Err(unaligned));
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let depth = texture(&mut b, Format::Depth32Float, usage);
    let view = depth_view(&mut b, &depth);
    b.begin_pass(&depth_pass(&view, Some(1.0)));
    let inside = GpuError::Invalid("query results are taken outside a pass");
    assert_eq!(b.read_queries(&set, 0, 1).map(|_| ()), Err(inside));
    b.end_pass();
    if b.caps().features.contains(Features::TIMESTAMPS) {
        let times = b.create_query_set(QueryKind::Timestamp, 1).unwrap();
        b.begin_pass(&depth_pass(&view, None));
        let inside = GpuError::Invalid("timestamps are written outside a pass");
        assert_eq!(b.write_timestamp(&times, 0), Err(inside));
        b.end_pass();
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A pass of a depth target alone covers that target where a draw names no viewport and no scissor.
#[test]
fn a_depth_pass_alone_has_the_size_of_its_target() {
    let mut b = device();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let depth = texture(&mut b, Format::Depth32Float, usage);
    let view = depth_view(&mut b, &depth);
    let text = "@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
        return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.25, 1.0);
    }";
    let vertex = draw::shader(&mut b, text, "vs", ShaderStage::Vertex).unwrap();
    let program = b
        .create_program(&Program::Render {
            vertex: &vertex,
            fragment: None,
        })
        .unwrap();
    let blend = b.create_blend(&draw::opaque()).unwrap();
    let depth_stencil = b
        .create_depth_stencil(&DepthStencilDesc {
            depth_compare: Some(CompareFn::Always),
            depth_write: true,
            ..draw::no_depth()
        })
        .unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
    b.begin_pass(&depth_pass(&view, Some(1.0)));
    b.draw(&DrawCall {
        program: &program,
        blend: &blend,
        depth_stencil: &depth_stencil,
        raster: &raster,
        vertex_layout: &layout,
        bindings: [None; 4],
        vertex_buffers: &[],
        index: None,
        topology: Topology::TriangleList,
        restart: false,
        viewports: &[],
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first: 0,
            count: 3,
            first_instance: 0,
            instances: 1,
        },
    });
    b.end_pass();
    let source = ReadSource::Texture {
        region: whole(&depth),
        extent: square(SIDE),
    };
    let held = b.read_back(&source).unwrap();
    b.submit();
    let held = finish(&mut b, held, (SIDE * SIDE * 4) as usize);
    assert_eq!(held, 0.25f32.to_le_bytes().repeat((SIDE * SIDE) as usize));
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Work waited for is done, however long it takes: 64 copies of 16 MiB.
#[test]
fn work_waited_for_is_done() {
    const SIZE: u64 = 16 << 20;
    let mut b = device();
    let [from, to] = [(); 2].map(|()| {
        let usage = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
        buffer(&mut b, SIZE, usage, MapIntent::Rarely)
    });
    for _ in 0..64 {
        b.copy_buffer(&from, 0, &to, 0, SIZE);
    }
    let fence = b.submit();
    b.wait_fence(&fence);
    assert!(b.fence_done(&fence));
    assert_eq!(b.status(), DeviceStatus::Ok);
}
