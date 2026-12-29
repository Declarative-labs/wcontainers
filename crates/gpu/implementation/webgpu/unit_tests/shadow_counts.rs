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
    Gpu, MAX_BINDING_SETS, Object,
    draw::{
        ColorAttachment, DispatchCall, DispatchGroups, DrawCall, DrawRange, LoadOp, PassDesc,
        StoreOp, VertexBinding,
    },
    error::DeviceStatus,
    format::Format,
    resource::{
        BindingEntry, BindingResource, BufferRange, BufferUsage, Extent, Origin, ReadSource,
        TextureRegion, TextureUsage,
    },
    shader::{Program, ShaderStage, StageSet},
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
pub(super) fn shadows_go_with_their_buffer_or_layout() {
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

/// A buffer that a program writes as storage is converted anew for the draws after it, though another set of the same range, which
/// its programs only read, lives and was made first; and a set is taken by no program that writes what the set only lets it read.
#[test]
pub(super) fn a_range_is_converted_again_after_it_is_written_through_a_set_of_its_own() {
    const STORAGE: u32 = 160;
    let compute = |b: &mut WebGpu, access: &str, body: &str| {
        let source = format!(
            "@group(0) @binding({STORAGE}) var<storage, {access}> all: array<u32>;
@group(0) @binding(161) var<storage, read_write> told: array<u32>;
@compute @workgroup_size(4) fn go(@builtin(local_invocation_index) i: u32) {{ {body} }}"
        );
        let shader = draw::shader(b, &source, "go", ShaderStage::Compute).unwrap();
        b.create_program(&Program::Compute(&shader)).unwrap()
    };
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
    let usage = TextureUsage::RENDER.union(TextureUsage::COPY_SRC);
    let (texture, view) = draw::texture_2d(&mut b, Format::Rgba8Uint, 4, 1, usage).unwrap();
    let usage = BufferUsage::VERTEX.union(BufferUsage::STORAGE);
    let stream = draw::buffer(&mut b, &[1; 16], usage).unwrap();
    let told = draw::buffer(&mut b, &[0; 16], BufferUsage::STORAGE).unwrap();
    let set = |b: &mut WebGpu, writable| {
        let entry = |binding, buffer, writable| BindingEntry {
            binding,
            stages: StageSet::COMPUTE,
            resource: BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer,
                    offset: 0,
                    size: 16,
                },
                writable,
            },
        };
        let entries = [entry(STORAGE, &stream, writable), entry(161, &told, true)];
        b.create_binding_set(&entries).unwrap()
    };
    let [read, written] = [false, true].map(|writable| set(&mut b, writable));
    let shown = |b: &mut WebGpu| -> Vec<u8> {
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
            vertex_buffers: &[Some(VertexBinding {
                buffer: &stream,
                offset: 0,
            })],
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
                count: 4,
                first_instance: 0,
                instances: 1,
            },
        });
        b.end_pass();
        let mut texels = vec![0; 16];
        let region = TextureRegion {
            texture: &texture,
            mip: 0,
            layer: 0,
            origin: Origin { x: 0, y: 0, z: 0 },
            stencil: false,
        };
        let extent = Extent {
            width: 4,
            height: 1,
            depth_or_layers: 1,
        };
        b.read_back_now(&ReadSource::Texture { region, extent }, &mut texels)
            .unwrap();
        texels
    };
    let run = |b: &mut WebGpu, program: &<WebGpu as Gpu>::Program, set| {
        let mut bindings = [None; MAX_BINDING_SETS];
        bindings[0] = Some(set);
        b.dispatch(&DispatchCall {
            program,
            bindings,
            immediates: &[],
            groups: DispatchGroups::Direct([1, 1, 1]),
        })
    };
    let reads = compute(&mut b, "read", "told[i] = all[i];");
    let writes = compute(
        &mut b,
        "read_write",
        "told[i] = 1u; all[i] = 0x07060504u + i;",
    );
    assert_eq!(shown(&mut b), [1, 1, 1, 1].repeat(4));
    run(&mut b, &reads, &read).unwrap();
    run(&mut b, &writes, &written).unwrap();
    let after: Vec<u8> = (0..4).flat_map(|i| [4 + i, 5, 6, 1]).collect();
    assert_eq!(shown(&mut b), after);
    assert_eq!(b.status(), DeviceStatus::Ok);
    // A program may read what a set lets it write.
    run(&mut b, &reads, &written).unwrap();
    let mut words = vec![0; 16];
    let source = ReadSource::Buffer {
        buffer: &told,
        offset: 0,
        size: 16,
    };
    b.read_back_now(&source, &mut words).unwrap();
    let all: Vec<u8> = (0..4u32)
        .flat_map(|i| (0x0706_0504 + i).to_le_bytes())
        .collect();
    assert_eq!(words, all);
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert!(run(&mut b, &writes, &read).is_err() || b.status() != DeviceStatus::Ok);
}
