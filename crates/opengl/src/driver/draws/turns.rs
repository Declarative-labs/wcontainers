//! Programs and states that take turns in one context, each drawn, counted or blitted as it says and not as the one before it: what is
//! kept of each is found by it, and by what else is bound then.

use super::kept::{EVERY, bind, bound_now, given, giving, named, sampler, viewport_of};
use super::settings::{filled, near, square};
use super::stages::{PLAIN, view_of};
use super::*;
use crate::stage::Stage;
use values::MesaPrim as P;
use values::QueryType as Q;

on_each_device! {
    ;
    programs_that_take_turns_run_each_as_it_says
    a_count_goes_by_the_programs_bound_then
    a_blend_state_blends_the_targets_set_then_that_blend
    a_rasterizer_state_goes_by_the_mask_and_the_primitive_drawn_then
    a_blit_writes_the_channels_asked_for_then
}

/// A texture of one texel, viewed as it is.
fn picture<B: HostWindows>(gl: &Gl<B>, texel: [u8; 4]) -> Arc<<Driver<B> as Gallium>::SamplerView> {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let texture = gl.texture(PIPE_TEXTURE_2D, format, [1, 1, 1], 1, 0);
    gl.write(&texture, 0, [0, 0, 0, 1, 1, 1], &texel, 4);
    view_of(
        gl,
        &texture,
        (PIPE_TEXTURE_2D, format),
        [0, 0],
        [0, 0],
        PLAIN,
    )
}

/// Of two programs of each stage, alike but for what they give, each gives its own beside the same programs of the other stages.
pub(super) fn programs_that_take_turns_run_each_as_it_says<B: HostWindows>(gl: &Gl<B>) {
    let targets = [gl.target(), gl.target()];
    gl.framebuffer(&[&targets[0], &targets[1]], None);
    let view = picture(gl, [40, 80, 120, 160]);
    let plain = sampler(gl, |_| {});
    let declared = "uniform sampler2D s0;";
    let read = |order: &str| format!("textureLod(s0, vec2(0.5), 0.0).{order}");
    for (stage, chains) in EVERY {
        let slot = named(stage);
        gl.context.bind_sampler_states(slot, 0, &[Some(&plain)]);
        gl.context
            .set_sampler_views(slot, 0, 1, 0, Some(&[Some(&view)]));
        for &chain in chains {
            let made = [["xyzw", "yxwz"], ["wzyx", "zwxy"]].map(|orders| {
                let values = orders.map(read);
                let values = values.each_ref().map(String::as_str);
                giving(gl, chain, stage, declared, values);
                bound_now(gl)
            });
            let texels = [
                [[40, 80, 120, 160], [80, 40, 160, 120]],
                [[160, 120, 80, 40], [120, 160, 40, 80]],
            ];
            for which in [1, 0, 1] {
                bind(gl, &made[which], stage);
                let got = given(gl, chain, &targets);
                assert_eq!(got, texels[which], "{stage:?} through {chain:?}, {which}");
            }
        }
        gl.context.set_sampler_views(slot, 0, 0, 1, None);
    }
    gl.ok();
}

/// The samples drawn are counted by the programs, the viewport and the textures of each draw, one changed at a time.
pub(super) fn a_count_goes_by_the_programs_bound_then<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.raster(true);
    // The upper half of the picture, of which the scissor leaves the first two rows.
    let vertex = "#version 430
void main() { gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * vec2(2.0, 1.0) - vec2(1.0, 0.0), 0.0, 1.0); }";
    let rows = ScissorState {
        minx: 0,
        miny: 0,
        maxx: 4,
        maxy: 2,
    };
    gl.context.set_scissor_states(0, &[rows]);
    let kept = "#version 430
uniform sampler2D s0;
layout(location = 0) out vec4 o;
void main() { if (textureLod(s0, vec2(0.5), 0.0).r < 0.5 REST) discard; o = vec4(1.0); }";
    let made = ["", "|| gl_FragCoord.x < 1.0"].map(|rest| {
        gl.program(&Sources {
            vertex: Some(vertex),
            fragment: Some(&kept.replace("REST", rest)),
            ..Sources::default()
        });
        bound_now(gl)
    });
    bind(gl, &made[0], Stage::Vertex);
    let slot = named(Stage::Fragment);
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let texture = gl.texture(PIPE_TEXTURE_2D, format, [1, 1, 1], 1, 0);
    gl.write(&texture, 0, [0, 0, 0, 1, 1, 1], &[255, 0, 0, 0], 4);
    // The texel's red, and its green in the place of red.
    let [red, green] = [PLAIN, [1, 1, 1, 1]].map(|swizzle| {
        let of = (PIPE_TEXTURE_2D, format);
        view_of(gl, &texture, of, [0, 0], [0, 0], swizzle)
    });
    let plain = sampler(gl, |_| {});
    gl.context.bind_sampler_states(slot, 0, &[Some(&plain)]);
    for (what, up, fragment, view, want) in [
        ("turned over", false, 0, &red, 8),
        ("upright", true, 0, &red, 0),
        ("turned over again", false, 0, &red, 8),
        ("another program", false, 1, &red, 6),
        ("the first program", false, 0, &red, 8),
        ("another channel", false, 0, &green, 0),
        ("the first channel", false, 0, &red, 8),
    ] {
        viewport_of(gl, up, (0.0, 1.0), false);
        bind(gl, &made[fragment], Stage::Fragment);
        gl.context
            .set_sampler_views(slot, 0, 1, 0, Some(&[Some(view)]));
        let count = gl.counted(Q::PIPE_QUERY_OCCLUSION_COUNTER, || square(gl));
        assert_eq!(count, want, "{what}");
    }
    gl.context.set_sampler_views(slot, 0, 0, 1, None);
    gl.ok();
}

/// One blend state adds to each target set then that holds colours, and leaves one of numbers unblended, whichever of two it is.
pub(super) fn a_blend_state_blends_the_targets_set_then_that_blend<B: HostWindows>(gl: &Gl<B>) {
    let (colours, numbers) = (PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_R8G8B8A8_UINT);
    gl.blend(PIPE_MASK_RGBA, true);
    for formats in [
        [colours, numbers],
        [numbers, colours],
        [colours, colours],
        [colours, numbers],
    ] {
        let made = formats.map(|f| gl.texture(PIPE_TEXTURE_2D, f, [SIDE, SIDE, 1], 1, 0));
        gl.framebuffer(&[&made[0], &made[1]], None);
        let outputs = formats.map(|f| match f == colours {
            true => ("vec4", "vec4(51.0, 102.0, 0.0, 51.0) / 255.0"),
            false => ("uvec4", "uvec4(51, 102, 0, 51)"),
        });
        let [(first, a), (second, b)] = outputs;
        super::settings::over(
            gl,
            "0.0",
            &format!(
                "#version 430
layout(location = 0) out {first} first; layout(location = 1) out {second} second;
void main() {{ first = {a}; second = {b}; }}"
            ),
        );
        for target in &made {
            filled(gl, target, [10, 20, 30, 40]);
        }
        square(gl);
        for (target, format) in made.iter().zip(formats) {
            let want = match format == colours {
                true => [61, 122, 30, 91],
                false => [51, 102, 0, 51],
            };
            assert_eq!(gl.texels(target, 0, 0, 4), want.repeat(16), "{formats:?}");
        }
    }
    gl.ok();
}

/// One rasterizer state draws the samples of the mask set then, triangles without their backs and a point whole.
fn a_rasterizer_state_goes_by_the_mask_and_the_primitive_drawn_then<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let samples = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 4);
    gl.framebuffer(&[&samples], None);
    gl.vertices(&[], &[]);
    gl.raster_of(|state| {
        state.multisample = 1;
        state.point_size_per_vertex = 1;
        state.cull_face = PIPE_FACE_BACK;
    });
    // As rows go down, which Gallium tells faces by, the corners of the left half go with the clock and those of the right against it.
    let halves = "#version 330
void main() {
    int n = gl_VertexID % 6;
    vec2 corner = vec2(n == 1 || n == 3 || n == 4, n == 2 || n == 4 || n == 5);
    if (gl_VertexID > 5) corner = vec2(2.0 - corner.x, corner.y);
    gl_Position = vec4(corner.x - 1.0, corner.y * 2.0 - 1.0, 0.0, 1.0);
}";
    let point = "#version 330
void main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); gl_PointSize = 8.0; }";
    let whole = area(0, 0, 0, 4, 4, 1);
    let (right, all) = ("..##", "####");
    for (what, vertex, (mode, count), mask, row, value) in [
        ("a point", point, (P::MESA_PRIM_POINTS, 1), 0b0011, all, 128),
        (
            "triangles",
            halves,
            (P::MESA_PRIM_TRIANGLES, 12),
            0b0011,
            right,
            128,
        ),
        (
            "triangles",
            halves,
            (P::MESA_PRIM_TRIANGLES, 12),
            0b1000,
            right,
            64,
        ),
        ("a point", point, (P::MESA_PRIM_POINTS, 1), 0b1000, all, 64),
        (
            "triangles",
            halves,
            (P::MESA_PRIM_TRIANGLES, 12),
            0b0011,
            right,
            128,
        ),
    ] {
        gl.context
            .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &[0; 4], 0.0, 0);
        gl.context.set_sample_mask(mask);
        gl.program(&Sources {
            vertex: Some(vertex),
            fragment: Some(WHITE),
            ..Sources::default()
        });
        gl.draw(&drawn(mode), &[(0, count, 0)]);
        gl.context.set_sample_mask(u32::MAX);
        let single = gl.target();
        gl.context.blit(&blit(
            (&samples, 0, whole),
            (&single, 0, whole),
            PIPE_MASK_RGBA,
        ));
        let want = super::picture([row; 4], [value; 4]);
        let what = format!("{what} by {mask:#b}");
        near(&gl.texels(&single, 0, 0, 4), &want, &what);
    }
    gl.ok();
}

/// Blits that are drawn write each the channels it is asked for, after one asked for others.
pub(super) fn a_blit_writes_the_channels_asked_for_then<B: HostWindows>(gl: &Gl<B>) {
    let from = gl.target();
    filled(gl, &from, [10, 20, 30, 40]);
    // Of half the size, so that it is drawn.
    let (part, whole) = (area(0, 0, 0, 2, 2, 1), area(0, 0, 0, 4, 4, 1));
    let alpha = PIPE_MASK_RGBA & !PIPE_MASK_RGB;
    for (mask, want) in [
        (PIPE_MASK_RGBA, [10, 20, 30, 40]),
        (PIPE_MASK_RGB, [10, 20, 30, 4]),
        (alpha, [1, 2, 3, 40]),
        (PIPE_MASK_R, [10, 2, 3, 4]),
        (PIPE_MASK_RGBA, [10, 20, 30, 40]),
    ] {
        let to = gl.target();
        filled(gl, &to, [1, 2, 3, 4]);
        gl.context
            .blit(&blit((&from, 0, part), (&to, 0, whole), mask));
        assert_eq!(gl.texels(&to, 0, 0, 4), want.repeat(16), "{mask:#x}");
    }
    gl.ok();
}
