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
