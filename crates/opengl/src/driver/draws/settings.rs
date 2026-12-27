//! What each setting of the pipeline does to a picture, on every device: blending, the depth and stencil tests, culling,
//! the viewport, samplers, clears and maps, each stated from OpenGL 4.6's rules by numbers worked out here.

use super::*;

on_each_device! {
    each_factor_and_equation_blends_as_opengl_says
    each_target_blends_and_masks_by_its_own_rule
    each_comparison_passes_the_depths_it_names
    each_comparison_and_operation_treats_the_stencil_it_names
    faces_are_culled_by_the_way_they_turn
    a_viewport_places_what_it_draws_and_its_depths
    a_polygon_offset_moves_the_depth_by_its_units_and_slope
    a_sampler_keeps_to_its_levels_and_compares
    clears_reach_the_targets_and_the_box_they_name
    a_map_gives_and_takes_the_bytes_of_its_box
    texels_of_each_format_are_drawn_as_their_values;
    each_wrap_takes_the_texel_it_names
}

/// Places the corners of a square over the picture, at depth `depth` of clip space; `pixel` is the place in the picture a
/// fragment is at where the viewport is all of it.
pub(super) fn over(gl: &Gl<impl HostWindows>, depth: &str, fragment: &str) {
    let vertex = format!(
        "#version 330
out vec2 pixel;
void main() {{
    vec2 at = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    pixel = at * 2.0 + 2.0;
    gl_Position = vec4(at, {depth}, 1.0);
}}"
    );
    gl.program(&Sources {
        vertex: Some(&vertex),
        fragment: Some(fragment),
        ..Sources::default()
    });
    gl.vertices(&[], &[]);
}

pub(super) fn square<B: HostWindows>(gl: &Gl<B>) {
    let strip = drawn(values::MesaPrim::MESA_PRIM_TRIANGLE_STRIP);
    gl.draw(&strip, &[(0, 4, 0)]);
}

pub(super) fn filled<B: HostWindows>(gl: &Gl<B>, target: &Held<B>, texel: [u8; 4]) {
    let row = 4 * SIDE;
    let whole = [0, 0, 0, SIDE, SIDE, 1];
    gl.write(target, 0, whole, &texel.repeat(16), row);
}

/// Every byte of `got` is within one of `want`, which one rounding of 8-bit channels may take it from.
pub(super) fn near(got: &[u8], want: &[u8], what: &str) {
    let close = got.iter().zip(want).all(|(g, w)| g.abs_diff(*w) < 2);
    assert!(
        close && got.len() == want.len(),
        "{what}: {got:?}, not {want:?}"
    );
}

/// Each blend factor weighs the source or what is held, its colour and its alpha apart, and each equation combines them
/// (OpenGL 4.6, 17.3.6).
fn each_factor_and_equation_blends_as_opengl_says<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let source = [0.8f32, 0.4, 0.2, 0.6];
    over(
        gl,
        "0.0",
        "#version 330
layout(location = 0) out vec4 colour;
void main() { colour = vec4(0.8, 0.4, 0.2, 0.6); }",
    );
    let constant = [0.25f32, 0.5, 0.75, 0.35];
    gl.context.set_blend_color(&BlendColor { color: constant });
    let held = [40u8, 90, 160, 200];
    let dest = held.map(|v| f32::from(v) / 255.0);
    type Weigh = fn([f32; 4], [f32; 4], [f32; 4], usize) -> f32;
    let factors: [(u32, Weigh); 15] = [
        (PIPE_BLENDFACTOR_ZERO, |_, _, _, _| 0.0),
        (PIPE_BLENDFACTOR_ONE, |_, _, _, _| 1.0),
        (PIPE_BLENDFACTOR_SRC_COLOR, |s, _, _, c| s[c]),
        (PIPE_BLENDFACTOR_INV_SRC_COLOR, |s, _, _, c| 1.0 - s[c]),
        (PIPE_BLENDFACTOR_DST_COLOR, |_, d, _, c| d[c]),
        (PIPE_BLENDFACTOR_INV_DST_COLOR, |_, d, _, c| 1.0 - d[c]),
        (PIPE_BLENDFACTOR_SRC_ALPHA, |s, _, _, _| s[3]),
        (PIPE_BLENDFACTOR_INV_SRC_ALPHA, |s, _, _, _| 1.0 - s[3]),
        (PIPE_BLENDFACTOR_DST_ALPHA, |_, d, _, _| d[3]),
        (PIPE_BLENDFACTOR_INV_DST_ALPHA, |_, d, _, _| 1.0 - d[3]),
        (PIPE_BLENDFACTOR_CONST_COLOR, |_, _, k, c| k[c]),
        (PIPE_BLENDFACTOR_INV_CONST_COLOR, |_, _, k, c| 1.0 - k[c]),
        (PIPE_BLENDFACTOR_CONST_ALPHA, |_, _, k, _| k[3]),
        (PIPE_BLENDFACTOR_INV_CONST_ALPHA, |_, _, k, _| 1.0 - k[3]),
        (PIPE_BLENDFACTOR_SRC_ALPHA_SATURATE, |s, d, _, c| match c {
            3 => 1.0,
            _ => s[3].min(1.0 - d[3]),
        }),
    ];
    let blended = |change: &dyn Fn(&mut RtBlendState), what: &str, want: [f32; 4]| {
        filled(gl, &target, held);
        gl.blend_of(|state| {
            for rt in &mut state.rt {
                rt.blend_enable = 1;
                change(rt);
            }
        });
        square(gl);
        let want = want.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
        near(&gl.texels(&target, 0, 0, 4), &want.repeat(16), what);
    };
    for n in 0..factors.len() {
        // The alpha's factor is the one after the colour's.
        let (colour, weigh) = factors[n];
        let (alpha, weigh_alpha) = factors[(n + 1) % factors.len()];
        let of = |c| {
            if c < 3 {
                weigh(source, dest, constant, c)
            } else {
                weigh_alpha(source, dest, constant, c)
            }
        };
        let [one, none] = [PIPE_BLENDFACTOR_ONE, PIPE_BLENDFACTOR_ZERO].map(values::Blendfactor);
        blended(
            &|rt| {
                rt.rgb_src_factor = values::Blendfactor(colour);
                rt.alpha_src_factor = values::Blendfactor(alpha);
                (rt.rgb_dst_factor, rt.alpha_dst_factor) = (none, one);
            },
            &format!("the source by factor {colour}"),
            std::array::from_fn(|c| source[c] * of(c) + if c == 3 { dest[c] } else { 0.0 }),
        );
        blended(
            &|rt| {
                rt.rgb_dst_factor = values::Blendfactor(colour);
                rt.alpha_dst_factor = values::Blendfactor(alpha);
                (rt.rgb_src_factor, rt.alpha_src_factor) = (one, none);
            },
            &format!("what is held by factor {colour}"),
            std::array::from_fn(|c| dest[c] * of(c) + if c == 3 { 0.0 } else { source[c] }),
        );
    }
    type Combine = fn(f32, f32) -> f32;
    let equations: [(u32, Combine); 5] = [
        (PIPE_BLEND_ADD, |s, d| s + d),
        (PIPE_BLEND_SUBTRACT, |s, d| s - d),
        (PIPE_BLEND_REVERSE_SUBTRACT, |s, d| d - s),
        (PIPE_BLEND_MIN, f32::min),
        (PIPE_BLEND_MAX, f32::max),
    ];
    for n in 0..equations.len() {
        let ((colour, combine), (alpha, combine_alpha)) = (equations[n], equations[(n + 1) % 5]);
        blended(
            &|rt| (rt.rgb_func, rt.alpha_func) = (colour, alpha),
            &format!("equation {colour}"),
            std::array::from_fn(|c| {
                let with = if c < 3 { combine } else { combine_alpha };
                with(source[c], dest[c])
            }),
        );
    }
    gl.ok();
}

/// Each target has the blend and the channels of its own rule where the state says so, and the first's where it does not.
fn each_target_blends_and_masks_by_its_own_rule<B: HostWindows>(gl: &Gl<B>) {
    let targets = [gl.target(), gl.target(), gl.target()];
    gl.framebuffer(&[&targets[0], &targets[1], &targets[2]], None);
    over(
        gl,
        "0.0",
        "#version 330
layout(location = 0) out vec4 a;
layout(location = 1) out vec4 b;
layout(location = 2) out vec4 c;
void main() { a = vec4(0.2); b = vec4(0.4); c = vec4(0.6); }",
    );
    let masks = [
        PIPE_MASK_RGBA,
        PIPE_MASK_R | PIPE_MASK_B,
        PIPE_MASK_G | PIPE_MASK_A,
    ];
    for independent in [false, true] {
        for target in &targets {
            filled(gl, target, [20; 4]);
        }
        gl.blend_of(|state| {
            state.independent_blend_enable = independent.into();
            for (n, rt) in state.rt.iter_mut().enumerate() {
                // The first adds, the second replaces, the third adds.
                rt.blend_enable = (n != 1).into();
                rt.colormask = masks[n % 3];
            }
        });
        square(gl);
        for (n, target) in targets.iter().enumerate() {
            let drawn = 51 * (n as u8 + 1);
            let rule = if independent { n } else { 0 };
            let written = if rule == 1 { drawn } else { drawn + 20 };
            let channels = [PIPE_MASK_R, PIPE_MASK_G, PIPE_MASK_B, PIPE_MASK_A];
            let want = channels.map(|m| if masks[rule] & m != 0 { written } else { 20 });
            let got = gl.texels(target, 0, 0, 4);
            near(
                &got,
                &want.repeat(16),
                &format!("target {n}, apart {independent}"),
            );
        }
    }
    gl.ok();
}

/// Whether the comparison `func` of `a` with `b` holds (OpenGL 4.6, 17.3.3).
fn holds(func: u32, a: f32, b: f32) -> bool {
    match func {
        PIPE_FUNC_NEVER => false,
        PIPE_FUNC_LESS => a < b,
        PIPE_FUNC_EQUAL => a == b,
        PIPE_FUNC_LEQUAL => a <= b,
        PIPE_FUNC_GREATER => a > b,
        PIPE_FUNC_NOTEQUAL => a != b,
        PIPE_FUNC_GEQUAL => a >= b,
        PIPE_FUNC_ALWAYS => true,
        _ => panic!("comparison {func}"),
    }
}

const FUNCS: [u32; 8] = [
    PIPE_FUNC_NEVER,
    PIPE_FUNC_LESS,
    PIPE_FUNC_EQUAL,
    PIPE_FUNC_LEQUAL,
    PIPE_FUNC_GREATER,
    PIPE_FUNC_NOTEQUAL,
    PIPE_FUNC_GEQUAL,
    PIPE_FUNC_ALWAYS,
];

/// A square at window depth 0.5 is drawn over the depths each comparison lets it, and leaves its own there only where the state
/// writes depth and tests it.
fn each_comparison_passes_the_depths_it_names<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    let size = [SIDE, SIDE, 1];
    let depth = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_Z32_FLOAT, size, 1, 0);
    gl.framebuffer(&[&target], Some(&depth));
    over(gl, "0.0", WHITE);
    let held = [0.25f32, 0.5, 0.75, 0.5];
    for func in FUNCS {
        for (tested, writes) in [(true, true), (true, false), (false, true)] {
            filled(gl, &target, [0; 4]);
            let row = 4 * SIDE;
            let whole = [0, 0, 0, SIDE, SIDE, 1];
            gl.write(&depth, 0, whole, &floats(&held).repeat(4), row);
            gl.depth_stencil_of(tested.then_some(func), None, |state| {
                state.depth_writemask = writes.into();
            });
            square(gl);
            let passed = held.map(|d| !tested || holds(func, 0.5, d));
            let want: Vec<u8> = passed
                .iter()
                .flat_map(|p| [if *p { 255 } else { 0 }; 4])
                .collect();
            let what = format!("{func}, tested {tested}, written {writes}");
            assert_eq!(gl.texels(&target, 0, 0, 4), want.repeat(4), "{what}");
            let left: [f32; 4] = std::array::from_fn(|n| match passed[n] && tested && writes {
                true => 0.5,
                false => held[n],
            });
            assert_eq!(
                gl.texels(&depth, 0, 0, 4),
                floats(&left).repeat(4),
                "{what}"
            );
        }
    }
    gl.ok();
}

/// Each face's stencil is compared, by the bits it reads, with its own reference, and changed by the operation of what became
/// of the pixel, in the bits it writes.
fn each_comparison_and_operation_treats_the_stencil_it_names<B: HostWindows>(gl: &Gl<B>) {
    let size = [SIDE, SIDE, 1];
    let depth = gl.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_Z32_FLOAT_S8X24_UINT,
        size,
        1,
        0,
    );
    gl.framebuffer(&[], Some(&depth));
    // The right half shows its front, the left half its back.
    gl.program(&Sources {
        vertex: Some(
            "#version 330
void main() {
    int n = gl_VertexID % 6;
    ivec2 at = ivec2(n & 1, n >> 1);
    if (n > 2) at = ivec2(1) - ivec2((n - 3) & 1, (n - 3) >> 1);
    if (gl_VertexID >= 6) at = at.yx;
    float left = gl_VertexID < 6 ? -1.0 : 0.0;
    gl_Position = vec4(left + float(at.x), float(at.y) * 2.0 - 1.0, 0.0, 1.0);
}",
        ),
        fragment: Some("#version 330\nvoid main() {}"),
        ..Sources::default()
    });
    gl.vertices(&[], &[]);
    let operations: [(u32, fn(u8, u8) -> u8); 8] = [
        (PIPE_STENCIL_OP_KEEP, |old, _| old),
        (PIPE_STENCIL_OP_ZERO, |_, _| 0),
        (PIPE_STENCIL_OP_REPLACE, |_, reference| reference),
        (PIPE_STENCIL_OP_INCR, |old, _| old.saturating_add(1)),
        (PIPE_STENCIL_OP_DECR, |old, _| old.saturating_sub(1)),
        (PIPE_STENCIL_OP_INCR_WRAP, |old, _| old.wrapping_add(1)),
        (PIPE_STENCIL_OP_DECR_WRAP, |old, _| old.wrapping_sub(1)),
        (PIPE_STENCIL_OP_INVERT, |old, _| !old),
    ];
    // Rows of stencils, over depths a square at 0.5 passes in the first and third column.
    let stencils = [0u8, 5, 0x25, 255];
    let depths = [0.75f32, 0.25, 0.75, 0.25];
    let whole = [0, 0, 0, SIDE, SIDE, 1];
    let references = [5u8, 0x26];
    gl.context.set_stencil_ref(StencilRef {
        ref_value: references,
    });
    let texels: Vec<u8> = stencils
        .iter()
        .flat_map(|s| depths.map(|d| [d.to_bits(), u32::from(*s)]))
        .flat_map(|t| t.map(u32::to_le_bytes).concat())
        .collect();
    for (n, func) in FUNCS.into_iter().enumerate() {
        for two_sided in [false, true] {
            gl.write(&depth, 0, whole, &texels, 8 * SIDE);
            let pick = |by: usize| operations[(n + by) % 8];
            // By face: the comparison, the masks read and written, and the operations of a failed stencil, a failed
            // depth and a pass.
            let front = (func, 0x0f, 0xff, [pick(0), pick(1), pick(2)]);
            // The bits written are the front's every second time, so that only those read tell the faces apart.
            let writes = if n % 2 == 0 { 0x3f } else { 0xff };
            let back = (
                FUNCS[(n + 3) % 8],
                0xff,
                writes,
                [pick(3), pick(4), pick(5)],
            );
            gl.depth_stencil_of(Some(PIPE_FUNC_LESS), Some(func), |state| {
                state.depth_writemask = 0;
                for (face, (func, read, write, ops)) in state.stencil.iter_mut().zip([front, back])
                {
                    face.func = values::CompareFunc(func);
                    (face.valuemask, face.writemask) = (read, write);
                    let [fail, depth_fail, pass] = ops.map(|(op, _)| values::StencilOp(op));
                    (face.fail_op, face.zfail_op, face.zpass_op) = (fail, depth_fail, pass);
                }
                state.stencil[1].enabled = two_sided.into();
            });
            let list = drawn(values::MesaPrim::MESA_PRIM_TRIANGLES);
            gl.draw(&list, &[(0, 12, 0)]);
            let mut want = Vec::new();
            for old in stencils {
                for (x, depth) in depths.iter().enumerate() {
                    let side = usize::from(two_sided && x < 2);
                    let (func, read, write, ops) = [front, back][side];
                    // One reference alone is used where the two faces share a state.
                    let reference = references[side];
                    let seen = |v: u8| f32::from(v & read as u8);
                    let op = match (holds(func, seen(reference), seen(old)), 0.5 < *depth) {
                        (false, _) => ops[0],
                        (true, false) => ops[1],
                        (true, true) => ops[2],
                    };
                    let new = op.1(old, reference);
                    want.push(old & !(write as u8) | new & write as u8);
                }
            }
            let got = gl.aspect(&depth, 0, 0, 1, true);
            assert_eq!(got, want, "comparison {func}, two sided {two_sided}");
        }
    }
    gl.ok();
}

/// A triangle is dropped by the face the state culls, its front being the way the state says it turns.
fn faces_are_culled_by_the_way_they_turn<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    // The left half of the picture turns counter-clockwise as the window has it, the right half clockwise.
    gl.program(&Sources {
        vertex: Some(
            "#version 330
void main() {
    vec2 at[6] = vec2[](vec2(-1, -1), vec2(0, -1), vec2(-1, 7), vec2(0, -1), vec2(0, 7), vec2(1, -1));
    gl_Position = vec4(at[gl_VertexID], 0.0, 1.0);
}",
        ),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    gl.vertices(&[], &[]);
    let list = drawn(values::MesaPrim::MESA_PRIM_TRIANGLES);
    let both = PIPE_FACE_FRONT | PIPE_FACE_BACK;
    for (culled, front_ccw) in [PIPE_FACE_NONE, PIPE_FACE_FRONT, PIPE_FACE_BACK, both]
        .into_iter()
        .flat_map(|c| [(c, false), (c, true)])
    {
        filled(gl, &target, [0; 4]);
        gl.raster_of(|state| (state.cull_face, state.front_ccw) = (culled, front_ccw.into()));
        gl.draw(&list, &[(0, 6, 0)]);
        let got = gl.texels(&target, 0, 0, 4);
        // Gallium looks at a picture from its first row down, and rows grow with y of clip space: what turns
        // counter-clockwise there turns clockwise here.
        let kept = [!front_ccw, front_ccw].map(|front| {
            let face = if front {
                PIPE_FACE_FRONT
            } else {
                PIPE_FACE_BACK
            };
            culled & face == 0
        });
        let seen = [got[0] == 255, got[4 * SIDE as usize - 1] == 255];
        assert_eq!(
            seen, kept,
            "culled {culled}, front counter-clockwise {front_ccw}"
        );
    }
    gl.ok();
}

/// A viewport places clip space in the picture and in its depth range, upside down where its scale is negative, its depths from
/// the far end where the range runs backwards, from -1 to 1 or from 0 as the state clips.
fn a_viewport_places_what_it_draws_and_its_depths<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    let size = [SIDE, SIDE, 1];
    let depth = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_Z32_FLOAT, size, 1, 0);
    gl.framebuffer(&[&target], Some(&depth));
    // Red grows across clip space and green up it; its depth is 0.25.
    over(
        gl,
        "0.25",
        "#version 330
in vec2 pixel;
layout(location = 0) out vec4 colour;
void main() { colour = vec4(pixel / 4.0, gl_FragCoord.z, 1.0); }",
    );
    gl.depth_stencil(Some(PIPE_FUNC_ALWAYS), None);
    for halved in [false, true] {
        for [least, most] in [[0.0f32, 1.0], [0.2, 0.6], [0.9, 0.1]] {
            filled(gl, &target, [0; 4]);
            let zeros = floats(&[0.0; 16]);
            gl.write(&depth, 0, [0, 0, 0, SIDE, SIDE, 1], &zeros, 4 * SIDE);
            gl.raster_of(|state| state.clip_halfz = halved.into());
            let (scale, translate) = match halved {
                true => (most - least, least),
                false => ((most - least) / 2.0, (least + most) / 2.0),
            };
            gl.context.set_viewport_states(
                0,
                &[ViewportState {
                    // The right half, its two rows in the middle.
                    scale: [1.0, 1.0, scale],
                    translate: [3.0, 2.0, translate],
                    swizzle_x: values::ViewportSwizzle(0),
                    swizzle_y: values::ViewportSwizzle(2),
                    swizzle_z: values::ViewportSwizzle(4),
                    swizzle_w: values::ViewportSwizzle(6),
                }],
            );
            square(gl);
            let at = 0.25 * scale + translate;
            let what = format!("{least} to {most}, from nought {halved}");
            let depths: Vec<f32> = gl
                .texels(&depth, 0, 0, 4)
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f32::from_le_bytes(*b))
                .collect();
            for (n, d) in depths.iter().enumerate() {
                let inside = n % 4 > 1 && (1..3).contains(&(n / 4));
                let want = if inside { at } else { 0.0 };
                assert!(
                    (d - want).abs() < 1e-5,
                    "{what}, texel {n}: {d}, not {want}"
                );
            }
            let got = gl.texels(&target, 0, 0, 4);
            let texel =
                |x: f32, y: f32| [x / 4.0, y / 4.0, at, 1.0].map(|v| (v * 255.0).round() as u8);
            let mut want = vec![0; 64];
            for (x, y) in [(2, 1), (3, 1), (2, 2), (3, 2)] {
                let place = 4 * (4 * y + x);
                // The four pixels lie a quarter and three quarters across what is drawn.
                let across = |from: usize| ((from as f32 + 0.5) * 2.0).max(0.0);
                want[place..place + 4].copy_from_slice(&texel(across(x - 2), across(y - 1)));
            }
            near(&got, &want, &what);
        }
    }
    gl.ok();
}

/// A polygon offset adds its units, each twice the depth format's step at the triangle's depth, and its factor times the
/// triangle's slope, no more than its limit either way where it has one; one that is off, or a line's, adds nothing.
fn a_polygon_offset_moves_the_depth_by_its_units_and_slope<B: HostWindows>(gl: &Gl<B>) {
    let size = [SIDE, SIDE, 1];
    let depth = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_Z32_FLOAT, size, 1, 0);
    gl.framebuffer(&[], Some(&depth));
    gl.depth_stencil(Some(PIPE_FUNC_ALWAYS), None);
    // From 0.5 to 0.75 of the window's depth over the four pixels of a row: a sixteenth a pixel.
    over(gl, "at.x * 0.25 + 0.25", "#version 330\nvoid main() {}");
    let step = 2f32.powi(-24);
    for (on, units, scale, limit) in [
        (true, 0.0, 0.0, 0.0),
        (true, 1e5, 0.0, 0.0),
        (true, 0.0, 2.0, 0.0),
        (true, -1e5, 1.0, 0.0),
        (true, 1e6, 0.0, 0.01),
        (true, 0.0, -2.0, -0.03),
        (true, 1e5, 0.0, 0.5),
        (false, 1e5, 2.0, 0.0),
    ] {
        gl.raster_of(|state| {
            state.offset_tri = on.into();
            (state.offset_line, state.offset_point) = (1, 1);
            (state.offset_units, state.offset_scale) = (units, scale);
            state.offset_clamp = limit;
        });
        square(gl);
        let got = gl.texels(&depth, 0, 0, 4);
        let bias = if on {
            units * 2.0 * step + scale / 16.0
        } else {
            0.0
        };
        let bias = match limit {
            0.0 => bias,
            most if most > 0.0 => bias.min(most),
            least => bias.max(least),
        };
        for (x, texel) in got.as_chunks::<4>().0.iter().enumerate() {
            let want = 0.5 + (x % 4) as f32 / 16.0 + 1.0 / 32.0 + bias;
            let got = f32::from_le_bytes(*texel);
            assert!(
                (got - want).abs() < 1e-5,
                "{on} {units} {scale} {limit}: {got}, not {want}"
            );
        }
    }
    gl.ok();
}

/// A sampler that takes the nearest texel and wraps `wraps`, changed by `change`, bound with `view` in unit 0.
fn sampled<B: HostWindows>(
    gl: &Gl<B>,
    texture: &Held<B>,
    levels: u32,
    wraps: [u32; 2],
    change: impl FnOnce(&mut SamplerState),
) {
    let format = texture.template.format;
    let template = SamplerViewTemplate {
        format,
        astc_decode_format: 0,
        is_tex2d_from_buf: false,
        target: values::TextureTarget(PIPE_TEXTURE_2D),
        swizzle_r: values::Swizzle(0),
        swizzle_g: values::Swizzle(1),
        swizzle_b: values::Swizzle(2),
        swizzle_a: values::Swizzle(3),
        u: wcontainers_gallium::SamplerViewU {
            tex: wcontainers_gallium::SamplerViewUTex {
                first_layer: 0,
                last_layer: 0,
                first_level: 0,
                last_level: levels - 1,
                min_lod_clamp: 0.0,
            },
            buf: wcontainers_gallium::SamplerViewUBuf { offset: 0, size: 0 },
            tex2d_from_buf: Tex2dFromBuf {
                offset: 0,
                row_stride: 0,
                width: 0,
                height: 0,
            },
        },
    };
    let view = gl.context.create_sampler_view(texture, &template);
    let view = Arc::new(view.expect("a view"));
    let nearest = values::TexFilter::PIPE_TEX_FILTER_NEAREST;
    let mut state = SamplerState {
        wrap_s: values::TexWrap(wraps[0]),
        wrap_t: values::TexWrap(wraps[1]),
        wrap_r: values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_EDGE),
        min_img_filter: nearest,
        min_mip_filter: values::TexMipfilter(PIPE_TEX_MIPFILTER_NEAREST),
        mag_img_filter: nearest,
        compare_mode: values::TexCompare::PIPE_TEX_COMPARE_NONE,
        compare_func: values::CompareFunc(PIPE_FUNC_ALWAYS),
        unnormalized_coords: 0,
        max_anisotropy: 0,
        seamless_cube_map: 0,
        border_color_is_integer: 0,
        reduction_mode: values::TexReductionMode(0),
        pad: 0,
        lod_bias: 0.0,
        min_lod: 0.0,
        max_lod: 1000.0,
        border_color: [0.2f32, 0.4, 0.6, 0.8].map(f32::to_bits),
        border_color_format: values::Format(0),
    };
    change(&mut state);
    let sampler = gl.context.create_sampler_state(&state).expect("a sampler");
    let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
    gl.context
        .bind_sampler_states(fragment, 0, &[Some(&sampler)]);
    gl.context
        .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(&view)]));
}

/// The texel an index of a side of `n` texels names, none where it is the border's (OpenGL 4.6, 8.14.2).
fn wrapped(wrap: u32, i: i32, n: i32) -> Option<i32> {
    match wrap {
        PIPE_TEX_WRAP_REPEAT => Some(i.rem_euclid(n)),
        PIPE_TEX_WRAP_CLAMP_TO_EDGE => Some(i.clamp(0, n - 1)),
        PIPE_TEX_WRAP_CLAMP_TO_BORDER => (0..n).contains(&i).then_some(i),
        PIPE_TEX_WRAP_MIRROR_REPEAT => {
            let turn = i.rem_euclid(2 * n);
            Some(if turn < n { turn } else { 2 * n - 1 - turn })
        }
        _ => panic!("wrap {wrap}"),
    }
}

/// Every wrap takes the texel it names on its own axis, inside the texture and on both sides of it, the nearest one or the four
/// around the place, a border's colour where it names none.
fn each_wrap_takes_the_texel_it_names<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let texture = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_R8G8B8A8_UNORM, [4, 2, 1], 1, 0);
    // Texel (x, y) is 30 x + 100 y red.
    let red = |x: i32, y: i32| (30 * x + 100 * y) as f32;
    let texels: Vec<u8> = (0..8)
        .flat_map(|n| [red(n % 4, n / 4) as u8, 10, 20, 255])
        .collect();
    gl.write(&texture, 0, [0, 0, 0, 4, 2, 1], &texels, 16);
    // From -0.7 of the texture to 1.7 across, and as much up.
    over(
        gl,
        "0.0",
        "#version 330
in vec2 pixel;
uniform sampler2D one;
layout(location = 0) out vec4 colour;
void main() { colour = textureLod(one, pixel * 0.8 - vec2(1.1), 0.0); }",
    );
    let wraps = [
        PIPE_TEX_WRAP_REPEAT,
        PIPE_TEX_WRAP_CLAMP_TO_EDGE,
        PIPE_TEX_WRAP_CLAMP_TO_BORDER,
        PIPE_TEX_WRAP_MIRROR_REPEAT,
    ];
    let border = [0.2f32, 0.4, 0.6, 0.8].map(|v| v * 255.0);
    for (s, t) in wraps.into_iter().flat_map(|s| wraps.map(|t| (s, t))) {
        for linear in [false, true] {
            filled(gl, &target, [0; 4]);
            sampled(gl, &texture, 1, [s, t], |state| {
                if linear {
                    state.min_img_filter = values::TexFilter::PIPE_TEX_FILTER_LINEAR;
                    state.mag_img_filter = values::TexFilter::PIPE_TEX_FILTER_LINEAR;
                }
            });
            square(gl);
            let texel = |i: i32, j: i32| match (wrapped(s, i, 4), wrapped(t, j, 2)) {
                (Some(x), Some(y)) => [red(x, y), 10.0, 20.0, 255.0],
                _ => border,
            };
            let mut want = Vec::new();
            for (y, x) in (0..4).flat_map(|y| (0..4).map(move |x| (y, x))) {
                let at = [(x as f32 + 0.5) * 0.8 - 1.1, (y as f32 + 0.5) * 0.8 - 1.1];
                let (u, v) = (at[0] * 4.0, at[1] * 2.0);
                let colour = if linear {
                    let (u, v) = (u - 0.5, v - 0.5);
                    let (i, j) = (u.floor(), v.floor());
                    let (a, b) = (u - i, v - j);
                    let (i, j) = (i as i32, j as i32);
                    let weighed = [
                        ((1.0 - a) * (1.0 - b), texel(i, j)),
                        (a * (1.0 - b), texel(i + 1, j)),
                        ((1.0 - a) * b, texel(i, j + 1)),
                        (a * b, texel(i + 1, j + 1)),
                    ];
                    std::array::from_fn(|c| weighed.iter().map(|(w, t)| w * t[c]).sum())
                } else {
                    texel(u.floor() as i32, v.floor() as i32)
                };
                want.extend(colour.map(|v: f32| v.round() as u8));
            }
            let got = gl.texels(&target, 0, 0, 4);
            // A filter's weights are of 8 bits or more.
            let most = if linear { 3 } else { 1 };
            let close = got.iter().zip(&want).all(|(g, w)| g.abs_diff(*w) <= most);
            assert!(
                close,
                "wraps {s} and {t}, linear {linear}: {got:?}, not {want:?}"
            );
        }
    }
    gl.ok();
}

/// A sampler takes the level its filter, bias and range make of the one asked for, and one that compares gives how many of the
/// texels its comparison holds of.
fn a_sampler_keeps_to_its_levels_and_compares<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let clamp = [PIPE_TEX_WRAP_CLAMP_TO_EDGE; 2];
    let texture = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_R8G8B8A8_UNORM, [8, 8, 1], 4, 0);
    for level in 0..4u32 {
        let side = 8 >> level;
        let texels = [40 * (level as u8 + 1); 4].repeat((side * side) as usize);
        gl.write(&texture, level, [0, 0, 0, side, side, 1], &texels, 4 * side);
    }
    // Pixel (x, y) asks for level x, and half a level more in the upper rows.
    over(
        gl,
        "0.0",
        "#version 330
in vec2 pixel;
uniform sampler2D one;
layout(location = 0) out vec4 colour;
void main() {
    float level = floor(pixel.x) + (pixel.y > 2.0 ? 0.4 : 0.0);
    colour = textureLod(one, vec2(0.5), level);
}",
    );
    let (nearest, linear, none) = (
        PIPE_TEX_MIPFILTER_NEAREST,
        PIPE_TEX_MIPFILTER_LINEAR,
        PIPE_TEX_MIPFILTER_NONE,
    );
    for (mip, bias, least, most) in [
        (nearest, 0.0, 0.0, 1000.0),
        (linear, 0.0, 0.0, 1000.0),
        (none, 0.0, 0.0, 1000.0),
        (nearest, 0.0, 1.0, 2.0),
        (linear, 0.0, 0.5, 1.5),
        (linear, 1.0, 0.0, 1000.0),
        (linear, -0.5, 0.0, 1000.0),
        (nearest, 2.0, 0.0, 2.0),
    ] {
        sampled(gl, &texture, 4, clamp, |state| {
            state.min_mip_filter = values::TexMipfilter(mip);
            (state.lod_bias, state.min_lod, state.max_lod) = (bias, least, most);
        });
        square(gl);
        let mut want = Vec::new();
        for y in 0..4 {
            for x in 0..4 {
                let asked = x as f32 + if y >= 2 { 0.4 } else { 0.0 };
                let level = (asked + bias).clamp(least, most).clamp(0.0, 3.0);
                let level = match mip {
                    PIPE_TEX_MIPFILTER_NONE => 0.0,
                    PIPE_TEX_MIPFILTER_NEAREST => (level + 0.5).ceil() - 1.0,
                    _ => level,
                };
                want.extend([(40.0 * (level + 1.0)).round() as u8; 4]);
            }
        }
        let got = gl.texels(&target, 0, 0, 4);
        near(
            &got,
            &want,
            &format!("filter {mip}, bias {bias}, {least} to {most}"),
        );
    }
    // Compared with 0.5: texels of 0.25, 0.5 and 0.75.
    let depths = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_Z32_FLOAT, [4, 1, 1], 1, 0);
    let held = [0.25f32, 0.5, 0.75, 0.5];
    gl.write(&depths, 0, [0, 0, 0, 4, 1, 1], &floats(&held), 16);
    over(
        gl,
        "0.0",
        "#version 330
in vec2 pixel;
uniform sampler2DShadow one;
layout(location = 0) out vec4 colour;
void main() { colour = vec4(textureLod(one, vec3(pixel.x / 4.0, 0.5, 0.5), 0.0)); }",
    );
    for func in FUNCS {
        sampled(gl, &depths, 1, clamp, |state| {
            state.compare_mode = values::TexCompare::PIPE_TEX_COMPARE_R_TO_TEXTURE;
            state.compare_func = values::CompareFunc(func);
        });
        square(gl);
        let want: Vec<u8> = held
            .iter()
            .flat_map(|d| [if holds(func, 0.5, *d) { 255 } else { 0 }; 4])
            .collect();
        assert_eq!(
            gl.texels(&target, 0, 0, 4),
            want.repeat(4),
            "comparison {func}"
        );
    }
    gl.ok();
}

/// A clear reaches the targets and the aspects it names, whole, and one of a surface the box it names, of the layer named.
fn clears_reach_the_targets_and_the_box_they_name<B: HostWindows>(gl: &Gl<B>) {
    let targets = [gl.target(), gl.target(), gl.target()];
    let size = [SIDE, SIDE, 1];
    let depth = gl.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_Z32_FLOAT_S8X24_UINT,
        size,
        1,
        0,
    );
    gl.framebuffer(&[&targets[0], &targets[1], &targets[2]], Some(&depth));
    let colour = [0.2f32, 0.4, 0.6, 0.8].map(f32::to_bits);
    let held = [1.0f32.to_bits(), 9].map(u32::to_le_bytes).concat();
    for named in 0..32u32 {
        for target in &targets {
            filled(gl, target, [9; 4]);
        }
        gl.write(
            &depth,
            0,
            [0, 0, 0, SIDE, SIDE, 1],
            &held.repeat(16),
            8 * SIDE,
        );
        let mut buffers = 0;
        for n in 0..3 {
            if named & 1 << n != 0 {
                buffers |= PIPE_CLEAR_COLOR0 << n;
            }
        }
        let [of_depth, of_stencil] = [8, 16].map(|bit| named & bit != 0);
        if of_depth {
            buffers |= PIPE_CLEAR_DEPTH;
        }
        if of_stencil {
            buffers |= PIPE_CLEAR_STENCIL;
        }
        gl.context.clear(buffers, 0, 0, None, &colour, 0.25, 0x1a5);
        for (n, target) in targets.iter().enumerate() {
            let want = if named & 1 << n != 0 {
                [51, 102, 153, 204]
            } else {
                [9; 4]
            };
            assert_eq!(
                gl.texels(target, 0, 0, 4),
                want.repeat(16),
                "{named:#b}, target {n}"
            );
        }
        let want = floats(&[if of_depth { 0.25 } else { 1.0 }]).repeat(16);
        assert_eq!(gl.texels(&depth, 0, 0, 4), want, "{named:#b}, depth");
        let want = [if of_stencil { 0xa5 } else { 9 }; 16];
        assert_eq!(
            gl.aspect(&depth, 0, 0, 1, true),
            want,
            "{named:#b}, stencil"
        );
    }
    // A box of a layer of a level.
    let array = gl.texture(
        PIPE_TEXTURE_2D_ARRAY,
        PIPE_FORMAT_R8G8B8A8_UNORM,
        [8, 8, 3],
        2,
        0,
    );
    for layer in 0..3 {
        gl.write(&array, 1, [0, 0, layer, 4, 4, 1], &[9; 64], 16);
    }
    let surface = |texture: &'_ Held<B>, level, layer| Surface {
        reference: Reference { count: 0 },
        format: texture.template.format,
        nr_samples: 0,
        first_layer: layer,
        last_layer: layer,
        level,
        texture: None,
    };
    let mut named = surface(&array, 1, 1);
    named.texture = Some(&array);
    gl.context
        .clear_render_target(&named, &colour, 1, 2, 3, 1, false);
    for layer in 0..3 {
        let rows = match layer {
            1 => picture(["....", "....", ".###", "...."], [51, 102, 153, 204]),
            _ => vec![0; 64],
        };
        let want: Vec<u8> = rows.iter().map(|b| if *b == 0 { 9 } else { *b }).collect();
        assert_eq!(gl.texels(&array, 1, layer, 4), want, "layer {layer}");
    }
    for (flags, of_depth, of_stencil) in [
        (PIPE_CLEAR_DEPTH, true, false),
        (PIPE_CLEAR_STENCIL, false, true),
        (PIPE_CLEAR_DEPTHSTENCIL, true, true),
    ] {
        gl.write(
            &depth,
            0,
            [0, 0, 0, SIDE, SIDE, 1],
            &held.repeat(16),
            8 * SIDE,
        );
        let mut named = surface(&depth, 0, 0);
        named.texture = Some(&depth);
        gl.context
            .clear_depth_stencil(&named, flags, 0.25, 0x1a5, 2, 0, 1, 4, false);
        let column = |inside: bool, a: f32, b: f32| if inside { a } else { b };
        let depths: Vec<f32> = (0..16)
            .map(|n| column(of_depth && n % 4 == 2, 0.25, 1.0))
            .collect();
        assert_eq!(gl.texels(&depth, 0, 0, 4), floats(&depths), "{flags}");
        let stencils: Vec<u8> = (0..16)
            .map(|n| column(of_stencil && n % 4 == 2, 165.0, 9.0) as u8)
            .collect();
        assert_eq!(gl.aspect(&depth, 0, 0, 1, true), stencils, "{flags}");
    }
    gl.ok();
}

/// A map of a box gives the bytes held there, and writes back what the caller leaves in them: all of it at the unmap, or the
/// parts the caller flushes itself; of a buffer's range, a texture's level and layers, and depth beside its stencil.
fn a_map_gives_and_takes_the_bytes_of_its_box<B: HostWindows>(gl: &Gl<B>) {
    let flags = |f: u32| values::MapFlags(f);
    let numbers: Vec<u8> = (0..64).collect();
    let buffer = gl.buffer(&numbers);
    let bytes = |gl: &Gl<B>, buffer: &Held<B>| {
        let area = pipe_box([0, 0, 0, 64, 1, 1]);
        let mapped = gl
            .context
            .buffer_map(buffer, 0, flags(PIPE_MAP_READ), &area);
        let mapped = mapped.expect("a map");
        let held = mapped.bytes.clone();
        gl.context.buffer_unmap(mapped.mapping, &held);
        held[..64].to_vec()
    };
    assert_eq!(bytes(gl, &buffer), numbers);
    let area = pipe_box([8, 0, 0, 16, 1, 1]);
    let both = PIPE_MAP_READ | PIPE_MAP_WRITE;
    let mut mapped = gl
        .context
        .buffer_map(&buffer, 0, flags(both), &area)
        .expect("a map");
    assert_eq!(mapped.bytes[..16], numbers[8..24]);
    mapped.bytes[..16].fill(200);
    gl.context.buffer_unmap(mapped.mapping, &mapped.bytes);
    let mut want = numbers.clone();
    want[8..24].fill(200);
    assert_eq!(bytes(gl, &buffer), want);
    // Of a map whose parts the caller flushes, those alone are written.
    let mut mapped = gl
        .context
        .buffer_map(
            &buffer,
            0,
            flags(PIPE_MAP_WRITE | PIPE_MAP_FLUSH_EXPLICIT),
            &area,
        )
        .expect("a map");
    mapped.bytes.fill(100);
    let part = pipe_box([4, 0, 0, 8, 1, 1]);
    gl.context
        .helper_transfer_flush_region(&mapped.mapping, &mapped.bytes, &part);
    gl.context.buffer_unmap(mapped.mapping, &mapped.bytes);
    want[12..20].fill(100);
    assert_eq!(bytes(gl, &buffer), want);

    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let array = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [8, 8, 4], 2, 0);
    let texel = |x: u32, y: u32, layer: u32| [x as u8, y as u8, layer as u8, 77];
    for layer in 0..4 {
        let texels: Vec<u8> = (0..16).flat_map(|n| texel(n % 4, n / 4, layer)).collect();
        gl.write(&array, 1, [0, 0, layer, 4, 4, 1], &texels, 16);
    }
    // Two columns and three rows of layers 1 and 2.
    let area = pipe_box([1, 1, 1, 2, 3, 2]);
    let mut mapped = gl
        .context
        .helper_transfer_map(&array, 1, flags(both), &area)
        .expect("a map");
    let place = |layer: usize, y: usize, x: usize| {
        layer * mapped.layer_stride as usize + y * mapped.stride as usize + 4 * x
    };
    for (layer, y, x) in (0..12).map(|n| (n / 6, n / 2 % 3, n % 2)) {
        let at = place(layer, y, x);
        let want = texel(x as u32 + 1, y as u32 + 1, layer as u32 + 1);
        assert_eq!(mapped.bytes[at..at + 4], want, "{layer} {y} {x}");
    }
    let last = place(1, 2, 1);
    mapped.bytes[last..last + 4].copy_from_slice(&[9; 4]);
    gl.context
        .helper_transfer_unmap(mapped.mapping, &mapped.bytes);
    for layer in 0..4 {
        let want: Vec<u8> = (0..16)
            .flat_map(|n| match (n, layer) {
                (14, 2) => [9; 4],
                _ => texel(n % 4, n / 4, layer),
            })
            .collect();
        assert_eq!(gl.texels(&array, 1, layer, 4), want, "layer {layer}");
    }

    for (format, bytes) in [
        (PIPE_FORMAT_Z32_FLOAT_S8X24_UINT, 8),
        (PIPE_FORMAT_Z24_UNORM_S8_UINT, 4),
    ] {
        let depth = gl.texture(PIPE_TEXTURE_2D, format, [2, 2, 1], 1, 0);
        let word = |n: u8| -> Vec<u8> {
            match bytes {
                8 => [(f32::from(n) / 4.0).to_bits(), u32::from(n) + 60]
                    .map(u32::to_le_bytes)
                    .concat(),
                // Its depth in the low 24 bits.
                _ => (u32::from(n) << 22 | u32::from(n + 60) << 24)
                    .to_le_bytes()
                    .to_vec(),
            }
        };
        let texels: Vec<u8> = (0..4).flat_map(word).collect();
        gl.write(&depth, 0, [0, 0, 0, 2, 2, 1], &texels, 2 * bytes);
        let whole = pipe_box([0, 0, 0, 2, 2, 1]);
        let mapped = gl
            .context
            .helper_transfer_map(&depth, 0, flags(both), &whole)
            .expect("a map");
        for row in 0..2 {
            let (at, n) = (row * mapped.stride as usize, 2 * bytes as usize);
            assert_eq!(
                mapped.bytes[at..at + n],
                texels[row * n..row * n + n],
                "{format}"
            );
        }
        gl.context
            .helper_transfer_unmap(mapped.mapping, &mapped.bytes);
        assert_eq!(
            gl.aspect(&depth, 0, 0, 1, true),
            [60, 61, 62, 63],
            "{format}"
        );
    }
    gl.ok();
}

/// Texels of each format, given as their bytes, are sampled as the values the format says.
fn texels_of_each_format_are_drawn_as_their_values<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    over(
        gl,
        "0.0",
        "#version 330
in vec2 pixel;
uniform sampler2D one;
layout(location = 0) out vec4 colour;
void main() { colour = texelFetch(one, ivec2(pixel.x, 0) % 2, 0); }",
    );
    // Each format, its two texels, and what each is of 255.
    let cases: Vec<(u32, Vec<u8>, [[u8; 4]; 2])> = vec![
        (
            PIPE_FORMAT_R8G8B8A8_UNORM,
            vec![1, 2, 3, 4, 50, 60, 70, 80],
            [[1, 2, 3, 4], [50, 60, 70, 80]],
        ),
        (
            PIPE_FORMAT_B8G8R8A8_UNORM,
            vec![1, 2, 3, 4, 50, 60, 70, 80],
            [[3, 2, 1, 4], [70, 60, 50, 80]],
        ),
        (
            PIPE_FORMAT_R8_UNORM,
            vec![11, 222],
            [[11, 0, 0, 255], [222, 0, 0, 255]],
        ),
        (
            PIPE_FORMAT_R8G8_UNORM,
            vec![11, 222, 33, 44],
            [[11, 222, 0, 255], [33, 44, 0, 255]],
        ),
        (
            PIPE_FORMAT_R16G16B16A16_FLOAT,
            // 0.2, 0.4, 0.6, 0.8, 1, 0, 0.2 and 0.4.
            [0x3266u16, 0x3666, 0x38cd, 0x3a66, 0x3c00, 0, 0x3266, 0x3666]
                .iter()
                .flat_map(|v| v.to_le_bytes())
                .collect(),
            [[51, 102, 153, 204], [255, 0, 51, 102]],
        ),
        (
            PIPE_FORMAT_R32G32B32A32_FLOAT,
            floats(&[0.2, 0.4, 0.6, 0.8, 1.0, 0.0, 0.2, 0.4]),
            [[51, 102, 153, 204], [255, 0, 51, 102]],
        ),
        (
            PIPE_FORMAT_B8G8R8X8_UNORM,
            vec![1, 2, 3, 4, 50, 60, 70, 80],
            [[3, 2, 1, 255], [70, 60, 50, 255]],
        ),
    ];
    let clamp = [PIPE_TEX_WRAP_CLAMP_TO_EDGE; 2];
    let target_of = values::TextureTarget(PIPE_TEXTURE_2D);
    let mut seen = 0;
    for (format, texels, want) in cases {
        let of = values::Format(format);
        if !gl
            .driver
            .is_format_supported(of, target_of, 0, 0, PIPE_BIND_SAMPLER_VIEW)
        {
            continue;
        }
        seen += 1;
        let texture = gl.texture(PIPE_TEXTURE_2D, format, [2, 1, 1], 1, 0);
        let row = texels.len() as u32;
        gl.write(&texture, 0, [0, 0, 0, 2, 1, 1], &texels, row);
        sampled(gl, &texture, 1, clamp, |_| {});
        square(gl);
        let want = [want.concat(), want.concat()].concat().repeat(4);
        near(
            &gl.texels(&target, 0, 0, 4),
            &want,
            &format!("format {format}"),
        );
    }
    assert!(seen > 4, "{seen} formats");
    gl.ok();
}
