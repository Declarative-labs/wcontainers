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
    assert!(
        wrong.is_empty(),
        "the back end keeps GL values GL does not hold: {wrong:?}"
    );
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
    // The depth clamp is not asked for: Mesa answers glGet of DEPTH_CLAMP_EXT with INVALID_ENUM, and the
    // OpenGL ES crate's trait has no glIsEnabled.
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
    // GL keeps the constant clamped to 0 and 1.
    check(
        "blend constant",
        format!("{:?}", v.blend_color.map(|c| c.clamp(0.0, 1.0))),
        format!("{:?}", floats::<4>(gl, gles::BLEND_COLOR)),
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
        ("scissor", |v| v.scissor = [1, 2, 3, 4]),
        ("blend constant", |v| v.blend_color[0] = 0.5),
        ("blend constant", |v| v.blend_color[3] = 0.5),
    ];
    if b.values.viewport != [i32::MIN; 4] {
        cases.push(("viewport", |v| v.viewport[2] += 1));
    }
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
