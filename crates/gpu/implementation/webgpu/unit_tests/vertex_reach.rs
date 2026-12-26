//! A converted vertex stream is built where it fits one storage binding.
//!
//! A converted vertex stream is built where its bytes fit one storage binding, and every element
//! of it is converted.
//!
//! A stream of a format WebGPU lacks (`uint8x3`) is converted into a shadow by a program reading
//! the source through one storage binding: from the source's offset rounded down to
//! `min_storage_buffer_offset_alignment`, up to the end of the stream's last element, which must
//! fit `max_storage_buffer_binding_size` in whole words. A stream past that is refused (the device
//! fails). On a device made with a storage binding of 1 MiB, streams from 2 MiB and a half of the
//! alignment into a buffer run to its end: the largest that fits is built and draws its last two
//! elements as written; one 4 bytes longer is refused.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;

use wcontainers_gpu::{
    Gpu,
    draw::{ColorAttachment, DrawCall, DrawRange, LoadOp, PassDesc, StoreOp, VertexBinding},
    error::{DeviceStatus, LossReason},
    format::Format,
    resource::{BufferUsage, Extent, Origin, ReadSource, TextureRegion, TextureUsage},
    state::{StepMode, Topology, VertexFormat},
};
use wcontainers_gpu_webgpu::WebGpu;

/// The storage binding the device is made with.
const BINDING: u64 = 1 << 20;
/// Bytes from one element to the next, and those an element's attribute takes.
const ELEMENT_STRIDE: u64 = 4;
const SPAN: u64 = 3;

/// Two points, each carrying its element's attribute into its own texel.
const POINTS_WGSL: &str = "
struct O { @builtin(position) p: vec4f, @location(0) @interpolate(flat) v: vec4u }
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) v: vec4u) -> O {
    return O(vec4f(f32(i % 2u) - 0.5, 0.0, 0.0, 1.0), v);
}
@fragment fn ps(i: O) -> @location(0) vec4u { return i.v; }
";

/// The three bytes of element `k`.
fn element(k: u64) -> [u8; 3] {
    [(k % 251) as u8, (k / 251 % 251) as u8, 7]
}

/// Draws a stream's last two elements; answers their texels.
///
/// Draws the last two elements of a stream from `offset` to the end of a buffer of `size`
/// bytes; answers their texels, or None when the device failed.
fn last_two(b: &mut WebGpu, size: u64, offset: u64) -> Option<Vec<u32>> {
    let count = (size - offset - SPAN) / ELEMENT_STRIDE + 1;
    let mut bytes = vec![0u8; size as usize];
    for k in 0..count {
        let at = (offset + k * ELEMENT_STRIDE) as usize;
        bytes[at..at + SPAN as usize].copy_from_slice(&element(k));
    }
    let buffer = draw::buffer(b, &bytes, BufferUsage::VERTEX).unwrap();
    let program = draw::program(b, POINTS_WGSL).unwrap();
    let blend = b.create_blend(&draw::opaque()).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b
        .create_vertex_layout(&draw::layout(
            &[(ELEMENT_STRIDE as u32, StepMode::Vertex)],
            &[(0, 0, VertexFormat::Uint8x3)],
        ))
        .unwrap();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (target, view) = draw::texture_2d(b, Format::Rgba32Uint, 2, 1, usage).unwrap();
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
            buffer: &buffer,
            offset,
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
            first: (count - 2) as u32,
            count: 2,
            first_instance: 0,
            instances: 1,
        },
    });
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
            width: 2,
            height: 1,
            depth_or_layers: 1,
        },
    };
    let rb = b.read_back(&source).unwrap();
    b.submit();
    b.wait_read(&rb);
    let mut out = vec![0; 32];
    b.finish_read(rb, &mut out);
    Some(
        out.as_chunks::<4>()
            .0
            .iter()
            .map(|c| u32::from_le_bytes(*c))
            .collect(),
    )
}

#[test]
fn a_converted_stream_is_built_where_it_fits_one_binding() {
    let instance = draw::instance(wgpu::Backends::all());
    let adapter =
        pollster::block_on(instance.request_adapter(&Default::default())).expect("an adapter");
    let make = || {
        let mut desc = WebGpu::device_descriptor(&adapter);
        desc.required_limits.max_storage_buffer_binding_size = BINDING;
        let (device, queue) = pollster::block_on(adapter.request_device(&desc)).expect("a device");
        WebGpu::new(&adapter, device, queue).expect("the back end")
    };
    let mut b = make();
    let align = u64::from(b.device.limits().min_storage_buffer_offset_alignment);
    // Half the alignment past an aligned place, in whole words.
    let into = (align / 2).next_multiple_of(4);
    let offset = (2 << 20) + into;
    // The binding runs from `offset - into`: the stream's bytes up to its last element's end are
    // `into + (count - 1) * ELEMENT_STRIDE + SPAN`, which a buffer ending `BINDING - into` bytes after the
    // offset (rounded down to the last whole element) keeps within the binding.
    let fits = offset + BINDING - into;
    let reach = |size: u64| into + (size - offset - SPAN) / ELEMENT_STRIDE * ELEMENT_STRIDE + SPAN;
    assert!(reach(fits) <= BINDING && reach(fits + 4) > BINDING);
    let count = (fits - offset - SPAN) / ELEMENT_STRIDE + 1;
    let want: Vec<u32> = [count - 2, count - 1]
        .iter()
        .flat_map(|&k| {
            let [x, y, z] = element(k);
            [u32::from(x), u32::from(y), u32::from(z), 1]
        })
        .collect();
    let before = b.counters().conversion_dispatches;
    assert_eq!(
        last_two(&mut b, fits, offset),
        Some(want),
        "the largest that fits"
    );
    // Whole workgroups of 64 elements in one dispatch (within the device's per-dimension limit),
    // then one for the rest.
    let whole = count / 64;
    assert!(whole <= u64::from(b.device.limits().max_compute_workgroups_per_dimension));
    let dispatches = u64::from(whole > 0) + u64::from(!count.is_multiple_of(64));
    let made = b.counters().conversion_dispatches - before;
    assert_eq!(made, dispatches, "dispatches");
    let mut b = make();
    assert_eq!(last_two(&mut b, fits + 4, offset), None, "4 bytes more");
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
    assert_eq!(
        b.counters().conversion_dispatches,
        0,
        "refused before it is converted"
    );
}
