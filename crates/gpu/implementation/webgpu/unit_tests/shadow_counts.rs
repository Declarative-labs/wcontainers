//! Converted vertex streams' shadows go with the buffer or the vertex layout they were made for.
//!
//! A layout with a `uint8x3` attribute, which WebGPU lacks, is read through a shadow stream
//! (`VertexFormatConverted`): one plan per layout, made with it, and one shadow per source
//! buffer and offset, made by the first draw reading it.
//! Destroying a buffer drops its shadows and no other's; destroying the layout drops its plan
//! and every shadow made for it.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;
use super::writes::device;

use wcontainers_gpu::{
    Gpu, Object,
    draw::{ColorAttachment, DrawCall, DrawRange, LoadOp, PassDesc, StoreOp, VertexBinding},
    error::DeviceStatus,
    format::Format,
    resource::{BufferUsage, TextureUsage},
    state::{StepMode, Topology, VertexFormat},
};
use wcontainers_gpu_webgpu::WebGpu;

const POINTS_WGSL: &str = "
struct O { @builtin(position) p: vec4f, @location(0) @interpolate(flat) v: vec4u }
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) v: vec4u) -> O {
    return O(vec4f(f32(i) * 0.5 - 0.75, 0.0, 0.0, 1.0), v);
}
@fragment fn ps(i: O) -> @location(0) vec4u { return i.v; }
";

#[test]
fn shadows_go_with_their_buffer_or_layout() {
    let mut b = device();
    let program = draw::program(&mut b, POINTS_WGSL).unwrap();
    let blend = b.create_blend(&draw::opaque()).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b
        .create_vertex_layout(&draw::layout(
            &[(4, StepMode::Vertex)],
            &[(0, 0, VertexFormat::Uint8x3)],
        ))
        .unwrap();
    let usage = TextureUsage::RENDER;
    let (_, view) = draw::texture_2d(&mut b, Format::Rgba8Uint, 4, 1, usage).unwrap();
    let streams: Vec<_> = (0..2)
        .map(|k| draw::buffer(&mut b, &[k; 16], BufferUsage::VERTEX).unwrap())
        .collect();
    let draw_from = |b: &mut WebGpu, buffer: &<WebGpu as Gpu>::Buffer, offset: u64| {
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
        b.draw(&DrawCall {
            program: &program,
            blend: &blend,
            depth_stencil: &depth_stencil,
            raster: &raster,
            vertex_layout: &layout,
            bindings: [None; 4],
            vertex_buffers: &[Some(VertexBinding { buffer, offset })],
            index: None,
            topology: Topology::PointList,
            restart: false,
            viewports: &[],
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first: 0,
                count: 2,
                first_instance: 0,
                instances: 1,
            },
        });
        b.end_pass();
        b.submit();
    };
    assert_eq!(b.vertices.held(), (1, 0), "the layout made, no draw yet");
    draw_from(&mut b, &streams[0], 0);
    draw_from(&mut b, &streams[0], 4);
    draw_from(&mut b, &streams[1], 0);
    assert_eq!(b.vertices.held(), (1, 3), "two buffers, one at two offsets");
    let [first, second] = <[_; 2]>::try_from(streams).ok().unwrap();
    b.destroy(Object::Buffer(first));
    assert_eq!(b.vertices.held(), (1, 1), "the first buffer destroyed");
    draw_from(&mut b, &second, 8);
    assert_eq!(
        b.vertices.held(),
        (1, 2),
        "the second buffer at another offset"
    );
    b.destroy(Object::VertexLayout(layout.clone()));
    assert_eq!(b.vertices.held(), (0, 0), "the layout destroyed");
    b.destroy(Object::Buffer(second));
    assert_eq!(b.status(), DeviceStatus::Ok);
}
