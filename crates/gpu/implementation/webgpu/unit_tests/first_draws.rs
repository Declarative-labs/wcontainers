//! `prepare` builds a combination's pipeline before its first draw, so that draw builds nothing:
//! counted, and the first draws timed with and without it (printed; `--nocapture` shows them). The
//! same draws run in Chrome through the scenes example (web/check).
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs. `WEBGPU_PROGRAMS` sets how many programs
//! each half draws (default 16).

use super::{draw, prepare};

use std::sync::OnceLock;
use std::time::Instant;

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

/// Milliseconds since the first call.
fn now() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
}

#[test]
fn prepared_combinations_build_nothing_at_their_first_draw() {
    let mut b = device();
    let n: u32 = std::env::var("WEBGPU_PROGRAMS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(16);
    let unprepared = prepare::first_draws(&mut b, 0, n, false, now);
    eprintln!("{}", unprepared.line(false));
    let prepared = prepare::first_draws(&mut b, 1000, n, true, now);
    eprintln!("{}", prepared.line(true));
    assert_eq!(
        (unprepared.misses, unprepared.built),
        (u64::from(n), Some(u64::from(n)))
    );
    assert_eq!((prepared.misses, prepared.built), (0, Some(0)));
}

/// A prepared strip is built for both index formats, so its indexed draws build nothing.
#[test]
fn prepared_strips_build_nothing_at_their_indexed_draws() {
    let mut b = device();
    let line = prepare::prepared_strips(&mut b).unwrap();
    eprintln!("{line}");
}

/// A combination that draws depth alone, or no target at all, is prepared as any other: its first draw builds nothing.
#[test]
fn prepared_combinations_without_colours_build_nothing() {
    use wcontainers_gpu::{
        Gpu, MAX_COLOR_TARGETS, PrepareDesc,
        draw::{
            AspectOps, DepthAttachment, DrawCall, DrawRange, EmptyPass, LoadOp, PassDesc, StoreOp,
        },
        error::DeviceStatus,
        format::Format,
        resource::TextureUsage,
        state::{TargetLayout, Topology},
    };
    const PLACED: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i % 2) * 4.0 - 1.0, f32(i / 2) * 4.0 - 1.0, 0.5, 1.0);
}
@fragment fn ps() {}";
    let mut b = device();
    let blend = b.create_blend(&draw::opaque()).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let vertex_layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
    let format = Format::Depth32Float;
    let (_target, view) = draw::texture_2d(&mut b, format, 4, 4, TextureUsage::RENDER).unwrap();
    for depth in [Some(format), None] {
        let program = draw::program(&mut b, PLACED).unwrap();
        b.prepare(&PrepareDesc {
            program: &program,
            blend: &blend,
            depth_stencil: &depth_stencil,
            raster: &raster,
            vertex_layout: &vertex_layout,
            targets: TargetLayout {
                colors: [None; MAX_COLOR_TARGETS],
                depth_stencil: depth,
                samples: 1,
            },
            topology: Topology::TriangleList,
            layouts: Default::default(),
        });
        let before = b.counters().pipelines;
        b.begin_pass(&PassDesc {
            colors: Default::default(),
            depth: depth.map(|_| DepthAttachment {
                view: &view,
                depth: Some(AspectOps {
                    load: LoadOp::Clear(0),
                    store: StoreOp::Store,
                    read_only: false,
                }),
                stencil: None,
            }),
            empty: depth.is_none().then_some(EmptyPass {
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
            vertex_layout: &vertex_layout,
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
        assert_eq!(b.counters().pipelines, before, "{depth:?}");
        assert_eq!(b.status(), DeviceStatus::Ok, "{depth:?}");
    }
}
