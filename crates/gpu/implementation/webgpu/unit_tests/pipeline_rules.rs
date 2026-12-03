//! How a draw's blocks become a WebGPU pipeline and bind groups.
//!
//! Integer targets ignore blending; a format the device cannot blend is refused before any
//! pipeline is made; a draw with no colour target and no fragment program has no fragment stage;
//! depth bias moves triangles only; a storage buffer is bound at its own offset; a set keeps one
//! bind group a layout; draws not reading a packed target never split the pass.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;
use super::writes::{device, finish, read_buffer_back};

use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS,
    draw::{
        ColorAttachment, DepthAttachment, DispatchCall, DispatchGroups, DrawCall, DrawRange,
        LoadOp, PassDesc, StoreOp,
    },
    error::{DeviceStatus, LossReason},
    format::Format,
    resource::CompareFn,
    resource::{
        BindingEntry, BindingResource, BufferRange, BufferUsage, Extent, Origin, ReadSource,
        TextureRegion, TextureUsage,
    },
    shader::{Program, ShaderStage, StageSet},
    slow::SlowPath,
    state::{BlendComponent, BlendFactor, BlendOp, Topology},
};
use wcontainers_gpu_webgpu::WebGpu;

type B = WebGpu;

/// A triangle covering the target, `value` in every channel.
fn covering(value: &str, ty: &str) -> String {
    format!(
        "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {{
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 4.0 - 1.0, 0.5, 1.0);
}}
@fragment fn ps() -> @location(0) {ty} {{
    return {value};
}}
"
    )
}

fn adding() -> wcontainers_gpu::state::BlendDesc {
    let mut desc = draw::opaque();
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    desc.targets[0].blend = Some((add, add));
    desc
}

/// The blocks of a plain draw of one covering triangle.
struct Blocks {
    blend: <B as Gpu>::Blend,
    depth_stencil: <B as Gpu>::DepthStencil,
    raster: <B as Gpu>::Raster,
    layout: <B as Gpu>::VertexLayout,
}

fn blocks(b: &mut B, blend: &wcontainers_gpu::state::BlendDesc) -> Blocks {
    Blocks {
        blend: b.create_blend(blend).unwrap(),
        depth_stencil: b.create_depth_stencil(&draw::no_depth()).unwrap(),
        raster: b.create_raster(&draw::solid()).unwrap(),
        layout: b.create_vertex_layout(&draw::layout(&[], &[])).unwrap(),
    }
}

fn call<'a>(
    program: &'a <B as Gpu>::Program,
    k: &'a Blocks,
    topology: Topology,
) -> DrawCall<'a, B> {
    DrawCall {
        program,
        blend: &k.blend,
        depth_stencil: &k.depth_stencil,
        raster: &k.raster,
        vertex_layout: &k.layout,
        bindings: [None; 4],
        vertex_buffers: &[],
        index: None,
        topology,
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
    }
}

fn colour_pass<'a>(view: &'a <B as Gpu>::TextureView) -> PassDesc<'a, B> {
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear([0; 4]),
        store: StoreOp::Store,
    });
    pass
}

/// A depth attachment cleared to 0 and stored.
fn depth_cleared(view: &<B as Gpu>::TextureView) -> DepthAttachment<'_, B> {
    DepthAttachment {
        view,
        depth: Some(wcontainers_gpu::draw::AspectOps {
            load: LoadOp::Clear(0),
            store: StoreOp::Store,
            read_only: false,
        }),
        stencil: None,
    }
}

/// The texels of a 2 by 2 texture, as words.
fn words(b: &mut B, texture: &<B as Gpu>::Texture, bytes: usize) -> Vec<u32> {
    let source = ReadSource::Texture {
        region: TextureRegion {
            texture,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        },
        extent: Extent {
            width: 2,
            height: 2,
            depth_or_layers: 1,
        },
    };
    let rb = b.read_back(&source).unwrap();
    b.submit();
    b.wait_read(&rb);
    let mut out = vec![0; bytes];
    b.finish_read(rb, &mut out);
    out.as_chunks::<4>()
        .0
        .iter()
        .map(|c| u32::from_le_bytes(*c))
        .collect()
}

/// Blending into an integer target is ignored.
///
/// A blend on an integer target is ignored, as in every API: two adding draws of (3, 5, 7, 9)
/// into `rgba32uint` leave (3, 5, 7, 9).
#[test]
fn integer_targets_ignore_blending() {
    let mut b = device();
    let program = draw::program(&mut b, &covering("vec4u(3u, 5u, 7u, 9u)", "vec4u")).unwrap();
    let k = blocks(&mut b, &adding());
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (t, view) = draw::texture_2d(&mut b, Format::Rgba32Uint, 2, 2, usage).unwrap();
    b.begin_pass(&colour_pass(&view));
    for _ in 0..2 {
        b.draw(&call(&program, &k, Topology::TriangleList));
    }
    b.end_pass();
    assert_eq!(words(&mut b, &t, 64), [3, 5, 7, 9].repeat(4));
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Blending into a format the device cannot blend fails the device before a pipeline is made.
///
/// `r32float` on a device without float32-blendable.
#[test]
fn blending_an_unblendable_format_is_refused_before_a_pipeline() {
    let mut b = pollster::block_on(draw::device_without(
        &draw::instance(wgpu::Backends::all()),
        wgpu::Features::FLOAT32_BLENDABLE,
    ))
    .unwrap()
    .0;
    let program = draw::program(&mut b, &covering("vec4f(1.0)", "vec4f")).unwrap();
    let k = blocks(&mut b, &adding());
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (_, view) = draw::texture_2d(&mut b, Format::R32Float, 2, 2, usage).unwrap();
    let made = b.counters().pipelines;
    b.begin_pass(&colour_pass(&view));
    b.draw(&call(&program, &k, Topology::TriangleList));
    b.end_pass();
    b.submit();
    assert_eq!(b.counters().pipelines, made, "pipelines made");
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
}

/// A draw with no colour target has no fragment stage.
///
/// A draw with no colour target and no fragment program has no fragment stage: no program
/// writing nothing is made for it, while one into a colour target is.
#[test]
fn a_draw_with_no_colour_target_has_no_fragment_stage() {
    let mut b = device();
    let vs = draw::shader(
        &mut b,
        &covering("vec4f(1.0)", "vec4f"),
        "vs",
        ShaderStage::Vertex,
    )
    .unwrap();
    let program = b
        .create_program(&Program::Render {
            vertex: &vs,
            fragment: None,
        })
        .unwrap();
    let mut k = blocks(&mut b, &draw::opaque());
    let mut depth = draw::no_depth();
    depth.depth_write = true;
    depth.depth_compare = Some(CompareFn::Always);
    k.depth_stencil = b.create_depth_stencil(&depth).unwrap();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (_, depth_view) = draw::texture_2d(&mut b, Format::Depth32Float, 2, 2, usage).unwrap();
    let pass = PassDesc {
        colors: Default::default(),
        depth: Some(depth_cleared(&depth_view)),
        empty: None,
        occlusion: None,
    };
    b.begin_pass(&pass);
    b.draw(&call(&program, &k, Topology::TriangleList));
    b.end_pass();
    b.submit();
    assert!(!b.fills.no_fragment_made(), "a depth-only draw");
    let (_, view) = draw::texture_2d(&mut b, Format::Rgba8Unorm, 2, 2, usage).unwrap();
    b.begin_pass(&colour_pass(&view));
    b.draw(&call(&program, &k, Topology::TriangleList));
    b.end_pass();
    b.submit();
    assert!(b.fills.no_fragment_made(), "a draw into a colour target");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A storage buffer is read at its binding's offset.
///
/// A buffer holding word k = 1000 + k, bound read-only from byte 256: a dispatch copying its first
/// word out reads 1064.
#[test]
fn a_storage_buffer_is_read_at_its_offset() {
    let mut b = device();
    let text = "
@group(0) @binding(160) var<storage, read> source: array<u32>;
@group(0) @binding(161) var<storage, read_write> into: array<u32>;
@compute @workgroup_size(1) fn go() { into[0] = source[0]; }
";
    let s = draw::shader(&mut b, text, "go", ShaderStage::Compute).unwrap();
    let p = b.create_program(&Program::Compute(&s)).unwrap();
    let words: Vec<u8> = (0..128u32).flat_map(|k| (1000 + k).to_le_bytes()).collect();
    let from = draw::buffer(&mut b, &words, BufferUsage::STORAGE).unwrap();
    let into = draw::buffer(
        &mut b,
        &[0; 16],
        BufferUsage::STORAGE | BufferUsage::COPY_SRC,
    )
    .unwrap();
    let set = b
        .create_binding_set(&[
            BindingEntry {
                binding: 160,
                stages: StageSet::COMPUTE,
                resource: BindingResource::StorageBuffer {
                    range: BufferRange {
                        buffer: &from,
                        offset: 256,
                        size: 256,
                    },
                    writable: false,
                },
            },
            BindingEntry {
                binding: 161,
                stages: StageSet::COMPUTE,
                resource: BindingResource::StorageBuffer {
                    range: BufferRange {
                        buffer: &into,
                        offset: 0,
                        size: 16,
                    },
                    writable: true,
                },
            },
        ])
        .unwrap();
    let mut bindings = [None; MAX_BINDING_SETS];
    bindings[0] = Some(&set);
    b.dispatch(&DispatchCall {
        program: &p,
        bindings,
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    })
    .unwrap();
    let rb = read_buffer_back(&mut b, &into, 4);
    b.submit();
    assert_eq!(finish(&mut b, rb, 4), 1064u32.to_le_bytes());
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Only triangles are moved by depth bias.
///
/// With a constant bias of 1000 steps (slope 0), into `depth32float` cleared to 0 with depth
/// always passing: points and a triangle at depth 0.5. The points leave 0.5; the triangle leaves
/// 0.5 plus the bias, more than 0.5.
#[test]
fn depth_bias_moves_triangles_only() {
    let mut b = device();
    let triangle = draw::program(&mut b, &covering("vec4f(1.0)", "vec4f")).unwrap();
    // Points at the centres of three texels.
    let points = draw::program(
        &mut b,
        "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i % 2u) - 0.5, f32(i / 2u) - 0.5, 0.5, 1.0);
}
@fragment fn ps() -> @location(0) vec4f { return vec4f(1.0); }
",
    )
    .unwrap();
    let mut k = blocks(&mut b, &draw::opaque());
    let mut raster = draw::solid();
    raster.depth_bias = 1000.0f32.to_bits();
    k.raster = b.create_raster(&raster).unwrap();
    let mut depth = draw::no_depth();
    depth.depth_write = true;
    depth.depth_compare = Some(CompareFn::Always);
    k.depth_stencil = b.create_depth_stencil(&depth).unwrap();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    for (topology, program, biased) in [
        (Topology::PointList, &points, false),
        (Topology::TriangleList, &triangle, true),
    ] {
        let (d, depth_view) = draw::texture_2d(&mut b, Format::Depth32Float, 2, 2, usage).unwrap();
        let (_, view) = draw::texture_2d(&mut b, Format::Rgba8Unorm, 2, 2, usage).unwrap();
        let mut pass = colour_pass(&view);
        pass.depth = Some(depth_cleared(&depth_view));
        b.begin_pass(&pass);
        b.draw(&call(program, &k, topology));
        b.end_pass();
        let depths: Vec<f32> = words(&mut b, &d, 16)
            .into_iter()
            .map(f32::from_bits)
            .collect();
        let written: Vec<f32> = depths.into_iter().filter(|&z| z != 0.0).collect();
        assert!(!written.is_empty(), "{topology:?} drew");
        for z in written {
            assert_eq!(z > 0.5, biased, "{topology:?}: {z}");
            if !biased {
                assert_eq!(z, 0.5, "{topology:?}");
            }
        }
        assert_eq!(b.status(), DeviceStatus::Ok, "{topology:?}");
    }
}

/// Draws that do not read a packed target never split its pass.
///
/// Two draws writing over a `b5g6r5unorm` target in one pass: no `PackedTargetReadByBlend`.
#[test]
fn draws_not_reading_a_packed_target_do_not_split() {
    let mut b = device();
    let program = draw::program(&mut b, &covering("vec4f(0.5)", "vec4f")).unwrap();
    let k = blocks(&mut b, &draw::opaque());
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (_, view) = draw::texture_2d(&mut b, Format::B5g6r5Unorm, 2, 2, usage).unwrap();
    let before = b.slow_paths().counts[SlowPath::PackedTargetReadByBlend as usize];
    b.begin_pass(&colour_pass(&view));
    for _ in 0..2 {
        b.draw(&call(&program, &k, Topology::TriangleList));
    }
    b.end_pass();
    b.submit();
    let after = b.slow_paths().counts[SlowPath::PackedTargetReadByBlend as usize];
    assert_eq!(after - before, 0);
    assert_eq!(b.status(), DeviceStatus::Ok);
}
