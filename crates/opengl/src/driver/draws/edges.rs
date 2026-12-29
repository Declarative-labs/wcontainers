//! The smallest and the oddest a draw meets: the level that is one texel wide, targets of unlike sizes, elements and channels a
//! format lacks, places known only when a program runs, and what a program says of its samples and its layers.

use super::primitives::layers_of;
use super::settings::{filled, near, over, square};
use super::stages::{PLAIN, plain_sampler, view_of};
use super::*;
use values::MesaPrim as P;
use values::MesaShaderStage as S;

on_each_device! {
    a_cube_seen_in_another_format_is_copied_as_a_cube
    a_scissor_before_any_is_set_holds_no_pixel;
    a_format_without_alpha_reads_one
    targets_of_unlike_sizes_are_drawn_where_both_are
    a_program_covers_the_samples_it_says
    a_program_knows_where_its_samples_are
    a_layer_is_told_to_the_fragments_drawn_there
    a_buffer_of_texels_is_as_long_as_its_range
    texels_are_gathered_from_where_the_program_says
    a_cube_seen_in_another_format_keeps_its_faces
    a_border_beside_the_levels_a_sampler_keeps_to
    a_packed_attribute_stands_beside_others
    a_dispatch_reads_channels_as_its_view_says
    an_array_of_textures_is_read_by_every_stage
    each_face_keeps_to_its_own_bits_of_the_stencil
    each_face_compares_its_own_bits_of_the_stencil
    a_long_buffer_of_texels_is_read_to_its_last
    each_stage_reads_three_buffers_of_texels
    integers_are_wrapped_and_levelled_as_their_sampler_says
    an_image_without_a_format_is_written_in_its_own
    a_target_a_pixel_wide_is_fetched
    patches_are_of_the_size_that_is_set
    programs_compiled_apart_meet
    a_level_a_pixel_high_is_drawn_beside_a_target_of_its_size
    a_vertex_programs_texture_is_copied_after_the_draws_before
    a_stage_after_is_given_what_every_attribute_holds
    a_target_seen_in_another_format_keeps_what_is_written_between_draws
    a_cube_of_integers_tells_its_size
    two_textures_of_each_way_are_each_seen_their_own
    layered_targets_of_unlike_depth_are_drawn_where_both_go;
    a_target_a_pixel_wide_is_fetched
    two_textures_of_each_way_are_each_seen_their_own
}

fn bound_view<B: HostWindows>(
    gl: &Gl<B>,
    view: &Arc<<Driver<B> as Gallium>::SamplerView>,
    change: impl FnOnce(&mut SamplerState),
) {
    let mut state = plain_sampler();
    change(&mut state);
    let sampler = gl.context.create_sampler_state(&state).expect("a sampler");
    let fragment = S::MESA_SHADER_FRAGMENT;
    gl.context
        .bind_sampler_states(fragment, 0, &[Some(&sampler)]);
    gl.context
        .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(view)]));
}

/// A format whose fourth channel holds nothing reads one there, whichever channel of the view picks it.
fn a_format_without_alpha_reads_one<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    for (format, alpha) in [
        (PIPE_FORMAT_B8G8R8X8_UNORM, 255u8),
        (PIPE_FORMAT_B8G8R8A8_UNORM, 7),
        (PIPE_FORMAT_DXT1_RGB, 255),
        (PIPE_FORMAT_DXT1_RGBA, 0),
    ] {
        let of_blocks = [PIPE_FORMAT_DXT1_RGB, PIPE_FORMAT_DXT1_RGBA].contains(&format);
        let (kind, sampled) = (
            values::TextureTarget(PIPE_TEXTURE_2D),
            PIPE_BIND_SAMPLER_VIEW,
        );
        let of = values::Format(format);
        let held = gl.driver.is_format_supported(of, kind, 0, 0, sampled);
        assert!(held, "format {format}");
        let deep = PIPE_BIND_DEPTH_STENCIL;
        let held = gl.driver.is_format_supported(of, kind, 0, 0, deep);
        assert!(!held, "depths of format {format}");
        let side = if of_blocks { 4 } else { 1 };
        let texture = gl.texture(PIPE_TEXTURE_2D, format, [side, side, 1], 1, 0);
        // A block whose every texel is of its fourth colour, which is black and holds no alpha.
        let texels: &[u8] = match of_blocks {
            true => &[0, 0, 255, 255, 255, 255, 255, 255],
            false => &[90, 60, 30, 7],
        };
        gl.write(
            &texture,
            0,
            [0, 0, 0, side, side, 1],
            texels,
            texels.len() as u32,
        );
        let [red, green, blue] = if of_blocks { [0; 3] } else { [30, 60, 90] };
        for (swizzle, want) in [
            (PLAIN, [red, green, blue, alpha]),
            ([3, 1, 0, 3], [alpha, green, red, alpha]),
        ] {
            let view = view_of(
                gl,
                &texture,
                (PIPE_TEXTURE_2D, format),
                [0, 0],
                [0, 0],
                swizzle,
            );
            over(
                gl,
                "0.0",
                "#version 330
uniform sampler2D one;
layout(location = 0) out vec4 colour;
void main() { colour = textureLod(one, vec2(0.5), 0.0); }",
            );
            bound_view(gl, &view, |_| {});
            square(gl);
            let what = format!("{format}, {swizzle:?}");
            near(&gl.texels(&target, 0, 0, 4), &want.repeat(16), &what);
        }
    }
    gl.ok();
}

/// A context that has set no scissor and tests by it draws nothing.
fn a_scissor_before_any_is_set_holds_no_pixel<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    over(gl, "0.0", WHITE);
    gl.raster(true);
    square(gl);
    assert_eq!(gl.texels(&target, 0, 0, 4), [0; 64]);
    gl.raster(false);
    square(gl);
    assert_eq!(gl.texels(&target, 0, 0, 4), [255; 64]);
    gl.ok();
}

/// Targets of two sizes, one a level and a layer of its texture and one seen in another format than its own, are drawn where both have pixels (what the rest then holds
/// OpenGL leaves open), and their other parts keep what they hold.
fn targets_of_unlike_sizes_are_drawn_where_both_are<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    // Level 1 of layer 2 is of four texels by two; the other target of three by four.
    let first = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [8, 4, 3], 2, 0);
    let second = gl.texture(PIPE_TEXTURE_2D, format, [3, 4, 1], 1, 0);
    for (level, side) in [(0u32, [8u32, 4]), (1, [4, 2])] {
        for layer in 0..3 {
            let texels = vec![10 * level as u8 + layer as u8 + 1; (4 * side[0] * side[1]) as usize];
            let part = [0, 0, layer, side[0], side[1], 1];
            gl.write(&first, level, part, &texels, 4 * side[0]);
        }
    }
    gl.write(&second, 0, [0, 0, 0, 3, 4, 1], &[9; 48], 12);
    let surface = |texture: Option<&'_ Held<B>>, level, layer| Surface {
        reference: Reference { count: 0 },
        format: values::Format(if texture.is_some() { format } else { 0 }),
        nr_samples: 0,
        first_layer: layer,
        last_layer: layer,
        level,
        texture: None,
    };
    let mut cbufs: [Surface<'_, Resource<B>>; 8] = std::array::from_fn(|_| surface(None, 0, 0));
    cbufs[0] = Surface {
        texture: Some(&first),
        ..surface(Some(&first), 1, 2)
    };
    cbufs[1] = Surface {
        texture: Some(&second),
        format: values::Format(PIPE_FORMAT_R8G8B8A8_UINT),
        ..surface(Some(&second), 0, 0)
    };
    gl.context.set_framebuffer_state(&FramebufferState {
        width: 3,
        height: 2,
        layers: 0,
        samples: 0,
        nr_cbufs: 2,
        pls_enabled: false,
        downscale_cbufs: false,
        _pad: 0,
        viewmask: 0,
        cbufs,
        zsbuf: surface(None, 0, 0),
        resolve: None,
    });
    over(
        gl,
        "0.0",
        "#version 330
layout(location = 0) out vec4 first;
layout(location = 1) out uvec4 second;
void main() { first = vec4(1.0); second = uvec4(51u); }",
    );
    square(gl);
    for (got, wide, drawn) in [
        (gl.texels(&first, 1, 2, 4), 4, 255u8),
        (gl.texels(&second, 0, 0, 4), 3, 51),
    ] {
        for (n, texel) in got.as_chunks::<4>().0.iter().enumerate() {
            let both = n % wide < 3 && n / wide < 2;
            assert!(
                !both || *texel == [drawn; 4],
                "pixel {n} of {wide}: {texel:?}"
            );
        }
    }
    for (level, layer) in [(0, 0), (0, 2), (1, 0), (1, 1)] {
        let held = 10 * level as u8 + layer as u8 + 1;
        let got = gl.texels(&first, level, layer, 4);
        assert!(
            got.iter().all(|b| *b == held),
            "level {level}, layer {layer}"
        );
    }
    gl.ok();
}

/// A program's own mask leaves out samples of a target of several, and is nothing to one of one.
fn a_program_covers_the_samples_it_says<B: HostWindows>(gl: &Gl<B>) {
    let whole = area(0, 0, 0, 4, 4, 1);
    gl.raster_of(|state| state.multisample = 1);
    for (samples, mask, red) in [
        (4u8, 0b0101, 128u8),
        (4, 0b1000, 64),
        (4, 0b1111, 255),
        (0, 0b0010, 255),
    ] {
        let format = PIPE_FORMAT_R8G8B8A8_UNORM;
        let target = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, samples);
        gl.framebuffer(&[&target], None);
        gl.context
            .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &[0; 4], 0.0, 0);
        over(
            gl,
            "0.0",
            &format!(
                "#version 400
layout(location = 0) out vec4 colour;
void main() {{ colour = vec4(1.0); gl_SampleMask[0] = {mask}; }}"
            ),
        );
        square(gl);
        let single = gl.target();
        gl.context.blit(&blit(
            (&target, 0, whole),
            (&single, 0, whole),
            PIPE_MASK_RGBA,
        ));
        let what = format!("{mask:#b} of {samples}");
        near(&gl.texels(&single, 0, 0, 4), &[red; 64], &what);
    }
    gl.ok();
}

/// A program is told the place of each of its samples in its pixel (of four, the places every API gives them), and of one its
/// middle, from the row Mesa counts from: it tells the program which in its first constants, here the first row drawn.
fn a_program_knows_where_its_samples_are<B: HostWindows>(gl: &Gl<B>) {
    let source = |sample: &str| {
        format!(
            "#version 400
layout(location = 0) out vec4 colour;
void main() {{
    colour = gl_SampleID == {sample} ? vec4(gl_SamplePosition, 0.0, 1.0) : vec4(0.0);
}}"
        )
    };
    let whole = area(0, 0, 0, 4, 4, 1);
    gl.raster_of(|state| state.multisample = 1);
    let rows = floats(&[1.0, 0.0, -1.0, SIDE as f32]);
    let told = ConstantBuffer {
        buffer: None,
        buffer_offset: 0,
        buffer_size: 16,
        user_buffer: Some(&rows),
    };
    gl.context
        .set_constant_buffer(S::MESA_SHADER_FRAGMENT, 0, Some(&told));
    for (samples, places) in [
        (
            4u8,
            vec![
                [0.375f32, 0.125],
                [0.875, 0.375],
                [0.125, 0.625],
                [0.625, 0.875],
            ],
        ),
        (0, vec![[0.5, 0.5]]),
    ] {
        for (sample, place) in places.iter().enumerate() {
            let format = PIPE_FORMAT_R8G8B8A8_UNORM;
            let target = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, samples);
            gl.framebuffer(&[&target], None);
            over(gl, "0.0", &source(&sample.to_string()));
            square(gl);
            let single = gl.target();
            gl.context.blit(&blit(
                (&target, 0, whole),
                (&single, 0, whole),
                PIPE_MASK_RGBA,
            ));
            // Of several, the average of one that tells and the others' noughts.
            let share = 255.0 / places.len() as f32;
            let [x, y] = place.map(|v| (v * share).round() as u8);
            let want = [x, y, 0, share.round() as u8].repeat(16);
            let what = format!("sample {sample} of {samples}");
            near(&gl.texels(&single, 0, 0, 4), &want, &what);
        }
    }
    gl.ok();
}

/// A fragment is told the layer its primitive names, among other values it is given, where there are several and where there is
/// one; and what it samples beside that is its own, a border's colour too. A clear reaches two layers.
fn a_layer_is_told_to_the_fragments_drawn_there<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let targets = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, 3], 1, 0);
    let picture = gl.target();
    filled(gl, &picture, [200; 4]);
    let own = (PIPE_TEXTURE_2D, format);
    let view = view_of(gl, &picture, own, [0, 0], [0, 0], PLAIN);
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some("#version 400\nflat out int number;\nvoid main() { number = gl_VertexID; gl_Position = vec4(0.0); }"),
        geometry: Some(
            "#version 400
layout(points) in;
layout(triangle_strip, max_vertices = 4) out;
flat in int number[];
flat out float before;
out float after;
void main() {
    for (int i = 0; i < 4; i++) {
        gl_Position = vec4(2.0 * float(i & 1) - 1.0, 2.0 * float(i >> 1) - 1.0, 0.0, 1.0);
        gl_Layer = number[0];
        before = 40.0;
        after = 60.0 + float(number[0]);
        EmitVertex();
    }
}",
        ),
        fragment: Some(
            "#version 430
flat in float before;
in float after;
uniform sampler2D one;
layout(location = 0) out vec4 colour;
void main() {
    float border = textureLod(one, vec2(2.0), 0.0).x;
    colour = vec4(before + 10.0 * float(gl_Layer), after, 0.0, 255.0) / 255.0;
    colour.z = border;
}",
        ),
        ..Sources::default()
    });
    bound_view(gl, &view, |state| {
        state.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
        state.wrap_t = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
        state.border_color = [0.4f32; 4].map(f32::to_bits);
    });
    let points = drawn(P::MESA_PRIM_POINTS);
    for (layers, first, count) in [([1u16, 2], 0u32, 2u32), ([0, 0], 2, 1)] {
        for layer in 0..3 {
            let whole = [0, 0, layer, SIDE, SIDE, 1];
            gl.write(&targets, 0, whole, &[1; 64], 16);
        }
        layers_of(gl, &targets, None, layers);
        let grey = [0.2f32; 4].map(f32::to_bits);
        gl.context
            .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &grey, 0.0, 0);
        for layer in 0..3u16 {
            let cleared = (layers[0]..=layers[1]).contains(&layer);
            let want = if cleared { [51; 64] } else { [1; 64] };
            let got = gl.texels(&targets, 0, layer.into(), 4);
            assert_eq!(got, want, "layer {layer} of {layers:?} cleared");
        }
        gl.draw(&points, &[(first, count, 0)]);
        for layer in 0..3u32 {
            let own = layer.wrapping_sub(layers[0].into());
            let several = layers[1] != layers[0];
            let named = if several { own } else { first };
            let want = match (u32::from(layers[0])..=layers[1].into()).contains(&layer) {
                true => [40 + 10 * named as u8, 60 + named as u8, 102, 255],
                false => [1; 4],
            };
            let what = format!("layer {layer} of {layers:?}");
            near(&gl.texels(&targets, 0, layer, 4), &want.repeat(16), &what);
        }
    }
    gl.ok();
}

/// A buffer of texels is as many as its range holds, none of a range of nothing, and more than a texture is wide; each is read at
/// its number.
fn a_buffer_of_texels_is_as_long_as_its_range<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R32_UINT;
    let target = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], None);
    let many = 9000u32;
    let held = gl.buffer(
        &(0..many)
            .map(|n| n + 7)
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    );
    for (offset, count) in [(0u32, many), (256, 5), (16, 0), (1024, 8192), (256, 8193)] {
        let template = SamplerViewTemplate {
            format: values::Format(format),
            astc_decode_format: 0,
            is_tex2d_from_buf: false,
            target: values::TextureTarget(PIPE_BUFFER),
            swizzle_r: values::Swizzle(0),
            swizzle_g: values::Swizzle(1),
            swizzle_b: values::Swizzle(2),
            swizzle_a: values::Swizzle(3),
            u: wcontainers_gallium::SamplerViewU {
                tex: wcontainers_gallium::SamplerViewUTex {
                    first_layer: 0,
                    last_layer: 0,
                    first_level: 0,
                    last_level: 0,
                    min_lod_clamp: 0.0,
                },
                buf: wcontainers_gallium::SamplerViewUBuf {
                    offset,
                    size: 4 * count,
                },
                tex2d_from_buf: Tex2dFromBuf {
                    offset: 0,
                    row_stride: 0,
                    width: 0,
                    height: 0,
                },
            },
        };
        let view = gl.context.create_sampler_view(&held, &template);
        let view = Arc::new(view.expect("a view"));
        over(
            gl,
            "0.0",
            "#version 330
in vec2 pixel;
uniform usamplerBuffer one;
layout(location = 0) out uvec4 colour;
void main() {
    int size = textureSize(one);
    int at = int(pixel.x) == 0 ? 0 : int(pixel.x) == 1 ? size - 1 : size / 2;
    colour = uvec4(pixel.x > 3.0 ? uint(size) : size == 0 ? 1u : texelFetch(one, at).x);
}",
        );
        let fragment = S::MESA_SHADER_FRAGMENT;
        gl.context.bind_sampler_states(fragment, 0, &[None]);
        gl.context
            .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(&view)]));
        square(gl);
        let first = offset / 4 + 7;
        let row = match count {
            0 => [1, 1, 1, 0],
            _ => [first, first + count - 1, first + count / 2, count],
        };
        let row = row.map(u32::to_le_bytes).concat();
        let got = gl.texels(&target, 0, 0, 4);
        assert_eq!(got, row.repeat(4), "{count} from {offset}");
    }
    gl.ok();
}

/// Four texels are gathered from about the place a program names, moved by as many as it says only when it runs.
fn texels_are_gathered_from_where_the_program_says<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    let picture = gl.target();
    let texels: Vec<u8> = (0..16u8).flat_map(|n| [10 * n, 0, 0, 0]).collect();
    gl.write(&picture, 0, [0, 0, 0, 4, 4, 1], &texels, 16);
    gl.framebuffer(&[&target], None);
    let own = (PIPE_TEXTURE_2D, PIPE_FORMAT_R8G8B8A8_UNORM);
    let view = view_of(gl, &picture, own, [0, 0], [0, 0], PLAIN);
    over(
        gl,
        "0.0",
        "#version 400
in vec2 pixel;
uniform sampler2D one;
layout(location = 0) out vec4 colour;
void main() {
    // About the corner of texels 0, 1, 4 and 5, and as far on as the pixel is.
    ivec2 on = ivec2(min(pixel, vec2(2.0)));
    colour = textureGatherOffset(one, vec2(0.25), on);
}",
    );
    bound_view(gl, &view, |_| {});
    square(gl);
    let want: Vec<u8> = (0..16u8)
        .flat_map(|n| {
            let corner = (n % 4).min(2) + 4 * (n / 4).min(2);
            // The lower left texel first, and round against the clock.
            [corner + 4, corner + 5, corner + 1, corner].map(|t| 10 * t)
        })
        .collect();
    near(&gl.texels(&target, 0, 0, 4), &want, "gathered");
    gl.ok();
}

/// A cube of one format seen in another gives each face's texels as the other's.
fn a_cube_seen_in_another_format_keeps_its_faces<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    let word = PIPE_FORMAT_R32_UINT;
    for (cube, layers, kind, z) in [
        (PIPE_TEXTURE_CUBE, 6u32, "samplerCube", ""),
        (PIPE_TEXTURE_CUBE_ARRAY, 12, "samplerCubeArray", ", 1.0"),
    ] {
        let held = gl.texture(cube, word, [4, 4, layers], 2, 0);
        for face in 0..layers {
            for (level, side) in [(0, 4u32), (1, 2)] {
                let texel = [face as u8 + 1, 100 + level as u8, 7, 255];
                let part = [0, 0, face, side, side, 1];
                gl.write(
                    &held,
                    level,
                    part,
                    &texel.repeat((side * side) as usize),
                    4 * side,
                );
            }
        }
        for (format, prefix, scale) in [
            (PIPE_FORMAT_R8G8B8A8_UNORM, "", "1.0"),
            (PIPE_FORMAT_R8G8B8A8_UINT, "u", "(1.0 / 255.0)"),
        ] {
            let view = view_of(gl, &held, (cube, format), [0, 1], [0, layers - 1], PLAIN);
            for (face, direction) in [
                "vec3(1.0, 0.1, 0.1)",
                "vec3(-1.0, 0.1, 0.1)",
                "vec3(0.1, 1.0, 0.1)",
                "vec3(0.1, -1.0, 0.1)",
                "vec3(0.1, 0.1, 1.0)",
                "vec3(0.1, 0.1, -1.0)",
            ]
            .into_iter()
            .enumerate()
            {
                gl.framebuffer(&[&target], None);
                let place = match z {
                    "" => direction.to_owned(),
                    _ => format!("vec4({direction}{z})"),
                };
                over(
                    gl,
                    "0.0",
                    &format!(
                        "#version 400
in vec2 pixel;
uniform {prefix}{kind} one;
layout(location = 0) out vec4 colour;
void main() {{ colour = vec4(textureLod(one, {place}, pixel.x < 2.0 ? 0.0 : 1.0)) * {scale}; }}"
                    ),
                );
                bound_view(gl, &view, |_| {});
                square(gl);
                let first = if z.is_empty() { 1 } else { 7 };
                let texel = |level: u8| [face as u8 + first, 100 + level, 7, 255];
                let row = [texel(0), texel(0), texel(1), texel(1)].concat();
                let what = format!("face {face} of {kind} as {format}");
                near(&gl.texels(&target, 0, 0, 4), &row.repeat(4), &what);
            }
        }
    }
    gl.ok();
}

/// A sampler whose border the program gives keeps to the levels it says and takes the level its anisotropy leaves, inside the
/// texture as at its border.
fn a_border_beside_the_levels_a_sampler_keeps_to<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let texture = gl.texture(PIPE_TEXTURE_2D, format, [32, 32, 1], 6, 0);
    for level in 0..6u32 {
        let side = 32u32 >> level;
        let texels = [40 * (level as u8 + 1); 4].repeat((side * side) as usize);
        gl.write(&texture, level, [0, 0, 0, side, side, 1], &texels, 4 * side);
    }
    gl.framebuffer(&[&target], None);
    let view = view_of(
        gl,
        &texture,
        (PIPE_TEXTURE_2D, format),
        [0, 5],
        [0, 0],
        PLAIN,
    );
    // A pixel is four texels across and one up; `at` moves the place outside the texture.
    let source = |at: &str| {
        format!(
            "#version 330
in vec2 pixel;
uniform sampler2D one;
layout(location = 0) out vec4 colour;
void main() {{ colour = texture(one, vec2(pixel.x / 8.0, pixel.y / 32.0) + {at}); }}"
        )
    };
    for (anisotropy, least, most, level) in [
        (0, 0.0, 1000.0, 2u8),
        (0, 0.0, 1.0, 1),
        (0, 3.0, 1000.0, 3),
        (4, 0.0, 1000.0, 0),
        (4, 1.0, 1000.0, 1),
    ] {
        for (at, inside) in [("vec2(0.25)", true), ("vec2(3.0)", false)] {
            over(gl, "0.0", &source(at));
            bound_view(gl, &view, |state| {
                state.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
                state.wrap_t = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
                state.border_color = [0.2f32; 4].map(f32::to_bits);
                state.min_mip_filter = values::TexMipfilter(PIPE_TEX_MIPFILTER_NEAREST);
                state.max_anisotropy = anisotropy;
                (state.min_lod, state.max_lod) = (least, most);
                if anisotropy > 1 {
                    let linear = values::TexFilter::PIPE_TEX_FILTER_LINEAR;
                    (state.min_img_filter, state.mag_img_filter) = (linear, linear);
                    state.min_mip_filter = values::TexMipfilter(PIPE_TEX_MIPFILTER_LINEAR);
                }
            });
            square(gl);
            let want = if inside { 40 * (level + 1) } else { 51 };
            let what = format!("{anisotropy}, {least} to {most}, inside {inside}");
            near(&gl.texels(&target, 0, 0, 4), &[want; 64], &what);
        }
    }
    gl.ok();
}

/// An attribute packed in one word is unpacked beside two more and others that are not, for a program that reads one of its parts, or two, or
/// the bits of all four; the least of a signed fraction is minus one.
fn a_packed_attribute_stands_beside_others<B: HostWindows>(gl: &Gl<B>) {
    let word = PIPE_FORMAT_R32G32B32A32_UINT;
    let target = gl.texture(PIPE_TEXTURE_2D, word, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], None);
    // -512, 511, 0 and -2; as fractions -1, 1, 0 and -1. Then a place, before and after it.
    let packed = 0x200u32 | 511 << 10 | 2 << 30;
    let corners = [[-1.0f32, -1.0], [3.0, -1.0], [-1.0, 3.0]];
    // Another word after them, and one more: 1, 2, 3 and 1, and 4, 5, 6 and 2.
    let [second, third] =
        [[1u32, 2, 3, 1], [4, 5, 6, 2]].map(|[a, b, c, d]| a | b << 10 | c << 20 | d << 30);
    let bytes: Vec<u8> = corners
        .iter()
        .flat_map(|[x, y]| {
            let words = [packed, second, third].map(u32::to_le_bytes);
            [
                floats(&[*x]),
                words[0].to_vec(),
                floats(&[*y]),
                words[1].to_vec(),
                words[2].to_vec(),
            ]
            .concat()
        })
        .collect();
    let held = gl.buffer(&bytes);
    let fraction = |v: f32| v.to_bits();
    for (kind, read, format, want) in [
        (
            "float",
            "uvec4(floatBitsToUint(given), 1u, 1u, 1u)",
            PIPE_FORMAT_R10G10B10A2_SNORM,
            [fraction(-1.0), 1, 1, 1],
        ),
        (
            "vec2",
            "uvec4(floatBitsToUint(given), 1u, 1u)",
            PIPE_FORMAT_R10G10B10A2_SNORM,
            [fraction(-1.0), fraction(1.0), 1, 1],
        ),
        (
            "vec4",
            "floatBitsToUint(given)",
            PIPE_FORMAT_R10G10B10A2_SNORM,
            [fraction(-1.0), fraction(1.0), 0, fraction(-1.0)],
        ),
        (
            "vec4",
            "floatBitsToUint(given)",
            PIPE_FORMAT_R10G10B10A2_SSCALED,
            [fraction(-512.0), fraction(511.0), 0, fraction(-2.0)],
        ),
        (
            "uvec4",
            "given",
            PIPE_FORMAT_R10G10B10A2_USCALED,
            [fraction(512.0), fraction(511.0), 0, fraction(2.0)],
        ),
    ] {
        gl.program(&Sources {
            vertex: Some(&format!(
                "#version 330
layout(location = 0) in float x;
layout(location = 1) in {kind} given;
layout(location = 2) in float y;
layout(location = 3) in uvec4 second;
layout(location = 4) in uvec4 third;
flat out uvec4 told;
void main() {{
    gl_Position = vec4(x, y, 0.0, 1.0);
    told = {read};
    bool each = second == floatBitsToUint(vec4(1.0, 2.0, 3.0, 1.0)) && third == floatBitsToUint(vec4(4.0, 5.0, 6.0, 2.0));
    if (!each) told = uvec4(1234u);
}}"
            )),
            fragment: Some(
                "#version 330
flat in uvec4 told;
layout(location = 0) out uvec4 colour;
void main() { colour = told; }",
            ),
            ..Sources::default()
        });
        let single = PIPE_FORMAT_R32_FLOAT;
        let whole = PIPE_FORMAT_R10G10B10A2_USCALED;
        gl.vertices(
            &[(&held, 0, 20)],
            &[
                (0, 0, single, 0),
                (0, 4, format, 0),
                (0, 8, single, 0),
                (0, 12, whole, 0),
                (0, 16, whole, 0),
            ],
        );
        gl.draw(&drawn(P::MESA_PRIM_TRIANGLES), &[(0, 3, 0)]);
        let want = want.map(u32::to_le_bytes).concat().repeat(16);
        assert_eq!(gl.texels(&target, 0, 0, 16), want, "{kind} of {format}");
    }
    gl.ok();
}

/// A dispatch is given a texture's channels in the places its view says, which alone the driver counts as done in the program.
fn a_dispatch_reads_channels_as_its_view_says<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let picture = gl.target();
    filled(gl, &picture, [10, 20, 30, 40]);
    let word = PIPE_FORMAT_R32_UINT;
    let mut template = template_of(PIPE_TEXTURE_2D, [2, 1, 1], 1, word);
    template.bind = PIPE_BIND_SHADER_IMAGE;
    let told = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
    let compute = S::MESA_SHADER_COMPUTE;
    let sampler = gl.context.create_sampler_state(&plain_sampler());
    let sampler = sampler.expect("a sampler");
    gl.context
        .bind_sampler_states(compute, 0, &[Some(&sampler)]);
    let swizzled = || {
        let counts = gl.driver.shared.backend().slow_paths().counts;
        counts[wcontainers_gpu::slow::SlowPath::SwizzleInShader as usize]
    };
    for (swizzle, more, want) in [
        (PLAIN, 0, [10u8, 20, 30, 40]),
        ([3, 2, 0, 1], 1, [40, 30, 10, 20]),
    ] {
        let view = view_of(
            gl,
            &picture,
            (PIPE_TEXTURE_2D, format),
            [0, 0],
            [0, 0],
            swizzle,
        );
        gl.context
            .set_sampler_views(compute, 0, 1, 0, Some(&[Some(&view)]));
        let before = swizzled();
        super::seen::run(
            gl,
            "#version 430
layout(local_size_x = 1) in;
layout(r32ui, binding = 0) writeonly uniform uimage2D told;
uniform sampler2D one;
void main() {
    vec4 read = texelFetch(one, ivec2(1), 0);
    imageStore(told, ivec2(gl_GlobalInvocationID.x, 0), uvec4(packUnorm4x8(read)));
}",
            super::seen::image(&told, word, (0, 0), [0, 0]),
        );
        assert_eq!(gl.texels(&told, 0, 0, 4), want.repeat(2), "{swizzle:?}");
        assert_eq!(swizzled() - before, more, "{swizzle:?}");
    }
    gl.ok();
}

/// Every stage reads both textures of an array of two, each its own, by numbers known only as it runs.
fn an_array_of_textures_is_read_by_every_stage<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    let stages = [
        S::MESA_SHADER_VERTEX,
        S::MESA_SHADER_TESS_CTRL,
        S::MESA_SHADER_TESS_EVAL,
        S::MESA_SHADER_GEOMETRY,
        S::MESA_SHADER_FRAGMENT,
    ];
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let sampler = gl.context.create_sampler_state(&plain_sampler());
    let sampler = sampler.expect("a sampler");
    // Texture n of stage s holds a bit of its own.
    for (at, stage) in stages.into_iter().enumerate() {
        let last = stage == S::MESA_SHADER_FRAGMENT;
        let made = |texel: [u8; 4]| {
            let one = gl.texture(PIPE_TEXTURE_2D, format, [1, 1, 1], 1, 0);
            gl.write(&one, 0, [0, 0, 0, 1, 1, 1], &texel, 4);
            view_of(gl, &one, (PIPE_TEXTURE_2D, format), [0, 0], [0, 0], PLAIN)
        };
        let mut views: Vec<_> = [0, 1]
            .map(|n| {
                let [low, high] = (1u16 << (2 * at + n)).to_le_bytes();
                made([low, high, 0, 0])
            })
            .into();
        if last {
            views.insert(0, made([0, 0, 20, 0]));
            views.push(made([0, 0, 30, 0]));
        }
        let views: Vec<_> = views.iter().map(Some).collect();
        gl.context
            .bind_sampler_states(stage, 0, &vec![Some(&sampler); views.len()]);
        let count = views.len() as u32;
        gl.context
            .set_sampler_views(stage, 0, count, 0, Some(&views));
        for slot in [0, 1] {
            let bytes = [1u32, 0, 0, 0].map(u32::to_le_bytes).concat();
            let which = ConstantBuffer {
                buffer: None,
                buffer_offset: 0,
                buffer_size: 16,
                user_buffer: Some(&bytes),
            };
            gl.context.set_constant_buffer(stage, slot, Some(&which));
        }
    }
    let read = "layout(std140) uniform Which { ivec4 which; };
vec2 read() { return texelFetch(two[which.x], ivec2(0), 0).xy + texelFetch(two[which.y], ivec2(0), 0).xy; }";
    let head = format!("#version 410\nuniform sampler2D two[2];\n{read}\n");
    // The fragment program has a texture of its own before the array, and one after it.
    let between = head.replace(
        "uniform sampler2D two[2];",
        "uniform sampler2D one;\nuniform sampler2D two[2];\nuniform sampler2D three;",
    );
    let vertex = format!(
        "{head}flat out vec2 told;
void main() {{ told = read(); gl_Position = vec4(0.0); }}"
    );
    let control = format!(
        "{head}layout(vertices = 1) out;
flat in vec2 told[];
patch out vec2 more;
void main() {{
    more = told[0] + read();
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}}"
    );
    let evaluation = format!(
        "{head}layout(quads, equal_spacing, ccw) in;
patch in vec2 more;
flat out vec2 told;
void main() {{ told = more + read(); gl_Position = vec4(gl_TessCoord.xy * 2.0 - 1.0, 0.0, 1.0); }}"
    );
    let geometry = format!(
        "{head}layout(triangles) in;
layout(triangle_strip, max_vertices = 3) out;
flat in vec2 told[];
flat out vec2 passed;
void main() {{
    vec2 own = told[0] + read();
    for (int i = 0; i < 3; i++) {{ gl_Position = gl_in[i].gl_Position; passed = own; EmitVertex(); }}
}}"
    );
    let fragment = format!(
        "{between}flat in vec2 passed;
layout(location = 0) out vec4 colour;
void main() {{
    vec4 beside = texelFetch(one, ivec2(0), 0) + texelFetch(three, ivec2(0), 0);
    colour = vec4(passed + read(), beside.z, 1.0);
}}"
    );
    gl.program(&Sources {
        vertex: Some(&vertex),
        control: Some(&control),
        evaluation: Some(&evaluation),
        geometry: Some(&geometry),
        fragment: Some(&fragment),
        ..Sources::default()
    });
    gl.draw(&drawn(P::MESA_PRIM_PATCHES), &[(0, 1, 0)]);
    let want = [255, 3, 50, 255].repeat(16);
    near(&gl.texels(&target, 0, 0, 4), &want, "all ten and two");
    gl.ok();
}

/// Each face of a stencil test takes the bits of its own masks, though both have one reference, and none of them where the state
/// culls it; a point and a line are front faces.
fn each_face_keeps_to_its_own_bits_of_the_stencil<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    let both = PIPE_FORMAT_Z32_FLOAT_S8X24_UINT;
    let deep = gl.texture(PIPE_TEXTURE_2D, both, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], Some(&deep));
    gl.vertices(&[], &[]);
    // Triangle 0 covers the left half facing front, triangle 1 the right half facing back; vertex 6 is a pixel's middle of each
    // half, and from it on a line across.
    gl.program(&Sources {
        vertex: Some(
            "#version 330
void main() {
    vec2 at[8] = vec2[](vec2(-1.0, -9.0), vec2(0.0, 0.0), vec2(-1.0, 9.0), vec2(1.0, -9.0), vec2(0.0, 0.0),
                        vec2(1.0, 9.0), vec2(-1.0, -0.25), vec2(1.0, -0.25));
    gl_Position = vec4(at[gl_VertexID], 0.0, 1.0);
}",
        ),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    // Of a triangle's pixels the two in the middle rows nearest its side.
    let (front, back) = (0x0fu8, 0xf0u8);
    for (mode, first, count, cull, left, right) in [
        (P::MESA_PRIM_TRIANGLES, 0, 6, PIPE_FACE_NONE, front, back),
        (P::MESA_PRIM_TRIANGLES, 0, 6, PIPE_FACE_FRONT, 0, back),
        (P::MESA_PRIM_TRIANGLES, 0, 6, PIPE_FACE_BACK, front, 0),
        (P::MESA_PRIM_LINES, 6, 2, PIPE_FACE_FRONT, front, front),
    ] {
        for (reads, references) in [(0xff, [0xffu8, 0xff]), (0xff, [0xff, 0xfe])] {
            gl.context
                .clear(PIPE_CLEAR_STENCIL, 0, 0, None, &[0; 4], 0.0, 0);
            gl.raster_of(|state| (state.cull_face, state.front_ccw) = (cull, 0));
            gl.depth_stencil_of(None, Some(PIPE_FUNC_ALWAYS), |state| {
                for (face, mask) in state.stencil.iter_mut().zip([front, back]) {
                    (face.writemask, face.valuemask) = (mask.into(), reads);
                }
            });
            gl.context.set_stencil_ref(StencilRef {
                ref_value: references,
            });
            gl.draw(&drawn(mode), &[(first, count, 0)]);
            let got = gl.aspect(&deep, 0, 0, 1, true);
            let what = format!("{mode:?} culling {cull}, {references:?}");
            assert_eq!([got[4], got[7]], [left, right], "{what}: {got:?}");
        }
    }
    gl.ok();
}

/// A buffer of more texels than a texture has rows or columns is read to its last.
fn a_long_buffer_of_texels_is_read_to_its_last<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UINT;
    let target = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], None);
    let texels: Vec<u8> = (0..40_000u32).flat_map(u32::to_le_bytes).collect();
    let held = gl.buffer(&texels);
    let whole = view_of(gl, &held, (PIPE_BUFFER, format), [0, 0], [0, 9_999], PLAIN);
    bound_view(gl, &whole, |_| {});
    let places = [0u32, 1, 2_047, 2_048, 16_383, 16_384, 20_000, 39_999];
    over(
        gl,
        "0.0",
        &format!(
            "#version 330
in vec2 pixel;
uniform usamplerBuffer one;
layout(location = 0) out uvec4 colour;
void main() {{
    int at[8] = int[]({});
    colour = texelFetch(one, at[int(pixel.x) + 4 * (int(pixel.y) % 2)]);
}}",
            places.map(|n| n.to_string()).join(", ")
        ),
    );
    square(gl);
    let want = places.map(u32::to_le_bytes).concat().repeat(2);
    assert_eq!(gl.texels(&target, 0, 0, 4), want);
    gl.ok();
}

/// Each stage reads three buffers of texels, each its own, beside a texture it samples.
fn each_stage_reads_three_buffers_of_texels<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    gl.program(&Sources {
        vertex: Some(
            "#version 330
uniform samplerBuffer one, two, three;
uniform sampler2D picture;
out vec2 pixel;
flat out vec4 told;
void main() {
    vec2 at = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    pixel = at * 2.0 + 2.0;
    told = vec4(texelFetch(one, 2).x, texelFetch(two, 2).x, texelFetch(three, 2).x, textureLod(picture, vec2(0.5), 0.0).x);
    gl_Position = vec4(at, 0.0, 1.0);
}",
        ),
        fragment: Some(
            "#version 330
uniform samplerBuffer four, five, six;
uniform sampler2D picture;
in vec2 pixel;
flat in vec4 told;
layout(location = 0) out vec4 colour;
void main() {
    vec4 own = vec4(texelFetch(four, 2).x, texelFetch(five, 2).x, texelFetch(six, 2).x, texture(picture, vec2(0.5)).x);
    colour = pixel.x < 2.0 ? told : own;
}",
        ),
        ..Sources::default()
    });
    let sampler = gl.context.create_sampler_state(&plain_sampler());
    let sampler = sampler.expect("a sampler");
    let mut want = Vec::new();
    for (stage, own) in [(S::MESA_SHADER_VERTEX, 0u8), (S::MESA_SHADER_FRAGMENT, 100)] {
        // Texel n of buffer k of a stage is of 10 k + n + its own number, and the texture of 40 and that.
        let mut views: Vec<_> = (0..3u8)
            .map(|k| {
                let texels: Vec<u8> = (0..4).flat_map(|n| [10 * k + n + own; 4]).collect();
                let held = gl.buffer(&texels);
                view_of(gl, &held, (PIPE_BUFFER, format), [0, 0], [0, 0], PLAIN)
            })
            .collect();
        let picture = gl.target();
        filled(gl, &picture, [40 + own; 4]);
        views.push(view_of(
            gl,
            &picture,
            (PIPE_TEXTURE_2D, format),
            [0, 0],
            [0, 0],
            PLAIN,
        ));
        gl.context
            .bind_sampler_states(stage, 0, &[None, None, None, Some(&sampler)]);
        let views: Vec<_> = views.iter().map(Some).collect();
        gl.context.set_sampler_views(stage, 0, 4, 0, Some(&views));
        want.extend([2 + own, 12 + own, 22 + own, 40 + own].repeat(2));
    }
    square(gl);
    assert_eq!(gl.texels(&target, 0, 0, 4), want.repeat(4));
    gl.ok();
}

/// Each face of a stencil test compares the bits of its own mask, though both have one reference and write alike.
fn each_face_compares_its_own_bits_of_the_stencil<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    let both = PIPE_FORMAT_Z32_FLOAT_S8X24_UINT;
    let deep = gl.texture(PIPE_TEXTURE_2D, both, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], Some(&deep));
    gl.vertices(&[], &[]);
    // Triangle 0 covers the left half facing front, triangle 1 the right half facing back.
    gl.program(&Sources {
        vertex: Some(
            "#version 330
void main() {
    vec2 at[6] = vec2[](vec2(-1.0, -9.0), vec2(0.0, 0.0), vec2(-1.0, 9.0), vec2(1.0, -9.0), vec2(0.0, 0.0),
                        vec2(1.0, 9.0));
    gl_Position = vec4(at[gl_VertexID], 0.0, 1.0);
}",
        ),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    gl.raster_of(|state| (state.cull_face, state.front_ccw) = (PIPE_FACE_NONE, 0));
    // What is held has the lower bits of the reference alone.
    for (masks, [left, right]) in [
        ([0x0f, 0xf0], [0xff, 0x0f]),
        ([0xf0, 0x0f], [0x0f, 0xff]),
        ([0x0f, 0x03], [0xff, 0xff]),
    ] {
        gl.context
            .clear(PIPE_CLEAR_STENCIL, 0, 0, None, &[0; 4], 0.0, 0x0f);
        gl.depth_stencil_of(None, Some(PIPE_FUNC_EQUAL), |state| {
            for (face, mask) in state.stencil.iter_mut().zip(masks) {
                face.valuemask = mask;
            }
        });
        gl.context.set_stencil_ref(StencilRef {
            ref_value: [0xff; 2],
        });
        gl.draw(&drawn(P::MESA_PRIM_TRIANGLES), &[(0, 6, 0)]);
        let got = gl.aspect(&deep, 0, 0, 1, true);
        assert_eq!([got[4], got[7]], [left, right], "{masks:?}: {got:?}");
    }
    gl.ok();
}

/// Integers are taken from the texel a wrap names, or are the border's, of the level the sampler lets the program have.
fn integers_are_wrapped_and_levelled_as_their_sampler_says<B: HostWindows>(gl: &Gl<B>) {
    let word = PIPE_FORMAT_R32G32B32A32_UINT;
    let target = gl.texture(PIPE_TEXTURE_2D, word, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], None);
    let format = PIPE_FORMAT_R8G8B8A8_UINT;
    let texture = gl.texture(PIPE_TEXTURE_2D, format, [4, 4, 1], 3, 0);
    for level in 0..3u32 {
        let side = 4 >> level;
        let texels: Vec<u8> = (0..side * side)
            .flat_map(|n| [(n % side) as u8, (n / side) as u8, level as u8, 200])
            .collect();
        gl.write(&texture, level, [0, 0, 0, side, side, 1], &texels, 4 * side);
    }
    let view = view_of(
        gl,
        &texture,
        (PIPE_TEXTURE_2D, format),
        [0, 2],
        [0, 0],
        PLAIN,
    );
    // Column x is texel 4 x - 6 of level 0's row 1; the upper rows ask for a level.
    over(
        gl,
        "0.0",
        "#version 330
in vec2 pixel;
uniform usampler2D one;
layout(location = 0) out uvec4 colour;
void main() { colour = textureLod(one, vec2(floor(pixel.x) - 1.375, 0.375), floor(pixel.y)); }",
    );
    let border = [77u32, 78, 79, 80];
    for (wrap, texel) in [
        (PIPE_TEX_WRAP_REPEAT, [Some(2u32); 4]),
        (
            PIPE_TEX_WRAP_CLAMP_TO_EDGE,
            [Some(0), Some(0), Some(2), Some(3)],
        ),
        (
            PIPE_TEX_WRAP_MIRROR_REPEAT,
            [Some(2), Some(1), Some(2), Some(1)],
        ),
        (PIPE_TEX_WRAP_CLAMP_TO_BORDER, [None, None, Some(2), None]),
    ] {
        for (least, most) in [(0.0f32, 1000.0f32), (1.0, 1.0)] {
            bound_view(gl, &view, |state| {
                (state.wrap_s, state.wrap_t) = (values::TexWrap(wrap), values::TexWrap(wrap));
                (state.border_color, state.border_color_is_integer) = (border, 1);
                state.min_mip_filter = values::TexMipfilter(PIPE_TEX_MIPFILTER_NEAREST);
                (state.min_lod, state.max_lod) = (least, most);
            });
            square(gl);
            let mut want = Vec::new();
            for y in 0..4u32 {
                let level = (y as f32).clamp(least, most).min(2.0) as u32;
                for texel in texel {
                    want.extend(match texel {
                        Some(x) => [x >> level, 1 >> level, level, 200],
                        None => border,
                    });
                }
            }
            let want: Vec<u8> = want.into_iter().flat_map(u32::to_le_bytes).collect();
            let what = format!("wrap {wrap}, {least} to {most}");
            assert_eq!(gl.texels(&target, 0, 0, 16), want, "{what}");
        }
    }
    gl.ok();
}

/// An image a program only writes, and names no format of, is written in the format it is seen in, of a texture and of a buffer.
fn an_image_without_a_format_is_written_in_its_own<B: HostWindows>(gl: &Gl<B>) {
    let compute = "#version 430
layout(local_size_x = 1) in;
layout(binding = 0) writeonly uniform KIND first;
layout(binding = 1) writeonly uniform KIND second;
void main() {
    int n = int(gl_GlobalInvocationID.x);
    imageStore(first, PLACE, vec4(1.0, 0.5, 0.0, 1.0));
    imageStore(second, PLACE, vec4(0.25, 0.5, 0.75, 1.0));
}";
    let made = |format| {
        let mut template = template_of(PIPE_TEXTURE_2D, [2, 1, 1], 1, format);
        template.bind = PIPE_BIND_SHADER_IMAGE;
        Arc::new(gl.driver.resource_create(&template).expect("a texture"))
    };
    let (bytes, single) = (PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_R32_FLOAT);
    let stage = S::MESA_SHADER_COMPUTE;
    let run = |kind: &str, place: &str, images: &[ImageView<'_, Resource<B>>]| {
        let source = compute.replace("KIND", kind).replace("PLACE", place);
        gl.program(&Sources {
            compute: Some(&source),
            ..Sources::default()
        });
        gl.context.set_shader_images(stage, 0, 2, 0, Some(images));
        gl.context.launch_grid(&GridInfo {
            variable_shared_mem: 0,
            work_dim: 1,
            block: [1; 3],
            last_block: [0; 3],
            grid: [2, 1, 1],
            grid_base: [0; 3],
            indirect: None,
            indirect_offset: 0,
            indirect_stride: 0,
            draw_count: 0,
            indirect_draw_count_offset: 0,
            indirect_draw_count: None,
        });
    };
    let (first, second) = (made(bytes), made(single));
    let image = |of, format| super::seen::image(of, format, (0, 0), [0, 0]);
    run(
        "image2D",
        "ivec2(n, 0)",
        &[image(&first, bytes), image(&second, single)],
    );
    let texel = [255u8, 128, 0, 255];
    near(&gl.texels(&first, 0, 0, 4), &texel.repeat(2), "of bytes");
    assert_eq!(gl.texels(&second, 0, 0, 4), floats(&[0.25, 0.25]));
    // And by a fragment program.
    let shown = gl.target();
    gl.framebuffer(&[&shown], None);
    let drawn_into = [made(bytes), made(single)];
    let fragment = S::MESA_SHADER_FRAGMENT;
    let images = [(&drawn_into[0], bytes), (&drawn_into[1], single)];
    let images = images.map(|(of, format)| super::seen::image(of, format, (0, 0), [0, 0]));
    gl.context
        .set_shader_images(fragment, 0, 2, 0, Some(&images));
    over(
        gl,
        "0.0",
        "#version 430
in vec2 pixel;
layout(binding = 0) writeonly uniform image2D first;
layout(binding = 1) writeonly uniform image2D second;
layout(location = 0) out vec4 colour;
void main() {
    ivec2 at = ivec2(int(pixel.x) % 2, 0);
    imageStore(first, at, vec4(1.0, 0.5, 0.0, 1.0));
    imageStore(second, at, vec4(0.25, 0.5, 0.75, 1.0));
    colour = vec4(1.0);
}",
    );
    square(gl);
    gl.context.set_shader_images(fragment, 0, 0, 2, None);
    let drawn = gl.texels(&drawn_into[0], 0, 0, 4);
    near(&drawn, &texel.repeat(2), "of bytes, drawn");
    let drawn = gl.texels(&drawn_into[1], 0, 0, 4);
    assert_eq!(drawn, floats(&[0.25, 0.25]), "drawn");
    // The second element on of one buffer, and of another.
    let buffers = [16, 24].map(|size| gl.buffer(&vec![9; size]));
    let part = |of, format| super::seen::image(of, format, (0, 0), [4, 8]);
    run(
        "imageBuffer",
        "n",
        &[part(&buffers[0], bytes), part(&buffers[1], single)],
    );
    let held = |of| -> Vec<u8> {
        let numbers = super::streamed::numbers(gl, of);
        numbers.into_iter().flat_map(f32::to_le_bytes).collect()
    };
    let want = [vec![9; 4], texel.repeat(2), vec![9; 4]].concat();
    near(&held(&buffers[0]), &want, "a buffer of bytes");
    let want = [vec![9; 4], floats(&[0.25, 0.25]), vec![9; 12]].concat();
    assert_eq!(held(&buffers[1]), want);
    gl.ok();
}

/// A program that asks a cube of integers for its size alone is told it.
fn a_cube_of_integers_tells_its_size<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UINT;
    let target = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], None);
    let cube = gl.texture(PIPE_TEXTURE_CUBE, format, [8, 8, 6], 3, 0);
    let view = view_of(
        gl,
        &cube,
        (PIPE_TEXTURE_CUBE, format),
        [0, 2],
        [0, 5],
        PLAIN,
    );
    bound_view(gl, &view, |_| {});
    over(
        gl,
        "0.0",
        "#version 330
in vec2 pixel;
uniform usamplerCube one;
layout(location = 0) out uvec4 colour;
void main() { colour = uvec4(uvec2(textureSize(one, int(pixel.x) % 3)), 3u, 4u); }",
    );
    square(gl);
    let row = [8u8, 4, 2, 8].map(|side| [side, side, 3, 4]).concat();
    assert_eq!(gl.texels(&target, 0, 0, 4), row.repeat(4));
    gl.ok();
}

/// Two textures seen each way a program sees one otherwise than the device does are each seen their own: with channels picked, past
/// an edge with a border's colour, by a bias, as integers past an edge, as layers of samples, as numbers of another kind than they
/// hold, and as a buffer's texels.
fn two_textures_of_each_way_are_each_seen_their_own<B: HostWindows>(gl: &Gl<B>) {
    let words = PIPE_FORMAT_R32G32B32A32_UINT;
    let target = gl.texture(PIPE_TEXTURE_2D, words, [SIDE, SIDE, 1], 1, 0);
    let (bytes, whole) = (PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_R8G8B8A8_UINT);
    let samples = [2u32, 3].map(|layers| {
        let array = gl.texture(PIPE_TEXTURE_2D_ARRAY, bytes, [SIDE, SIDE, layers], 1, 4);
        for layer in 0..layers {
            layers_of(gl, &array, None, [layer as u16; 2]);
            let red = f32::from((10 * layers + layer) as u8) / 255.0;
            let colour = [red, 0.0, 0.0, 1.0].map(f32::to_bits);
            gl.context
                .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &colour, 0.0, 0);
        }
        (array, layers)
    });
    // Two levels, of one texel each four times another: the first of 1, 2, 3 and 4 more than ten times the unit.
    let made = |format, unit: u8| {
        let t = gl.texture(PIPE_TEXTURE_2D, format, [2, 2, 1], 2, 0);
        let texel = |level: u8| [1u8, 2, 3, 4].map(|c| 10 * unit + c + 100 * level);
        gl.write(&t, 0, [0, 0, 0, 2, 2, 1], &texel(0).repeat(4), 8);
        gl.write(&t, 1, [0, 0, 0, 1, 1, 1], &texel(1), 4);
        t
    };
    let mut views = Vec::new();
    let mut samplers = Vec::new();
    for unit in 0..8u8 {
        let format = if unit < 6 { bytes } else { whole };
        let channels = match unit {
            0 => [2, 1, 0, 3],
            1 => [3, 0, 2, 1],
            _ => PLAIN,
        };
        let texture = made(format, unit);
        let own = (PIPE_TEXTURE_2D, format);
        views.push(view_of(gl, &texture, own, [0, 1], [0, 0], channels));
        let mut state = plain_sampler();
        let border = [5u8, 6, 7, 8].map(|c| 20 * unit + c);
        match unit {
            2 | 3 => {
                state.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
                state.border_color = border.map(|c| (f32::from(c) / 255.0).to_bits());
            }
            4 => state.lod_bias = 1.0,
            5 => state.lod_bias = 2.0,
            6 | 7 => {
                state.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
                (state.border_color, state.border_color_is_integer) = (border.map(u32::from), 1);
            }
            _ => {}
        }
        samplers.push(gl.context.create_sampler_state(&state).expect("a sampler"));
    }
    for (array, layers) in &samples {
        let own = (PIPE_TEXTURE_2D_ARRAY, bytes);
        views.push(view_of(gl, array, own, [0, 0], [0, layers - 1], PLAIN));
        samplers.push(
            gl.context
                .create_sampler_state(&plain_sampler())
                .expect("a sampler"),
        );
    }
    for unit in [10, 11] {
        let texture = made(bytes, unit);
        views.push(view_of(
            gl,
            &texture,
            (PIPE_TEXTURE_2D, bytes),
            [0, 1],
            [0, 0],
            PLAIN,
        ));
        samplers.push(
            gl.context
                .create_sampler_state(&plain_sampler())
                .expect("a sampler"),
        );
    }
    for unit in [12u8, 13] {
        let texels: Vec<u8> = (0..32).map(|n| 10 * unit + n).collect();
        let held = gl.buffer(&texels);
        views.push(view_of(
            gl,
            &held,
            (PIPE_BUFFER, whole),
            [0, 0],
            [0, 1],
            PLAIN,
        ));
    }
    // Face f of each is of its unit and f.
    for unit in [14u8, 15] {
        let texture = gl.texture(PIPE_TEXTURE_CUBE, whole, [2, 2, 6], 1, 0);
        for face in 0..6u8 {
            let texel = [10 * unit + face, face, 1, 2];
            let area = [0, 0, face.into(), 2, 2, 1];
            gl.write(&texture, 0, area, &texel.repeat(4), 8);
        }
        let own = (PIPE_TEXTURE_CUBE, whole);
        views.push(view_of(gl, &texture, own, [0, 0], [0, 5], PLAIN));
    }
    gl.framebuffer(&[&target], None);
    let fragment = S::MESA_SHADER_FRAGMENT;
    // No sampler is bound with a buffer's texels.
    let cubes = [(); 2].map(|()| {
        let made = gl.context.create_sampler_state(&plain_sampler());
        made.expect("a sampler")
    });
    let bound = samplers.iter().map(Some).chain([None; 2]);
    let bound: Vec<_> = bound.chain(cubes.iter().map(Some)).collect();
    gl.context.bind_sampler_states(fragment, 0, &bound);
    let seen: Vec<_> = views.iter().map(Some).collect();
    let compute = S::MESA_SHADER_COMPUTE;
    for stage in [fragment, compute] {
        gl.context.bind_sampler_states(stage, 0, &bound);
        gl.context.set_sampler_views(stage, 0, 16, 0, Some(&seen));
    }
    let read = |n: usize| match n {
        14 => "vec4(textureLod(t14, vec3(-1.0, 0.1, 0.1), 0.0)) / 255.0".into(),
        15 => "vec4(textureLod(t15, vec3(0.1, 0.1, -1.0), 0.0)) / 255.0".into(),
        0 | 1 => format!("textureLod(t{n}, vec2(0.25), 0.0)"),
        2 | 3 => format!("textureLod(t{n}, vec2(-3.0, 0.5), 0.0)"),
        4 | 5 => format!("textureLod(t{n}, vec2(0.25), {}.0 - 1.0)", 5 - n),
        6 | 7 => format!("vec4(textureLod(t{n}, vec2(-3.0, 0.5), 0.0)) / 255.0"),
        8 | 9 => format!("texelFetch(t{n}, ivec3(1, 1, {}), 2)", n - 7),
        10 | 11 => format!("vec4(texelFetch(t{n}, ivec2(0), 0)) / 255.0"),
        _ => format!("vec4(texelFetch(t{n}, {})) / 255.0", n - 10),
    };
    let declared: String = (0..16)
        .map(|n| {
            let kind = match n {
                6 | 7 | 10 => "usampler2D",
                11 => "isampler2D",
                12 | 13 => "usamplerBuffer",
                8 | 9 => "sampler2DMSArray",
                14 | 15 => "usamplerCube",
                _ => "sampler2D",
            };
            format!("layout(binding = {n}) uniform {kind} t{n};\n")
        })
        .collect();
    let reads: String = (0..16)
        .map(|n| format!("    if (n == {n}) read = {};\n", read(n)))
        .collect();
    over(
        gl,
        "0.0",
        &format!(
            "#version 430
in vec2 pixel;
{declared}layout(location = 0) out uvec4 colour;
void main() {{
    int n = int(pixel.x) + 4 * int(pixel.y);
    vec4 read = vec4(0.0);
{reads}    colour = uvec4(round(read * 255.0));
}}"
        ),
    );
    square(gl);
    let want: [[u32; 4]; 16] = std::array::from_fn(|n| match n as u32 {
        0 => [3, 2, 1, 4],
        1 => [14, 11, 13, 12],
        // A border's colour.
        n @ (2 | 3 | 6 | 7) => [5, 6, 7, 8].map(|c| 20 * n + c),
        // The level the bias takes it to.
        n @ (4 | 5) => [1, 2, 3, 4].map(|c| 10 * n + c + 100),
        8 => [21, 0, 0, 255],
        9 => [32, 0, 0, 255],
        // A texture that is not complete.
        10 | 11 => [0, 0, 0, 1],
        n @ (12 | 13) => [0, 1, 2, 3].map(|c| 10 * n + 4 * (n - 10) + c),
        // The faces to the left and to the back.
        14 => [141, 1, 1, 2],
        _ => [155, 5, 1, 2],
    });
    let want: Vec<u8> = want
        .concat()
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect();
    assert_eq!(gl.texels(&target, 0, 0, 16), want);
    // And by a program that draws nothing.
    let told = gl.texture(PIPE_TEXTURE_2D, words, [SIDE, SIDE, 1], 1, 0);
    gl.program(&Sources {
        compute: Some(&format!(
            "#version 430
layout(local_size_x = 4, local_size_y = 4) in;
layout(rgba32ui, binding = 0) writeonly uniform uimage2D told;
{declared}void main() {{
    int n = int(gl_LocalInvocationIndex);
    vec4 read = vec4(0.0);
{reads}    imageStore(told, ivec2(gl_GlobalInvocationID.xy), uvec4(round(read * 255.0)));
}}"
        )),
        ..Sources::default()
    });
    let image = super::seen::image(&told, words, (0, 0), [0, 0]);
    gl.context
        .set_shader_images(compute, 0, 1, 0, Some(&[image]));
    gl.context.launch_grid(&GridInfo {
        variable_shared_mem: 0,
        work_dim: 2,
        block: [4, 4, 1],
        last_block: [0; 3],
        grid: [1; 3],
        grid_base: [0; 3],
        indirect: None,
        indirect_offset: 0,
        indirect_stride: 0,
        draw_count: 0,
        indirect_draw_count_offset: 0,
        indirect_draw_count: None,
    });
    assert_eq!(gl.texels(&told, 0, 0, 16), want, "dispatched");
    gl.context.set_shader_images(compute, 0, 0, 1, None);
    gl.context.set_sampler_views(compute, 0, 0, 16, None);
    gl.ok();
}

/// A framebuffer of a colour of three layers and a depth of two, or of two and three, has the two: a clear reaches both of each, a
/// primitive goes to the one it names, and the third keeps what it holds.
fn layered_targets_of_unlike_depth_are_drawn_where_both_go<B: HostWindows>(gl: &Gl<B>) {
    for deeper in [false, true] {
        let array = |format, layers| {
            let made = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, layers], 1, 0);
            for layer in 0..layers {
                gl.write(&made, 0, [0, 0, layer, SIDE, SIDE, 1], &[1; 64], 16);
            }
            made
        };
        let layers = if deeper { [2, 3] } else { [3, 2] };
        let colour = array(PIPE_FORMAT_R8G8B8A8_UNORM, layers[0]);
        let depth = array(PIPE_FORMAT_Z32_FLOAT, layers[1]);
        let third = f32::from_le_bytes([1; 4]);
        let surface = |texture: Option<&'_ Held<B>>, last_layer| Surface {
            reference: Reference { count: 0 },
            format: texture.map_or(values::Format(0), |t| t.template.format),
            nr_samples: 0,
            first_layer: 0,
            last_layer,
            level: 0,
            texture: None,
        };
        let mut cbufs: [Surface<'_, Resource<B>>; 8] = std::array::from_fn(|_| surface(None, 0));
        cbufs[0] = Surface {
            texture: Some(&colour),
            ..surface(Some(&colour), layers[0] - 1)
        };
        gl.context.set_framebuffer_state(&FramebufferState {
            width: SIDE,
            height: SIDE,
            layers: 2,
            samples: 0,
            nr_cbufs: 1,
            pls_enabled: false,
            downscale_cbufs: false,
            _pad: 0,
            viewmask: 0,
            cbufs,
            zsbuf: Surface {
                texture: Some(&depth),
                ..surface(Some(&depth), layers[1] - 1)
            },
            resolve: None,
        });
        let grey = [0.2f32; 4].map(f32::to_bits);
        let both = PIPE_CLEAR_COLOR0 | PIPE_CLEAR_DEPTH;
        gl.context.clear(both, 0, 0, None, &grey, 0.75, 0);
        gl.depth_stencil(Some(PIPE_FUNC_LESS), None);
        gl.vertices(&[], &[]);
        gl.program(&Sources {
            vertex: Some("#version 430\nvoid main() { gl_Position = vec4(0.0); }"),
            geometry: Some(
                "#version 430
layout(points) in;
layout(triangle_strip, max_vertices = 4) out;
void main() {
    for (int i = 0; i < 4; i++) {
        gl_Position = vec4(vec2(i & 1, i >> 1) * 2.0 - 1.0, 0.0, 1.0);
        gl_Layer = 1;
        EmitVertex();
    }
}",
            ),
            fragment: Some(WHITE),
            ..Sources::default()
        });
        gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 1, 0)]);
        for (layer, texel, deep) in [(0, 51u8, 0.75f32), (1, 255, 0.5), (2, 1, third)] {
            if layer < layers[0] {
                assert_eq!(
                    gl.texels(&colour, 0, layer, 4),
                    [texel; 64],
                    "layer {layer}"
                );
            }
            if layer < layers[1] {
                let want = floats(&[deep; 16]);
                assert_eq!(gl.texels(&depth, 0, layer, 4), want, "depth {layer}");
            }
        }
    }
    gl.ok();
}

/// Draws into level `level` of `colour`, seen in `format`, and level 0 of `depth`.
fn both_of<B: HostWindows>(
    gl: &Gl<B>,
    (colour, level, format): (&Held<B>, u32, u32),
    depth: Option<&Held<B>>,
    [width, height]: [u16; 2],
) {
    let surface = |texture: Option<&'_ Held<B>>, level| Surface {
        reference: Reference { count: 0 },
        format: texture.map_or(values::Format(0), |t| t.template.format),
        nr_samples: 0,
        first_layer: 0,
        last_layer: 0,
        level,
        texture: None,
    };
    let mut cbufs: [Surface<'_, Resource<B>>; 8] = std::array::from_fn(|_| surface(None, 0));
    cbufs[0] = Surface {
        texture: Some(colour),
        format: values::Format(format),
        ..surface(Some(colour), level)
    };
    gl.context.set_framebuffer_state(&FramebufferState {
        width: width.into(),
        height: height.into(),
        layers: 0,
        samples: 0,
        nr_cbufs: 1,
        pls_enabled: false,
        downscale_cbufs: false,
        _pad: 0,
        viewmask: 0,
        cbufs,
        zsbuf: Surface {
            texture: depth,
            ..surface(depth, 0)
        },
        resolve: None,
    });
}

/// A level a pixel high, its texture's height halved more often than it goes, is as high as a target of one pixel beside it: the
/// device draws into both as they are, and not into one beside a higher. Seen in another format it is too.
fn a_level_a_pixel_high_is_drawn_beside_a_target_of_its_size<B: HostWindows>(gl: &Gl<B>) {
    let own = PIPE_FORMAT_R8G8B8A8_UNORM;
    let fitted = || {
        let counts = gl.driver.shared.backend().slow_paths().counts;
        counts[wcontainers_gpu::slow::SlowPath::AttachmentsFitted as usize]
    };
    for (format, colour) in [
        (own, "vec4 colour;\nvoid main() { colour = vec4(1.0);"),
        (
            PIPE_FORMAT_R8G8B8A8_UINT,
            "uvec4 colour;\nvoid main() { colour = uvec4(255u);",
        ),
    ] {
        for high in [1, 2] {
            let texture = gl.texture(PIPE_TEXTURE_2D, own, [16, 2, 1], 4, 0);
            let deep = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_Z32_FLOAT, [4, high, 1], 1, 0);
            both_of(gl, (&texture, 2, format), Some(&deep), [4, 1]);
            gl.depth_stencil(Some(PIPE_FUNC_ALWAYS), None);
            over(
                gl,
                "0.0",
                &format!("#version 330\nlayout(location = 0) out {colour} }}"),
            );
            let before = fitted();
            square(gl);
            assert_eq!(gl.texels(&texture, 2, 0, 4), [255; 16], "{format}");
            let depths = gl.texels(&deep, 0, 0, 4);
            assert_eq!(depths[..16], floats(&[0.5; 4]), "{format}");
            // Beside a higher one the device draws where both are.
            assert_eq!(fitted() > before, high > 1, "{format}, {high} high");
        }
    }
    gl.ok();
}

/// A vertex program before a geometry program, before tessellation and before both reads each of its attributes, two of one stream
/// and one of another between them, from its own place.
fn a_stage_after_is_given_what_every_attribute_holds<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.context.set_patch_vertices(1);
    let texel = |n: u8| [n, n + 1, n + 2, n + 3];
    let point = |x: f32, first: u8, last: u8| -> Vec<u8> {
        [
            texel(first).to_vec(),
            floats(&[x, -1.0]),
            texel(last).to_vec(),
        ]
        .concat()
    };
    let held = gl.buffer(&[point(9.0, 1, 2), point(-1.0, 10, 20), point(0.0, 30, 40)].concat());
    let other = gl.buffer(&[texel(3), texel(100), texel(150)].concat());
    let unorm = PIPE_FORMAT_R8G8B8A8_UNORM;
    gl.vertices(
        &[(&held, 0, 16), (&other, 0, 4)],
        &[
            (0, 0, unorm, 0),
            (1, 0, unorm, 0),
            (0, 4, PIPE_FORMAT_R32G32_FLOAT, 0),
            (0, 12, unorm, 0),
        ],
    );
    let vertex = "#version 410
layout(location = 0) in vec4 first;
layout(location = 1) in vec4 second;
layout(location = 2) in vec2 at;
layout(location = 3) in vec4 third;
flat out vec4 sum;
void main() { gl_Position = vec4(at, 0.0, 1.0); sum = first + second + third; }";
    let control = "#version 410
layout(vertices = 1) out;
flat in vec4 sum[];
patch out vec4 kept;
void main() {
    gl_out[gl_InvocationID].gl_Position = gl_in[0].gl_Position;
    kept = sum[0];
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}";
    let evaluation = |out: &str| {
        format!(
            "#version 410
layout(quads, equal_spacing, ccw) in;
patch in vec4 kept;
flat out vec4 {out};
void main() {{ {out} = kept; gl_Position = gl_in[0].gl_Position + vec4(gl_TessCoord.xy * vec2(1.0, 2.0), 0.0, 0.0); }}"
        )
    };
    let geometry = |of: &str, count: u32, given: &str, offset: &str| {
        format!(
            "#version 410
layout({of}) in;
layout(triangle_strip, max_vertices = 4) out;
flat in vec4 {given}[];
flat out vec4 told;
void main() {{
    for (int i = 0; i < {count}; i++) {{ told = {given}[0]; gl_Position = {offset}; EmitVertex(); }}
}}"
        )
    };
    let square_of = geometry(
        "points",
        4,
        "sum",
        "gl_in[0].gl_Position + vec4(vec2(i & 1, i >> 1) * vec2(1.0, 2.0), 0.0, 0.0)",
    );
    let passed = geometry("triangles", 3, "sent", "gl_in[i].gl_Position");
    let [alone, before] = ["told", "sent"].map(evaluation);
    for (mode, control, evaluation, geometry) in [
        (P::MESA_PRIM_POINTS, None, None, Some(&square_of)),
        (P::MESA_PRIM_PATCHES, Some(control), Some(&alone), None),
        (
            P::MESA_PRIM_PATCHES,
            Some(control),
            Some(&before),
            Some(&passed),
        ),
    ] {
        gl.program(&Sources {
            vertex: Some(vertex),
            control,
            evaluation: evaluation.map(String::as_str),
            geometry: geometry.map(String::as_str),
            fragment: Some(
                "#version 410
flat in vec4 told;
layout(location = 0) out vec4 colour;
void main() { colour = told; }",
            ),
            ..Sources::default()
        });
        filled(gl, &target, [0; 4]);
        gl.draw(&drawn(mode), &[(1, 2, 0)]);
        let sum = |a: u8, b: u8, c: u8| [0u8, 3, 6, 9].map(|more| a + b + c + more);
        let (left, right) = (sum(10, 100, 20), sum(30, 150, 40));
        let row = [left, left, right, right].concat();
        let what = format!("{mode:?}, geometry {}", geometry.is_some());
        near(&gl.texels(&target, 0, 0, 4), &row.repeat(4), &what);
    }
    gl.ok();
}

/// A texture that the vertex program alone reads through a copy, seen in another format or as a buffer's texels, is copied after the
/// draws before it, whose pass is open until then.
fn a_vertex_programs_texture_is_copied_after_the_draws_before<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let (word, bytes) = (PIPE_FORMAT_R32_UINT, PIPE_FORMAT_R8G8B8A8_UNORM);
    let texture = gl.texture(PIPE_TEXTURE_2D, word, [2, 2, 1], 1, 0);
    let texels = [50u8, 60, 70, 80].repeat(4);
    gl.write(&texture, 0, [0, 0, 0, 2, 2, 1], &texels, 8);
    let held = gl.buffer(&texels);
    let seen = [
        (
            &texture,
            (PIPE_TEXTURE_2D, bytes),
            "sampler2D",
            "ivec2(1), 0",
        ),
        (&held, (PIPE_BUFFER, bytes), "samplerBuffer", "1"),
    ];
    for (of, kind, sampler, place) in seen {
        filled(gl, &target, [0; 4]);
        over(gl, "0.0", WHITE);
        square(gl);
        gl.program(&Sources {
            vertex: Some(&format!(
                "#version 330
uniform {sampler} one;
flat out vec4 told;
void main() {{
    told = texelFetch(one, {place});
    gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * vec2(1.0, 2.0) - 1.0, 0.0, 1.0);
}}"
            )),
            fragment: Some(
                "#version 330
flat in vec4 told;
layout(location = 0) out vec4 colour;
void main() { colour = told; }",
            ),
            ..Sources::default()
        });
        let view = view_of(gl, of, kind, [0, 0], [0, 0], PLAIN);
        let plain = gl.context.create_sampler_state(&plain_sampler());
        let plain = plain.expect("a sampler");
        let vertex = S::MESA_SHADER_VERTEX;
        gl.context.bind_sampler_states(vertex, 0, &[Some(&plain)]);
        gl.context
            .set_sampler_views(vertex, 0, 1, 0, Some(&[Some(&view)]));
        square(gl);
        let row = [[50, 60, 70, 80], [50, 60, 70, 80], [255; 4], [255; 4]].concat();
        near(&gl.texels(&target, 0, 0, 4), &row.repeat(4), sampler);
    }
    gl.ok();
}

/// What is written into a texture between two draws into it, seen in another format than its own, stays beside what the second
/// draws, and is what it blends with.
fn a_target_seen_in_another_format_keeps_what_is_written_between_draws<B: HostWindows>(gl: &Gl<B>) {
    // Three at once, each its own.
    let word = PIPE_FORMAT_R32_UINT;
    let three = [(); 3].map(|()| gl.texture(PIPE_TEXTURE_2D, word, [SIDE, SIDE, 1], 1, 0));
    let surface = |texture: Option<&'_ Held<B>>| Surface {
        reference: Reference { count: 0 },
        format: values::Format(if texture.is_some() {
            PIPE_FORMAT_R8G8B8A8_UNORM
        } else {
            0
        }),
        nr_samples: 0,
        first_layer: 0,
        last_layer: 0,
        level: 0,
        texture: None,
    };
    let mut cbufs: [Surface<'_, Resource<B>>; 8] = std::array::from_fn(|_| surface(None));
    for (surface_of, texture) in cbufs.iter_mut().zip(&three) {
        *surface_of = Surface {
            texture: Some(texture),
            ..surface(Some(texture))
        };
    }
    gl.context.set_framebuffer_state(&FramebufferState {
        width: SIDE,
        height: SIDE,
        layers: 0,
        samples: 0,
        nr_cbufs: 3,
        pls_enabled: false,
        downscale_cbufs: false,
        _pad: 0,
        viewmask: 0,
        cbufs,
        zsbuf: surface(None),
        resolve: None,
    });
    gl.blend(0xf, true);
    over(
        gl,
        "0.0",
        "#version 330
layout(location = 0) out vec4 a;
layout(location = 1) out vec4 b;
layout(location = 2) out vec4 c;
void main() { a = vec4(0.2); b = vec4(0.4); c = vec4(0.6); }",
    );
    for held in [10u8, 20] {
        for (n, texture) in three.iter().enumerate() {
            gl.write(
                texture,
                0,
                [0, 0, 0, SIDE, SIDE, 1],
                &[held + n as u8; 64],
                16,
            );
        }
        square(gl);
        for (n, texture) in three.iter().enumerate() {
            let want = held + n as u8 + 51 * (n as u8 + 1);
            let what = format!("target {n} over {held}");
            near(&gl.texels(texture, 0, 0, 4), &[want; 64], &what);
        }
    }
    gl.blend(0xf, false);
    let texture = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_R32_UINT, [SIDE, SIDE, 1], 1, 0);
    let whole = [0, 0, 0, SIDE, SIDE, 1];
    gl.write(&texture, 0, whole, &[10; 64], 16);
    both_of(gl, (&texture, 0, PIPE_FORMAT_R8G8B8A8_UNORM), None, [4, 4]);
    gl.blend(0xf, true);
    over(
        gl,
        "0.0",
        "#version 330
layout(location = 0) out vec4 colour;
void main() { colour = vec4(0.2); }",
    );
    square(gl);
    near(&gl.texels(&texture, 0, 0, 4), &[61; 64], "the first draw");
    gl.write(&texture, 0, whole, &[30; 64], 16);
    square(gl);
    near(&gl.texels(&texture, 0, 0, 4), &[81; 64], "the second");
    gl.ok();
}

/// A program fetches a target whose level is a pixel high, each pixel its own.
fn a_target_a_pixel_wide_is_fetched<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let texture = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [16, 2, 2], 3, 0);
    // Level 2 is of four texels by one.
    let texels: Vec<u8> = (0..4u8).flat_map(|n| [50 * n, 10, 20, 255]).collect();
    gl.write(&texture, 2, [0, 0, 1, 4, 1, 1], &texels, 16);
    gl.write(&texture, 2, [0, 0, 0, 4, 1, 1], &[3; 16], 16);
    let surface = |texture: Option<&'_ Held<B>>| Surface {
        reference: Reference { count: 0 },
        format: values::Format(if texture.is_some() { format } else { 0 }),
        nr_samples: 0,
        first_layer: 1,
        last_layer: 1,
        level: 2,
        texture: None,
    };
    let mut cbufs: [Surface<'_, Resource<B>>; 8] = std::array::from_fn(|_| surface(None));
    cbufs[0] = Surface {
        texture: Some(&texture),
        ..surface(Some(&texture))
    };
    gl.context.set_framebuffer_state(&FramebufferState {
        width: 4,
        height: 1,
        layers: 0,
        samples: 0,
        nr_cbufs: 1,
        pls_enabled: false,
        downscale_cbufs: false,
        _pad: 0,
        viewmask: 0,
        cbufs,
        zsbuf: surface(None),
        resolve: None,
    });
    over(
        gl,
        "0.0",
        "#version 330
#extension GL_EXT_shader_framebuffer_fetch_non_coherent : require
layout(noncoherent, location = 0) inout vec4 colour;
void main() { colour = colour.gbra; }",
    );
    square(gl);
    let want: Vec<u8> = (0..4u8).flat_map(|n| [10, 20, 50 * n, 255]).collect();
    near(&gl.texels(&texture, 2, 1, 4), &want, "turned");
    assert_eq!(gl.texels(&texture, 2, 0, 4), [3; 16]);
    gl.ok();
}

/// Before the size of a patch is set none is drawn, and of fewer vertices than it none.
fn patches_are_of_the_size_that_is_set<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    let way = super::ways::bound(gl, "by tessellation");
    gl.context.set_patch_vertices(0);
    for (size, count, draws) in [(0, 3, false), (2, 1, false), (1, 1, true)] {
        gl.context.set_patch_vertices(size);
        gl.draw(&drawn(way.mode), &[(3, count, 0)]);
        let got = gl.texels(&target, 0, 0, 4);
        let want = [0, 0, 0, if draws { 60 } else { 0 }];
        let reds = [got[0], got[4], got[8], got[12]];
        assert_eq!(reds, want, "{count} vertices in patches of {size}");
    }
    gl.ok();
}

/// Programs compiled each by itself are drawn together: each input the one before writes nothing to is some value, and every other
/// is its own, a point's coordinate too.
fn programs_compiled_apart_meet<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some(
            "#version 430
layout(location = 0) out vec4 given;
void main() {
    given = vec4(0.2, 0.4, 0.0, 0.0);
    gl_Position = vec4(0.0, 0.0, 0.0, 1.0);
    gl_PointSize = 4.0;
}",
        ),
        ..Sources::default()
    });
    gl.program(&Sources {
        fragment: Some(
            "#version 430
layout(location = 0) in vec4 given;
layout(location = 3) in vec4 unwritten;
layout(location = 5) in vec2 later;
layout(location = 0) out vec4 colour;
void main() {
    vec2 at = gl_PointCoord;
    colour = vec4(given.xy, at.x > 0.5 ? 1.0 : 0.0, 1.0);
    if (unwritten.x + later.y > 5e30) colour = vec4(0.0);
}",
        ),
        ..Sources::default()
    });
    gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 1, 0)]);
    let row = [
        [51, 102, 0, 255],
        [51, 102, 0, 255],
        [51, 102, 255, 255],
        [51, 102, 255, 255],
    ];
    near(
        &gl.texels(&target, 0, 0, 4),
        &row.concat().repeat(4),
        "a point",
    );
    gl.ok();
}

/// What a cube or a list of cubes is seen through in another format than its own is a texture of cubes, as each device asks of one.
fn a_cube_seen_in_another_format_is_copied_as_a_cube<B: HostWindows>(gl: &Gl<B>) {
    for (cube, layers) in [(PIPE_TEXTURE_CUBE, 6u32), (PIPE_TEXTURE_CUBE_ARRAY, 12)] {
        let held = gl.texture(cube, PIPE_FORMAT_R32_UINT, [4, 4, layers], 2, 0);
        let seen = (cube, PIPE_FORMAT_R8G8B8A8_UNORM);
        let view = view_of(gl, &held, seen, [0, 1], [0, layers - 1], PLAIN);
        assert!(view.copies());
        assert_eq!(view.view().err(), None, "{layers} layers");
        gl.ok();
    }
}
