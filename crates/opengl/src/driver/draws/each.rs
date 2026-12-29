//! Rules over several things of one kind, and things used twice: each target, picture, image, block of a loop and state set again is
//! taken as its own, not as the first.

use super::contexts::beside;
use super::kept::{bind as bind_stage, bound_now, named, sampler, viewport_of};
use super::operations::{computed, words};
use super::primitives::layers_of;
use super::settings::{filled, near, over, square};
use super::stages::{PLAIN, view_of};
use super::streamed::{Streams, bind, numbers, streaming, target, value};
use super::*;
use crate::stage::Stage;
use values::MesaPrim as P;
use values::QueryType as Q;

on_each_device! {
    a_timer_run_again_tells_its_own_time;
    a_border_and_a_bias_are_the_second_pictures_beside_one_only_fetched
    each_of_a_list_of_sampled_arrays_has_its_own_layers
    a_geometry_program_comes_and_goes_behind_a_patch
    what_is_set_for_a_unit_is_so_for_its_slot
    each_of_four_stream_targets_has_its_own_place_and_length
    a_strip_made_is_streamed_as_the_state_then_says
    each_of_a_list_of_images_has_its_own_format
    a_flat_value_after_a_geometry_program_is_the_vertexs_the_state_then_says
    the_least_of_signed_words_gives_what_was_there
    many_at_once_leave_the_largest
    each_of_a_list_of_depths_is_compared
    a_discard_in_an_else_is_one_for_early_tests
    an_old_comparison_gives_four_numbers
}

/// A time ended now, after the work recorded so far.
fn stamped<B: HostWindows>(gl: &Gl<B>) -> EndOnlyQuery<B> {
    let c = &gl.context;
    let stamp = c.create_query_end_only_query(Q::PIPE_QUERY_TIMESTAMP, 0);
    let stamp = stamp.expect("a timestamp");
    assert!(c.end_query_end_only_query(&stamp));
    stamp
}

/// A timer used again tells the time of its second use: no less than between the times ended within it, no more than between those
/// around it.
fn a_timer_run_again_tells_its_own_time<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    over(gl, "0.0", WHITE);
    let c = &gl.context;
    let mut query = c
        .create_query(Q::PIPE_QUERY_TIME_ELAPSED, 0)
        .expect("a timer");
    for draws in [0, 1000, 0] {
        let before = stamped(gl);
        let running = c.begin_query(query).unwrap_or_else(|_| panic!("not begun"));
        let first = stamped(gl);
        for _ in 0..draws {
            square(gl);
        }
        let last = stamped(gl);
        query = gl.ended(running);
        let after = stamped(gl);
        let told = gl.result(&query);
        assert_eq!(gl.result(&query), told, "asked again of {draws} draws");
        let [before, first, last, after] = [before, first, last, after].map(|stamp| {
            let mut bytes = [0; 8];
            assert!(c.get_query_result_end_only_query(&stamp, true, &mut bytes));
            c.destroy_query_end_only_query(stamp);
            u64::from_le_bytes(bytes)
        });
        assert!(
            (last - first..=after - before).contains(&told),
            "{told} of {draws} draws, from {before} {first} to {last} {after}"
        );
    }
    c.destroy_query(query);
    gl.ok();
}

/// Four targets of unlike strides, each at a place no storage is bound at and as long as three points fill, take three points of five
/// each from its own place on and nothing past its own end, whichever is the shortest.
fn each_of_four_stream_targets_has_its_own_place_and_length<B: HostWindows>(gl: &Gl<B>) {
    let shown = gl.target();
    gl.framebuffer(&[&shown], None);
    gl.vertices(&[], &[]);
    let held = 3;
    for strides in [[1u32, 2, 3, 4], [4, 3, 2, 1]] {
        let outputs = [0u32, 1, 2, 3].map(|n| {
            let numbers = strides[n as usize];
            value(n, 0, Some(n), 0, numbers as u8)
        });
        streaming(
            gl,
            &Sources {
                vertex: Some(
                    "#version 410
layout(location = 0) out vec4 a; layout(location = 1) out vec4 b;
layout(location = 2) out vec4 c; layout(location = 3) out vec4 d;
void main() {
    gl_Position = vec4(0.0, 0.0, 0.0, 1.0);
    vec4 told = vec4(0.0, 1.0, 2.0, 3.0) + float(gl_VertexID) * 10.0;
    a = told; b = told + 100.0; c = told + 200.0; d = told + 300.0;
}",
                ),
                fragment: Some(
                    "#version 410
layout(location = 0) in vec4 a; layout(location = 1) in vec4 b;
layout(location = 2) in vec4 c; layout(location = 3) in vec4 d;
layout(location = 0) out vec4 o;
void main() { o = a + b + c + d; }",
                ),
                ..Sources::default()
            },
            Streams::Vertex,
            &outputs,
            strides.map(|n| 4 * n),
        );
        let places = [1usize, 3, 5, 7];
        let buffers = [(); 4].map(|()| gl.buffer(&floats(&[-9.0; 32])));
        let targets: [_; 4] = std::array::from_fn(|n| {
            let (at, size) = (4 * places[n] as u32, 4 * held * strides[n]);
            target(gl, &buffers[n], at, size)
        });
        bind(gl, &targets.each_ref().map(Some), Some(0));
        gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(1, 5, 0)]);
        bind(gl, &[], None);
        for (n, buffer) in buffers.iter().enumerate() {
            let mut want = [-9.0f32; 32];
            let taken = (0..held).flat_map(|p| (0..strides[n]).map(move |k| (p + 1) * 10 + k));
            for (to, number) in want[places[n]..].iter_mut().zip(taken) {
                *to = (100 * n as u32 + number) as f32;
            }
            assert_eq!(
                numbers(gl, buffer),
                want,
                "target {n} of strides {strides:?}"
            );
        }
    }
    gl.ok();
}

/// Of two pictures the first is only fetched, so its sampler is none of the program's: the second's border and bias are its own.
fn a_border_and_a_bias_are_the_second_pictures_beside_one_only_fetched<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let slot = named(Stage::Fragment);
    let two = gl.texture(PIPE_TEXTURE_2D, format, [2, 2, 1], 2, 0);
    gl.write(&two, 0, [0, 0, 0, 2, 2, 1], &[51u8, 0, 0, 0].repeat(4), 8);
    gl.write(&two, 1, [0, 0, 0, 1, 1, 1], &[102, 0, 0, 0], 4);
    let view = view_of(gl, &two, (PIPE_TEXTURE_2D, format), [0, 1], [0, 0], PLAIN);
    let plain = sampler(gl, |_| {});
    let bordered = sampler(gl, |state| {
        state.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
        state.border_color = [0.0f32, 0.6, 0.0, 0.0].map(f32::to_bits);
    });
    let biased = sampler(gl, |state| state.lod_bias = 1.0);
    gl.context
        .set_sampler_views(slot, 0, 2, 0, Some(&[Some(&view), Some(&view)]));
    over(
        gl,
        "0.0",
        "#version 430
uniform sampler2D s0; uniform sampler2D s1;
layout(location = 0) out vec4 o;
void main() { o = texelFetch(s0, ivec2(0), 0) * 0.5 + textureLod(s1, vec2(1.5, 0.5), 0.0) + vec4(0.0, 0.0, 0.0, 1.0); }",
    );
    for (what, second, want) in [
        ("no border", &plain, [26 + 51, 0, 0, 255]),
        ("a border", &bordered, [26, 153, 0, 255]),
        ("a bias", &biased, [26 + 102, 0, 0, 255]),
    ] {
        gl.context
            .bind_sampler_states(slot, 0, &[Some(&plain), Some(second)]);
        square(gl);
        near(
            &gl.texels(&target, 0, 0, 4),
            &want.map(|v: i32| v as u8).repeat(16),
            what,
        );
    }
    gl.context.set_sampler_views(slot, 0, 0, 2, None);
    gl.ok();
}

/// A program converted needs no sampler of a texture of integers, and no texture whose view gives constants alone: the slots of the others
/// start then at nought, and each still takes the border, the bias and the layers of the unit it is at.
fn what_is_set_for_a_unit_is_so_for_its_slot<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let slot = named(Stage::Fragment);
    let plain = sampler(gl, |_| {});
    let whole = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_R8G8B8A8_UINT, [1, 1, 1], 1, 0);
    gl.write(&whole, 0, [0, 0, 0, 1, 1, 1], &[0, 0, 153, 0], 4);
    let of_whole = (PIPE_TEXTURE_2D, PIPE_FORMAT_R8G8B8A8_UINT);
    let whole = view_of(gl, &whole, of_whole, [0, 0], [0, 0], PLAIN);
    let two = gl.texture(PIPE_TEXTURE_2D, format, [2, 2, 1], 2, 0);
    gl.write(&two, 0, [0, 0, 0, 2, 2, 1], &[51u8, 0, 0, 0].repeat(4), 8);
    gl.write(&two, 1, [0, 0, 0, 1, 1, 1], &[102, 0, 0, 0], 4);
    let view = view_of(gl, &two, (PIPE_TEXTURE_2D, format), [0, 1], [0, 0], PLAIN);
    let bordered = sampler(gl, |state| {
        state.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
        state.border_color = [0.0f32, 0.6, 0.0, 0.0].map(f32::to_bits);
    });
    let biased = sampler(gl, |state| state.lod_bias = 1.0);
    gl.framebuffer(&[&target], None);
    let three = [Some(&plain), Some(&bordered), Some(&biased)];
    gl.context.bind_sampler_states(slot, 0, &three);
    let views = [Some(&whole), Some(&view), Some(&view)];
    gl.context.set_sampler_views(slot, 0, 3, 0, Some(&views));
    over(
        gl,
        "0.0",
        "#version 430
uniform usampler2D whole; uniform sampler2D bordered; uniform sampler2D biased;
layout(location = 0) out vec4 o;
void main() {
    o = vec4(textureLod(whole, vec2(0.5), 0.0)) / 255.0 + textureLod(bordered, vec2(1.5, 0.5), 0.0)
        + textureLod(biased, vec2(0.5), 0.0) + vec4(0.0, 0.0, 0.0, 1.0);
}",
    );
    square(gl);
    let got = gl.texels(&target, 0, 0, 4);
    near(
        &got,
        &[102, 153, 153, 255].repeat(16),
        "a border and a bias",
    );

    let constant = [
        PIPE_SWIZZLE_0,
        PIPE_SWIZZLE_0,
        PIPE_SWIZZLE_1,
        PIPE_SWIZZLE_1,
    ];
    let constant = view_of(
        gl,
        &two,
        (PIPE_TEXTURE_2D, format),
        [0, 0],
        [0, 0],
        constant,
    );
    let made = [2u32, 5].map(|layers| layered(gl, layers));
    gl.framebuffer(&[&target], None);
    gl.context.bind_sampler_states(slot, 0, &[Some(&plain); 3]);
    let views = [Some(&constant), Some(&made[0]), Some(&made[1])];
    gl.context.set_sampler_views(slot, 0, 3, 0, Some(&views));
    let last = |name| format!("texelFetch({name}, ivec3(1, 2, textureSize({name}).z - 1), 1)");
    let fragment = format!(
        "#version 430
uniform sampler2D constant; uniform sampler2DMSArray short; uniform sampler2DMSArray far;
in vec2 pixel;
layout(location = 0) out vec4 o;
void main() {{ o = max(textureLod(constant, vec2(0.5), 0.0), pixel.x < 2.0 ? {} : {}); }}",
        last("short"),
        last("far")
    )
    .replace("short", "few");
    over(gl, "0.0", &fragment);
    square(gl);
    let row = [2, 2, 5, 5].map(|layers| [last_of(layers), 0, 255, 255]);
    let got = gl.texels(&target, 0, 0, 4);
    near(&got, &row.concat().repeat(4), "layers");
    gl.context.set_sampler_views(slot, 0, 0, 3, None);
    gl.ok();
}

/// The red of the last layer of an array of `layers` made by [`layered`].
fn last_of(layers: u32) -> u8 {
    (40 * layers + 5 * (layers - 1)) as u8
}

/// A view of an array of `layers` layers of four samples, each of a red of its own.
fn layered<B: HostWindows>(gl: &Gl<B>, layers: u32) -> Arc<<Driver<B> as Gallium>::SamplerView> {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let kind = PIPE_TEXTURE_2D_ARRAY;
    let array = gl.texture(kind, format, [SIDE, SIDE, layers], 1, 4);
    for layer in 0..layers {
        layers_of(gl, &array, None, [layer as u16; 2]);
        let red = (40 * layers + 5 * layer) as u8;
        let colour = [red, 0, 0, 255].map(|v| (f32::from(v) / 255.0).to_bits());
        gl.context
            .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &colour, 0.0, 0);
    }
    view_of(gl, &array, (kind, format), [0, 0], [0, layers - 1], PLAIN)
}

/// A picture of one texel of nought a program may store into.
fn marked<B: HostWindows>(gl: &Gl<B>, format: u32) -> Held<B> {
    let mut template = template_of(PIPE_TEXTURE_2D, [1, 1, 1], 1, format);
    template.bind = PIPE_BIND_SHADER_IMAGE;
    let made = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
    gl.write(&made, 0, [0, 0, 0, 1, 1, 1], &[0; 4], 4);
    made
}

/// The same patches are drawn through a geometry program and without one, which is of a program of its own (OpenGL 4.6, 7.4.1), in a
/// viewport that asks no program to turn anything over: the programs before the geometry stage are the same in both.
pub(super) fn a_geometry_program_comes_and_goes_behind_a_patch<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    // Every distance is enabled, so that no program is asked to leave one out: none has any.
    gl.raster_of(|state| (state.clip_halfz, state.clip_plane_enable) = (1, 0xff));
    viewport_of(gl, true, (0.0, 1.0), true);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    let control = "#version 430
layout(vertices = 1) out;
void main() {
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}";
    let evaluation = "#version 430
layout(quads) in;
layout(location = 0) out vec4 told;
void main() { told = vec4(gl_TessCoord.xy, 0.0, 1.0); gl_Position = vec4(told.xy * 2.0 - 1.0, 0.0, 1.0); }";
    // Draws what it is told of into the left half, in red.
    let geometry = "#version 430
layout(triangles) in; layout(triangle_strip, max_vertices = 3) out;
layout(location = 0) in vec4 told[]; layout(location = 0) out vec4 made;
void main() {
    for (int i = 0; i < 3; i++) {
        gl_Position = vec4(told[i].x - 1.0, told[i].y * 2.0 - 1.0, 0.0, 1.0); made = vec4(1.0, 0.0, 0.0, 1.0); EmitVertex();
    }
}";
    gl.program(&Sources {
        vertex: Some("#version 430\nvoid main() { gl_Position = vec4(0.0); }"),
        control: Some(control),
        evaluation: Some(evaluation),
        ..Sources::default()
    });
    let patches = bound_now(gl);
    gl.program(&Sources {
        vertex: Some(
            "#version 430
layout(location = 0) in vec4 given; layout(location = 0) out vec4 told;
void main() { gl_Position = vec4(0.0); told = given; }",
        ),
        geometry: Some(geometry),
        ..Sources::default()
    });
    let turned = bound_now(gl);
    gl.program(&Sources {
        fragment: Some(
            "#version 430
layout(location = 0) in vec4 told; layout(location = 0) out vec4 o;
void main() { o = told; }",
        ),
        ..Sources::default()
    });
    for stage in [Stage::Vertex, Stage::TessControl, Stage::TessEvaluation] {
        bind_stage(gl, &patches, stage);
    }
    let across = [32u8, 96, 159, 223];
    let whole: Vec<u8> = across
        .into_iter()
        .flat_map(|y| across.map(|x| [x, y, 0, 255]).concat())
        .collect();
    for geometric in [false, true, false] {
        let want = match geometric {
            true => {
                bind_stage(gl, &turned, Stage::Geometry);
                picture(["##.."; 4], [255, 0, 0, 255])
            }
            false => {
                gl.context.bind_gs_state(None);
                whole.clone()
            }
        };
        filled(gl, &target, [0; 4]);
        gl.draw(&drawn(P::MESA_PRIM_PATCHES), &[(0, 1, 0)]);
        let got = gl.texels(&target, 0, 0, 4);
        near(
            &got,
            &want,
            &format!("through a geometry program {geometric}"),
        );
    }
    gl.ok();
}

/// A program that picks one of a list of arrays of samples reads the last layer of the one it picks.
fn each_of_a_list_of_sampled_arrays_has_its_own_layers<B: HostWindows>(gl: &Gl<B>) {
    let slot = named(Stage::Fragment);
    let made = [2u32, 5].map(|layers| layered(gl, layers));
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let plain = sampler(gl, |_| {});
    gl.context
        .bind_sampler_states(slot, 0, &[Some(&plain), Some(&plain)]);
    gl.context
        .set_sampler_views(slot, 0, 2, 0, Some(&[Some(&made[0]), Some(&made[1])]));
    over(
        gl,
        "0.0",
        "#version 430
uniform sampler2DMSArray s[2];
in vec2 pixel;
layout(location = 0) out vec4 o;
void main() {
    o = pixel.x < 2.0 ? texelFetch(s[0], ivec3(1, 2, textureSize(s[0]).z - 1), 1) : texelFetch(s[1], ivec3(1, 2, textureSize(s[1]).z - 1), 1);
}",
    );
    square(gl);
    let row = [2, 2, 5, 5].map(|layers| [last_of(layers), 0, 0, 255]);
    let got = gl.texels(&target, 0, 0, 4);
    near(&got, &row.concat().repeat(4), "each its own last");
    gl.context.set_sampler_views(slot, 0, 0, 2, None);
    gl.ok();
}

/// One blend state over two targets of colours and two of numbers, on a device that refuses to blend numbers.
#[test]
fn every_target_of_numbers_is_left_unblended() {
    given_back(recorder(), |gl| {
        let (colours, whole) = (PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_R8G8B8A8_UINT);
        gl.blend(PIPE_MASK_RGBA, true);
        for formats in [
            [colours, colours, whole, whole],
            [whole, whole, colours, colours],
            [colours, whole, colours, whole],
        ] {
            let made = formats.map(|f| gl.texture(PIPE_TEXTURE_2D, f, [SIDE, SIDE, 1], 1, 0));
            gl.framebuffer(&made.each_ref(), None);
            let of = |n: usize| match formats[n] == colours {
                true => (
                    format!("layout(location = {n}) out vec4 o{n};\n"),
                    format!("o{n} = vec4(51.0, 102.0, 0.0, 51.0) / 255.0;"),
                ),
                false => (
                    format!("layout(location = {n}) out uvec4 o{n};\n"),
                    format!("o{n} = uvec4(51, 102, 0, 51);"),
                ),
            };
            let all = [0, 1, 2, 3].map(of);
            let declared: String = all.iter().map(|a| a.0.as_str()).collect();
            let given: String = all.iter().map(|a| a.1.as_str()).collect();
            over(
                gl,
                "0.0",
                &format!("#version 430\n{declared}void main() {{ {given} }}"),
            );
            for target in &made {
                filled(gl, target, [10, 20, 30, 40]);
            }
            square(gl);
            for (n, target) in made.iter().enumerate() {
                let want = if formats[n] == colours {
                    [61, 122, 30, 91]
                } else {
                    [51, 102, 0, 51]
                };
                assert_eq!(
                    gl.texels(target, 0, 0, 4),
                    want.repeat(16),
                    "{formats:?}, target {n}"
                );
            }
        }
        gl.ok();
    });
}

/// A flat value a geometry program gives is that of the first vertex or the last, as the rasterizer state bound then says.
fn a_flat_value_after_a_geometry_program_is_the_vertexs_the_state_then_says<B: HostWindows>(
    gl: &Gl<B>,
) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some("#version 430\nvoid main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); }"),
        geometry: Some(
            "#version 430
layout(points) in; layout(triangle_strip, max_vertices = 3) out;
layout(location = 0) flat out vec4 told;
void main() {
    for (int i = 0; i < 3; i++) {
        gl_Position = vec4(vec2(i & 1, i >> 1) * 4.0 - 1.0, 0.0, 1.0); told = vec4(float(i + 1) / 5.0); EmitVertex();
    }
}",
        ),
        fragment: Some(
            "#version 430
layout(location = 0) flat in vec4 told; layout(location = 0) out vec4 o;
void main() { o = told; }",
        ),
        ..Sources::default()
    });
    for (first, value) in [(1, 51), (0, 153), (1, 51), (0, 153)] {
        gl.raster_of(|state| state.flatshade_first = first);
        filled(gl, &target, [7; 4]);
        gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 1, 0)]);
        near(
            &gl.texels(&target, 0, 0, 4),
            &[value; 64],
            &format!("first {first}"),
        );
    }
    gl.ok();
}

/// A strip a geometry program makes is streamed in the order of the provoking vertex the state bound then names, the first order again
/// once the first state is.
fn a_strip_made_is_streamed_as_the_state_then_says<B: HostWindows>(gl: &Gl<B>) {
    let shown = gl.target();
    gl.framebuffer(&[&shown], None);
    gl.vertices(&[], &[]);
    streaming(
        gl,
        &Sources {
            vertex: Some("#version 430\nvoid main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); }"),
            geometry: Some(
                "#version 430
layout(points) in; layout(triangle_strip, max_vertices = 4) out;
layout(location = 0) out float told;
void main() {
    for (int i = 0; i < 4; i++) { gl_Position = vec4(vec2(i & 1, i >> 1), 0.0, 1.0); told = float(i); EmitVertex(); }
}",
            ),
            fragment: Some(
                "#version 430
layout(location = 0) in float told; layout(location = 0) out vec4 o;
void main() { o = vec4(told); }",
            ),
            ..Sources::default()
        },
        Streams::Geometry,
        &[value(0, 0, Some(0), 0, 1)],
        [4, 0, 0, 0],
    );
    let mut seen = Vec::new();
    for first in [1, 0, 1, 0] {
        gl.raster_of(|state| state.flatshade_first = first);
        let buffer = gl.buffer(&floats(&[-9.0; 6]));
        let into = target(gl, &buffer, 0, 24);
        bind(gl, &[Some(&into)], Some(0));
        gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 1, 0)]);
        bind(gl, &[], None);
        seen.push(numbers(gl, &buffer));
    }
    assert_eq!(seen[0][..3], [0.0, 1.0, 2.0]);
    assert_eq!((&seen[0], &seen[1]), (&seen[2], &seen[3]));
    // The odd triangle's named vertex stays the one the state names: its first is 1, its last 3.
    assert_eq!((seen[0][3], seen[1][5]), (1.0, 3.0));
    gl.ok();
}

/// A program that writes one of a list of images whose formats it names not writes each in the format bound at its own place.
fn each_of_a_list_of_images_has_its_own_format<B: HostWindows>(gl: &Gl<B>) {
    let slot = named(Stage::Fragment);
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let formats = [PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_R32_FLOAT];
    let pictures = formats.map(|format| marked(gl, format));
    let views = [0, 1].map(|n: usize| super::seen::image(&pictures[n], formats[n], (0, 0), [0, 0]));
    gl.context.set_shader_images(slot, 0, 2, 0, Some(&views));
    over(
        gl,
        "0.0",
        "#version 430
layout(binding = 0) writeonly uniform image2D p[2];
uniform int which;
layout(location = 0) out vec4 o;
void main() { o = vec4(1.0); imageStore(p[which], ivec2(0), vec4(0.2, 0.4, 0.6, 0.8)); }",
    );
    for which in [0u32, 1] {
        let bytes = [which, 0, 0, 0].map(u32::to_le_bytes).concat();
        let held = ConstantBuffer {
            buffer: None,
            buffer_offset: 0,
            buffer_size: 16,
            user_buffer: Some(&bytes),
        };
        gl.context.set_constant_buffer(slot, 0, Some(&held));
        square(gl);
    }
    assert_eq!(gl.texels(&pictures[0], 0, 0, 4), [51, 102, 153, 204]);
    assert_eq!(gl.texels(&pictures[1], 0, 0, 4), floats(&[0.2]));
    gl.context.set_shader_images(slot, 0, 0, 2, None);
    gl.ok();
}

/// Beside unsigned words of one block, the least and the largest of its signed ones, each telling what it found.
fn the_least_of_signed_words_gives_what_was_there<B: HostWindows>(gl: &Gl<B>) {
    let bytes: Vec<u8> = [3i32, 3, 0, 0, 0, 0, 7, 7]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
    let block = gl.buffer(&bytes);
    computed(
        gl,
        "#version 450
layout(local_size_x = 1) in;
layout(std430, binding = 0) buffer Block { int held[2]; int told[4]; uint plain[2]; };
void main() {
    atomicMin(plain[0], 1u); atomicMax(plain[1], 0xfffffffeu);
    told[0] = atomicMin(held[0], -5);
    told[1] = atomicMax(held[1], 9);
    told[2] = atomicMin(held[0], 7);
    told[3] = atomicMax(held[1], -7);
}",
        &block,
        1,
        1,
    );
    let got: Vec<i32> = words(gl, &block)
        .into_iter()
        .map(u32::cast_signed)
        .collect();
    assert_eq!(got, [-5, 9, 3, 3, -5, 9, 1, -2]);
    gl.ok();
}

/// Of two million changes made at once to the signed words of a block with unsigned ones, the largest and the least are left, and every
/// change ends.
fn many_at_once_leave_the_largest<B: HostWindows>(gl: &Gl<B>) {
    let bytes: Vec<u8> = [0i32, 0, 0, 0]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
    let block = gl.buffer(&bytes);
    computed(
        gl,
        "#version 450
layout(local_size_x = 64) in;
layout(std430, binding = 0) buffer Block { int held[2]; uint plain[2]; };
void main() { atomicMax(plain[0], gl_GlobalInvocationID.x); atomicMin(plain[1], gl_GlobalInvocationID.x); for (int n = 0; n < 16; n++) { atomicMax(held[0], int(gl_GlobalInvocationID.x) * 16 + n); atomicMin(held[1], -int(gl_GlobalInvocationID.x) * 16 - n); } }",
        &block,
        64,
        2048,
    );
    let got: Vec<i32> = words(gl, &block)
        .into_iter()
        .map(u32::cast_signed)
        .collect();
    let last = 64 * 2048 * 16 - 1;
    assert_eq!(got, [last, -last, 64 * 2048 - 1, 0]);
    gl.ok();
}

/// Each of a list of depths a program names by constants is compared with its own.
fn each_of_a_list_of_depths_is_compared<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let slot = named(Stage::Fragment);
    let format = PIPE_FORMAT_Z32_FLOAT;
    let made = [0.25f32, 0.75].map(|depth| {
        let t = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
        gl.framebuffer(&[], Some(&t));
        gl.context
            .clear(PIPE_CLEAR_DEPTH, 0, 0, None, &[0; 4], depth.into(), 0);
        view_of(gl, &t, (PIPE_TEXTURE_2D, format), [0, 0], [0, 0], PLAIN)
    });
    gl.framebuffer(&[&target], None);
    let compared = sampler(gl, |state| {
        state.compare_mode = values::TexCompare::PIPE_TEX_COMPARE_R_TO_TEXTURE;
        state.compare_func = values::CompareFunc(PIPE_FUNC_LEQUAL);
    });
    gl.context
        .bind_sampler_states(slot, 0, &[Some(&compared), Some(&compared)]);
    gl.context
        .set_sampler_views(slot, 0, 2, 0, Some(&[Some(&made[0]), Some(&made[1])]));
    over(
        gl,
        "0.0",
        "#version 430
uniform sampler2DShadow s[2];
layout(location = 0) out vec4 o;
void main() { o = vec4(textureLod(s[0], vec3(0.5), 0.0), textureLod(s[1], vec3(0.5), 0.0), 0.0, 1.0); }",
    );
    filled(gl, &target, [7; 4]);
    square(gl);
    assert_eq!(gl.texels(&target, 0, 0, 4), [0, 255, 0, 255].repeat(16));
    gl.context.set_sampler_views(slot, 0, 0, 2, None);
    gl.ok();
}

/// A program that tests early and discards in the other branch alone is refused by name, as one that discards in the first is.
fn a_discard_in_an_else_is_one_for_early_tests<B: HostWindows>(gl: &Gl<B>) {
    let guilty = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
    let own = beside(gl);
    let target = own.target();
    let deep = own.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_Z32_FLOAT,
        [SIDE, SIDE, 1],
        1,
        0,
    );
    own.framebuffer(&[&target], Some(&deep));
    own.depth_stencil(Some(PIPE_FUNC_ALWAYS), None);
    over(
        &own,
        "0.0",
        "#version 430
layout(early_fragment_tests) in;
in vec2 pixel;
layout(location = 0) out vec4 colour;
void main() {
    float sum = 0.0;
    if (pixel.x > 1.0) {
        for (int n = 0; n < int(pixel.y) + 3; n++) sum += sin(pixel.x * float(n));
    } else {
        for (int n = 0; n < int(pixel.y) + 5; n++) sum += cos(pixel.x * float(n));
        if (sum < 1000.0) { discard; }
    }
    colour = vec4(sum, 1.0, 1.0, 1.0);
}",
    );
    square(&own);
    assert_eq!(
        own.context.get_device_reset_status(),
        guilty,
        "refused by name"
    );
    own.context.destroy();
    gl.ok();
}

/// GLSL 1.30's `shadow2D` gives its answer in all four numbers (GLSL 1.30, 8.7: a luminance texture's is (L, L, L, 1), and what is
/// compared passes here).
fn an_old_comparison_gives_four_numbers<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    let slot = named(Stage::Fragment);
    let format = PIPE_FORMAT_Z32_FLOAT;
    let t = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[], Some(&t));
    gl.context
        .clear(PIPE_CLEAR_DEPTH, 0, 0, None, &[0; 4], 0.75, 0);
    gl.framebuffer(&[&target], None);
    let view = view_of(gl, &t, (PIPE_TEXTURE_2D, format), [0, 0], [0, 0], PLAIN);
    let compared = sampler(gl, |state| {
        state.compare_mode = values::TexCompare::PIPE_TEX_COMPARE_R_TO_TEXTURE;
        state.compare_func = values::CompareFunc(PIPE_FUNC_LEQUAL);
    });
    gl.context.bind_sampler_states(slot, 0, &[Some(&compared)]);
    gl.context
        .set_sampler_views(slot, 0, 1, 0, Some(&[Some(&view)]));
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some(
            "#version 130
void main() { gl_Position = vec4(float(gl_VertexID & 1) * 4.0 - 1.0, float(gl_VertexID >> 1) * 4.0 - 1.0, 0.0, 1.0); }",
        ),
        fragment: Some(
            "#version 130
uniform sampler2DShadow s;
out vec4 o;
void main() { o = shadow2D(s, vec3(0.5)); }",
        ),
        ..Sources::default()
    });
    filled(gl, &target, [7; 4]);
    gl.draw(&drawn(P::MESA_PRIM_TRIANGLES), &[(0, 3, 0)]);
    let got = gl.texels(&target, 0, 0, 4);
    assert_eq!(got, [255; 64]);
    gl.context.set_sampler_views(slot, 0, 0, 1, None);
    gl.ok();
}
