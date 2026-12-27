//! What a program is given of a binding that is not as it reads it: a texture of another kind of value, a layer of samples,
//! an image it changes at once from many invocations, and a block larger than what is bound to it.

use super::seen::{image, run};
use super::settings::{near, over, square};
use super::stages::{PLAIN, plain_sampler, view_of};
use super::*;

on_each_device! {
    a_block_longer_than_its_range_reads_zeros_past_it
    a_range_of_constants_that_ends_in_a_word_is_read_to_the_last_whole_one;
    a_texture_of_another_kind_reads_as_none
    a_vertex_programs_block_stands_beside_the_streams_it_fetches
    each_layer_of_samples_is_read_by_its_number
    an_image_changed_at_once_keeps_every_change;
    a_texture_of_another_kind_reads_as_none
    each_layer_of_samples_is_read_by_its_number
    an_image_changed_at_once_keeps_every_change
}

/// A program that samples a texture as numbers of a kind it does not hold is given an incomplete texture's, nought and an alpha
/// of one, whatever kind of texture it is, and of samples nought alone; one that samples what it holds is given its texels.
fn a_texture_of_another_kind_reads_as_none<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let (flat, array, volume) = (PIPE_TEXTURE_2D, PIPE_TEXTURE_2D_ARRAY, PIPE_TEXTURE_3D);
    let (cube, cubes) = (PIPE_TEXTURE_CUBE, PIPE_TEXTURE_CUBE_ARRAY);
    let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
    let sampler = gl
        .context
        .create_sampler_state(&plain_sampler())
        .expect("a sampler");
    gl.context
        .bind_sampler_states(fragment, 0, &[Some(&sampler)]);
    let formats = [
        (PIPE_FORMAT_R8G8B8A8_UNORM, "", 255.0),
        (PIPE_FORMAT_R8G8B8A8_UINT, "u", 1.0),
        (PIPE_FORMAT_R8G8B8A8_SINT, "i", 1.0),
    ];
    for (texture, size, name, place) in [
        (
            flat,
            [2, 2, 1],
            "sampler2D",
            "textureLod(s, vec2(0.75, 0.25), 0.0)",
        ),
        (
            array,
            [2, 2, 3],
            "sampler2DArray",
            "textureLod(s, vec3(0.75, 0.25, 2.0), 0.0)",
        ),
        (
            volume,
            [2, 2, 2],
            "sampler3D",
            "textureLod(s, vec3(0.75), 0.0)",
        ),
        (
            cube,
            [2, 2, 6],
            "samplerCube",
            "textureLod(s, vec3(-1.0, 0.1, 0.1), 0.0)",
        ),
        (
            cubes,
            [2, 2, 12],
            "samplerCubeArray",
            "textureLod(s, vec4(-1.0, 0.1, 0.1, 1.0), 0.0)",
        ),
    ] {
        for (held, _, whole) in formats {
            let t = gl.texture(texture, held, size, 1, 0);
            for layer in 0..size[2] {
                gl.write(
                    &t,
                    0,
                    [0, 0, layer, 2, 2, 1],
                    &[10, 20, 30, 40].repeat(4),
                    8,
                );
            }
            let layers = if texture == volume { 0 } else { size[2] - 1 };
            let view = view_of(gl, &t, (texture, held), [0, 0], [0, layers], PLAIN);
            gl.context
                .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(&view)]));
            for (read, prefix, _) in formats {
                over(
                    gl,
                    "0.0",
                    &format!(
                        "#version 400
uniform {prefix}{name} s;
layout(location = 0) out vec4 colour;
void main() {{ colour = vec4({place}) * {} / 255.0; }}",
                        if read == held { whole } else { 255.0 },
                    ),
                );
                square(gl);
                let want = if read == held {
                    [10, 20, 30, 40]
                } else {
                    [0, 0, 0, 255]
                };
                let what = format!("{prefix}{name} of format {held}");
                near(&gl.texels(&target, 0, 0, 4), &want.repeat(16), &what);
            }
        }
    }
    let samples = gl.texture(flat, PIPE_FORMAT_R8G8B8A8_UNORM, [SIDE, SIDE, 1], 1, 4);
    gl.framebuffer(&[&samples], None);
    let colour = [0.2f32, 0.4, 0.6, 0.8].map(f32::to_bits);
    gl.context
        .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &colour, 0.0, 0);
    gl.framebuffer(&[&target], None);
    let view = view_of(
        gl,
        &samples,
        (flat, samples.template.format.0),
        [0, 0],
        [0, 0],
        PLAIN,
    );
    gl.context
        .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(&view)]));
    for (prefix, want) in [("", [51, 102, 153, 204]), ("u", [0; 4]), ("i", [0; 4])] {
        over(
            gl,
            "0.0",
            &format!(
                "#version 400
uniform {prefix}sampler2DMS s;
layout(location = 0) out vec4 colour;
void main() {{ colour = vec4(texelFetch(s, ivec2(1, 2), 3)); }}"
            ),
        );
        square(gl);
        let what = format!("{prefix}sampler2DMS");
        near(&gl.texels(&target, 0, 0, 4), &want.repeat(16), &what);
    }
    gl.ok();
}

/// A program reads the samples of the layer it numbers, from the view's first, of an array of layers of samples; one of integers
/// where the array holds them.
fn each_layer_of_samples_is_read_by_its_number<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
    let sampler = gl
        .context
        .create_sampler_state(&plain_sampler())
        .expect("a sampler");
    gl.context
        .bind_sampler_states(fragment, 0, &[Some(&sampler)]);
    let array = PIPE_TEXTURE_2D_ARRAY;
    let samples = gl.texture(array, PIPE_FORMAT_R8G8B8A8_UNORM, [SIDE, SIDE, 4], 1, 4);
    for layer in 0..4 {
        super::primitives::layers_of(gl, &samples, None, [layer; 2]);
        let colour = [0.2 * f32::from(layer + 1), 0.0, 0.0, 1.0].map(f32::to_bits);
        gl.context
            .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &colour, 0.0, 0);
    }
    gl.framebuffer(&[&target], None);
    // As numbers of another kind every layer reads as none, of each of two arrays.
    let of = (array, samples.template.format.0);
    let view = view_of(gl, &samples, of, [0, 0], [0, 3], PLAIN);
    gl.context
        .bind_sampler_states(fragment, 0, &[Some(&sampler); 2]);
    gl.context
        .set_sampler_views(fragment, 0, 2, 0, Some(&[Some(&view); 2]));
    over(
        gl,
        "0.0",
        "#version 400
in vec2 pixel;
uniform usampler2DMSArray s;
uniform isampler2DMSArray t;
layout(location = 0) out vec4 colour;
void main() {
    uvec4 read = texelFetch(s, ivec3(1, 2, int(pixel.x)), 2);
    ivec4 other = texelFetch(t, ivec3(1, 2, int(pixel.x)), 2);
    colour = read == uvec4(0u) && other == ivec4(0) ? vec4(1.0) : vec4(0.0);
}",
    );
    square(gl);
    assert_eq!(gl.texels(&target, 0, 0, 4), [255; 64], "of another kind");
    for [first, last] in [[0, 3], [1, 2], [3, 3]] {
        let of = (array, samples.template.format.0);
        let view = view_of(gl, &samples, of, [0, 0], [first, last], PLAIN);
        gl.context
            .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(&view)]));
        // Each column of the picture reads the layer of its number, those there are.
        let source = format!(
            "#version 400
in vec2 pixel;
uniform sampler2DMSArray s;
layout(location = 0) out vec4 colour;
void main() {{
    int layer = min(int(pixel.x), {});
    colour = texelFetch(s, ivec3(1, 2, layer), 2);
}}",
            last - first
        );
        over(gl, "0.0", &source);
        square(gl);
        let row = (0..4u32).map(|x| [51 * (first + x.min(last - first) + 1) as u8, 0, 0, 255]);
        let row: Vec<u8> = row.collect::<Vec<_>>().concat();
        near(
            &gl.texels(&target, 0, 0, 4),
            &row.repeat(4),
            &format!("layers {first} to {last}"),
        );
    }
    // An array of one layer has that one.
    let one = gl.texture(array, samples.template.format.0, [SIDE, SIDE, 1], 1, 4);
    super::primitives::layers_of(gl, &one, None, [0; 2]);
    let colour = [0.6f32, 0.0, 0.0, 1.0].map(f32::to_bits);
    gl.context
        .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &colour, 0.0, 0);
    gl.framebuffer(&[&target], None);
    let of = (array, one.template.format.0);
    let view = view_of(gl, &one, of, [0, 0], [0, 0], PLAIN);
    gl.context
        .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(&view)]));
    over(
        gl,
        "0.0",
        "#version 400
uniform sampler2DMSArray s;
layout(location = 0) out vec4 colour;
void main() { colour = texelFetch(s, ivec3(1, 2, 0), 2); }",
    );
    square(gl);
    let want = [153, 0, 0, 255].repeat(16);
    near(&gl.texels(&target, 0, 0, 4), &want, "an array of one");
    gl.ok();
}

/// A vertex program that fetches a stream itself, for which the driver keeps constants of its own, reads all of its block, longer
/// than those, beside it.
fn a_vertex_programs_block_stands_beside_the_streams_it_fetches<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(
            "#version 330
layout(location = 0) in vec2 at;
layout(std140) uniform Shades { vec4 shades[6]; };
out vec4 shade;
void main() { gl_Position = vec4(at, 0.0, 1.0); shade = shades[0] + shades[5]; }",
        ),
        fragment: Some(
            "#version 330
in vec4 shade;
layout(location = 0) out vec4 colour;
void main() { colour = shade; }",
        ),
        ..Sources::default()
    });
    // From no place a device fetches at.
    let corners = floats(&[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    let held = gl.buffer(&[&[0u8; 3][..], &corners, &[0]].concat());
    gl.vertices(&[(&held, 3, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
    let shades: Vec<f32> = (0..6)
        .flat_map(|n| [0.1 * n as f32, 0.2, 0.0, 0.5])
        .collect();
    let shades = floats(&shades);
    let given = ConstantBuffer {
        buffer: None,
        buffer_offset: 0,
        buffer_size: 96,
        user_buffer: Some(&shades),
    };
    let vertex = values::MesaShaderStage::MESA_SHADER_VERTEX;
    // Which slot the block has is Mesa's to say.
    for slot in [0, 1] {
        gl.context.set_constant_buffer(vertex, slot, Some(&given));
    }
    gl.draw(&drawn(values::MesaPrim::MESA_PRIM_TRIANGLES), &[(0, 3, 0)]);
    near(
        &gl.texels(&target, 0, 0, 4),
        &[128, 102, 0, 255].repeat(16),
        "a shade",
    );
    gl.ok();
}

/// Many invocations that change one texel of an image at once each leave their change in it, of the level, the layers or the
/// slice named, for each operation there is; the texels beside it stay.
fn an_image_changed_at_once_keeps_every_change<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R32_UINT;
    let word = |v: u32| v.to_le_bytes();
    // Eight invocations, four a texel of two: 1 + n of each n is added, or its bit set, or the largest kept.
    for (operation, first, second) in [
        (
            "imageAtomicAdd(p, AT, 1u + n)",
            100 + 1 + 3 + 5 + 7,
            100 + 2 + 4 + 6 + 8,
        ),
        (
            "imageAtomicOr(p, AT, 256u << n)",
            100 + 256 * (1 + 4 + 16 + 64),
            100 + 256 * (2 + 8 + 32 + 128),
        ),
        ("imageAtomicMax(p, AT, 200u + n)", 206, 207),
        ("imageAtomicExchange(p, AT, 9u)", 9, 9),
    ] {
        for (kind, target, size, at, layers, changed) in [
            (
                "uimage2D",
                PIPE_TEXTURE_2D,
                [8, 8, 1],
                "ivec2(n % 2u, 1)",
                [0, 0],
                0,
            ),
            (
                "uimage2D",
                PIPE_TEXTURE_2D_ARRAY,
                [8, 8, 5],
                "ivec2(n % 2u, 1)",
                [3, 3],
                3,
            ),
            (
                "uimage2D",
                PIPE_TEXTURE_3D,
                [8, 8, 8],
                "ivec2(n % 2u, 1)",
                [2, 2],
                2,
            ),
            (
                "uimage2DArray",
                PIPE_TEXTURE_2D_ARRAY,
                [8, 8, 5],
                "ivec3(n % 2u, 1, 1)",
                [2, 4],
                3,
            ),
            (
                "uimage3D",
                PIPE_TEXTURE_3D,
                [8, 8, 8],
                "ivec3(n % 2u, 1, 2)",
                [0, 3],
                2,
            ),
        ] {
            let t = gl.texture(target, format, size, 2, 0);
            let depth = if target == PIPE_TEXTURE_3D {
                4
            } else {
                size[2]
            };
            for z in 0..depth {
                gl.write(&t, 1, [0, 0, z, 4, 4, 1], &word(100).repeat(16), 16);
            }
            let source = format!(
                "#version 430
layout(local_size_x = 4) in;
layout(r32ui, binding = 0) uniform {kind} p;
void main() {{ uint n = gl_GlobalInvocationID.x; {}; }}",
                operation.replace("AT", at)
            );
            let mut view = image(&t, format, (layers[0], 1), [0, 0]);
            view.u.tex.last_layer = layers[1];
            view.u.tex.single_layer_view = kind == "uimage2D";
            run(gl, &source, view);
            for z in 0..depth {
                let mut want = word(100).repeat(16);
                if z == changed {
                    want[16..20].copy_from_slice(&word(first));
                    want[20..24].copy_from_slice(&word(second));
                }
                let got = gl.texels(&t, 1, z, 4);
                assert_eq!(got, want, "{operation} of {kind}, {z}");
            }
        }
    }
    gl.ok();
}

/// Constants whose range ends within a word are read to the last whole one, and as nought past it.
fn a_range_of_constants_that_ends_in_a_word_is_read_to_the_last_whole_one<B: HostWindows>(
    gl: &Gl<B>,
) {
    let format = PIPE_FORMAT_R32G32B32A32_FLOAT;
    let target = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], None);
    over(
        gl,
        "0.0",
        "#version 400
layout(std140) uniform Given { vec4 given[2]; };
layout(location = 0) out vec4 colour;
void main() { colour = vec4(given[0].x, given[1].y, given[1].z, given[1].w); }",
    );
    let numbers: Vec<f32> = (1..9).map(|n| n as f32).collect();
    let bytes = floats(&numbers);
    for (length, want) in [
        (32, [1.0f32, 6.0, 7.0, 8.0]),
        (30, [1.0, 6.0, 7.0, 0.0]),
        (27, [1.0, 6.0, 0.0, 0.0]),
    ] {
        let held = gl.buffer(&bytes[..length]);
        for slot in [0, 1] {
            let given = ConstantBuffer {
                buffer: Some(&held),
                buffer_offset: 0,
                buffer_size: length as u32,
                user_buffer: None,
            };
            let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
            gl.context.set_constant_buffer(fragment, slot, Some(&given));
        }
        square(gl);
        assert_eq!(
            gl.texels(&target, 0, 0, 16),
            floats(&want).repeat(16),
            "{length} bytes"
        );
    }
    gl.ok();
}

/// A block of constants longer than the bytes or the range bound to it reads those, and zeros past the end of what holds them;
/// so does one nothing is bound to, or a range that starts at its buffer's end or past it. Of more bytes than it holds it reads
/// its own. Draws of such blocks go one after another in the same pass.
fn a_block_longer_than_its_range_reads_zeros_past_it<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    over(
        gl,
        "0.0",
        "#version 400
in vec2 pixel;
layout(std140) uniform First { vec4 first[4]; };
layout(std140) uniform Second { vec4 second[4]; };
layout(location = 0) out vec4 colour;
void main() {
    colour = (pixel.y < 2.0 ? first : second)[int(pixel.x)];
    // Nought in every bit, or a texel whose alpha is one.
    if (colour.a != 1.0 && floatBitsToUint(colour) != uvec4(0u)) colour = vec4(0.5);
}",
    );
    let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
    let texel = |n: u32| [n as f32 / 255.0, 0.0, 0.0, 1.0];
    let floats_from =
        |n: u32, count: u32| floats(&(n..n + count).map(texel).collect::<Vec<_>>().concat());
    // Eighteen of them, the first of the last two at the alignment every device takes.
    let held = gl.buffer(&floats_from(100, 18));
    let memory = floats_from(50, 6);
    // One that ends where the next may start.
    let short = gl.buffer(&floats_from(150, 16));
    let past = |offset| ConstantBuffer {
        buffer: Some(&short),
        buffer_offset: offset,
        buffer_size: 64,
        user_buffer: None,
    };
    let range = |from: u32, bytes: u32| ConstantBuffer {
        buffer: Some(&held),
        buffer_offset: from,
        buffer_size: bytes,
        user_buffer: None,
    };
    let bytes = |count: usize| ConstantBuffer {
        buffer: None,
        buffer_offset: 0,
        buffer_size: 16 * count as u32,
        user_buffer: Some(&memory[..16 * count]),
    };
    let none = || [0u8; 4];
    let row = |from: u8, count: usize| -> Vec<u8> {
        let of = |n: usize| {
            if n < count {
                [from + n as u8, 0, 0, 255]
            } else {
                none()
            }
        };
        (0..4).map(of).collect::<Vec<_>>().concat()
    };
    let grown = || {
        let counts = gl.driver.shared.backend().slow_paths().counts;
        counts[wcontainers_gpu::slow::SlowPath::ConstantBufferGrown as usize]
    };
    // Exactly as long as the block.
    let exact = gl.buffer(&floats_from(100, 4));
    let exact = ConstantBuffer {
        buffer: Some(&exact),
        buffer_offset: 0,
        buffer_size: 64,
        user_buffer: None,
    };
    for slot in 0..3 {
        gl.context.set_constant_buffer(fragment, slot, Some(&exact));
    }
    let before = grown();
    square(gl);
    assert_eq!(gl.texels(&target, 0, 0, 4), row(100, 4).repeat(4));
    assert_eq!(grown(), before, "a block as long as its buffer");
    // One of seventeen, the last where the next may start.
    let tail = gl.buffer(&floats_from(200, 17));
    let last = ConstantBuffer {
        buffer: Some(&tail),
        buffer_offset: 256,
        buffer_size: 64,
        user_buffer: None,
    };
    for (first, second, rows) in [
        // Both longer than what is left of their buffers.
        (Some(range(256, 32)), Some(last), [row(116, 2), row(216, 1)]),
        (
            Some(range(0, 64)),
            Some(bytes(3)),
            [row(100, 4), row(50, 3)],
        ),
        (
            Some(range(256, 32)),
            Some(range(0, 64)),
            [row(116, 2), row(100, 4)],
        ),
        (
            Some(range(256, 16)),
            Some(bytes(1)),
            [row(116, 1), row(50, 1)],
        ),
        (None, Some(range(256, 64)), [row(0, 0), row(116, 2)]),
        (Some(bytes(2)), None, [row(50, 2), row(0, 0)]),
        (Some(past(256)), Some(bytes(6)), [row(0, 0), row(50, 4)]),
        (Some(past(512)), Some(bytes(4)), [row(0, 0), row(50, 4)]),
    ] {
        // Which slot each block has is Mesa's to say: after that of the program's plain uniforms, or first where it has none, and
        // either before the other.
        let mut seen = Vec::new();
        for slots in [[0, 1], [1, 0], [1, 2], [2, 1]] {
            for slot in 0..3 {
                gl.context.set_constant_buffer(fragment, slot, None);
            }
            for (slot, block) in slots.into_iter().zip([&first, &second]) {
                gl.context
                    .set_constant_buffer(fragment, slot, block.as_ref());
            }
            square(gl);
            square(gl);
            seen.push(gl.texels(&target, 0, 0, 4));
        }
        let want = [rows[0].repeat(2), rows[1].repeat(2)].concat();
        assert!(seen.contains(&want), "{seen:?}, not {want:?}");
    }
    gl.ok();
}
