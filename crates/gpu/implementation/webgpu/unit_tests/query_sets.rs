//! Query sets past WebGPU's 4096 queries a set, and query results taken from one ring
//! (tests/scenes/queries.rs; the same runs in Chrome through web/check).
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::{draw, queries};

use wcontainers_gpu_webgpu::WebGpu;

fn device() -> WebGpu {
    let backends = match std::env::var("WEBGPU_API").as_deref() {
        Ok("dx12") => wgpu::Backends::DX12,
        Ok("vulkan") => wgpu::Backends::VULKAN,
        Ok("metal") => wgpu::Backends::METAL,
        _ => wgpu::Backends::PRIMARY,
    };
    let (b, adapter) = pollster::block_on(draw::device(backends)).expect("a GPU adapter");
    eprintln!("adapter: {adapter}");
    b
}

#[test]
fn query_sets_past_4096_are_paged() {
    let mut b = device();
    let line = queries::paged_sets(&mut b).unwrap();
    eprintln!("{line}");
}

#[test]
fn query_results_are_taken_from_one_ring() {
    let mut b = device();
    let line = queries::results_ring(&mut b, 20).unwrap();
    eprintln!("{line}");
}

/// A set of no queries is made of either kind, answers none, and leaves the device as it was.
#[test]
fn a_set_of_no_queries_is_made() {
    use wcontainers_gpu::{Gpu, caps::Features, error::DeviceStatus, resource::QueryKind};
    let mut b = device();
    let mut kinds = vec![QueryKind::OcclusionAny];
    if b.caps().features.contains(Features::TIMESTAMPS) {
        kinds.push(QueryKind::Timestamp);
    }
    for kind in kinds {
        let set = b.create_query_set(kind, 0).unwrap();
        let rb = b.read_queries(&set, 0, 0).unwrap();
        b.submit();
        b.wait_read(&rb);
        b.finish_read(rb, &mut []);
        assert_eq!(b.status(), DeviceStatus::Ok, "{kind:?}");
    }
}

/// The program adding carried query slots into resolved results (memory.rs `query_sum_wgsl`), run
/// alone on chosen words: each pair adds its spare slot's 64-bit count into its place's, with the
/// carry out of the low word, or replaces the place's count where the slot has `REPLACE` (slot 0
/// itself too); two pairs of one place add in order; a sum past 64 bits wraps.
#[test]
fn carried_query_counts_add_with_their_carry_or_replace() {
    use crate::memory::{REPLACE, query_sum_wgsl};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use wgpu::util::DeviceExt;
    let b = device();
    let sums: [u64; 4] = [0x5_ffff_fff0, 0x1_0000_0007, 0xc8_0000_0064, 0x9_0000_0009];
    let spare: [u64; 3] = [0x2_0000_0020, 3, u64::MAX];
    // Place 0 carries out of its low word; place 1 is replaced by slot 0 (the slot word is
    // `REPLACE` exactly); place 2 adds two slots in order; place 3 is replaced, then wraps.
    let pairs: [(u32, u32); 6] = [
        (0, 0),
        (1, REPLACE),
        (2, 1),
        (2, 0),
        (3, 2 | REPLACE),
        (3, 2),
    ];
    let mut want = sums;
    for &(place, slot) in &pairs {
        let count = spare[(slot & !REPLACE) as usize];
        let at = &mut want[place as usize];
        *at = if slot >= REPLACE {
            count
        } else {
            at.wrapping_add(count)
        };
    }
    assert_eq!(
        want,
        [0x8_0000_0010, 0x2_0000_0020, 0xca_0000_0087, u64::MAX - 1]
    );
    let words = |v: &[u64]| -> Vec<u8> {
        v.iter()
            .flat_map(|w| [*w as u32, (*w >> 32) as u32])
            .flat_map(u32::to_le_bytes)
            .collect()
    };
    let buffer = |bytes: &[u8], usage| {
        b.device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytes,
                usage,
            })
    };
    let storage = wgpu::BufferUsages::STORAGE;
    let sums_buffer = buffer(&words(&sums), storage | wgpu::BufferUsages::COPY_SRC);
    let spare_buffer = buffer(&words(&spare), storage);
    let pair_bytes: Vec<u8> = pairs
        .iter()
        .flat_map(|&(a, s)| [a, s])
        .flat_map(u32::to_le_bytes)
        .collect();
    let pairs_buffer = buffer(&pair_bytes, storage);
    let module = b.device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(query_sum_wgsl().into()),
    });
    let pipeline = b
        .device
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            layout: None,
            module: &module,
            entry_point: None,
            compilation_options: Default::default(),
            cache: None,
        });
    let group = b.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[&sums_buffer, &spare_buffer, &pairs_buffer]
            .iter()
            .enumerate()
            .map(|(i, buffer)| wgpu::BindGroupEntry {
                binding: i as u32,
                resource: buffer.as_entire_binding(),
            })
            .collect::<Vec<_>>(),
    });
    let read = b.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 32,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = b.device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&sums_buffer, 0, &read, 0, 32);
    let index = b.queue.submit([encoder.finish()]);
    let mapped = Arc::new(AtomicBool::new(false));
    let flag = mapped.clone();
    read.slice(..).map_async(wgpu::MapMode::Read, move |_| {
        flag.store(true, Ordering::Release);
    });
    crate::wait::until(&b.device, Some(index), || mapped.load(Ordering::Acquire));
    let got = read
        .slice(..)
        .get_mapped_range()
        .expect("the read buffer maps")
        .to_vec();
    assert_eq!(got, words(&want));
}

/// A counted query summed on the GPU makes its program and its buffer once, whatever number of queries and of their parts
/// come after it.
#[test]
fn a_counted_querys_sum_is_made_once() {
    use wcontainers_gpu::draw::{DrawCall, DrawRange, Viewport};
    use wcontainers_gpu::format::Format;
    use wcontainers_gpu::occlusion::{CountedDraw, OcclusionCounter};
    use wcontainers_gpu::passes::{ColorTarget, PassTargets, PassTracker, Target};
    use wcontainers_gpu::{Gpu, resource::TextureUsage, state::Topology};
    const COVERING: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}
@fragment fn ps() -> @location(0) vec4f { return vec4f(1.0); }";
    let mut b = device();
    let format = Format::Rgba8Unorm;
    let (texture, view) = draw::texture_2d(&mut b, format, 20, 10, TextureUsage::RENDER).unwrap();
    let mut colors: [Option<ColorTarget<WebGpu>>; wcontainers_gpu::MAX_COLOR_TARGETS] =
        Default::default();
    colors[0] = Some(ColorTarget {
        target: Target {
            view,
            texture,
            format,
            mip: 0,
            layer: 0,
            depth_slice: 0,
            width: 20,
            height: 10,
            samples: 1,
        },
        resolve: None,
    });
    let own = PassTargets {
        colors,
        depth: None,
        empty: None,
    };
    let program = draw::program(&mut b, COVERING).unwrap();
    let blend = b.create_blend(&draw::opaque()).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
    let whole = [Viewport {
        x: 0,
        y: 0,
        width: 20.0f32.to_bits(),
        height: 10.0f32.to_bits(),
        min_depth: 0,
        max_depth: 1.0f32.to_bits(),
    }];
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
        viewports: &whole,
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
    let counted = CountedDraw {
        counting: &program,
        alpha_to_coverage: false,
        writes_depth_stencil: false,
        instances_step_by_one: true,
    };
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    passes.set_targets(&mut b, own).unwrap();
    let before = b.objects.programs.len();
    let mut held = Vec::new();
    for parts in [1, 2, 1] {
        counter.begin(&mut b, &mut passes).unwrap();
        for _ in 0..parts {
            counter.draw(&mut b, &mut passes, &call, &counted).unwrap();
            counter.flush(&mut b, &mut passes).unwrap();
        }
        assert_eq!(counter.end(&mut b, &mut passes), Ok(parts * 200));
        held.push((b.objects.programs.len(), b.objects.buffers.len()));
    }
    assert_eq!(held[0].0, before + 1, "summed on the GPU");
    assert_eq!(held, [held[0]; 3]);
}
