//! The shared suite on the recording back end, and the interface rules it enforces.

use crate::Recorder;
use crate::recorder::full;
use wcontainers_gpu::{caps::*, draw::*, error::*, format::*, resource::*, shader::*, state::*, *};

/// What is drawn into the surface's current texture is what the recorder shows, frame after frame.
#[test]
fn present_shows_the_frame() {
    const WINDOW: u32 = 7;
    let mut b = full();
    let surface = b.create_surface(WINDOW).expect("create_surface");
    b.configure_surface(&surface, Format::Rgba8Unorm, 4, 4, true)
        .expect("configure_surface");
    for (value, texel) in [
        ([0.2f32, 0.4, 0.6, 1.0], [51u8, 102, 153, 255]),
        ([1.0, 0.0, 0.2, 1.0], [255, 0, 51, 255]),
    ] {
        let v = b.current_texture(&surface).expect("current_texture");
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: None,
            empty: None,
            occlusion: None,
        };
        pass.colors[0] = Some(ColorAttachment {
            view: &v,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Clear(value.map(f32::to_bits)),
            store: StoreOp::Store,
        });
        b.begin_pass(&pass);
        b.end_pass();
        b.present(&surface).expect("present");
        let shown = b
            .shown
            .iter()
            .rev()
            .find(|f| f.window == WINDOW)
            .map(|f| f.bytes.clone())
            .unwrap_or_default();
        assert_eq!(shown, texel.repeat(16));
    }
}

fn target(r: &mut Recorder, width: u32, height: u32, format: Format) -> crate::Id {
    let t = r
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width,
            height,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::RENDER | TextureUsage::COPY_SRC,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    r.create_view(
        &t,
        &TextureViewDesc {
            format,
            dimension: ViewDimension::D2,
            base_mip: 0,
            mip_count: 1,
            base_layer: 0,
            layer_count: 1,
            stencil: false,
        },
    )
    .unwrap()
}

fn pass_on<'a>(color: &'a crate::Id, depth: Option<&'a crate::Id>) -> PassDesc<'a, Recorder> {
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: depth.map(|view| DepthAttachment {
            view,
            depth: Some(AspectOps {
                load: LoadOp::Load,
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: None,
        }),
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view: color,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Load,
        store: StoreOp::Store,
    });
    pass
}

#[test]
fn attachments_of_different_sizes_are_refused() {
    let mut r = full();
    let color = target(&mut r, 4, 4, Format::Rgba8Unorm);
    let depth = target(&mut r, 8, 8, Format::Depth32Float);
    r.begin_pass(&pass_on(&color, Some(&depth)));
    assert_eq!(r.violations, ["attachments of different sizes"]);
    assert_eq!(r.status(), DeviceStatus::Lost(LossReason::Error));
}

#[test]
fn depth_aspects_must_match_the_format() {
    let mut r = full();
    let color = target(&mut r, 4, 4, Format::Rgba8Unorm);
    let depth = target(&mut r, 4, 4, Format::Depth24PlusStencil8);
    r.begin_pass(&pass_on(&color, Some(&depth)));
    assert_eq!(
        r.violations,
        ["depth attachment aspects differ from the format's"]
    );
}

#[test]
fn copies_and_read_backs_inside_a_pass_are_refused() {
    let mut r = full();
    let color = target(&mut r, 4, 4, Format::Rgba8Unorm);
    let buffer = r
        .create_buffer(&BufferDesc {
            size: 16,
            usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    r.begin_pass(&pass_on(&color, None));
    r.copy_buffer(&buffer, 0, &buffer, 8, 8);
    assert!(
        r.read_back(&ReadSource::Buffer {
            buffer: &buffer,
            offset: 0,
            size: 4,
        })
        .is_err()
    );
    r.end_pass();
    assert_eq!(
        r.violations,
        ["copy_buffer inside a pass", "read_back inside a pass"]
    );
}

#[test]
fn a_finished_read_before_submit_is_refused() {
    let mut r = full();
    let buffer = r
        .create_buffer(&BufferDesc {
            size: 4,
            usage: BufferUsage::COPY_SRC,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    let rb = r
        .read_back(&ReadSource::Buffer {
            buffer: &buffer,
            offset: 0,
            size: 4,
        })
        .unwrap();
    assert_eq!(r.read_state(&rb), ReadState::Pending);
    r.finish_read(rb, &mut [0; 4]);
    assert_eq!(
        r.violations,
        ["finish_read of a read back that is not ready"]
    );
}

#[test]
fn objects_used_after_destroy_are_refused() {
    let mut r = full();
    let buffer = r
        .create_buffer(&BufferDesc {
            size: 4,
            usage: BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    r.destroy(Object::Buffer(buffer));
    r.write_buffer(&buffer, 0, &[1], WriteMode::Ordered);
    r.destroy(Object::Buffer(buffer));
    assert_eq!(r.violations.len(), 2);
}

/// A fragment program writing a second blend source (`@blend_src`) needs DUAL_SOURCE_BLEND, which
/// the recording back end does not declare: its shader is refused as absent.
#[test]
fn a_second_blend_source_needs_dual_source_blend() {
    const DUAL: &str = "
enable dual_source_blending;
struct Two { @location(0) @blend_src(0) a: vec4<f32>, @location(0) @blend_src(1) b: vec4<f32> }
@fragment fn two() -> Two {
    return Two(vec4<f32>(1.0), vec4<f32>(0.5));
}
@fragment fn one() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0);
}
";
    let module = naga::front::wgsl::parse_str(DUAL).unwrap();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::DUAL_SOURCE_BLENDING,
    )
    .validate(&module)
    .unwrap();
    let mut r = full();
    assert!(!r.caps().features.contains(Features::DUAL_SOURCE_BLEND));
    let mut shader = |entry: &str| {
        r.create_shader(&ShaderModule {
            module: module.clone(),
            info: info.clone(),
            entry_point: entry.into(),
            stage: ShaderStage::Fragment,
            key: *blake3::hash(entry.as_bytes()).as_bytes(),
        })
    };
    assert_eq!(
        shader("two"),
        Err(GpuError::Absent(Features::DUAL_SOURCE_BLEND))
    );
    assert!(shader("one").is_ok());
}

/// The recorder has every feature there is but these: those left out ask more of a back end than WebGPU without its own
/// extensions gives, or are ways of doing a call that a recorder has no use for.
#[test]
fn the_recorder_lacks_these_features_alone() {
    let lacks = [
        Features::VERTEX_STORAGE_WRITE,
        Features::READ_BACK_NOW,
        Features::FAN_AND_LOOP,
        Features::POLYGON_MODE,
        Features::DEPTH_CLAMP,
        Features::CLIP_DISTANCE,
        Features::CULL_DISTANCE,
        Features::DUAL_SOURCE_BLEND,
        Features::LOGIC_OP,
        Features::WIDE_LINES,
        Features::POINT_SIZE,
        Features::OCCLUSION_COUNT,
        Features::INDIRECT,
        Features::INDIRECT_FIRST_INSTANCE,
        Features::RESTART_SWITCH,
        Features::SHADER_F16,
        Features::SUBGROUPS,
        Features::PRIMITIVE_INDEX,
        Features::SHADER_I64,
        Features::SHADER_F64,
        Features::RESOURCE_TABLES,
        Features::PERSISTENT_MAPPING,
        Features::BORDER_COLOR,
        Features::SPARSE,
        Features::BACKGROUND_PREPARE,
        Features::DEPTH_BOUNDS,
        Features::STENCIL_PER_FACE,
        Features::MIRROR_ONCE,
        Features::BLOCK_COMPRESSION,
        Features::TEXTURE_LEVEL_QUERY,
        Features::TEXEL_BUFFERS,
        Features::POLYGON_MODE_POINT,
        Features::FINE_DERIVATIVES,
    ];
    assert_eq!(
        Features::all() - full().caps().features,
        lacks.into_iter().collect()
    );
}

#[test]
fn blocks_needing_absent_features_are_refused_at_creation() {
    let mut r = full();
    let mut desc = BlendDesc {
        targets: [RenderTargetBlend {
            blend: None,
            writes: ColorWrites::all(),
        }; MAX_COLOR_TARGETS],
        same_for_all: true,
        alpha_to_coverage: false,
        logic_op: None,
    };
    let second_source = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::OneMinusSrc1Alpha,
        op: BlendOp::Add,
    };
    desc.targets[0].blend = Some((second_source, second_source));
    assert_eq!(
        r.create_blend(&desc).unwrap_err(),
        GpuError::Absent(Features::DUAL_SOURCE_BLEND)
    );
    desc.targets[0].blend = None;
    desc.logic_op = Some(LogicOp::Xor);
    assert_eq!(
        r.create_blend(&desc).unwrap_err(),
        GpuError::Absent(Features::LOGIC_OP)
    );
    assert!(r.violations.is_empty());
    assert_eq!(r.status(), DeviceStatus::Ok);
}

/// A sampler mode the recording back end lacks is refused by its feature on two axes as on one:
/// border colour, or mirror once, on x and y.
#[test]
fn a_sampler_mode_on_two_axes_still_needs_its_feature() {
    for (mode, feature) in [
        (AddressMode::Border, Features::BORDER_COLOR),
        (AddressMode::MirrorOnce, Features::MIRROR_ONCE),
    ] {
        let mut r = full();
        let made = r.create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [mode, mode, AddressMode::Clamp],
            lod_range: [0, 32.0f32.to_bits()],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        });
        assert_eq!(made, Err(GpuError::Absent(feature)), "{mode:?}");
    }
}

/// Textures and samplers count against their own limits a stage, not storage buffers' (8): nine
/// of each bound for the compute stage are within 128 textures and 16 samplers.
#[test]
fn textures_and_samplers_count_against_their_own_limits() {
    let mut r = full();
    let texture = r
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 1,
            height: 1,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::SAMPLE,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let view = r
        .create_view(
            &texture,
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .unwrap();
    let sampler = r
        .create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0, 32.0f32.to_bits()],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .unwrap();
    let mut entries = Vec::new();
    for k in 0..9 {
        for (binding, resource) in [
            (32 + k, BindingResource::Texture(&view)),
            (16 + k, BindingResource::Sampler(&sampler)),
        ] {
            entries.push(BindingEntry {
                binding,
                stages: StageSet::COMPUTE,
                resource,
            });
        }
    }
    let set = r.create_binding_set(&entries).unwrap();
    let module =
        naga::front::wgsl::parse_str("@compute @workgroup_size(1) fn nothing() {}").unwrap();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap();
    let shader = r
        .create_shader(&ShaderModule {
            module,
            info,
            entry_point: "nothing".into(),
            stage: ShaderStage::Compute,
            key: [9; 32],
        })
        .unwrap();
    let program = r.create_program(&Program::Compute(&shader)).unwrap();
    assert_eq!(
        r.dispatch(&DispatchCall {
            program: &program,
            bindings: [Some(&set), None, None, None],
            immediates: &[],
            groups: DispatchGroups::Direct([1, 1, 1]),
        }),
        Ok(())
    );
    assert_eq!(r.violations, Vec::<String>::new());
}

/// A uniform binding may be exactly `max_uniform_buffer_size` (65536 bytes) and no larger.
#[test]
fn a_uniform_binding_may_be_exactly_the_limit() {
    let mut r = full();
    let buffer = r
        .create_buffer(&BufferDesc {
            size: 65536 + 256,
            usage: BufferUsage::UNIFORM,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    for (size, want) in [
        (65536, Ok(())),
        (
            65537,
            Err(GpuError::Invalid("a buffer binding larger than the limit")),
        ),
    ] {
        let made = r.create_binding_set(&[BindingEntry {
            binding: 0,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &buffer,
                offset: 0,
                size,
            }),
        }]);
        assert_eq!(made.map(|_| ()), want, "{size}");
    }
}

/// A copy from a buffer into a texture reads, from its offset, every layer's rows but the last
/// layer's last one at the row pitch, then that row's texels: 2 by 2 texels of 4 bytes on 2
/// layers, rows 16 bytes apart and layers 3 rows apart, read bytes 0 to (1 * 3 + 1) * 16 + 8 = 72.
/// A no-overwrite write may touch byte 72 and not byte 71 until the copy is waited for.
#[test]
fn a_copy_from_a_buffer_reads_the_rows_of_every_layer() {
    for (start, refused) in [(71, true), (72, false)] {
        let mut r = full();
        let source = r
            .create_buffer(&BufferDesc {
                size: 256,
                usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
                intent: MapIntent::Rarely,
            })
            .unwrap();
        r.write_buffer(&source, 0, &[7; 256], WriteMode::Discard);
        let texture = r
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format: Format::Rgba8Unorm,
                width: 2,
                height: 2,
                depth_or_layers: 2,
                mip_levels: 1,
                samples: 1,
                usage: TextureUsage::COPY_DST,
                cube: false,
                reinterpret: false,
            })
            .unwrap();
        r.copy_buffer_to_texture(
            &CopyBufferTexture {
                buffer: &source,
                offset: 0,
                row_pitch: 16,
                rows_per_layer: 3,
            },
            &TextureRegion {
                texture: &texture,
                mip: 0,
                layer: 0,
                origin: Origin { x: 0, y: 0, z: 0 },
                stencil: false,
            },
            Extent {
                width: 2,
                height: 2,
                depth_or_layers: 2,
            },
        );
        assert_eq!(r.violations, Vec::<String>::new());
        r.write_buffer(&source, start, &[0; 4], WriteMode::NoOverwrite);
        assert_eq!(!r.violations.is_empty(), refused, "byte {start}");
    }
}

/// A copy from a texture into a buffer writes, from its offset, every layer's rows but the last
/// layer's last one at the row pitch, then that row's texels: 2 by 2 texels of 4 bytes on 3
/// layers, rows 16 bytes apart and layers 3 rows apart, write bytes 0 to (2 * 3 + 1) * 16 + 8 =
/// 120. A no-overwrite write may touch byte 120 and not byte 119 until the copy is waited for.
#[test]
fn a_copy_into_a_buffer_writes_the_rows_of_every_layer() {
    for (start, refused) in [(119, true), (120, false)] {
        let mut r = full();
        let target = r
            .create_buffer(&BufferDesc {
                size: 256,
                usage: BufferUsage::COPY_DST,
                intent: MapIntent::Rarely,
            })
            .unwrap();
        let texture = r
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format: Format::Rgba8Unorm,
                width: 2,
                height: 2,
                depth_or_layers: 3,
                mip_levels: 1,
                samples: 1,
                usage: TextureUsage::COPY_SRC,
                cube: false,
                reinterpret: false,
            })
            .unwrap();
        r.copy_texture_to_buffer(
            &TextureRegion {
                texture: &texture,
                mip: 0,
                layer: 0,
                origin: Origin { x: 0, y: 0, z: 0 },
                stencil: false,
            },
            &CopyBufferTexture {
                buffer: &target,
                offset: 0,
                row_pitch: 16,
                rows_per_layer: 3,
            },
            Extent {
                width: 2,
                height: 2,
                depth_or_layers: 3,
            },
        );
        assert_eq!(r.violations, Vec::<String>::new());
        r.write_buffer(&target, start, &[0; 4], WriteMode::NoOverwrite);
        assert_eq!(!r.violations.is_empty(), refused, "byte {start}");
    }
}

/// The call stream holds each base call once, in order: the calls a surface call makes of its own
/// (making the frame's texture, presenting's submit) stay out of it.
#[test]
fn surface_calls_keep_their_own_calls_out_of_the_stream() {
    let mut r = full();
    let surface = r.create_surface(1).unwrap();
    r.configure_surface(&surface, Format::Rgba8Unorm, 2, 2, true)
        .unwrap();
    r.current_texture(&surface).unwrap();
    r.present(&surface).unwrap();
    r.submit();
    let names: Vec<&str> = r.calls.iter().map(|c| c.name()).collect();
    assert_eq!(
        names,
        [
            "create_surface",
            "configure_surface",
            "current_texture",
            "present",
            "submit"
        ]
    );
}

/// The frames presented are told in their order, each with its window, format, size, pace and texels as they were drawn.
#[test]
fn each_frame_presented_is_told_as_it_was_drawn() {
    let mut r = full();
    assert_eq!(r.shown().count(), 0);
    let surfaces = [3, 5].map(|window| r.create_surface(window).unwrap());
    let frames = [
        (
            0,
            Format::Rgba8Unorm,
            [2, 1],
            [1.0f32, 0.0, 0.0, 1.0],
            [255, 0, 0, 255],
        ),
        (
            1,
            Format::Bgra8Unorm,
            [1, 3],
            [1.0, 0.0, 0.2, 1.0],
            [51, 0, 255, 255],
        ),
        (
            0,
            Format::Rgba8Unorm,
            [1, 1],
            [0.0, 1.0, 0.0, 0.0],
            [0, 255, 0, 0],
        ),
    ];
    for (of, format, [width, height], colour, _) in frames {
        r.configure_surface(&surfaces[of], format, width, height, of == 1)
            .unwrap();
        let view = r.current_texture(&surfaces[of]).unwrap();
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
            load: LoadOp::Clear(colour.map(f32::to_bits)),
            store: StoreOp::Store,
        });
        r.begin_pass(&pass);
        r.end_pass();
        r.present(&surfaces[of]).unwrap();
    }
    let told: Vec<_> = r
        .shown()
        .map(|(w, f, s, paced, t)| (w, f, s, paced, t.to_vec()))
        .collect();
    let want = frames.map(|(of, format, size, _, texel)| {
        let texels = texel.repeat((size[0] * size[1]) as usize);
        ([3u32, 5][of], format, size, of == 1, texels)
    });
    assert_eq!(told, want);
    assert_eq!(r.violations, Vec::<String>::new());
}

/// Resource tables are absent on the recording back end: writing one is refused as absent too.
#[test]
fn writing_a_resource_table_is_absent() {
    let mut r = full();
    assert_eq!(
        r.write_resource_table(&crate::Id(0), 0, &[]),
        Err(GpuError::Absent(Features::RESOURCE_TABLES))
    );
}
