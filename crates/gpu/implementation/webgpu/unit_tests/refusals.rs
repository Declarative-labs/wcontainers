//! Blocks and samplers are taken only where the device has what they ask.
//!
//! Elsewhere `GpuError::Absent` names the interface's feature. Every block made gets a number of
//! its own.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;

use wcontainers_gpu::{
    Gpu, caps::Features, error::GpuError, resource::AddressMode, resource::BorderColor,
    resource::Filter, resource::SamplerDesc, state::BlendComponent, state::BlendFactor,
    state::BlendOp, state::CullMode, state::FillMode, state::StepMode, state::VertexFormat,
};
use wcontainers_gpu_webgpu::WebGpu;

fn backends() -> wgpu::Backends {
    match std::env::var("WEBGPU_API").as_deref() {
        Ok("dx12") => wgpu::Backends::DX12,
        Ok("vulkan") => wgpu::Backends::VULKAN,
        Ok("metal") => wgpu::Backends::METAL,
        _ => wgpu::Backends::PRIMARY,
    }
}

/// A device made with every feature the back end asks for except `without`.
fn device_without(without: wgpu::Features) -> WebGpu {
    pollster::block_on(draw::device_without(&draw::instance(backends()), without))
        .expect("a GPU adapter")
        .0
}

/// Whether the adapter has every one of `features`.
fn adapter_has(features: wgpu::Features) -> bool {
    pollster::block_on(
        draw::instance(backends()).request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        }),
    )
    .map(|a| a.features().contains(features))
    .unwrap_or(false)
}

/// The answer of a creation: `Ok(())` when made, else its error.
fn answer<T>(made: Result<T, GpuError>) -> Result<(), GpuError> {
    made.map(|_| ())
}

/// Line and point fills and depth clamping need their features.
///
/// Rasterising blocks: a fill of lines or points and depth clamping need their features; the last
/// vertex provoking, depth from minus one, wide lines and a fractional constant bias are never
/// built here.
#[test]
fn raster_blocks_need_their_features() {
    use wcontainers_gpu::state::{ProvokingVertex, RasterDesc};
    let solid = draw::solid();
    let line = RasterDesc {
        fill: FillMode::Line,
        ..solid
    };
    let point = RasterDesc {
        fill: FillMode::Point,
        ..solid
    };
    let clamped = RasterDesc {
        depth_clip: false,
        ..solid
    };
    let rows: [(wgpu::Features, RasterDesc, Features); 3] = [
        (
            wgpu::Features::POLYGON_MODE_LINE,
            line,
            Features::POLYGON_MODE,
        ),
        (
            wgpu::Features::POLYGON_MODE_POINT,
            point,
            Features::POLYGON_MODE_POINT,
        ),
        (
            wgpu::Features::DEPTH_CLIP_CONTROL,
            clamped,
            Features::DEPTH_CLAMP,
        ),
    ];
    for (theirs, desc, ours) in rows {
        let mut b = device_without(wgpu::Features::empty());
        let want = if adapter_has(theirs) {
            Ok(())
        } else {
            Err(GpuError::Absent(ours))
        };
        assert_eq!(answer(b.create_raster(&desc)), want, "{ours:?} with");
        let mut without = device_without(theirs);
        assert_eq!(
            answer(without.create_raster(&desc)),
            Err(GpuError::Absent(ours)),
            "{ours:?} without"
        );
        // A raster that does not use it is made all the same.
        assert_eq!(
            answer(without.create_raster(&solid)),
            Ok(()),
            "solid without {ours:?}"
        );
    }
    let mut b = device_without(wgpu::Features::empty());
    let never = [
        (
            RasterDesc {
                provoking: ProvokingVertex::Last,
                ..solid
            },
            Features::PROVOKING_VERTEX_LAST,
        ),
        (
            RasterDesc {
                depth_minus_one: true,
                ..solid
            },
            Features::CLIP_DEPTH_MINUS_ONE,
        ),
        (
            RasterDesc {
                line_width: 2.0f32.to_bits(),
                ..solid
            },
            Features::WIDE_LINES,
        ),
        (
            RasterDesc {
                depth_bias: 0.5f32.to_bits(),
                ..solid
            },
            Features::FRACTIONAL_DEPTH_BIAS,
        ),
    ];
    for (desc, ours) in never {
        assert_eq!(
            answer(b.create_raster(&desc)),
            Err(GpuError::Absent(ours)),
            "{ours:?}"
        );
    }
    let whole_bias = RasterDesc {
        depth_bias: 2.0f32.to_bits(),
        ..solid
    };
    assert_eq!(answer(b.create_raster(&whole_bias)), Ok(()));
}

/// A device made without dual-source blending refuses the second source's factors.
///
/// One that has it takes them.
#[test]
fn second_source_blend_factors_need_dual_source_blending() {
    let theirs = wgpu::Features::DUAL_SOURCE_BLENDING;
    for factor in [
        BlendFactor::Src1,
        BlendFactor::OneMinusSrc1,
        BlendFactor::Src1Alpha,
        BlendFactor::OneMinusSrc1Alpha,
    ] {
        let mut desc = draw::opaque();
        let c = BlendComponent {
            src: factor,
            dst: BlendFactor::Zero,
            op: BlendOp::Add,
        };
        desc.targets[0].blend = Some((c, c));
        let mut b = device_without(wgpu::Features::empty());
        let want = if adapter_has(theirs) {
            Ok(())
        } else {
            Err(GpuError::Absent(Features::DUAL_SOURCE_BLEND))
        };
        assert_eq!(answer(b.create_blend(&desc)), want, "{factor:?} with");
        let mut without = device_without(theirs);
        assert_eq!(
            answer(without.create_blend(&desc)),
            Err(GpuError::Absent(Features::DUAL_SOURCE_BLEND)),
            "{factor:?} without"
        );
    }
}

/// Stencil masks differing by face, and depth bounds, are refused by name.
///
/// Stencil masks that differ between the faces need per-face stencil, read masks and write masks
/// alike; depth bounds are never built here.
#[test]
fn per_face_stencil_masks_and_depth_bounds_are_refused() {
    use wcontainers_gpu::state::DepthStencilDesc;
    let mut b = device_without(wgpu::Features::empty());
    let none = draw::no_depth();
    let rows = [
        (none, Ok(())),
        (
            DepthStencilDesc {
                stencil_read_mask: [0xff, 0x0f],
                ..none
            },
            Err(GpuError::Absent(Features::STENCIL_PER_FACE)),
        ),
        (
            DepthStencilDesc {
                stencil_write_mask: [0x0f, 0xff],
                ..none
            },
            Err(GpuError::Absent(Features::STENCIL_PER_FACE)),
        ),
        (
            DepthStencilDesc {
                depth_bounds: Some([0, 1.0f32.to_bits()]),
                ..none
            },
            Err(GpuError::Absent(Features::DEPTH_BOUNDS)),
        ),
    ];
    for (desc, want) in rows {
        assert_eq!(answer(b.create_depth_stencil(&desc)), want, "{desc:?}");
    }
}

/// Mirror-once and border address modes are refused by their features.
///
/// Address modes this back end has no sampler for are refused by the feature the interface names:
/// mirroring once by `MIRROR_ONCE`, a border by `BORDER_COLOR`.
#[test]
fn samplers_without_their_address_mode_are_refused_by_name() {
    let mut b = device_without(wgpu::Features::empty());
    let desc = |mode| SamplerDesc {
        min: Filter::Linear,
        mag: Filter::Linear,
        mip: Filter::Nearest,
        address: [AddressMode::Clamp, mode, AddressMode::Clamp],
        lod_range: [0, f32::MAX.to_bits()],
        anisotropy: 1,
        compare: None,
        border: BorderColor::TransparentBlack,
    };
    let rows = [
        (AddressMode::Repeat, Ok(())),
        (AddressMode::Mirror, Ok(())),
        (AddressMode::Clamp, Ok(())),
        (
            AddressMode::MirrorOnce,
            Err(GpuError::Absent(Features::MIRROR_ONCE)),
        ),
        (
            AddressMode::Border,
            Err(GpuError::Absent(Features::BORDER_COLOR)),
        ),
    ];
    for (mode, want) in rows {
        assert_eq!(answer(b.create_sampler(&desc(mode))), want, "{mode:?}");
    }
}

/// A device made without timestamps answers each call about them with the feature it lacks.
#[test]
fn calls_about_timestamps_need_the_feature() {
    use wcontainers_gpu::resource::QueryKind;
    let mut b = device_without(wgpu::Features::TIMESTAMP_QUERY);
    let absent = Err(GpuError::Absent(Features::TIMESTAMPS));
    let set = b.create_query_set(QueryKind::OcclusionAny, 1).unwrap();
    assert_eq!(b.write_timestamp(&set, 0), absent);
    assert_eq!(b.timestamps_disjoint().map(|_| ()), absent);
    assert_eq!(answer(b.create_query_set(QueryKind::Timestamp, 1)), absent);
}

/// Every new block gets a number no other object has.
///
/// Each block made is given a number no object made before it has; one made again equal to a
/// live one is that one.
#[test]
fn each_new_block_has_a_number_of_its_own() {
    use wcontainers_gpu::state::RasterDesc;
    let mut b = device_without(wgpu::Features::empty());
    let mut seen = Vec::new();
    let solid = draw::solid();
    for cull in [CullMode::None, CullMode::Front, CullMode::Back] {
        let r = b.create_raster(&RasterDesc { cull, ..solid }).unwrap();
        assert!(!seen.contains(&r.0), "raster {cull:?} took {} again", r.0);
        seen.push(r.0);
    }
    let again = b.create_raster(&solid).unwrap();
    assert_eq!(again.0, seen[0], "an equal raster block");
    for stride in [8, 16, 24] {
        let l = b
            .create_vertex_layout(&draw::layout(
                &[(stride, StepMode::Vertex)],
                &[(0, 0, VertexFormat::Float32x2)],
            ))
            .unwrap();
        assert!(!seen.contains(&l.0), "layout {stride} took {} again", l.0);
        seen.push(l.0);
    }
}

/// A step the back end cannot carry out loses the device, whatever it answers: a texture of its own in a format of no use
/// here, a source read back that is destroyed, and a call that gives the error.
#[test]
fn a_step_not_carried_out_loses_the_device() {
    use wcontainers_gpu::error::{DeviceStatus, LossReason};
    use wcontainers_gpu::resource::{Extent, ReadSource, TextureUsage};
    use wcontainers_gpu::{caps::FormatUse, format::Format};
    let lost = DeviceStatus::Lost(LossReason::Error);
    let two = Extent {
        width: 2,
        height: 3,
        depth_or_layers: 4,
    };
    let mut b = device_without(wgpu::Features::empty());
    let made = crate::memory::own_texture(&mut b, Format::R32Uint, two, TextureUsage::RENDER);
    let made = made.and_then(|t| crate::texture_of(&b, &t)).expect("made");
    let size = (made.raw().width(), made.raw().height());
    assert_eq!((size, made.raw().depth_or_array_layers()), ((2, 3), 4));
    assert_eq!(
        (made.raw().mip_level_count(), made.raw().sample_count()),
        (1, 1)
    );
    assert_eq!(made.raw().format(), wgpu::TextureFormat::R32Uint);
    assert_eq!(b.status(), DeviceStatus::Ok);
    b.caps.formats.uses[Format::R32Uint as usize] = FormatUse::empty();
    let made = crate::memory::own_texture(&mut b, Format::R32Uint, two, TextureUsage::RENDER);
    assert!(made.is_none());
    assert_eq!(b.status(), lost, "a texture");

    let mut b = device_without(wgpu::Features::empty());
    let usage = wcontainers_gpu::resource::BufferUsage::COPY_SRC;
    let gone = draw::buffer(&mut b, &[0; 4], usage).unwrap();
    b.destroy(wcontainers_gpu::Object::Buffer(gone.clone()));
    let source = ReadSource::Buffer {
        buffer: &gone,
        offset: 0,
        size: 4,
    };
    assert_eq!(crate::blocks::read_now(&mut b, &source, 4), None);
    assert_eq!(b.status(), lost, "a read back");

    let b = &mut device_without(wgpu::Features::empty());
    assert_eq!(b.lost_by("a reason"), GpuError::DeviceLost);
    assert_eq!(b.status(), lost, "an error");
}

/// A device without immediates takes no byte of them, and one with them as many as the adapter does.
#[test]
fn immediates_are_as_many_as_the_device_takes() {
    let theirs = wgpu::Features::IMMEDIATES;
    let without = device_without(theirs);
    assert_eq!(without.caps().limits.immediate_bytes, 0);
    let with = device_without(wgpu::Features::empty());
    if adapter_has(theirs) {
        let most = with.device.limits().max_immediate_size;
        assert_eq!(with.caps().limits.immediate_bytes, most);
        assert!(
            most >= 128,
            "{most}, below what every adapter with them takes"
        );
    }
}
