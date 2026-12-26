//! Textures seen in other formats than their own, drawn into, sampled, loaded and stored; draws by every way their vertices are
//! named; what a program gives that its targets do not take; and blits between kinds, on WebGPU.

use super::settings::{filled, near, over, square};
use super::stages::{PLAIN, plain_sampler, view_of};
use super::*;

on_each_device! {
    a_texture_seen_in_another_format_gives_its_bits;
    a_target_seen_in_another_format_takes_its_values
    an_image_of_another_format_keeps_the_textures_bits
    each_range_of_a_draw_starts_where_it_says
    a_programs_outputs_meet_the_targets_there_are
    patches_are_cut_as_their_levels_say
    a_blit_keeps_integers_and_copies_bits_between_like_formats
}

/// Draws into level and layer nought of `texture` in `format` from now on, and into nothing else.
fn into<B: HostWindows>(gl: &Gl<B>, texture: &Held<B>, format: u32) {
    let surface = |format: u32| Surface {
        reference: Reference { count: 0 },
        format: values::Format(format),
        nr_samples: 0,
        first_layer: 0,
        last_layer: 0,
        level: 0,
        texture: None,
    };
    let mut cbufs = std::array::from_fn(|n| surface(if n == 0 { format } else { 0 }));
    cbufs[0].texture = Some(texture);
    gl.context.set_framebuffer_state(&FramebufferState {
        width: SIDE,
        height: SIDE,
        layers: 0,
        samples: 0,
        nr_cbufs: 1,
        pls_enabled: false,
        downscale_cbufs: false,
        _pad: 0,
        viewmask: 0,
        cbufs,
        zsbuf: surface(0),
        resolve: None,
    });
}

/// A surface of another format than its texture's writes its own values there: an sRGB one the encoded colour, and one of
/// another kind the bits of its own, over what the texture held where nothing is drawn.
fn a_target_seen_in_another_format_takes_its_values<B: HostWindows>(gl: Gl<B>) {
    let own = PIPE_FORMAT_R8G8B8A8_UNORM;
    let made = gl.texture(PIPE_TEXTURE_2D, own, [SIDE, SIDE, 1], 1, 0);
    let float = "#version 330
layout(location = 0) out vec4 colour;
void main() { colour = vec4(0.2, 0.5, 0.8, 0.4); }";
    let whole = "#version 330
layout(location = 0) out uvec4 colour;
void main() { colour = uvec4(0x04030201u, 6u, 7u, 8u); }";
    let bytes = "#version 330
layout(location = 0) out uvec4 colour;
void main() { colour = uvec4(1u, 6u, 7u, 8u); }";
    // Half the picture, by the scissor.
    gl.raster(true);
    gl.context.set_scissor_states(
        0,
        &[ScissorState {
            minx: 1,
            miny: 0,
            maxx: 3,
            maxy: 4,
        }],
    );
    for (format, program, want) in [
        (PIPE_FORMAT_R8G8B8A8_UNORM, float, [51u8, 128, 204, 102]),
        // 0.2, 0.5 and 0.8 encoded: 1.055 c^(1/2.4) - 0.055.
        (PIPE_FORMAT_R8G8B8A8_SRGB, float, [124, 188, 231, 102]),
        (PIPE_FORMAT_R8G8B8A8_UINT, bytes, [1, 6, 7, 8]),
        (PIPE_FORMAT_R32_UINT, whole, [1, 2, 3, 4]),
    ] {
        filled(&gl, &made, [9, 8, 7, 6]);
        into(&gl, &made, format);
        over(&gl, "0.0", program);
        square(&gl);
        // Another draw over the same half: what the first left stays readable to it.
        square(&gl);
        let got = gl.texels(&made, 0, 0, 4);
        let row = [[9, 8, 7, 6], want, want, [9, 8, 7, 6]].concat();
        near(&got, &row.repeat(4), &format!("format {format}"));
    }
    gl.raster(false);
    for (format, colour, want) in [
        (PIPE_FORMAT_R8G8B8A8_UINT, [1u32, 2, 3, 4], [1u8, 2, 3, 4]),
        (
            PIPE_FORMAT_R32_UINT,
            [0x0a0b_0c0d, 0, 0, 0],
            [0x0d, 0x0c, 0x0b, 0x0a],
        ),
    ] {
        into(&gl, &made, format);
        gl.context
            .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &colour, 0.0, 0);
        assert_eq!(
            gl.texels(&made, 0, 0, 4),
            want.repeat(16),
            "a clear in {format}"
        );
    }
    gl.ok();
}

/// A view of another format than its texture's gives the bits held as that format's values, of the levels and the layers it
/// names, those written after it was made too.
fn a_texture_seen_in_another_format_gives_its_bits<B: HostWindows>(gl: Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
    let sampler = gl
        .context
        .create_sampler_state(&plain_sampler())
        .expect("a sampler");
    gl.context
        .bind_sampler_states(fragment, 0, &[Some(&sampler)]);
    let array = PIPE_TEXTURE_2D_ARRAY;
    for (own, seen, sampler, scale, texel, want) in [
        // 0x4433_2211 read as bytes, and four bytes as one number.
        (
            PIPE_FORMAT_R32_UINT,
            PIPE_FORMAT_R8G8B8A8_UNORM,
            "sampler2DArray",
            "1.0",
            [0x11u8, 0x22, 0x33, 0x44],
            [0x11u8, 0x22, 0x33, 0x44],
        ),
        (
            PIPE_FORMAT_R8G8B8A8_UNORM,
            PIPE_FORMAT_R32_UINT,
            "usampler2DArray",
            "1.0 / 255.0",
            [200, 0, 0, 0],
            [200, 0, 0, 255],
        ),
        (
            PIPE_FORMAT_R8G8B8A8_UNORM,
            PIPE_FORMAT_R8G8B8A8_UINT,
            "usampler2DArray",
            "1.0 / 255.0",
            [10, 20, 30, 40],
            [10, 20, 30, 40],
        ),
        // 0.5 as a float, whose bits are 0x3f00_0000.
        (
            PIPE_FORMAT_R8G8B8A8_UNORM,
            PIPE_FORMAT_R32_FLOAT,
            "sampler2DArray",
            "1.0",
            [0, 0, 0, 0x3f],
            [128, 0, 0, 255],
        ),
    ] {
        let mut template = template_of(array, [4, 4, 3], 2, own);
        template.bind = PIPE_BIND_SAMPLER_VIEW | PIPE_BIND_RENDER_TARGET;
        let made = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
        for (level, layer) in (0..2).flat_map(|level| (0..3).map(move |layer| (level, layer))) {
            let side = 4 >> level;
            gl.write(
                &made,
                level,
                [0, 0, layer, side, side, 1],
                &vec![0x7e; (4 * side * side) as usize],
                4 * side,
            );
        }
        let view = view_of(&gl, &made, (array, seen), [1, 1], [1, 2], PLAIN);
        gl.context
            .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(&view)]));
        over(
            &gl,
            "0.0",
            &format!(
                "#version 330
uniform {sampler} one;
layout(location = 0) out vec4 colour;
void main() {{ vec4 v = vec4(texelFetch(one, ivec3(1, 0, 1), 0)); colour = vec4((v * {scale}).rgb, v.a * ({scale} == 1.0 || v.a != 1.0 ? {scale} : 1.0)); }}"
            ),
        );
        for turn in 0..2 {
            // The one texel read, then other bits there.
            let bits = if turn == 0 { texel } else { [0; 4] };
            gl.write(&made, 1, [1, 0, 2, 1, 1, 1], &bits, 4);
            square(&gl);
            let want = match turn {
                0 => want,
                _ => [0, 0, 0, if want[3] == 255 { 255 } else { 0 }],
            };
            let what = format!("{own} seen as {seen}, turn {turn}");
            near(&gl.texels(&target, 0, 0, 4), &want.repeat(16), &what);
        }
    }
    gl.ok();
}

/// The one layer and level of a texture, or the range of a buffer, as an image of `format` a program loads and stores.
pub(super) fn image<'a, B: Gpu>(
    resource: &'a Held<B>,
    format: u32,
    (layer, level): (u32, u32),
    [offset, size]: [u32; 2],
) -> ImageView<'a, Resource<B>> {
    let both = (PIPE_IMAGE_ACCESS_READ | PIPE_IMAGE_ACCESS_WRITE) as u16;
    ImageView {
        resource: Some(resource),
        format: values::Format(format),
        access: both,
        shader_access: both,
        u: ImageViewU {
            tex: ImageViewUTex {
                first_layer: layer,
                last_layer: layer,
                level,
                single_layer_view: true,
                is_2d_view_of_3d: false,
            },
            buf: ImageViewUBuf { offset, size },
            tex2d_from_buf: Tex2dFromBuf {
                offset: 0,
                row_stride: 0,
                width: 0,
                height: 0,
            },
        },
    }
}

/// Runs two groups of the program `source` over `image`.
pub(super) fn run<B: HostWindows>(gl: &Gl<B>, source: &str, image: ImageView<'_, Resource<B>>) {
    gl.program(&Sources {
        compute: Some(source),
        ..Sources::default()
    });
    let stage = values::MesaShaderStage::MESA_SHADER_COMPUTE;
    gl.context.set_shader_images(stage, 0, 1, 0, Some(&[image]));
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
    gl.context.memory_barrier(0);
}

/// An image of another format than its texture's of the same size loads the bits held as that format's values and stores its
/// values' bits, of the level and layer named, the rest left as it was; and an image of a buffer the bytes of its range.
fn an_image_of_another_format_keeps_the_textures_bits<B: HostWindows>(gl: Gl<B>) {
    for (own, seen, name, kind, added, from, want) in [
        // A byte added to the lowest of a word; ten to each byte.
        (
            PIPE_FORMAT_R8G8B8A8_UNORM,
            PIPE_FORMAT_R32_UINT,
            "r32ui",
            "u",
            "uvec4(0x01000005u)",
            [1u8, 2, 3, 4],
            [6u8, 2, 3, 5],
        ),
        (
            PIPE_FORMAT_R32_UINT,
            PIPE_FORMAT_R8G8B8A8_UINT,
            "rgba8ui",
            "u",
            "uvec4(10u)",
            [1, 2, 3, 4],
            [11, 12, 13, 14],
        ),
        (
            PIPE_FORMAT_R32_FLOAT,
            PIPE_FORMAT_R8G8B8A8_UNORM,
            "rgba8",
            "",
            "vec4(20.0 / 255.0)",
            [1, 2, 3, 4],
            [21, 22, 23, 24],
        ),
    ] {
        let mut template = template_of(PIPE_TEXTURE_2D_ARRAY, [4, 4, 3], 2, own);
        template.bind = PIPE_BIND_SHADER_IMAGE | PIPE_BIND_SAMPLER_VIEW;
        let made = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
        for layer in 0..3 {
            gl.write(&made, 1, [0, 0, layer, 2, 2, 1], &from.repeat(4), 8);
        }
        run(
            &gl,
            &format!(
                "#version 430
layout(local_size_x = 1) in;
layout({name}, binding = 0) uniform {kind}image2D held;
void main() {{
    ivec2 at = ivec2(gl_GlobalInvocationID.x, 1);
    imageStore(held, at, imageLoad(held, at) + {added});
}}"
            ),
            image(&made, seen, (2, 1), [0, 0]),
        );
        for layer in 0..3 {
            let second = if layer == 2 { want } else { from };
            let rows = [from.repeat(2), second.repeat(2)].concat();
            assert_eq!(
                gl.texels(&made, 1, layer, 4),
                rows,
                "{own} seen as {seen}, layer {layer}"
            );
        }
    }
    let bytes: Vec<u8> = (0..64).collect();
    let buffer = gl.buffer(&bytes);
    run(
        &gl,
        "#version 430
layout(local_size_x = 1) in;
layout(rgba8ui, binding = 0) uniform uimageBuffer held;
void main() {
    int at = int(gl_GlobalInvocationID.x);
    imageStore(held, at + 1, imageLoad(held, at) + uvec4(100u));
}",
        image(&buffer, PIPE_FORMAT_R8G8B8A8_UINT, (0, 0), [16, 16]),
    );
    let area = pipe_box([0, 0, 0, 64, 1, 1]);
    let mapped = gl
        .context
        .buffer_map(&buffer, 0, values::MapFlags(PIPE_MAP_READ), &area);
    let mapped = mapped.expect("a map");
    let held = mapped.bytes.clone();
    gl.context.buffer_unmap(mapped.mapping, &held);
    assert_eq!(
        (&held[..20], &held[28..64]),
        (&bytes[..20], &bytes[28..]),
        "around what was stored"
    );
    assert_eq!(
        held[20..24],
        [116, 117, 118, 119],
        "the first texel's successor"
    );
    gl.ok();
}

/// Each range of a draw starts at its own vertex or index, with its own base, once an instance; the numbers a
/// program reads are OpenGL's.
fn each_range_of_a_draw_starts_where_it_says<B: HostWindows>(gl: Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let places = gl.buffer(&corners());
    // A vertex's own number and an instance's, told by the colour.
    gl.program(&Sources {
        vertex: Some(
            "#version 460
layout(location = 0) in vec2 at;
layout(location = 1) in float step_of;
flat out vec4 told;
void main() {
    gl_Position = vec4(at + vec2(step_of, 0.0), 0.0, 1.0);
    told = vec4(float(gl_VertexID), 0.0, float(gl_InstanceID), 1.0) / 255.0;
}",
        ),
        fragment: Some(
            "#version 460
flat in vec4 told;
layout(location = 0) out vec4 colour;
void main() { colour = told; }",
        ),
        ..Sources::default()
    });
    // By instance: nought, then half the picture.
    let steps = gl.buffer(&floats(&[0.0, 1.0, 5.0, 5.0]));
    gl.vertices(
        &[(&places, 0, 8), (&steps, 0, 4)],
        &[
            (0, 0, PIPE_FORMAT_R32G32_FLOAT, 0),
            (1, 0, PIPE_FORMAT_R32_FLOAT, 1),
        ],
    );
    let v = |x: u32, y: u32| x + 5 * y;
    let mode = values::MesaPrim::MESA_PRIM_TRIANGLES;
    // Triangles over two pixels by two, whose last vertex gives the flat values: at the left column, then the right.
    let wide = |x: u32, y: u32| [v(x, y), v(x + 2, y), v(x, y + 2)];
    let numbers = [wide(0, 0), wide(0, 2)].concat();
    for size in [1u16, 2, 4] {
        for restarts in [false, true] {
            filled(&gl, &target, [0; 4]);
            // Before the range, indices that would draw elsewhere; each range biased back by five.
            let mut indices = vec![v(4, 4); 3];
            indices.extend(numbers.iter().map(|n| n + 5));
            let bytes: Vec<u8> = indices
                .iter()
                .flat_map(|i| i.to_le_bytes().into_iter().take(size.into()))
                .collect();
            let held = gl.buffer(&bytes);
            let info = DrawInfo {
                index_size: size,
                primitive_restart: restarts,
                restart_index: 99,
                index: DrawInfoIndex {
                    resource: Some(&held),
                    user: None,
                },
                instance_count: 2,
                increment_draw_id: true,
                index_bias_varies: true,
                ..drawn(mode)
            };
            gl.draw(&info, &[(3, 3, -5), (6, 3, -5)]);
            let got = gl.texels(&target, 0, 0, 4);
            // The pixel at each triangle's corner: its vertex and the instance.
            for (range, y) in [(0u8, 0usize), (1, 2)] {
                for (instance, x) in [(0u8, 0usize), (1, 2)] {
                    let at = 4 * (4 * y + x);
                    let vertex = numbers[3 * usize::from(range) + 2] as u8;
                    let want = [vertex, 0, instance, 1];
                    let what = format!(
                        "{size} bytes, restarts {restarts}, range {range}, instance {instance}"
                    );
                    assert_eq!(got[at..at + 4], want, "{what}");
                }
            }
        }
    }
    // Without indices, from a first vertex; a range of none draws nothing.
    filled(&gl, &target, [0; 4]);
    let few = gl.buffer(&floats(
        &[
            [9.0, 9.0],
            [9.0, 9.0],
            [-1.0, 0.0],
            [1.0, 0.0],
            [-1.0, 1.0],
            [-1.0, -1.0],
            [0.0, -1.0],
            [-1.0, 0.0],
        ]
        .concat(),
    ));
    gl.vertices(
        &[(&few, 0, 8), (&steps, 0, 4)],
        &[
            (0, 0, PIPE_FORMAT_R32G32_FLOAT, 0),
            (1, 0, PIPE_FORMAT_R32_FLOAT, 1),
        ],
    );
    gl.draw(&drawn(mode), &[(2, 0, 0), (5, 3, 0)]);
    let got = gl.texels(&target, 0, 0, 4);
    assert_eq!(got[..4], [7, 0, 0, 1], "the second range's vertices");
    assert_eq!(got[32..], [0; 32], "the first range draws nothing");
    gl.ok();
}

/// Where a program gives fewer outputs than there are targets, or of other widths, each target takes its own and the others
/// stay.
fn a_programs_outputs_meet_the_targets_there_are<B: HostWindows>(gl: Gl<B>) {
    let sized = |format| gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
    let two = [gl.target(), sized(PIPE_FORMAT_R8G8_UNORM)];
    gl.framebuffer(&[&two[0], &two[1]], None);
    let fill = |gl: &Gl<B>| {
        filled(gl, &two[0], [9; 4]);
        gl.write(&two[1], 0, [0, 0, 0, SIDE, SIDE, 1], &[9; 32], 2 * SIDE);
    };
    for (outputs, body, first, second) in [
        // One output, for either target, and one to spare.
        (
            "layout(location = 0) out vec4 a;",
            "a = vec4(0.2, 0.4, 0.6, 0.8);",
            [51u8, 102, 153, 204],
            [9u8, 9],
        ),
        (
            "layout(location = 1) out vec4 b;",
            "b = vec4(0.2, 0.4, 0.6, 0.8);",
            [9; 4],
            [51, 102],
        ),
        (
            "layout(location = 0) out vec2 a; layout(location = 1) out vec2 b; layout(location = 2) out vec4 c;",
            "a = vec2(0.2, 0.4); b = vec2(0.6, 0.8); c = vec4(1.0);",
            [51, 102, 0, 0],
            [153, 204],
        ),
    ] {
        fill(&gl);
        // Channels an output lacks are undefined: only those it has are looked at.
        let given = if outputs.contains("vec2 a") { 2 } else { 4 };
        over(
            &gl,
            "0.0",
            &format!("#version 330\n{outputs}\nvoid main() {{ {body} }}"),
        );
        square(&gl);
        let got = gl.texels(&two[0], 0, 0, 4);
        for texel in got.chunks(4) {
            near(&texel[..given], &first[..given], outputs);
        }
        near(&gl.texels(&two[1], 0, 0, 2), &second.repeat(16), outputs);
    }
    gl.ok();
}

/// Two patches are cut by their levels, one apart from the other, from indices of two widths with a base, once an instance;
/// a restart asked for cuts none. The evaluation reads what the control program gives each corner and the patch.
fn patches_are_cut_as_their_levels_say<B: HostWindows>(gl: Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let places = gl.buffer(&corners());
    let vertex = "#version 400
layout(location = 0) in vec2 at;
out float side;
void main() {
    // The second instance lies half the picture up.
    gl_Position = vec4(at + vec2(0.0, float(gl_InstanceID)), 0.0, 1.0);
    side = at.x < -0.75 ? 0.0 : 1.0;
}";
    let control = "#version 400
layout(vertices = 3) out;
in float side[];
out float passed[];
patch out vec2 whole;
void main() {
    gl_out[gl_InvocationID].gl_Position = gl_in[gl_InvocationID].gl_Position;
    passed[gl_InvocationID] = side[gl_InvocationID];
    // The side the two patches share is cut alike in both.
    gl_TessLevelOuter[0] = 2.0;
    gl_TessLevelOuter[1] = 2.0;
    gl_TessLevelOuter[2] = 3.0;
    gl_TessLevelInner[0] = 4.0;
    whole = vec2(0.4, float(gl_PrimitiveID + 1) * 0.2);
}";
    let evaluation = "#version 400
layout(triangles, equal_spacing, ccw) in;
in float passed[];
patch in vec2 whole;
out vec4 told;
void main() {
    gl_Position = gl_TessCoord.x * gl_in[0].gl_Position + gl_TessCoord.y * gl_in[1].gl_Position + gl_TessCoord.z * gl_in[2].gl_Position;
    told = vec4(dot(gl_TessCoord, vec3(passed[0], passed[1], passed[2])), whole, 1.0);
}";
    let fragment = "#version 400
in vec4 told;
layout(location = 0) out vec4 colour;
void main() { colour = told; }";
    gl.program(&Sources {
        vertex: Some(vertex),
        control: Some(control),
        evaluation: Some(evaluation),
        fragment: Some(fragment),
        ..Sources::default()
    });
    gl.vertices(&[(&places, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
    gl.context.set_patch_vertices(3);
    let v = |x: u32, y: u32| x + 5 * y;
    // Two patches that together make the two lower rows.
    let first = [v(0, 0), v(4, 0), v(0, 2)];
    let second = [v(4, 0), v(4, 2), v(0, 2)];
    let query = |kind| {
        let made = gl.context.create_query(kind, 0).expect("a query");
        gl.context
            .begin_query(made)
            .unwrap_or_else(|_| panic!("a query not begun"))
    };
    for size in [2u16, 4] {
        filled(&gl, &target, [0; 4]);
        let indices = [&[70, 70][..], &first.map(|i| i + 3), &second.map(|i| i + 3)].concat();
        let bytes: Vec<u8> = indices
            .iter()
            .flat_map(|i| i.to_le_bytes().into_iter().take(size.into()))
            .collect();
        let held = gl.buffer(&bytes);
        let counted = query(values::QueryType::PIPE_QUERY_OCCLUSION_COUNTER);
        let info = DrawInfo {
            index_size: size,
            primitive_restart: true,
            restart_index: first[1] + 3,
            index: DrawInfoIndex {
                resource: Some(&held),
                user: None,
            },
            instance_count: 2,
            ..drawn(values::MesaPrim::MESA_PRIM_PATCHES)
        };
        // Mesa tells OpenGL that patches know no restart, so its index is an index as any other.
        gl.draw(&info, &[(2, 6, -3)]);
        let counted = gl
            .context
            .end_query(counted)
            .unwrap_or_else(|_| panic!("a query not ended"));
        let mut count = [0; 8];
        assert!(gl.context.get_query_result(&counted, true, &mut count));
        assert_eq!(
            u64::from_le_bytes(count),
            16,
            "every pixel once, by {size} bytes"
        );
        let got = gl.texels(&target, 0, 0, 4);
        for (n, texel) in got.as_chunks::<4>().0.iter().enumerate() {
            let (x, y) = (n % 4, n / 4 % 2);
            // Below the line from (4, 0) to (0, 2) lies the first patch, above it the second.
            let below = (x as f32 + 0.5) / 4.0 + (y as f32 + 0.5) / 2.0 < 1.0;
            let across = ((x as f32 + 0.5) / 4.0 * 255.0).round() as u8;
            let want = [across, 102, if below { 51 } else { 102 }, 255];
            near(texel, &want, &format!("pixel {n}, by {size} bytes"));
        }
    }
    gl.ok();
}

/// A blit between formats of integers keeps each number, one between formats of the same bits copies them, and a scaled one
/// takes its own texels; each only inside its box.
fn a_blit_keeps_integers_and_copies_bits_between_like_formats<B: HostWindows>(gl: Gl<B>) {
    let sized = |format| gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
    let row = |format| match format {
        PIPE_FORMAT_R8G8B8A8_UINT
        | PIPE_FORMAT_R32_UINT
        | PIPE_FORMAT_R8G8B8A8_UNORM
        | PIPE_FORMAT_R8G8B8A8_SRGB
        | PIPE_FORMAT_R32_FLOAT => 4,
        PIPE_FORMAT_R16_UINT => 2,
        _ => 8,
    };
    let words = |v: &[u32]| v.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
    let ramp: Vec<u32> = (0..16).map(|n| 3 * n + 1).collect();
    let halves: Vec<u8> = ramp
        .iter()
        .flat_map(|n| (*n as u16).to_le_bytes())
        .collect();
    for (from, into, texels, want) in [
        (
            PIPE_FORMAT_R32_UINT,
            PIPE_FORMAT_R16_UINT,
            words(&ramp),
            halves.clone(),
        ),
        (
            PIPE_FORMAT_R16_UINT,
            PIPE_FORMAT_R32_UINT,
            halves,
            words(&ramp),
        ),
        // A NaN with a payload and a denormal keep their bits.
        (
            PIPE_FORMAT_R32_FLOAT,
            PIPE_FORMAT_R32_FLOAT,
            words(&[0x7f80_1234, 1, 0x3f80_0000, 0x8000_0001].repeat(4)),
            words(&[0x7f80_1234, 1, 0x3f80_0000, 0x8000_0001].repeat(4)),
        ),
        (
            PIPE_FORMAT_R8G8B8A8_SRGB,
            PIPE_FORMAT_R8G8B8A8_SRGB,
            (0..64).collect(),
            (0..64).collect(),
        ),
    ] {
        let (source, dest) = (sized(from), sized(into));
        gl.write(
            &source,
            0,
            [0, 0, 0, SIDE, SIDE, 1],
            &texels,
            row(from) * SIDE,
        );
        let blank = vec![0x33; (row(into) * SIDE * SIDE) as usize];
        gl.write(&dest, 0, [0, 0, 0, SIDE, SIDE, 1], &blank, row(into) * SIDE);
        // Columns 1 and 2 of rows 1 to 3 into columns 2 and 3 of rows 0 to 2.
        gl.context.blit(&blit(
            (&source, 0, area(1, 1, 0, 2, 3, 1)),
            (&dest, 0, area(2, 0, 0, 2, 3, 1)),
            PIPE_MASK_RGBA,
        ));
        let size = row(into) as usize;
        let mut expected = blank.clone();
        for (y, x) in (0..3).flat_map(|y| (0..2).map(move |x| (y, x))) {
            let (at, of) = (size * (4 * y + x + 2), size * (4 * (y + 1) + x + 1));
            expected[at..at + size].copy_from_slice(&want[of..of + size]);
        }
        assert_eq!(
            gl.texels(&dest, 0, 0, row(into)),
            expected,
            "{from} into {into}"
        );
    }
    gl.ok();
}
