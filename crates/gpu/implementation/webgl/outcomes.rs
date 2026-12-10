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
    error::{DeviceStatus, GpuError},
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
