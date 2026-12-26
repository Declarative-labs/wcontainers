//! For unit tests: the GL values the back end keeps as GL's ([`GlValues`]) and the framebuffers it keeps
//! as bound, read back from GL itself. Every draw, the back end's own and the guest's, checks them first,
//! so a value recorded otherwise than GL was given fails the test that drew, whatever draw comes next.

use crate::Gl;
use crate::platform;
use crate::state::GlValues;
use wcontainers_opengl_es::OpenGlEs;
use wcontainers_opengl_es::constants as gles;

/// Panics, naming each value, where what the back end keeps differs from what GL holds.
pub(crate) fn agree<O: OpenGlEs>(gpu: &Gl<O>) {
    let mut wrong = differences(&gpu.gl, &gpu.values, &gpu.extensions);
    for (name, binding, kept) in [
        (
            "draw framebuffer",
            gles::DRAW_FRAMEBUFFER_BINDING,
            gpu.applied.draw_framebuffer,
        ),
        (
            "read framebuffer",
            gles::READ_FRAMEBUFFER_BINDING,
            gpu.applied.read_framebuffer,
        ),
    ] {
        let held = platform::integer(&gpu.gl, binding) as u32;
        if let Some(kept) = kept
            && kept != held
        {
            wrong.push(format!("{name}: kept {kept}, GL holds {held}"));
        }
    }
    wrong.extend(misplaced_buffers(&gpu.gl));
    assert!(
        wrong.is_empty(),
        "the back end keeps GL values GL does not hold: {wrong:?}"
    );
}

/// Buffers bound where they would change a later call: pixels are read into the host's memory between the back end's own
/// copies, no buffer is left as a capture's target, and a capture's target is bound nowhere else (WebGL refuses the draw).
fn misplaced_buffers(gl: &impl OpenGlEs) -> Vec<String> {
    let bound = |name| platform::integer(gl, name);
    let capturing = boolean(gl, gles::TRANSFORM_FEEDBACK_ACTIVE);
    let captured = bound(gles::TRANSFORM_FEEDBACK_BUFFER_BINDING);
    let unbound = [
        ("pixel pack buffer", gles::PIXEL_PACK_BUFFER_BINDING),
        ("capture buffer", gles::TRANSFORM_FEEDBACK_BUFFER_BINDING),
    ];
    let elsewhere = [
        ("array buffer", gles::ARRAY_BUFFER_BINDING),
        ("copy read buffer", gles::COPY_READ_BUFFER_BINDING),
        ("copy write buffer", gles::COPY_WRITE_BUFFER_BINDING),
    ];
    let left = unbound[..if capturing { 1 } else { 2 }].iter();
    let left = left.filter(|(_, name)| bound(*name) != 0);
    let twice = elsewhere.iter();
    let twice = twice.filter(|(_, name)| capturing && bound(*name) == captured);
    left.chain(twice)
        .map(|(what, name)| format!("{what}: {} bound", bound(*name)))
        .collect()
}

fn boolean(gl: &impl OpenGlEs, name: u32) -> bool {
    let mut value = [false];
    gl.get_booleanv(name, &mut value);
    value[0]
}

fn integers<const N: usize>(gl: &impl OpenGlEs, name: u32) -> [i32; N] {
    let mut value = [0; N];
    gl.get_integerv(name, &mut value);
    value
}

fn floats<const N: usize>(gl: &impl OpenGlEs, name: u32) -> [f32; N] {
    let mut value = [0.0; N];
    gl.get_floatv(name, &mut value);
    value
}

/// Each value of `v` that GL does not hold, as `name: kept …, GL holds …`. Values of extensions the back
/// end does not use are not asked for (GL would answer INVALID_ENUM), nor the depth clamp; the viewport
/// and scissor are skipped while unknown. Of the colour targets, GL reports target 0 alone (OpenGL ES has no indexed
/// query of them).
pub(crate) fn differences(
    gl: &impl OpenGlEs,
    v: &GlValues,
    extensions: &std::collections::BTreeSet<&'static str>,
) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut check = |name: &str, kept: String, held: String| {
        if kept != held {
            wrong.push(format!("{name}: kept {kept}, GL holds {held}"));
        }
    };
    let enabled = |cap| boolean(gl, cap);
    let int = |name| platform::integer(gl, name) as u32;
    let t = &v.targets[0];
    check(
        "blend",
        format!("{}", t.on),
        format!("{}", enabled(gles::BLEND)),
    );
    check(
        "blend equation",
        format!("{:?}", t.equation),
        format!(
            "{:?}",
            [
                int(gles::BLEND_EQUATION_RGB),
                int(gles::BLEND_EQUATION_ALPHA)
            ]
        ),
    );
    check(
        "blend factors",
        format!("{:?}", t.func),
        format!(
            "{:?}",
            [
                int(gles::BLEND_SRC_RGB),
                int(gles::BLEND_DST_RGB),
                int(gles::BLEND_SRC_ALPHA),
                int(gles::BLEND_DST_ALPHA)
            ]
        ),
    );
    let mut mask = [false; 4];
    gl.get_booleanv(gles::COLOR_WRITEMASK, &mut mask);
    check("colour mask", format!("{:?}", t.mask), format!("{mask:?}"));
    check(
        "alpha to coverage",
        format!("{}", v.alpha_to_coverage),
        format!("{}", enabled(gles::SAMPLE_ALPHA_TO_COVERAGE)),
    );
    check(
        "depth test",
        format!("{}", v.depth_test),
        format!("{}", enabled(gles::DEPTH_TEST)),
    );
    check(
        "depth compare",
        format!("{:#x}", v.depth_func),
        format!("{:#x}", int(gles::DEPTH_FUNC)),
    );
    check(
        "depth write",
        format!("{}", v.depth_mask),
        format!("{}", boolean(gl, gles::DEPTH_WRITEMASK)),
    );
    check(
        "stencil test",
        format!("{}", v.stencil_test),
        format!("{}", enabled(gles::STENCIL_TEST)),
    );
    // GL reports the reference clamped to the stencil bits of the bound draw framebuffer.
    let bits = int(gles::STENCIL_BITS).min(8);
    let most = ((1u32 << bits) - 1) as u8;
    let (compare, reference, read) = v.stencil_func;
    let low = |name| int(name) as u8;
    check(
        "stencil compare",
        format!("{:#x?}", compare),
        format!(
            "{:#x?}",
            [int(gles::STENCIL_FUNC), int(gles::STENCIL_BACK_FUNC)]
        ),
    );
    check(
        "stencil reference",
        format!("{:?}", [reference.min(most); 2]),
        format!(
            "{:?}",
            [low(gles::STENCIL_REF), low(gles::STENCIL_BACK_REF)]
        ),
    );
    check(
        "stencil read mask",
        format!("{:?}", [read; 2]),
        format!(
            "{:?}",
            [
                low(gles::STENCIL_VALUE_MASK),
                low(gles::STENCIL_BACK_VALUE_MASK)
            ]
        ),
    );
    check(
        "stencil operations",
        format!("{:#x?}", v.stencil_op),
        format!(
            "{:#x?}",
            [
                [
                    int(gles::STENCIL_FAIL),
                    int(gles::STENCIL_PASS_DEPTH_FAIL),
                    int(gles::STENCIL_PASS_DEPTH_PASS)
                ],
                [
                    int(gles::STENCIL_BACK_FAIL),
                    int(gles::STENCIL_BACK_PASS_DEPTH_FAIL),
                    int(gles::STENCIL_BACK_PASS_DEPTH_PASS)
                ]
            ]
        ),
    );
    check(
        "stencil write mask",
        format!("{:?}", [v.stencil_write_mask; 2]),
        format!(
            "{:?}",
            [
                low(gles::STENCIL_WRITEMASK),
                low(gles::STENCIL_BACK_WRITEMASK)
            ]
        ),
    );
    let face = int(gles::CULL_FACE_MODE);
    check(
        "culling",
        format!("{:?}", v.cull),
        format!("{:?}", enabled(gles::CULL_FACE).then_some(face)),
    );
    check(
        "culled face",
        format!("{:#x}", v.cull_face),
        format!("{face:#x}"),
    );
    check(
        "front face",
        format!("{:#x}", v.front_face),
        format!("{:#x}", int(gles::FRONT_FACE)),
    );
    let clamp = if extensions.contains("EXT_polygon_offset_clamp") {
        floats::<1>(gl, gles::POLYGON_OFFSET_CLAMP_EXT)[0]
    } else {
        0.0
    };
    let offset = (
        floats::<1>(gl, gles::POLYGON_OFFSET_FACTOR)[0],
        floats::<1>(gl, gles::POLYGON_OFFSET_UNITS)[0],
        clamp,
    );
    check("offset", format!("{:?}", v.offset), format!("{offset:?}"));
    check(
        "offset on",
        format!("{:?}", v.polygon_offset),
        format!("{:?}", enabled(gles::POLYGON_OFFSET_FILL).then_some(offset)),
    );
    if extensions.contains("WEBGL_polygon_mode") {
        check(
            "line offset",
            format!("{}", v.line_offset),
            format!("{}", enabled(gles::POLYGON_OFFSET_LINE_ANGLE)),
        );
        check(
            "lines",
            format!("{}", v.fill_lines),
            format!(
                "{}",
                integers::<2>(gl, gles::POLYGON_MODE_ANGLE)[0] as u32 == gles::LINE_ANGLE
            ),
        );
    }
    // The depth clamp is not asked for: Mesa's OpenGL ES names EXT_depth_clamp, yet answers glGetBooleanv
    // of DEPTH_CLAMP_EXT with INVALID_ENUM (MEASURED, run 50), and the OpenGL ES crate's trait has no
    // glIsEnabled.
    check(
        "scissor test",
        format!("{}", v.scissor_test),
        format!("{}", enabled(gles::SCISSOR_TEST)),
    );
    if v.viewport != [i32::MIN; 4] {
        check(
            "viewport",
            format!("{:?}", v.viewport),
            format!("{:?}", integers::<4>(gl, gles::VIEWPORT)),
        );
    }
    check(
        "depth range",
        format!("{:?}", v.depth_range),
        format!("{:?}", floats::<2>(gl, gles::DEPTH_RANGE)),
    );
    if v.scissor != [i32::MIN; 4] {
        check(
            "scissor",
            format!("{:?}", v.scissor),
            format!("{:?}", integers::<4>(gl, gles::SCISSOR_BOX)),
        );
    }
    // GL may keep the constant clamped to 0 and 1.
    let clamped = |colour: [f32; 4]| format!("{:?}", colour.map(|c| c.clamp(0.0, 1.0)));
    check(
        "blend constant",
        clamped(v.blend_color),
        clamped(floats::<4>(gl, gles::BLEND_COLOR)),
    );
    if extensions.contains("EXT_clip_control") {
        check(
            "clip depth",
            format!("{:#x}", v.clip_depth),
            format!("{:#x}", int(gles::CLIP_DEPTH_MODE_EXT)),
        );
    }
    if extensions.contains("WEBGL_provoking_vertex") {
        check(
            "provoking vertex",
            format!("{:#x}", v.provoking),
            format!("{:#x}", int(gles::PROVOKING_VERTEX_ANGLE)),
        );
    }
    wrong
}

/// The check names each value the back end keeps that GL does not hold, and only that one: on a device
/// of the system's EGL library just made (whose kept values are GL's), each value changed alone is
/// named. The stencil reference is named only where the bound draw framebuffer holds stencil bits, as
/// GL reports the reference clamped to them; the values of extensions the device does not use are not
/// asked for.
#[test]
fn each_kept_value_gl_does_not_hold_is_named() {
    use crate::{GlConfig, StandaloneGpu};
    type Direct = wcontainers_opengl_es_direct::OpenGlEsContext;
    let b = <Gl<Direct> as StandaloneGpu>::new(GlConfig {
        egl: None,
        off: Vec::new(),
    })
    .expect("an OpenGL ES 3.0 context from the system's EGL library");
    let ext = &b.extensions;
    assert_eq!(differences(&b.gl, &b.values, ext), Vec::<String>::new());
    let stencil_bits = platform::integer(&b.gl, gles::STENCIL_BITS);
    type Change = fn(&mut GlValues);
    let mut cases: Vec<(&str, Change)> = vec![
        ("blend", |v| v.targets[0].on = !v.targets[0].on),
        ("blend equation", |v| v.targets[0].equation[0] = gles::MAX),
        ("blend equation", |v| v.targets[0].equation[1] = gles::MAX),
        ("blend factors", |v| v.targets[0].func[0] = gles::SRC_ALPHA),
        ("blend factors", |v| v.targets[0].func[1] = gles::SRC_ALPHA),
        ("blend factors", |v| v.targets[0].func[2] = gles::SRC_ALPHA),
        ("blend factors", |v| v.targets[0].func[3] = gles::SRC_ALPHA),
        ("colour mask", |v| {
            v.targets[0].mask[0] = !v.targets[0].mask[0]
        }),
        ("colour mask", |v| {
            v.targets[0].mask[1] = !v.targets[0].mask[1]
        }),
        ("colour mask", |v| {
            v.targets[0].mask[2] = !v.targets[0].mask[2]
        }),
        ("colour mask", |v| {
            v.targets[0].mask[3] = !v.targets[0].mask[3]
        }),
        ("alpha to coverage", |v| {
            v.alpha_to_coverage = !v.alpha_to_coverage
        }),
        ("depth test", |v| v.depth_test = !v.depth_test),
        ("depth compare", |v| v.depth_func = gles::NOTEQUAL),
        ("depth write", |v| v.depth_mask = !v.depth_mask),
        ("stencil test", |v| v.stencil_test = !v.stencil_test),
        ("stencil compare", |v| v.stencil_func.0[0] = gles::NOTEQUAL),
        ("stencil compare", |v| v.stencil_func.0[1] = gles::NOTEQUAL),
        ("stencil read mask", |v| v.stencil_func.2 = 0x0f),
        ("stencil operations", |v| v.stencil_op[0][0] = gles::INVERT),
        ("stencil operations", |v| v.stencil_op[0][2] = gles::INVERT),
        ("stencil operations", |v| v.stencil_op[1][1] = gles::INVERT),
        ("stencil write mask", |v| v.stencil_write_mask = 0x0f),
        ("culling", |v| {
            v.cull = match v.cull {
                Some(_) => None,
                None => Some(v.cull_face),
            }
        }),
        ("culled face", |v| {
            v.cull_face ^= 1;
            v.cull = v.cull.map(|_| v.cull_face);
        }),
        ("front face", |v| v.front_face ^= 1),
        ("offset", |v| v.offset.0 += 1.0),
        ("offset", |v| v.offset.1 += 1.0),
        ("offset on", |v| {
            v.polygon_offset = match v.polygon_offset {
                Some(_) => None,
                None => Some(v.offset),
            }
        }),
        ("scissor test", |v| v.scissor_test = !v.scissor_test),
        ("depth range", |v| v.depth_range[0] = 0.25),
        ("depth range", |v| v.depth_range[1] = 0.75),
        ("blend constant", |v| v.blend_color[0] = 0.5),
        ("blend constant", |v| v.blend_color[1] = 0.5),
        ("blend constant", |v| v.blend_color[2] = 0.5),
        ("blend constant", |v| v.blend_color[3] = 0.5),
    ];
    if b.values.viewport != [i32::MIN; 4] {
        cases.push(("viewport", |v| v.viewport[0] += 1));
        cases.push(("viewport", |v| v.viewport[1] += 1));
        cases.push(("viewport", |v| v.viewport[2] += 1));
        cases.push(("viewport", |v| v.viewport[3] += 1));
    }
    cases.push(("scissor", |v| v.scissor[0] += 1));
    cases.push(("scissor", |v| v.scissor[1] += 1));
    cases.push(("scissor", |v| v.scissor[2] += 1));
    cases.push(("scissor", |v| v.scissor[3] += 1));
    if stencil_bits > 0 {
        cases.push(("stencil reference", |v| v.stencil_func.1 ^= 1));
    }
    if ext.contains("EXT_polygon_offset_clamp") {
        cases.push(("offset", |v| v.offset.2 += 1.0));
    }
    if ext.contains("WEBGL_polygon_mode") {
        cases.push(("line offset", |v| v.line_offset = !v.line_offset));
        cases.push(("lines", |v| v.fill_lines = !v.fill_lines));
    }
    if ext.contains("EXT_clip_control") {
        cases.push(("clip depth", |v| {
            v.clip_depth = if v.clip_depth == gles::ZERO_TO_ONE_EXT {
                gles::NEGATIVE_ONE_TO_ONE_EXT
            } else {
                gles::ZERO_TO_ONE_EXT
            }
        }));
    }
    if ext.contains("WEBGL_provoking_vertex") {
        cases.push(("provoking vertex", |v| v.provoking ^= 1));
    }
    for (name, change) in cases {
        let mut v = b.values.clone();
        change(&mut v);
        let got = differences(&b.gl, &v, ext);
        let named: Vec<&str> = got
            .iter()
            .map(|d| d.split(": kept").next().unwrap_or(""))
            .collect();
        assert_eq!(named, [name], "{got:?}");
    }
    // A reference GL cannot hold, past the stencil bits, is not named: GL reports it clamped.
    if stencil_bits == 0 {
        let mut v = b.values.clone();
        v.stencil_func.1 ^= 1;
        assert_eq!(differences(&b.gl, &v, ext), Vec::<String>::new());
    }
}

/// A draw or read framebuffer kept as bound that GL does not hold fails the check.
#[test]
#[should_panic(
    expected = "the back end keeps GL values GL does not hold: [\"draw framebuffer: kept 4321"
)]
fn a_draw_framebuffer_gl_does_not_hold_fails_the_check() {
    let mut b = device();
    b.applied.draw_framebuffer = Some(4321);
    agree(&b);
}

/// The same for the read framebuffer.
#[test]
#[should_panic(
    expected = "the back end keeps GL values GL does not hold: [\"read framebuffer: kept 4321"
)]
fn a_read_framebuffer_gl_does_not_hold_fails_the_check() {
    let mut b = device();
    b.applied.read_framebuffer = Some(4321);
    agree(&b);
}

/// A kept value GL does not hold fails the check, and none fails it on a device just made.
#[test]
#[should_panic(expected = "the back end keeps GL values GL does not hold: [\"depth write: kept")]
fn a_kept_value_gl_does_not_hold_fails_the_check() {
    let mut b = device();
    agree(&b);
    b.values.depth_mask = !b.values.depth_mask;
    agree(&b);
}

/// The back end's own draw checks the values it keeps before it draws, whatever route led to it: a
/// depth write mask GL does not hold fails it.
#[test]
#[should_panic(expected = "the back end keeps GL values GL does not hold: [\"depth write: kept")]
fn the_back_ends_own_draw_checks_the_kept_values() {
    let mut b = device();
    agree(&b);
    b.gl.depth_mask(!b.values.depth_mask);
    crate::own_draw(&mut b);
}

/// A guest draw into a 4 by 4 `rgba8unorm` target with a `depth24plus-stencil8` attachment (so GL
/// reports eight stencil bits), whose blocks turn on the depth test, the stencil test (reference 0x5a)
/// and the scissor, drawn twice with the same blocks. Between the two, `change` sets one GL value
/// behind the back end's back, so the value it keeps is no longer GL's while the second draw needs the
/// value it keeps and sets nothing. The second draw must fail the check, naming exactly `name` and no
/// other value.
fn fires(name: &str, change: impl Fn(&Gl<wcontainers_opengl_es_direct::OpenGlEsContext>)) {
    use wcontainers_gpu::{
        Gpu, MAX_BINDING_SETS, MAX_COLOR_TARGETS, MAX_VERTEX_STREAMS, caps::Features, draw::*,
        format::*, resource::*, shader::*, state::*,
    };
    const PROGRAM: &str = "
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 0.0, 0.0, 1.0);
}
";
    let mut b = device();
    let target = |b: &mut Gl<_>, format| {
        let t = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format,
                width: 4,
                height: 4,
                depth_or_layers: 1,
                mip_levels: 1,
                samples: 1,
                usage: TextureUsage::RENDER,
                cube: false,
                reinterpret: false,
            })
            .expect("create_texture");
        let v = b
            .create_view(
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
            .expect("create_view");
        (t, v)
    };
    let (_t, colour) = target(&mut b, Format::Rgba8Unorm);
    let (_d, depth) = target(&mut b, Format::Depth24PlusStencil8);
    let module = naga::front::wgsl::parse_str(PROGRAM).expect("the program parses");
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .expect("the program validates");
    let shader = |b: &mut Gl<_>, entry: &str, stage, key| {
        b.create_shader(&ShaderModule {
            module: module.clone(),
            info: info.clone(),
            entry_point: entry.into(),
            stage,
            key: [key; 32],
        })
        .expect("create_shader")
    };
    let vs = shader(&mut b, "vs", ShaderStage::Vertex, 1);
    let fs = shader(&mut b, "fs", ShaderStage::Fragment, 2);
    let program = b
        .create_program(&Program::Render {
            vertex: &vs,
            fragment: Some(&fs),
        })
        .expect("create_program");
    let blend = b
        .create_blend(&BlendDesc {
            targets: [RenderTargetBlend {
                blend: None,
                writes: ColorWrites::all(),
            }; MAX_COLOR_TARGETS],
            same_for_all: true,
            alpha_to_coverage: false,
            logic_op: None,
        })
        .expect("create_blend");
    let face = StencilFace {
        compare: CompareFn::Always,
        fail: StencilOp::Keep,
        depth_fail: StencilOp::Keep,
        pass: StencilOp::Keep,
    };
    let depth_stencil = b
        .create_depth_stencil(&DepthStencilDesc {
            depth_compare: Some(CompareFn::Less),
            depth_write: true,
            stencil: Some((face, face)),
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0xff; 2],
            depth_bounds: None,
        })
        .expect("create_depth_stencil");
    let provoking = if b.caps().features.contains(Features::PROVOKING_VERTEX_FIRST) {
        ProvokingVertex::First
    } else {
        ProvokingVertex::Last
    };
    let raster = b
        .create_raster(&RasterDesc {
            fill: FillMode::Solid,
            cull: CullMode::None,
            front: FrontFace::CounterClockwise,
            depth_bias: 0,
            depth_bias_slope: 0,
            depth_bias_clamp: 0,
            depth_clip: true,
            scissor: true,
            line_width: 1.0f32.to_bits(),
            provoking,
            depth_minus_one: false,
            sample_mask: !0,
        })
        .expect("create_raster");
    let mut layout = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    layout.streams[0] = Some(VertexStream {
        stride: 8,
        step: StepMode::Vertex,
    });
    layout.attributes[0] = Some(VertexAttribute {
        location: 0,
        stream: 0,
        offset: 0,
        format: VertexFormat::Float32x2,
    });
    let layout = b
        .create_vertex_layout(&layout)
        .expect("create_vertex_layout");
    let vb = b
        .create_buffer(&BufferDesc {
            size: 24,
            usage: BufferUsage::VERTEX | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
    let corners: Vec<u8> = [-1.0f32, -1.0, 3.0, -1.0, -1.0, 3.0]
        .iter()
        .flat_map(|f| f.to_le_bytes())
        .collect();
    b.write_buffer(&vb, 0, &corners, WriteMode::Discard);
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view: &depth,
            depth: Some(AspectOps {
                load: LoadOp::Clear(1.0f32.to_bits()),
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: Some(AspectOps {
                load: LoadOp::Clear(0),
                store: StoreOp::Store,
                read_only: false,
            }),
        }),
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &colour,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear([0; 4]),
        store: StoreOp::Store,
    });
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let viewports = [Viewport {
        x: 0,
        y: 0,
        width: 4.0f32.to_bits(),
        height: 4.0f32.to_bits(),
        min_depth: 0.0f32.to_bits(),
        max_depth: 1.0f32.to_bits(),
    }];
    let scissors = [ScissorRect {
        x: 0,
        y: 0,
        width: 4,
        height: 4,
    }];
    let call = DrawCall {
        program: &program,
        blend: &blend,
        depth_stencil: &depth_stencil,
        raster: &raster,
        vertex_layout: &layout,
        bindings: [None; MAX_BINDING_SETS],
        vertex_buffers: &streams,
        index: None,
        topology: Topology::TriangleList,
        restart: false,
        viewports: &viewports,
        scissors: &scissors,
        blend_constant: [0; 4],
        stencil_reference: [0x5a; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first: 0,
            count: 3,
            first_instance: 0,
            instances: 1,
        },
    };
    b.begin_pass(&pass);
    b.draw(&call);
    assert_eq!(platform::integer(&b.gl, gles::STENCIL_BITS), 8);
    agree(&b);
    change(&b);
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| b.draw(&call)))
        .expect_err("the second draw fails the check");
    let message = failed
        .downcast_ref::<String>()
        .expect("the check's message")
        .clone();
    let prefix = format!("the back end keeps GL values GL does not hold: [\"{name}: kept ");
    assert!(message.starts_with(&prefix), "{message}");
    assert_eq!(message.matches(": kept ").count(), 1, "{message}");
}

/// The values the back end keeps that the second draw of [`fires`] needs: each, alone not GL's,
/// fails the check at that draw, named. (The line offset, the polygon mode and the provoking vertex
/// are kept only on ANGLE's extensions, which the system's EGL library does not have.)
macro_rules! each_named_at_a_guest_draw {
    ($($test:ident: $name:literal, $change:expr;)*) => {$(
        #[test]
        fn $test() {
            fires($name, $change);
        }
    )*};
}

each_named_at_a_guest_draw! {
    a_draw_names_blending_gl_does_not_hold: "blend", |b| b.gl.enable(gles::BLEND);
    a_draw_names_a_blend_equation_gl_does_not_hold: "blend equation",
        |b| b.gl.blend_equation_separate(gles::MAX, gles::MAX);
    a_draw_names_blend_factors_gl_do_not_hold: "blend factors",
        |b| b.gl.blend_func_separate(gles::SRC_ALPHA, gles::SRC_ALPHA, gles::SRC_ALPHA, gles::SRC_ALPHA);
    a_draw_names_a_colour_mask_gl_does_not_hold: "colour mask",
        |b| b.gl.color_mask(false, true, true, true);
    a_draw_names_alpha_to_coverage_gl_does_not_hold: "alpha to coverage",
        |b| b.gl.enable(gles::SAMPLE_ALPHA_TO_COVERAGE);
    a_draw_names_a_depth_test_gl_does_not_hold: "depth test", |b| b.gl.disable(gles::DEPTH_TEST);
    a_draw_names_a_depth_compare_gl_does_not_hold: "depth compare",
        |b| b.gl.depth_func(gles::NOTEQUAL);
    a_draw_names_a_depth_write_gl_does_not_hold: "depth write", |b| b.gl.depth_mask(false);
    a_draw_names_a_stencil_test_gl_does_not_hold: "stencil test",
        |b| b.gl.disable(gles::STENCIL_TEST);
    a_draw_names_a_stencil_compare_gl_does_not_hold: "stencil compare",
        |b| b.gl.stencil_func_separate(gles::BACK, gles::NOTEQUAL, 0x5a, 0xff);
    a_draw_names_a_stencil_reference_gl_does_not_hold: "stencil reference",
        |b| b.gl.stencil_func(gles::ALWAYS, 0x5b, 0xff);
    a_draw_names_a_stencil_read_mask_gl_does_not_hold: "stencil read mask",
        |b| b.gl.stencil_func(gles::ALWAYS, 0x5a, 0x0f);
    a_draw_names_stencil_operations_gl_do_not_hold: "stencil operations",
        |b| b.gl.stencil_op_separate(gles::BACK, gles::INVERT, gles::KEEP, gles::KEEP);
    a_draw_names_a_stencil_write_mask_gl_does_not_hold: "stencil write mask",
        |b| b.gl.stencil_mask(0x0f);
    a_draw_names_culling_gl_does_not_hold: "culling", |b| b.gl.enable(gles::CULL_FACE);
    a_draw_names_a_culled_face_gl_does_not_hold: "culled face",
        |b| b.gl.cull_face(if b.values.cull_face == gles::BACK { gles::FRONT } else { gles::BACK });
    a_draw_names_a_front_face_gl_does_not_hold: "front face",
        |b| b.gl.front_face(b.values.front_face ^ 1);
    a_draw_names_an_offset_gl_does_not_hold: "offset", |b| b.gl.polygon_offset(1.0, 1.0);
    a_draw_names_an_offset_clamp_gl_does_not_hold: "offset", |b| {
        assert!(b.extensions.contains("EXT_polygon_offset_clamp"));
        b.gl.polygon_offset_clamp_ext(0.0, 0.0, 1.0).expect("glPolygonOffsetClampEXT");
    };
    a_draw_names_an_offset_switch_gl_does_not_hold: "offset on", |b| {
        if b.values.polygon_offset.is_some() {
            b.gl.disable(gles::POLYGON_OFFSET_FILL)
        } else {
            b.gl.enable(gles::POLYGON_OFFSET_FILL)
        }
    };
    a_draw_names_a_scissor_test_gl_does_not_hold: "scissor test",
        |b| b.gl.disable(gles::SCISSOR_TEST);
    a_draw_names_a_viewport_gl_does_not_hold: "viewport", |b| b.gl.viewport(0, 0, 1, 1);
    a_draw_names_a_depth_range_gl_does_not_hold: "depth range", |b| b.gl.depth_rangef(0.25, 0.75);
    a_draw_names_a_scissor_gl_does_not_hold: "scissor", |b| b.gl.scissor(1, 1, 1, 1);
    a_draw_names_a_blend_constant_gl_does_not_hold: "blend constant",
        |b| b.gl.blend_color(0.5, 0.5, 0.5, 0.5);
    a_draw_names_a_clip_depth_gl_does_not_hold: "clip depth", |b| {
        assert!(b.extensions.contains("EXT_clip_control"));
        let origin = platform::integer(&b.gl, gles::CLIP_ORIGIN_EXT) as u32;
        let depth = if b.values.clip_depth == gles::ZERO_TO_ONE_EXT {
            gles::NEGATIVE_ONE_TO_ONE_EXT
        } else {
            gles::ZERO_TO_ONE_EXT
        };
        b.gl.clip_control_ext(origin, depth).expect("glClipControlEXT");
    };
    a_draw_names_a_draw_framebuffer_gl_does_not_hold: "draw framebuffer",
        |b| b.gl.bind_framebuffer(gles::DRAW_FRAMEBUFFER, 0);
}

// A value GL holds under two names (a face's, a channel's, a factor's), each wrong alone: the check
// reads each name, so the second draw of `fires` fails, naming the value, whichever one alone is
// not what the back end keeps. That draw blends nothing, so the back end keeps GL's first equation
// (FUNC_ADD for both) and factors (ONE, ZERO, ONE, ZERO); each change below differs in one of them.
each_named_at_a_guest_draw! {
    a_draw_names_a_front_stencil_read_mask_gl_does_not_hold: "stencil read mask",
        |b| b.gl.stencil_func_separate(gles::FRONT, gles::ALWAYS, 0x5a, 0x0f);
    a_draw_names_a_back_stencil_read_mask_gl_does_not_hold: "stencil read mask",
        |b| b.gl.stencil_func_separate(gles::BACK, gles::ALWAYS, 0x5a, 0x0f);
    a_draw_names_a_front_stencil_reference_gl_does_not_hold: "stencil reference",
        |b| b.gl.stencil_func_separate(gles::FRONT, gles::ALWAYS, 0x5b, 0xff);
    a_draw_names_a_back_stencil_reference_gl_does_not_hold: "stencil reference",
        |b| b.gl.stencil_func_separate(gles::BACK, gles::ALWAYS, 0x5b, 0xff);
    a_draw_names_a_front_stencil_compare_gl_does_not_hold: "stencil compare",
        |b| b.gl.stencil_func_separate(gles::FRONT, gles::NOTEQUAL, 0x5a, 0xff);
    a_draw_names_a_front_stencil_fail_operation_gl_does_not_hold: "stencil operations",
        |b| b.gl.stencil_op_separate(gles::FRONT, gles::INVERT, gles::KEEP, gles::KEEP);
    a_draw_names_a_front_stencil_depth_fail_operation_gl_does_not_hold: "stencil operations",
        |b| b.gl.stencil_op_separate(gles::FRONT, gles::KEEP, gles::INVERT, gles::KEEP);
    a_draw_names_a_front_stencil_pass_operation_gl_does_not_hold: "stencil operations",
        |b| b.gl.stencil_op_separate(gles::FRONT, gles::KEEP, gles::KEEP, gles::INVERT);
    a_draw_names_a_back_stencil_depth_fail_operation_gl_does_not_hold: "stencil operations",
        |b| b.gl.stencil_op_separate(gles::BACK, gles::KEEP, gles::INVERT, gles::KEEP);
    a_draw_names_a_back_stencil_pass_operation_gl_does_not_hold: "stencil operations",
        |b| b.gl.stencil_op_separate(gles::BACK, gles::KEEP, gles::KEEP, gles::INVERT);
    a_draw_names_a_colour_blend_equation_gl_does_not_hold: "blend equation",
        |b| b.gl.blend_equation_separate(gles::MAX, gles::FUNC_ADD);
    a_draw_names_an_alpha_blend_equation_gl_does_not_hold: "blend equation",
        |b| b.gl.blend_equation_separate(gles::FUNC_ADD, gles::MAX);
    a_draw_names_a_colour_source_factor_gl_does_not_hold: "blend factors",
        |b| b.gl.blend_func_separate(gles::SRC_ALPHA, gles::ZERO, gles::ONE, gles::ZERO);
    a_draw_names_a_colour_destination_factor_gl_does_not_hold: "blend factors",
        |b| b.gl.blend_func_separate(gles::ONE, gles::SRC_ALPHA, gles::ONE, gles::ZERO);
    a_draw_names_an_alpha_source_factor_gl_does_not_hold: "blend factors",
        |b| b.gl.blend_func_separate(gles::ONE, gles::ZERO, gles::SRC_ALPHA, gles::ZERO);
    a_draw_names_an_alpha_destination_factor_gl_does_not_hold: "blend factors",
        |b| b.gl.blend_func_separate(gles::ONE, gles::ZERO, gles::ONE, gles::SRC_ALPHA);
    a_draw_names_an_offset_factor_gl_does_not_hold: "offset",
        |b| b.gl.polygon_offset(b.values.offset.0 + 1.0, b.values.offset.1);
    a_draw_names_offset_units_gl_do_not_hold: "offset",
        |b| b.gl.polygon_offset(b.values.offset.0, b.values.offset.1 + 1.0);
    a_draw_names_a_near_depth_gl_does_not_hold: "depth range",
        |b| b.gl.depth_rangef(0.25, b.values.depth_range[1]);
    a_draw_names_a_far_depth_gl_does_not_hold: "depth range",
        |b| b.gl.depth_rangef(b.values.depth_range[0], 0.75);
}

// A GL name that holds several values (the viewport's and the scissor's x, y, width and height, the
// blend constant's and the colour mask's four channels), each part wrong alone: the second draw of
// `fires` fails, naming the value. That draw's viewport and scissor are (0, 0, 4, 4), its blend
// constant zero and its colour mask all on.
each_named_at_a_guest_draw! {
    a_draw_names_a_viewport_x_gl_does_not_hold: "viewport", |b| b.gl.viewport(1, 0, 4, 4);
    a_draw_names_a_viewport_y_gl_does_not_hold: "viewport", |b| b.gl.viewport(0, 1, 4, 4);
    a_draw_names_a_viewport_width_gl_does_not_hold: "viewport", |b| b.gl.viewport(0, 0, 3, 4);
    a_draw_names_a_viewport_height_gl_does_not_hold: "viewport", |b| b.gl.viewport(0, 0, 4, 3);
    a_draw_names_a_scissor_x_gl_does_not_hold: "scissor", |b| b.gl.scissor(1, 0, 4, 4);
    a_draw_names_a_scissor_y_gl_does_not_hold: "scissor", |b| b.gl.scissor(0, 1, 4, 4);
    a_draw_names_a_scissor_width_gl_does_not_hold: "scissor", |b| b.gl.scissor(0, 0, 3, 4);
    a_draw_names_a_scissor_height_gl_does_not_hold: "scissor", |b| b.gl.scissor(0, 0, 4, 3);
    a_draw_names_a_red_blend_constant_gl_does_not_hold: "blend constant",
        |b| b.gl.blend_color(0.5, 0.0, 0.0, 0.0);
    a_draw_names_a_green_blend_constant_gl_does_not_hold: "blend constant",
        |b| b.gl.blend_color(0.0, 0.5, 0.0, 0.0);
    a_draw_names_a_blue_blend_constant_gl_does_not_hold: "blend constant",
        |b| b.gl.blend_color(0.0, 0.0, 0.5, 0.0);
    a_draw_names_an_alpha_blend_constant_gl_does_not_hold: "blend constant",
        |b| b.gl.blend_color(0.0, 0.0, 0.0, 0.5);
    a_draw_names_a_green_colour_mask_gl_does_not_hold: "colour mask",
        |b| b.gl.color_mask(true, false, true, true);
    a_draw_names_a_blue_colour_mask_gl_does_not_hold: "colour mask",
        |b| b.gl.color_mask(true, true, false, true);
    a_draw_names_an_alpha_colour_mask_gl_does_not_hold: "colour mask",
        |b| b.gl.color_mask(true, true, true, false);
}

/// Each GL name the check reads one of several values from (a face's, a channel's, a factor's): where GL
/// answers that name alone otherwise than the back end keeps, the check names the value, and only it. The
/// context answers for the name ([`calls::Recorded::answers`]), which stands for what no call of the OpenGL
/// ES crate's trait can do: it has no glStencilMaskSeparate, so GL's front and back write masks can differ
/// only here. GL's answer for the name, plus one (wrapping), is the other value.
#[test]
fn each_name_of_a_value_gl_holds_under_several_names_is_read() {
    let b = crate::kept::recorded();
    assert_eq!(
        differences(&b.gl, &b.values, &b.extensions),
        Vec::<String>::new()
    );
    let names = [
        (gles::BLEND_EQUATION_RGB, "blend equation"),
        (gles::BLEND_EQUATION_ALPHA, "blend equation"),
        (gles::BLEND_SRC_RGB, "blend factors"),
        (gles::BLEND_DST_RGB, "blend factors"),
        (gles::BLEND_SRC_ALPHA, "blend factors"),
        (gles::BLEND_DST_ALPHA, "blend factors"),
        (gles::STENCIL_FUNC, "stencil compare"),
        (gles::STENCIL_BACK_FUNC, "stencil compare"),
        (gles::STENCIL_REF, "stencil reference"),
        (gles::STENCIL_BACK_REF, "stencil reference"),
        (gles::STENCIL_VALUE_MASK, "stencil read mask"),
        (gles::STENCIL_BACK_VALUE_MASK, "stencil read mask"),
        (gles::STENCIL_FAIL, "stencil operations"),
        (gles::STENCIL_PASS_DEPTH_FAIL, "stencil operations"),
        (gles::STENCIL_PASS_DEPTH_PASS, "stencil operations"),
        (gles::STENCIL_BACK_FAIL, "stencil operations"),
        (gles::STENCIL_BACK_PASS_DEPTH_FAIL, "stencil operations"),
        (gles::STENCIL_BACK_PASS_DEPTH_PASS, "stencil operations"),
        (gles::STENCIL_WRITEMASK, "stencil write mask"),
        (gles::STENCIL_BACK_WRITEMASK, "stencil write mask"),
    ];
    for (pname, name) in names {
        let held = platform::integer(&b.gl.inner, pname);
        b.gl.answers
            .borrow_mut()
            .insert(pname, held.wrapping_add(1));
        let got = differences(&b.gl, &b.values, &b.extensions);
        b.gl.answers.borrow_mut().clear();
        let named: Vec<&str> = got
            .iter()
            .map(|d| d.split(": kept").next().unwrap_or(""))
            .collect();
        assert_eq!(named, [name], "GL name {pname:#x}: {got:?}");
    }
}

fn device() -> Gl<wcontainers_opengl_es_direct::OpenGlEsContext> {
    use crate::{GlConfig, StandaloneGpu};
    <Gl<wcontainers_opengl_es_direct::OpenGlEsContext> as StandaloneGpu>::new(GlConfig {
        egl: None,
        off: Vec::new(),
    })
    .expect("an OpenGL ES 3.0 context from the system's EGL library")
}

/// The back end's own work checks the values it keeps: a clear made while the kept blend constant
/// is not GL's fails, though the clear itself sets no blend constant.
#[test]
#[should_panic(expected = "the back end keeps GL values GL does not hold: [\"blend constant: kept")]
fn a_clear_after_a_kept_value_gl_does_not_hold_fails_the_check() {
    use wcontainers_gpu::{ClearValue, Gpu, draw::*, format::*, resource::*};
    let mut b = device();
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 2,
            height: 2,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::RENDER,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let v = b
        .create_view(
            &t,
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
        .expect("create_view");
    b.values.blend_color = [0.25; 4];
    let rect = ScissorRect {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
    };
    let _ = b.clear_rects(&v, Format::Rgba8Unorm, ClearValue::Color([0; 4]), &[rect]);
}
