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
    ClearValue, Gpu, MAX_BINDING_SETS, MAX_VERTEX_STREAMS,
    caps::*,
    draw::*,
    error::{DeviceStatus, GpuError, LossReason},
    format::*,
    resource::*,
    shader::*,
    state::*,
};
use wcontainers_opengl_es::{OpenGlEs, PixelPack, constants as gles};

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

/// A vertex stream's stride is taken up to `Limits::max_vertex_stride`, WebGL 2's 255 bytes
/// (`MAX_VERTEX_ATTRIB_STRIDE` of its specification), and refused as invalid one byte past it.
#[test]
fn a_vertex_stride_is_taken_up_to_its_limit_and_refused_past_it() {
    let mut b = recorded();
    assert_eq!(b.caps().limits.max_vertex_stride, 255);
    let layout = |stride| {
        let mut desc = VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        };
        desc.streams[0] = Some(VertexStream {
            stride,
            step: StepMode::Vertex,
        });
        desc
    };
    assert!(b.create_vertex_layout(&layout(255)).is_ok(), "255 bytes");
    assert_eq!(
        b.create_vertex_layout(&layout(256)).err(),
        Some(GpuError::Invalid("webgl: vertex stride above 255")),
        "256 bytes"
    );
}

/// Ending an occlusion query inside a pass where none runs breaks `end_query`'s rule: the device is
/// lost, named for that rule, before GL is asked to end a query.
#[test]
fn ending_a_query_that_is_not_running_loses_the_device_by_name() {
    let mut b = recorded();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let target = texture(&mut b, Format::Rgba8Unorm, 1, 1, 1, usage);
    let target_view = view(&mut b, &target, Format::Rgba8Unorm, (0, 1));
    b.begin_pass(&colour_pass(&target_view, None));
    let ended = calls_of(&mut b, |b| b.end_query());
    assert_eq!(count(&ended, "end_query("), 0, "{ended:?}");
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
    assert_eq!(
        b.last_log(),
        "webgl: invalid: end_query with no query running"
    );
}

/// A WebGL back end presents into its one canvas (natively it has none, so the test lets this one
/// present as a browser's does): one surface at a time, which hands out no frame until configured,
/// takes `rgba8unorm` and `bgra8unorm` only, then hands out a frame to draw into at each
/// configuration; presenting counts frames; once destroyed the surface's
/// handle is refused, and a new surface can be made, whose frame the old handle never reaches.
#[test]
fn a_canvas_surface_hands_out_frames_of_its_configuration_until_destroyed() {
    use wcontainers_gpu::Object;
    let mut b = recorded();
    assert_eq!(
        b.create_surface(1).err(),
        Some(GpuError::Invalid("webgl: the host has no such window")),
        "natively"
    );
    b.presents = true;
    let s = b.create_surface(1).expect("create_surface");
    assert_eq!(
        b.create_surface(2).err(),
        Some(GpuError::Invalid(
            "webgl: a back end has one surface, its context's canvas"
        ))
    );
    let unconfigured = Some(GpuError::Invalid("webgl: the surface is not configured"));
    assert_eq!(b.current_texture(&s).err(), unconfigured);
    assert_eq!(b.present(&s).err(), unconfigured);
    assert_eq!(
        b.configure_surface(&s, Format::Rgba16Float, 2, 2, false)
            .err(),
        Some(GpuError::Invalid(
            "webgl: surfaces take rgba8unorm and bgra8unorm only"
        ))
    );
    for (format, side) in [(Format::Rgba8Unorm, 2), (Format::Bgra8Unorm, 4)] {
        b.configure_surface(&s, format, side, side, false)
            .expect("configure_surface");
        let frame = b.current_texture(&s).expect("current_texture");
        b.begin_pass(&colour_pass(&frame, None));
        b.end_pass();
        b.present(&s).expect("present");
    }
    let report = b.frame_report();
    let two = format!("{}2", crate::FRAME_REPORT);
    assert!(
        report == two || report.starts_with(&format!("{two} ")),
        "{report}"
    );
    b.destroy(Object::Surface(s.clone()));
    let destroyed = Some(GpuError::Invalid("webgl: the surface was destroyed"));
    assert_eq!(b.current_texture(&s).err(), destroyed);
    assert_eq!(b.present(&s).err(), destroyed);
    assert_eq!(
        b.configure_surface(&s, Format::Rgba8Unorm, 2, 2, false)
            .err(),
        destroyed
    );
    let again = b
        .create_surface(3)
        .expect("a surface after the last was destroyed");
    b.configure_surface(&again, Format::Rgba8Unorm, 2, 2, false)
        .expect("configure_surface");
    assert_eq!(b.current_texture(&s).err(), destroyed);
    assert_eq!(b.present(&s).err(), destroyed);
    b.destroy(Object::Surface(s.clone()));
    assert!(b.current_texture(&again).is_ok());
    b.present(&again)
        .expect("present after the old handle went");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// What first loses the device is what it says: a loss after it, of any kind, changes neither the reason nor the log.
#[test]
fn the_first_loss_is_the_one_told() {
    type Loss = (&'static str, fn(&mut Recorded));
    let losses: [Loss; 5] = [
        ("an error of GL's", |b| {
            b.gl.errors.borrow_mut().push(gles::OUT_OF_MEMORY);
            crate::gl_errors(b);
        }),
        ("a route not built", |b| {
            crate::unbuilt(b, "a route");
        }),
        ("a rule broken", |b| crate::invalid(b, "a rule".into())),
        ("a program not built", |b| {
            crate::own_program_failed(b, "a log".into());
        }),
        ("a lost context", |b| crate::fail(b, LossReason::Reset)),
    ];
    let told = [
        (LossReason::OutOfMemory, "GL error 0x505"),
        (LossReason::Error, "webgl: not built yet: a route"),
        (LossReason::Error, "webgl: invalid: a rule"),
        (LossReason::Error, "a log"),
        (LossReason::Reset, ""),
    ];
    for ((name, first), (reason, log)) in losses.into_iter().zip(told) {
        let mut b = recorded();
        b.last_log.clear();
        first(&mut b);
        for (after, second) in losses {
            second(&mut b);
            let now = (b.status(), b.last_log.as_str());
            assert_eq!(
                now,
                (DeviceStatus::Lost(reason), log),
                "{name}, then {after}"
            );
        }
    }
}

/// A direct draw or capture whose range fits in no 32-bit number is refused by name before GL is asked anything, as are query
/// results past any set; one of no vertex or no instance is none, wherever it lies.
#[test]
fn a_range_past_every_number_is_refused() {
    let vertices = |first, count, first_instance, instances| DrawRange::Vertices {
        first,
        count,
        first_instance,
        instances,
    };
    let past = "webgl: invalid: a draw's range past the largest vertex, index or instance";
    for (range, refused) in [
        (vertices(u32::MAX - 1, 3, 0, 1), true),
        (vertices(0, 3, u32::MAX, 1), true),
        (vertices(u32::MAX, 0, u32::MAX, 1), false),
        (vertices(0, 3, u32::MAX, 0), false),
    ] {
        let mut c = Capture::new(&COVERING);
        let captured = capture_with(&mut c, Topology::TriangleList, None, range, 256);
        let rule = past.strip_prefix("webgl: invalid: ").unwrap();
        let want = if refused {
            Err(GpuError::Invalid(rule))
        } else {
            Ok(())
        };
        assert_eq!(captured, want);
        assert_eq!(c.b.status(), DeviceStatus::Ok);
    }
    let mut c = Capture::new(&COVERING);
    let Capture {
        b,
        program,
        blocks,
        layout,
        vertices: corners,
        tv,
        ..
    } = &mut c;
    let streams = [Some(VertexBinding {
        buffer: &*corners,
        offset: 0,
    })];
    let topology = Topology::TriangleList;
    let range = vertices(u32::MAX - 1, 3, 0, 1);
    let drawn = call(program, blocks, layout, &streams, topology, range);
    b.begin_pass(&colour_pass(tv, None));
    let calls = calls_of(b, |b| b.draw(&drawn));
    assert_eq!(calls, Vec::<String>::new());
    assert_eq!(c.b.status(), DeviceStatus::Lost(LossReason::Error));
    assert_eq!(c.b.last_log(), past);
    let mut b = recorded();
    let set = b
        .create_query_set(QueryKind::OcclusionAny, 2)
        .expect("create_query_set");
    let rule = Some(GpuError::Invalid("read_queries past the set's end"));
    for (first, count) in [(1, 2), (1, u32::MAX), (u32::MAX, 1)] {
        assert_eq!(
            b.read_queries(&set, first, count).err(),
            rule,
            "{first}, {count}"
        );
    }
}

/// Bytes past a buffer's end are written, cleared and captured nowhere, wherever they start, the largest place there is
/// too: each call is refused by name, and those that end with the buffer are taken.
#[test]
fn bytes_past_a_buffers_end_are_refused() {
    for (offset, taken) in [
        (248, true),
        (252, false),
        (u64::MAX - 7, false),
        (u64::MAX - 3, false),
    ] {
        let mut c = Capture::new(&COVERING);
        let target = [BufferRange {
            buffer: &c.out,
            offset,
            size: 8,
        }];
        let streams = [Some(VertexBinding {
            buffer: &c.vertices,
            offset: 0,
        })];
        let range = DrawRange::Vertices {
            first: 0,
            count: 0,
            first_instance: 0,
            instances: 1,
        };
        let topology = Topology::TriangleList;
        let none = call(&c.program, &c.blocks, &c.layout, &streams, topology, range);
        let captured = c.b.capture_vertices(&none, &target, false);
        assert_eq!(captured.is_ok(), taken, "a capture at {offset}");
        type Write = fn(&mut Recorded, &Buffer, u64);
        let writes: [Write; 2] = [
            |b, to, at| b.write_buffer(to, at, &[1; 8], WriteMode::Ordered),
            |b, to, at| b.clear_buffer(to, at, 8, &[1]),
        ];
        for write in writes {
            let mut b = recorded();
            let to = buffer(&mut b, &[0; 256], BufferUsage::COPY_SRC);
            write(&mut b, &to, offset);
            assert_eq!(b.status() == DeviceStatus::Ok, taken, "a write at {offset}");
        }
    }
}

/// Without EXT_clip_control nothing sets the clip range: GL keeps its own, from -1 to 1, and the back end says so.
#[test]
fn without_clip_control_the_clip_range_is_gls_own() {
    for (off, range) in [
        (&[][..], gles::ZERO_TO_ONE_EXT),
        (&["EXT_clip_control"], gles::NEGATIVE_ONE_TO_ONE_EXT),
    ] {
        let b = recorded_without(off);
        let held = crate::platform::integer(&b.gl, gles::CLIP_DEPTH_MODE_EXT) as u32;
        assert_eq!((b.values.clip_depth, held), (range, range), "{off:?}");
    }
}

/// The limits hold in both stages and for a target drawn into: of two numbers GL gives, the smaller.
#[test]
fn a_limit_of_two_is_the_smaller() {
    let b = recorded();
    let caps = |numbers: [(u32, i32); 4]| {
        *b.gl.answers.borrow_mut() = numbers.into();
        let caps = crate::caps::caps(&b.gl, 2, &Default::default(), "");
        (
            caps.limits.uniform_buffers_per_stage,
            caps.limits.color_targets,
        )
    };
    let numbers = |vertex, fragment, buffers, points| {
        [
            (gles::MAX_VERTEX_UNIFORM_BLOCKS, vertex),
            (gles::MAX_FRAGMENT_UNIFORM_BLOCKS, fragment),
            (gles::MAX_DRAW_BUFFERS, buffers),
            (gles::MAX_COLOR_ATTACHMENTS, points),
        ]
    };
    assert_eq!(caps(numbers(12, 14, 6, 8)), (10, 6));
    assert_eq!(caps(numbers(14, 13, 8, 5)), (11, 5));
}

/// A read back into fewer bytes than it holds gives its first texels, and into more leaves those past its end, whether the host
/// keeps the texels, or GL copies them as they are or with red and blue changed over.
#[test]
fn a_read_back_fills_what_it_is_given() {
    let mut b = recorded();
    for format in [Format::Rgba8Unorm, Format::Rgba8Snorm, Format::Bgra8Unorm] {
        assert_eq!(crate::host::kept(format), format == Format::Rgba8Snorm);
        let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
        let t = texture(&mut b, format, 2, 1, 1, usage);
        let all = Extent {
            width: 2,
            height: 1,
            depth_or_layers: 1,
        };
        let bytes = [1, 2, 3, 4, 5, 6, 7, 8];
        b.write_texture(&region_at(&t, 0, 0), all, &bytes, 8, 1, WriteMode::Ordered);
        for length in [4, 8, 12] {
            let source = ReadSource::Texture {
                region: region_at(&t, 0, 0),
                extent: all,
            };
            let rb = b.read_back(&source).expect("read_back");
            b.submit();
            b.wait_read(&rb);
            let mut got = vec![99; length];
            b.finish_read(rb, &mut got);
            let want: Vec<u8> = (1..=8).chain([99; 4]).take(length).collect();
            assert_eq!(got, want, "{format:?}, {length} bytes");
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Only what is converted counts as converted: neither a buffer nor a texture GL reads as it is stored does when read back,
/// and BGRA does once.
#[test]
fn a_read_back_counts_a_conversion_only_where_one_is_made() {
    use wcontainers_gpu::slow::SlowPath;
    let mut b = recorded();
    let usage = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let buffer = b
        .create_buffer(&BufferDesc {
            size: 8,
            usage,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
    let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let [plain, swapped] = [Format::Rgba8Unorm, Format::Bgra8Unorm]
        .map(|format| texture(&mut b, format, 1, 1, 1, usage));
    let texel = |texture| ReadSource::Texture {
        region: region_at(texture, 0, 0),
        extent: Extent {
            width: 1,
            height: 1,
            depth_or_layers: 1,
        },
    };
    let whole = ReadSource::Buffer {
        buffer: &buffer,
        offset: 0,
        size: 8,
    };
    for (source, conversions) in [(whole, 0), (texel(&plain), 0), (texel(&swapped), 1)] {
        let counted = |b: &mut Recorded| b.slow_paths().counts[SlowPath::FormatConverted as usize];
        let before = counted(&mut b);
        let rb = b.read_back(&source).expect("read_back");
        assert_eq!(counted(&mut b) - before, conversions);
        b.submit();
        b.wait_read(&rb);
        b.finish_read(rb, &mut [0; 8]);
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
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

/// GL's mode of each `draw_arrays` and `draw_arrays_instanced` call in `calls`.
fn draw_modes(calls: &[String]) -> Vec<u32> {
    calls
        .iter()
        .filter_map(|c| {
            c.strip_prefix("draw_arrays(")
                .or_else(|| c.strip_prefix("draw_arrays_instanced("))
        })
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

/// A capture that does not draw links the empty fragment shader in place of the program's own
/// (`shader::relink`): it compiles the vertex shader alone; one that draws compiles both.
#[test]
pub(super) fn a_capture_compiles_the_fragment_shader_only_where_it_draws() {
    let mut c = Capture::new(&COVERING);
    let calls = c.capture(Topology::TriangleList, 3, 48, false);
    assert_eq!(count(&calls, "compile_shader("), 1, "{calls:?}");
    c.b.begin_pass(&colour_pass(&c.tv, None));
    let calls = c.capture(Topology::TriangleList, 3, 48, true);
    c.b.end_pass();
    assert_eq!(count(&calls, "compile_shader("), 2, "{calls:?}");
}

/// A program writing its `vec4<f32>` attribute at location 0 out to location 0.
const PASSED_ON: &str = "
struct V { @builtin(position) p: vec4<f32>, @location(0) c: vec4<f32> }
@vertex fn vs(@location(0) c: vec4<f32>) -> V { return V(vec4<f32>(0.0, 0.0, 0.5, 1.0), c); }
";

/// [`PASSED_ON`]'s value drawn.
const COLOURED: &str = "
struct V { @builtin(position) p: vec4<f32>, @location(0) c: vec4<f32> }
@vertex fn vs(@location(0) c: vec4<f32>) -> V { return V(vec4<f32>(0.0, 0.0, 0.5, 1.0), c); }
@fragment fn fs(v: V) -> @location(0) vec4<f32> { return v.c; }
";

/// [`PASSED_ON`]'s vertex program alone, which captures draw nothing with.
fn passed_on_program(b: &mut Recorded) -> Program {
    let vs = shader(b, PASSED_ON, "vs", ShaderStage::Vertex);
    b.create_program(&wcontainers_gpu::shader::Program::Render {
        vertex: &vs,
        fragment: None,
    })
    .expect("create_program")
}

/// Captures two points of `program` (made by [`passed_on_program`]) outside a pass, its attribute
/// read from four bytes a vertex as `format`: the capture's answer and the calls it made.
fn passed_on(
    b: &mut Recorded,
    program: &Program,
    format: VertexFormat,
) -> (Result<(), GpuError>, Vec<String>) {
    two_points(b, program, format, |b, call, out| {
        let mut answer = Ok(());
        let calls = calls_of(b, |b| {
            answer = b.capture_vertices(call, &[*out], false);
        });
        (answer, calls)
    })
}

/// What `work` gives of the draw of two points of `program`, its attribute read from four bytes a vertex as `format`,
/// and of a buffer with room for a value of each. All that was made for it is destroyed after it.
fn two_points<T>(
    b: &mut Recorded,
    program: &Program,
    format: VertexFormat,
    work: impl FnOnce(&mut Recorded, &DrawCall<'_, Recorded>, &BufferRange<&Buffer>) -> T,
) -> T {
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    desc.streams[0] = Some(VertexStream {
        stride: 4,
        step: StepMode::Vertex,
    });
    desc.attributes[0] = Some(VertexAttribute {
        location: 0,
        stream: 0,
        offset: 0,
        format,
    });
    let layout = b.create_vertex_layout(&desc).expect("create_vertex_layout");
    let blocks = blocks(b);
    let vertices = buffer(b, &[10, 20, 30, 255, 40, 50, 60, 0], BufferUsage::VERTEX);
    let out = b
        .create_buffer(&BufferDesc {
            size: 32,
            usage: BufferUsage::CAPTURE | BufferUsage::COPY_SRC,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
    let streams = [Some(VertexBinding {
        buffer: &vertices,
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
        program,
        blend: &blocks.0,
        depth_stencil: &blocks.1,
        raster: &blocks.2,
        vertex_layout: &layout,
        bindings: [None; MAX_BINDING_SETS],
        vertex_buffers: &streams,
        index: None,
        topology: Topology::PointList,
        restart: false,
        viewports: &viewports,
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
    };
    let range = BufferRange {
        buffer: &out,
        offset: 0,
        size: 32,
    };
    let given = work(b, &call, &range);
    use wcontainers_gpu::Object;
    for made in [vertices, out] {
        b.destroy(Object::Buffer(made));
    }
    b.destroy(Object::VertexLayout(layout));
    b.destroy(Object::Blend(blocks.0));
    b.destroy(Object::DepthStencil(blocks.1));
    b.destroy(Object::Raster(blocks.2));
    given
}

/// A capture takes up to `Limits::capture_buffers` targets, one for each output (WebGL 2's four
/// separate transform feedback attributes): a program writing four values captured into four
/// targets writes each value into its own, from one point whose attribute is (1, 2, 3, 4).
#[test]
fn a_capture_takes_one_target_for_each_output_up_to_its_limit() {
    const FOUR: &str = "
struct Out {
    @builtin(position) p: vec4<f32>,
    @location(0) a: f32,
    @location(1) b: f32,
    @location(2) c: f32,
    @location(3) d: f32,
}
@vertex fn vs(@location(0) v: vec4<f32>) -> Out {
    return Out(vec4<f32>(0.0, 0.0, 0.0, 1.0), v.x, v.y + 1.0, v.z + 2.0, v.w + 3.0);
}
";
    let mut b = recorded();
    assert_eq!(b.caps().limits.capture_buffers, 4);
    let vs = shader(&mut b, FOUR, "vs", ShaderStage::Vertex);
    let program = b
        .create_program(&wcontainers_gpu::shader::Program::Render {
            vertex: &vs,
            fragment: None,
        })
        .expect("create_program");
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    desc.streams[0] = Some(VertexStream {
        stride: 16,
        step: StepMode::Vertex,
    });
    desc.attributes[0] = Some(VertexAttribute {
        location: 0,
        stream: 0,
        offset: 0,
        format: VertexFormat::Float32x4,
    });
    let layout = b.create_vertex_layout(&desc).expect("create_vertex_layout");
    let blocks = blocks(&mut b);
    let attribute: Vec<u8> = [1.0f32, 2.0, 3.0, 4.0]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    let vertices = buffer(&mut b, &attribute, BufferUsage::VERTEX);
    let outs: Vec<Buffer> = (0..4)
        .map(|_| {
            b.create_buffer(&BufferDesc {
                size: 4,
                usage: BufferUsage::CAPTURE | BufferUsage::COPY_SRC,
                intent: MapIntent::Rarely,
            })
            .expect("create_buffer")
        })
        .collect();
    let streams = [Some(VertexBinding {
        buffer: &vertices,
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
        program: &program,
        blend: &blocks.0,
        depth_stencil: &blocks.1,
        raster: &blocks.2,
        vertex_layout: &layout,
        bindings: [None; MAX_BINDING_SETS],
        vertex_buffers: &streams,
        index: None,
        topology: Topology::PointList,
        restart: false,
        viewports: &viewports,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first: 0,
            count: 1,
            first_instance: 0,
            instances: 1,
        },
    };
    let targets: Vec<_> = outs
        .iter()
        .map(|buffer| wcontainers_gpu::resource::BufferRange {
            buffer,
            offset: 0,
            size: 4,
        })
        .collect();
    assert_eq!(b.capture_vertices(&call, &targets, false), Ok(()));
    let got: Vec<f32> = outs
        .iter()
        .map(|o| {
            let mut word = [0; 4];
            b.read_back_now(
                &ReadSource::Buffer {
                    buffer: o,
                    offset: 0,
                    size: 4,
                },
                &mut word,
            )
            .expect("read_back_now");
            f32::from_le_bytes(word)
        })
        .collect();
    assert_eq!(got, [1.0, 3.0, 5.0, 7.0]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A capture whose program variant for a layout GL ES cannot read as stored (`bgra8unorm`) cannot
/// be made loses the device (`variant`): with GL making no shader (`create_shader` answering 0),
/// the capture answers DeviceLost, begins no transform feedback, and the device is lost by an
/// error. The capture program itself was made by an earlier capture of the same kind from a layout
/// GL reads as stored (`unorm8x4`), which is taken.
#[test]
fn a_capture_whose_variant_cannot_be_made_loses_the_device() {
    let mut b = recorded();
    let p = passed_on_program(&mut b);
    assert_eq!(passed_on(&mut b, &p, VertexFormat::Unorm8x4).0, Ok(()));
    b.gl.no_shaders.set(true);
    let (answer, calls) = passed_on(&mut b, &p, VertexFormat::Bgra8Unorm);
    assert_eq!(answer, Err(GpuError::DeviceLost));
    assert_eq!(count(&calls, "begin_transform_feedback("), 0, "{calls:?}");
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
    let named = "webgl: a program variant for converted vertex formats: ";
    assert!(b.last_log().starts_with(named), "{}", b.last_log());
}

/// A capture whose program variant for a layout GL ES cannot read as stored does not link loses
/// the device: with GL answering every link failed, the capture answers DeviceLost, begins no
/// transform feedback, and the device is lost by an error. The capture program itself was linked
/// by an earlier capture of the same kind from a layout GL reads as stored, which is taken.
#[test]
fn a_capture_whose_variant_does_not_link_loses_the_device() {
    let mut b = recorded();
    let p = passed_on_program(&mut b);
    assert_eq!(passed_on(&mut b, &p, VertexFormat::Unorm8x4).0, Ok(()));
    b.gl.answers.borrow_mut().insert(gles::LINK_STATUS, 0);
    let (answer, calls) = passed_on(&mut b, &p, VertexFormat::Bgra8Unorm);
    assert_eq!(answer, Err(GpuError::DeviceLost));
    assert_eq!(count(&calls, "begin_transform_feedback("), 0, "{calls:?}");
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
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
/// documentation, `CopyWithinTexture`), and slice 1 then holds slice 0's texel. A 3D region's layer
/// is ignored (`TextureRegion::layer`): the regions here name layers 0 and 1.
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
        layer: z,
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

/// Every face of an 8-bit alpha cube written in one write reads back as written: the six faces of
/// a 2 by 2 cube, each texel its face's number and place (`write_texture`'s documentation: each
/// layer `rows_per_layer` rows of `row_pitch` bytes apart), read back whole in face order. GL holds
/// the format widened to RGBA (`format::widened`), and writes a cube face by face.
#[test]
fn every_face_of_an_alpha_cube_written_at_once_reads_back_as_written() {
    let mut b = recorded();
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::A8Unorm,
            width: 2,
            height: 2,
            depth_or_layers: 6,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE,
            cube: true,
            reinterpret: false,
        })
        .expect("create_texture");
    let region = TextureRegion {
        texture: &t,
        mip: 0,
        layer: 0,
        origin: Origin { x: 0, y: 0, z: 0 },
        stencil: false,
    };
    let all = Extent {
        width: 2,
        height: 2,
        depth_or_layers: 6,
    };
    let written: Vec<u8> = (0..6u8)
        .flat_map(|face| (0..4u8).map(move |at| 16 * face + at))
        .collect();
    b.write_texture(&region, all, &written, 2, 2, WriteMode::Ordered);
    let mut got = [0; 24];
    b.read_back_now(
        &ReadSource::Texture {
            region,
            extent: all,
        },
        &mut got,
    )
    .expect("read_back_now");
    assert_eq!(got[..], written[..]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Faces of a block-compressed cube written in one write each reach GL as their own face: an 8 by 8
/// BC1 cube (natively compressed with its S3TC extension, 2 by 2 blocks a face) written at faces 1
/// to 4 at once is four `compressedTexSubImage2D` calls of 8 by 8 texels, at the targets of faces
/// 1, 2, 3 and 4 in turn (GL ES 3.0 section 3.8.3: a cube's faces are the targets
/// `TEXTURE_CUBE_MAP_POSITIVE_X` plus 0 to 5), and the blocks read back as written.
#[test]
fn faces_of_a_compressed_cube_written_at_once_reach_their_own_faces() {
    for level in [0, 2] {
        faces_of_a_level_reach_their_own(level);
    }
}

/// The same of level `level`, of eight texels a side.
fn faces_of_a_level_reach_their_own(level: u32) {
    let mut b = recorded();
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Bc1RgbaUnorm,
            width: 8 << level,
            height: 8 << level,
            depth_or_layers: 6,
            mip_levels: level + 1,
            samples: 1,
            usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE,
            cube: true,
            reinterpret: false,
        })
        .expect("create_texture");
    let region = TextureRegion {
        texture: &t,
        mip: level,
        layer: 1,
        origin: Origin { x: 0, y: 0, z: 0 },
        stencil: false,
    };
    let four = Extent {
        width: 8,
        height: 8,
        depth_or_layers: 4,
    };
    let written: Vec<u8> = (1..=128).collect();
    let calls = calls_of(&mut b, |b| {
        b.write_texture(&region, four, &written, 16, 2, WriteMode::Ordered)
    });
    let targets: Vec<String> = calls
        .iter()
        .filter_map(|c| c.strip_prefix("compressed_tex_sub_image_2d("))
        .map(|args| args.split(", ").take(6).collect::<Vec<_>>().join(", "))
        .collect();
    let faces: Vec<String> = (1..=4)
        .map(|face| {
            format!(
                "{}, {level}, 0, 0, 8, 8",
                gles::TEXTURE_CUBE_MAP_POSITIVE_X + face
            )
        })
        .collect();
    assert_eq!(targets, faces, "{calls:?}");
    let mut got = [0; 128];
    b.read_back_now(
        &ReadSource::Texture {
            region,
            extent: four,
        },
        &mut got,
    )
    .expect("read_back_now");
    assert_eq!(got[..], written[..]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A block of a level smaller than a block reaches past the level's edge, and GL is given only the
/// texels inside it: one BC1 block (4 by 4 texels) written into level 2 of an 8 by 8 texture (2 by 2
/// texels) is one call of 2 by 2 texels at level 2, `compressedTexSubImage2D` with the S3TC
/// extension and `texSubImage2D` of the decoded texels without it (GL ES 3.0 section 3.8.3: a
/// sub-image reaching past its level is an error), the device stays well, and the block reads back
/// as written.
#[test]
fn a_block_past_a_small_levels_edge_reaches_gl_as_the_level() {
    let (_, s3tc, _) = crate::host::compressed(Format::Bc1RgbaUnorm).expect("BC1 is compressed");
    for (off, call) in [
        (&[][..], "compressed_tex_sub_image_2d("),
        (&[s3tc][..], "tex_sub_image_2d("),
    ] {
        let mut b = recorded_with(off, &[]);
        let t = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format: Format::Bc1RgbaUnorm,
                width: 8,
                height: 8,
                depth_or_layers: 1,
                mip_levels: 3,
                samples: 1,
                usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE,
                cube: false,
                reinterpret: false,
            })
            .expect("create_texture");
        let region = TextureRegion {
            texture: &t,
            mip: 2,
            layer: 0,
            origin: Origin { x: 0, y: 0, z: 0 },
            stencil: false,
        };
        let block = Extent {
            width: 4,
            height: 4,
            depth_or_layers: 1,
        };
        let written: Vec<u8> = (1..=8).collect();
        let calls = calls_of(&mut b, |b| {
            b.write_texture(&region, block, &written, 8, 1, WriteMode::Ordered)
        });
        let sizes: Vec<String> = calls
            .iter()
            .filter_map(|c| c.strip_prefix(call))
            .map(|args| args.split(", ").take(6).collect::<Vec<_>>().join(", "))
            .collect();
        assert_eq!(
            sizes,
            [format!("{}, 2, 0, 0, 2, 2", gles::TEXTURE_2D)],
            "{call} {calls:?}"
        );
        assert_eq!(b.status(), DeviceStatus::Ok, "{call}");
        let mut got = [0; 8];
        b.read_back_now(
            &ReadSource::Texture {
                region,
                extent: block,
            },
            &mut got,
        )
        .expect("read_back_now");
        assert_eq!(got[..], written[..], "{call}");
        assert_eq!(b.status(), DeviceStatus::Ok, "{call}");
    }
}

/// A block written at an offset into a level reaches GL only up to the level's edge, measured from
/// the offset: one BC1 block (4 by 4 texels) at texel (4, 4) of level 1 of a 12 by 12 texture (6 by
/// 6 texels) is one call of 2 by 2 texels at (4, 4), `compressedTexSubImage2D` with the S3TC
/// extension and `texSubImage2D` of the decoded texels without it. The decoded texels are the
/// whole block's, so GL reads their rows 4 texels apart (`UNPACK_ROW_LENGTH` 4). The device stays
/// well and the block reads back as written.
#[test]
fn a_block_at_an_offset_past_a_levels_edge_reaches_gl_inside_the_level() {
    let (_, s3tc, _) = crate::host::compressed(Format::Bc1RgbaUnorm).expect("BC1 is compressed");
    for (off, call, row_length) in [
        (&[][..], "compressed_tex_sub_image_2d(", None),
        (&[s3tc][..], "tex_sub_image_2d(", Some(4)),
    ] {
        let mut b = recorded_with(off, &[]);
        let t = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format: Format::Bc1RgbaUnorm,
                width: 12,
                height: 12,
                depth_or_layers: 1,
                mip_levels: 2,
                samples: 1,
                usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE,
                cube: false,
                reinterpret: false,
            })
            .expect("create_texture");
        let region = TextureRegion {
            texture: &t,
            mip: 1,
            layer: 0,
            origin: Origin { x: 4, y: 4, z: 0 },
            stencil: false,
        };
        let block = Extent {
            width: 4,
            height: 4,
            depth_or_layers: 1,
        };
        let written: Vec<u8> = (1..=8).collect();
        let calls = calls_of(&mut b, |b| {
            b.write_texture(&region, block, &written, 8, 1, WriteMode::Ordered)
        });
        let at = calls
            .iter()
            .position(|c| c.starts_with(call))
            .unwrap_or_else(|| panic!("{call} {calls:?}"));
        let sizes: Vec<String> = calls
            .iter()
            .filter_map(|c| c.strip_prefix(call))
            .map(|args| args.split(", ").take(6).collect::<Vec<_>>().join(", "))
            .collect();
        assert_eq!(
            sizes,
            [format!("{}, 1, 4, 4, 2, 2", gles::TEXTURE_2D)],
            "{call} {calls:?}"
        );
        let set_length = format!("pixel_storei({}, ", gles::UNPACK_ROW_LENGTH);
        let length = calls[..at]
            .iter()
            .rev()
            .find_map(|c| c.strip_prefix(&set_length))
            .map(|v| v.trim_end_matches(')').to_owned());
        if let Some(row_length) = row_length {
            assert_eq!(length, Some(format!("{row_length}")), "{call} {calls:?}");
        }
        assert_eq!(b.status(), DeviceStatus::Ok, "{call}");
        let mut got = [0; 8];
        b.read_back_now(
            &ReadSource::Texture {
                region,
                extent: block,
            },
            &mut got,
        )
        .expect("read_back_now");
        assert_eq!(got[..], written[..], "{call}");
        assert_eq!(b.status(), DeviceStatus::Ok, "{call}");
    }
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

/// The attachment points each `invalidate_framebuffer` call of beginning and of ending `pass`
/// discards, and how many `bind_framebuffer` calls ending it makes.
fn pass_calls(
    b: &mut Recorded,
    pass: &PassDesc<'_, Recorded>,
) -> (Vec<String>, Vec<String>, usize) {
    let begun = calls_of(b, |b| b.begin_pass(pass));
    let ended = calls_of(b, |b| b.end_pass());
    let discards = |calls: &[String]| -> Vec<String> {
        let prefix = format!("invalidate_framebuffer({}, ", gles::DRAW_FRAMEBUFFER);
        calls
            .iter()
            .filter(|c| c.starts_with("invalidate_framebuffer("))
            .map(|c| {
                c.strip_prefix(&prefix)
                    .and_then(|points| points.strip_suffix(')'))
                    .unwrap_or_else(|| panic!("a discard of the draw framebuffer: {c}"))
                    .to_owned()
            })
            .collect()
    };
    (
        discards(&begun),
        discards(&ended),
        count(&ended, "bind_framebuffer("),
    )
}

/// A pass discards (`invalidateFramebuffer`) a target it neither loads nor keeps only where that
/// target is the whole of its GL texture's level: a target it keeps is never discarded when the
/// pass ends; a layer of a 2D array is never discarded (ANGLE on Direct3D 11 then loses the other
/// layers), nor a target whose format lacks channels the back end holds (BGRX's alpha), which a
/// discard would lose. A pass that resolves nothing binds no framebuffer when it ends.
#[test]
fn a_pass_discards_only_whole_targets_it_does_not_keep() {
    let mut b = recorded();
    let colour = format!("[{}]", gles::COLOR_ATTACHMENT0);
    let both = format!("[{}, {}]", gles::DEPTH_ATTACHMENT, gles::STENCIL_ATTACHMENT);
    let (none, once) = (Vec::<String>::new(), |points: &str| vec![points.to_owned()]);
    for (format, layers, keep, want) in [
        (Format::Rgba8Unorm, 1, true, (none.clone(), none.clone(), 0)),
        (
            Format::Rgba8Unorm,
            1,
            false,
            (once(&colour), once(&colour), 0),
        ),
        (
            Format::Rgba8Unorm,
            2,
            false,
            (none.clone(), none.clone(), 0),
        ),
        (
            Format::Bgrx8Unorm,
            1,
            false,
            (none.clone(), none.clone(), 0),
        ),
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
    for (layers, want) in [
        (1, (once(&both), once(&both), 0)),
        (2, (none.clone(), none, 0)),
    ] {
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
    // Of two targets of one pass each is discarded alone, whichever it is.
    let (_a, av) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    let (_c, cv) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    for kept in [0, 1] {
        let mut pass = colour_pass(&av, None);
        for (n, view) in [&av, &cv].into_iter().enumerate() {
            let (load, store) = match n == kept {
                true => (LoadOp::Clear([0; 4]), StoreOp::Store),
                false => (LoadOp::DontCare, StoreOp::Discard),
            };
            pass.colors[n] = Some(ColorAttachment {
                view,
                depth_slice: 0,
                resolve: None,
                load,
                store,
            });
        }
        let discarded = [format!("[{}]", gles::COLOR_ATTACHMENT0 + 1 - kept as u32)].to_vec();
        let got = pass_calls(&mut b, &pass);
        assert_eq!(got, (discarded.clone(), discarded, 0), "{kept} kept");
    }
    // A pass without attachments discards the one it has of its own.
    let nothing = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: Some(EmptyPass {
            width: 2,
            height: 1,
            samples: 1,
        }),
        occlusion: None,
    };
    let got = pass_calls(&mut b, &nothing);
    assert_eq!(got, (once(&colour), once(&colour), 0));
    // Of the two aspects each is discarded alone, where it alone is not loaded or not kept.
    let (_t, v) = layer_target(&mut b, Format::Depth24PlusStencil8, 1);
    let alone = |point: u32| vec![format!("[{point}]")];
    let [depth, stencil] = [gles::DEPTH_ATTACHMENT, gles::STENCIL_ATTACHMENT].map(alone);
    let (load, store) = (LoadOp::DontCare, StoreOp::Discard);
    let mut pass = depth_pass(&v, Some(LoadOp::DontCare), Some(LoadOp::Load));
    if let Some(DepthAttachment {
        stencil: Some(ops), ..
    }) = &mut pass.depth
    {
        ops.store = store;
    }
    let got = pass_calls(&mut b, &pass);
    assert_eq!(got, (depth.clone(), stencil.clone(), 0));
    let mut pass = depth_pass(&v, Some(LoadOp::Load), Some(load));
    if let Some(DepthAttachment {
        depth: Some(ops), ..
    }) = &mut pass.depth
    {
        ops.store = store;
    }
    let got = pass_calls(&mut b, &pass);
    assert_eq!(got, (stencil, depth, 0));
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A timestamp set and a mirror-once sampler are refused as absent exactly where the caps lack
/// their feature (`GpuError::Absent`), and made where they have it.
#[test]
fn timestamps_and_mirror_once_are_refused_only_without_their_features() {
    let sampler = SamplerDesc {
        min: Filter::Nearest,
        mag: Filter::Nearest,
        mip: Filter::Nearest,
        address: [AddressMode::MirrorOnce; 3],
        lod_range: [0, 0],
        anisotropy: 1,
        compare: None,
        border: BorderColor::TransparentBlack,
    };
    for feature in [Features::TIMESTAMPS, Features::MIRROR_ONCE] {
        for has in [true, false] {
            let mut b = recorded();
            assert!(b.caps().features.contains(feature), "{feature:?}");
            if !has {
                b.caps.features -= feature;
            }
            let made = if feature == Features::TIMESTAMPS {
                b.create_query_set(QueryKind::Timestamp, 1).map(|_| ())
            } else {
                b.create_sampler(&sampler).map(|_| ())
            };
            let want = if has {
                Ok(())
            } else {
                Err(GpuError::Absent(feature))
            };
            assert_eq!(made, want, "{feature:?}, with it {has}");
        }
    }
    // A timestamp written into a set made while the feature was there, and the disjoint flag,
    // are refused as absent once it is gone, and answered while it is there.
    for has in [true, false] {
        let mut b = recorded();
        let set = b.create_query_set(QueryKind::Timestamp, 1).unwrap();
        if !has {
            b.caps.features -= Features::TIMESTAMPS;
        }
        let want = if has {
            Ok(())
        } else {
            Err(GpuError::Absent(Features::TIMESTAMPS))
        };
        assert_eq!(b.write_timestamp(&set, 0), want, "write, with it {has}");
        assert_eq!(
            b.timestamps_disjoint().map(|_| ()),
            want,
            "disjoint, with it {has}"
        );
    }
}

/// A pass clears an integer target to the integers its clear value's words hold (`LoadOp::Clear`:
/// the bits of the target's channel type): an `rgba8uint` target cleared to 1, 2, 3, 200 and an
/// `rgba8sint` one to -1, -2, 3, 100 read back as those bytes, and the device stays well. Each is
/// cleared by the call of its channel type, `clearBufferuiv` or `clearBufferiv`, never
/// `clearBufferfv`, which WebGL 2 refuses with INVALID_OPERATION for an integer buffer (its rule
/// that a `clearBuffer` call's type match the draw buffer's); Mesa takes either.
#[test]
fn a_pass_clears_integer_targets_to_their_integers() {
    let mut b = recorded();
    for (format, value, want, call) in [
        (
            Format::Rgba8Uint,
            [1u32, 2, 3, 200],
            [1u8, 2, 3, 200],
            "clear_bufferuiv(",
        ),
        (
            Format::Rgba8Sint,
            [-1i32 as u32, -2i32 as u32, 3, 100],
            [0xff, 0xfe, 3, 100],
            "clear_bufferiv(",
        ),
    ] {
        let (t, v) = layer_target(&mut b, format, 1);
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
            load: LoadOp::Clear(value),
            store: StoreOp::Store,
        });
        let calls = calls_of(&mut b, |b| b.begin_pass(&pass));
        b.end_pass();
        assert_eq!(count(&calls, call), 1, "{format:?}: {calls:?}");
        assert_eq!(count(&calls, "clear_bufferfv("), 0, "{format:?}: {calls:?}");
        assert_eq!(texel(&mut b, &t, 0, false, 4), want, "{format:?}");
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

/// A draw writes only the colour targets its fragment stage has an output for: WebGL refuses one
/// that leaves the mask of another open. Of two RGBA8 targets drawn into with one block, a program
/// without a fragment stage closes both masks, one with an output for the second opens that one, and
/// one with an output for the first swaps the two. A pass into one target closes and opens every mask
/// together, though its other slots have no target.
#[test]
fn a_draw_masks_the_targets_its_program_has_no_output_for() {
    const SECOND: &str =
        "@fragment fn fs() -> @location(1) vec4<f32> { return vec4<f32>(1.0, 0.0, 0.0, 1.0); }";
    const FIRST: &str =
        "@fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(1.0, 0.0, 0.0, 1.0); }";
    let mut b = recorded();
    let (_a, a) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    let (_c, c) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    let mut both = colour_pass(&a, None);
    both.colors[1] = Some(ColorAttachment {
        view: &c,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Load,
        store: StoreOp::Store,
    });
    let vs = shader(&mut b, crate::kept::POSITIONS, "vs", ShaderStage::Vertex);
    let second = shader(&mut b, SECOND, "fs", ShaderStage::Fragment);
    let first = shader(&mut b, FIRST, "fs", ShaderStage::Fragment);
    let programs = [None, Some(&second), Some(&first)].map(|fragment| {
        b.create_program(&wcontainers_gpu::shader::Program::Render {
            vertex: &vs,
            fragment,
        })
        .expect("create_program")
    });
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let masks = |b: &mut Recorded, program: &_| -> Vec<String> {
        let calls = calls_of(b, |b| {
            crate::kept::draw(
                b,
                &crate::kept::Draw {
                    program,
                    blocks: &blocks,
                    layout: &layout,
                    vertices: &vertices,
                    set: None,
                    size: 2,
                },
            );
        });
        calls
            .into_iter()
            .filter(|c| c.starts_with("color_mask"))
            .collect()
    };
    let one = |i: usize, on: bool| format!("color_maski_oes({i}, {on}, {on}, {on}, {on})");
    let [none, second, first] = &programs;
    b.begin_pass(&both);
    assert_eq!(
        masks(&mut b, none),
        ["color_mask(false, false, false, false)"]
    );
    assert_eq!(masks(&mut b, second), [one(1, true)]);
    let swapped: Vec<_> = (0..8).map(|i| one(i, i != 1)).collect();
    assert_eq!(masks(&mut b, first), swapped);
    b.end_pass();
    b.begin_pass(&colour_pass(&a, None));
    assert_eq!(
        masks(&mut b, none),
        ["color_mask(false, false, false, false)"]
    );
    assert_eq!(masks(&mut b, first), ["color_mask(true, true, true, true)"]);
    b.end_pass();
    // With its only target in slot 1 a program with an output there leaves every mask open.
    let mut apart = colour_pass(&a, None);
    apart.colors.swap(0, 1);
    b.begin_pass(&apart);
    assert!(masks(&mut b, second).is_empty());
    b.end_pass();
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Without OES_draw_buffers_indexed, a program with an output for one of two targets loses the
/// device with the reason, and is drawn with a block that writes neither.
#[test]
fn a_target_without_an_output_needs_independent_masks() {
    for (writes, lost) in [(ColorWrites::all(), true), (ColorWrites::empty(), false)] {
        let mut b = recorded_with(&["OES_draw_buffers_indexed"], &[]);
        let (_a, a) = layer_target(&mut b, Format::Rgba8Unorm, 1);
        let (_c, c) = layer_target(&mut b, Format::Rgba8Unorm, 1);
        let mut pass = colour_pass(&a, None);
        pass.colors[1] = Some(ColorAttachment {
            view: &c,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Load,
            store: StoreOp::Store,
        });
        let vs = shader(&mut b, crate::kept::POSITIONS, "vs", ShaderStage::Vertex);
        let red = shader(&mut b, crate::kept::POSITIONS, "red", ShaderStage::Fragment);
        let p = program(&mut b, &vs, &red);
        let (_, depth_stencil, raster) = blocks(&mut b);
        let target = RenderTargetBlend {
            blend: None,
            writes,
        };
        let blend = b
            .create_blend(&BlendDesc {
                same_for_all: true,
                targets: [target; 8],
                alpha_to_coverage: false,
                logic_op: None,
            })
            .expect("create_blend");
        let layout = positions(&mut b, 8);
        let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
        b.begin_pass(&pass);
        let calls = calls_of(&mut b, |b| {
            crate::kept::draw(
                b,
                &crate::kept::Draw {
                    program: &p,
                    blocks: &(blend, depth_stencil, raster),
                    layout: &layout,
                    vertices: &vertices,
                    set: None,
                    size: 2,
                },
            );
        });
        b.end_pass();
        assert_eq!(draw_modes(&calls).len(), usize::from(!lost), "{writes:?}");
        if lost {
            assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
            assert_eq!(
                b.last_log(),
                "webgl: not built yet: a program without an output for each colour target without \
                 OES_draw_buffers_indexed"
            );
        } else {
            assert_eq!(b.status(), DeviceStatus::Ok);
        }
    }
}

/// Without OES_draw_buffers_indexed, a blend whose targets are alike once the channels they lack
/// are masked is set for the whole context (`create_blend` asks for the extension only where they
/// differ): a draw into two BGRX targets makes no indexed call (`..i_oes`), and draws both red,
/// read back as BGRX's bytes (0, 0, 255, 255).
#[test]
fn targets_blended_alike_take_no_indexed_call() {
    const TWO: &str = "
struct Out { @location(0) a: vec4<f32>, @location(1) b: vec4<f32> }
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> Out {
    return Out(vec4<f32>(1.0, 0.0, 0.0, 1.0), vec4<f32>(1.0, 0.0, 0.0, 1.0));
}
";
    let mut b = recorded_with(&["OES_draw_buffers_indexed"], &[]);
    assert!(!b.caps().features.contains(Features::INDEPENDENT_BLEND));
    let (ta, a) = layer_target(&mut b, Format::Bgrx8Unorm, 1);
    let (tc, c) = layer_target(&mut b, Format::Bgrx8Unorm, 1);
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
    let vs = shader(&mut b, TWO, "vs", ShaderStage::Vertex);
    let fs = shader(&mut b, TWO, "fs", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &fs);
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let calls = calls_of(&mut b, |b| {
        b.begin_pass(&pass);
        crate::kept::draw(
            b,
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
    });
    let indexed: Vec<_> = calls.iter().filter(|c| c.contains("i_oes(")).collect();
    assert!(indexed.is_empty(), "{indexed:?}");
    for t in [&ta, &tc] {
        assert_eq!(texel(&mut b, t, 0, false, 4), [0, 0, 255, 255]);
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A program whose shaders GL cannot compile loses the device at its first draw, by an error, and
/// nothing is drawn; `last_log` holds GL's own logs (`shader::finish`): the program's link log, then
/// each shader's compile log followed by its source, vertex first. The logs are read here from the
/// context itself. GL is made to fail every compile (`calls::Recorded::failing_sources`).
#[test]
fn a_program_gl_cannot_build_loses_the_device_with_gls_logs() {
    let mut b = recorded();
    b.gl.failing_sources.set(true);
    let vs = shader(&mut b, CAPTURED, "vs", ShaderStage::Vertex);
    let fs = shader(&mut b, CAPTURED, "fs", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &fs);
    b.gl.failing_sources.set(false);
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let (_t, tv) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    let calls = calls_of(&mut b, |b| {
        b.begin_pass(&colour_pass(&tv, None));
        crate::kept::draw(
            b,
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
    });
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
    assert!(draw_modes(&calls).is_empty(), "{calls:?}");
    let named = |call: &str| -> Vec<u32> {
        calls
            .iter()
            .filter_map(|c| c.strip_prefix(call)?.strip_suffix(')'))
            .map(|id| id.parse().expect("a name"))
            .collect()
    };
    let (programs, shaders) = (
        named("get_program_info_log("),
        named("get_shader_info_log("),
    );
    assert_eq!((programs.len(), shaders.len()), (1, 2), "{calls:?}");
    let gl = &b.gl.inner;
    let program_log = crate::kept::info_log(gl, programs[0], true);
    let [vertex_log, fragment_log] =
        [shaders[0], shaders[1]].map(|s| crate::kept::info_log(gl, s, false));
    for log in [&program_log, &vertex_log, &fragment_log] {
        assert!(!log.is_empty());
    }
    assert!(vertex_log.contains("a planted failure"), "{vertex_log}");
    let last = b.last_log();
    assert!(
        last.starts_with(&format!("{program_log}{vertex_log}")),
        "{last}"
    );
    let after_vertex = &last[program_log.len() + vertex_log.len()..];
    let fragment_at = after_vertex.find(&fragment_log).expect("the fragment log");
    assert!(
        after_vertex[..fragment_at].contains("void main()"),
        "{last}"
    );
    assert!(
        after_vertex[fragment_at + fragment_log.len()..].contains("void main()"),
        "{last}"
    );
}

/// What the back end reports of its context: every extension the context names
/// (`context_extensions`, sorted), read here from the context itself; the WebGL extensions it uses
/// (`extensions`), without one a test turns off; and the frame report (`FRAME_REPORT`, the frames
/// presented, then each slow path taken as `name=count`, in the slow paths' order). A new device
/// has taken no slow path and has no warning for the host: its probes' own routes are not counted.
#[test]
fn the_back_end_reports_its_context_extensions_and_frames() {
    use wcontainers_gpu::slow::SlowPath;
    use wcontainers_opengl_es::OpenGlEs;
    let b = recorded();
    let gl = &b.gl.inner;
    let mut count = [0];
    gl.get_integerv(gles::NUM_EXTENSIONS, &mut count);
    let mut named: Vec<String> = (0..u32::try_from(count[0]).expect("a count"))
        .map(|i| {
            String::from_utf8(gl.get_stringi(gles::EXTENSIONS, i).expect("a name"))
                .expect("a name of text")
        })
        .collect();
    named.sort();
    assert!(named.contains(&"GL_OES_draw_buffers_indexed".to_owned()));
    assert_eq!(b.context_extensions(), named);
    assert!(b.extensions().any(|e| e == "OES_draw_buffers_indexed"));
    let mut without = recorded_with(&["OES_draw_buffers_indexed"], &[]);
    assert!(
        !without
            .extensions()
            .any(|e| e == "OES_draw_buffers_indexed")
    );
    assert_eq!(without.take_slow_path_warnings(), []);
    assert_eq!(without.frame_report(), format!("{}0", crate::FRAME_REPORT));
    without.record_slow_path(SlowPath::LoopConverted);
    without.record_slow_path(SlowPath::FanConverted);
    without.record_slow_path(SlowPath::LoopConverted);
    assert_eq!(
        without.frame_report(),
        format!("{}0 FanConverted=1 LoopConverted=2", crate::FRAME_REPORT)
    );
}

/// An error GL records loses the device at the next wait for the GPU, for the error's reason: GL's
/// out of memory as out of memory, a lost context as a reset, any other error as an error of the
/// back end's (`LossReason`), each named in `last_log` by its number. Without one the device stays.
#[test]
fn an_error_gl_records_loses_the_device_for_its_reason() {
    for (error, status) in [
        (
            gles::OUT_OF_MEMORY,
            DeviceStatus::Lost(LossReason::OutOfMemory),
        ),
        (gles::CONTEXT_LOST, DeviceStatus::Lost(LossReason::Reset)),
        (
            gles::INVALID_OPERATION,
            DeviceStatus::Lost(LossReason::Error),
        ),
        (gles::NO_ERROR, DeviceStatus::Ok),
    ] {
        let mut b = recorded();
        b.gl.errors.borrow_mut().push(error);
        let fence = b.submit();
        b.wait_fence(&fence);
        assert_eq!(b.status(), status, "{error:#x}");
        if status != DeviceStatus::Ok {
            assert_eq!(b.last_log(), format!("GL error {error:#x}"));
        }
    }
}

/// The adapter is named by GL's renderer string (`AdapterInfo::name`: WebGL's unmasked renderer),
/// read here from the context itself: Mesa's llvmpipe, which draws on the CPU, so the adapter is
/// software.
#[test]
fn the_adapter_is_named_by_gls_renderer() {
    use wcontainers_opengl_es::OpenGlEs;
    let b = recorded();
    let renderer =
        b.gl.inner
            .get_string(gles::RENDERER)
            .map(|text| String::from_utf8_lossy(&text).into_owned())
            .expect("GL names its renderer");
    assert!(renderer.starts_with("llvmpipe"), "{renderer}");
    assert_eq!(b.renderer(), renderer);
    assert_eq!(b.caps().adapter.name, renderer);
    assert!(b.caps().adapter.software);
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

/// A read back of one byte of a buffer, at an odd offset, gives that byte: the interface sets no
/// smallest size or alignment for a buffer's read back.
#[test]
fn a_one_byte_read_back_of_a_buffer_gives_that_byte() {
    let mut b = recorded();
    let source = buffer(&mut b, &[9, 8, 7, 6], BufferUsage::COPY_SRC);
    let rb = b
        .read_back(&ReadSource::Buffer {
            buffer: &source,
            offset: 1,
            size: 1,
        })
        .expect("read_back");
    b.wait_read(&rb);
    let mut got = [0; 1];
    b.finish_read(rb, &mut got);
    assert_eq!(got, [8]);
}

/// Waiting for query results GL never reports available ends once the device is lost: the read back
/// is pending while GL says so, after the work is done, and the wait returns with the device lost,
/// rather than spin for ever.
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
    let fence = b.submit();
    b.wait_fence(&fence);
    b.gl.answers
        .borrow_mut()
        .insert(gles::QUERY_RESULT_AVAILABLE, 0);
    assert_eq!(
        b.read_state(&rb),
        ReadState::Pending,
        "GL says not available"
    );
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
    range: DrawRange<'a, Recorded>,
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
    let far = f32(v / 1000u + i / 1000u);
    let q = vec4<f32>(p + vec2<f32>(o + far, 0.0), 0.5, 1.0);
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
            format: VertexFormat::Float32x1,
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
    let out =
        n.b.create_buffer(&BufferDesc {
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

/// A device of the system's EGL library whose context records its calls, leaving the WebGL
/// extensions `off` unused, its context answering `answers` (GL name, value) from its making on.
fn recorded_with(off: &[&str], answers: &[(u32, i32)]) -> Recorded {
    let library = crate::platform::library(None).expect("the system's EGL library");
    let (gl, held) =
        crate::platform::context::<_, wcontainers_opengl_es_direct::OpenGlEsContext>(library)
            .expect("an OpenGL ES 3.0 context");
    let gl = calls::Recorded::new(gl);
    gl.answers.borrow_mut().extend(answers.iter().copied());
    let mut b = Gl::new(gl, crate::UNUSABLE_UNIFORM_BLOCKS, off);
    b.held = Some(held);
    b.gl.redundant.borrow_mut().clear();
    b
}

/// Timestamps are reported only where the GPU writes them: a context with the timer query
/// extension whose timestamps have zero bits reports no TIMESTAMPS, and one whose have bits does.
#[test]
fn timestamps_of_no_bits_are_not_reported() {
    let none = recorded_with(&[], &[(gles::QUERY_COUNTER_BITS_EXT, 0)]);
    assert!(none.extensions.contains("EXT_disjoint_timer_query_webgl2"));
    assert!(!none.caps.features.contains(Features::TIMESTAMPS));
    let some = recorded_with(&[], &[]);
    assert!(some.caps.features.contains(Features::TIMESTAMPS));
}

/// A program's first draw waits for its link (`PipelineMiss`) where the context cannot say without
/// waiting whether the link is done (no KHR_parallel_shader_compile), or says it is not done yet;
/// it does not wait where the context says it is done.
#[test]
fn a_first_draw_waits_for_a_link_only_where_it_may_not_be_done() {
    use crate::kept::{Draw, POSITIONS, draw};
    use wcontainers_gpu::slow::SlowPath;
    for (off, not_done, misses) in [
        (&["KHR_parallel_shader_compile"][..], false, 1),
        (&[][..], true, 1),
        (&[][..], false, 0),
    ] {
        let mut b = recorded_with(off, &[]);
        let (_t, tv) = layer_target(&mut b, Format::Rgba8Unorm, 1);
        let vs = shader(&mut b, POSITIONS, "vs", ShaderStage::Vertex);
        let red = shader(&mut b, POSITIONS, "red", ShaderStage::Fragment);
        let p = program(&mut b, &vs, &red);
        let blocks = blocks(&mut b);
        let layout = positions(&mut b, 8);
        let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
        let miss = SlowPath::PipelineMiss as usize;
        let before = b.slow_paths().counts[miss];
        if not_done {
            b.gl.answers
                .borrow_mut()
                .insert(gles::COMPLETION_STATUS_KHR, 0);
        }
        b.begin_pass(&colour_pass(&tv, None));
        draw(
            &mut b,
            &Draw {
                program: &p,
                blocks: &blocks,
                layout: &layout,
                vertices: &vertices,
                set: None,
                size: 2,
            },
        );
        b.end_pass();
        b.gl.answers.borrow_mut().clear();
        assert_eq!(
            b.slow_paths().counts[miss] - before,
            misses,
            "{off:?}, not done {not_done}"
        );
    }
}

/// A program reading a depth texture plainly and a stencil texture.
const ASPECTS: &str = "
@group(0) @binding(32) var d: texture_depth_2d;
@group(0) @binding(33) var s: texture_2d<u32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    let depth = textureLoad(d, vec2<i32>(0, 0), 0);
    let stencil = f32(textureLoad(s, vec2<i32>(0, 0), 0).x) / 255.0;
    return vec4<f32>(depth, stencil, 0.0, 1.0);
}
";

/// Without WEBGL_stencil_texturing (the system's EGL library has none) no texture is ever put in
/// stencil mode: a draw sampling a depth view and a stencil view of a `depth24plus-stencil8`
/// texture (depth 0.5, stencil 0x5a) reads the stencil through its `r8uint` copy, and a read back
/// of the stencil counts it by draws. A second draw with the same bindings binds no texture and no
/// framebuffer again. The draws read depth 0.5 (127 or 128 of 255) and stencil 0x5a.
#[test]
fn without_stencil_texturing_no_texture_is_put_in_stencil_mode() {
    use crate::kept::{Draw, draw};
    let mut b = recorded();
    assert!(!b.extensions.contains("WEBGL_stencil_texturing"));
    let ds = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Depth24PlusStencil8,
            width: 1,
            height: 1,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::RENDER | TextureUsage::SAMPLE | TextureUsage::COPY_SRC,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let aspect = |b: &mut Recorded, stencil| {
        b.create_view(
            &ds,
            &TextureViewDesc {
                format: Format::Depth24PlusStencil8,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil,
            },
        )
        .expect("create_view")
    };
    let (depth_view, stencil_view) = (aspect(&mut b, false), aspect(&mut b, true));
    let clear = PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view: &depth_view,
            depth: Some(AspectOps {
                load: LoadOp::Clear(0.5f32.to_bits()),
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: Some(AspectOps {
                load: LoadOp::Clear(0x5a),
                store: StoreOp::Store,
                read_only: false,
            }),
        }),
        empty: None,
        occlusion: None,
    };
    let mut all = calls_of(&mut b, |b| {
        b.begin_pass(&clear);
        b.end_pass();
    });
    let set = b
        .create_binding_set(&[
            BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&depth_view),
            },
            BindingEntry {
                binding: 33,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&stencil_view),
            },
        ])
        .expect("create_binding_set");
    let vs = shader(&mut b, ASPECTS, "vs", ShaderStage::Vertex);
    let fs = shader(&mut b, ASPECTS, "fs", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &fs);
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let (target, tv) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    let d = Draw {
        program: &p,
        blocks: &blocks,
        layout: &layout,
        vertices: &vertices,
        set: Some(&set),
        size: 2,
    };
    b.begin_pass(&colour_pass(&tv, None));
    all.extend(calls_of(&mut b, |b| draw(b, &d)));
    let again = calls_of(&mut b, |b| draw(b, &d));
    b.end_pass();
    assert_eq!(count(&again, "bind_texture("), 0, "{again:?}");
    assert_eq!(count(&again, "bind_framebuffer("), 0, "{again:?}");
    all.extend(again);
    let drawn = texel(&mut b, &target, 0, false, 4);
    assert!(drawn[0] == 127 || drawn[0] == 128, "{drawn:?}");
    assert_eq!(drawn[1], 0x5a, "{drawn:?}");
    let read = calls_of(&mut b, |b| {
        assert_eq!(texel(b, &ds, 0, true, 1), [0x5a]);
    });
    // The bits are added up from nought.
    let nought = format!("clear_bufferfv({}, 0", gles::COLOR);
    assert_eq!(count(&read, &nought), 1, "{read:?}");
    all.extend(read);
    let stencil_mode = format!(
        ", {}, {})",
        gles::DEPTH_STENCIL_TEXTURE_MODE,
        gles::STENCIL_INDEX
    );
    let switched: Vec<&String> = all
        .iter()
        .filter(|c| c.starts_with("tex_parameteri(") && c.ends_with(&stencil_mode))
        .collect();
    assert_eq!(switched, Vec::<&String>::new());
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A device that samples every 24-bit depth word as its own (no colliding words) reads 24-bit depth back without the pass deciding colliding words: it builds
/// no program for that pass.
#[test]
fn a_depth_read_without_colliding_words_builds_no_equal_pass() {
    let mut b = recorded();
    // The system's EGL library samples one word as another's float; a device that samples every
    // word as its own has none.
    assert_eq!(b.depth24_colliding, [0xff_fffe]);
    b.depth24_colliding.clear();
    let (depth, dv) = layer_target(&mut b, Format::Depth24Plus, 1);
    let pass = PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view: &dv,
            depth: Some(AspectOps {
                load: LoadOp::Clear(0.25f32.to_bits()),
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: None,
        }),
        empty: None,
        occlusion: None,
    };
    b.begin_pass(&pass);
    b.end_pass();
    let got = texel(&mut b, &depth, 0, false, 4);
    let word = u32::from_le_bytes([got[0], got[1], got[2], got[3]]);
    assert!(word.abs_diff(0x40_0000) <= 1, "{word:#x}");
    assert!(b.equal_pass.is_none());
}

/// A 1 by 1 (or one block) texture of `format` that copies read and write, holding `bytes`.
fn holding(b: &mut Recorded, format: Format, bytes: &[u8]) -> Texture {
    holding_blocks(b, format, bytes, (1, 1))
}

/// A texture of `format` `blocks` blocks wide and high that copies read and write, holding `bytes`
/// (tightly packed rows of blocks).
fn holding_blocks(b: &mut Recorded, format: Format, bytes: &[u8], blocks: (u32, u32)) -> Texture {
    let (bw, bh, size) = FORMAT_FACTS[format as usize].block;
    let (w, h) = (bw * blocks.0, bh * blocks.1);
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width: w,
            height: h,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    if !bytes.is_empty() {
        b.write_texture(
            &whole(&t),
            Extent {
                width: w,
                height: h,
                depth_or_layers: 1,
            },
            bytes,
            size * blocks.0,
            blocks.1,
            WriteMode::Ordered,
        );
    }
    t
}

fn whole(t: &Texture) -> TextureRegion<'_, Recorded> {
    TextureRegion {
        texture: t,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    }
}

/// Copies a region of `from` three blocks wide and two high into a texture of `to` of as many
/// blocks, block k (in row order) `bytes` with its first byte changed by 2k, and reads it back,
/// checking each block holds its bytes: the bytes of the first block (`bytes`), the calls the copy
/// made and the slow paths it took, as (path, times). `len` is a block's bytes in `to`.
fn copied(
    b: &mut Recorded,
    from: Format,
    to: Format,
    bytes: &[u8],
    len: usize,
) -> (
    Vec<u8>,
    Vec<String>,
    Vec<(wcontainers_gpu::slow::SlowPath, u64)>,
) {
    use wcontainers_gpu::slow::{SLOW_PATHS, SlowPath};
    const BLOCKS: (u32, u32) = (3, 2);
    let pattern: Vec<u8> = (0..BLOCKS.0 * BLOCKS.1)
        .flat_map(|k| {
            let mut block = bytes.to_vec();
            block[0] ^= 2 * k as u8;
            block
        })
        .collect();
    let src = holding_blocks(b, from, &pattern, BLOCKS);
    let dst = holding_blocks(b, to, &[], BLOCKS);
    let (w, h, _) = FORMAT_FACTS[from as usize].block;
    let extent = Extent {
        width: w * BLOCKS.0,
        height: h * BLOCKS.1,
        depth_or_layers: 1,
    };
    let before = b.slow_paths().counts;
    let calls = calls_of(b, |b| b.copy_texture(&whole(&src), &whole(&dst), extent));
    let after = b.slow_paths().counts;
    let taken: Vec<(SlowPath, u64)> = SLOW_PATHS
        .iter()
        .filter(|p| after[**p as usize] != before[**p as usize])
        .map(|p| (*p, after[*p as usize] - before[*p as usize]))
        .collect();
    let (tw, th, _) = FORMAT_FACTS[to as usize].block;
    let mut got = vec![0; len * (BLOCKS.0 * BLOCKS.1) as usize];
    b.read_back_now(
        &ReadSource::Texture {
            region: whole(&dst),
            extent: Extent {
                width: tw * BLOCKS.0,
                height: th * BLOCKS.1,
                depth_or_layers: 1,
            },
        },
        &mut got,
    )
    .expect("read_back_now");
    assert_eq!(got, pattern, "{from:?} into {to:?}");
    got.truncate(len);
    (got, calls, taken)
}

/// Copies between formats of one typeless group or of equal formats take the route
/// `copy_texture`'s documentation and the back end's give each, and keep every byte:
/// - equal formats GL copies natively (`rgba8unorm`) take no slow path and no buffer;
/// - a float into another format of its group keeps its bits (a NaN with a payload): one
///   `readPixels` reads as stored (`rgba32float` into `rgba32uint`) through a pixel buffer, never
///   a draw, which may not keep a float's bits; one it reads wider (`r32float` into `r32uint`)
///   by a draw that writes the bits it fetched, as integers;
/// - a colour format into a depth one (`r32float` into `depth32float`) is a draw writing depth;
/// - a 16-bit packed format GL reads but does not report as a target (`bgra4unorm`) is copied
///   natively, as `readPixels` reads it, through no buffer;
/// - a format GL renders but does not read (`rg11b10ufloat`) is copied natively too;
/// - formats the back end keeps on the host (signed normalised, `rgb32*`, block-compressed, a
///   compressed format and an uncompressed one of its block's size) are copied through that copy.
#[test]
fn copies_take_their_routes_and_keep_their_bytes() {
    use wcontainers_gpu::slow::SlowPath;
    let mut b = recorded();
    let (got, calls, taken) = copied(
        &mut b,
        Format::Rgba8Unorm,
        Format::Rgba8Unorm,
        &[1, 2, 3, 4],
        4,
    );
    assert_eq!(got, [1, 2, 3, 4]);
    assert_eq!(taken, []);
    assert_eq!(count(&calls, "read_pixels("), 0, "{calls:?}");
    let nan = 0x7fc0_0001u32.to_le_bytes();
    let (got, calls, taken) = copied(&mut b, Format::R32Float, Format::R32Uint, &nan, 4);
    assert_eq!(got, nan);
    assert_eq!(taken, [(SlowPath::CopyThroughBuffer, 1)]);
    assert_eq!(draw_modes(&calls), [gles::TRIANGLES], "{calls:?}");
    let nans: Vec<u8> = (1..=4u32)
        .flat_map(|k| (0x7fc0_0000 | k).to_le_bytes())
        .collect();
    let (got, calls, taken) = copied(&mut b, Format::Rgba32Float, Format::Rgba32Uint, &nans, 16);
    assert_eq!(got, nans);
    assert_eq!(taken, [(SlowPath::CopyThroughBuffer, 1)]);
    assert_eq!(draw_modes(&calls), [], "{calls:?}");
    assert_eq!(count(&calls, "read_pixels("), 1, "{calls:?}");
    let half = 0.5f32.to_le_bytes();
    let (got, _, taken) = copied(&mut b, Format::R32Float, Format::Depth32Float, &half, 4);
    assert_eq!(got, half);
    assert_eq!(taken, [(SlowPath::DepthWrittenByDraw, 1)]);
    let rgb: Vec<u8> = (1..=12).collect();
    let (got, _, _) = copied(&mut b, Format::Rgb32Float, Format::Rgb32Float, &rgb, 12);
    assert_eq!(got, rgb);
    let (got, calls, taken) = copied(
        &mut b,
        Format::Bgra4Unorm,
        Format::Bgra4Unorm,
        &[0x12, 0x34],
        2,
    );
    assert_eq!(got, [0x12, 0x34]);
    assert_eq!(taken, []);
    assert_eq!(count(&calls, "read_pixels("), 0, "{calls:?}");
    let one = 0x781e_03c0u32.to_le_bytes();
    let (got, calls, taken) = copied(&mut b, Format::Rg11b10Float, Format::Rg11b10Float, &one, 4);
    assert_eq!(got, one);
    assert_eq!(taken, []);
    assert_eq!(count(&calls, "copy_tex_sub_image_2d("), 1, "{calls:?}");
    let (got, _, _) = copied(
        &mut b,
        Format::Rgba8Snorm,
        Format::Rgba8Snorm,
        &[0x81, 0x7f, 0x01, 0xff],
        4,
    );
    assert_eq!(got, [0x81, 0x7f, 0x01, 0xff]);
    let block: Vec<u8> = (1..=8).collect();
    let (got, _, _) = copied(
        &mut b,
        Format::Bc1RgbaUnorm,
        Format::Bc1RgbaUnorm,
        &block,
        8,
    );
    assert_eq!(got, block);
    let words: Vec<u8> = (1..=16).collect();
    let (got, _, _) = copied(&mut b, Format::Rgba32Uint, Format::Bc7RgbaUnorm, &words, 16);
    assert_eq!(got, words);
    let (got, _, _) = copied(&mut b, Format::Rgb32Uint, Format::Rgb32Sint, &rgb, 12);
    assert_eq!(got, rgb);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A float copied into a format of its group that the back end cannot draw into is copied through
/// the host (read back, as it keeps no host copy: `HostCopyReadBack`), keeping its bits.
#[test]
fn a_float_copied_into_a_format_not_drawn_into_goes_through_the_host() {
    use wcontainers_gpu::slow::SlowPath;
    let mut b = recorded();
    b.caps.formats.uses[Format::R32Uint as usize] -= FormatUse::RENDER;
    let nan = 0x7fc0_0001u32.to_le_bytes();
    let (got, _, taken) = copied(&mut b, Format::R32Float, Format::R32Uint, &nan, 4);
    assert_eq!(got, nan);
    assert_eq!(taken, [(SlowPath::HostCopyReadBack, 1)]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// The system's EGL library blits floats keeping every bit, as the probe made at creation finds.
#[test]
fn the_probe_finds_the_system_librarys_float_blits_keep_their_bits() {
    assert!(recorded().float_blits);
}

/// A copy from a depth format into a colour one of its group is a draw; where the back end cannot
/// draw into the colour format it is not built, and the device is lost with that said, rather than
/// copied another way.
#[test]
fn a_depth_copy_into_a_colour_format_not_drawn_into_is_not_built() {
    let mut b = recorded();
    b.caps.formats.uses[Format::R32Float as usize] -= FormatUse::RENDER;
    let src = holding(&mut b, Format::Depth32Float, &0.5f32.to_le_bytes());
    let dst = holding(&mut b, Format::R32Float, &[]);
    let one = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 1,
    };
    assert_eq!(b.status(), DeviceStatus::Ok);
    b.copy_texture(&whole(&src), &whole(&dst), one);
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
    assert_eq!(
        b.last_log,
        "webgl: not built yet: a copy drawn between these formats"
    );
}

/// A block-compressed texture is GL's compressed format only where the context has its
/// extension and the texture is not 3D (GL ES compresses 2D arrays, as `TEXTURE_2D_ARRAY` of
/// `compressedTexImage3D`, but no 3D texture); otherwise it is stored decoded (`BlockDecoded`).
#[test]
fn compressed_textures_are_decoded_without_their_extension_or_in_3d() {
    use wcontainers_gpu::slow::SlowPath;
    let (_, s3tc, _) = crate::host::compressed(Format::Bc1RgbaUnorm).expect("BC1 is compressed");
    let decoded = |off: &[&str], dimension, layers| {
        let mut b = recorded_with(off, &[]);
        let before = b.slow_paths().counts[SlowPath::BlockDecoded as usize];
        b.create_texture(&TextureDesc {
            dimension,
            format: Format::Bc1RgbaUnorm,
            width: 4,
            height: 4,
            depth_or_layers: layers,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_DST | TextureUsage::SAMPLE,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
        assert_eq!(b.extensions.contains(s3tc), off.is_empty());
        b.slow_paths().counts[SlowPath::BlockDecoded as usize] - before
    };
    assert_eq!(decoded(&[], TextureDimension::D2, 1), 0, "2D with {s3tc}");
    assert_eq!(
        decoded(&[], TextureDimension::D2, 2),
        0,
        "2D array with {s3tc}"
    );
    assert_eq!(decoded(&[], TextureDimension::D3, 2), 1, "3D with {s3tc}");
    assert_eq!(
        decoded(&[s3tc], TextureDimension::D2, 1),
        1,
        "2D without {s3tc}"
    );
}

/// A BC6H block, which holds no alpha, decodes to half floats whose alpha is one: a block of zeros, signed and not, to black.
#[test]
fn half_float_blocks_decode_with_an_alpha_of_one() {
    for format in [Format::Bc6hRgbUfloat, Format::Bc6hRgbFloat] {
        let texels = crate::host::decode(format, &[0; 16], 1);
        let black = [0u16, 0, 0, half::f16::ONE.to_bits()];
        let want: Vec<u8> = black.iter().flat_map(|h| h.to_le_bytes()).collect();
        assert_eq!(texels, want.repeat(16), "{format:?}");
    }
}

/// No copy program reads 24-bit depth, which has no colour format of its group.
#[test]
fn no_copy_program_reads_24_bit_depth() {
    let from = |format| crate::convert::program(format, Format::R32Uint, "2D");
    assert_eq!(from(Format::Depth24Plus), None);
    assert!(from(Format::Depth32Float).is_some());
}

/// WebGL 2 binds a buffer as indices only if it is used as nothing else, so a buffer used as both
/// indices and anything else (but copies and reads back) is two GL buffers (`IndexBufferTwin`); a
/// buffer of indices alone, with or without copies, or of vertices alone, is one.
#[test]
fn only_buffers_of_indices_and_more_are_twins() {
    use wcontainers_gpu::slow::SlowPath;
    let mut b = recorded();
    let copies = BufferUsage::COPY_SRC | BufferUsage::COPY_DST | BufferUsage::READ_BACK;
    for (usage, twins) in [
        (BufferUsage::INDEX, 0),
        (BufferUsage::INDEX | copies, 0),
        (BufferUsage::VERTEX, 0),
        (BufferUsage::INDEX | BufferUsage::VERTEX, 1),
        (BufferUsage::INDEX | BufferUsage::UNIFORM, 1),
    ] {
        let twin = SlowPath::IndexBufferTwin as usize;
        let before = b.slow_paths().counts[twin];
        b.create_buffer(&BufferDesc {
            size: 16,
            usage,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
        assert_eq!(b.slow_paths().counts[twin] - before, twins, "{usage:?}");
    }
}

/// A copy from a buffer of indices alone into a twin reaches only the twin's index GL buffer
/// (WebGL copies between buffers of one type), so a draw from the twin's vertices first brings its
/// data GL buffer up to date (`IndexTwinReadBack`, once) and draws what was copied: a triangle
/// copied over positions off the target covers the target's texel in red.
#[test]
fn a_draw_from_a_twin_reads_the_vertices_copied_into_its_indices() {
    use wcontainers_gpu::slow::SlowPath;
    let mut b = recorded();
    let (target, tv) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    let vs = shader(&mut b, crate::kept::POSITIONS, "vs", ShaderStage::Vertex);
    let red = shader(&mut b, crate::kept::POSITIONS, "red", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &red);
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let off = floats(&[5.0; 6]);
    let twin = buffer(&mut b, &off, BufferUsage::INDEX | BufferUsage::VERTEX);
    let covering = floats(&COVERING);
    let indices = buffer(
        &mut b,
        &covering,
        BufferUsage::INDEX | BufferUsage::COPY_SRC,
    );
    b.copy_buffer(&indices, 0, &twin, 0, covering.len() as u64);
    let refreshed = SlowPath::IndexTwinReadBack as usize;
    let before = b.slow_paths().counts[refreshed];
    b.begin_pass(&colour_pass(&tv, None));
    crate::kept::draw(
        &mut b,
        &crate::kept::Draw {
            program: &p,
            blocks: &blocks,
            layout: &layout,
            vertices: &twin,
            set: None,
            size: 2,
        },
    );
    b.end_pass();
    assert_eq!(b.slow_paths().counts[refreshed] - before, 1);
    assert_eq!(texel(&mut b, &target, 0, false, 4), [255, 0, 0, 255]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A draw without indices waits for none: one that names as its indices a twin whose index GL buffer lies behind its data
/// one leaves it behind, and the indexed draw after it brings it up to date and draws the indices copied.
#[test]
fn a_draw_without_indices_brings_none_up_to_date() {
    use wcontainers_gpu::slow::SlowPath;
    let mut c = Capture::new(&[-9.0, -9.0, -1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    let words = |w: [u32; 3]| w.map(u32::to_le_bytes).concat();
    let twin = BufferUsage::INDEX | BufferUsage::VERTEX;
    let twin = buffer(&mut c.b, &words([0; 3]), twin);
    let vertices = BufferUsage::VERTEX | BufferUsage::COPY_SRC;
    let copied = buffer(&mut c.b, &words([1, 2, 3]), vertices);
    c.b.copy_buffer(&copied, 0, &twin, 0, 12);
    let Capture {
        b,
        program,
        blocks,
        layout,
        vertices,
        target,
        tv,
        ..
    } = &mut c;
    let streams = [Some(VertexBinding {
        buffer: &*vertices,
        offset: 0,
    })];
    let direct = DrawRange::Vertices {
        first: 1,
        count: 3,
        first_instance: 0,
        instances: 1,
    };
    let indexed = DrawRange::Indexed {
        first: 0,
        count: 3,
        base_vertex: 0,
        first_instance: 0,
        instances: 1,
    };
    let refreshed = SlowPath::IndexTwinReadBack as usize;
    for (range, reads) in [(direct, 0), (indexed, 1)] {
        let before = b.slow_paths().counts[refreshed];
        b.begin_pass(&colour_pass(tv, None));
        b.draw(&DrawCall {
            index: Some(IndexBinding {
                buffer: &twin,
                offset: 0,
                format: IndexFormat::U32,
            }),
            ..call(
                program,
                blocks,
                layout,
                &streams,
                Topology::TriangleList,
                range,
            )
        });
        b.end_pass();
        assert_eq!(b.slow_paths().counts[refreshed] - before, reads);
        assert_eq!(texel(b, target, 0, false, 4), [255, 0, 0, 255], "{reads}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Texels copied into a buffer of vertices and indices reach its indices up to the last one written, where the buffer ends:
/// before the pitch of that row and the rows of that layer do. Two layers of two rows of three texels, a row 256 bytes
/// after the one before and a layer three rows after; the buffer is then copied into one of indices alone.
#[test]
fn texels_copied_into_a_twin_reach_its_indices_to_the_buffers_end() {
    const ROW: u32 = 256;
    const LAYER: u32 = 3;
    let mut b = recorded();
    let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 3,
            height: 2,
            depth_or_layers: 2,
            mip_levels: 1,
            samples: 1,
            usage,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let extent = Extent {
        width: 3,
        height: 2,
        depth_or_layers: 2,
    };
    let texels: Vec<u8> = (1..=48).collect();
    b.write_texture(
        &region_at(&t, 0, 0),
        extent,
        &texels,
        12,
        2,
        WriteMode::Ordered,
    );
    let starts = [0, ROW, LAYER * ROW, (LAYER + 1) * ROW].map(|at| at as usize);
    let mut want = vec![0xee; starts[3] + 12];
    let both = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let twin = buffer(
        &mut b,
        &want,
        both | BufferUsage::INDEX | BufferUsage::VERTEX,
    );
    let indices = buffer(&mut b, &want, both | BufferUsage::INDEX);
    b.copy_texture_to_buffer(
        &region_at(&t, 0, 0),
        &CopyBufferTexture {
            buffer: &twin,
            offset: 0,
            row_pitch: ROW,
            rows_per_layer: LAYER,
        },
        extent,
    );
    for (start, row) in starts.into_iter().zip(texels.chunks(12)) {
        want[start..start + 12].copy_from_slice(row);
    }
    for (what, from) in [("the indices", &indices), ("the twin", &twin)] {
        b.copy_buffer(&twin, 0, &indices, 0, want.len() as u64);
        let mut got = vec![0; want.len()];
        let source = ReadSource::Buffer {
            buffer: from,
            offset: 0,
            size: want.len() as u64,
        };
        b.read_back_now(&source, &mut got).expect("read_back_now");
        assert_eq!(got, want, "{what}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A copy of no texel into a buffer of vertices and indices leaves both their GL buffers as they are, neither behind the
/// other.
#[test]
fn a_copy_of_no_texel_into_a_twin_leaves_both_its_buffers() {
    let mut b = recorded();
    let both = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let t = texture(&mut b, Format::Rgba8Unorm, 2, 1, 1, both);
    let twin = buffer(
        &mut b,
        &[0xee; 600],
        BufferUsage::COPY_DST | BufferUsage::INDEX | BufferUsage::VERTEX,
    );
    let into = CopyBufferTexture {
        buffer: &twin,
        offset: 0,
        row_pitch: 256,
        rows_per_layer: 1,
    };
    for (width, height, depth_or_layers) in [(0, 1, 1), (2, 0, 1), (2, 1, 0)] {
        let none = Extent {
            width,
            height,
            depth_or_layers,
        };
        let made = calls_of(&mut b, |b| {
            b.copy_texture_to_buffer(&region_at(&t, 0, 0), &into, none);
        });
        assert_eq!(made, Vec::<String>::new());
        assert_eq!(b.stale_buffers, 0);
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A read back of indices stages them through GL's one index binding: a draw recorded before the read is done still
/// draws from its own indices, as the draw before the read did.
#[test]
fn a_draw_beside_a_read_back_of_its_indices_draws_from_them() {
    let mut c = Capture::new(&COVERING);
    // The second three, all the one corner, cover nothing.
    let indices: Vec<u8> = [0u32, 1, 2, 0, 0, 0]
        .iter()
        .flat_map(|i| i.to_le_bytes())
        .collect();
    let usage = BufferUsage::INDEX | BufferUsage::COPY_SRC;
    let index = buffer(&mut c.b, &indices, usage);
    let mut reads = Vec::new();
    for round in 0..2 {
        c.clear();
        let Capture {
            b,
            program,
            blocks,
            layout,
            vertices,
            tv,
            ..
        } = &mut c;
        let streams = [Some(VertexBinding {
            buffer: &*vertices,
            offset: 0,
        })];
        let range = DrawRange::Indexed {
            first: 0,
            count: 3,
            base_vertex: 0,
            first_instance: 0,
            instances: 1,
        };
        let drawn = DrawCall {
            index: Some(IndexBinding {
                buffer: &index,
                offset: 0,
                format: IndexFormat::U32,
            }),
            ..call(
                program,
                blocks,
                layout,
                &streams,
                Topology::TriangleList,
                range,
            )
        };
        let mut pass = colour_pass(tv, None);
        if let Some(a) = &mut pass.colors[0] {
            a.load = LoadOp::Load;
        }
        b.begin_pass(&pass);
        b.draw(&drawn);
        b.end_pass();
        assert_eq!(c.picture(), [255, 0, 0, 255], "round {round}");
        let source = ReadSource::Buffer {
            buffer: &index,
            offset: 12,
            size: 12,
        };
        reads.push(c.b.read_back(&source).expect("read_back"));
        assert_eq!(c.b.status(), DeviceStatus::Ok);
    }
}

/// Without EXT_color_buffer_float no 32-bit or small float is a target, and none is read back: a
/// copy of an `r32float` or `rg11b10ufloat` texture into itself is then neither blitted nor copied
/// by GL from a framebuffer it cannot complete, but not built, and the device is lost saying so.
#[test]
fn floats_that_are_no_targets_are_not_copied() {
    for (format, bytes, why) in [
        (
            Format::R32Float,
            0x7fc0_0001u32,
            "webgl: not built yet: copies into textures kept on the host from formats GL cannot \
             read back",
        ),
        (
            Format::Rg11b10Float,
            0x781e_03c0,
            "webgl: not built yet: copies of these formats",
        ),
    ] {
        let mut b = recorded_with(&["EXT_color_buffer_float"], &[]);
        let src = holding(&mut b, format, &bytes.to_le_bytes());
        let dst = holding(&mut b, format, &[]);
        let one = Extent {
            width: 1,
            height: 1,
            depth_or_layers: 1,
        };
        assert_eq!(b.status(), DeviceStatus::Ok);
        b.copy_texture(&whole(&src), &whole(&dst), one);
        assert_eq!(
            b.status(),
            DeviceStatus::Lost(LossReason::Error),
            "{format:?}"
        );
        assert_eq!(b.last_log, why, "{format:?}");
    }
}

/// A signed normalised texture drawn since its host copy (a pass cleared it to 1, -1, 0 and 1: no
/// smallest value) is copied on the GPU; into a format of its group the back end cannot draw into,
/// through the host instead, keeping the bytes the clear stored (127, -127, 0, 127).
#[test]
fn a_drawn_signed_normalised_texture_copied_into_a_format_not_drawn_into_goes_through_the_host() {
    let mut b = recorded();
    let (src, sv) = layer_target(&mut b, Format::Rgba8Snorm, 1);
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &sv,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear([1.0f32, -1.0, 0.0, 1.0].map(f32::to_bits)),
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
    b.end_pass();
    b.caps.formats.uses[Format::Rgba8Unorm as usize] -= FormatUse::RENDER;
    let dst = holding(&mut b, Format::Rgba8Unorm, &[]);
    let one = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 1,
    };
    b.copy_texture(&whole(&src), &whole(&dst), one);
    let mut got = [0; 4];
    b.read_back_now(
        &ReadSource::Texture {
            region: whole(&dst),
            extent: one,
        },
        &mut got,
    )
    .expect("read_back_now");
    assert_eq!(got, [0x7f, 0x81, 0x00, 0x7f]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A shader or program made twice from the same text is one GL object, deleted when its last
/// handle is destroyed and not before: destroying the first handles of a vertex shader and of a
/// program deletes nothing in GL; destroying the second deletes the shader once and the program;
/// the same shader made after that is compiled anew.
#[test]
fn a_shader_or_program_made_twice_is_deleted_with_its_last_handle() {
    use crate::kept::POSITIONS;
    let mut b = recorded();
    let vs = shader(&mut b, POSITIONS, "vs", ShaderStage::Vertex);
    let vs_again = shader(&mut b, POSITIONS, "vs", ShaderStage::Vertex);
    let red = shader(&mut b, POSITIONS, "red", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &red);
    let p_again = program(&mut b, &vs_again, &red);
    let first = calls_of(&mut b, |b| {
        b.destroy(wcontainers_gpu::Object::Program(p));
        b.destroy(wcontainers_gpu::Object::Shader(vs));
    });
    assert_eq!(count(&first, "delete_program("), 0, "{first:?}");
    assert_eq!(count(&first, "delete_shader("), 0, "{first:?}");
    let last = calls_of(&mut b, |b| {
        b.destroy(wcontainers_gpu::Object::Program(p_again));
        b.destroy(wcontainers_gpu::Object::Shader(vs_again));
    });
    assert!(count(&last, "delete_program(") >= 1, "{last:?}");
    assert_eq!(count(&last, "delete_shader("), 1, "{last:?}");
    let again = calls_of(&mut b, |b| {
        shader(b, POSITIONS, "vs", ShaderStage::Vertex);
    });
    assert_eq!(
        count(&again, &format!("create_shader({})", gles::VERTEX_SHADER)),
        1,
        "{again:?}"
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Destroying a texture deletes the framebuffers that draw into it and only those: after a pass
/// into each of two 1 by 1 targets, destroying the first (its view, then it) deletes one
/// framebuffer, and a pass into the second again makes none, binding the one it had.
#[test]
fn destroying_a_texture_deletes_only_the_framebuffers_drawing_into_it() {
    let mut b = recorded();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let first = texture(&mut b, Format::Rgba8Unorm, 1, 1, 1, usage);
    let first_view = view(&mut b, &first, Format::Rgba8Unorm, (0, 1));
    let second = texture(&mut b, Format::Rgba8Unorm, 1, 1, 1, usage);
    let second_view = view(&mut b, &second, Format::Rgba8Unorm, (0, 1));
    for v in [&first_view, &second_view] {
        b.begin_pass(&colour_pass(v, None));
        b.end_pass();
    }
    let gone = calls_of(&mut b, |b| {
        b.destroy(wcontainers_gpu::Object::TextureView(first_view));
        b.destroy(wcontainers_gpu::Object::Texture(first));
    });
    assert_eq!(count(&gone, "delete_framebuffers("), 1, "{gone:?}");
    let next = calls_of(&mut b, |b| {
        b.begin_pass(&colour_pass(&second_view, None));
        b.end_pass();
    });
    assert_eq!(count(&next, "gen_framebuffers("), 0, "{next:?}");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A pass into a new target after the target drawn last was destroyed draws into the new one, even
/// where GL gives its framebuffer the name the destroyed one had (GL ES 3.0 section 4.4.1: deleting
/// the bound framebuffer binds 0, and the name is free again): two 1 by 1 targets drawn into in
/// turn, the second destroyed, then a pass into a third clears it to (0, 0, 0, 1).
#[test]
fn a_pass_after_the_last_target_is_destroyed_draws_into_its_own_target() {
    let mut b = recorded();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let first = texture(&mut b, Format::Rgba8Unorm, 1, 1, 1, usage);
    let first_view = view(&mut b, &first, Format::Rgba8Unorm, (0, 1));
    let second = texture(&mut b, Format::Rgba8Unorm, 1, 1, 1, usage);
    let second_view = view(&mut b, &second, Format::Rgba8Unorm, (0, 1));
    for v in [&first_view, &second_view] {
        b.begin_pass(&colour_pass(v, None));
        b.end_pass();
    }
    b.destroy(wcontainers_gpu::Object::TextureView(second_view));
    b.destroy(wcontainers_gpu::Object::Texture(second));
    let third = texture(&mut b, Format::Rgba8Unorm, 1, 1, 1, usage);
    let third_view = view(&mut b, &third, Format::Rgba8Unorm, (0, 1));
    b.begin_pass(&colour_pass(&third_view, None));
    b.end_pass();
    assert_eq!(texel(&mut b, &third, 0, false, 4), [0, 0, 0, 255]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// The GL parameters each sampler made sets, as `(name, value)` in order: from the calls
/// `sampler_parameteri` and `sampler_parameterf`, the sampler's own name left out.
fn sampler_parameters(calls: &[String]) -> Vec<(u32, String)> {
    calls
        .iter()
        .filter_map(|c| {
            c.strip_prefix("sampler_parameteri(")
                .or_else(|| c.strip_prefix("sampler_parameterf("))
        })
        .map(|args| {
            let parts: Vec<&str> = args.trim_end_matches(')').split(", ").collect();
            (parts[1].parse().expect("a GL name"), parts[2].to_owned())
        })
        .collect()
}

/// A sampler's GL parameters are what its description names (GL ES 3.0 section 3.8.7, table
/// 3.17): the minifying filter is GL's of the texel filter and the filter between levels
/// (`NEAREST_MIPMAP_NEAREST`, `LINEAR_MIPMAP_NEAREST`, `NEAREST_MIPMAP_LINEAR`,
/// `LINEAR_MIPMAP_LINEAR`), the magnifying one GL's of the same name, each axis's wrap GL's of its
/// addressing (`REPEAT`, `MIRRORED_REPEAT`, `CLAMP_TO_EDGE`, and EXT_texture_mirror_clamp_to_edge's
/// `MIRROR_CLAMP_TO_EDGE_EXT` for mirroring once), the levels of detail as given, a comparison as
/// `COMPARE_REF_TO_TEXTURE` with GL's function of the same meaning, and an anisotropy above 1 as
/// EXT_texture_filter_anisotropic's maximum. An anisotropy above the device's limit is refused.
#[test]
fn a_samplers_gl_parameters_are_what_its_description_names() {
    use gles::*;
    let mut b = recorded();
    let limit = b.caps().limits.max_anisotropy;
    assert!(limit > 1, "the context filters anisotropically");
    let desc = |min, mag, mip, address, compare, anisotropy| SamplerDesc {
        min,
        mag,
        mip,
        address,
        lod_range: [0f32.to_bits(), 8f32.to_bits()],
        anisotropy,
        compare,
        border: BorderColor::TransparentBlack,
    };
    use AddressMode::{Clamp, Mirror, MirrorOnce, Repeat};
    use Filter::{Linear as L, Nearest as N};
    let i = |v: u32| format!("{v}");
    let cases = [
        (
            desc(L, N, N, [Repeat, Mirror, Clamp], None, 1),
            vec![
                (TEXTURE_MIN_FILTER, i(LINEAR_MIPMAP_NEAREST)),
                (TEXTURE_MAG_FILTER, i(NEAREST)),
                (TEXTURE_WRAP_S, i(REPEAT)),
                (TEXTURE_WRAP_T, i(MIRRORED_REPEAT)),
                (TEXTURE_WRAP_R, i(CLAMP_TO_EDGE)),
                (TEXTURE_MIN_LOD, "0.0".to_owned()),
                (TEXTURE_MAX_LOD, "8.0".to_owned()),
            ],
        ),
        (
            desc(
                N,
                L,
                L,
                [MirrorOnce, Clamp, Repeat],
                Some(CompareFn::Greater),
                limit,
            ),
            vec![
                (TEXTURE_MIN_FILTER, i(NEAREST_MIPMAP_LINEAR)),
                (TEXTURE_MAG_FILTER, i(LINEAR)),
                (TEXTURE_WRAP_S, i(MIRROR_CLAMP_TO_EDGE_EXT)),
                (TEXTURE_WRAP_T, i(CLAMP_TO_EDGE)),
                (TEXTURE_WRAP_R, i(REPEAT)),
                (TEXTURE_MIN_LOD, "0.0".to_owned()),
                (TEXTURE_MAX_LOD, "8.0".to_owned()),
                (TEXTURE_COMPARE_MODE, i(COMPARE_REF_TO_TEXTURE)),
                (TEXTURE_COMPARE_FUNC, i(GREATER)),
                (
                    TEXTURE_MAX_ANISOTROPY_EXT,
                    format!("{:?}", f32::from(limit)),
                ),
            ],
        ),
        (
            desc(L, L, L, [Mirror, Repeat, MirrorOnce], None, 2),
            vec![
                (TEXTURE_MIN_FILTER, i(LINEAR_MIPMAP_LINEAR)),
                (TEXTURE_MAG_FILTER, i(LINEAR)),
                (TEXTURE_WRAP_S, i(MIRRORED_REPEAT)),
                (TEXTURE_WRAP_T, i(REPEAT)),
                (TEXTURE_WRAP_R, i(MIRROR_CLAMP_TO_EDGE_EXT)),
                (TEXTURE_MIN_LOD, "0.0".to_owned()),
                (TEXTURE_MAX_LOD, "8.0".to_owned()),
                (TEXTURE_MAX_ANISOTROPY_EXT, "2.0".to_owned()),
            ],
        ),
        (
            desc(
                N,
                N,
                N,
                [Clamp, Clamp, Mirror],
                Some(CompareFn::LessEqual),
                1,
            ),
            vec![
                (TEXTURE_MIN_FILTER, i(NEAREST_MIPMAP_NEAREST)),
                (TEXTURE_MAG_FILTER, i(NEAREST)),
                (TEXTURE_WRAP_S, i(CLAMP_TO_EDGE)),
                (TEXTURE_WRAP_T, i(CLAMP_TO_EDGE)),
                (TEXTURE_WRAP_R, i(MIRRORED_REPEAT)),
                (TEXTURE_MIN_LOD, "0.0".to_owned()),
                (TEXTURE_MAX_LOD, "8.0".to_owned()),
                (TEXTURE_COMPARE_MODE, i(COMPARE_REF_TO_TEXTURE)),
                (TEXTURE_COMPARE_FUNC, i(LEQUAL)),
            ],
        ),
    ];
    for (d, want) in cases {
        let calls = calls_of(&mut b, |b| {
            b.create_sampler(&d).expect("create_sampler");
        });
        let want: Vec<(u32, String)> = want;
        assert_eq!(sampler_parameters(&calls), want, "{d:?}");
    }
    let past = desc(L, L, L, [Repeat; 3], None, limit + 1);
    assert_eq!(
        b.create_sampler(&past).map(|_| ()),
        Err(GpuError::Invalid("a sampler's anisotropy past the limit"))
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A buffer's intent reaches GL as its usage hint (GL ES 3.0 section 2.9.2): written rarely is
/// `STATIC_DRAW`, often `DYNAMIC_DRAW`; a vertex buffer is one GL buffer on `ARRAY_BUFFER`, an
/// index buffer one on `ELEMENT_ARRAY_BUFFER`, and one that is both gets one of each, each of the
/// buffer's 64 bytes and with its hint.
#[test]
fn a_buffers_intent_reaches_gl_as_its_usage_hint() {
    let mut b = recorded();
    for (intent, hint) in [
        (MapIntent::Rarely, gles::STATIC_DRAW),
        (MapIntent::Often, gles::DYNAMIC_DRAW),
    ] {
        for (usage, targets) in [
            (BufferUsage::VERTEX, vec![gles::ARRAY_BUFFER]),
            (BufferUsage::INDEX, vec![gles::ELEMENT_ARRAY_BUFFER]),
            (
                BufferUsage::VERTEX | BufferUsage::INDEX,
                vec![gles::ARRAY_BUFFER, gles::ELEMENT_ARRAY_BUFFER],
            ),
        ] {
            let calls = calls_of(&mut b, |b| {
                b.create_buffer(&BufferDesc {
                    size: 64,
                    usage,
                    intent,
                })
                .expect("create_buffer");
            });
            let made: Vec<&String> = calls
                .iter()
                .filter(|c| c.starts_with("buffer_data("))
                .collect();
            let want: Vec<String> = targets
                .iter()
                .map(|t| format!("buffer_data({t}, 64, {hint})"))
                .collect();
            assert_eq!(
                made,
                want.iter().collect::<Vec<_>>(),
                "{intent:?} {usage:?}"
            );
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A texture is GL storage of its own view's target, all its levels at once, and GL samples no
/// level past its last (GL ES 3.0 sections 3.8.4 and 3.8.7): an 8 by 8 `rgba8unorm` texture of
/// 3 levels is `texStorage2D` of `TEXTURE_2D` alone, `texStorage3D` of `TEXTURE_2D_ARRAY` with 4
/// layers, `texStorage2D` of `TEXTURE_CUBE_MAP` with 6 faces as a cube, and `texStorage3D` of
/// `TEXTURE_3D` 4 deep, each of 3 levels in `RGBA8`, with `TEXTURE_MAX_LEVEL` 2. A cube array,
/// which WebGL 2 lacks, is refused.
#[test]
fn a_texture_is_gl_storage_of_its_own_targets_levels() {
    let mut b = recorded();
    let desc = |dimension, cube, layers| TextureDesc {
        dimension,
        format: Format::Rgba8Unorm,
        width: 8,
        height: 8,
        depth_or_layers: layers,
        mip_levels: 3,
        samples: 1,
        usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
        cube,
        reinterpret: false,
    };
    let (d2, d3) = (TextureDimension::D2, TextureDimension::D3);
    let rgba8 = gles::RGBA8;
    for (made, target, storage) in [
        (
            desc(d2, false, 1),
            gles::TEXTURE_2D,
            format!("tex_storage_2d({}, 3, {rgba8}, 8, 8)", gles::TEXTURE_2D),
        ),
        (
            desc(d2, false, 4),
            gles::TEXTURE_2D_ARRAY,
            format!(
                "tex_storage_3d({}, 3, {rgba8}, 8, 8, 4)",
                gles::TEXTURE_2D_ARRAY
            ),
        ),
        (
            desc(d2, true, 6),
            gles::TEXTURE_CUBE_MAP,
            format!(
                "tex_storage_2d({}, 3, {rgba8}, 8, 8)",
                gles::TEXTURE_CUBE_MAP
            ),
        ),
        (
            desc(d3, false, 4),
            gles::TEXTURE_3D,
            format!("tex_storage_3d({}, 3, {rgba8}, 8, 8, 4)", gles::TEXTURE_3D),
        ),
    ] {
        let calls = calls_of(&mut b, |b| {
            b.create_texture(&made).expect("create_texture");
        });
        let stored: Vec<&String> = calls
            .iter()
            .filter(|c| c.starts_with("tex_storage_"))
            .collect();
        assert_eq!(stored, [&storage], "{made:?}");
        let max_level = format!("tex_parameteri({target}, {}, 2)", gles::TEXTURE_MAX_LEVEL);
        assert_eq!(count(&calls, &max_level), 1, "{made:?} {calls:?}");
    }
    assert_eq!(
        b.create_texture(&desc(d2, true, 12)).map(|_| ()),
        Err(GpuError::Invalid("webgl: WebGL 2 has no cube arrays"))
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A texture's storage leaves GL's level range at all its levels (`TEXTURE_BASE_LEVEL` 0 and the
/// `TEXTURE_MAX_LEVEL` its making sets), which is the range `generateMipmap` fills every level of
/// a texture from (GL ES 3.0 section 3.8.10): generating every level of a new 4 by 4 `rgba8unorm`
/// texture of 3 levels is one `generateMipmap` and sets no level range again.
#[test]
fn generating_every_level_of_a_new_texture_sets_no_level_range() {
    let mut b = recorded();
    let desc = TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::Rgba8Unorm,
        width: 4,
        height: 4,
        depth_or_layers: 1,
        mip_levels: 3,
        samples: 1,
        usage: TextureUsage::SAMPLE | TextureUsage::RENDER | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    };
    let t = b.create_texture(&desc).expect("create_texture");
    let calls = calls_of(&mut b, |b| {
        b.generate_mips(&t, &desc, Format::Rgba8Unorm, 0..3, 0..1)
            .expect("generate_mips");
    });
    let generated = format!("generate_mipmap({})", gles::TEXTURE_2D);
    assert_eq!(count(&calls, &generated), 1, "{calls:?}");
    assert_eq!(count(&calls, "tex_parameteri("), 0, "{calls:?}");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A read back stages a buffer's bytes in a GL buffer of the source's WebGL type, which its first
/// target gives (WebGL 2.0 section 5.1), since WebGL copies only between buffers of one type: an
/// index buffer's on `ELEMENT_ARRAY_BUFFER`; a vertex buffer's, and texels, on a target of the other
/// data type (any but `ELEMENT_ARRAY_BUFFER`), the copy writing where the staging buffer was made;
/// and each gives back the bytes it read.
#[test]
fn a_read_back_stages_in_a_gl_buffer_of_its_sources_webgl_type() {
    let mut b = recorded();
    let bytes = [9u8, 8, 7, 6, 5, 4, 3, 2];
    for (usage, element) in [(BufferUsage::INDEX, true), (BufferUsage::VERTEX, false)] {
        let source = buffer(&mut b, &bytes, usage | BufferUsage::COPY_SRC);
        let mut rb = None;
        let calls = calls_of(&mut b, |b| {
            rb = Some(
                b.read_back(&ReadSource::Buffer {
                    buffer: &source,
                    offset: 2,
                    size: 4,
                })
                .expect("read_back"),
            );
        });
        let made: Vec<&String> = calls
            .iter()
            .filter(|c| c.starts_with("buffer_data("))
            .collect();
        assert_eq!(made.len(), 1, "{usage:?}: {calls:?}");
        let target: u32 = made[0]["buffer_data(".len()..]
            .split(',')
            .next()
            .and_then(|t| t.trim().parse().ok())
            .expect("a target");
        assert_eq!(
            target == gles::ELEMENT_ARRAY_BUFFER,
            element,
            "{usage:?}: {calls:?}"
        );
        let copy = calls
            .iter()
            .find(|c| c.starts_with("copy_buffer_sub_data("))
            .expect("a copy");
        assert_eq!(
            *copy,
            format!(
                "copy_buffer_sub_data({}, {target}, 2, 0, 4)",
                gles::COPY_READ_BUFFER
            ),
            "{usage:?}"
        );
        let rb = rb.expect("a read back");
        b.wait_read(&rb);
        let mut got = [0; 4];
        b.finish_read(rb, &mut got);
        assert_eq!(got, [7, 6, 5, 4], "{usage:?}");
    }
    let t = texture(&mut b, Format::Rgba8Unorm, 1, 1, 1, TextureUsage::COPY_SRC);
    let calls = calls_of(&mut b, |b| {
        b.read_back(&ReadSource::Texture {
            region: TextureRegion {
                texture: &t,
                mip: 0,
                layer: 0,
                origin: Origin { x: 0, y: 0, z: 0 },
                stencil: false,
            },
            extent: Extent {
                width: 1,
                height: 1,
                depth_or_layers: 1,
            },
        })
        .expect("read_back");
    });
    let made: Vec<&String> = calls
        .iter()
        .filter(|c| c.starts_with("buffer_data("))
        .collect();
    assert_eq!(made.len(), 1, "texels: {calls:?}");
    assert!(
        made[0].starts_with(&format!("buffer_data({}, ", gles::PIXEL_PACK_BUFFER)),
        "texels are read into a pixel pack buffer: {calls:?}"
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A region of layer `layer` of level `mip` at the origin.
pub(super) fn region_at(t: &Texture, mip: u32, layer: u32) -> TextureRegion<'_, Recorded> {
    TextureRegion {
        texture: t,
        mip,
        layer,
        origin: Origin { x: 0, y: 0, z: 0 },
        stencil: false,
    }
}

/// What `region` holds over `extent`, read back now.
pub(super) fn read_now(
    b: &mut Recorded,
    region: TextureRegion<'_, Recorded>,
    extent: Extent,
    len: usize,
) -> Vec<u8> {
    let mut got = vec![0; len];
    b.read_back_now(&ReadSource::Texture { region, extent }, &mut got)
        .expect("read_back_now");
    got
}

/// A pass discards every whole target it neither loads nor keeps, however many: eight colour
/// targets and a depth-stencil one, none loaded or kept, are discarded when it begins and when it
/// ends, in one call each, the colour targets in order, then depth and stencil.
#[test]
fn a_pass_discards_eight_colour_targets_with_depth_and_stencil() {
    use wcontainers_gpu::MAX_COLOR_TARGETS;
    let mut b = recorded();
    assert_eq!(b.caps().limits.color_targets, MAX_COLOR_TARGETS as u32);
    let targets: Vec<(Texture, TextureView)> = (0..MAX_COLOR_TARGETS)
        .map(|_| layer_target(&mut b, Format::Rgba8Unorm, 1))
        .collect();
    let (_ds, dv) = layer_target(&mut b, Format::Depth24PlusStencil8, 1);
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view: &dv,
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
    for (i, (_, v)) in targets.iter().enumerate() {
        pass.colors[i] = Some(ColorAttachment {
            view: v,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::DontCare,
            store: StoreOp::Discard,
        });
    }
    let mut points: Vec<u32> = (0..MAX_COLOR_TARGETS as u32)
        .map(|i| gles::COLOR_ATTACHMENT0 + i)
        .collect();
    points.extend([gles::DEPTH_ATTACHMENT, gles::STENCIL_ATTACHMENT]);
    let all = vec![format!("{points:?}")];
    assert_eq!(pass_calls(&mut b, &pass), (all.clone(), all, 0));
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// An occlusion pass of `set` with one query, into `v`.
fn query_pass<'a>(set: &'a crate::QuerySet, v: &'a TextureView) -> PassDesc<'a, Recorded> {
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: Some(set),
    };
    pass.colors[0] = Some(ColorAttachment {
        view: v,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear([0; 4]),
        store: StoreOp::Store,
    });
    pass
}

/// A query whose read back has finished is begun again as the same GL query: the first use makes
/// one GL query, and a use after the read back finished makes none (a new one is made only while a
/// read back still holds the last).
#[test]
fn a_query_whose_read_back_finished_is_begun_again_as_the_same_gl_query() {
    let mut b = recorded();
    let set = b
        .create_query_set(QueryKind::OcclusionAny, 1)
        .expect("create_query_set");
    let (_t, v) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    let pass = query_pass(&set, &v);
    let run = |b: &mut Recorded| {
        calls_of(b, |b| {
            b.begin_pass(&pass);
            b.begin_query(0);
            b.end_query();
            b.end_pass();
        })
    };
    let first = run(&mut b);
    assert_eq!(count(&first, "gen_queries("), 1, "{first:?}");
    let rb = b.read_queries(&set, 0, 1).expect("read_queries");
    b.wait_read(&rb);
    let mut got = [0; 8];
    b.finish_read(rb, &mut got);
    let second = run(&mut b);
    assert_eq!(count(&second, "gen_queries("), 0, "{second:?}");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A resolve at the end of a pass into a level past the first of a texture kept on the host (`rgba16float`, whose
/// draws the host copy does not see) reads back as resolved: the level written as zeros, then a
/// four-sample target cleared to red and resolved into it, reads back red (half floats 1, 0, 0, 1).
#[test]
fn a_resolve_into_a_level_of_a_kept_texture_reads_back_resolved() {
    for level in [1u32, 2] {
        resolved_into(level);
    }
}

/// The same of level `level`, of two texels a side.
fn resolved_into(level: u32) {
    let mut b = recorded();
    let f = Format::Rgba16Float;
    assert!(crate::host::kept(f));
    let caps = b.caps().formats.clone();
    assert!(caps.uses[f as usize].contains(FormatUse::RESOLVE));
    assert!(caps.takes_samples(f, 4));
    let samples = texture(&mut b, f, 2, 1, 4, TextureUsage::RENDER);
    let sv = view(&mut b, &samples, f, (0, 1));
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let dst = texture(&mut b, f, 2 << level, level + 1, 1, usage);
    let into = view(&mut b, &dst, f, (level, 1));
    let two = Extent {
        width: 2,
        height: 2,
        depth_or_layers: 1,
    };
    b.write_texture(
        &region_at(&dst, level, 0),
        two,
        &[0; 32],
        16,
        2,
        WriteMode::Ordered,
    );
    let mut pass = colour_pass(&sv, Some(&into));
    if let Some(c) = &mut pass.colors[0] {
        c.load = LoadOp::Clear([1.0f32.to_bits(), 0, 0, 1.0f32.to_bits()]);
    }
    b.begin_pass(&pass);
    b.end_pass();
    assert_eq!(
        texel(&mut b, &dst, level, false, 8),
        [0x00, 0x3c, 0, 0, 0, 0, 0x00, 0x3c],
        "level {level}"
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A copy between formats of one typeless group whose source is a float (`rgba32float` into
/// `rgba32uint`) goes through a pixel buffer: two layers of 512 by 2 texels copied at once reach
/// their own layers, every row in its place, as the float bits written.
#[test]
fn a_float_copy_of_two_wide_layers_keeps_every_row_and_layer() {
    let mut b = recorded();
    let make = |b: &mut Recorded, format| {
        b.create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width: 512,
            height: 2,
            depth_or_layers: 2,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture")
    };
    let (src, dst) = (
        make(&mut b, Format::Rgba32Float),
        make(&mut b, Format::Rgba32Uint),
    );
    let all = Extent {
        width: 512,
        height: 2,
        depth_or_layers: 2,
    };
    let written: Vec<u8> = (0..512 * 2 * 2 * 4)
        .flat_map(|i| (i as f32).to_le_bytes())
        .collect();
    b.write_texture(
        &region_at(&src, 0, 0),
        all,
        &written,
        512 * 16,
        2,
        WriteMode::Ordered,
    );
    b.copy_texture(&region_at(&src, 0, 0), &region_at(&dst, 0, 0), all);
    let got = read_now(&mut b, region_at(&dst, 0, 0), all, written.len());
    assert!(got == written, "the copied bits differ");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A copy of two slices of one 3D level into two others of the same level (one subresource, a
/// copy within it through a buffer) moves both: slices 0 and 1 reach slices 2 and 3.
#[test]
fn a_copy_of_two_slices_within_one_3d_level_moves_both() {
    let mut b = recorded();
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D3,
            format: Format::Rgba8Unorm,
            width: 1,
            height: 1,
            depth_or_layers: 4,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let at = |z| TextureRegion {
        texture: &t,
        mip: 0,
        layer: z,
        origin: Origin { x: 0, y: 0, z },
        stencil: false,
    };
    let two = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 2,
    };
    b.write_texture(
        &at(0),
        two,
        &[1, 2, 3, 4, 5, 6, 7, 8],
        4,
        1,
        WriteMode::Ordered,
    );
    b.copy_texture(&at(0), &at(2), two);
    assert_eq!(read_now(&mut b, at(2), two, 8), [1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A pass without attachments rasterises into a renderbuffer of its own sample count: one sample
/// is plain storage, four samples multisampled storage of four (`EmptyPass::samples`).
#[test]
fn an_empty_pass_rasterises_into_storage_of_its_sample_count() {
    let mut b = recorded();
    for (samples, want) in [
        (
            1,
            format!(
                "renderbuffer_storage({}, {}, 2, 2)",
                gles::RENDERBUFFER,
                gles::R8
            ),
        ),
        (
            4,
            format!(
                "renderbuffer_storage_multisample({}, 4, {}, 2, 2)",
                gles::RENDERBUFFER,
                gles::R8
            ),
        ),
    ] {
        let pass = PassDesc {
            colors: Default::default(),
            depth: None,
            empty: Some(EmptyPass {
                width: 2,
                height: 2,
                samples,
            }),
            occlusion: None,
        };
        let calls = calls_of(&mut b, |b| {
            b.begin_pass(&pass);
            b.end_pass();
        });
        let storage: Vec<&String> = calls
            .iter()
            .filter(|c| c.starts_with("renderbuffer_storage"))
            .collect();
        assert_eq!(storage, [&want], "{samples} samples");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Reading a drawn level of a signed normalised texture leaves its other levels' host copy as it
/// was: level 0 written with -128 (which a draw reads as -127), level 1 then cleared by a pass and
/// read back, and level 0 still reads -128.
#[test]
fn reading_a_drawn_level_keeps_the_other_levels_host_copy() {
    let mut b = recorded();
    let f = Format::Rgba8Snorm;
    assert!(b.caps().formats.uses[f as usize].contains(FormatUse::RENDER));
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let t = texture(&mut b, f, 2, 2, 1, usage);
    let level_one = view(&mut b, &t, f, (1, 1));
    let two = Extent {
        width: 2,
        height: 2,
        depth_or_layers: 1,
    };
    b.write_texture(
        &region_at(&t, 0, 0),
        two,
        &[0x80; 16],
        8,
        2,
        WriteMode::Ordered,
    );
    let mut pass = colour_pass(&level_one, None);
    if let Some(c) = &mut pass.colors[0] {
        c.load = LoadOp::Clear([1.0f32.to_bits(); 4]);
    }
    b.begin_pass(&pass);
    b.end_pass();
    assert_eq!(
        texel(&mut b, &t, 1, false, 4),
        [127; 4],
        "level 1 cleared to 1"
    );
    assert_eq!(
        texel(&mut b, &t, 0, false, 4),
        [0x80; 4],
        "level 0 as written"
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A second draw with the same vertex layout enables and disables no attribute array: the first
/// enables location 0, the second finds it enabled.
#[test]
fn a_second_draw_with_the_same_layout_enables_no_attribute_again() {
    use crate::kept::{Draw, draw};
    let mut c = Capture::new(&COVERING);
    let d = |c: &mut Capture| {
        let Capture {
            b,
            program,
            blocks,
            layout,
            vertices,
            ..
        } = c;
        calls_of(b, |b| {
            draw(
                b,
                &Draw {
                    program,
                    blocks,
                    layout,
                    vertices,
                    set: None,
                    size: 1,
                },
            )
        })
    };
    c.b.begin_pass(&colour_pass(&c.tv, None));
    let first = d(&mut c);
    let second = d(&mut c);
    c.b.end_pass();
    assert_eq!(
        count(&first, "enable_vertex_attrib_array(0)"),
        1,
        "{first:?}"
    );
    assert_eq!(
        count(&second, "enable_vertex_attrib_array("),
        0,
        "{second:?}"
    );
    assert_eq!(
        count(&second, "disable_vertex_attrib_array("),
        0,
        "{second:?}"
    );
    assert_eq!(c.picture(), [255, 0, 0, 255]);
}

/// Immediates are taken up to `Limits::immediate_bytes` and refused past it: a draw with exactly
/// the limit's bytes draws, one with a byte more loses the device by name.
#[test]
fn immediates_are_taken_up_to_their_limit_and_refused_past_it() {
    let mut c = Capture::new(&COVERING);
    let limit = c.b.caps().limits.immediate_bytes as usize;
    assert!(limit > 0);
    let bytes = vec![0u8; limit + 1];
    for (len, ok) in [(limit, true), (limit + 1, false)] {
        let Capture {
            b,
            program,
            blocks,
            layout,
            vertices,
            tv,
            ..
        } = &mut c;
        let streams = [Some(VertexBinding {
            buffer: &*vertices,
            offset: 0,
        })];
        let range = DrawRange::Vertices {
            first: 0,
            count: 3,
            first_instance: 0,
            instances: 1,
        };
        let drawn = DrawCall {
            immediates: &bytes[..len],
            ..call(
                program,
                blocks,
                layout,
                &streams,
                Topology::TriangleList,
                range,
            )
        };
        b.begin_pass(&colour_pass(tv, None));
        b.draw(&drawn);
        b.end_pass();
        if ok {
            assert_eq!(b.status(), DeviceStatus::Ok, "{len} bytes");
        } else {
            assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
            assert_eq!(
                b.last_log(),
                format!("webgl: invalid: {len} bytes of immediates past the limit of {limit}")
            );
        }
    }
}

/// Presenting on a lost device fails as every later call does, whatever the loss: lost for memory
/// or for an error, `present` gives `DeviceLost` (`GpuError::DeviceLost`), and the reason is the
/// status's.
#[test]
fn presenting_on_a_lost_device_gives_device_lost_for_every_reason() {
    for reason in [LossReason::OutOfMemory, LossReason::Error] {
        let mut b = recorded();
        b.presents = true;
        let s = b.create_surface(1).expect("create_surface");
        b.configure_surface(&s, Format::Rgba8Unorm, 2, 2, false)
            .expect("configure_surface");
        b.lost = Some(reason);
        assert_eq!(
            b.present(&s).err(),
            Some(GpuError::DeviceLost),
            "{reason:?}"
        );
        assert_eq!(b.status(), DeviceStatus::Lost(reason));
    }
}

/// The GL modes of every draw call in `calls`, arrays and elements alike.
fn all_draw_modes(calls: &[String]) -> Vec<String> {
    calls
        .iter()
        .filter(|c| c.starts_with("draw_arrays") || c.starts_with("draw_elements"))
        .filter_map(|c| c.split_once('(').and_then(|(_, a)| a.split(", ").next()))
        .map(str::to_owned)
        .collect()
}

/// A fan or a loop is drawn as itself whatever the call's own topology, which `draw_fan_or_loop`
/// ignores: with the call naming a point list, sequential vertices and guest indices are drawn
/// in `TRIANGLE_FAN` or `LINE_LOOP` mode, one draw each.
#[test]
fn a_fan_or_a_loop_is_drawn_as_itself_whatever_the_calls_topology() {
    let mut c = Capture::new(&[-1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, 1.0]);
    let provoking =
        c.b.caps()
            .features
            .contains(Features::PROVOKING_VERTEX_FIRST);
    let provoking = if provoking {
        ProvokingVertex::First
    } else {
        ProvokingVertex::Last
    };
    let indices: Vec<u8> = [0u16, 1, 2, 3]
        .iter()
        .flat_map(|i| i.to_le_bytes())
        .collect();
    for (kind, mode) in [
        (wcontainers_gpu::FanOrLoop::TriangleFan, gles::TRIANGLE_FAN),
        (wcontainers_gpu::FanOrLoop::LineLoop, gles::LINE_LOOP),
    ] {
        for source in [
            wcontainers_gpu::IndexSource::Sequential { first: 0, count: 4 },
            wcontainers_gpu::IndexSource::Guest {
                indices: &indices,
                format: IndexFormat::U16,
                base_vertex: 0,
            },
        ] {
            let Capture {
                b,
                program,
                blocks,
                layout,
                vertices,
                tv,
                ..
            } = &mut c;
            let streams = [Some(VertexBinding {
                buffer: &*vertices,
                offset: 0,
            })];
            let range = DrawRange::Vertices {
                first: 0,
                count: 1,
                first_instance: 0,
                instances: 1,
            };
            let drawn = call(
                program,
                blocks,
                layout,
                &streams,
                Topology::PointList,
                range,
            );
            b.begin_pass(&colour_pass(tv, None));
            let calls = calls_of(b, |b| {
                b.draw_fan_or_loop(&drawn, kind, source, provoking, 0, 1)
                    .expect("draw_fan_or_loop")
            });
            b.end_pass();
            assert_eq!(
                all_draw_modes(&calls),
                [mode.to_string()],
                "{kind:?} {calls:?}"
            );
        }
    }
    assert_eq!(c.b.status(), DeviceStatus::Ok);
}

/// Point and line lists captured while drawing are captured and drawn by one draw each, in GL's
/// own `POINTS` and `LINES` modes, with the rasteriser on.
#[test]
fn point_and_line_lists_captured_while_drawing_are_drawn_once() {
    let mut c = Capture::new(&COVERING);
    c.b.begin_pass(&colour_pass(&c.tv, None));
    let points = c.capture(Topology::PointList, 3, 48, true);
    let lines = c.capture(Topology::LineList, 2, 32, true);
    c.b.end_pass();
    let discard = format!("enable({})", gles::RASTERIZER_DISCARD);
    assert_eq!(draw_modes(&points), [gles::POINTS], "{points:?}");
    assert_eq!(count(&points, &discard), 0, "{points:?}");
    assert_eq!(draw_modes(&lines), [gles::LINES], "{lines:?}");
    assert_eq!(count(&lines, &discard), 0, "{lines:?}");
    assert_eq!(c.b.status(), DeviceStatus::Ok);
}

/// What a capture of `range` drawn as `topology` with indices from `index` (u16) into the first
/// `size` bytes of the output buffer gives.
fn capture_with(
    c: &mut Capture,
    topology: Topology,
    index: Option<&Buffer>,
    range: DrawRange<'_, Recorded>,
    size: u64,
) -> Result<(), GpuError> {
    let Capture {
        b,
        program,
        blocks,
        layout,
        vertices,
        out,
        ..
    } = c;
    let streams = [Some(VertexBinding {
        buffer: &*vertices,
        offset: 0,
    })];
    let drawn = DrawCall {
        index: index.map(|buffer| IndexBinding {
            buffer,
            offset: 0,
            format: IndexFormat::U16,
        }),
        ..call(program, blocks, layout, &streams, topology, range)
    };
    let targets = [BufferRange {
        buffer: &*out,
        offset: 0,
        size,
    }];
    b.capture_vertices(&drawn, &targets, false)
}

/// A capture of indexed vertices reaching below vertex 0 by a negative base vertex is refused
/// with the device lost by name, as a route not built yet: a strip of indices 0, 1 and 2 with base
/// vertex -1.
#[test]
fn a_capture_below_vertex_zero_is_refused_by_name() {
    let mut c = Capture::new(&COVERING);
    let indices: Vec<u8> = [0u16, 1, 2].iter().flat_map(|i| i.to_le_bytes()).collect();
    let index = buffer(&mut c.b, &indices, BufferUsage::INDEX);
    let range = DrawRange::Indexed {
        first: 0,
        count: 3,
        base_vertex: -1,
        first_instance: 0,
        instances: 1,
    };
    assert_eq!(
        capture_with(&mut c, Topology::TriangleStrip, Some(&index), range, 256),
        Err(GpuError::DeviceLost)
    );
    assert_eq!(
        c.b.last_log(),
        "webgl: not built yet: capture_vertices reaching below vertex 0 by a negative base \
         vertex, or past vertex 2^31 - 1"
    );
}

/// A capture of every instance needs room for every instance's vertices: three vertices of 16
/// bytes, two instances, need 96 bytes, so a range of 48 is refused as invalid, and one of 96
/// taken.
#[test]
fn a_capture_needs_room_for_every_instance() {
    let mut c = Capture::new(&COVERING);
    let range = || DrawRange::Vertices {
        first: 0,
        count: 3,
        first_instance: 0,
        instances: 2,
    };
    assert_eq!(
        capture_with(&mut c, Topology::TriangleList, None, range(), 48),
        Err(GpuError::Invalid(
            "capture_vertices into a buffer without CAPTURE, at an offset not a multiple of 4, \
             or into a range smaller than the vertices the draw makes"
        ))
    );
    assert_eq!(
        capture_with(&mut c, Topology::TriangleList, None, range(), 96),
        Ok(())
    );
    assert_eq!(c.b.status(), DeviceStatus::Ok);
}

/// A capture of a strip as long as a count can say, however often, is refused as past its target before anything is listed,
/// and one of too few vertices for a primitive captures nothing, however often.
#[test]
fn a_capture_is_no_longer_than_its_target_whatever_a_draw_says() {
    let mut c = Capture::new(&COVERING);
    let range = |count, instances| DrawRange::Vertices {
        first: 0,
        count,
        first_instance: 0,
        instances,
    };
    let topology = Topology::TriangleStrip;
    let past = "capture_vertices into a buffer without CAPTURE, at an offset not a multiple of 4, \
                or into a range smaller than the vertices the draw makes";
    for (count, instances) in [(u32::MAX, 1), (u32::MAX, u32::MAX), (3, u32::MAX)] {
        let refused = capture_with(&mut c, topology, None, range(count, instances), 256);
        assert_eq!(
            refused,
            Err(GpuError::Invalid(past)),
            "{count}, {instances}"
        );
    }
    let none = capture_with(&mut c, topology, None, range(2, u32::MAX), 256);
    assert_eq!(none, Ok(()));
    // One of nothing keeps the rules its target has: a buffer made for captures, here one that is not.
    c.out = buffer(&mut c.b, &[0; 256], BufferUsage::COPY_SRC);
    let elsewhere = capture_with(&mut c, topology, None, range(2, 1), 256);
    assert_eq!(elsewhere, Err(GpuError::Invalid(past)));
    assert_eq!(c.b.status(), DeviceStatus::Ok);
}

/// Indices copied from a texture into a buffer holding indices and vertices are the ones a later
/// indexed draw reads: three layers of an `rgba8unorm` array (the bytes of 1, 2 and 3 as 32-bit
/// words, which GL reads back as stored) copied at once, then a
/// triangle of those indices, whose vertex 0 lies outside the target, drawn red over the target.
#[test]
fn indices_copied_from_three_layers_are_the_ones_drawn() {
    let mut c = Capture::new(&[-9.0, -9.0, -1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    let layers =
        c.b.create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 1,
            height: 1,
            depth_or_layers: 3,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let three = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 3,
    };
    let words: Vec<u8> = [1u32, 2, 3].iter().flat_map(|w| w.to_le_bytes()).collect();
    c.b.write_texture(
        &region_at(&layers, 0, 0),
        three,
        &words,
        4,
        1,
        WriteMode::Ordered,
    );
    let index =
        c.b.create_buffer(&BufferDesc {
            size: 12,
            usage: BufferUsage::INDEX | BufferUsage::VERTEX | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
    c.b.copy_texture_to_buffer(
        &region_at(&layers, 0, 0),
        &CopyBufferTexture {
            buffer: &index,
            offset: 0,
            row_pitch: 4,
            rows_per_layer: 1,
        },
        three,
    );
    c.clear();
    let Capture {
        b,
        program,
        blocks,
        layout,
        vertices,
        tv,
        ..
    } = &mut c;
    let streams = [Some(VertexBinding {
        buffer: &*vertices,
        offset: 0,
    })];
    let range = DrawRange::Indexed {
        first: 0,
        count: 3,
        base_vertex: 0,
        first_instance: 0,
        instances: 1,
    };
    let drawn = DrawCall {
        index: Some(IndexBinding {
            buffer: &index,
            offset: 0,
            format: IndexFormat::U32,
        }),
        ..call(
            program,
            blocks,
            layout,
            &streams,
            Topology::TriangleList,
            range,
        )
    };
    let mut pass = colour_pass(tv, None);
    if let Some(a) = &mut pass.colors[0] {
        a.load = LoadOp::Load;
    }
    b.begin_pass(&pass);
    b.draw(&drawn);
    b.end_pass();
    assert_eq!(c.picture(), [255, 0, 0, 255]);
    assert_eq!(c.b.status(), DeviceStatus::Ok);
}

/// A 1 by 1 `rgba8unorm` cube whose faces may be copied.
fn small_cube(b: &mut Recorded) -> Texture {
    b.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::Rgba8Unorm,
        width: 1,
        height: 1,
        depth_or_layers: 6,
        mip_levels: 1,
        samples: 1,
        usage: TextureUsage::COPY_SRC
            | TextureUsage::COPY_DST
            | TextureUsage::SAMPLE
            | TextureUsage::RENDER,
        cube: true,
        reinterpret: false,
    })
    .expect("create_texture")
}

/// Two faces of a cube copied at once from another cube reach their own faces: faces 1 and 2
/// copied into faces 3 and 4.
#[test]
fn two_cube_faces_copied_at_once_reach_their_own_faces() {
    let mut b = recorded();
    let (src, dst) = (small_cube(&mut b), small_cube(&mut b));
    let two = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 2,
    };
    b.write_texture(
        &region_at(&src, 0, 1),
        two,
        &[1, 2, 3, 4, 5, 6, 7, 8],
        4,
        1,
        WriteMode::Ordered,
    );
    b.copy_texture(&region_at(&src, 0, 1), &region_at(&dst, 0, 3), two);
    assert_eq!(
        read_now(&mut b, region_at(&dst, 0, 3), two, 8),
        [1, 2, 3, 4, 5, 6, 7, 8]
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Two faces of a cube copied at once from a buffer reach their own faces: two texels of the
/// buffer into faces 1 and 2.
#[test]
fn two_cube_faces_copied_at_once_from_a_buffer_reach_their_own_faces() {
    let mut b = recorded();
    let dst = small_cube(&mut b);
    let source = buffer(&mut b, &[1, 2, 3, 4, 5, 6, 7, 8], BufferUsage::COPY_SRC);
    let two = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 2,
    };
    b.copy_buffer_to_texture(
        &CopyBufferTexture {
            buffer: &source,
            offset: 0,
            row_pitch: 4,
            rows_per_layer: 1,
        },
        &region_at(&dst, 0, 1),
        two,
    );
    assert_eq!(
        read_now(&mut b, region_at(&dst, 0, 1), two, 8),
        [1, 2, 3, 4, 5, 6, 7, 8]
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A read back of a copy is pending while its sync object is not signalled, and ready once it is:
/// GL answering `SYNC_STATUS` as `UNSIGNALED` keeps it pending.
#[test]
fn a_read_back_is_pending_until_its_sync_object_is_signalled() {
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
    b.gl.answers
        .borrow_mut()
        .insert(gles::SYNC_STATUS, gles::UNSIGNALED as i32);
    assert_eq!(
        b.read_state(&rb),
        ReadState::Pending,
        "GL says not signalled"
    );
    b.gl.answers.borrow_mut().clear();
    assert_eq!(b.read_state(&rb), ReadState::Ready);
    let mut got = [0; 4];
    b.finish_read(rb, &mut got);
    assert_eq!(got, [1, 2, 3, 4]);
}

/// A timestamp reads back as the whole 64-bit time GL keeps (`EXT_disjoint_timer_query`: the GPU's
/// time in nanoseconds, the clock `TIMESTAMP_EXT` reads): between the times GL gives before it is
/// written and after it is read.
#[test]
fn a_timestamp_reads_back_between_the_times_before_and_after() {
    let mut b = recorded();
    use wcontainers_opengl_es::OpenGlEs;
    let now = |b: &Recorded| {
        let mut t = [0i64];
        b.gl.get_integer64v(gles::TIMESTAMP_EXT, &mut t);
        t[0] as u64
    };
    let set = b
        .create_query_set(QueryKind::Timestamp, 1)
        .expect("create_query_set");
    let before = now(&b);
    b.write_timestamp(&set, 0).expect("write_timestamp");
    let rb = b.read_queries(&set, 0, 1).expect("read_queries");
    b.wait_read(&rb);
    let mut got = [0; 8];
    b.finish_read(rb, &mut got);
    let after = now(&b);
    let at = u64::from_le_bytes(got);
    assert!(before <= at && at <= after, "{before} {at} {after}");
    assert!(after > u64::from(u32::MAX), "a time past 32 bits: {after}");
}

/// A device leaving the WebGL extensions `off` unused, its calls recorded.
fn recorded_without(off: &[&str]) -> Recorded {
    let library = crate::platform::library(None).expect("the system's EGL library");
    let (gl, held) =
        crate::platform::context::<_, wcontainers_opengl_es_direct::OpenGlEsContext>(library)
            .expect("an OpenGL ES 3.0 context");
    let mut b = Gl::new(
        calls::Recorded::new(gl),
        crate::UNUSABLE_UNIFORM_BLOCKS,
        off,
    );
    b.held = Some(held);
    b.gl.redundant.borrow_mut().clear();
    b
}

/// A copy within one subresource of a format GL neither copies out nor keeps on the host
/// (`rgba32float` without EXT_color_buffer_float: neither a target nor read back) has no route:
/// slice 0 of a 3D level copied into slice 1 loses the device, named as a route not built yet.
#[test]
fn a_copy_within_a_texture_gl_cannot_read_back_is_named_unbuilt() {
    let mut b = recorded_without(&["EXT_color_buffer_float"]);
    let f = Format::Rgba32Float;
    let uses = b.caps().formats.uses[f as usize];
    assert!(
        !uses.contains(FormatUse::COPY_OUT) && !crate::host::kept(f),
        "{uses:?}"
    );
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D3,
            format: f,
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
    let at = |z| TextureRegion {
        texture: &t,
        mip: 0,
        layer: z,
        origin: Origin { x: 0, y: 0, z },
        stencil: false,
    };
    let one = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 1,
    };
    b.write_texture(
        &at(0),
        one,
        &floats(&[1.0, 0.0, 1.0, 1.0]),
        16,
        1,
        WriteMode::Ordered,
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
    b.copy_texture(&at(0), &at(1), one);
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
    assert_eq!(
        b.last_log(),
        "webgl: not built yet: copies within one subresource of a format GL cannot read back"
    );
}

/// The stencil of a depth-stencil texture is read with WEBGL_stencil_texturing (GL ES 3.1's
/// `DEPTH_STENCIL_TEXTURE_MODE`, which the system's EGL library has), the texture switched to its
/// stencil: a 2D texture and layer 1 of a 2D array, depth cleared to 1 and stencil to 0x5a,
/// read back 0x5a, by fetches of the stencil (no draws counting its bits). A cube's is counted, as Chrome fetches 0 from one.
/// The depth read after it is the depth, and the stencil after that the stencil.
#[test]
fn with_stencil_texturing_the_stencil_is_read_from_the_texture_itself() {
    use wcontainers_gpu::slow::SlowPath;
    let mut b = recorded();
    let version = crate::platform::string(&b.gl, gles::VERSION);
    assert!(
        version.starts_with("OpenGL ES 3.1") || version.starts_with("OpenGL ES 3.2"),
        "{version}"
    );
    b.extensions.insert("WEBGL_stencil_texturing");
    for (layers, counts) in [(1, 0), (2, 0), (6, 1)] {
        let ds = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format: Format::Depth24PlusStencil8,
                width: 1,
                height: 1,
                depth_or_layers: layers,
                mip_levels: 1,
                samples: 1,
                usage: TextureUsage::RENDER | TextureUsage::COPY_SRC,
                cube: layers == 6,
                reinterpret: false,
            })
            .expect("create_texture");
        let layer = layers - 1;
        let dv = b
            .create_view(
                &ds,
                &TextureViewDesc {
                    format: Format::Depth24PlusStencil8,
                    dimension: ViewDimension::D2,
                    base_mip: 0,
                    mip_count: 1,
                    base_layer: layer,
                    layer_count: 1,
                    stencil: false,
                },
            )
            .expect("create_view");
        let clear = PassDesc {
            colors: Default::default(),
            depth: Some(DepthAttachment {
                view: &dv,
                depth: Some(AspectOps {
                    load: LoadOp::Clear(1f32.to_bits()),
                    store: StoreOp::Store,
                    read_only: false,
                }),
                stencil: Some(AspectOps {
                    load: LoadOp::Clear(0x5a),
                    store: StoreOp::Store,
                    read_only: false,
                }),
            }),
            empty: None,
            occlusion: None,
        };
        b.begin_pass(&clear);
        b.end_pass();
        let counted = SlowPath::StencilCopiedByDraw as usize;
        let before = b.slow_paths().counts[counted];
        let one = Extent {
            width: 1,
            height: 1,
            depth_or_layers: 1,
        };
        let stencil = || TextureRegion {
            stencil: true,
            ..region_at(&ds, 0, layer)
        };
        assert_eq!(
            read_now(&mut b, stencil(), one, 1),
            [0x5a],
            "{layers} layers"
        );
        let after = b.slow_paths().counts[counted];
        assert_eq!(after - before, counts, "{layers} layers");
        let depth = read_now(&mut b, region_at(&ds, 0, layer), one, 4);
        assert_eq!(depth[..3], [0xff; 3], "the depth of {layers} layers");
        assert_eq!(
            read_now(&mut b, stencil(), one, 1),
            [0x5a],
            "{layers} again"
        );
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A resolve in the format its samples are stored in averages what it names; only one in another counts as resolved in the
/// stored format.
#[test]
fn only_a_resolve_in_another_format_counts_as_in_the_stored_one() {
    use wcontainers_gpu::slow::SlowPath;
    let mut b = recorded();
    let [plain, srgb] = [Format::Rgba8Unorm, Format::Rgba8UnormSrgb];
    let samples = texture(
        &mut b,
        plain,
        1,
        1,
        4,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let into = texture(&mut b, plain, 1, 1, 1, usage);
    let v = view(&mut b, &samples, plain, (0, 1));
    b.begin_pass(&colour_pass(&v, None));
    b.end_pass();
    for (format, counts) in [(plain, 0), (srgb, 1)] {
        let before = b.slow_paths().counts[SlowPath::ResolveInStoredFormat as usize];
        b.resolve(&region_at(&samples, 0, 0), &region_at(&into, 0, 0), format);
        let after = b.slow_paths().counts[SlowPath::ResolveInStoredFormat as usize];
        assert_eq!(after - before, counts, "{format:?}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// The float blit probe's row is judged kept only when its copy by a draw ran and read back as
/// written: on the system's EGL library the four special singles come back, and with the copy's
/// program failing to build (GL given a source that does not compile) the row is judged lost.
#[test]
fn a_blit_is_judged_keeping_only_when_its_copy_ran_and_read_back_as_written() {
    let singles = [0x7f80_0001u32, 0xffc0_0001, 0x0000_0001, 0x807f_ffff];
    let bytes: Vec<u8> = singles.iter().flat_map(|s| s.to_le_bytes()).collect();
    let mut b = recorded();
    assert!(crate::blit_keeps(
        &mut b,
        Format::Rgba32Float,
        Format::Rgba32Uint,
        &bytes
    ));
    b.copy_programs.clear();
    b.gl.failing_sources.set(true);
    assert!(!crate::blit_keeps(
        &mut b,
        Format::Rgba32Float,
        Format::Rgba32Uint,
        &bytes
    ));
    b.gl.failing_sources.set(false);
}

/// A program reading the face towards -x of a cube in column 0 and towards +y in column 1.
const TWO_FACES: &str = "
@group(0) @binding(16) var s: sampler;
@group(0) @binding(36) var t: texture_cube<f32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let towards = select(vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), at.x > 1.0);
    return textureSampleLevel(t, s, towards, 0.0);
}
";

/// Faces of a block-compressed cube written at once reach their own faces where GL has no blocks of
/// the format and the back end uploads them decoded (`bc1-rgba-unorm` without
/// WEBGL_compressed_texture_s3tc): faces 1 (-x) and 2 (+y) of a 4 by 4 cube written in one write,
/// one solid block each (red, then blue), are sampled as red towards -x and blue towards +y.
#[test]
fn faces_of_a_decoded_cube_written_at_once_reach_their_own_faces() {
    use crate::kept::{Draw, draw};
    let (_, s3tc, _) = crate::host::compressed(Format::Bc1RgbaUnorm).expect("BC1 is compressed");
    let mut b = recorded_without(&[s3tc]);
    assert!(!b.extensions.contains(s3tc));
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Bc1RgbaUnorm,
            width: 4,
            height: 4,
            depth_or_layers: 6,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
            cube: true,
            reinterpret: false,
        })
        .expect("create_texture");
    // Solid blocks: colour 0 in RGB565, colour 1 zero, every index 0.
    let red = (31u16 << 11).to_le_bytes();
    let blue = 31u16.to_le_bytes();
    let faces = [
        red[0], red[1], 0, 0, 0, 0, 0, 0, blue[0], blue[1], 0, 0, 0, 0, 0, 0,
    ];
    let two = Extent {
        width: 4,
        height: 4,
        depth_or_layers: 2,
    };
    b.write_texture(&region_at(&t, 0, 1), two, &faces, 8, 1, WriteMode::Ordered);
    let v = b
        .create_view(
            &t,
            &TextureViewDesc {
                format: Format::Bc1RgbaUnorm,
                dimension: ViewDimension::Cube,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 6,
                stencil: false,
            },
        )
        .expect("create_view");
    let sampler = b
        .create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0, 0x7f7f_ffff],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler");
    let set = b
        .create_binding_set(&[
            BindingEntry {
                binding: 16,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Sampler(&sampler),
            },
            BindingEntry {
                binding: 36,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&v),
            },
        ])
        .expect("create_binding_set");
    let vs = shader(&mut b, TWO_FACES, "vs", ShaderStage::Vertex);
    let fs = shader(&mut b, TWO_FACES, "fs", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &fs);
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let (target, tv) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    b.begin_pass(&colour_pass(&tv, None));
    draw(
        &mut b,
        &Draw {
            program: &p,
            blocks: &blocks,
            layout: &layout,
            vertices: &vertices,
            set: Some(&set),
            size: 2,
        },
    );
    b.end_pass();
    let row = Extent {
        width: 2,
        height: 1,
        depth_or_layers: 1,
    };
    assert_eq!(
        read_now(&mut b, region_at(&target, 0, 0), row, 8),
        [255, 0, 0, 255, 0, 0, 255, 255]
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Destroying a texture whose framebuffers are bound leaves the framebuffers the back end keeps as
/// bound those GL holds ([`crate::held::agree`]): GL unbinds a deleted framebuffer, so the back end
/// forgets it, while another texture's framebuffer is still kept.
#[test]
fn destroying_a_bound_texture_keeps_the_bindings_gls() {
    use wcontainers_gpu::Object;
    let mut b = recorded();
    let (_kept, kv) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    let (gone, gv) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    b.begin_pass(&colour_pass(&kv, None));
    b.end_pass();
    b.begin_pass(&colour_pass(&gv, None));
    b.end_pass();
    assert_eq!(texel(&mut b, &gone, 0, false, 4), [0, 0, 0, 255]);
    assert!(b.applied.draw_framebuffer.is_some() && b.applied.read_framebuffer.is_some());
    b.destroy(Object::TextureView(gv));
    b.destroy(Object::Texture(gone));
    crate::held::agree(&b);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A draw from another vertex buffer through the same layout points its attribute at the new
/// buffer and enables or disables no attribute array: location 0 stays enabled from the first draw.
#[test]
fn a_draw_from_another_buffer_enables_no_attribute_again() {
    use crate::kept::{Draw, draw};
    let mut c = Capture::new(&COVERING);
    let other = buffer(&mut c.b, &floats(&COVERING), BufferUsage::VERTEX);
    c.b.begin_pass(&colour_pass(&c.tv, None));
    let mut each = Vec::new();
    for second in [false, true] {
        let Capture {
            b,
            program,
            blocks,
            layout,
            vertices,
            ..
        } = &mut c;
        let vertices = if second { &other } else { &*vertices };
        each.push(calls_of(b, |b| {
            draw(
                b,
                &Draw {
                    program,
                    blocks,
                    layout,
                    vertices,
                    set: None,
                    size: 1,
                },
            )
        }));
    }
    c.b.end_pass();
    let second = &each[1];
    assert_eq!(count(second, "vertex_attrib_pointer("), 1, "{second:?}");
    assert_eq!(
        count(second, "enable_vertex_attrib_array("),
        0,
        "{second:?}"
    );
    assert_eq!(
        count(second, "disable_vertex_attrib_array("),
        0,
        "{second:?}"
    );
    assert_eq!(c.picture(), [255, 0, 0, 255]);
}

/// A fence is not done while GL says its sync object has not signalled, and is once GL says it has.
#[test]
fn a_fence_is_done_once_gl_says_it_signalled() {
    let mut b = recorded();
    let fence = b.submit();
    let says = |b: &mut Recorded, status: u32| {
        let mut answers = b.gl.answers.borrow_mut();
        answers.insert(gles::SYNC_STATUS, status as i32);
    };
    says(&mut b, gles::UNSIGNALED);
    assert!(!b.fence_done(&fence));
    assert!(!b.fence_done(&fence));
    says(&mut b, gles::SIGNALED);
    assert!(b.fence_done(&fence));
}

/// A write past a level, on either axis, past its layers, or into a level the texture has not, is refused by what
/// it names and reaches GL in no call; one that ends where the level does is made.
#[test]
fn a_region_past_its_level_is_refused() {
    for (width, height, origin, layer, mip, inside) in [
        (4, 4, [0, 0], 0, 0, true),
        (2, 2, [2, 2], 1, 0, true),
        (2, 2, [0, 0], 1, 1, true),
        (3, 2, [2, 2], 0, 0, false),
        (2, 3, [2, 2], 0, 0, false),
        (4, 4, [0, 0], 2, 0, false),
        (3, 1, [0, 0], 0, 1, false),
        (1, 1, [0, 0], 0, 2, false),
    ] {
        let mut b = recorded();
        let t = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format: Format::Rgba8Unorm,
                width: 4,
                height: 4,
                depth_or_layers: 2,
                mip_levels: 2,
                samples: 1,
                usage: TextureUsage::COPY_DST | TextureUsage::SAMPLE,
                cube: false,
                reinterpret: false,
            })
            .expect("create_texture");
        let region = TextureRegion {
            texture: &t,
            mip,
            layer,
            origin: Origin {
                x: origin[0],
                y: origin[1],
                z: 0,
            },
            stencil: false,
        };
        let extent = Extent {
            width,
            height,
            depth_or_layers: 1,
        };
        let bytes = [7; 4 * 4 * 4];
        let made = calls_of(&mut b, |b| {
            b.write_texture(
                &region,
                extent,
                &bytes,
                4 * width,
                height,
                WriteMode::Ordered,
            );
        });
        let what = format!("{width} by {height} at {origin:?} of layer {layer}, level {mip}");
        assert_eq!(
            b.last_log().contains("outside its level"),
            !inside,
            "{what}"
        );
        let written = made.iter().any(|c| c.starts_with("tex_sub_image"));
        assert_eq!(written, inside, "{what}: {made:?}");
    }
}

/// The gl objects of each kind `calls` makes and does not delete, less those it deletes and did not make.
fn left_in_gl(calls: &[String]) -> Vec<(&'static str, i64)> {
    let kinds = [
        ("buffers", "gen_buffers(", "delete_buffers("),
        ("textures", "gen_textures(", "delete_textures("),
        (
            "renderbuffers",
            "gen_renderbuffers(",
            "delete_renderbuffers(",
        ),
        ("framebuffers", "gen_framebuffers(", "delete_framebuffers("),
        ("samplers", "gen_samplers(", "delete_samplers("),
        ("shaders", "create_shader(", "delete_shader("),
        ("programs", "create_program(", "delete_program("),
        ("fences", "fence_sync(", "delete_sync("),
        ("queries", "gen_queries(", "delete_queries("),
    ];
    let count = |prefix| count(calls, prefix) as i64;
    let left = kinds.map(|(kind, made, gone)| (kind, count(made) - count(gone)));
    left.into_iter().filter(|(_, n)| *n != 0).collect()
}

/// An operation done again leaves no more objects in gl than it found, whatever it makes on its way: copies through
/// buffers, draws that read or write depth and stencil, read backs, and clears. The first may make what is kept for the
/// next ones.
#[test]
fn an_operation_done_again_leaves_nothing_in_gl() {
    const N: u32 = 4;
    let all = Extent {
        width: N,
        height: N,
        depth_or_layers: 1,
    };
    let formats = [
        (Format::Rgba8Unorm, false, 4),
        (Format::Rgba8Snorm, false, 4),
        (Format::Bgra4Unorm, false, 2),
        (Format::R32Float, false, 4),
        (Format::Depth16Unorm, false, 2),
        (Format::Depth24Plus, false, 4),
        (Format::Depth32Float, false, 4),
        (Format::Depth24PlusStencil8, false, 4),
        (Format::Depth24PlusStencil8, true, 1),
    ];
    for (format, stencil, texel) in formats {
        let mut b = recorded();
        let pitch = 4 * texel;
        let size = u64::from(pitch * N);
        let [src, dst] = [(); 2].map(|_| holding_blocks(&mut b, format, &[], (N, N)));
        let bytes = vec![0; size as usize];
        let held = buffer(
            &mut b,
            &bytes,
            BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
        );
        let at = |texture| TextureRegion {
            stencil,
            ..whole(texture)
        };
        let rows = CopyBufferTexture {
            buffer: &held,
            offset: 0,
            row_pitch: pitch,
            rows_per_layer: N,
        };
        let source = ReadSource::Texture {
            region: at(&src),
            extent: all,
        };
        type Work<'a> = (&'a str, Box<dyn Fn(&mut Recorded) + 'a>);
        let operations: [Work<'_>; 6] = [
            (
                "a write",
                Box::new(|b| b.write_texture(&at(&src), all, &bytes, pitch, N, WriteMode::Ordered)),
            ),
            (
                "a copy between textures",
                Box::new(|b| b.copy_texture(&whole(&src), &whole(&dst), all)),
            ),
            (
                "a copy from a buffer",
                Box::new(|b| b.copy_buffer_to_texture(&rows, &at(&dst), all)),
            ),
            (
                "a copy into a buffer",
                Box::new(|b| b.copy_texture_to_buffer(&at(&src), &rows, all)),
            ),
            (
                "a read back now",
                Box::new(|b| {
                    let mut got = vec![0; size as usize];
                    b.read_back_now(&source, &mut got).expect("read_back_now");
                }),
            ),
            (
                "a read back",
                Box::new(|b| {
                    let held = b.read_back(&source).expect("read_back");
                    b.submit();
                    b.wait_read(&held);
                    let mut got = vec![0; size as usize];
                    b.finish_read(held, &mut got);
                }),
            ),
        ];
        for (what, work) in &operations {
            work(&mut b);
            let calls = calls_of(&mut b, |b| work(b));
            let left = left_in_gl(&calls);
            // A submit's fence is its caller's.
            let left: Vec<_> = left.into_iter().filter(|l| *l != ("fences", 1)).collect();
            assert_eq!(
                left,
                [],
                "{what} of {format:?}, stencil {stencil}: {calls:?}"
            );
        }
        assert_eq!(b.status(), DeviceStatus::Ok, "{format:?}");
    }
}

/// A copy between two formats of the same bytes goes through a pixel buffer GL no longer holds after it, each time.
#[test]
fn a_copy_between_formats_leaves_its_pixel_buffer_to_gl() {
    let mut b = recorded();
    let bytes: Vec<u8> = (0..64).collect();
    let src = holding_blocks(&mut b, Format::Rgba8Unorm, &bytes, (4, 4));
    let dst = holding_blocks(&mut b, Format::R32Float, &[], (4, 4));
    let all = Extent {
        width: 4,
        height: 4,
        depth_or_layers: 1,
    };
    for _ in 0..2 {
        let calls = calls_of(&mut b, |b| {
            b.copy_texture(&whole(&src), &whole(&dst), all);
        });
        assert_eq!(count(&calls, "gen_buffers("), 1, "{calls:?}");
        let left = left_in_gl(&calls).into_iter();
        let left: Vec<_> = left.filter(|(kind, _)| *kind == "buffers").collect();
        assert_eq!(left, [], "{calls:?}");
    }
    assert_eq!(read_now(&mut b, whole(&dst), all, 64), bytes);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Each kind of object, made, used and destroyed, leaves nothing in gl, nor does what it made on its way: a buffer's index
/// twin, a texture's twin of another format, its framebuffers, a sampler's twin, a program's captures and its variants for
/// vertex layouts, and queries, a set's own and those a read back alone holds. Once before, as what the back end keeps for
/// itself is made at its first use.
#[test]
fn every_object_destroyed_leaves_nothing_in_gl() {
    use wcontainers_gpu::Object;
    fn drawn_into(b: &mut Recorded, v: &TextureView, set: Option<&crate::QuerySet>) {
        let pass = PassDesc {
            occlusion: set,
            ..colour_pass(v, None)
        };
        b.begin_pass(&pass);
        if set.is_some() {
            b.begin_query(0);
            b.end_query();
        }
        b.end_pass();
    }
    let target = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::SAMPLE;
    type Life<'a> = (&'a str, &'a [&'a str], fn(&mut Recorded, TextureUsage));
    let lives: [Life<'_>; 10] = [
        (
            "state blocks, a layout and a set",
            &["gen_buffers("],
            |b, _| {
                let (blend, depth_stencil, raster) = blocks(b);
                let layout = positions(b, 8);
                let values = buffer(b, &[0; 16], BufferUsage::UNIFORM);
                let set = b.create_binding_set(&[BindingEntry {
                    binding: 0,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::UniformBuffer(BufferRange {
                        buffer: &values,
                        offset: 0,
                        size: 16,
                    }),
                }]);
                b.destroy(Object::BindingSet(set.expect("create_binding_set")));
                b.destroy(Object::Buffer(values));
                b.destroy(Object::VertexLayout(layout));
                b.destroy(Object::Raster(raster));
                b.destroy(Object::DepthStencil(depth_stencil));
                b.destroy(Object::Blend(blend));
            },
        ),
        (
            "a buffer of vertices and indices",
            &["gen_buffers("],
            |b, _| {
                let made = buffer(b, &[0; 16], BufferUsage::VERTEX | BufferUsage::INDEX);
                b.destroy(Object::Buffer(made));
            },
        ),
        (
            "a texture seen as another format",
            &["gen_textures(", "gen_framebuffers("],
            |b, usage| {
                let t = texture(b, Format::Rgba8Unorm, 4, 1, 1, usage);
                let twin = Format::Rgba8UnormSrgb;
                for format in [Format::Rgba8Unorm, twin, twin] {
                    let v = view(b, &t, format, (0, 1));
                    drawn_into(b, &v, None);
                    b.destroy(Object::TextureView(v));
                }
                b.destroy(Object::Texture(t));
            },
        ),
        (
            "a multisampled texture",
            &["gen_renderbuffers(", "gen_framebuffers("],
            |b, _| {
                let t = texture(b, Format::Rgba8Unorm, 4, 1, 4, TextureUsage::RENDER);
                let v = view(b, &t, Format::Rgba8Unorm, (0, 1));
                drawn_into(b, &v, None);
                b.destroy(Object::TextureView(v));
                b.destroy(Object::Texture(t));
            },
        ),
        ("a sampler past level zero", &["gen_samplers("], |b, _| {
            let made = b.create_sampler(&SamplerDesc {
                min: Filter::Linear,
                mag: Filter::Linear,
                mip: Filter::Linear,
                address: [AddressMode::Clamp; 3],
                lod_range: [1.0f32.to_bits(), 4.0f32.to_bits()],
                anisotropy: 1,
                compare: None,
                border: BorderColor::TransparentBlack,
            });
            b.destroy(Object::Sampler(made.expect("create_sampler")));
        }),
        (
            "a program captured from two layouts",
            &["create_shader(", "create_program("],
            |b, _| {
                let vs = shader(b, PASSED_ON, "vs", ShaderStage::Vertex);
                let p = b.create_program(&wcontainers_gpu::shader::Program::Render {
                    vertex: &vs,
                    fragment: None,
                });
                let p = p.expect("create_program");
                for format in [VertexFormat::Unorm8x4, VertexFormat::Bgra8Unorm] {
                    let captured = two_points(b, &p, format, |b, call, out| {
                        b.capture_vertices(call, &[*out], false)
                    });
                    assert_eq!(captured, Ok(()));
                }
                b.destroy(Object::Program(p));
                b.destroy(Object::Shader(vs));
            },
        ),
        (
            "a program drawn from two layouts",
            &["create_shader(", "create_program("],
            |b, usage| {
                let [vs, fs] = [("vs", ShaderStage::Vertex), ("fs", ShaderStage::Fragment)]
                    .map(|(entry, stage)| shader(b, COLOURED, entry, stage));
                let p = program(b, &vs, &fs);
                let t = texture(b, Format::Rgba8Unorm, 1, 1, 1, usage);
                let v = view(b, &t, Format::Rgba8Unorm, (0, 1));
                for format in [VertexFormat::Unorm8x4, VertexFormat::Bgra8Unorm] {
                    two_points(b, &p, format, |b, call, _| {
                        b.begin_pass(&colour_pass(&v, None));
                        b.draw(call);
                        b.end_pass();
                    });
                }
                b.destroy(Object::TextureView(v));
                b.destroy(Object::Texture(t));
                b.destroy(Object::Program(p));
                b.destroy(Object::Shader(vs));
                b.destroy(Object::Shader(fs));
            },
        ),
        ("a set of queries", &["gen_queries("], |b, usage| {
            let set = b.create_query_set(QueryKind::OcclusionAny, 1);
            let set = set.expect("create_query_set");
            let t = texture(b, Format::Rgba8Unorm, 1, 1, 1, usage);
            let v = view(b, &t, Format::Rgba8Unorm, (0, 1));
            drawn_into(b, &v, Some(&set));
            b.destroy(Object::QuerySet(set));
            b.destroy(Object::TextureView(v));
            b.destroy(Object::Texture(t));
        }),
        (
            "a set destroyed before its read back",
            &["gen_queries("],
            |b, usage| {
                let set = b.create_query_set(QueryKind::OcclusionAny, 1);
                let set = set.expect("create_query_set");
                let t = texture(b, Format::Rgba8Unorm, 1, 1, 1, usage);
                let v = view(b, &t, Format::Rgba8Unorm, (0, 1));
                drawn_into(b, &v, Some(&set));
                let read = b.read_queries(&set, 0, 1).expect("read_queries");
                // The set's query is the read back's now, so this one is another.
                drawn_into(b, &v, Some(&set));
                b.destroy(Object::QuerySet(set));
                b.wait_read(&read);
                b.finish_read(read, &mut [0; 8]);
                b.destroy(Object::TextureView(v));
                b.destroy(Object::Texture(t));
            },
        ),
        ("a surface of two sizes", &["gen_textures("], |b, _| {
            b.presents = true;
            let s = b.create_surface(1).expect("create_surface");
            for side in [2, 4] {
                b.configure_surface(&s, Format::Rgba8Unorm, side, side, false)
                    .expect("configure_surface");
                let frame = b.current_texture(&s).expect("current_texture");
                drawn_into(b, &frame, None);
            }
            b.destroy(Object::Surface(s));
        }),
    ];
    // How many handles of each kind the back end still knows.
    let known = |b: &Recorded| {
        let o = &b.objects;
        [
            o.buffers.len(),
            o.textures.len(),
            o.views.len(),
            o.samplers.len(),
            o.shaders.len(),
            o.programs.len(),
            o.blends.len(),
            o.depth_stencils.len(),
            o.rasters.len(),
            o.layouts.len(),
            o.sets.len(),
            o.query_sets.len(),
            o.readbacks.len(),
        ]
    };
    for (what, makes, life) in lives {
        let mut b = recorded();
        life(&mut b, target);
        let calls = calls_of(&mut b, |b| life(b, target));
        assert_eq!(known(&b), [0; 13], "{what}");
        for made in makes {
            assert!(count(&calls, made) > 0, "{what}: {made} in {calls:?}");
        }
        assert_eq!(left_in_gl(&calls), [], "{what}: {calls:?}");
        assert_eq!(b.status(), DeviceStatus::Ok, "{what}");
    }
}

/// Passes without attachments of more sizes than are kept hold the storage of no more than that many, whatever their
/// number, and one drawn after the others went rasterises into storage of its own.
#[test]
pub(super) fn passes_without_attachments_hold_the_storage_of_a_few_sizes() {
    let mut b = recorded();
    let kept = crate::MOST_EMPTY_PASSES as u32;
    // Framebuffers of other passes come first, so that no name of one is that of the storage made with it.
    let others = [(); 3].map(|()| layer_target(&mut b, Format::Rgba8Unorm, 1));
    for (_, v) in &others {
        b.begin_pass(&colour_pass(v, None));
        b.end_pass();
    }
    let mut run = |width: u32| {
        let pass = PassDesc {
            colors: Default::default(),
            depth: None,
            empty: Some(EmptyPass {
                width,
                height: 2,
                samples: 1,
            }),
            occlusion: None,
        };
        calls_of(&mut b, |b| {
            b.begin_pass(&pass);
            b.end_pass();
        })
    };
    let most = 3 * kept + 2;
    let mut all = Vec::new();
    let mut drawn = Vec::new();
    let mut held = Vec::new();
    // Each size once, the last two again, which are still kept, and the first again, which went long ago.
    for (width, made) in (1..=most)
        .map(|w| (w, 1))
        .chain([(most - 1, 0), (most, 0), (1, 1)])
    {
        let calls = run(width);
        let named = count(&calls, "gen_framebuffers(");
        assert_eq!(named, made, "{width}: {calls:?}");
        let bound = format!("bind_framebuffer({}, ", gles::DRAW_FRAMEBUFFER);
        let into = calls.iter().rfind(|c| c.starts_with(&bound));
        drawn.push((width, into.expect("a framebuffer").clone()));
        all.extend(calls);
        held.push(left_in_gl(&all));
    }
    // One size after another is kept until the most are; the next starts them afresh.
    let of = |n: u32| {
        let n = i64::from(n % kept + 1);
        vec![("renderbuffers", n), ("framebuffers", n)]
    };
    let made = (0..most).chain([most - 1, most - 1, most]);
    assert_eq!(held, made.map(of).collect::<Vec<_>>());
    // A size still kept is drawn into the framebuffer made for it.
    for width in [most - 1, most] {
        let of: Vec<_> = drawn.iter().filter(|(w, _)| *w == width).collect();
        assert_eq!(of.len(), 2);
        assert_eq!(of[0], of[1]);
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// What the back end holds in gl once made: an empty fragment shader, and of its probes only what later copies draw with.
#[test]
fn a_new_back_end_holds_only_what_it_keeps() {
    let library = crate::platform::library(None).expect("the system's EGL library");
    let context = crate::platform::context::<_, wcontainers_opengl_es_direct::OpenGlEsContext>;
    let (gl, held) = context(library).expect("an OpenGL ES 3.0 context");
    let gl = calls::Recorded::new(gl);
    *gl.log.borrow_mut() = Some(Vec::new());
    let mut b = Gl::new(gl, crate::UNUSABLE_UNIFORM_BLOCKS, &[]);
    b.held = Some(held);
    b.gl.redundant.borrow_mut().clear();
    let calls = b.gl.log.borrow_mut().take().expect("the log");
    assert!(count(&calls, "gen_textures(") > 0);
    let drawn_with = b.copy_programs.len()
        + b.depth_read.iter().flatten().count()
        + b.stencil_write.iter().flatten().count()
        + usize::from(b.bits_program.is_some())
        + usize::from(b.equal_pass.is_some());
    let kept = [
        ("samplers", i64::from(b.point_sampler.is_some())),
        ("shaders", 1),
        ("programs", drawn_with as i64),
    ];
    let kept: Vec<_> = kept.into_iter().filter(|(_, n)| *n != 0).collect();
    assert_eq!(left_in_gl(&calls), kept, "{calls:?}");
}

type Context = wcontainers_opengl_es_direct::OpenGlEsContext;

/// A device on a context `change` makes answer otherwise than the system's.
fn recorded_on(change: impl FnOnce(&calls::Recorded<Context>)) -> Recorded {
    let library = crate::platform::library(None).expect("the system's EGL library");
    let made = crate::platform::context::<_, Context>(library);
    let (gl, held) = made.expect("an OpenGL ES 3.0 context");
    let gl = calls::Recorded::new(gl);
    change(&gl);
    let mut b = Gl::new(gl, crate::UNUSABLE_UNIFORM_BLOCKS, &[]);
    b.held = Some(held);
    b.gl.redundant.borrow_mut().clear();
    b
}

/// A device whose draws write a not-a-number for an infinity, as ANGLE's on SwiftShader do, draws into no float format it
/// loses one in, and says so; the system's, which keeps them, draws into every one.
#[test]
fn float_targets_that_lose_an_infinity_are_not_reported() {
    let lossy = recorded_on(|gl| {
        let nan = (
            "uintBitsToFloat(0x7f800000u)",
            "uintBitsToFloat(0x7fc00000u)",
        );
        gl.sources.borrow_mut().push(nan);
    });
    let whole = recorded();
    for format in [
        Format::R16Float,
        Format::Rg16Float,
        Format::Rgba16Float,
        Format::Rg11b10Float,
    ] {
        let drawn = |b: &Recorded| {
            let formats = &b.caps().formats;
            let drawn = FormatUse::RENDER | FormatUse::BLEND | FormatUse::RESOLVE;
            let uses = formats.uses[format as usize] & drawn;
            (uses, formats.takes_samples(format, 4))
        };
        assert!(drawn(&whole).0.contains(FormatUse::RENDER), "{format:?}");
        assert_eq!(drawn(&lossy), (FormatUse::empty(), false), "{format:?}");
    }
    let uses = |b: &Recorded| b.caps().formats.uses[Format::Rgba32Float as usize];
    assert_eq!(uses(&lossy), uses(&whole));
}

/// 24-bit depth is reported as fixed point only where the context stores it so: one that gives 32-bit float storage for
/// it does not, and the system's does.
#[test]
fn depth_stored_as_floats_is_not_reported_as_24_bit() {
    let floats = recorded_on(|gl| gl.depth24.set(Some(gles::DEPTH_COMPONENT32F)));
    let has = |b: &Recorded| b.caps().features.contains(Features::DEPTH24_UNORM);
    assert_eq!((has(&floats), has(&recorded())), (false, true));
}

/// Fractions of a depth bias are reported only where the context keeps them.
#[test]
fn a_bias_rounded_to_whole_units_is_not_reported_as_fractional() {
    let whole = recorded_on(|gl| gl.whole_bias.set(true));
    let has = |b: &Recorded| {
        let features = b.caps().features;
        features.contains(Features::FRACTIONAL_DEPTH_BIAS)
    };
    assert_eq!((has(&whole), has(&recorded())), (false, true));
}

/// Where the context has ANGLE's polygon mode, a raster block of lines has GL draw the edges of both faces, and the next
/// of solid polygons fills them again.
#[test]
fn polygons_are_drawn_as_their_edges_where_gl_does() {
    use crate::kept::{Draw, POSITIONS, draw};
    let mut b = recorded_on(|gl| gl.extensions.borrow_mut().push("GL_ANGLE_polygon_mode"));
    assert!(b.caps().features.contains(Features::POLYGON_MODE));
    let vs = shader(&mut b, POSITIONS, "vs", ShaderStage::Vertex);
    let red = shader(&mut b, POSITIONS, "red", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &red);
    let (blend, depth_stencil, solid) = blocks(&mut b);
    let lines = RasterDesc {
        fill: FillMode::Line,
        ..plain_raster(&mut b)
    };
    let lines = b.create_raster(&lines).expect("create_raster");
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let (_t, v) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    let modes = [&solid, &lines, &solid].map(|raster| {
        let blocks = (blend.clone(), depth_stencil.clone(), raster.clone());
        let calls = calls_of(&mut b, |b| {
            b.begin_pass(&colour_pass(&v, None));
            draw(
                b,
                &Draw {
                    program: &p,
                    blocks: &blocks,
                    layout: &layout,
                    vertices: &vertices,
                    set: None,
                    size: 1,
                },
            );
            b.end_pass();
        });
        let set = calls.into_iter();
        let set = set.filter(|c| c.starts_with("polygon_mode_angle("));
        set.collect::<Vec<_>>()
    });
    let mode = |m| vec![format!("polygon_mode_angle({}, {m})", gles::FRONT_AND_BACK)];
    let want = [vec![], mode(gles::LINE_ANGLE), mode(gles::FILL_ANGLE)];
    assert_eq!(modes, want);
}

/// A depth target of `view`, `depth` and `stencil` done with each aspect.
fn depth_pass(
    view: &TextureView,
    depth: Option<LoadOp<u32>>,
    stencil: Option<LoadOp<u8>>,
) -> PassDesc<'_, Recorded> {
    fn stored<V>(load: LoadOp<V>) -> AspectOps<V> {
        AspectOps {
            load,
            store: StoreOp::Store,
            read_only: false,
        }
    }
    PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view,
            depth: depth.map(stored),
            stencil: stencil.map(stored),
        }),
        empty: None,
        occlusion: None,
    }
}

/// A pass draws into both aspects of a view that reads stencil, though such a view is read through a copy where the
/// context gives programs no stencil: clearing both, then reading each back, of one sample; and of four,
/// whose copy has one all the same, as GL need give integers no more.
#[test]
fn a_pass_draws_into_the_texture_of_a_view_reading_a_copy_of_its_stencil() {
    for samples in [1, 4] {
        let mut b = recorded_without(&["WEBGL_stencil_texturing"]);
        let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::SAMPLE;
        // Of one sample, each of two levels by a view of its own.
        let levels = if samples == 1 { 2 } else { 1 };
        let t = texture(
            &mut b,
            Format::Depth24PlusStencil8,
            2,
            levels,
            samples,
            usage,
        );
        let desc = |base_mip| TextureViewDesc {
            format: Format::Depth24PlusStencil8,
            dimension: ViewDimension::D2,
            base_mip,
            mip_count: 1,
            base_layer: 0,
            layer_count: 1,
            stencil: true,
        };
        let mut made = None;
        let calls = calls_of(&mut b, |b| made = Some(b.create_view(&t, &desc(0))));
        let v = made.expect("a view asked for").expect("create_view");
        assert_eq!(count(&calls, "tex_storage_2d("), 1, "{calls:?}");
        assert_eq!(count(&calls, "renderbuffer_storage_multisample("), 0);
        let far = LoadOp::Clear(1.0f32.to_bits());
        b.begin_pass(&depth_pass(&v, Some(far), Some(LoadOp::Clear(0x5a))));
        b.end_pass();
        assert_eq!(b.status(), DeviceStatus::Ok, "{samples} samples");
        if samples == 1 {
            let second = b.create_view(&t, &desc(1)).expect("create_view");
            b.begin_pass(&depth_pass(&second, Some(far), Some(LoadOp::Clear(0x3c))));
            b.end_pass();
            assert_eq!(b.status(), DeviceStatus::Ok, "the second level");
            assert_eq!(texel(&mut b, &t, 1, true, 1), [0x3c]);
            assert_eq!(texel(&mut b, &t, 0, true, 1), [0x5a]);
            let depth = texel(&mut b, &t, 0, false, 4);
            assert_eq!(depth, 0x00ff_ffffu32.to_le_bytes());
        }
    }
}

/// A pass names each aspect of its depth target its format has and no other (`DepthAttachment`): any other is refused.
#[test]
fn a_pass_naming_other_aspects_than_its_formats_is_refused() {
    for (format, has) in [
        (Format::Depth32Float, (true, false)),
        (Format::Depth24PlusStencil8, (true, true)),
    ] {
        for named in [(true, true), (true, false), (false, true), (false, false)] {
            let mut b = recorded();
            let t = texture(&mut b, format, 1, 1, 1, TextureUsage::RENDER);
            let v = view(&mut b, &t, format, (0, 1));
            let (depth, stencil) = named;
            b.begin_pass(&depth_pass(
                &v,
                depth.then_some(LoadOp::Load),
                stencil.then_some(LoadOp::Load),
            ));
            let why = "depth and stencil are not its format's";
            assert_eq!(
                b.last_log().contains(why),
                named != has,
                "{format:?} {named:?}"
            );
        }
    }
}

/// The count of frames presented is told on standard error at each power of two of them: told by this test's own program
/// run again, as a test cannot read its own.
#[test]
fn presenting_tells_its_frames_on_standard_error() {
    const AGAIN: &str = "WCONTAINERS_WEBGL_PRESENTS";
    if std::env::var_os(AGAIN).is_some() {
        let mut b = recorded();
        b.presents = true;
        let s = b.create_surface(1).expect("create_surface");
        b.configure_surface(&s, Format::Rgba8Unorm, 2, 2, false)
            .expect("configure_surface");
        for _ in 0..5 {
            b.present(&s).expect("present");
        }
        return;
    }
    let own = std::env::current_exe().expect("this program");
    let ran = std::process::Command::new(own)
        .args([
            "--exact",
            "outcomes::presenting_tells_its_frames_on_standard_error",
        ])
        .arg("--nocapture")
        .env(AGAIN, "1")
        .output()
        .expect("this program run again");
    assert!(ran.status.success(), "{ran:?}");
    let told = String::from_utf8_lossy(&ran.stderr);
    let told = told
        .lines()
        .filter_map(|l| l.strip_prefix(crate::FRAME_REPORT));
    let told: Vec<&str> = told
        .map(|l| l.split(' ').next().expect("a count"))
        .collect();
    assert_eq!(told, ["1", "2", "4"]);
}

/// Presenting copies the whole frame into the canvas, turned over, as GL's rows go up and the frame's go down.
#[test]
fn presenting_turns_the_frame_over_into_the_canvas() {
    let mut b = recorded();
    b.presents = true;
    let s = b.create_surface(1).expect("create_surface");
    b.configure_surface(&s, Format::Rgba8Unorm, 3, 2, false)
        .expect("configure_surface");
    let v = b.current_texture(&s).expect("current_texture");
    for (colour, y, height) in [
        ([1.0f32, 0.0, 0.0, 1.0], 0, 2),
        ([0.0, 0.0, 1.0, 1.0], 1, 1),
    ] {
        let rows = ScissorRect {
            x: 0,
            y,
            width: 3,
            height,
        };
        let value = ClearValue::Color(colour.map(f32::to_bits));
        b.clear_rects(&v, Format::Rgba8Unorm, value, &[rows])
            .expect("clear_rects");
    }
    let calls = calls_of(&mut b, |b| b.present(&s).expect("present"));
    let into = format!("bind_framebuffer({}, 0)", gles::DRAW_FRAMEBUFFER);
    let from = format!("bind_framebuffer({}, ", gles::READ_FRAMEBUFFER);
    let (colour, nearest) = (gles::COLOR_BUFFER_BIT, gles::NEAREST);
    let blit = format!("blit_framebuffer(0, 0, 3, 2, 0, 2, 3, 0, {colour}, {nearest})");
    let at = |call: &str| calls.iter().position(|c| c.starts_with(call));
    assert!(at(&into).is_some() && at(&into) < at(&blit), "{calls:?}");
    assert!(at(&from) < at(&blit), "{calls:?}");
    // The canvas's lowest left pixel, which natively is all there is, holds the frame's last row.
    let gl = &b.gl.inner;
    gl.bind_framebuffer(gles::READ_FRAMEBUFFER, 0);
    let mut got = [0; 4];
    gl.read_pixels(
        0,
        0,
        1,
        1,
        gles::RGBA,
        gles::UNSIGNED_BYTE,
        PixelPack::Bytes(&mut got),
    );
    assert_eq!(got[..3], [0, 0, 255]);
}

/// Where the texture itself is read as depth or as stencil (WEBGL_stencil_texturing), each draw and each read back takes
/// the aspect it names, whichever the one before it took.
#[test]
pub(super) fn each_draw_reads_the_aspect_its_view_names() {
    const ASPECTS: &str = "
@group(0) @binding(0) var depth: texture_depth_2d;
@group(0) @binding(1) var stencil: texture_2d<u32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn depth_of() -> @location(0) vec4<f32> {
    return vec4<f32>(textureLoad(depth, vec2<u32>(0u), 0), 0.0, 0.0, 1.0);
}
@fragment fn stencil_of() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, f32(textureLoad(stencil, vec2<u32>(0u), 0).x) / 255.0, 0.0, 1.0);
}
";
    let mut b = recorded();
    b.extensions.insert("WEBGL_stencil_texturing");
    let format = Format::Depth32FloatStencil8;
    let usage = TextureUsage::RENDER | TextureUsage::SAMPLE | TextureUsage::COPY_SRC;
    let ds = texture(&mut b, format, 1, 1, 1, usage);
    let [depth, stencil] = [false, true].map(|stencil| {
        let desc = TextureViewDesc {
            format,
            dimension: ViewDimension::D2,
            base_mip: 0,
            mip_count: 1,
            base_layer: 0,
            layer_count: 1,
            stencil,
        };
        b.create_view(&ds, &desc).expect("create_view")
    });
    fn cleared<V>(to: V) -> Option<AspectOps<V>> {
        Some(AspectOps {
            load: LoadOp::Clear(to),
            store: StoreOp::Store,
            read_only: false,
        })
    }
    b.begin_pass(&PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view: &depth,
            depth: cleared(1.0f32.to_bits()),
            stencil: cleared(0x5a),
        }),
        empty: None,
        occlusion: None,
    });
    b.end_pass();
    let vs = shader(&mut b, ASPECTS, "vs", ShaderStage::Vertex);
    let drawn =
        [("depth_of", 0, &depth), ("stencil_of", 1, &stencil)].map(|(entry, binding, v)| {
            let fs = shader(&mut b, ASPECTS, entry, ShaderStage::Fragment);
            let set = b.create_binding_set(&[BindingEntry {
                binding,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(v),
            }]);
            (program(&mut b, &vs, &fs), set.expect("create_binding_set"))
        });
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let (target, tv) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    for aspect in [0, 1, 0, 1, 1, 0] {
        let (p, set) = &drawn[aspect];
        b.begin_pass(&colour_pass(&tv, None));
        crate::kept::draw(
            &mut b,
            &crate::kept::Draw {
                program: p,
                blocks: &blocks,
                layout: &layout,
                vertices: &vertices,
                set: Some(set),
                size: 2,
            },
        );
        b.end_pass();
        let want = [[255, 0, 0, 255], [0, 0x5a, 0, 255]][aspect];
        assert_eq!(texel(&mut b, &target, 0, false, 4), want, "{aspect}");
        // The other aspect is read back between two draws of one.
        assert_eq!(texel(&mut b, &ds, 0, true, 1), [0x5a]);
        assert_eq!(texel(&mut b, &ds, 0, false, 4), 1.0f32.to_le_bytes());
        assert_eq!(b.status(), DeviceStatus::Ok, "{}", b.last_log());
    }
}

/// A program of the back end's own that GL cannot build loses the device, with GL's log as the last one: those that write
/// depth, write stencil, count a stencil's bits, and move a float's bits into another format.
#[test]
fn a_program_of_the_back_ends_own_gl_cannot_build_loses_the_device() {
    let depth = Format::Depth32Float;
    let both = Format::Depth24PlusStencil8;
    type Work = fn(&mut Recorded, &Texture, &Texture);
    let works: [(&str, Format, Format, Work); 4] = [
        (
            "a copy into depth",
            Format::R32Float,
            depth,
            |b, from, to| {
                b.copy_texture(&whole(from), &whole(to), ONE);
            },
        ),
        ("a stencil write", both, both, |b, _, to| {
            let mut at = whole(to);
            at.stencil = true;
            b.write_texture(&at, ONE, &[7], 1, 1, WriteMode::Ordered);
        }),
        ("a stencil read back", both, both, |b, from, _| {
            let mut region = whole(from);
            region.stencil = true;
            let source = ReadSource::Texture {
                region,
                extent: ONE,
            };
            let read = b.read_back_now(&source, &mut [0]);
            assert_eq!(read, Err(GpuError::DeviceLost));
        }),
        (
            "a copy of a float's bits",
            Format::R32Float,
            Format::R32Uint,
            |b, from, to| b.copy_texture(&whole(from), &whole(to), ONE),
        ),
    ];
    for (what, from, to, work) in works {
        let mut b = recorded();
        let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::RENDER;
        let [from, to] = [from, to].map(|f| texture(&mut b, f, 1, 1, 1, usage));
        b.gl.failing_sources.set(true);
        work(&mut b, &from, &to);
        let lost = DeviceStatus::Lost(LossReason::Error);
        assert_eq!(b.status(), lost, "{what}");
        let log = b.last_log();
        assert!(log.contains("a planted failure"), "{what}: {log}");
    }
}

const ONE: Extent = Extent {
    width: 1,
    height: 1,
    depth_or_layers: 1,
};

/// A read back during which GL records an error answers that the device is lost, and one after it too.
#[test]
fn a_read_back_whose_wait_shows_an_error_answers_that_the_device_is_lost() {
    let mut b = recorded();
    let t = holding(&mut b, Format::Rgba8Unorm, &[1, 2, 3, 4]);
    assert_eq!(read_now(&mut b, whole(&t), ONE, 4), [1, 2, 3, 4]);
    b.gl.errors.borrow_mut().push(gles::OUT_OF_MEMORY);
    let source = ReadSource::Texture {
        region: whole(&t),
        extent: ONE,
    };
    let read = b.read_back_now(&source, &mut [0; 4]);
    assert_eq!(read, Err(GpuError::DeviceLost));
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::OutOfMemory));
}

/// A buffer captured into after the host wrote it, after it was drawn from and after it was copied from is by then bound
/// nowhere else, and after a capture no binding holds it (WebGL refuses a draw or a write of a buffer bound twice).
#[test]
fn a_capture_target_is_bound_nowhere_else_and_not_after_it() {
    let mut c = Capture::new(&COVERING);
    let copy = BufferDesc {
        size: 48,
        usage: BufferUsage::COPY_DST | BufferUsage::VERTEX,
        intent: MapIntent::Rarely,
    };
    let copy = c.b.create_buffer(&copy).expect("create_buffer");
    // `held::agree` looks at the bindings before each draw, those that capture among them.
    for round in 0..3 {
        c.b.write_buffer(&c.out, 0, &[9; 48], WriteMode::Ordered);
        let calls = c.capture(Topology::TriangleList, 3, 48, false);
        let unbound = format!(
            "bind_buffer_base({}, 0, 0)",
            gles::TRANSFORM_FEEDBACK_BUFFER
        );
        assert_eq!(count(&calls, &unbound), 1, "{round}: {calls:?}");
        let begun = calls
            .iter()
            .position(|c| c.starts_with("begin_transform_feedback("))
            .expect("a capture");
        for target in [
            gles::ARRAY_BUFFER,
            gles::COPY_READ_BUFFER,
            gles::COPY_WRITE_BUFFER,
        ] {
            let bind = format!("bind_buffer({target}, ");
            let mut before = calls[..begun].iter().rev();
            let last = before.find(|c| c.starts_with(&bind));
            assert_eq!(last, Some(&format!("{bind}0)")), "{round}: {calls:?}");
        }
        c.b.copy_buffer(&c.out, 0, &copy, 0, 48);
        let mut got = [0; 48];
        let source = ReadSource::Buffer {
            buffer: &copy,
            offset: 0,
            size: 48,
        };
        c.b.read_back_now(&source, &mut got).expect("read_back_now");
        let corner = |x: f32, y: f32| floats(&[x, y, 0.5, 1.0]);
        let want = [corner(-1.0, -1.0), corner(3.0, -1.0), corner(-1.0, 3.0)];
        assert_eq!(got[..], want.concat(), "{round}");
        c.clear();
        assert_eq!(c.picture(), [0, 0, 0, 255], "{round}");
    }
    assert_eq!(c.b.status(), DeviceStatus::Ok);
}

/// A context that draws into four colour targets, all OpenGL ES 3.0 promises, is told the blending and write masks of
/// those four alone, whatever a block says of the others: one by one where they differ, and at once where they agree.
#[test]
fn a_blend_block_reaches_the_targets_the_context_has_and_no_other() {
    use crate::kept::{Draw, draw};
    const TARGETS: usize = 4;
    let four = (gles::MAX_DRAW_BUFFERS, TARGETS as i32);
    let mut b = recorded_on(|gl| gl.answers.borrow_mut().extend([four]));
    assert_eq!(b.caps().limits.color_targets, TARGETS as u32);
    let text = "struct O {
            @location(0) a: vec4<f32>, @location(1) b: vec4<f32>, @location(2) c: vec4<f32>, @location(3) d: vec4<f32>,
        }
        @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> { return vec4<f32>(p, 0.5, 1.0); }
        @fragment fn fs() -> O { let w = vec4<f32>(1.0); return O(w, w, w, w); }";
    let vs = shader(&mut b, text, "vs", ShaderStage::Vertex);
    let fs = shader(&mut b, text, "fs", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &fs);
    let (_, depth_stencil, raster) = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let targets = [(); TARGETS].map(|()| layer_target(&mut b, Format::Rgba8Unorm, 1));
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    let channels = [
        ColorWrites::R,
        ColorWrites::G,
        ColorWrites::B,
        ColorWrites::A,
    ];
    // Each target its own channel, every other one blended.
    let apart = |i: usize| RenderTargetBlend {
        blend: (i % 2 == 1).then_some((add, add)),
        writes: channels[i % 4],
    };
    // The context's four alike, the others written nowhere.
    let alike = |i: usize| RenderTargetBlend {
        blend: None,
        writes: if i < TARGETS {
            ColorWrites::all()
        } else {
            ColorWrites::empty()
        },
    };
    let mut drawn = |targets_of: &dyn Fn(usize) -> RenderTargetBlend| {
        let blend = b.create_blend(&BlendDesc {
            targets: core::array::from_fn(targets_of),
            same_for_all: false,
            alpha_to_coverage: false,
            logic_op: None,
        });
        let blocks = (
            blend.expect("create_blend"),
            depth_stencil.clone(),
            raster.clone(),
        );
        let mut pass = colour_pass(&targets[0].1, None);
        for (slot, (_, view)) in pass.colors.iter_mut().zip(&targets) {
            *slot = Some(ColorAttachment {
                view,
                depth_slice: 0,
                resolve: None,
                load: LoadOp::Clear([0; 4]),
                store: StoreOp::Store,
            });
        }
        let calls = calls_of(&mut b, |b| {
            b.begin_pass(&pass);
            let d = Draw {
                program: &p,
                blocks: &blocks,
                layout: &layout,
                vertices: &vertices,
                set: None,
                size: 2,
            };
            draw(b, &d);
            b.end_pass();
        });
        let one_by_one: Vec<String> = calls.into_iter().filter(|c| c.contains("i_oes(")).collect();
        let shown = targets
            .each_ref()
            .map(|(t, _)| texel(&mut b, t, 0, false, 4));
        assert_eq!(b.status(), DeviceStatus::Ok);
        (one_by_one, shown)
    };
    let (calls, shown) = drawn(&apart);
    let own = |i: usize| (0..4).map(|c| 255 * u8::from(c == i)).collect::<Vec<u8>>();
    assert_eq!(shown, core::array::from_fn(own));
    let (blend, one) = (gles::BLEND, gles::ONE);
    let want: Vec<String> = (0..TARGETS)
        .flat_map(|i| {
            let mask = [0, 1, 2, 3].map(|c| (c == i).to_string()).join(", ");
            let blended = [
                format!("enablei_oes({blend}, {i})"),
                format!("blend_func_separatei_oes({i}, {one}, {one}, {one}, {one})"),
            ];
            let blended = blended.into_iter().filter(move |_| i % 2 == 1);
            blended.chain([format!("color_maski_oes({i}, {mask})")])
        })
        .collect();
    assert_eq!(calls, want);
    let (calls, shown) = drawn(&alike);
    assert_eq!(shown, [(); TARGETS].map(|()| vec![255; 4]));
    assert_eq!(calls, Vec::<String>::new());
}

/// The library is taken from the folder named, whichever was opened before: one without the library gives none, though the
/// system's is open, and the system's is still given after it.
#[test]
fn a_folder_without_the_egl_library_gives_none() {
    let library = |folder: Option<&str>| crate::platform::library(folder.map(std::path::Path::new));
    let empty = concat!(env!("CARGO_MANIFEST_DIR"), "/tests");
    let opened = [None, Some(empty), None].map(|folder| library(folder).is_ok());
    assert_eq!(opened, [true, false, true]);
}

/// Rows are read and written without gaps between them, whatever their bytes come to: three texels of one byte a row.
#[test]
fn rows_of_three_bytes_move_without_gaps() {
    let mut b = recorded();
    let both = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let t = texture(&mut b, Format::R8Unorm, 3, 1, 1, both);
    let whole = Extent {
        width: 3,
        height: 3,
        depth_or_layers: 1,
    };
    let texels = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    b.write_texture(
        &region_at(&t, 0, 0),
        whole,
        &texels,
        3,
        3,
        WriteMode::Ordered,
    );
    assert_eq!(read_now(&mut b, region_at(&t, 0, 0), whole, 9), texels);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A clear longer than the block its pattern is written in reaches the vertices and the indices of a twin alike.
#[test]
fn a_long_clear_reaches_both_buffers_of_a_twin() {
    let mut b = recorded();
    let copies = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let twin = buffer(
        &mut b,
        &[0xee; 640],
        copies | BufferUsage::INDEX | BufferUsage::VERTEX,
    );
    let mut want = vec![0xee; 640];
    b.clear_buffer(&twin, 8, 600, &[1, 2, 3, 4]);
    for (at, byte) in want[8..608].iter_mut().enumerate() {
        *byte = [1, 2, 3, 4][at % 4];
    }
    for kind in [BufferUsage::INDEX, BufferUsage::VERTEX] {
        let into = buffer(&mut b, &[0; 640], copies | kind);
        b.copy_buffer(&twin, 0, &into, 0, 640);
        let mut got = vec![0; 640];
        let source = ReadSource::Buffer {
            buffer: &into,
            offset: 0,
            size: 640,
        };
        b.read_back_now(&source, &mut got).expect("read_back_now");
        assert_eq!(got, want, "{kind:?}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Indices copied into a twin from a buffer of vertices are the ones its next draw takes; a read of the twin's vertices,
/// which the copy reached, waits for nothing. Once brought up to date nothing is behind, nor once the twin is gone.
#[test]
fn a_draw_from_a_twin_takes_the_indices_copied_into_its_vertices() {
    for restart in [false, true] {
        a_draw_takes_the_indices_copied(restart);
    }
}

/// A strip that restarts or not, which GL draws as it is or whose indices are read first for the value GL restarts at.
fn a_draw_takes_the_indices_copied(restart: bool) {
    use wcontainers_gpu::slow::SlowPath;
    let mut c = Capture::new(&COVERING);
    let indices = |of: [u32; 3]| -> Vec<u8> { of.iter().flat_map(|i| i.to_le_bytes()).collect() };
    let twin = buffer(
        &mut c.b,
        &indices([0; 3]),
        BufferUsage::INDEX | BufferUsage::VERTEX | BufferUsage::COPY_SRC,
    );
    let source = buffer(
        &mut c.b,
        &indices([0, 1, 2]),
        BufferUsage::VERTEX | BufferUsage::COPY_SRC,
    );
    c.b.copy_buffer(&source, 0, &twin, 0, 12);
    assert_eq!(c.b.stale_buffers, 1);
    let refreshed = SlowPath::IndexTwinReadBack as usize;
    let before = c.b.slow_paths().counts[refreshed];
    let mut held = [0; 12];
    let read = ReadSource::Buffer {
        buffer: &twin,
        offset: 0,
        size: 12,
    };
    c.b.read_back_now(&read, &mut held).expect("read_back_now");
    assert_eq!(held[..], indices([0, 1, 2])[..]);
    assert_eq!(c.b.slow_paths().counts[refreshed], before);
    c.clear();
    let Capture {
        b,
        program,
        blocks,
        layout,
        vertices,
        tv,
        ..
    } = &mut c;
    let streams = [Some(VertexBinding {
        buffer: &*vertices,
        offset: 0,
    })];
    let range = DrawRange::Indexed {
        first: 0,
        count: 3,
        base_vertex: 0,
        first_instance: 0,
        instances: 1,
    };
    let drawn = DrawCall {
        index: Some(IndexBinding {
            buffer: &twin,
            offset: 0,
            format: IndexFormat::U32,
        }),
        restart,
        ..call(
            program,
            blocks,
            layout,
            &streams,
            Topology::TriangleStrip,
            range,
        )
    };
    b.begin_pass(&colour_pass(tv, None));
    b.draw(&drawn);
    b.end_pass();
    assert_eq!(c.picture(), [255, 0, 0, 255], "restart {restart}");
    assert_eq!(c.b.slow_paths().counts[refreshed], before + 1);
    assert_eq!(c.b.stale_buffers, 0);
    c.b.copy_buffer(&source, 0, &twin, 0, 12);
    assert_eq!(c.b.stale_buffers, 1);
    c.b.destroy(wcontainers_gpu::Object::Buffer(twin));
    assert_eq!(c.b.stale_buffers, 0);
    assert_eq!(c.b.status(), DeviceStatus::Ok);
}

/// A capture into a twin whose vertices are behind its indices keeps the bytes past what it writes: those copied in.
#[test]
fn a_capture_into_a_twin_keeps_the_bytes_copied_before_it() {
    let mut c = Capture::new(&COVERING);
    let copies = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let both = BufferUsage::INDEX | BufferUsage::VERTEX;
    c.out = buffer(&mut c.b, &[0; 256], copies | both | BufferUsage::CAPTURE);
    let source = buffer(&mut c.b, &[7; 256], copies | BufferUsage::INDEX);
    c.b.copy_buffer(&source, 0, &c.out, 0, 256);
    assert_eq!(c.b.stale_buffers, 1);
    c.capture(Topology::PointList, 1, 16, false);
    let mut held = [0; 256];
    let read = ReadSource::Buffer {
        buffer: &c.out,
        offset: 0,
        size: 256,
    };
    c.b.read_back_now(&read, &mut held).expect("read_back_now");
    let captured = floats(&[COVERING[0], COVERING[1]]);
    assert!(
        held[..16].windows(4).any(|w| w == &captured[..4]),
        "{held:?}"
    );
    assert_eq!(held[16..], [7; 240]);
    assert_eq!(c.b.status(), DeviceStatus::Ok);
}

/// Draws WebGL cannot place lose the device with the reason and draw nothing: 32-bit indices lowered by one below the
/// largest base vertex, and a base vertex before the stream's first byte. So does one whose indices, to be read first
/// for the value GL restarts at, GL does not give back.
#[test]
fn a_draw_webgl_cannot_place_loses_the_device() {
    let words = |of: [u32; 3]| -> Vec<u8> { of.iter().flat_map(|i| i.to_le_bytes()).collect() };
    for (indices, base_vertex, unread, reason) in [
        (
            [u32::MAX, 1, 2],
            i32::MAX,
            false,
            "webgl: not built yet: a draw without restart whose lowered 32-bit indices need a base vertex past \
             2^31 - 1",
        ),
        (
            [1, 2, 3],
            -1,
            false,
            "webgl: not built yet: negative stream offsets after the base vertex",
        ),
        ([u32::MAX, 1, 2], 1, true, ""),
    ] {
        let mut c = Capture::new(&COVERING);
        let held = buffer(&mut c.b, &words(indices), BufferUsage::INDEX);
        c.b.gl.no_reads.set(unread);
        let Capture {
            b,
            program,
            blocks,
            layout,
            vertices,
            tv,
            ..
        } = &mut c;
        let streams = [Some(VertexBinding {
            buffer: &*vertices,
            offset: 0,
        })];
        let range = DrawRange::Indexed {
            first: 0,
            count: 3,
            base_vertex,
            first_instance: 0,
            instances: 1,
        };
        let topology = Topology::TriangleList;
        let drawn = DrawCall {
            index: Some(IndexBinding {
                buffer: &held,
                offset: 0,
                format: IndexFormat::U32,
            }),
            ..call(program, blocks, layout, &streams, topology, range)
        };
        b.begin_pass(&colour_pass(tv, None));
        let calls = calls_of(b, |b| b.draw(&drawn));
        assert_eq!(count(&calls, "draw_elements"), 0, "{reason}");
        assert_eq!(b.last_log(), reason);
        assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
    }
}

/// A call that names an object already destroyed loses the device.
#[test]
fn a_call_on_a_destroyed_object_loses_the_device() {
    let gone = |b: &mut Recorded| {
        assert_eq!(b.last_log(), format!("webgl: invalid: {}", GpuError::GONE));
        assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
    };
    let mut b = recorded();
    let (t, _) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    b.destroy(wcontainers_gpu::Object::Texture(t.clone()));
    let region = TextureRegion {
        texture: &t,
        mip: 0,
        layer: 0,
        origin: Origin { x: 0, y: 0, z: 0 },
        stencil: false,
    };
    let one = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 1,
    };
    b.write_texture(&region, one, &[0; 4], 4, 1, WriteMode::Ordered);
    gone(&mut b);
    for asked in [false, true] {
        let mut b = recorded();
        let held = buffer(&mut b, &[7; 4], BufferUsage::COPY_SRC);
        let bytes = ReadSource::Buffer {
            buffer: &held,
            offset: 0,
            size: 4,
        };
        let back = b.read_back(&bytes).expect("read_back");
        let again = back.clone();
        b.finish_read(back, &mut [0; 4]);
        match asked {
            true => assert_eq!(b.read_state(&again), ReadState::Ready),
            false => b.wait_read(&again),
        }
        gone(&mut b);
    }
}

/// Without `noperspective` a linear value goes evenly across the screen too, carried by w.
#[test]
fn a_linear_value_crosses_evenly_without_noperspective() {
    let b = recorded_with(&[crate::platform::NOPERSPECTIVE_INTERPOLATION], &[]);
    wcontainers_gpu_conformance::a_linear_value_crosses_the_screen_evenly(b);
}

/// Draws alike but for their topology are each drawn as theirs, lines among them.
#[test]
fn draws_of_lines_are_none_of_another_topology() {
    let b = recorded_with(&[], &[]);
    wcontainers_gpu_conformance::draws_alike_but_for_their_topology_are_each_drawn_as_theirs_with_lines(b);
}

/// A clear of a buffer of indices says where the largest index may lie: in each byte cleared to ones, a lone one too, and in
/// none of those cleared to zeros.
#[test]
fn a_clear_says_where_the_largest_index_may_lie() {
    let mut b = recorded();
    let usage = BufferUsage::INDEX | BufferUsage::COPY_SRC;
    let indices = buffer(&mut b, &[0; 8], usage);
    let may_hold = |b: &Recorded| {
        let held = crate::held(&b.objects.buffers, indices.0).expect("not destroyed");
        let maxima = held.maxima.borrow();
        core::array::from_fn(|at| maxima.may_hold(IndexFormat::U8, at as u64..at as u64 + 1))
    };
    b.clear_buffer(&indices, 3, 1, &[0xff]);
    b.clear_buffer(&indices, 5, 2, &[0xff]);
    assert_eq!(
        may_hold(&b),
        [false, false, false, true, false, true, true, false]
    );
    b.clear_buffer(&indices, 2, 2, &[0]);
    b.clear_buffer(&indices, 6, 1, &[0]);
    assert_eq!(
        may_hold(&b),
        [false, false, false, false, false, true, false, false]
    );
    // GL copies what is past the pattern's first bytes.
    let long = buffer(&mut b, &[0; 1000], usage);
    b.clear_buffer(&long, 0, 999, &[0xff]);
    let held = crate::held(&b.objects.buffers, long.0).expect("not destroyed");
    let last = [998, 999].map(|at| held.maxima.borrow().may_hold(IndexFormat::U8, at..at + 1));
    assert_eq!(last, [true, false]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A pass that only reads its depth, or its stencil, has the texture copied once, before the first draw that reads it,
/// whatever draws do after, and again after a write into it, not into another; one whose draws read another texture, or
/// that writes both, has no copy made, nor has one whose draws read the stencil where WEBGL_stencil_texturing is absent: they
/// read it from a texture of its own. No draw has the attached texture itself bound, which a browser would refuse, and the
/// copy goes with the pass. The attached level is the second of three, read through a view of all of them which stands between
/// two others in its set. Where GL gives no texture to copy into, the draw loses the device for want of memory.
#[test]
fn what_a_pass_only_reads_is_copied_once_where_a_draw_reads_it() {
    for stencil_texturing in [true, false] {
        only_reads(stencil_texturing);
    }
}

fn only_reads(stencil_texturing: bool) {
    use wcontainers_gpu::slow::SlowPath;
    const LOADED: &str = "
@group(0) @binding(32) var before: texture_2d<f32>;
@group(0) @binding(33) var d: texture_depth_2d;
@group(0) @binding(34) var s: texture_2d<u32>;
@group(0) @binding(35) var after: texture_2d<f32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> { return vec4<f32>(p, 0.5, 1.0); }
@fragment fn depth(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(textureLoad(d, vec2<i32>(at.xy), 1), 0.0, beside(), 1.0);
}
fn beside() -> f32 {
    return textureLoad(before, vec2<i32>(0), 0).r + textureLoad(after, vec2<i32>(0), 0).r;
}
@fragment fn stencil(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, f32(textureLoad(s, vec2<i32>(at.xy), 1).r) / 255.0, beside(), 1.0);
}";
    /// The first texture is the attached one, the second another.
    #[derive(Clone, Copy, Debug)]
    enum Step {
        DrawDepth(usize),
        DrawStencil(usize),
        /// Depth 0.75.
        Write(usize),
    }
    use Step::{DrawDepth, DrawStencil, Write};
    let mut b = recorded();
    match stencil_texturing {
        true => b.extensions.insert("WEBGL_stencil_texturing"),
        false => b.extensions.remove("WEBGL_stencil_texturing"),
    };
    let vs = shader(&mut b, LOADED, "vs", ShaderStage::Vertex);
    let programs = ["depth", "stencil"].map(|entry| {
        let fs = shader(&mut b, LOADED, entry, ShaderStage::Fragment);
        program(&mut b, &vs, &fs)
    });
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let usage = TextureUsage::RENDER | TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let format = Format::Depth24PlusStencil8;
    let beside = [10u8, 20].map(|red| {
        let t = texture(&mut b, Format::Rgba8Unorm, 1, 1, 1, usage);
        let one = Extent {
            width: 1,
            height: 1,
            depth_or_layers: 1,
        };
        let texel = [red, 0, 0, 255];
        b.write_texture(&region_at(&t, 0, 0), one, &texel, 4, 1, WriteMode::Ordered);
        view(&mut b, &t, Format::Rgba8Unorm, (0, 1))
    });
    let made = [(0.25f32, 7u8), (0.75, 9)].map(|(depth, stencil)| {
        let t = texture(&mut b, format, 4, 3, 1, usage);
        // The levels around the second hold others.
        let levels = [(0.1, 1), (depth, stencil), (0.9, 2)];
        let [_, v, _] = [0, 1, 2].map(|mip| {
            let v = view(&mut b, &t, format, (mip, 1));
            let (depth, stencil) = levels[mip as usize];
            let cleared = LoadOp::Clear(f32::to_bits(depth));
            b.begin_pass(&depth_pass(&v, Some(cleared), Some(LoadOp::Clear(stencil))));
            b.end_pass();
            v
        });
        let sets = [false, true].map(|stencil| {
            let desc = TextureViewDesc {
                format,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 3,
                base_layer: 0,
                layer_count: 1,
                stencil,
            };
            let v = b.create_view(&t, &desc).expect("create_view");
            let entries = [
                (32, &beside[0]),
                (33 + u32::from(stencil), &v),
                (35, &beside[1]),
            ];
            let entries = entries.map(|(binding, view)| BindingEntry {
                binding,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(view),
            });
            b.create_binding_set(&entries).expect("create_binding_set")
        });
        (t, v, sets)
    });
    let held = crate::held(&b.objects.textures, made[0].0.0).expect("not destroyed");
    let attached_name = f64::from(held.tex().expect("a texture"));
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let target = texture(&mut b, Format::Rgba8Unorm, 2, 1, 1, usage);
    let tv = view(&mut b, &target, Format::Rgba8Unorm, (0, 1));
    let stencil_copies = u64::from(stencil_texturing);
    // Whether the pass only reads the depth, and the stencil; what it does; the copies made; the last draw's colour.
    let cases: [([bool; 2], &[Step], u64, [u8; 2]); 8] = [
        ([true, false], &[DrawDepth(0), DrawDepth(0)], 1, [64, 0]),
        (
            [false, true],
            &[DrawStencil(0), DrawStencil(0)],
            stencil_copies,
            [0, 7],
        ),
        ([true, true], &[DrawDepth(1), DrawDepth(0)], 1, [64, 0]),
        (
            [true, true],
            &[DrawStencil(0), DrawDepth(1)],
            stencil_copies,
            [191, 0],
        ),
        ([true, true], &[DrawDepth(1)], 0, [191, 0]),
        ([false, false], &[DrawStencil(1)], 0, [0, 9]),
        (
            [true, true],
            &[DrawDepth(0), Write(1), DrawDepth(0)],
            1,
            [64, 0],
        ),
        (
            [true, true],
            &[DrawDepth(0), Write(0), DrawDepth(0)],
            2,
            [191, 0],
        ),
    ];
    for (read_only, steps, copies, [red, green]) in cases {
        let what = format!("{stencil_texturing}, only read: {read_only:?}, {steps:?}");
        let before = b.slow_paths().counts[SlowPath::UsageScopeCopied as usize];
        let mut pass = colour_pass(&tv, None);
        pass.depth = Some(DepthAttachment {
            view: &made[0].1,
            depth: Some(AspectOps {
                load: LoadOp::Load,
                store: StoreOp::Store,
                read_only: read_only[0],
            }),
            stencil: Some(AspectOps {
                load: LoadOp::Load,
                store: StoreOp::Store,
                read_only: read_only[1],
            }),
        });
        b.begin_pass(&pass);
        let mut gone = 0;
        for step in steps {
            let (of, aspect) = match *step {
                DrawDepth(of) => (of, 0),
                DrawStencil(of) => (of, 1),
                Write(of) => {
                    let depth = 0xc0_0000u32.to_le_bytes().repeat(4);
                    let whole = Extent {
                        width: 2,
                        height: 2,
                        depth_or_layers: 1,
                    };
                    let region = region_at(&made[of].0, 1, 0);
                    let calls = calls_of(&mut b, |b| {
                        b.write_texture(&region, whole, &depth, 8, 2, WriteMode::Ordered);
                    });
                    // One of them is the texture the depth written goes through.
                    gone += count(&calls, "delete_textures(") - 1;
                    continue;
                }
            };
            let drawn = crate::kept::Draw {
                program: &programs[aspect],
                blocks: &blocks,
                layout: &layout,
                vertices: &vertices,
                set: Some(&made[of].2[aspect]),
                size: 2,
            };
            let calls = calls_of(&mut b, |b| crate::kept::draw(b, &drawn));
            let bound = calls.iter().filter(|c| c.starts_with("bind_texture("));
            let bound: Vec<f64> = bound.map(|c| numbers(c)[1]).collect();
            assert!(!bound.contains(&attached_name), "{what}: {calls:?}");
        }
        let ended = calls_of(&mut b, |b| b.end_pass());
        gone += count(&ended, "delete_textures(");
        let made = b.slow_paths().counts[SlowPath::UsageScopeCopied as usize] - before;
        assert_eq!((made, gone as u64), (copies, copies), "{what}");
        assert_eq!(
            texel(&mut b, &target, 0, false, 4),
            [red, green, 30, 255],
            "{what}"
        );
        assert_eq!(b.status(), DeviceStatus::Ok, "{what}");
    }
    let mut pass = colour_pass(&tv, None);
    pass.depth = Some(DepthAttachment {
        view: &made[0].1,
        depth: Some(AspectOps {
            load: LoadOp::Load,
            store: StoreOp::Store,
            read_only: true,
        }),
        stencil: Some(AspectOps {
            load: LoadOp::Load,
            store: StoreOp::Store,
            read_only: true,
        }),
    });
    b.begin_pass(&pass);
    b.gl.none_of.set(Some("textures"));
    crate::kept::draw(
        &mut b,
        &crate::kept::Draw {
            program: &programs[0],
            blocks: &blocks,
            layout: &layout,
            vertices: &vertices,
            set: Some(&made[0].2[0]),
            size: 2,
        },
    );
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::OutOfMemory));
}

/// A stencil view is made of a texture that holds depth and stencil, and refused of one that holds no stencil.
#[test]
fn a_stencil_view_is_of_a_texture_with_stencil() {
    let mut b = recorded();
    let usage = TextureUsage::RENDER | TextureUsage::SAMPLE;
    for (format, made) in [
        (Format::Depth24PlusStencil8, true),
        (Format::Depth24Plus, false),
        (Format::Rgba8Unorm, false),
    ] {
        let t = texture(&mut b, format, 1, 1, 1, usage);
        let view = b.create_view(
            &t,
            &TextureViewDesc {
                format,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: true,
            },
        );
        assert_eq!(view.is_ok(), made, "{format:?}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Without independent blending a block whose targets differ is refused, whichever target it is that differs.
#[test]
fn a_block_whose_targets_differ_needs_independent_blending() {
    let mut b = recorded();
    b.caps.features -= Features::INDEPENDENT_BLEND;
    let target = |writes| RenderTargetBlend {
        blend: None,
        writes,
    };
    for differs in 0..wcontainers_gpu::MAX_COLOR_TARGETS {
        let mut desc = BlendDesc {
            targets: [target(ColorWrites::all()); wcontainers_gpu::MAX_COLOR_TARGETS],
            same_for_all: false,
            alpha_to_coverage: false,
            logic_op: None,
        };
        assert!(b.create_blend(&desc).is_ok());
        desc.targets[differs] = target(ColorWrites::empty());
        let absent = Some(GpuError::Absent(Features::INDEPENDENT_BLEND));
        assert_eq!(b.create_blend(&desc).err(), absent, "target {differs}");
        desc.same_for_all = true;
        assert!(b.create_blend(&desc).is_ok(), "target {differs}");
    }
}

/// A context whose blits lose a bit of a 32-bit float is found out by the probe, and its floats are copied by other routes.
#[test]
fn a_context_whose_blits_lose_bits_blits_no_floats() {
    // The program reading the blitted texels as bits finds the lowest one lost.
    let mut lossy = recorded_on(|gl| {
        let lost = ("floatBitsToUint(v)", "(floatBitsToUint(v) & 0xfffffffeu)");
        gl.sources.borrow_mut().push(lost);
    });
    assert_eq!((lossy.float_blits, recorded().float_blits), (false, true));
    assert_eq!(lossy.status(), DeviceStatus::Ok);
}

/// Without `noperspective` a picture still has its first row at the top.
#[test]
fn a_picture_is_upright_without_noperspective() {
    let mut b = recorded_with(&[crate::platform::NOPERSPECTIVE_INTERPOLATION], &[]);
    // Above the middle of a 2 by 2 target's first column.
    let top = floats(&[-1.0, 1.0, 3.0, 1.0, -1.0, -0.2]);
    let vertices = buffer(&mut b, &top, BufferUsage::VERTEX);
    let (t, tv) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    let vs = shader(&mut b, crate::kept::POSITIONS, "vs", ShaderStage::Vertex);
    let red = shader(&mut b, crate::kept::POSITIONS, "red", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &red);
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    b.begin_pass(&colour_pass(&tv, None));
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
    assert_eq!(texel(&mut b, &t, 0, false, 4), [255, 0, 0, 255]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A program GL has no name for is not made, for want of memory; so is the variant of one that captures.
#[test]
fn a_program_gl_has_no_name_for_is_not_made() {
    let mut b = recorded();
    let vs = shader(&mut b, crate::kept::POSITIONS, "vs", ShaderStage::Vertex);
    b.gl.none_of.set(Some("programs"));
    let made = b.create_program(&wcontainers_gpu::shader::Program::Render {
        vertex: &vs,
        fragment: None,
    });
    assert_eq!(made.err(), Some(GpuError::OutOfMemory));
    let mut b = recorded();
    let p = passed_on_program(&mut b);
    b.gl.none_of.set(Some("programs"));
    let (answer, _) = passed_on(&mut b, &p, VertexFormat::Unorm8x4);
    assert_eq!(answer, Err(GpuError::OutOfMemory));
}

/// A device keeps back the uniform blocks its programs cannot use: two of those GL counts a stage.
#[test]
fn a_device_counts_the_uniform_blocks_a_program_can_use() {
    use wcontainers_opengl_es::OpenGlEs;
    let b = crate::kept::device();
    let of = |name| {
        let mut count = [0];
        b.gl.get_integerv(name, &mut count);
        count[0]
    };
    let blocks = of(gles::MAX_VERTEX_UNIFORM_BLOCKS).min(of(gles::MAX_FRAGMENT_UNIFORM_BLOCKS));
    let taken = |unusable| {
        let caps = crate::caps::caps(&b.gl, unusable, &b.extensions, &b.renderer);
        caps.limits.uniform_buffers_per_stage
    };
    // OpenGL ES 3.0 promises twelve.
    let blocks = u32::try_from(blocks).expect("a count");
    assert!(blocks >= 12);
    assert_eq!([taken(0), taken(2)], [blocks, blocks - 2]);
    assert_eq!(b.caps.limits.uniform_buffers_per_stage, blocks - 2);
}

/// What one draw found among its indices is known of those alone: after a draw of the last three, which hold no value GL
/// restarts at, one of the three before them, which do, still draws its triangle.
#[test]
fn what_a_draw_reads_of_its_indices_is_known_of_those_alone() {
    let mut c = Capture::new(&COVERING);
    let largest = u16::MAX;
    // Vertices 2, 1 and 0, from the largest index down by a base vertex and from the one below it.
    let numbers = [0, 0, 0, largest, largest - 1, largest - 2];
    let numbers = numbers
        .into_iter()
        .chain((1..=3).map(|n| largest - n))
        .chain([0]);
    let bytes: Vec<u8> = numbers.flat_map(u16::to_le_bytes).collect();
    let copies = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let given = buffer(&mut c.b, &bytes, copies | BufferUsage::INDEX);
    // The stream starts so far into its buffer that the base vertices stay inside it.
    let before = vec![0; usize::from(largest) * 8];
    let stream = [before.clone(), floats(&COVERING)].concat();
    let vertices = buffer(&mut c.b, &stream, BufferUsage::VERTEX);
    // The back end knows nothing of indices copied on the GPU.
    let indices = buffer(&mut c.b, &[0; 20], copies | BufferUsage::INDEX);
    c.b.copy_buffer(&given, 0, &indices, 0, 20);
    for (first, below) in [(6, 3), (3, 2)] {
        c.clear();
        let Capture {
            b,
            program,
            blocks,
            layout,
            tv,
            ..
        } = &mut c;
        let streams = [Some(VertexBinding {
            buffer: &vertices,
            offset: before.len() as u64,
        })];
        let range = DrawRange::Indexed {
            first,
            count: 3,
            base_vertex: below - i32::from(largest),
            first_instance: 0,
            instances: 1,
        };
        let topology = Topology::TriangleList;
        let drawn = DrawCall {
            index: Some(IndexBinding {
                buffer: &indices,
                offset: 0,
                format: IndexFormat::U16,
            }),
            ..call(program, blocks, layout, &streams, topology, range)
        };
        b.begin_pass(&colour_pass(tv, None));
        b.draw(&drawn);
        b.end_pass();
        assert_eq!(c.picture(), [255, 0, 0, 255], "from index {first}");
    }
    assert_eq!(c.b.status(), DeviceStatus::Ok);
}

/// A read back of a twin whose indices alone a copy reached gives the bytes copied, each read as they are then: at once, and
/// recorded for later.
#[test]
fn a_read_of_a_twin_gives_the_bytes_copied_into_its_indices() {
    let mut b = recorded();
    let copies = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let both = BufferUsage::INDEX | BufferUsage::VERTEX;
    for (n, at_once) in [true, false].into_iter().enumerate() {
        let twin = buffer(&mut b, &[1; 16], copies | both);
        let source = buffer(&mut b, &[5; 16], copies | BufferUsage::INDEX);
        b.copy_buffer(&source, 0, &twin, 4, 8);
        assert_eq!(b.stale_buffers, 1, "{n}");
        let read = ReadSource::Buffer {
            buffer: &twin,
            offset: 0,
            size: 16,
        };
        let mut held = [0; 16];
        if at_once {
            b.read_back_now(&read, &mut held).expect("read_back_now");
        } else {
            let later = b.read_back(&read).expect("read_back");
            b.submit();
            b.wait_read(&later);
            b.finish_read(later, &mut held);
        }
        assert_eq!(
            held,
            [1, 1, 1, 1, 5, 5, 5, 5, 5, 5, 5, 5, 1, 1, 1, 1],
            "{n}"
        );
        assert_eq!(b.stale_buffers, 0, "{n}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Indices past the end of their buffer are refused by name where the back end reads them itself.
#[test]
fn indices_read_past_their_buffers_end_are_refused() {
    let mut c = Capture::new(&COVERING);
    let index = buffer(&mut c.b, &[0; 6], BufferUsage::INDEX);
    let range = |count| DrawRange::Indexed {
        first: 0,
        count,
        base_vertex: 0,
        first_instance: 0,
        instances: 1,
    };
    let mut taken =
        |count| capture_with(&mut c, Topology::PointList, Some(&index), range(count), 256);
    assert_eq!(taken(3), Ok(()));
    let past = GpuError::Invalid("indices past the end of the index buffer");
    assert_eq!(taken(4), Err(past));
    c.b.lost = Some(LossReason::Reset);
    let lost = capture_with(&mut c, Topology::PointList, None, range(3), 256);
    assert_eq!(lost, Err(GpuError::DeviceLost));
}

/// Without stencil texturing every stencil view of a texture, of whichever of its levels, reads one copy of its stencil, made
/// at the first and gone with the texture; another texture has its own.
#[test]
fn stencil_views_of_a_texture_share_one_copy() {
    let mut b = recorded_without(&["WEBGL_stencil_texturing"]);
    let usage = TextureUsage::RENDER | TextureUsage::SAMPLE;
    let format = Format::Depth24PlusStencil8;
    let textures = [(); 2].map(|()| texture(&mut b, format, 4, 3, 1, usage));
    let made = |b: &mut Recorded, of: usize, mip| {
        let seen = TextureViewDesc {
            format,
            dimension: ViewDimension::D2,
            base_mip: mip,
            mip_count: 1,
            base_layer: 0,
            layer_count: 1,
            stencil: true,
        };
        let calls = calls_of(b, |b| {
            b.create_view(&textures[of], &seen).expect("create_view");
        });
        (count(&calls, "gen_textures("), b.twins)
    };
    for (of, mip, want) in [
        (0, 1, (1, 1)),
        (0, 1, (0, 1)),
        (0, 2, (0, 1)),
        (1, 0, (1, 2)),
        (0, 0, (0, 2)),
        (1, 2, (0, 2)),
    ] {
        assert_eq!(made(&mut b, of, mip), want, "level {mip} of texture {of}");
    }
    let mut left = 2;
    for t in textures {
        b.destroy(wcontainers_gpu::Object::Texture(t));
        left -= 1;
        assert_eq!(b.twins, left);
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Depth written by a draw is written over the whole range, which the draw before it had narrowed.
#[test]
fn depth_written_by_a_draw_takes_the_whole_range() {
    let mut c = Capture::new(&COVERING);
    let usage = TextureUsage::RENDER | TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let depth = texture(&mut c.b, Format::Depth32Float, 1, 1, 1, usage);
    let from = buffer(&mut c.b, &floats(&[0.75]), BufferUsage::COPY_SRC);
    let narrow = [Viewport {
        min_depth: 0.25f32.to_bits(),
        max_depth: 0.5f32.to_bits(),
        ..ONE_TEXEL[0]
    }];
    let Capture {
        b,
        program,
        blocks,
        layout,
        vertices,
        tv,
        ..
    } = &mut c;
    let streams = [Some(VertexBinding {
        buffer: &*vertices,
        offset: 0,
    })];
    let range = DrawRange::Vertices {
        first: 0,
        count: 3,
        first_instance: 0,
        instances: 1,
    };
    let drawn = DrawCall {
        viewports: &narrow,
        ..call(
            program,
            blocks,
            layout,
            &streams,
            Topology::TriangleList,
            range,
        )
    };
    b.begin_pass(&colour_pass(tv, None));
    b.draw(&drawn);
    b.end_pass();
    let place = CopyBufferTexture {
        buffer: &from,
        offset: 0,
        row_pitch: 4,
        rows_per_layer: 1,
    };
    let one = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 1,
    };
    let calls = calls_of(b, |b| {
        b.copy_buffer_to_texture(&place, &region_at(&depth, 0, 0), one);
    });
    assert_eq!(count(&calls, "draw_arrays("), 1, "{calls:?}");
    assert_eq!(count(&calls, "depth_rangef(0.0, 1.0)"), 1, "{calls:?}");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// What breaks a rule loses the device, by a name that says which: a copy between formats of blocks of two sizes, a pass
/// ended while its query runs, and a write past a buffer's end.
#[test]
fn a_broken_rule_loses_the_device_by_its_name() {
    let both = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let one = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 1,
    };
    type Broken = fn(&mut Recorded, Extent, TextureUsage);
    let cases: [(&str, Broken); 3] = [
        ("whose blocks differ in size", |b, one, both| {
            let half = texture(b, Format::Rgba16Float, 1, 1, 1, both);
            let bytes = texture(b, Format::Rgba8Unorm, 1, 1, 1, both);
            b.copy_texture(&region_at(&half, 0, 0), &region_at(&bytes, 0, 0), one);
        }),
        (
            "a pass ended with its occlusion query running",
            |b, _, both| {
                let t = texture(b, Format::Rgba8Unorm, 1, 1, 1, both | TextureUsage::RENDER);
                let v = view(b, &t, Format::Rgba8Unorm, (0, 1));
                let set = b
                    .create_query_set(QueryKind::OcclusionAny, 1)
                    .expect("create_query_set");
                b.begin_pass(&query_pass(&set, &v));
                b.begin_query(0);
                b.end_pass();
            },
        ),
        ("past a buffer of 4", |b, _, _| {
            let bytes = buffer(b, &[0; 4], BufferUsage::COPY_DST);
            b.write_buffer(&bytes, 1, &[1; 4], WriteMode::Ordered);
        }),
    ];
    for (why, broken) in cases {
        let mut b = recorded();
        broken(&mut b, one, both);
        assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error), "{why}");
        assert!(b.last_log().contains(why), "{why}: {}", b.last_log());
    }
}

/// A vertex layout is refused where an attribute reads a stream it lacks, or lies past the locations a program has.
#[test]
fn a_layout_is_refused_for_a_stream_or_a_location_it_lacks() {
    // GL may have more: the back end's programs have sixteen.
    let mut b = recorded_with(&[], &[(gles::MAX_VERTEX_ATTRIBS, 32)]);
    let mut layout = |stream, location| {
        let mut desc = VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        };
        desc.streams[0] = Some(VertexStream {
            stride: 8,
            step: StepMode::Vertex,
        });
        desc.attributes[0] = Some(VertexAttribute {
            location,
            stream,
            offset: 0,
            format: VertexFormat::Float32x2,
        });
        b.create_vertex_layout(&desc).map(|_| ())
    };
    assert_eq!(layout(0, 15), Ok(()));
    let lacks = "an attribute names a stream the layout lacks";
    assert_eq!(layout(1, 0), Err(GpuError::Invalid(lacks)));
    let past = "an attribute at a location past the limit";
    assert_eq!(layout(0, 16), Err(GpuError::Invalid(past)));
}

/// A texture of a format the caps give no use is refused by name.
#[test]
fn a_texture_of_no_use_is_refused() {
    let mut b = recorded();
    b.caps.formats.uses[Format::R8Unorm as usize] = FormatUse::empty();
    let desc = TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::R8Unorm,
        width: 1,
        height: 1,
        depth_or_layers: 1,
        mip_levels: 1,
        samples: 1,
        usage: TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    };
    let none = GpuError::Invalid("webgl: the format has no capabilities here");
    assert_eq!(b.create_texture(&desc).map(|_| ()), Err(none));
}

/// One blend block draws into a target that lacks alpha, whose stored one it keeps at one, and then into one that has it.
#[test]
fn a_blend_block_writes_the_channels_each_target_has() {
    let mut b = recorded();
    let vs = shader(&mut b, crate::kept::POSITIONS, "vs", ShaderStage::Vertex);
    let red = shader(&mut b, crate::kept::POSITIONS, "red", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &red);
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let clear = [0.0f32, 0.0, 0.0, 0.0].map(f32::to_bits);
    for (format, want) in [
        (Format::Bgrx8Unorm, [0, 0, 255, 255]),
        (Format::Rgba8Unorm, [255, 0, 0, 255]),
        (Format::Bgrx8Unorm, [0, 0, 255, 255]),
    ] {
        let (target, tv) = layer_target(&mut b, format, 1);
        let mut pass = colour_pass(&tv, None);
        if let Some(a) = &mut pass.colors[0] {
            a.load = LoadOp::Clear(clear);
        }
        let calls = calls_of(&mut b, |b| {
            b.begin_pass(&pass);
            crate::kept::draw(
                b,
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
        });
        // The last mask before the draw: alpha is written only where the target has it.
        let masks: Vec<&String> = calls.iter().filter(|c| c.contains("color_mask")).collect();
        let alpha = format == Format::Rgba8Unorm;
        let last = masks
            .last()
            .unwrap_or_else(|| panic!("{format:?}: {calls:?}"));
        assert!(last.ends_with(&format!("{alpha})")), "{format:?}: {last}");
        assert_eq!(texel(&mut b, &target, 0, false, 4), want, "{format:?}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Targets loaded, not cleared, take each its own channels of one blend block, a pass after another.
#[test]
fn a_loaded_target_takes_its_own_channels() {
    let mut b = recorded();
    let vs = shader(&mut b, crate::kept::POSITIONS, "vs", ShaderStage::Vertex);
    let red = shader(&mut b, crate::kept::POSITIONS, "red", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &red);
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let formats = [Format::Bgrx8Unorm, Format::Rgba8Unorm, Format::Bgrx8Unorm];
    let targets = formats.map(|format| {
        let (target, tv) = layer_target(&mut b, format, 1);
        let mut pass = colour_pass(&tv, None);
        if let Some(a) = &mut pass.colors[0] {
            a.load = LoadOp::Clear([0; 4]);
        }
        b.begin_pass(&pass);
        b.end_pass();
        (target, tv)
    });
    for (_, tv) in &targets {
        let mut pass = colour_pass(tv, None);
        if let Some(a) = &mut pass.colors[0] {
            a.load = LoadOp::Load;
        }
        b.begin_pass(&pass);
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
    }
    let got = targets.map(|(target, _)| texel(&mut b, &target, 0, false, 4));
    let (bgrx, rgba) = ([0, 0, 255, 255], [255, 0, 0, 255]);
    assert_eq!(got, [bgrx, rgba, bgrx]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Levels GL makes are made of what views of the format's sRGB twin drew into the level above, each layer of its own.
#[test]
fn levels_are_made_of_what_an_srgb_view_drew() {
    let mut b = recorded();
    let desc = TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::Rgba8Unorm,
        width: 4,
        height: 4,
        depth_or_layers: 2,
        mip_levels: 3,
        samples: 1,
        usage: TextureUsage::RENDER | TextureUsage::SAMPLE | TextureUsage::COPY_SRC,
        cube: false,
        reinterpret: true,
    };
    let t = b.create_texture(&desc).expect("create_texture");
    let colours = [[0.0f32, 1.0, 1.0, 1.0], [1.0, 0.0, 1.0, 1.0]];
    for (layer, colour) in (0..).zip(colours) {
        let one = TextureViewDesc {
            format: Format::Rgba8UnormSrgb,
            dimension: ViewDimension::D2,
            base_mip: 0,
            mip_count: 1,
            base_layer: layer,
            layer_count: 1,
            stencil: false,
        };
        let tv = b.create_view(&t, &one).expect("create_view");
        let mut pass = colour_pass(&tv, None);
        if let Some(a) = &mut pass.colors[0] {
            a.load = LoadOp::Clear(colour.map(f32::to_bits));
        }
        b.begin_pass(&pass);
        b.end_pass();
    }
    let before = b.mipmaps_generated;
    b.generate_mips(&t, &desc, Format::Rgba8Unorm, 1..3, 0..2)
        .expect("generate_mips");
    assert_eq!(b.mipmaps_generated, before + 1, "by GL");
    let one = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 1,
    };
    for mip in 0..3 {
        for (layer, colour) in (0..).zip(colours) {
            let got = read_now(&mut b, region_at(&t, mip, layer), one, 4);
            assert_eq!(got, colour.map(|c| (c * 255.0) as u8), "{mip} {layer}");
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// What a view of the format's sRGB twin drew into a slice of a 3D texture is read from it, every level of it brought up to
/// date with the depth it has: 4 slices, 2 and 1.
#[test]
fn a_3d_texture_holds_what_an_srgb_view_drew() {
    let mut b = recorded();
    let desc = TextureDesc {
        dimension: TextureDimension::D3,
        format: Format::Rgba8Unorm,
        width: 4,
        height: 4,
        depth_or_layers: 4,
        mip_levels: 3,
        samples: 1,
        usage: TextureUsage::RENDER | TextureUsage::SAMPLE | TextureUsage::COPY_SRC,
        cube: false,
        reinterpret: true,
    };
    let t = b.create_texture(&desc).expect("create_texture");
    let seen = |mip| TextureViewDesc {
        format: Format::Rgba8UnormSrgb,
        dimension: ViewDimension::D3,
        base_mip: mip,
        mip_count: 1,
        base_layer: 0,
        layer_count: 1,
        stencil: false,
    };
    let clears = [
        (0, 3, [0.0f32, 1.0, 1.0, 1.0]),
        (2, 0, [1.0, 0.0, 0.0, 1.0]),
    ];
    for (mip, slice, colour) in clears {
        let tv = b.create_view(&t, &seen(mip)).expect("create_view");
        let mut pass = colour_pass(&tv, None);
        if let Some(a) = &mut pass.colors[0] {
            a.depth_slice = slice;
            a.load = LoadOp::Clear(colour.map(f32::to_bits));
        }
        b.begin_pass(&pass);
        b.end_pass();
    }
    let one = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 1,
    };
    for (mip, slice, colour) in clears {
        let mut region = region_at(&t, mip, 0);
        region.origin.z = slice;
        let source = ReadSource::Texture {
            region,
            extent: one,
        };
        let mut held = [0; 4];
        b.read_back_now(&source, &mut held).expect("read_back_now");
        assert_eq!(held, colour.map(|c| (c * 255.0) as u8), "level {mip}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A capture writes the vertices of whole primitives: of five, five points, four of lines and three of triangles, each into
/// a target of just their size; one a vertex smaller is refused.
#[test]
fn a_capture_holds_the_vertices_of_whole_primitives() {
    let corners: Vec<f32> = (0..10).map(|n| n as f32 / 16.0).collect();
    for (topology, whole) in [
        (Topology::PointList, 5),
        (Topology::LineList, 4),
        (Topology::TriangleList, 3),
    ] {
        let range = || DrawRange::Vertices {
            first: 0,
            count: 5,
            first_instance: 0,
            instances: 1,
        };
        let mut c = Capture::new(&corners);
        let small = capture_with(&mut c, topology, None, range(), 16 * (whole - 1));
        assert!(
            matches!(small, Err(GpuError::Invalid(_))),
            "{topology:?}: {small:?}"
        );
        let taken = capture_with(&mut c, topology, None, range(), 16 * whole);
        assert_eq!(taken, Ok(()), "{topology:?}");
        let mut held = [0; 256];
        let read = ReadSource::Buffer {
            buffer: &c.out,
            offset: 0,
            size: 256,
        };
        c.b.read_back_now(&read, &mut held).expect("read_back_now");
        // Each vertex's four floats begin with its corner's two.
        for (n, vertex) in held.as_chunks::<16>().0.iter().enumerate() {
            let want = match n < whole as usize {
                true => floats(&corners[2 * n..2 * n + 2]),
                false => vec![0; 8],
            };
            assert_eq!(vertex[..8], want, "{topology:?} vertex {n}");
        }
        assert_eq!(c.b.status(), DeviceStatus::Ok, "{topology:?}");
    }
}

/// The indices of a twin are the bytes a capture wrote into it, as its vertices are: a copy into a buffer of indices alone
/// takes them.
#[test]
fn a_capture_into_a_twin_reaches_its_indices() {
    let mut c = Capture::new(&[0.25, 0.5]);
    let copies = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let both = BufferUsage::INDEX | BufferUsage::VERTEX;
    c.out = buffer(&mut c.b, &[9; 256], copies | both | BufferUsage::CAPTURE);
    c.capture(Topology::PointList, 1, 16, false);
    let indices = buffer(&mut c.b, &[0; 256], copies | BufferUsage::INDEX);
    c.b.copy_buffer(&c.out, 0, &indices, 0, 256);
    let mut held = [[0; 256]; 2];
    for (buffer, held) in [&c.out, &indices].into_iter().zip(&mut held) {
        let read = ReadSource::Buffer {
            buffer,
            offset: 0,
            size: 256,
        };
        c.b.read_back_now(&read, held).expect("read_back_now");
    }
    assert_eq!(held[0][..8], floats(&[0.25, 0.5]));
    assert_eq!(held[0][16..], [9; 240]);
    assert_eq!(held[1], held[0]);
    assert_eq!(c.b.status(), DeviceStatus::Ok);
}

/// What is recorded is sent to the GPU at a submit and where queries are read, so that it is done without another call; a
/// fence once waited for is done without asking GL again; and a read back's wait asks GL.
#[test]
fn work_is_sent_where_it_is_waited_for() {
    let mut b = recorded();
    let mut fence = None;
    let submitted = calls_of(&mut b, |b| fence = Some(b.submit()));
    assert_eq!(count(&submitted, "flush("), 1, "{submitted:?}");
    let fence = fence.expect("a fence");
    b.wait_fence(&fence);
    let asked = calls_of(&mut b, |b| assert!(b.fence_done(&fence)));
    assert_eq!(asked, Vec::<String>::new());
    let set = b
        .create_query_set(QueryKind::OcclusionAny, 1)
        .expect("create_query_set");
    let read = calls_of(&mut b, |b| {
        b.read_queries(&set, 0, 1).expect("read_queries");
    });
    assert_eq!(count(&read, "flush("), 1, "{read:?}");
    let bytes = buffer(&mut b, &[1; 4], BufferUsage::COPY_SRC);
    let source = ReadSource::Buffer {
        buffer: &bytes,
        offset: 0,
        size: 4,
    };
    let back = b.read_back(&source).expect("read_back");
    let waited = calls_of(&mut b, |b| b.wait_read(&back));
    assert_eq!(count(&waited, "client_wait_sync("), 1, "{waited:?}");
}

/// A clear of no rectangle, or of no aspect its view has, asks nothing of GL; one of a rectangle leaves no pass open.
#[test]
fn a_clear_of_rectangles_is_a_pass_of_its_own() {
    let mut b = recorded();
    let (_, tv) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    let rect = [ScissorRect {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
    }];
    let green = ClearValue::Color([0.0f32, 1.0, 0.0, 1.0].map(f32::to_bits));
    let none = calls_of(&mut b, |b| {
        b.clear_rects(&tv, Format::Rgba8Unorm, green, &[])
            .expect("clear_rects");
    });
    assert_eq!(none, Vec::<String>::new());
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let depth = texture(&mut b, Format::Depth32Float, 1, 1, 1, usage);
    let dv = view(&mut b, &depth, Format::Depth32Float, (0, 1));
    let stencil = ClearValue::DepthStencil {
        depth: None,
        stencil: Some(1),
    };
    let none = calls_of(&mut b, |b| {
        b.clear_rects(&dv, Format::Depth32Float, stencil, &rect)
            .expect("clear_rects");
    });
    assert_eq!(none, Vec::<String>::new());
    b.clear_rects(&tv, Format::Rgba8Unorm, green, &rect)
        .expect("clear_rects");
    assert!(b.pass.is_none());
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Whether GL lost count of the time is asked of GL, which lost none here.
#[test]
fn disjoint_timestamps_are_asked_of_gl() {
    let mut b = recorded();
    b.caps.features |= Features::TIMESTAMPS;
    let asked = calls_of(&mut b, |b| assert_eq!(b.timestamps_disjoint(), Ok(false)));
    assert_eq!(asked, [format!("get_booleanv({})", gles::GPU_DISJOINT_EXT)]);
}

/// A write mask of one channel, or of each but one, changes those channels alone.
#[test]
fn a_write_mask_names_its_own_channels() {
    let mut b = recorded();
    let vs = shader(&mut b, crate::kept::POSITIONS, "vs", ShaderStage::Vertex);
    let red = shader(&mut b, crate::kept::POSITIONS, "red", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &red);
    let own = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let channels = [
        ColorWrites::R,
        ColorWrites::G,
        ColorWrites::B,
        ColorWrites::A,
    ];
    let ground = [51u8, 102, 153, 204];
    // `red` is (1, 0, 0, 1).
    let drawn = [255u8, 0, 0, 255];
    for writes in channels
        .into_iter()
        .chain(channels.map(|c| ColorWrites::all() - c))
    {
        let blend = b
            .create_blend(&BlendDesc {
                targets: [RenderTargetBlend {
                    blend: None,
                    writes,
                }; wcontainers_gpu::MAX_COLOR_TARGETS],
                same_for_all: true,
                alpha_to_coverage: false,
                logic_op: None,
            })
            .expect("create_blend");
        let (target, tv) = layer_target(&mut b, Format::Rgba8Unorm, 1);
        let mut pass = colour_pass(&tv, None);
        if let Some(a) = &mut pass.colors[0] {
            a.load = LoadOp::Clear(ground.map(|c| (f32::from(c) / 255.0).to_bits()));
        }
        b.begin_pass(&pass);
        let streams = [Some(VertexBinding {
            buffer: &vertices,
            offset: 0,
        })];
        let range = DrawRange::Vertices {
            first: 0,
            count: 3,
            first_instance: 0,
            instances: 1,
        };
        b.draw(&DrawCall {
            blend: &blend,
            ..call(&p, &own, &layout, &streams, Topology::TriangleList, range)
        });
        b.end_pass();
        let want: [u8; 4] = std::array::from_fn(|c| match writes.contains(channels[c]) {
            true => drawn[c],
            false => ground[c],
        });
        assert_eq!(texel(&mut b, &target, 0, false, 4), want, "{writes:?}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Rows and layers lie where the write or the copy says: two layers of two rows of depth, with a gap after each row and
/// each layer, and of colours copied into the integers of their bits.
#[test]
fn layers_of_rows_are_taken_from_their_places() {
    let mut b = recorded();
    let all = Extent {
        width: 2,
        height: 2,
        depth_or_layers: 2,
    };
    let mut layered = |format, usage| {
        b.create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width: 2,
            height: 2,
            depth_or_layers: 2,
            mip_levels: 1,
            samples: 1,
            usage,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture")
    };
    let both = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let depth = layered(
        Format::Depth32Float,
        both | TextureUsage::SAMPLE | TextureUsage::RENDER,
    );
    let colour = layered(Format::Rgba8Unorm, both | TextureUsage::RENDER);
    let bits = layered(Format::Rgba8Uint, both | TextureUsage::RENDER);
    // Texel n is n / 8; a row is three texels long, a layer three rows.
    let depths: Vec<f32> = (0..8).map(|n| n as f32 / 8.0).collect();
    let mut given = vec![1.0f32; 2 * 3 * 3];
    for (n, d) in depths.iter().enumerate() {
        given[(n / 4 * 3 + n / 2 % 2) * 3 + n % 2] = *d;
    }
    let at = region_at(&depth, 0, 0);
    b.write_texture(&at, all, &floats(&given), 12, 3, WriteMode::Ordered);
    assert_eq!(read_now(&mut b, at, all, 32), floats(&depths));
    let texels: Vec<u8> = (1..=32).collect();
    let at = region_at(&colour, 0, 0);
    b.write_texture(&at, all, &texels, 8, 2, WriteMode::Ordered);
    b.copy_texture(&at, &region_at(&bits, 0, 0), all);
    assert_eq!(read_now(&mut b, region_at(&bits, 0, 0), all, 32), texels);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// What WebGL 2 has in every context, what its extensions add, and its limits: a stage's textures are bounded by the
/// units of the stage that has fewer, and a buffer by the largest signed 32-bit number.
#[test]
fn the_caps_are_what_the_context_says() {
    let mut b = recorded_with(
        &[],
        &[
            (gles::MAX_VERTEX_TEXTURE_IMAGE_UNITS, 32),
            (gles::MAX_TEXTURE_IMAGE_UNITS, 20),
        ],
    );
    let always = Features::READ_BACK_NOW
        | Features::PROVOKING_VERTEX_LAST
        | Features::FAN_AND_LOOP
        | Features::CLIP_DEPTH_MINUS_ONE
        | Features::INDEX_U8
        | Features::TRANSFORM_FEEDBACK
        | Features::INSTANCE_STEP_RATE
        | Features::POINT_SIZE
        | Features::BLEND_CONSTANT_ALPHA;
    let first = b.extensions.contains("WEBGL_provoking_vertex");
    let caps = b.caps();
    assert!(caps.features.contains(always), "{:?}", caps.features);
    assert_eq!(
        caps.features.contains(Features::PROVOKING_VERTEX_FIRST),
        first
    );
    let limits = caps.limits;
    assert_eq!(
        (limits.textures_per_stage, limits.samplers_per_stage),
        (20, 20)
    );
    assert_eq!(limits.max_buffer_size, 0x7fff_ffff);
    assert_eq!(
        (limits.buffer_copy_alignment, limits.immediate_bytes),
        (1, 256)
    );
    // No storage and no compute.
    assert_eq!(limits.max_storage_buffer_size, 0);
    let stage = (
        limits.storage_buffers_per_stage,
        limits.storage_textures_per_stage,
    );
    assert_eq!(stage, (0, 0));
    assert_eq!(
        (limits.compute_workgroup_storage, limits.compute_invocations),
        (0, 0)
    );
    assert_eq!((limits.compute_size, limits.max_dispatch), ([0; 3], 0));
    assert_eq!(
        limits.min_storage_offset_alignment,
        limits.min_uniform_offset_alignment
    );
    // What it has not is refused as that feature absent.
    let absent = |f| Some(GpuError::Absent(f));
    let set = b.create_resource_table(1).err();
    assert_eq!(set, absent(Features::RESOURCE_TABLES));
    let mut c = Capture::new(&COVERING);
    let args = buffer(&mut c.b, &[0; 16], BufferUsage::INDIRECT);
    let range = DrawRange::Indirect {
        args: &args,
        offset: 0,
    };
    let captured = capture_with(&mut c, Topology::PointList, None, range, 256);
    assert_eq!(captured.err(), absent(Features::INDIRECT));
    let p = &c.program;
    let ran = c.b.dispatch(&DispatchCall {
        program: p,
        bindings: [None; MAX_BINDING_SETS],
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    });
    assert_eq!(ran.err(), absent(Features::COMPUTE));
}

/// Every parameter a sampler has is set on the sampler made, its anisotropy too.
#[test]
fn a_samplers_parameters_are_its_own() {
    let mut b = recorded();
    let desc = SamplerDesc {
        min: Filter::Linear,
        mag: Filter::Linear,
        mip: Filter::Linear,
        address: [AddressMode::Repeat; 3],
        lod_range: [0f32.to_bits(), 8f32.to_bits()],
        anisotropy: 4,
        compare: None,
        border: BorderColor::TransparentBlack,
    };
    let calls = calls_of(&mut b, |b| {
        b.create_sampler(&desc).expect("create_sampler");
    });
    let mut named: Vec<&str> = calls
        .iter()
        .filter_map(|c| c.strip_prefix("sampler_parameter"))
        .map(|c| c.split(['(', ',']).nth(1).expect("a name"))
        .collect();
    assert!(named.len() >= 8, "{calls:?}");
    named.dedup();
    assert_eq!(named.len(), 1, "{calls:?}");
}

/// A pass into a level of one texel draws that texel, and nothing past such a level is written.
#[test]
fn a_level_of_one_texel_is_drawn_and_bounded() {
    let mut b = recorded();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let t = texture(&mut b, Format::Rgba8Unorm, 4, 3, 1, usage);
    let tv = view(&mut b, &t, Format::Rgba8Unorm, (2, 1));
    let vs = shader(&mut b, crate::kept::POSITIONS, "vs", ShaderStage::Vertex);
    let red = shader(&mut b, crate::kept::POSITIONS, "red", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &red);
    let own = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    b.begin_pass(&colour_pass(&tv, None));
    let streams = [Some(VertexBinding {
        buffer: &vertices,
        offset: 0,
    })];
    let range = DrawRange::Vertices {
        first: 0,
        count: 3,
        first_instance: 0,
        instances: 1,
    };
    b.draw(&call(
        &p,
        &own,
        &layout,
        &streams,
        Topology::TriangleList,
        range,
    ));
    b.end_pass();
    assert_eq!(texel(&mut b, &t, 2, false, 4), [255, 0, 0, 255]);
    assert_eq!(b.status(), DeviceStatus::Ok);
    for (width, height) in [(2, 1), (1, 2)] {
        let mut b = recorded();
        let t = texture(&mut b, Format::Rgba8Unorm, 4, 3, 1, usage);
        let past = Extent {
            width,
            height,
            depth_or_layers: 1,
        };
        b.write_texture(
            &region_at(&t, 2, 0),
            past,
            &[7; 8],
            4 * width,
            height,
            WriteMode::Ordered,
        );
        assert!(b.last_log().contains("outside its level"));
    }
}

/// A viewport past WebGPU's bounds is refused on either axis; one of no size is taken.
#[test]
fn a_viewport_past_the_bounds_is_refused_on_either_axis() {
    for (width, x, y, taken) in [
        (1.0f32, 0.0f32, 0.0f32, true),
        (0.0, 0.0, 0.0, true),
        (1.0, 1e6, 0.0, false),
        (1.0, 0.0, 1e6, false),
    ] {
        let mut c = Capture::new(&COVERING);
        let Capture {
            b,
            program,
            blocks,
            layout,
            vertices,
            tv,
            ..
        } = &mut c;
        let streams = [Some(VertexBinding {
            buffer: &*vertices,
            offset: 0,
        })];
        let range = DrawRange::Vertices {
            first: 0,
            count: 3,
            first_instance: 0,
            instances: 1,
        };
        let moved = [Viewport {
            x: x.to_bits(),
            y: y.to_bits(),
            width: width.to_bits(),
            ..ONE_TEXEL[0]
        }];
        let drawn = DrawCall {
            viewports: &moved,
            ..call(
                program,
                blocks,
                layout,
                &streams,
                Topology::TriangleList,
                range,
            )
        };
        b.begin_pass(&colour_pass(tv, None));
        b.draw(&drawn);
        b.end_pass();
        assert_eq!(c.b.status() == DeviceStatus::Ok, taken, "{x} {y}");
    }
}

/// The limits are GL's own, each taken from its own name, and none of what WebGL has no use for; a stage reads through a
/// unit for each texture and sampler pair, so both take the fewer units the two stages have.
#[test]
fn the_limits_are_gls_and_none_of_what_webgl_lacks() {
    for (vertex, fragment) in [(15, 16), (16, 15)] {
        let b = recorded_with(
            &["EXT_texture_filter_anisotropic"],
            &[
                (gles::MAX_VERTEX_TEXTURE_IMAGE_UNITS, vertex),
                (gles::MAX_TEXTURE_IMAGE_UNITS, fragment),
                (gles::MAX_VERTEX_UNIFORM_BLOCKS, 13),
                (gles::MAX_FRAGMENT_UNIFORM_BLOCKS, 14),
                (gles::UNIFORM_BUFFER_OFFSET_ALIGNMENT, 64),
            ],
        );
        let limits = &b.caps().limits;
        assert_eq!(
            (limits.textures_per_stage, limits.samplers_per_stage),
            (15, 15)
        );
        assert_eq!(
            limits.uniform_buffers_per_stage,
            13 - crate::UNUSABLE_UNIFORM_BLOCKS
        );
        let alignments = [
            limits.min_uniform_offset_alignment,
            limits.min_storage_offset_alignment,
            limits.buffer_copy_alignment,
        ];
        assert_eq!(alignments, [64, 64, 1]);
        // WebGL 2 has no storage and no compute stage.
        assert_eq!(limits.max_storage_buffer_size, 0);
        let none = [
            limits.storage_buffers_per_stage,
            limits.storage_textures_per_stage,
            limits.compute_workgroup_storage,
            limits.compute_invocations,
            limits.max_dispatch,
        ];
        assert_eq!((none, limits.compute_size), ([0; 5], [0; 3]));
        assert_eq!(limits.max_buffer_size, 0x7fff_ffff);
        assert_eq!(limits.immediate_bytes, 256);
        assert_eq!((limits.max_line_width, limits.max_anisotropy), (1.0, 1));
        // WebGL names the adapter by text alone.
        let adapter = &b.caps().adapter;
        assert_eq!((adapter.vendor, adapter.device), (0, 0));
        let formats = &b.caps().formats;
        for (uses, samples) in formats.uses.iter().zip(formats.samples) {
            assert_eq!(*uses == FormatUse::empty(), samples == 0);
        }
    }
}

/// A context without extensions has what WebGL 2 is, and each extension adds the feature it gives and no other.
#[test]
fn each_extension_gives_its_own_feature() {
    let plain = Features::READ_BACK_NOW
        | Features::PROVOKING_VERTEX_LAST
        | Features::FAN_AND_LOOP
        | Features::CLIP_DEPTH_MINUS_ONE
        | Features::INDEX_U8
        | Features::TRANSFORM_FEEDBACK
        | Features::INSTANCE_STEP_RATE
        | Features::POINT_SIZE
        | Features::BLEND_CONSTANT_ALPHA
        | Features::DEPTH24_UNORM
        | Features::FRACTIONAL_DEPTH_BIAS;
    let system = recorded();
    let all: Vec<&'static str> = system.extensions().collect();
    let features = |on: &str, given: &'static str| {
        let library = crate::platform::library(None).expect("the system's EGL library");
        let made = crate::platform::context::<_, Context>(library);
        let (gl, held) = made.expect("an OpenGL ES 3.0 context");
        let gl = calls::Recorded::new(gl);
        gl.extensions.borrow_mut().push(given);
        let off: Vec<&str> = all.iter().copied().filter(|name| *name != on).collect();
        let mut b = Gl::new(gl, crate::UNUSABLE_UNIFORM_BLOCKS, &off);
        b.held = Some(held);
        b.gl.redundant.borrow_mut().clear();
        b.caps().features
    };
    assert_eq!(features("", ""), plain);
    for (on, given, feature) in [
        ("EXT_clip_control", "", Features::CLIP_DEPTH_ZERO_ONE),
        (
            "",
            "GL_ANGLE_provoking_vertex",
            Features::PROVOKING_VERTEX_FIRST,
        ),
        ("OES_draw_buffers_indexed", "", Features::INDEPENDENT_BLEND),
        ("EXT_depth_clamp", "", Features::DEPTH_CLAMP),
        ("EXT_polygon_offset_clamp", "", Features::DEPTH_BIAS_CLAMP),
        (
            "EXT_texture_mirror_clamp_to_edge",
            "",
            Features::MIRROR_ONCE,
        ),
    ] {
        assert_eq!(features(on, given), plain | feature, "{on}{given}");
    }
}

/// Where the context lets either vertex give the flat values, a draw names its raster block's where that changes: GL
/// starts with the last.
#[test]
fn the_provoking_vertex_is_named_where_it_changes() {
    use crate::kept::{Draw, POSITIONS, draw};
    let named = recorded_on(|gl| {
        let mut extensions = gl.extensions.borrow_mut();
        extensions.push("GL_ANGLE_provoking_vertex");
    });
    let mut b = named;
    let vs = shader(&mut b, POSITIONS, "vs", ShaderStage::Vertex);
    let red = shader(&mut b, POSITIONS, "red", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &red);
    let (blend, depth_stencil, _) = blocks(&mut b);
    let [first, last] = [ProvokingVertex::First, ProvokingVertex::Last].map(|provoking| {
        let desc = RasterDesc {
            provoking,
            ..plain_raster(&mut b)
        };
        b.create_raster(&desc).expect("create_raster")
    });
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let (_t, v) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    let named = [&last, &first, &first, &last].map(|raster| {
        let blocks = (blend.clone(), depth_stencil.clone(), raster.clone());
        let calls = calls_of(&mut b, |b| {
            b.begin_pass(&colour_pass(&v, None));
            draw(
                b,
                &Draw {
                    program: &p,
                    blocks: &blocks,
                    layout: &layout,
                    vertices: &vertices,
                    set: None,
                    size: 1,
                },
            );
            b.end_pass();
        });
        let set = calls.into_iter();
        let set = set.filter(|c| c.starts_with("provoking_vertex_angle("));
        set.collect::<Vec<_>>()
    });
    let vertex = |v| vec![format!("provoking_vertex_angle({v})")];
    let want = [
        vec![],
        vertex(gles::FIRST_VERTEX_CONVENTION),
        vec![],
        vertex(gles::LAST_VERTEX_CONVENTION),
    ];
    assert_eq!(named, want);
}

/// The numbers in the arguments of `call`.
fn numbers(call: &str) -> Vec<f64> {
    let arguments = call.split_once('(').map_or("", |(_, rest)| rest);
    let split = arguments.split(|c: char| !(c.is_ascii_digit() || ".-".contains(c)));
    split.filter_map(|n| n.parse().ok()).collect()
}

/// The probes of a new back end draw one texel each: every texture they make has one row, level and layer, each depth
/// target is cleared before its draw, and every draw is into the one texel there is.
#[test]
fn a_new_back_ends_probes_draw_one_texel() {
    let library = crate::platform::library(None).expect("the system's EGL library");
    let (gl, held) =
        crate::platform::context::<_, Context>(library).expect("an OpenGL ES 3.0 context");
    let gl = calls::Recorded::new(gl);
    *gl.log.borrow_mut() = Some(Vec::new());
    let mut b = Gl::new(gl, crate::UNUSABLE_UNIFORM_BLOCKS, &[]);
    b.held = Some(held);
    b.gl.redundant.borrow_mut().clear();
    let calls = b.gl.log.borrow_mut().take().expect("the log");
    let of = |name: &str| -> Vec<Vec<f64>> {
        let made = calls.iter().filter(|c| c.starts_with(name));
        made.map(|c| numbers(c)).collect()
    };
    let stored = of("tex_storage_2d(");
    assert!(stored.len() > 4, "{stored:?}");
    // One level of one row; the probe of blits has one of four texels.
    for made in &stored {
        assert_eq!((made[1], made[4]), (1.0, 1.0), "{made:?}");
        assert!([1.0, 4.0].contains(&made[3]), "{made:?}");
    }
    let depths: Vec<Vec<f64>> = of("clear_bufferfv(");
    let depths: Vec<_> = depths
        .iter()
        .filter(|c| c[0] == f64::from(gles::DEPTH))
        .collect();
    // Three probes of two draws each: 24-bit storage, its sampling, and a bias with a fraction.
    assert_eq!(depths.len(), 6, "{depths:?}");
    for viewport in of("viewport(") {
        assert_eq!(viewport[..2], [0.0, 0.0], "{viewport:?}");
        assert!(
            viewport[2..] == [1.0, 1.0] || viewport[2..] == [4.0, 1.0],
            "{viewport:?}"
        );
    }
    // What the back end reads and writes of the client's memory is packed whole.
    for name in [gles::PACK_ALIGNMENT, gles::UNPACK_ALIGNMENT] {
        let set = format!("pixel_storei({name}, 1)");
        assert_eq!(count(&calls, &set), 1, "{name:#x}");
    }
    let restart = format!("enable({})", gles::PRIMITIVE_RESTART_FIXED_INDEX);
    assert_eq!(count(&calls, &restart), 1);
    assert_eq!(count(&calls, "bind_vertex_array("), 1);
}

/// Where a context stops building the back end's own programs, the first that fails is the one it says it was lost by: the
/// probe of 24-bit depth, of how that is sampled, and of a bias with a fraction, in the order they run.
#[test]
fn the_first_program_that_fails_is_the_one_named() {
    let mut named: Vec<String> = Vec::new();
    for left in 0.. {
        let mut b = recorded_on(|gl| gl.sources_left.set(Some(left)));
        if b.status() == DeviceStatus::Ok {
            break;
        }
        assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
        let log = b.last_log();
        assert!(log.contains("a planted failure"), "{log}");
        if let Some((probe, _)) = log.split_once(" probe: ")
            && named.last().is_none_or(|last| last != probe)
        {
            named.push(probe.into());
        }
    }
    let first = [
        "webgl: the 24-bit depth",
        "webgl: the 24-bit depth sampling",
        "webgl: the fractional depth bias",
    ];
    assert_eq!(named[..3], first, "{named:?}");
}

/// A program of the back end's own that does not link is refused with GL's log of it, and gone.
#[test]
fn a_program_that_does_not_link_gives_its_own_log() {
    let b = recorded();
    b.gl.failing_links.set(true);
    *b.gl.log.borrow_mut() = Some(Vec::new());
    let fragment = "#version 300 es
precision highp float;
out vec4 o;
void main() { o = vec4(1.0); }
";
    let refused = crate::depth::link(&b.gl, fragment).expect_err("a program");
    let calls = b.gl.log.borrow_mut().take().expect("the log");
    let linked = calls.iter().find(|c| c.starts_with("link_program("));
    let number = numbers(linked.expect("a link"))[0] as u32;
    assert_eq!(refused, calls::link_failure(number));
}

/// A blit is not said to keep a format's bits where a texture to try it with is not made.
#[test]
fn a_blit_not_tried_keeps_nothing() {
    let mut b = recorded();
    let bits = 0x7fc0_0001u32.to_le_bytes();
    let keeps = |b: &mut Recorded| crate::blit_keeps(b, Format::R32Float, Format::R32Uint, &bits);
    assert!(keeps(&mut b));
    b.gl.none_of.set(Some("textures"));
    assert!(!keeps(&mut b));
}

/// A copy of a multisampled small float is drawn by no program, which loses the device by name; so does a fetch without
/// memory for its sampler.
#[test]
fn a_copy_no_draw_carries_loses_the_device() {
    let mut b = recorded();
    let small = Format::Rg11b10Float;
    assert!(b.caps().formats.takes_samples(small, 4), "four samples");
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let [from, to] = [(); 2].map(|()| texture(&mut b, small, 2, 1, 4, usage));
    let all = Extent {
        width: 2,
        height: 2,
        depth_or_layers: 1,
    };
    b.copy_texture(&whole(&from), &whole(&to), all);
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
    let why = "webgl: not built yet: a copy drawn between these formats";
    assert_eq!(b.last_log(), why);

    let mut b = recorded();
    let src = holding_blocks(&mut b, Format::Depth32Float, &[], (2, 2));
    let dst = holding_blocks(&mut b, Format::R32Float, &[], (2, 2));
    b.point_sampler = None;
    b.gl.none_of.set(Some("samplers"));
    b.copy_texture(&whole(&src), &whole(&dst), all);
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::OutOfMemory));
}

/// 32-bit floats a context draws into no target are copied by the host, each bit kept.
#[test]
fn floats_that_are_no_targets_are_copied_by_the_host() {
    use wcontainers_gpu::slow::SlowPath;
    let mut b = recorded();
    b.float_blits = false;
    for format in [Format::R32Float, Format::Rgb32Float, Format::Rgba32Float] {
        b.caps.formats.uses[format as usize] -= FormatUse::RENDER;
        let texel = FORMAT_FACTS[format as usize].block.2 as usize;
        // Not-a-numbers whose payloads arithmetic would lose.
        let bits: Vec<u8> = (0..texel as u32 / 4)
            .flat_map(|i| (0x7f80_0001 + i).to_le_bytes())
            .collect();
        let bits = bits.repeat(4);
        let src = holding_blocks(&mut b, format, &bits, (2, 2));
        let dst = holding_blocks(&mut b, format, &[], (2, 2));
        let all = Extent {
            width: 2,
            height: 2,
            depth_or_layers: 1,
        };
        let taken = SlowPath::HostCopyReadBack as usize;
        let before = b.slow_paths().counts[taken];
        b.copy_texture(&whole(&src), &whole(&dst), all);
        let mut got = vec![0; bits.len()];
        let source = ReadSource::Texture {
            region: whole(&dst),
            extent: all,
        };
        b.read_back_now(&source, &mut got).expect("read_back_now");
        assert_eq!(got, bits, "{format:?}");
        assert_eq!(b.status(), DeviceStatus::Ok, "{format:?}");
        eprintln!("{format:?}: {}", b.slow_paths().counts[taken] - before);
    }
}

/// A program that reads what no draw binds is refused by name: a multisampled texture, both aspects of one texture where a
/// texture gives one at a time, and any texture without memory for its sampler.
#[test]
fn textures_a_draw_cannot_bind_are_refused_by_name() {
    const READS: &str = "
@group(0) @binding(32) var a: texture_2d<f32>;
@group(0) @binding(33) var b: texture_2d<u32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> { return vec4<f32>(p, 0.5, 1.0); }
@fragment fn one() -> @location(0) vec4<f32> { return textureLoad(a, vec2<i32>(0), 0); }
@fragment fn both() -> @location(0) vec4<f32> {
    return textureLoad(a, vec2<i32>(0), 0) + vec4<f32>(textureLoad(b, vec2<i32>(0), 0));
}";
    let error = DeviceStatus::Lost(LossReason::Error);
    let drawn = |b: &mut Recorded, entry, views: &[&TextureView]| {
        let vs = shader(b, READS, "vs", ShaderStage::Vertex);
        let fs = shader(b, READS, entry, ShaderStage::Fragment);
        let program = program(b, &vs, &fs);
        let entries: Vec<_> = views
            .iter()
            .enumerate()
            .map(|(i, &view)| BindingEntry {
                binding: 32 + i as u32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(view),
            })
            .collect();
        let set = b.create_binding_set(&entries).expect("create_binding_set");
        let (blocks, layout) = (blocks(b), positions(b, 8));
        let vertices = buffer(b, &floats(&COVERING), BufferUsage::VERTEX);
        let (_t, target) = layer_target(b, Format::Rgba8Unorm, 1);
        b.begin_pass(&colour_pass(&target, None));
        let draw = crate::kept::Draw {
            program: &program,
            blocks: &blocks,
            layout: &layout,
            vertices: &vertices,
            set: Some(&set),
            size: 2,
        };
        crate::kept::draw(b, &draw);
        b.end_pass();
    };
    let mut b = recorded();
    let samples = texture(&mut b, Format::Rgba8Unorm, 2, 1, 4, TextureUsage::RENDER);
    let samples = view(&mut b, &samples, Format::Rgba8Unorm, (0, 1));
    drawn(&mut b, "one", &[&samples]);
    assert_eq!(b.status(), error);
    let why = "webgl: invalid: the draw's program reads the multisampled texture at set 0 binding 32, which needs the \
               absent MULTISAMPLE_READ";
    assert_eq!(b.last_log(), why);

    let usage = TextureUsage::SAMPLE | TextureUsage::RENDER;
    let mut b = recorded();
    b.extensions.insert("WEBGL_stencil_texturing");
    let format = Format::Depth24PlusStencil8;
    let t = texture(&mut b, format, 2, 1, 1, usage);
    let depth = view(&mut b, &t, format, (0, 1));
    let stencil = TextureViewDesc {
        format,
        dimension: ViewDimension::D2,
        base_mip: 0,
        mip_count: 1,
        base_layer: 0,
        layer_count: 1,
        stencil: true,
    };
    let stencil = b.create_view(&t, &stencil).expect("create_view");
    drawn(&mut b, "both", &[&depth, &stencil]);
    assert_eq!(b.status(), error);
    let why = "webgl: not built yet: depth and stencil views of one texture fetched by one draw";
    assert_eq!(b.last_log(), why);

    let mut b = recorded();
    let t = texture(&mut b, Format::Rgba8Unorm, 2, 1, 1, usage);
    let v = view(&mut b, &t, Format::Rgba8Unorm, (0, 1));
    b.point_sampler = None;
    b.gl.none_of.set(Some("samplers"));
    drawn(&mut b, "one", &[&v]);
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::OutOfMemory));
}

/// Waiting for a query's read back asks until its result is there, and no more: natively GL gives it while the thread
/// spins.
#[test]
fn a_wait_for_a_query_ends_when_its_result_is_there() {
    let mut b = recorded();
    let set = b
        .create_query_set(QueryKind::OcclusionAny, 1)
        .expect("create_query_set");
    let (_t, v) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    b.begin_pass(&query_pass(&set, &v));
    b.begin_query(0);
    b.end_query();
    b.end_pass();
    let back = b.read_queries(&set, 0, 1).expect("read_queries");
    b.submit();
    b.gl.late_results.set(1000);
    assert_eq!(b.read_state(&back), ReadState::Pending);
    b.wait_read(&back);
    assert_eq!(b.gl.late_results.get(), 0);
    assert_eq!(b.read_state(&back), ReadState::Ready);
    let mut counted = [7; 8];
    b.finish_read(back, &mut counted);
    assert_eq!(counted, [0; 8]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A context without timer queries has timestamps of no bits, and so none.
#[test]
fn without_timer_queries_a_timestamp_has_no_bits() {
    let b = recorded();
    b.gl.no_timers.set(true);
    assert_eq!(crate::platform::timestamp_bits(&b.gl), 0);
    let b = recorded_on(|gl| gl.no_timers.set(true));
    assert!(!b.caps().features.contains(Features::TIMESTAMPS));
}

/// Draws whose indices are written anew without a restart value each read their own, whatever number of them came before:
/// two triangles of each half of an index buffer, the largest 16-bit index among them, each over a target of its own.
#[test]
fn each_draw_rewritten_without_restart_reads_its_own_indices() {
    use wcontainers_gpu::slow::SlowPath;
    let mut c = Capture::new(&[-9.0, -9.0, -1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    // Each half is written anew: of the first no triangle is seen, and of the second its first.
    let words = [u16::MAX, 0, 0, 0, 0, 0, 1, 2, 3, u16::MAX, 0, 0];
    let words = words.map(u16::to_le_bytes).concat();
    let index = buffer(&mut c.b, &words, BufferUsage::INDEX);
    let Capture {
        b,
        program,
        blocks,
        layout,
        vertices,
        target,
        tv,
        ..
    } = &mut c;
    let streams = [Some(VertexBinding {
        buffer: &*vertices,
        offset: 0,
    })];
    let rewritten = SlowPath::RestartRewrite as usize;
    for round in 0..3 {
        let before = b.slow_paths().counts[rewritten];
        b.begin_pass(&colour_pass(tv, None));
        // The largest index names a vertex past the stream, so its triangle covers nothing.
        for first in [0, 6] {
            let range = DrawRange::Indexed {
                first,
                count: 6,
                base_vertex: 0,
                first_instance: 0,
                instances: 1,
            };
            let topology = Topology::TriangleList;
            let drawn = DrawCall {
                index: Some(IndexBinding {
                    buffer: &index,
                    offset: 0,
                    format: IndexFormat::U16,
                }),
                ..call(program, blocks, layout, &streams, topology, range)
            };
            // GL takes 32-bit indices from a multiple of four bytes alone.
            let calls = calls_of(b, |b| b.draw(&drawn));
            let draws = calls
                .iter()
                .filter(|c| c.starts_with("draw_elements_instanced("));
            for call in draws {
                let [_, _, format, offset, ..] = numbers(call)[..] else {
                    panic!("{call}");
                };
                let size = if format as u32 == gles::UNSIGNED_INT {
                    4.0
                } else {
                    2.0
                };
                assert_eq!(offset % size, 0.0, "{call}");
            }
        }
        b.end_pass();
        assert!(b.slow_paths().counts[rewritten] > before, "round {round}");
        let got = texel(b, target, 0, false, 4);
        assert_eq!(got, [255, 0, 0, 255], "round {round}");
        assert_eq!(b.status(), DeviceStatus::Ok, "round {round}");
    }
}

/// Outputs captured apart into buffers of indices reach them to the last vertex, whatever the first output's size: a float
/// into one, four into the other, which then hold them where indices are read.
#[test]
fn outputs_captured_apart_reach_their_buffers_indices_whole() {
    const APART: &str = "
struct V { @builtin(position) p: vec4<f32>, @location(0) a: f32, @location(1) b: vec4<f32> }
@vertex fn vs(@builtin(vertex_index) i: u32) -> V {
    let n = f32(i);
    return V(vec4<f32>(0.0, 0.0, 0.0, 1.0), n + 0.5, vec4<f32>(n, n + 10.0, n + 20.0, n + 30.0));
}
@fragment fn fs(v: V) -> @location(0) vec4<f32> { return v.b + v.a; }";
    let mut b = recorded();
    let vs = shader(&mut b, APART, "vs", ShaderStage::Vertex);
    let fs = shader(&mut b, APART, "fs", ShaderStage::Fragment);
    let program = program(&mut b, &vs, &fs);
    let blocks = blocks(&mut b);
    let no_streams = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    let layout = b
        .create_vertex_layout(&no_streams)
        .expect("create_vertex_layout");
    let copies = BufferUsage::COPY_SRC | BufferUsage::INDEX;
    let sizes = [12, 48];
    let out = sizes.map(|size| {
        let usage = copies | BufferUsage::CAPTURE;
        buffer(&mut b, &vec![0xee; size], usage)
    });
    let range = DrawRange::Vertices {
        first: 0,
        count: 3,
        first_instance: 0,
        instances: 1,
    };
    let targets = [0, 1].map(|i| BufferRange {
        buffer: &out[i],
        offset: 0,
        size: sizes[i] as u64,
    });
    let topology = Topology::PointList;
    let drawn = call(&program, &blocks, &layout, &[], topology, range);
    b.capture_vertices(&drawn, &targets, false)
        .expect("capture_vertices");
    let whole = (0..3).flat_map(|i| [0.0, 10.0, 20.0, 30.0].map(|at| at + i as f32));
    let want = [
        floats(&[0.5, 1.5, 2.5]),
        floats(&whole.collect::<Vec<f32>>()),
    ];
    for (i, out) in out.iter().enumerate() {
        // Copied to a buffer of indices alone, which takes the bytes a draw's indices are.
        let indices = buffer(&mut b, &vec![0; sizes[i]], copies);
        b.copy_buffer(out, 0, &indices, 0, sizes[i] as u64);
        let mut got = vec![0; sizes[i]];
        let source = ReadSource::Buffer {
            buffer: &indices,
            offset: 0,
            size: sizes[i] as u64,
        };
        b.read_back_now(&source, &mut got).expect("read_back_now");
        assert_eq!(got, want[i], "output {i}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A shader naga cannot write is refused, with what naga says of it kept as the last log.
#[test]
fn a_shader_naga_cannot_write_is_refused_with_its_reason() {
    let mut b = recorded();
    let text = "@fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }";
    let mut module = ShaderModule::from_wgsl(text, "fs", ShaderStage::Fragment).expect("validates");
    module.entry_point = "other".into();
    let refused = b.create_shader(&module).map(|_| ());
    let why = "webgl: naga could not write the shader as GLSL ES 3.00";
    assert_eq!(refused, Err(GpuError::Invalid(why)));
    let log = "The requested entry point couldn't be found";
    assert_eq!(b.last_log(), log);
    // Others are refused with their own: copies of depth textures that find no number left to be bound at.
    let copied = |last: u32| {
        let text = format!(
            "@group(0) @binding(16) var c: sampler_comparison;
            @group(0) @binding({last}) var a: texture_depth_2d;
            @group(0) @binding(32) var b: texture_depth_2d;
            @fragment fn fs() -> @location(0) vec4<f32> {{
                let read = textureLoad(a, vec2<i32>(0), 0) + textureLoad(b, vec2<i32>(0), 0);
                let at = vec2<f32>(0.5);
                return vec4<f32>(read + textureSampleCompare(a, c, at, 0.5) + textureSampleCompare(b, c, at, 0.5));
            }}"
        );
        ShaderModule::from_wgsl(&text, "fs", ShaderStage::Fragment).expect("validates")
    };
    let (none, one) = (copied(u32::MAX), copied(u32::MAX - 1));
    let past = "webgl: a variable bound at the last binding number, past which no copy fits";
    let left = "webgl: no binding number left for a copy";
    for (module, why, log) in [
        (&none, past, ""),
        (&module, why, log),
        (&one, left, ""),
        (&none, past, ""),
    ] {
        let refused = b.create_shader(module).map(|_| ());
        assert_eq!(refused, Err(GpuError::Invalid(why)));
        assert_eq!(b.last_log(), log);
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A context that makes no sync object is lost: a submission and a read back say so, and neither is waited for.
#[test]
fn without_a_sync_object_the_context_is_lost() {
    let mut b = recorded();
    b.gl.no_syncs.set(true);
    let fence = b.submit();
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Reset));
    assert!(b.last_log().contains("no sync object"), "{}", b.last_log());
    assert!(b.fence_done(&fence));
    let mut b = recorded();
    let held = buffer(&mut b, &[7; 4], BufferUsage::COPY_SRC);
    b.gl.no_syncs.set(true);
    let bytes = ReadSource::Buffer {
        buffer: &held,
        offset: 0,
        size: 4,
    };
    let back = b.read_back(&bytes).expect("read_back");
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Reset));
    assert_eq!(b.read_state(&back), ReadState::Ready);
}

/// A read back GL gives no bytes of loses the device, which would else answer with bytes nobody wrote.
#[test]
fn a_read_back_that_gives_no_bytes_loses_the_device() {
    let mut b = recorded();
    let held = buffer(&mut b, &[7; 4], BufferUsage::COPY_SRC);
    let bytes = ReadSource::Buffer {
        buffer: &held,
        offset: 0,
        size: 4,
    };
    let back = b.read_back(&bytes).expect("read_back");
    b.wait_read(&back);
    assert_eq!(b.status(), DeviceStatus::Ok);
    b.gl.no_reads.set(true);
    b.finish_read(back, &mut [0; 4]);
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
}

/// Where GL has no memory for an object a call that gives no error needs, the device is lost for want of it.
#[test]
fn a_context_out_of_memory_loses_the_device_for_it() {
    let out = DeviceStatus::Lost(LossReason::OutOfMemory);
    // The query of a pass.
    let mut b = recorded();
    let set = b
        .create_query_set(QueryKind::OcclusionAny, 1)
        .expect("create_query_set");
    let (_t, v) = layer_target(&mut b, Format::Rgba8Unorm, 1);
    b.gl.none_of.set(Some("queries"));
    b.begin_pass(&query_pass(&set, &v));
    b.begin_query(0);
    assert_eq!(b.status(), out);
    // The buffer a copy between formats goes through.
    let mut b = recorded();
    let src = holding_blocks(&mut b, Format::Rgba8Unorm, &[9; 64], (4, 4));
    let dst = holding_blocks(&mut b, Format::R32Float, &[], (4, 4));
    let all = Extent {
        width: 4,
        height: 4,
        depth_or_layers: 1,
    };
    b.gl.none_of.set(Some("buffers"));
    b.copy_texture(&whole(&src), &whole(&dst), all);
    assert_eq!(b.status(), out);
}

/// What needs a feature the back end lacks is refused by that feature's name.
#[test]
fn what_the_caps_lack_is_refused_by_name() {
    use crate::kept::POSITIONS;
    let mut b = recorded();
    let vs = shader(&mut b, POSITIONS, "vs", ShaderStage::Vertex);
    let compute = wcontainers_gpu::shader::Program::Compute(&vs);
    assert_eq!(
        b.create_program(&compute).err(),
        Some(GpuError::Absent(Features::COMPUTE))
    );
    let t = texture(&mut b, Format::Rgba8Unorm, 1, 1, 1, TextureUsage::SAMPLE);
    let desc = TextureViewDesc {
        format: Format::R32Uint,
        dimension: ViewDimension::D2,
        base_mip: 0,
        mip_count: 1,
        base_layer: 0,
        layer_count: 1,
        stencil: false,
    };
    assert_eq!(
        b.create_view(&t, &desc).err(),
        Some(GpuError::Absent(Features::FORMAT_REINTERPRET))
    );
    let mut c = Capture::new(&COVERING);
    let args = buffer(&mut c.b, &[0; 16], BufferUsage::COPY_SRC);
    let range = DrawRange::Indirect {
        args: &args,
        offset: 0,
    };
    let drawn = capture_with(&mut c, Topology::PointList, None, range, 48);
    assert_eq!(drawn, Err(GpuError::Absent(Features::INDIRECT)));
}

/// Natively no window's surface is made, and the log names the window.
#[test]
fn a_native_surface_is_refused_naming_its_window() {
    let mut b = recorded();
    let made = b.create_surface(71).err();
    let why = "webgl: the host has no such window";
    assert_eq!(made, Some(GpuError::Invalid(why)));
    assert_eq!(
        b.last_log(),
        "webgl: attaching to window 71: no window surface"
    );
}
