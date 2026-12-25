//! Refused calls, level views, destroys and costs the interface states.
//!
//! Calls the interface refuses, the size a view of a level draws at, and a read back the host
//! answers costing no submit.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;
use super::writes::device;

use wcontainers_gpu::{
    Gpu,
    caps::Features,
    draw::{ColorAttachment, DrawCall, DrawRange, LoadOp, PassDesc, StoreOp},
    error::{DeviceStatus, GpuError},
    format::Format,
    resource::{
        BufferDesc, BufferRange, BufferUsage, Extent, MapIntent, Origin, QueryKind, ReadSource,
        TextureDesc, TextureDimension, TextureRegion, TextureUsage, TextureViewDesc, ViewDimension,
        WriteMode,
    },
    state::Topology,
};
use wcontainers_gpu_webgpu::WebGpu;

type B = WebGpu;

/// A white triangle covering the target.
const WHITE_WGSL: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 4.0 - 1.0, 0.0, 1.0);
}
@fragment fn ps() -> @location(0) vec4f {
    return vec4f(1.0);
}
";

/// WebGPU has no transform feedback: capturing vertices is absent.
#[test]
fn capturing_vertices_is_absent() {
    let mut b = device();
    let program = draw::program(&mut b, WHITE_WGSL).unwrap();
    let blend = b.create_blend(&draw::opaque()).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
    let target = b
        .create_buffer(&BufferDesc {
            size: 64,
            usage: BufferUsage::CAPTURE,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    let call = DrawCall {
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
    };
    let targets = [BufferRange {
        buffer: &target,
        offset: 0,
        size: 64,
    }];
    assert_eq!(
        b.capture_vertices(&call, &targets, false),
        Err(GpuError::Absent(Features::TRANSFORM_FEEDBACK))
    );
}

/// WebGPU tells whether samples passed, not how many: a set of counts is absent.
#[test]
fn counting_samples_is_absent() {
    let mut b = device();
    let counts = b.create_query_set(QueryKind::Occlusion, 1).map(|_| ());
    assert_eq!(counts, Err(GpuError::Absent(Features::OCCLUSION_COUNT)));
    assert!(b.create_query_set(QueryKind::OcclusionAny, 1).is_ok());
}

/// A timestamp is written only into a timestamp set, at an index inside it.
///
/// Where the device has timestamps: index 0 of an occlusion set and index 2 of a timestamp set
/// of 2 are refused; index 1 of the timestamp set is taken.
#[test]
fn timestamps_go_only_inside_a_timestamp_set() {
    let mut b = device();
    if !b.caps().features.contains(Features::TIMESTAMPS) {
        eprintln!("no timestamps here: nothing to check");
        return;
    }
    let outside = Err(GpuError::Invalid("a timestamp outside a timestamp set"));
    let occlusion = b.create_query_set(QueryKind::OcclusionAny, 2).unwrap();
    let timestamps = b.create_query_set(QueryKind::Timestamp, 2).unwrap();
    assert_eq!(
        b.write_timestamp(&occlusion, 0),
        outside,
        "an occlusion set"
    );
    assert_eq!(b.write_timestamp(&timestamps, 2), outside, "past the set");
    assert_eq!(b.write_timestamp(&timestamps, 1), Ok(()), "inside");
    // WebGPU's clock never changes its rate under a timestamp.
    assert_eq!(b.timestamps_disjoint(), Ok(false));
    b.submit();
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A buffer as large as `max_buffer_size` is made; one word larger is refused.
///
/// On a device made with a `max_buffer_size` of 1 MiB.
#[test]
fn buffers_are_made_up_to_the_largest_size() {
    let instance = draw::instance(wgpu::Backends::all());
    let adapter =
        pollster::block_on(instance.request_adapter(&Default::default())).expect("an adapter");
    let mut desc = WebGpu::device_descriptor(&adapter);
    desc.required_limits.max_buffer_size = 1 << 20;
    let (device, queue) = pollster::block_on(adapter.request_device(&desc)).expect("a device");
    let mut b = WebGpu::new(&adapter, device, queue).expect("the back end");
    assert_eq!(b.caps().limits.max_buffer_size, 1 << 20);
    let made = |b: &mut B, size| {
        b.create_buffer(&BufferDesc {
            size,
            usage: BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .map(|_| ())
    };
    assert_eq!(made(&mut b, 1 << 20), Ok(()), "the largest");
    assert_eq!(
        made(&mut b, (1 << 20) + 4),
        Err(GpuError::Invalid("buffer larger than max_buffer_size")),
        "a word more"
    );
}

/// A view of a level draws at that level's size.
///
/// An 8 by 8 texture of 3 levels, drawn into through a view of level 1 with no viewport or
/// scissor given: every texel of the 4 by 4 level holds the colour; levels 0 and 2 stay zero.
#[test]
fn a_view_of_a_level_draws_at_its_size() {
    let mut b = device();
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 8,
            height: 8,
            depth_or_layers: 1,
            mip_levels: 3,
            samples: 1,
            usage: TextureUsage::RENDER | TextureUsage::COPY_SRC,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let view = b
        .create_view(
            &t,
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension: ViewDimension::D2,
                base_mip: 1,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .unwrap();
    let program = draw::program(&mut b, WHITE_WGSL).unwrap();
    let blend = b.create_blend(&draw::opaque()).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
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
    for mip in 0..3 {
        let side = 8u32 >> mip;
        let source = ReadSource::Texture {
            region: TextureRegion {
                texture: &t,
                mip,
                layer: 0,
                origin: Origin::default(),
                stencil: false,
            },
            extent: Extent {
                width: side,
                height: side,
                depth_or_layers: 1,
            },
        };
        let rb = b.read_back(&source).unwrap();
        b.submit();
        b.wait_read(&rb);
        let mut got = vec![0; (side * side * 4) as usize];
        b.finish_read(rb, &mut got);
        let want: Vec<u8> = if mip == 1 {
            [255, 255, 255, 255].repeat((side * side) as usize)
        } else {
            vec![0; (side * side * 4) as usize]
        };
        assert_eq!(got, want, "level {mip}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Waiting for a read back the host answers from its own copy submits nothing.
///
/// The blocks of a BC texture held decoded are read back from the host's copy: the wait finds
/// the answer ready and leaves the encoder being recorded alone.
#[test]
fn a_read_back_the_host_answers_submits_nothing() {
    let mut b = pollster::block_on(draw::device_without(
        &draw::instance(wgpu::Backends::all()),
        wgpu::Features::TEXTURE_COMPRESSION_BC,
    ))
    .unwrap()
    .0;
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Bc3RgbaUnorm,
            width: 4,
            height: 4,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let region = TextureRegion {
        texture: &t,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    };
    let four = Extent {
        width: 4,
        height: 4,
        depth_or_layers: 1,
    };
    let block: Vec<u8> = (0..16).collect();
    b.write_texture(&region, four, &block, 16, 1, WriteMode::Ordered);
    b.submit();
    let serial = b.serial;
    let rb = b
        .read_back(&ReadSource::Texture {
            region,
            extent: four,
        })
        .unwrap();
    b.wait_read(&rb);
    assert_eq!(b.serial, serial, "submits");
    let mut got = vec![0; 16];
    b.finish_read(rb, &mut got);
    assert_eq!(got, block);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A buffer no recorded work uses is destroyed at once, though other work is being recorded.
#[test]
fn a_buffer_no_recorded_work_uses_goes_at_once() {
    use wcontainers_gpu::Object;
    let mut b = device();
    let made = |b: &mut B| {
        b.create_buffer(&BufferDesc {
            size: 16,
            usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap()
    };
    let (x, y, z) = (made(&mut b), made(&mut b), made(&mut b));
    b.submit();
    b.copy_buffer(&y, 0, &z, 0, 16);
    let raw = crate::buffer_of(&b, &x).unwrap().raw.borrow().clone();
    b.destroy(Object::Buffer(x));
    b.queue.write_buffer(&raw, 0, &[1; 4]);
    b.submit();
    assert_eq!(
        b.status(),
        DeviceStatus::Lost(wcontainers_gpu::error::LossReason::Error)
    );
}

/// A buffer destroyed while recorded work uses it is destroyed at the submit of that work.
///
/// Its storage takes a write from the queue until that submit; after it, a write into the storage
/// is an error of the device.
#[test]
fn a_buffer_destroyed_in_recorded_work_goes_at_the_submit() {
    use wcontainers_gpu::Object;
    let mut b = device();
    let made = |b: &mut B| {
        b.create_buffer(&BufferDesc {
            size: 16,
            usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap()
    };
    let (x, y) = (made(&mut b), made(&mut b));
    b.copy_buffer(&x, 0, &y, 0, 16);
    let raw = crate::buffer_of(&b, &x).unwrap().raw.borrow().clone();
    b.destroy(Object::Buffer(x));
    b.queue.write_buffer(&raw, 0, &[1; 4]);
    assert_eq!(b.status(), DeviceStatus::Ok, "before the submit");
    b.submit();
    b.queue.write_buffer(&raw, 0, &[1; 4]);
    b.submit();
    assert_eq!(
        b.status(),
        DeviceStatus::Lost(wcontainers_gpu::error::LossReason::Error),
        "after it"
    );
}

/// A draw into a pass with no attachments takes the pipeline `prepare` made for no targets.
///
/// Prepared with no colour or depth target and one sample, a triangle list drawn in an empty pass
/// of 4 by 4 builds no pipeline (`PipelineMiss` unchanged).
#[test]
fn a_prepared_pipeline_for_no_targets_serves_an_empty_pass() {
    use wcontainers_gpu::{PrepareDesc, draw::EmptyPass, slow::SlowPath, state::TargetLayout};
    let mut b = device();
    let program = draw::program(&mut b, WHITE_WGSL).unwrap();
    let blend = b.create_blend(&draw::opaque()).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
    b.prepare(&PrepareDesc {
        program: &program,
        blend: &blend,
        depth_stencil: &depth_stencil,
        raster: &raster,
        vertex_layout: &layout,
        targets: TargetLayout {
            colors: Default::default(),
            depth_stencil: None,
            samples: 1,
        },
        topology: Topology::TriangleList,
        layouts: Default::default(),
    });
    let misses = b.slow_paths().counts[SlowPath::PipelineMiss as usize];
    b.begin_pass(&PassDesc {
        colors: Default::default(),
        depth: None,
        empty: Some(EmptyPass {
            width: 4,
            height: 4,
            samples: 1,
        }),
        occlusion: None,
    });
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
    b.submit();
    assert_eq!(
        b.slow_paths().counts[SlowPath::PipelineMiss as usize],
        misses
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A pass with nothing to draw into names its size; draws belong inside a pass and submits outside one; a read back is taken
/// once it has arrived. Each rule broken loses the device.
#[test]
fn calls_out_of_place_lose_the_device() {
    use wcontainers_gpu::error::LossReason;
    let lost = DeviceStatus::Lost(LossReason::Error);
    let nothing = || PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    let mut b = device();
    b.begin_pass(&nothing());
    assert_eq!(b.status(), lost, "a pass of no size");
    let mut b = device();
    let p = draw::prepare(
        &mut b,
        wcontainers_graphics_test::scene::Scene::Triangle,
        draw::Twist::None,
    )
    .unwrap();
    draw::draw(&mut b, &p);
    assert_eq!(b.status(), lost, "a draw outside a pass");
    let mut b = device();
    let t = draw::targets(&mut b, None).unwrap();
    draw::begin(&mut b, &t, true);
    assert_eq!(b.status(), DeviceStatus::Ok);
    b.submit();
    assert_eq!(b.status(), lost, "a submit inside a pass");
    let mut b = device();
    let t = draw::targets(&mut b, None).unwrap();
    draw::begin(&mut b, &t, true);
    b.end_pass();
    let held = draw::read(&mut b, &t).unwrap();
    assert_eq!(b.status(), DeviceStatus::Ok);
    b.finish_read(held, &mut [0; 4]);
    assert_eq!(b.status(), lost, "a read back before its submit");
}

/// Copies, clears, resolves, dispatches and another pass belong between passes: each called inside one loses the device, or
/// answers that it is refused, and none of them does between passes.
#[test]
fn calls_between_passes_are_refused_inside_one() {
    use wcontainers_gpu::draw::{DispatchCall, DispatchGroups};
    use wcontainers_gpu::error::LossReason;
    use wcontainers_gpu::resource::CopyBufferTexture;
    use wcontainers_gpu::shader::{Program, ShaderModule, ShaderStage};
    let calls = [
        "copy_buffer",
        "copy_texture",
        "copy_buffer_to_texture",
        "copy_texture_to_buffer",
        "clear_buffer",
        "resolve",
        "begin_pass",
        "dispatch",
    ];
    for name in calls {
        for inside in [false, true] {
            let mut b = device();
            let usage = BufferUsage::COPY_SRC | BufferUsage::COPY_DST | BufferUsage::VERTEX;
            let desc = BufferDesc {
                size: 1024,
                usage,
                intent: MapIntent::Rarely,
            };
            let [x, y] = [(); 2].map(|_| b.create_buffer(&desc).unwrap());
            let copied = TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::RENDER;
            let [(s, _), (t, _), (_, target)] = [(); 3]
                .map(|_| draw::texture_2d(&mut b, Format::Rgba8Unorm, 4, 4, copied).unwrap());
            let samples = TextureDesc {
                dimension: TextureDimension::D2,
                format: Format::Rgba8Unorm,
                width: 4,
                height: 4,
                depth_or_layers: 1,
                mip_levels: 1,
                samples: 4,
                usage: TextureUsage::RENDER | TextureUsage::SAMPLE,
                cube: false,
                reinterpret: false,
            };
            let ms = b.create_texture(&samples).unwrap();
            let shares = "@compute @workgroup_size(1) fn cs() {}";
            let module = ShaderModule::from_wgsl(shares, "cs", ShaderStage::Compute).unwrap();
            let cs = b.create_shader(&module).unwrap();
            let program = b.create_program(&Program::Compute(&cs)).unwrap();
            fn at(texture: &<B as Gpu>::Texture) -> TextureRegion<'_, B> {
                TextureRegion {
                    texture,
                    mip: 0,
                    layer: 0,
                    origin: Origin::default(),
                    stencil: false,
                }
            }
            let rows = CopyBufferTexture {
                buffer: &x,
                offset: 0,
                row_pitch: 256,
                rows_per_layer: 4,
            };
            let extent = Extent {
                width: 4,
                height: 4,
                depth_or_layers: 1,
            };
            let mut colors: [Option<ColorAttachment<'_, B>>; wcontainers_gpu::MAX_COLOR_TARGETS] =
                Default::default();
            colors[0] = Some(ColorAttachment {
                view: &target,
                depth_slice: 0,
                load: LoadOp::Clear([0; 4]),
                store: StoreOp::Store,
                resolve: None,
            });
            let pass = PassDesc {
                colors,
                depth: None,
                empty: None,
                occlusion: None,
            };
            if inside {
                b.begin_pass(&pass);
            }
            let mut answer = Ok(());
            match name {
                "copy_buffer" => b.copy_buffer(&x, 0, &y, 0, 16),
                "copy_texture" => b.copy_texture(&at(&s), &at(&t), extent),
                "copy_buffer_to_texture" => b.copy_buffer_to_texture(&rows, &at(&t), extent),
                "copy_texture_to_buffer" => b.copy_texture_to_buffer(&at(&s), &rows, extent),
                "clear_buffer" => b.clear_buffer(&x, 0, 16, &[0; 4]),
                "resolve" => b.resolve(&at(&ms), &at(&t), Format::Rgba8Unorm),
                "begin_pass" => {
                    b.begin_pass(&pass);
                    b.end_pass();
                }
                _ => {
                    answer = b.dispatch(&DispatchCall {
                        program: &program,
                        bindings: [None; 4],
                        immediates: &[],
                        groups: DispatchGroups::Direct([1; 3]),
                    });
                }
            }
            let refused = match name {
                "dispatch" => matches!(answer, Err(GpuError::Invalid(_))),
                _ => b.status() == DeviceStatus::Lost(LossReason::Error),
            };
            assert_eq!(refused, inside, "{name}, inside a pass {inside}");
        }
    }
}
