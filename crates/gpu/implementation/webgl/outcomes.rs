//! For unit tests: outcomes of the back end's decisions that the shared suite does not tell apart on
//! the system's EGL library, each stated from what the interface or the back end's own documentation
//! promises: refusals by what the caps lack, what a capture draws, and the calls a route makes.

use crate::kept::{
    COVERING, blocks, buffer, calls_of, colour_pass, count, floats, positions, program, recorded,
    shader, texel, texture, view,
};
use crate::{
    Blend, Buffer, DepthStencil, Gl, Program, Raster, Texture, TextureView, VertexLayout, calls,
};
use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS,
    caps::*,
    draw::*,
    error::{DeviceStatus, GpuError, LossReason},
    format::*,
    resource::*,
    shader::*,
    state::*,
};
use wcontainers_opengl_es::constants as gles;

type Recorded = Gl<calls::Recorded<wcontainers_opengl_es_direct::OpenGlEsContext>>;

/// A raster block that needs no feature: solid, no bias, clipped, one-pixel lines, every sample.
fn plain_raster(b: &mut Recorded) -> RasterDesc {
    let provoking = if b.caps().features.contains(Features::PROVOKING_VERTEX_FIRST) {
        ProvokingVertex::First
    } else {
        ProvokingVertex::Last
    };
    RasterDesc {
        fill: FillMode::Solid,
        cull: CullMode::None,
        front: FrontFace::CounterClockwise,
        depth_bias: 0,
        depth_bias_slope: 0,
        depth_bias_clamp: 0,
        depth_clip: true,
        scissor: false,
        line_width: 1.0f32.to_bits(),
        provoking,
        depth_minus_one: false,
        sample_mask: !0,
    }
}

/// A raster block that needs a feature (lines, the first vertex provoking, a constant depth bias
/// with a fraction: `RasterDesc`'s and `Features`' documentation) is refused as that feature absent
/// exactly where the caps lack it, and made where they hold it; a whole constant bias needs no
/// feature.
#[test]
fn a_raster_block_is_refused_only_for_a_feature_the_caps_lack() {
    let mut b = recorded();
    let plain = plain_raster(&mut b);
    let cases: [(Features, RasterDesc); 3] = [
        (
            Features::POLYGON_MODE,
            RasterDesc {
                fill: FillMode::Line,
                ..plain
            },
        ),
        (
            Features::PROVOKING_VERTEX_FIRST,
            RasterDesc {
                provoking: ProvokingVertex::First,
                ..plain
            },
        ),
        (
            Features::FRACTIONAL_DEPTH_BIAS,
            RasterDesc {
                depth_bias: 0.5f32.to_bits(),
                ..plain
            },
        ),
    ];
    let had = b.caps.features;
    for (feature, desc) in cases {
        b.caps.features = had | feature;
        assert!(b.create_raster(&desc).is_ok(), "{feature:?} held");
        b.caps.features = had - feature;
        assert_eq!(
            b.create_raster(&desc).err(),
            Some(GpuError::Absent(feature)),
            "{feature:?} lacked"
        );
    }
    b.caps.features = had - Features::FRACTIONAL_DEPTH_BIAS;
    let whole = RasterDesc {
        depth_bias: 2.0f32.to_bits(),
        ..plain
    };
    assert!(b.create_raster(&whole).is_ok(), "a whole constant bias");
    b.caps.features = had;
}

/// A timestamp is written only into a timestamp set and outside a pass (`write_timestamp`'s
/// documentation): into an occlusion set, or inside a pass, it is refused as invalid; into a
/// timestamp set outside a pass it is written. The system's EGL library (Mesa) has timestamps.
#[test]
fn a_timestamp_is_written_only_into_its_own_kind_outside_a_pass() {
    let mut b = recorded();
    assert!(b.caps().features.contains(Features::TIMESTAMPS));
    let times = b
        .create_query_set(QueryKind::Timestamp, 1)
        .expect("create_query_set");
    let occlusion = b
        .create_query_set(QueryKind::OcclusionAny, 1)
        .expect("create_query_set");
    assert!(matches!(
        b.write_timestamp(&occlusion, 0),
        Err(GpuError::Invalid(_))
    ));
    let target = texture(&mut b, Format::Rgba8Unorm, 1, 1, 1, TextureUsage::RENDER);
    let tv = view(&mut b, &target, Format::Rgba8Unorm, (0, 1));
    b.begin_pass(&colour_pass(&tv, None));
    assert!(matches!(
        b.write_timestamp(&times, 0),
        Err(GpuError::Invalid(_))
    ));
    b.end_pass();
    assert_eq!(b.write_timestamp(&times, 0), Ok(()));
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Positions at location 0 drawn red, the position also written to location 0 for captures.
const CAPTURED: &str = "
struct Out {
    @builtin(position) p: vec4<f32>,
    @location(0) at: vec4<f32>,
}
@vertex fn vs(@location(0) p: vec2<f32>) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0), vec4<f32>(p, 0.5, 1.0));
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 0.0, 0.0, 1.0);
}
";

/// What a capture test draws: a red program, a one-texel target cleared to opaque black, and
/// `corners` as a stream of `vec2<f32>` positions.
struct Capture {
    b: Recorded,
    program: Program,
    blocks: (Blend, DepthStencil, Raster),
    layout: VertexLayout,
    vertices: Buffer,
    target: Texture,
    tv: TextureView,
    out: Buffer,
}

impl Capture {
    fn new(corners: &[f32]) -> Capture {
        let mut b = recorded();
        assert!(b.caps().features.contains(Features::TRANSFORM_FEEDBACK));
        let vs = shader(&mut b, CAPTURED, "vs", ShaderStage::Vertex);
        let fs = shader(&mut b, CAPTURED, "fs", ShaderStage::Fragment);
        let program = program(&mut b, &vs, &fs);
        let blocks = blocks(&mut b);
        let layout = positions(&mut b, 8);
        let vertices = buffer(&mut b, &floats(corners), BufferUsage::VERTEX);
        let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
        let target = texture(&mut b, Format::Rgba8Unorm, 1, 1, 1, usage);
        let tv = view(&mut b, &target, Format::Rgba8Unorm, (0, 1));
        let out = b
            .create_buffer(&BufferDesc {
                size: 256,
                usage: BufferUsage::CAPTURE | BufferUsage::COPY_SRC,
                intent: MapIntent::Rarely,
            })
            .expect("create_buffer");
        Capture {
            b,
            program,
            blocks,
            layout,
            vertices,
            target,
            tv,
            out,
        }
    }

    /// Captures `count` vertices drawn as `topology` into the output buffer's first `size` bytes,
    /// drawing them too with `rasterize`; the calls it made.
    fn capture(
        &mut self,
        topology: Topology,
        count: u32,
        size: u64,
        rasterize: bool,
    ) -> Vec<String> {
        let Capture {
            b,
            program,
            blocks,
            layout,
            vertices,
            out,
            ..
        } = self;
        let streams = [Some(VertexBinding {
            buffer: &*vertices,
            offset: 0,
        })];
        let viewports = [Viewport {
            x: 0,
            y: 0,
            width: 1.0f32.to_bits(),
            height: 1.0f32.to_bits(),
            min_depth: 0.0f32.to_bits(),
            max_depth: 1.0f32.to_bits(),
        }];
        let call = DrawCall {
            program: &*program,
            blend: &blocks.0,
            depth_stencil: &blocks.1,
            raster: &blocks.2,
            vertex_layout: &*layout,
            bindings: [None; MAX_BINDING_SETS],
            vertex_buffers: &streams,
            index: None,
            topology,
            restart: false,
            viewports: &viewports,
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first: 0,
                count,
                first_instance: 0,
                instances: 1,
            },
        };
        let targets = [BufferRange {
            buffer: &*out,
            offset: 0,
            size,
        }];
        calls_of(b, |b| {
            b.capture_vertices(&call, &targets, rasterize)
                .expect("capture_vertices")
        })
    }

    fn clear(&mut self) {
        self.b.begin_pass(&colour_pass(&self.tv, None));
        self.b.end_pass();
    }

    fn picture(&mut self) -> Vec<u8> {
        texel(&mut self.b, &self.target, 0, false, 4)
    }
}

/// GL's mode of each `draw_arrays` call in `calls`.
fn draw_modes(calls: &[String]) -> Vec<u32> {
    calls
        .iter()
        .filter_map(|c| c.strip_prefix("draw_arrays("))
        .map(|args| {
            args.split(", ")
                .next()
                .expect("a mode")
                .parse()
                .expect("a number")
        })
        .collect()
}

/// A capture with `rasterize` false draws nothing (`capture_vertices`' documentation), though the
/// framebuffer of the pass before is still bound: a triangle list covering the target leaves it
/// as that pass cleared it.
#[test]
fn a_capture_without_rasterising_draws_nothing_into_the_last_target() {
    let mut c = Capture::new(&COVERING);
    c.clear();
    let calls = c.capture(Topology::TriangleList, 3, 48, false);
    assert_eq!(draw_modes(&calls), [gles::TRIANGLES], "{calls:?}");
    assert_eq!(c.picture(), [0, 0, 0, 255]);
    assert_eq!(c.b.status(), DeviceStatus::Ok);
}

/// A triangle list captured while drawing is drawn once, in the capture's own run of the vertex
/// work (`capture_vertices`' documentation): one draw call, and the target red.
#[test]
fn a_list_captured_while_drawing_is_drawn_once() {
    let mut c = Capture::new(&COVERING);
    c.b.begin_pass(&colour_pass(&c.tv, None));
    let calls = c.capture(Topology::TriangleList, 3, 48, true);
    c.b.end_pass();
    assert_eq!(draw_modes(&calls), [gles::TRIANGLES], "{calls:?}");
    assert_eq!(c.picture(), [255, 0, 0, 255]);
    assert_eq!(c.b.status(), DeviceStatus::Ok);
}

/// A strip, which GL ES 3.0 captures only as the points of its list order: without rasterising, its
/// two triangles' six vertices ((0, 1, 2) and the odd triangle's three in another order) are
/// captured as points by four draws, one a run of consecutive numbers, with the rasteriser off, and
/// nothing is drawn as a strip.
#[test]
fn a_strip_captured_without_rasterising_draws_only_its_points() {
    let mut c = Capture::new(&[-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0]);
    let calls = c.capture(Topology::TriangleStrip, 4, 96, false);
    assert_eq!(draw_modes(&calls), [gles::POINTS; 4], "{calls:?}");
    assert_eq!(
        count(&calls, &format!("enable({})", gles::RASTERIZER_DISCARD)),
        1
    );
    assert_eq!(c.b.status(), DeviceStatus::Ok);
}

/// A strip captured while drawing: its points are captured with the rasteriser off (four draws, as
/// without rasterising), then the strip is drawn once, red.
#[test]
fn a_strip_captured_while_drawing_captures_its_points_unseen_then_draws_once() {
    let mut c = Capture::new(&[-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0]);
    c.b.begin_pass(&colour_pass(&c.tv, None));
    let calls = c.capture(Topology::TriangleStrip, 4, 96, true);
    c.b.end_pass();
    assert_eq!(
        draw_modes(&calls),
        [
            gles::POINTS,
            gles::POINTS,
            gles::POINTS,
            gles::POINTS,
            gles::TRIANGLE_STRIP
        ],
        "{calls:?}"
    );
    assert_eq!(
        count(&calls, &format!("enable({})", gles::RASTERIZER_DISCARD)),
        1
    );
    assert_eq!(c.picture(), [255, 0, 0, 255]);
    assert_eq!(c.b.status(), DeviceStatus::Ok);
}

/// A capture outside a pass unbinds the draw framebuffer once: a second capture after it binds no
/// framebuffer.
#[test]
fn a_second_capture_outside_a_pass_binds_no_framebuffer() {
    let mut c = Capture::new(&COVERING);
    c.clear();
    let first = c.capture(Topology::TriangleList, 3, 48, false);
    let second = c.capture(Topology::TriangleList, 3, 48, false);
    assert_eq!(count(&first, "bind_framebuffer("), 1, "{first:?}");
    assert_eq!(count(&second, "bind_framebuffer("), 0, "{second:?}");
}

/// Two slices of one level of a 3D texture lie in one subresource, which GL refuses to copy within
/// (a feedback loop): a copy from slice 0 into slice 1 goes through a buffer (`copy_texture`'s
/// documentation, `CopyWithinTexture`), and slice 1 then holds slice 0's texel.
#[test]
fn a_copy_between_slices_of_one_3d_level_goes_through_a_buffer() {
    use wcontainers_gpu::slow::SlowPath;
    let mut b = recorded();
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D3,
            format: Format::Rgba8Unorm,
            width: 1,
            height: 1,
            depth_or_layers: 2,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let slice = |z| TextureRegion {
        texture: &t,
        mip: 0,
        layer: 0,
        origin: Origin { x: 0, y: 0, z },
        stencil: false,
    };
    let one = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 1,
    };
    b.write_texture(&slice(0), one, &[1, 2, 3, 4], 4, 1, WriteMode::Ordered);
    let within = SlowPath::CopyWithinTexture as usize;
    let before = b.slow_paths().counts[within];
    b.copy_texture(&slice(0), &slice(1), one);
    assert_eq!(b.slow_paths().counts[within] - before, 1);
    let mut got = [0; 4];
    b.read_back_now(
        &ReadSource::Texture {
            region: slice(1),
            extent: one,
        },
        &mut got,
    )
    .expect("read_back_now");
    assert_eq!(got, [1, 2, 3, 4]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A copy of no rows, or of no layers, from a buffer into a texture whose bytes the back end keeps
/// on the host (`rgba16float`) copies nothing: the texture keeps its texel, nothing is read back
/// (`HostCopyReadBack`), and the device stays well.
#[test]
fn an_empty_copy_into_a_host_kept_texture_copies_nothing() {
    use wcontainers_gpu::slow::SlowPath;
    let mut b = recorded();
    let t = texture(
        &mut b,
        Format::Rgba16Float,
        1,
        1,
        1,
        TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
    );
    let at = TextureRegion {
        texture: &t,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    };
    let texel = [1, 2, 3, 4, 5, 6, 7, 8];
    let one = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 1,
    };
    b.write_texture(&at, one, &texel, 8, 1, WriteMode::Ordered);
    let source = buffer(&mut b, &[9; 8], BufferUsage::COPY_SRC);
    let from = CopyBufferTexture {
        buffer: &source,
        offset: 0,
        row_pitch: 8,
        rows_per_layer: 1,
    };
    let read = SlowPath::HostCopyReadBack as usize;
    let before = b.slow_paths().counts[read];
    for (height, layers) in [(0, 1), (1, 0)] {
        let empty = Extent {
            width: 1,
            height,
            depth_or_layers: layers,
        };
        b.copy_buffer_to_texture(&from, &at, empty);
    }
    assert_eq!(b.slow_paths().counts[read], before);
    let mut got = [0; 8];
    b.read_back_now(
        &ReadSource::Texture {
            region: at,
            extent: one,
        },
        &mut got,
    )
    .expect("read_back_now");
    assert_eq!(got, texel);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A 2 by 2 target of `format` with `layers` layers (a 2D array where more than one), and a view
/// of its layer 0.
fn layer_target(b: &mut Recorded, format: Format, layers: u32) -> (Texture, TextureView) {
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width: 2,
            height: 2,
            depth_or_layers: layers,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::RENDER | TextureUsage::COPY_SRC,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let v = b
        .create_view(
            &t,
            &TextureViewDesc {
                format,
                dimension: if layers > 1 {
                    ViewDimension::D2Array
                } else {
                    ViewDimension::D2
                },
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .expect("create_view");
    (t, v)
}

/// The `invalidate_framebuffer` and `bind_framebuffer` calls of beginning and of ending `pass`.
fn pass_calls(b: &mut Recorded, pass: &PassDesc<'_, Recorded>) -> [usize; 3] {
    let begun = calls_of(b, |b| b.begin_pass(pass));
    let ended = calls_of(b, |b| b.end_pass());
    [
        count(&begun, "invalidate_framebuffer("),
        count(&ended, "invalidate_framebuffer("),
        count(&ended, "bind_framebuffer("),
    ]
}

/// A pass discards (`invalidateFramebuffer`) a target it neither loads nor keeps only where that
/// target is the whole of its GL texture's level: a target it keeps is never discarded when the
/// pass ends; a layer of a 2D array is never discarded (ANGLE on Direct3D 11 then loses the other
/// layers), nor a target whose format lacks channels the back end holds (BGRX's alpha), which a
/// discard would lose. A pass that resolves nothing binds no framebuffer when it ends.
#[test]
fn a_pass_discards_only_whole_targets_it_does_not_keep() {
    let mut b = recorded();
    for (format, layers, keep, want) in [
        (Format::Rgba8Unorm, 1, true, [0, 0, 0]),
        (Format::Rgba8Unorm, 1, false, [1, 1, 0]),
        (Format::Rgba8Unorm, 2, false, [0, 0, 0]),
        (Format::Bgrx8Unorm, 1, false, [0, 0, 0]),
    ] {
        let (_t, v) = layer_target(&mut b, format, layers);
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
            load: if keep {
                LoadOp::Clear([0; 4])
            } else {
                LoadOp::DontCare
            },
            store: if keep {
                StoreOp::Store
            } else {
                StoreOp::Discard
            },
        });
        let got = pass_calls(&mut b, &pass);
        assert_eq!(got, want, "{format:?}, {layers} layers, kept {keep}");
    }
    for (layers, want) in [(1, [1, 1, 0]), (2, [0, 0, 0])] {
        let (_t, v) = layer_target(&mut b, Format::Depth24PlusStencil8, layers);
        let pass = PassDesc {
            colors: Default::default(),
            depth: Some(DepthAttachment {
                view: &v,
                depth: Some(AspectOps {
                    load: LoadOp::DontCare,
                    store: StoreOp::Discard,
                    read_only: false,
                }),
                stencil: Some(AspectOps {
                    load: LoadOp::DontCare,
                    store: StoreOp::Discard,
                    read_only: false,
                }),
            }),
            empty: None,
            occlusion: None,
        };
        let got = pass_calls(&mut b, &pass);
        assert_eq!(got, want, "depth and stencil, {layers} layers");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A pass that clears the stencil alone clears it whatever stencil write mask the last draw left:
/// clears obey the write masks, so the back end opens them first. A draw with a stencil write mask
/// of zero, then a pass clearing only the stencil to 0x5a (keeping the depth), leaves 0x5a.
#[test]
fn a_stencil_clear_alone_clears_past_the_last_write_mask() {
    let mut b = recorded();
    let (_colour, cv) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    let (depth, dv) = layer_target(&mut b, Format::Depth24PlusStencil8, 1);
    let vs = shader(&mut b, crate::kept::POSITIONS, "vs", ShaderStage::Vertex);
    let red = shader(&mut b, crate::kept::POSITIONS, "red", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &red);
    let (blend, _, raster) = blocks(&mut b);
    let keep = StencilFace {
        compare: CompareFn::Always,
        fail: StencilOp::Keep,
        depth_fail: StencilOp::Keep,
        pass: StencilOp::Keep,
    };
    let masked = b
        .create_depth_stencil(&DepthStencilDesc {
            depth_compare: None,
            depth_write: false,
            stencil: Some((keep, keep)),
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0; 2],
            depth_bounds: None,
        })
        .expect("create_depth_stencil");
    let blocks = (blend, masked, raster);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let pass = |stencil: LoadOp<u8>| {
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: Some(DepthAttachment {
                view: &dv,
                depth: Some(AspectOps {
                    load: LoadOp::Load,
                    store: StoreOp::Store,
                    read_only: false,
                }),
                stencil: Some(AspectOps {
                    load: stencil,
                    store: StoreOp::Store,
                    read_only: false,
                }),
            }),
            empty: None,
            occlusion: None,
        };
        pass.colors[0] = Some(ColorAttachment {
            view: &cv,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Load,
            store: StoreOp::Store,
        });
        pass
    };
    b.begin_pass(&pass(LoadOp::Clear(0)));
    crate::kept::draw(
        &mut b,
        &crate::kept::Draw {
            program: &p,
            blocks: &blocks,
            layout: &layout,
            vertices: &vertices,
            set: None,
            size: 2,
        },
    );
    b.end_pass();
    b.begin_pass(&pass(LoadOp::Clear(0x5a)));
    b.end_pass();
    assert_eq!(texel(&mut b, &depth, 0, true, 1), [0x5a]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Without independent blending, a pass may draw into targets that lack channels only where every
/// target lacks the same ones (the blend leaves them all alike): two BGRX targets are drawn into,
/// a BGRX and an RGBA8 target are refused, losing the device.
#[test]
fn targets_lacking_other_channels_need_independent_blending() {
    for (second, lost) in [(Format::Bgrx8Unorm, false), (Format::Rgba8Unorm, true)] {
        let mut b = recorded();
        b.caps.features -= Features::INDEPENDENT_BLEND;
        let (_a, a) = layer_target(&mut b, Format::Bgrx8Unorm, 1);
        let (_c, c) = layer_target(&mut b, second, 1);
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: None,
            empty: None,
            occlusion: None,
        };
        for (i, v) in [&a, &c].into_iter().enumerate() {
            pass.colors[i] = Some(ColorAttachment {
                view: v,
                depth_slice: 0,
                resolve: None,
                load: LoadOp::Clear([0; 4]),
                store: StoreOp::Store,
            });
        }
        b.begin_pass(&pass);
        b.end_pass();
        let want = if lost {
            DeviceStatus::Lost(LossReason::Error)
        } else {
            DeviceStatus::Ok
        };
        assert_eq!(b.status(), want, "BGRX with {second:?}");
    }
}

/// A vertex program writing a 16-bit float output needs SHADER_F16, which the back end lacks, so it
/// is refused as absent: no program the back end makes has an output transform feedback cannot
/// write.
#[test]
fn a_vertex_program_with_a_16_bit_output_is_refused() {
    let mut b = recorded();
    assert!(!b.caps().features.contains(Features::SHADER_F16));
    let wgsl = "
        enable f16;
        struct Out {
            @builtin(position) p: vec4<f32>,
            @location(0) h: vec2<f16>,
        }
        @vertex fn vs(@location(0) p: vec2<f32>) -> Out {
            return Out(vec4<f32>(p, 0.5, 1.0), vec2<f16>(p));
        }";
    let module = naga::front::wgsl::parse_str(wgsl).expect("the program parses");
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .expect("the program validates");
    let made = b.create_shader(&ShaderModule {
        module,
        info,
        entry_point: "vs".into(),
        stage: ShaderStage::Vertex,
        key: [7; 32],
    });
    assert_eq!(made.err(), Some(GpuError::Absent(Features::SHADER_F16)));
}

/// A fence once done is known done: asking again asks GL nothing. A read back whose work is done
/// is ready without waiting for it; once waited for, asking whether it is ready asks GL nothing.
#[test]
fn what_is_known_done_is_not_asked_of_gl_again() {
    let mut b = recorded();
    let source = buffer(&mut b, &[1, 2, 3, 4], BufferUsage::COPY_SRC);
    let rb = b
        .read_back(&ReadSource::Buffer {
            buffer: &source,
            offset: 0,
            size: 4,
        })
        .expect("read_back");
    let fence = b.submit();
    b.wait_fence(&fence);
    assert!(b.fence_done(&fence));
    let asked = calls_of(&mut b, |b| assert!(b.fence_done(&fence)));
    assert_eq!(asked, Vec::<String>::new());
    assert_eq!(b.read_state(&rb), ReadState::Ready);
    b.wait_read(&rb);
    let asked = calls_of(&mut b, |b| assert_eq!(b.read_state(&rb), ReadState::Ready));
    assert_eq!(asked, Vec::<String>::new());
    let mut got = [0; 4];
    b.finish_read(rb, &mut got);
    assert_eq!(got, [1, 2, 3, 4]);
}

/// Waiting for query results GL never reports available ends once the device is lost: the wait
/// returns with the device lost, rather than spin for ever.
#[test]
fn a_lost_device_stops_waiting_for_query_results() {
    let mut b = recorded();
    let set = b
        .create_query_set(QueryKind::OcclusionAny, 1)
        .expect("create_query_set");
    let (_t, v) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: Some(&set),
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &v,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear([0; 4]),
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
    b.begin_query(0);
    b.end_query();
    b.end_pass();
    let rb = b.read_queries(&set, 0, 1).expect("read_queries");
    b.submit();
    b.gl.answers
        .borrow_mut()
        .insert(gles::QUERY_RESULT_AVAILABLE, 0);
    b.lost = Some(LossReason::Error);
    b.wait_read(&rb);
    b.gl.answers.borrow_mut().clear();
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
}

/// The viewport of a one-texel target.
const ONE_TEXEL: [Viewport; 1] = [Viewport {
    x: 0,
    y: 0,
    width: 0x3f80_0000,
    height: 0x3f80_0000,
    min_depth: 0,
    max_depth: 0x3f80_0000,
}];

/// A draw of `range` as `topology` with what the arguments name, into a one-texel target, no
/// scissor rectangle.
fn call<'a>(
    program: &'a Program,
    blocks: &'a (Blend, DepthStencil, Raster),
    layout: &'a VertexLayout,
    streams: &'a [Option<VertexBinding<'a, Recorded>>],
    topology: Topology,
    range: DrawRange,
) -> DrawCall<'a, Recorded> {
    DrawCall {
        program,
        blend: &blocks.0,
        depth_stencil: &blocks.1,
        raster: &blocks.2,
        vertex_layout: layout,
        bindings: [None; MAX_BINDING_SETS],
        vertex_buffers: streams,
        index: None,
        topology,
        restart: false,
        viewports: &ONE_TEXEL,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range,
    }
}

/// Positions at location 0 and a per-instance offset at location 1; the vertex and instance numbers
/// read, so the back end adds the bases back through uniforms of its own.
const NUMBERED: &str = "
struct Out {
    @builtin(position) p: vec4<f32>,
    @location(0) at: vec4<f32>,
}
@vertex fn vs(@location(0) p: vec2<f32>, @location(1) o: f32, @builtin(vertex_index) v: u32,
              @builtin(instance_index) i: u32) -> Out {
    let q = vec4<f32>(p + vec2<f32>(o, f32(v + i) * 0.0), 0.5, 1.0);
    return Out(q, q);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 0.0, 0.0, 1.0);
}
";

/// What the numbered tests draw with: the program, blocks whose raster has the scissor test off, a
/// layout of positions (stream 0) and per-instance offsets (stream 1), and the two streams.
struct Numbered {
    b: Recorded,
    program: Program,
    blocks: (Blend, DepthStencil, Raster),
    layout: VertexLayout,
    positions: Buffer,
    offsets: Buffer,
    _target: Texture,
    tv: TextureView,
}

impl Numbered {
    fn new() -> Numbered {
        let mut b = recorded();
        let vs = shader(&mut b, NUMBERED, "vs", ShaderStage::Vertex);
        let fs = shader(&mut b, NUMBERED, "fs", ShaderStage::Fragment);
        let program = program(&mut b, &vs, &fs);
        let blocks = blocks(&mut b);
        let mut desc = VertexLayoutDesc {
            streams: [None; wcontainers_gpu::MAX_VERTEX_STREAMS],
            attributes: [None; wcontainers_gpu::MAX_VERTEX_STREAMS],
        };
        desc.streams[0] = Some(VertexStream {
            stride: 8,
            step: StepMode::Vertex,
        });
        desc.streams[1] = Some(VertexStream {
            stride: 4,
            step: StepMode::Instance(1),
        });
        desc.attributes[0] = Some(VertexAttribute {
            location: 0,
            stream: 0,
            offset: 0,
            format: VertexFormat::Float32x2,
        });
        desc.attributes[1] = Some(VertexAttribute {
            location: 1,
            stream: 1,
            offset: 0,
            format: VertexFormat::Float32,
        });
        let layout = b.create_vertex_layout(&desc).expect("create_vertex_layout");
        let corners = [-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];
        let positions = buffer(&mut b, &floats(&corners), BufferUsage::VERTEX);
        let offsets = buffer(&mut b, &floats(&[0.0, 0.0, 0.0]), BufferUsage::VERTEX);
        let (_target, tv) = layer_target(&mut b, Format::Rgba8Unorm, 1);
        Numbered {
            b,
            program,
            blocks,
            layout,
            positions,
            offsets,
            _target,
            tv,
        }
    }
}

/// A draw whose bases are what the back end's base uniforms already hold sets neither again: two
/// draws from vertex 0 and instance 0 (GL's uniforms start at zero) set none, a draw from instance
/// 1 sets the instance base once, and the same draw again sets nothing. With the scissor test off,
/// a draw's scissor rectangle is not given to GL.
#[test]
fn a_draw_sets_only_bases_and_rectangles_gl_needs() {
    let mut n = Numbered::new();
    let streams = [
        Some(VertexBinding {
            buffer: &n.positions,
            offset: 0,
        }),
        Some(VertexBinding {
            buffer: &n.offsets,
            offset: 0,
        }),
    ];
    let from = |first_instance| DrawRange::Vertices {
        first: 0,
        count: 3,
        first_instance,
        instances: 1,
    };
    let rect = [ScissorRect {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
    }];
    n.b.begin_pass(&colour_pass(&n.tv, None));
    let mut uniforms = Vec::new();
    for first_instance in [0, 0, 1, 1] {
        let c = DrawCall {
            scissors: &rect,
            ..call(
                &n.program,
                &n.blocks,
                &n.layout,
                &streams,
                Topology::TriangleList,
                from(first_instance),
            )
        };
        let calls = calls_of(&mut n.b, |b| b.draw(&c));
        assert_eq!(count(&calls, "scissor("), 0, "{calls:?}");
        uniforms.push(count(&calls, "uniform1ui("));
    }
    n.b.end_pass();
    assert_eq!(uniforms, [0, 0, 1, 0]);
    assert_eq!(n.b.status(), DeviceStatus::Ok);
}

/// A strip captured for two instances is captured instance after instance, each instance's points
/// by four draws (its runs of consecutive numbers), and the second instance's four with its
/// per-instance stream bound one step on (`BaseVertexRebind`, WebGL 2 having no draws with bases).
#[test]
fn later_instances_of_a_capture_rebind_their_streams() {
    use wcontainers_gpu::slow::SlowPath;
    let mut n = Numbered::new();
    let out = n
        .b
        .create_buffer(&BufferDesc {
            size: 256,
            usage: BufferUsage::CAPTURE | BufferUsage::COPY_SRC,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
    let streams = [
        Some(VertexBinding {
            buffer: &n.positions,
            offset: 0,
        }),
        Some(VertexBinding {
            buffer: &n.offsets,
            offset: 0,
        }),
    ];
    let c = call(
        &n.program,
        &n.blocks,
        &n.layout,
        &streams,
        Topology::TriangleStrip,
        DrawRange::Vertices {
            first: 0,
            count: 4,
            first_instance: 0,
            instances: 2,
        },
    );
    let targets = [BufferRange {
        buffer: &out,
        offset: 0,
        size: 2 * 6 * 16,
    }];
    let rebind = SlowPath::BaseVertexRebind as usize;
    let before = n.b.slow_paths().counts[rebind];
    n.b.capture_vertices(&c, &targets, false)
        .expect("capture_vertices");
    assert_eq!(n.b.slow_paths().counts[rebind] - before, 4);
    assert_eq!(n.b.status(), DeviceStatus::Ok);
}
