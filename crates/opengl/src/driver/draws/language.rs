//! What a program asks of the pixels and invocations around its own: slopes, places in a pixel, levels of a texture, and waits
//! (GLSL 4.50, sections 8.9, 8.13, 8.14 and 8.16).

use super::operations::computed;
use super::settings::{filled, near, over, square};
use super::stages::{PLAIN, plain_sampler, view_of};
use super::*;
use values::MesaShaderStage as S;

on_each_device! {
    ;
    a_fragment_takes_the_slopes_of_its_values
    a_texture_is_read_at_the_level_each_function_names
    a_depth_is_compared_at_the_level_each_function_names
    invocations_wait_for_each_other_at_a_barrier
    what_the_device_has_no_function_for_is_refused
}

/// Draws the picture with `colour`, an expression over `pixel`, the place a fragment is at, and gives its texels.
fn shown<B: HostWindows>(gl: &Gl<B>, declared: &str, colour: &str) -> Vec<u8> {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    filled(gl, &target, [0; 4]);
    let source = format!(
        "#version 450
in vec2 pixel;
{declared}
layout(location = 0) out vec4 colour;
void main() {{ colour = {colour}; }}"
    );
    over(gl, "0.0", &source);
    // What st/mesa gives a program of a picture whose first row is its lowest (`STATE_FB_WPOS_Y_TRANSFORM`).
    let rows = gl.buffer(&floats(&[1.0, 0.0, -1.0, SIDE as f32]));
    let given = ConstantBuffer {
        buffer: Some(&rows),
        buffer_offset: 0,
        buffer_size: 16,
        user_buffer: None,
    };
    let stage = S::MESA_SHADER_FRAGMENT;
    gl.context.set_constant_buffer(stage, 0, Some(&given));
    square(gl);
    gl.context.set_constant_buffer(stage, 0, None);
    gl.texels(&target, 0, 0, 4)
}

/// A value's slope is what it grows by from one pixel to the next, to the right and up the picture, however finely it is asked
/// for; a value is taken at the place in the pixel asked for; and no fragment that is seen is a helper.
fn a_fragment_takes_the_slopes_of_its_values<B: HostWindows>(gl: &Gl<B>) {
    let mut cases = Vec::new();
    for finely in ["", "Fine", "Coarse"] {
        cases.push((
            format!(
                "vec4(dFdx{finely}(pixel.x * 0.2), dFdx{finely}(pixel.y) + 0.4, dFdy{finely}(pixel.y * 0.6), dFdy{finely}(pixel.x) + 0.8)"
            ),
            [51, 102, 153, 204],
        ));
        cases.push((
            format!("vec4(fwidth{finely}(pixel.x * 0.2 - pixel.y * 0.4), 0.0, 0.0, 1.0)"),
            [153, 0, 0, 255],
        ));
    }
    let moved = "interpolateAtOffset(pixel, vec2(0.2, -0.4)) - pixel";
    cases.extend([
        (
            format!("vec4({moved} + vec2(0.0, 0.8), 0.0, 1.0)"),
            [51, 102, 0, 255],
        ),
        (
            "vec4(interpolateAtCentroid(pixel) - pixel + 0.4, interpolateAtSample(pixel, 0) - pixel + 0.6)".into(),
            [102, 102, 153, 153],
        ),
        (
            "vec4(gl_FragCoord.xy - pixel + 0.4, gl_FragCoord.w * 0.6, 1.0)".into(),
            [102, 102, 153, 255],
        ),
        (
            "vec4(gl_HelperInvocation ? 0.0 : 0.6)".into(),
            [153; 4],
        ),
    ]);
    for (colour, want) in cases {
        near(&shown(gl, "", &colour), &want.repeat(16), &colour);
    }
    gl.ok();
}

/// Binds `texture`, of `levels`, in unit nought, its nearest texel taken of its nearest level.
fn bound<B: HostWindows>(
    gl: &Gl<B>,
    texture: &Held<B>,
    levels: u32,
    change: impl FnOnce(&mut SamplerState),
    draw: impl FnOnce(),
) {
    let format = texture.template.format.0;
    let whole = [0, levels - 1];
    let view = view_of(gl, texture, (PIPE_TEXTURE_2D, format), whole, [0, 0], PLAIN);
    let mut state = plain_sampler();
    state.min_mip_filter = values::TexMipfilter(PIPE_TEX_MIPFILTER_NEAREST);
    state.max_lod = 100.0;
    change(&mut state);
    let sampler = gl.context.create_sampler_state(&state).expect("a sampler");
    let stage = S::MESA_SHADER_FRAGMENT;
    gl.context.bind_sampler_states(stage, 0, &[Some(&sampler)]);
    gl.context
        .set_sampler_views(stage, 0, 1, 0, Some(&[Some(&view)]));
    draw();
    gl.context.set_sampler_views(stage, 0, 0, 1, None);
    gl.context.bind_sampler_states(stage, 0, &[None]);
}

/// The side of the largest level of the textures read here, twice the picture's: a pixel is two of its texels wide.
const LARGEST: u32 = 8;

/// The texel of a level its place there and its level say.
fn texel(level: u32, x: u32, y: u32) -> [u8; 4] {
    [30 * x + 5, 30 * y + 5, 40 * level + 20, 200].map(|c| c as u8)
}

/// Each function that reads a texture takes the texel of the level it names, or of the one its slopes, given or its own, and
/// its bias say (OpenGL 4.6, 8.14.1); four texels at once are of the first level, and what is asked of the texture is its own.
fn a_texture_is_read_at_the_level_each_function_names<B: HostWindows>(gl: &Gl<B>) {
    let side = |level: u32| LARGEST >> level;
    let texture = gl.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_R8G8B8A8_UNORM,
        [LARGEST, LARGEST, 1],
        4,
        0,
    );
    for level in 0..4 {
        let n = side(level);
        let texels: Vec<u8> = (0..n * n)
            .flat_map(|k| texel(level, k % n, k / n))
            .collect();
        gl.write(&texture, level, [0, 0, 0, n, n, 1], &texels, 4 * n);
    }
    // A quarter of a pixel past the middle: no edge between the texels of any level.
    let at = "(pixel + 0.25) / 4.0";
    let slopes = |texels: u32| format!("vec2({texels}.0 / 8.0, 0.0), vec2(0.0, {texels}.0 / 8.0)");
    let taken = |level: u32, right: i32, down: i32| {
        move |x: u32, y: u32| {
            let n = side(level);
            let place = |p: u32, moved: i32| {
                let own = (p as f32 + 0.75) / 4.0 * n as f32;
                (own as i32 + moved).clamp(0, n as i32 - 1) as u32
            };
            texel(level, place(x, right), place(y, down))
        }
    };
    type Of = Box<dyn Fn(u32, u32) -> [u8; 4]>;
    let plain = |level| -> Of { Box::new(taken(level, 0, 0)) };
    let cases: [(String, Of); 15] = [
        (format!("texture(one, {at})"), plain(1)),
        (format!("texture(one, {at}, 1.0)"), plain(2)),
        (format!("texture(one, {at}, -1.0)"), plain(0)),
        (format!("textureLod(one, {at}, 0.0)"), plain(0)),
        (format!("textureLod(one, {at}, 2.0)"), plain(2)),
        (
            format!("textureLod(one, {at}, pixel.x * 0.0 + 1.0)"),
            plain(1),
        ),
        (format!("textureGrad(one, {at}, {})", slopes(1)), plain(0)),
        (format!("textureGrad(one, {at}, {})", slopes(4)), plain(2)),
        (format!("textureProj(one, vec3({at} * 2.0, 2.0))"), plain(1)),
        (
            format!("textureOffset(one, {at}, ivec2(1, -1))"),
            Box::new(taken(1, 1, -1)),
        ),
        (
            format!("textureLodOffset(one, {at}, 0.0, ivec2(-2, 1))"),
            Box::new(taken(0, -2, 1)),
        ),
        (
            "texelFetch(one, ivec2(pixel), 1)".into(),
            Box::new(|x, y| texel(1, x, y)),
        ),
        // The four texels about a corner: from the lower left one on, the other way round (8.14.1's table).
        (
            "textureGather(one, pixel / 4.0)".into(),
            Box::new(|x, _| [1, 2, 2, 1].map(|k| texel(0, 2 * x + k - 1, 0)[0])),
        ),
        (
            "textureGather(one, pixel / 4.0, 1)".into(),
            Box::new(|_, y| [2, 2, 1, 1].map(|k| texel(0, 0, 2 * y + k - 1)[1])),
        ),
        (
            "vec4(textureSize(one, 1), textureSize(one, 2).y, textureQueryLevels(one)) / 5.0"
                .into(),
            Box::new(|_, _| [204, 204, 102, 204]),
        ),
    ];
    for (colour, of) in cases {
        let want: Vec<u8> = (0..16).flat_map(|k| of(k % 4, k / 4)).collect();
        bound(
            gl,
            &texture,
            4,
            |_| (),
            || {
                near(
                    &shown(gl, "uniform sampler2D one;", &colour),
                    &want,
                    &colour,
                );
            },
        );
    }
    gl.ok();
}

/// Two levels of depth, 0.25 and then 0.75, and the comparison a depth of 0.5 asks of them.
fn depths<B: HostWindows>(gl: &Gl<B>) -> (Held<B>, impl Fn(&mut SamplerState)) {
    let size = [LARGEST, LARGEST, 1];
    let depths = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_Z32_FLOAT, size, 2, 0);
    for (level, depth) in [(0, 0.25), (1, 0.75)] {
        let n = LARGEST >> level;
        let texels = floats(&vec![depth; (n * n) as usize]);
        gl.write(&depths, level, [0, 0, 0, n, n, 1], &texels, 4 * n);
    }
    let compared = |state: &mut SamplerState| {
        state.compare_mode = values::TexCompare::PIPE_TEX_COMPARE_R_TO_TEXTURE;
        state.compare_func = values::CompareFunc(PIPE_FUNC_LEQUAL);
    };
    (depths, compared)
}

/// The place a depth is compared at, a quarter of a pixel past the middle, and the depth.
const COMPARED: &str = "vec3((pixel + 0.25) / 4.0, 0.5)";

/// A depth is compared with the level its slopes name, the next one here, or with the first where that is named or four are.
fn a_depth_is_compared_at_the_level_each_function_names<B: HostWindows>(gl: &Gl<B>) {
    let (depths, compared) = depths(gl);
    for (colour, no_more) in [
        (format!("vec4(texture(one, {COMPARED}))"), 255),
        (format!("vec4(textureLod(one, {COMPARED}, 0.0))"), 0),
        (format!("textureGather(one, {COMPARED}.xy, 0.5)"), 0),
        (format!("textureGather(one, {COMPARED}.xy, 0.125)"), 255),
    ] {
        bound(gl, &depths, 2, &compared, || {
            let got = shown(gl, "uniform sampler2DShadow one;", &colour);
            assert_eq!(got, [no_more; 64], "{colour}");
        });
    }
    gl.ok();
}

/// A draw with a function WebGPU has none of, a comparison at a level, a bias or slopes of the program's own or the level a
/// texture would be read at, leaves the picture as it was, and its context is told it was at fault, another's is not.
fn what_the_device_has_no_function_for_is_refused<B: HostWindows>(gl: &Gl<B>) {
    let slopes = "vec2(0.25, 0.0), vec2(0.0, 0.25)";
    let colours = [
        format!("vec4(texture(one, {COMPARED}, -1.0))"),
        format!("vec4(textureLod(one, {COMPARED}, 1.0))"),
        format!("vec4(textureGrad(one, {COMPARED}, {slopes}))"),
        format!("vec4(textureQueryLod(one, {COMPARED}.xy), 1.0, 1.0)"),
    ];
    for colour in colours {
        let own = super::contexts::beside(gl);
        let (depths, compared) = depths(&own);
        bound(&own, &depths, 2, &compared, || {
            let got = shown(&own, "uniform sampler2DShadow one;", &colour);
            assert_eq!(got, [0; 64], "{colour}");
        });
        let fault = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
        assert_eq!(own.context.get_device_reset_status(), fault, "{colour}");
        own.context.destroy();
    }
    gl.ok();
}

/// What each invocation of a group writes before a barrier the others read after it, in the group's memory and in a block.
fn invocations_wait_for_each_other_at_a_barrier<B: HostWindows>(gl: &Gl<B>) {
    let source = "#version 450
layout(local_size_x = 4) in;
shared uint told[4];
layout(std430, binding = 0) coherent buffer Block { uint written[8]; uint seen[8]; };
void main() {
    uint n = gl_LocalInvocationID.x, own = gl_GlobalInvocationID.x;
    uint next = (n + 1u) % 4u;
    told[n] = 100u * gl_WorkGroupID.x + 10u * n + 1u;
    memoryBarrierShared();
    barrier();
    written[own] = told[next];
    memoryBarrierBuffer();
    barrier();
    seen[own] = written[own - n + next] + 1000u;
}";
    let block = gl.buffer(&[0; 64]);
    computed(gl, source, &block, 4, 2);
    let numbers = super::streamed::numbers(gl, &block);
    let got: Vec<u32> = numbers.into_iter().map(f32::to_bits).collect();
    let told =
        |after: u32| (0..8u32).map(move |own| 100 * (own / 4) + 10 * ((own + after) % 4) + 1);
    let want: Vec<u32> = told(1).chain(told(2).map(|n| n + 1000)).collect();
    assert_eq!(got, want);
    gl.ok();
}
