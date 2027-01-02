//! Points larger than a pixel on a device that draws points of one size, each a square: of a vertex, a geometry and an evaluation
//! program, with what each reads, names and passes on.

use super::primitives::layers_of;
use super::seen::image;
use super::settings::{filled, near, over, square};
use super::stages::{PLAIN, plain_sampler, view_of};
use super::*;
use values::MesaPrim as P;
use values::MesaShaderStage as S;

on_each_device! {
    ;
    a_wide_point_is_given_what_its_program_samples
    wide_points_of_a_geometry_program_go_to_their_layers
    a_coordinate_goes_after_every_value_either_program_names
    a_wide_point_is_filled_and_faces_front_whatever_the_state_says
    a_wide_point_keeps_to_the_sample_mask
    a_size_an_evaluation_programs_triangles_have_is_nothing_to_them
    a_point_of_a_patch_is_as_wide_in_every_viewport
    wide_points_that_name_a_layer_take_turns_with_those_that_do_not
    layers_drawn_apart_read_a_buffers_image_from_where_it_starts
}

/// Gives `stage` a picture of one texel seen with its channels turned about, and one of integers whose border is `border`.
fn sampled<B: HostWindows>(gl: &Gl<B>, stage: S, texel: [u8; 4], border: [u32; 4]) {
    let own = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_R8G8B8A8_UNORM, [1, 1, 1], 1, 0);
    gl.write(&own, 0, [0, 0, 0, 1, 1, 1], &texel, 4);
    let whole = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_R8G8B8A8_UINT, [1, 1, 1], 1, 0);
    gl.write(&whole, 0, [0, 0, 0, 1, 1, 1], &[1; 4], 4);
    let views = [(&own, [2, 1, 0, 3]), (&whole, PLAIN)].map(|(texture, swizzle)| {
        let kind = (PIPE_TEXTURE_2D, texture.template.format.0);
        view_of(gl, texture, kind, [0, 0], [0, 0], swizzle)
    });
    let mut state = plain_sampler();
    let plain = gl.context.create_sampler_state(&state).expect("a sampler");
    state.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
    (state.border_color, state.border_color_is_integer) = (border, 1);
    let bordered = gl.context.create_sampler_state(&state).expect("a sampler");
    gl.context
        .bind_sampler_states(stage, 0, &[Some(&plain), Some(&bordered)]);
    let views = views.each_ref().map(Some);
    gl.context.set_sampler_views(stage, 0, 2, 0, Some(&views));
}

/// Gives `stage` the constants `values` at each slot its one block may have.
fn constants<B: HostWindows>(gl: &Gl<B>, stage: S, values: &[f32; 4]) {
    let bytes = floats(values);
    for slot in [0, 1] {
        let held = ConstantBuffer {
            buffer: None,
            buffer_offset: 0,
            buffer_size: 16,
            user_buffer: Some(&bytes),
        };
        gl.context.set_constant_buffer(stage, slot, Some(&held));
    }
}

/// A vertex program that gives a wide point's place and size gives what it samples too, its channels turned and its border's
/// colour, and each program reads its own constants, in the slot the point's square reads its own from.
fn a_wide_point_is_given_what_its_program_samples<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some(
            "#version 330
uniform sampler2D one;
uniform usampler2D two;
uniform vec4 placed;
flat out vec4 told;
void main() {
    gl_Position = vec4(placed.xy + vec2(0.0, float(gl_VertexID)), 0.0, 1.0);
    gl_PointSize = placed.z;
    told = vec4(textureLod(one, vec2(0.5), 0.0).xy, vec2(textureLod(two, vec2(3.0, 0.5), 0.0).xy) / 255.0);
}",
        ),
        fragment: Some(
            "#version 330
flat in vec4 told;
uniform vec4 added;
layout(location = 0) out vec4 colour;
void main() { colour = told + added; }",
        ),
        ..Sources::default()
    });
    sampled(gl, S::MESA_SHADER_VERTEX, [10, 20, 30, 40], [50, 60, 0, 0]);
    constants(gl, S::MESA_SHADER_VERTEX, &[-0.5, -0.5, 2.0, 0.0]);
    constants(gl, S::MESA_SHADER_FRAGMENT, &[0.2, 0.0, 0.0, 0.4]);
    gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 2, 0)]);
    // Two points of two pixels a side, one above the other in the left half.
    let texel = [30 + 51, 20, 50, 60 + 102];
    let row = [texel, texel, [0; 4], [0; 4]].concat();
    near(&gl.texels(&target, 0, 0, 4), &row.repeat(4), "two points");
    gl.ok();
}

/// A geometry program's wide points go to the layers it names, each fragment told its layer and its place in the point, from what
/// the program samples and its own constants; another program after it, of as many values, gives its own.
pub(super) fn wide_points_of_a_geometry_program_go_to_their_layers<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let targets = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, 3], 1, 0);
    gl.vertices(&[], &[]);
    let geometry = S::MESA_SHADER_GEOMETRY;
    sampled(gl, geometry, [10, 20, 30, 40], [0; 4]);
    constants(gl, geometry, &[0.2, 0.0, 0.0, 0.0]);
    layers_of(gl, &targets, None, [1, 2]);
    for (channel, value) in [("x", 30u8), ("y", 20)] {
        for layer in 0..3 {
            let whole = [0, 0, layer, SIDE, SIDE, 1];
            gl.write(&targets, 0, whole, &[1; 64], 16);
        }
        gl.program(&Sources {
            vertex: Some(
                "#version 430
flat out int number;
void main() { number = gl_VertexID; gl_Position = vec4(0.0); }",
            ),
            geometry: Some(&format!(
                "#version 430
layout(points) in;
layout(points, max_vertices = 1) out;
uniform sampler2D one;
uniform usampler2D two;
layout(std140) uniform Added {{ vec4 added; }};
flat in int number[];
flat out float told;
void main() {{
    gl_Position = vec4(-0.5, float(number[0]) - 0.5, 0.0, 1.0);
    gl_PointSize = 2.0;
    gl_Layer = number[0];
    told = textureLod(one, vec2(0.5), 0.0).{channel} + added.x + float(textureLod(two, vec2(0.5), 0.0).x) / 255.0;
    EmitVertex();
}}"
            )),
            fragment: Some(
                "#version 430
flat in float told;
layout(location = 0) out vec4 colour;
void main() {
    colour = vec4(told, gl_PointCoord.x > 0.5 ? 1.0 : 0.0, float(gl_Layer) * 0.4, 1.0);
}",
            ),
            ..Sources::default()
        });
        gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 2, 0)]);
        for layer in 0..3u32 {
            let texel = |across| {
                [
                    value + 51 + 1,
                    across,
                    102 * layer.saturating_sub(1) as u8,
                    255,
                ]
            };
            let own = [texel(0), texel(255), [1; 4], [1; 4]].concat().repeat(2);
            let beside = [1; 32].to_vec();
            let want = match layer {
                0 => [beside.clone(), beside],
                1 => [own, beside],
                _ => [beside, own],
            };
            let what = format!("{channel}, layer {layer}");
            near(&gl.texels(&targets, 0, layer, 4), &want.concat(), &what);
        }
    }
    gl.ok();
}

/// The place in a wide point is passed after every value the program before gives and every one the program after reads, of
/// programs compiled apart: a value nothing is written to reads nought, though another pair of programs passed the place there.
pub(super) fn a_coordinate_goes_after_every_value_either_program_names<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    let gives = |values: usize, point: bool| {
        let declared: String = (0..values)
            .map(|n| format!("layout(location = {n}) out vec4 v{n};\n"))
            .collect();
        let given: String = (0..values)
            .map(|n| format!("    v{n} = vec4(0.2, 0.4, 0.0, 0.0);\n"))
            .collect();
        let point = match point {
            true => "gl_Position = vec4(0.0, 0.0, 0.0, 1.0);\n    gl_PointSize = 4.0;",
            false => "",
        };
        (declared, format!("{given}    {point}\n"))
    };
    for by_geometry in [false, true] {
        for (values, unread) in [(1, 5), (4, 0), (1, 2), (4, 0), (1, 5)] {
            let (declared, given) = gives(values, true);
            match by_geometry {
                false => gl.program(&Sources {
                    vertex: Some(&format!(
                        "#version 430\n{declared}void main() {{\n{given}}}"
                    )),
                    ..Sources::default()
                }),
                true => gl.program(&Sources {
                    vertex: Some("#version 430\nvoid main() { gl_Position = vec4(0.0); }"),
                    geometry: Some(&format!(
                        "#version 430
layout(points) in;
layout(points, max_vertices = 1) out;
{declared}void main() {{\n{given}    EmitVertex();\n}}"
                    )),
                    ..Sources::default()
                }),
            }
            let geometry = gl.context.set.borrow().shaders[Stage::Geometry as usize].clone();
            let more = match unread {
                0 => String::new(),
                n => format!("layout(location = {n}) in vec4 unwritten;"),
            };
            let read = if unread == 0 {
                "vec4(0.0)"
            } else {
                "unwritten"
            };
            gl.program(&Sources {
                fragment: Some(&format!(
                    "#version 430
layout(location = 0) in vec4 given;
{more}
layout(location = 0) out vec4 colour;
void main() {{ colour = vec4(given.xy, gl_PointCoord.x > 0.5 ? 1.0 : 0.0, 1.0) - {read}; }}"
                )),
                ..Sources::default()
            });
            gl.context.bind_gs_state(geometry.as_ref());
            filled(gl, &target, [0; 4]);
            gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 1, 0)]);
            let row = [
                [51, 102, 0, 255],
                [51, 102, 0, 255],
                [51, 102, 255, 255],
                [51, 102, 255, 255],
            ];
            let what = format!("{values} given, {unread} unread, by geometry {by_geometry}");
            near(&gl.texels(&target, 0, 0, 4), &row.concat().repeat(4), &what);
        }
    }
    gl.ok();
}

/// A wide point has no face to cull and no back, and no offset of a triangle's moves its depth: its stencil is the front's.
fn a_wide_point_is_filled_and_faces_front_whatever_the_state_says<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    let both = PIPE_FORMAT_Z32_FLOAT_S8X24_UINT;
    let deep = gl.texture(PIPE_TEXTURE_2D, both, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], Some(&deep));
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some(
            "#version 330
void main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); gl_PointSize = 4.0; }",
        ),
        fragment: Some(
            "#version 330
layout(location = 0) out vec4 colour;
void main() { colour = gl_FrontFacing ? vec4(1.0) : vec4(0.4); }",
        ),
        ..Sources::default()
    });
    let culls = [
        PIPE_FACE_NONE,
        PIPE_FACE_FRONT,
        PIPE_FACE_BACK,
        PIPE_FACE_FRONT_AND_BACK,
    ];
    let half = SIDE as f32 / 2.0;
    for (cull, turned, up) in culls
        .into_iter()
        .flat_map(|c| [(c, 0, 1.0f32), (c, 1, 1.0), (c, 1, -1.0)])
    {
        gl.context.set_viewport_states(
            0,
            &[ViewportState {
                scale: [half, half * up, 0.5],
                translate: [half, half, 0.5],
                swizzle_x: values::ViewportSwizzle(0),
                swizzle_y: values::ViewportSwizzle(2),
                swizzle_z: values::ViewportSwizzle(4),
                swizzle_w: values::ViewportSwizzle(6),
            }],
        );
        filled(gl, &target, [0; 4]);
        let all = PIPE_CLEAR_DEPTH | PIPE_CLEAR_STENCIL;
        gl.context.clear(all, 0, 0, None, &[0; 4], 1.0, 0);
        gl.raster_of(|state| {
            (state.cull_face, state.front_ccw) = (cull, turned);
            (state.fill_front, state.fill_back) = (PIPE_POLYGON_MODE_LINE, PIPE_POLYGON_MODE_LINE);
            (state.offset_tri, state.offset_units, state.offset_scale) = (1, 1e6, 3.0);
        });
        gl.depth_stencil_of(Some(PIPE_FUNC_ALWAYS), Some(PIPE_FUNC_ALWAYS), |state| {
            (state.stencil[0].writemask, state.stencil[1].writemask) = (0x3f, 0xff);
        });
        gl.context.set_stencil_ref(StencilRef {
            ref_value: [0xc5, 0x3a],
        });
        gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 1, 0)]);
        let what = format!("culling {cull}, turned {turned}, up {up}");
        assert_eq!(gl.texels(&target, 0, 0, 4), [255; 64], "{what}");
        assert_eq!(gl.texels(&deep, 0, 0, 4), floats(&[0.5; 16]), "{what}");
        assert_eq!(gl.aspect(&deep, 0, 0, 1, true), [0x05; 16], "{what}");
    }
    gl.ok();
}

/// A wide point is drawn in the samples the mask names alone.
fn a_wide_point_keeps_to_the_sample_mask<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let many = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 4);
    gl.framebuffer(&[&many], None);
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some(
            "#version 330
void main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); gl_PointSize = 4.0; }",
        ),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    gl.raster_of(|state| (state.multisample, state.point_size_per_vertex) = (1, 1));
    for (mask, share) in [(0b0101u32, 128u8), (0b1000, 64), (0b1111, 255)] {
        gl.context
            .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &[0; 4], 0.0, 0);
        gl.context.set_sample_mask(mask);
        gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 1, 0)]);
        gl.context.set_sample_mask(u32::MAX);
        let to = gl.target();
        let whole = area(0, 0, 0, 4, 4, 1);
        gl.context
            .blit(&blit((&many, 0, whole), (&to, 0, whole), PIPE_MASK_RGBA));
        near(&gl.texels(&to, 0, 0, 4), &[share; 64], &format!("{mask:b}"));
    }
    gl.ok();
}

/// The size of a point an evaluation program writes is nothing to the triangles it makes.
fn a_size_an_evaluation_programs_triangles_have_is_nothing_to_them<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    let evaluation = |mode: &str| {
        format!(
            "#version 410
layout(quads, equal_spacing, ccw{mode}) in;
void main() {{
    gl_Position = vec4(gl_TessCoord.x - 1.0, gl_TessCoord.y * 2.0 - 1.0, 0.0, 1.0);
    gl_PointSize = 2.0;
}}"
        )
    };
    let whole = ["##..", "##..", "##..", "##.."];
    // The left half's corners, each a point of two pixels a side of which the half inside the picture is seen.
    let corners = ["###.", "....", "....", "###."];
    for (mode, rows) in [("", whole), (", point_mode", corners)] {
        filled(gl, &target, [0; 4]);
        gl.program(&Sources {
            vertex: Some("#version 410\nvoid main() { gl_Position = vec4(0.0); }"),
            control: Some(
                "#version 410
layout(vertices = 1) out;
void main() {
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}",
            ),
            evaluation: Some(&evaluation(mode)),
            fragment: Some(WHITE),
            ..Sources::default()
        });
        gl.draw(&drawn(P::MESA_PRIM_PATCHES), &[(0, 1, 0)]);
        let got = gl.texels(&target, 0, 0, 4);
        assert_eq!(got, picture(rows, [255; 4]), "{mode}");
    }
    gl.ok();
}

/// A point an evaluation program places is as many pixels wide as it says in the viewport set then.
fn a_point_of_a_patch_is_as_wide_in_every_viewport<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    gl.program(&Sources {
        vertex: Some("#version 410\nvoid main() { gl_Position = vec4(0.0); }"),
        control: Some(
            "#version 410
layout(vertices = 1) out;
void main() {
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}",
        ),
        evaluation: Some(
            "#version 410
layout(quads, point_mode) in;
void main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); gl_PointSize = 2.0; }",
        ),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    // The middle of the picture, then of its lower left quarter.
    for (half, rows) in [
        (2.0, ["....", ".##.", ".##.", "...."]),
        (1.0, ["##..", "##..", "....", "...."]),
        (2.0, ["....", ".##.", ".##.", "...."]),
    ] {
        gl.context.set_viewport_states(
            0,
            &[ViewportState {
                scale: [half, half, 0.5],
                translate: [half, half, 0.5],
                swizzle_x: values::ViewportSwizzle(0),
                swizzle_y: values::ViewportSwizzle(2),
                swizzle_z: values::ViewportSwizzle(4),
                swizzle_w: values::ViewportSwizzle(6),
            }],
        );
        filled(gl, &target, [0; 4]);
        gl.draw(&drawn(P::MESA_PRIM_PATCHES), &[(0, 1, 0)]);
        let got = gl.texels(&target, 0, 0, 4);
        assert_eq!(got, picture(rows, [255; 4]), "a viewport of half {half}");
    }
    gl.ok();
}

/// Layers drawn one at a time each read an image of a buffer from the place it starts at, which is none a device binds at.
fn layers_drawn_apart_read_a_buffers_image_from_where_it_starts<B: HostWindows>(gl: &Gl<B>) {
    let word = PIPE_FORMAT_R32_UINT;
    let targets = gl.texture(PIPE_TEXTURE_2D_ARRAY, word, [SIDE, SIDE, 2], 1, 0);
    layers_of(gl, &targets, None, [0, 1]);
    gl.vertices(&[], &[]);
    let words: Vec<u8> = (0..200u32).flat_map(|n| (n + 7).to_le_bytes()).collect();
    let held = gl.buffer(&words);
    let read = ImageView {
        shader_access: PIPE_IMAGE_ACCESS_READ as u16,
        ..image(&held, word, (0, 0), [4 * 69, 4 * 20])
    };
    gl.context
        .set_shader_images(S::MESA_SHADER_FRAGMENT, 0, 1, 0, Some(&[read]));
    gl.program(&Sources {
        vertex: Some(
            "#version 430
flat out int number;
void main() { number = gl_VertexID; gl_Position = vec4(0.0); }",
        ),
        geometry: Some(
            "#version 430
layout(points) in;
layout(triangle_strip, max_vertices = 4) out;
flat in int number[];
void main() {
    for (int i = 0; i < 4; i++) {
        gl_Position = vec4(vec2(i & 1, i >> 1) * 2.0 - 1.0, 0.0, 1.0);
        gl_Layer = number[0];
        EmitVertex();
    }
}",
        ),
        fragment: Some(
            "#version 430
layout(r32ui, binding = 0) readonly uniform uimageBuffer words;
layout(location = 0) out uvec4 colour;
void main() { colour = uvec4(imageLoad(words, int(gl_FragCoord.x) + 10 * gl_Layer).x); }",
        ),
        ..Sources::default()
    });
    gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 2, 0)]);
    for layer in 0..2 {
        let row = [0, 1, 2, 3].map(|x: u32| (69 + 7 + 10 * layer + x).to_le_bytes());
        let got = gl.texels(&targets, 0, layer, 4);
        assert_eq!(got, row.concat().repeat(4), "layer {layer}");
    }
    gl.context
        .set_shader_images(S::MESA_SHADER_FRAGMENT, 0, 0, 1, None);
    // A draw of one layer after it reads its own image as before.
    over(
        gl,
        "0.0",
        "#version 330\nlayout(location = 0) out uvec4 c;\nvoid main() { c = uvec4(9u); }",
    );
    square(gl);
    assert_eq!(gl.texels(&targets, 0, 0, 4), [9, 0, 0, 0].repeat(16));
    gl.ok();
}

/// Wide points of two geometry programs that take turns, one that names the layer each goes to and one that names none, go where each says,
/// of three layers; and so do points a patch is cut into before each.
fn wide_points_that_name_a_layer_take_turns_with_those_that_do_not<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let targets = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, 3], 1, 0);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    layers_of(gl, &targets, None, [0, 2]);
    for tessellated in [false, true, false] {
        for layer in [None, Some(2u32), None, Some(1)] {
            for z in 0..3 {
                let whole = [0, 0, z, SIDE, SIDE, 1];
                gl.write(&targets, 0, whole, &[1; 64], 16);
            }
            // By a number no compiler knows, so that the layer is told to the fragments by the program.
            let named = layer.map_or(String::new(), |n| {
                format!("gl_Layer = gl_PrimitiveIDIn + {n}; ")
            });
            let told = if layer.is_some() {
                "float(gl_Layer) * 0.4"
            } else {
                "0.2"
            };
            gl.program(&Sources {
                vertex: Some("#version 430\nvoid main() { gl_Position = vec4(0.0); }"),
                control: tessellated.then_some(
                    "#version 430
layout(vertices = 1) out;
void main() {
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}",
                ),
                evaluation: tessellated.then_some(
                    "#version 430
layout(quads, point_mode) in;
void main() { gl_Position = vec4(0.0); }",
                ),
                geometry: Some(&format!(
                    "#version 430
layout(points) in;
layout(points, max_vertices = 1) out;
void main() {{ gl_Position = vec4(-0.5, -0.5, 0.0, 1.0); gl_PointSize = 2.0; {named}EmitVertex(); }}"
                )),
                fragment: Some(&format!(
                    "#version 430
layout(location = 0) out vec4 colour;
void main() {{ colour = vec4({told}, gl_PointCoord.x > 0.5 ? 1.0 : 0.0, 0.0, 1.0); }}"
                )),
                ..Sources::default()
            });
            let mode = if tessellated {
                P::MESA_PRIM_PATCHES
            } else {
                P::MESA_PRIM_POINTS
            };
            gl.draw(&drawn(mode), &[(0, 1, 0)]);
            let red = layer.map_or(51, |n| 102 * n as u8);
            let row = [[red, 0, 0, 255], [red, 255, 0, 255], [1; 4], [1; 4]].concat();
            let own = [row.repeat(2), vec![1; 32]].concat();
            for z in 0..3 {
                let want = if z == layer.unwrap_or(0) {
                    own.clone()
                } else {
                    vec![1; 64]
                };
                let what = format!("{layer:?} after patches {tessellated}, layer {z}");
                near(&gl.texels(&targets, 0, z, 4), &want, &what);
            }
        }
    }
    gl.ok();
}
