//! How a draw is called: by arguments in a buffer, past the ends of its buffers (which the recorder, whose programs read nothing
//! past what is bound, does not take), and by programs that write storage before the rasterizer.

use super::contexts::beside;
use super::seen::image;
use super::settings::{filled, over, square};
use super::*;
use values::MesaPrim as P;

on_each_device! {
    arguments_in_a_buffer_draw_as_those_of_a_call
    a_draw_of_more_than_a_device_holds_is_refused_alone;
    a_stream_past_its_buffers_end_harms_nothing
    a_draw_past_its_buffers_ends_draws_what_they_hold
    programs_before_the_rasterizer_write_images
    a_program_that_writes_storage_draws_points_of_one_pixel
}

/// The number of a point's vertex and of its instance's element, written at the pixel they name.
const NAMED: &str = "#version 330
layout(location = 0) in uint each;
flat out uvec4 told;
void main() {
    gl_Position = vec4((vec2(gl_VertexID, each) + 0.5) / 2.0 - 1.0, 0.0, 1.0);
    told = uvec4(gl_VertexID, each, gl_InstanceID, 9u);
}";

const COLOURED: &str = "#version 330
flat in uvec4 told;
layout(location = 0) out uvec4 colour;
void main() { colour = told; }";

/// A stream that starts past its buffer's end, by its offset or by the draw's first instance, is read by no draw the device
/// refuses, whether it or the program fetches from it, and what is drawn after is drawn.
pub(super) fn a_stream_past_its_buffers_end_harms_nothing<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UINT;
    let target = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], None);
    let elements = gl.buffer(&(0u32..8).flat_map(u32::to_le_bytes).collect::<Vec<_>>());
    gl.program(&Sources {
        vertex: Some(NAMED),
        fragment: Some(COLOURED),
        ..Sources::default()
    });
    for lead in [0, 1] {
        for (offset, divisor, first) in [(400, 0, 0), (32, 0, 0), (0, 1, 8), (0, 1, u32::MAX)] {
            for (offset, first) in [(offset, first), (0, 0)] {
                gl.vertices(
                    &[(&elements, offset + lead, 4)],
                    &[(0, 0, PIPE_FORMAT_R32_UINT, divisor)],
                );
                filled(gl, &target, [0; 4]);
                let info = DrawInfo {
                    start_instance: first,
                    ..drawn(P::MESA_PRIM_POINTS)
                };
                gl.draw(&info, &[(0, 1, 0)]);
                let by_index = DrawInfo {
                    index_size: 4,
                    index: DrawInfoIndex {
                        resource: Some(&elements),
                        user: None,
                    },
                    ..info
                };
                gl.draw(&by_index, &[(0, 1, 0)]);
                if (offset, lead, first) == (0, 0, 0) {
                    assert_eq!(gl.texels(&target, 0, 0, 4)[..4], [0, 0, 0, 9]);
                }
                gl.ok();
            }
        }
    }
}

/// A draw of more vertices, instances or indices than its buffers hold draws those they hold, each where it should be; what the
/// others read is of the buffers or nought, and the device takes the draw.
fn a_draw_past_its_buffers_ends_draws_what_they_hold<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UINT;
    let target = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], None);
    let three = gl.buffer(&[1u32, 2, 3].map(u32::to_le_bytes).concat());
    gl.program(&Sources {
        vertex: Some(NAMED),
        fragment: Some(COLOURED),
        ..Sources::default()
    });
    let points = || drawn(P::MESA_PRIM_POINTS);
    let word = PIPE_FORMAT_R32_UINT;
    // A row of the picture is the number a vertex or an instance reads, a column the vertex.
    let seen = |pixels: &[[usize; 2]]| {
        let got = gl.texels(&target, 0, 0, 4);
        for [x, y] in pixels {
            let texel = &got[4 * (4 * y + x)..][..4];
            assert_eq!(
                [texel[0], texel[1], texel[3]],
                [*x as u8, *y as u8, 9],
                "{x}, {y}"
            );
        }
        gl.ok();
    };
    let pulled = || {
        let counts = gl.driver.shared.backend().slow_paths().counts;
        counts[wcontainers_gpu::slow::SlowPath::VertexPulledInShader as usize]
    };
    gl.vertices(&[(&three, 0, 4)], &[(0, 0, word, 0)]);
    for (count, more) in [(3, false), (4, true)] {
        filled(gl, &target, [0; 4]);
        let before = pulled();
        gl.draw(&points(), &[(0, count, 0)]);
        seen(&[[0, 1], [1, 2], [2, 3]]);
        assert_eq!(pulled() > before, more, "{count} vertices");
    }
    for divisor in [1, 2] {
        gl.vertices(&[(&three, 0, 4)], &[(0, 0, word, divisor)]);
        // The program fetches what no device steps through by two whatever there is.
        for (count, more) in [(3 * divisor, false), (3 * divisor + 1, divisor == 1)] {
            filled(gl, &target, [0; 4]);
            let before = pulled();
            let info = DrawInfo {
                instance_count: count,
                ..points()
            };
            gl.draw(&info, &[(2, 1, 0)]);
            seen(&[[2, 1], [2, 2], [2, 3]]);
            assert_eq!(pulled() > before, more, "{count} instances, {divisor}");
        }
    }
    // Two indices of the four asked for, the third past the last vertex: any vertex may be an index's.
    gl.vertices(&[(&three, 0, 4)], &[(0, 0, word, 0)]);
    let indices = gl.buffer(&[9u16, 2, 0, 1].map(u16::to_le_bytes).concat());
    let info = DrawInfo {
        index_size: 2,
        index: DrawInfoIndex {
            resource: Some(&indices),
            user: None,
        },
        ..points()
    };
    for ranges in [vec![(1, 9, 0)], vec![(3, 1, 0), (2, 5, 0), (7, 3, 0)]] {
        filled(gl, &target, [0; 4]);
        gl.draw(&info, &ranges);
        seen(&[[0, 1], [1, 2]]);
        if ranges.len() == 1 {
            seen(&[[2, 3]]);
        }
    }
    gl.ok();
}

/// A draw whose arguments in a buffer name a vertex past the last number there is, or whose vertices make a longer list of indices
/// than a device holds, is drawn as far as it goes or refused by itself.
fn a_draw_of_more_than_a_device_holds_is_refused_alone<B: HostWindows>(gl: &Gl<B>) {
    let args = gl.buffer(&[7u32, 1, u32::MAX - 2, 0].map(u32::to_le_bytes).concat());
    let guilty = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
    for (mode, indirect, refused) in [
        (P::MESA_PRIM_POINTS, true, false),
        (P::MESA_PRIM_TRIANGLE_FAN, false, true),
        (P::MESA_PRIM_LINE_LOOP, false, true),
        (P::MESA_PRIM_TRIANGLES_ADJACENCY, false, true),
    ] {
        let own = beside(gl);
        let target = own.target();
        own.framebuffer(&[&target], None);
        own.program(&Sources {
            vertex: Some("#version 330\nvoid main() { gl_Position = vec4(-2.0, 0.0, 0.0, 1.0); }"),
            fragment: Some(WHITE),
            ..Sources::default()
        });
        if indirect {
            let counted = DrawIndirectInfo {
                offset: 0,
                stride: 0,
                draw_count: 1,
                indirect_draw_count_offset: 0,
                buffer: Some(&args),
                indirect_draw_count: None,
                count_from_stream_output: None,
            };
            own.context.draw_vbo(&drawn(mode), 0, Some(&counted), &[]);
        } else {
            own.draw(&drawn(mode), &[(0, i32::MAX as u32, 0)]);
        }
        let status = own.context.get_device_reset_status();
        assert_eq!(status == guilty, refused, "{mode:?}");
        own.context.destroy();
        gl.ok();
    }
}

/// Draws whose vertices, instances and first ones of each lie in a buffer, one after another or apart, up to its last byte, are
/// drawn as a call would name them, each once, after whatever was drawn before them.
fn arguments_in_a_buffer_draw_as_those_of_a_call<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UINT;
    let target = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], None);
    let elements = gl.buffer(&(0u32..8).flat_map(u32::to_le_bytes).collect::<Vec<_>>());
    let named = || {
        gl.program(&Sources {
            vertex: Some(NAMED),
            fragment: Some(COLOURED),
            ..Sources::default()
        });
        gl.vertices(&[(&elements, 0, 4)], &[(0, 0, PIPE_FORMAT_R32_UINT, 1)]);
    };
    // Each: vertices, instances, the first vertex or index, for indices what is added to each, the first instance.
    let plain = [vec![2u32, 1, 1, 3], vec![1, 0, 0, 0], vec![1, 2, 1, 0]];
    let minus = u32::MAX;
    let indexed = [
        vec![2u32, 2, 1, minus, 1],
        vec![1, 0, 0, 0, 0],
        vec![1, 1, 2, 0, 0],
    ];
    let indices = gl.buffer(&[9u32, 1, 3, 2].map(u32::to_le_bytes).concat());
    // The pixels of each and what each holds: vertex, element and instance.
    // The last has one vertex: a second would be beside it.
    let of_plain = [[1, 3, 0], [2, 3, 0], [1, 0, 0], [1, 1, 1]];
    let of_indexed = [[0, 1, 0], [2, 1, 0], [0, 2, 1], [2, 2, 1], [3, 0, 0]];
    for (draws, by_index, pixels) in [
        (&plain, false, &of_plain[..]),
        (&indexed, true, &of_indexed[..]),
    ] {
        for apart in [0usize, 2] {
            let words = draws[0].len();
            let mut held = vec![7u32; 3];
            for draw in draws {
                held.extend(draw);
                held.resize(held.len() + apart, 7);
            }
            held.truncate(held.len() - apart);
            let args = gl.buffer(
                &held
                    .iter()
                    .flat_map(|w| w.to_le_bytes())
                    .collect::<Vec<_>>(),
            );
            filled(gl, &target, [0; 4]);
            // A pixel no draw of them names, by a call of the same target.
            named();
            let points = drawn(P::MESA_PRIM_POINTS);
            gl.draw(&points, &[(0, 1, 0)]);
            let info = DrawInfo {
                index_size: if by_index { 4 } else { 0 },
                index: DrawInfoIndex {
                    resource: by_index.then_some(&indices),
                    user: None,
                },
                ..points
            };
            let indirect = DrawIndirectInfo {
                offset: 12,
                stride: 4 * (words + apart) as u32,
                draw_count: 3,
                indirect_draw_count_offset: 0,
                buffer: Some(&args),
                indirect_draw_count: None,
                count_from_stream_output: None,
            };
            gl.context.draw_vbo(&info, 0, Some(&indirect), &[]);
            let mut want = vec![0u8; 64];
            want[..4].copy_from_slice(&[0, 0, 0, 9]);
            for [x, y, instance] in pixels {
                let at = 4 * (4 * y + x) as usize;
                want[at..at + 4].copy_from_slice(&[*x as u8, *y as u8, *instance as u8, 9]);
            }
            let got = gl.texels(&target, 0, 0, 4);
            assert_eq!(got, want, "by index {by_index}, {apart} words apart");
        }
    }
    gl.ok();
}

/// A vertex or an evaluation program that writes an image does so once a vertex, and what it draws is drawn, by a geometry
/// program of its own or by none.
fn programs_before_the_rasterizer_write_images<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    let word = PIPE_FORMAT_R32_UINT;
    let vertex = |writes: bool| {
        format!(
            "#version 430
layout(r32ui, binding = 0) writeonly uniform uimage2D told;
void main() {{
    {}
    // Nothing to the triangles it is drawn as.
    gl_PointSize = 5.0;
    gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0, 0.0, 1.0);
}}",
            if writes {
                "imageStore(told, ivec2(gl_VertexID, gl_InstanceID), uvec4(10u + gl_VertexID));"
            } else {
                ""
            }
        )
    };
    let geometry = "#version 430
layout(triangles) in;
layout(triangle_strip, max_vertices = 3) out;
layout(r32ui, binding = 0) writeonly uniform uimage2D made;
void main() {
    imageStore(made, ivec2(1, 0), uvec4(77u));
    // The left half of each.
    for (int i = 0; i < 3; i++) {
        gl_PointSize = 5.0;
        gl_Position = gl_in[i].gl_Position * vec4(0.5, 1.0, 1.0, 1.0) - vec4(0.5, 0.0, 0.0, 0.0);
        EmitVertex();
    }
}";
    let control = "#version 430
layout(vertices = 1) out;
void main() {
    gl_out[gl_InvocationID].gl_Position = gl_in[0].gl_Position;
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}";
    let evaluation = "#version 430
layout(quads, equal_spacing, ccw) in;
layout(r32ui, binding = 0) writeonly uniform uimage2D told;
void main() {
    ivec2 corner = ivec2(gl_TessCoord.xy);
    imageStore(told, ivec2(corner.x + 2 * corner.y, 0), uvec4(10 + corner.x + 2 * corner.y));
    gl_Position = vec4(gl_TessCoord.xy * 2.0 - 1.0, 0.0, 1.0);
}";
    let vertices = |mode, rows: &[u32]| (mode, rows.to_vec());
    let strip = P::MESA_PRIM_TRIANGLE_STRIP;
    for (what, tessellated, halved, (mode, rows)) in [
        ("a vertex program", false, false, vertices(strip, &[0, 1])),
        (
            "before a geometry program",
            false,
            true,
            vertices(strip, &[0, 1]),
        ),
        (
            "an evaluation program",
            true,
            false,
            vertices(P::MESA_PRIM_PATCHES, &[0]),
        ),
        (
            "an evaluation program before a geometry program",
            true,
            true,
            vertices(P::MESA_PRIM_PATCHES, &[0]),
        ),
    ] {
        // Of numbers, and of colours seen as numbers.
        for held in [word, PIPE_FORMAT_R8G8B8A8_UNORM] {
            let mut template = template_of(PIPE_TEXTURE_2D, [4, 2, 1], 1, held);
            template.bind = PIPE_BIND_SHADER_IMAGE;
            let told = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
            gl.write(&told, 0, [0, 0, 0, 4, 2, 1], &[0; 32], 16);
            let stage = match tessellated {
                true => values::MesaShaderStage::MESA_SHADER_TESS_EVAL,
                false => values::MesaShaderStage::MESA_SHADER_VERTEX,
            };
            let view = image(&told, word, (0, 0), [0, 0]);
            gl.context.set_shader_images(stage, 0, 1, 0, Some(&[view]));
            let mut template = template_of(PIPE_TEXTURE_2D, [2, 1, 1], 1, held);
            template.bind = PIPE_BIND_SHADER_IMAGE;
            let made = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
            gl.write(&made, 0, [0, 0, 0, 2, 1, 1], &[0; 8], 8);
            let view = image(&made, word, (0, 0), [0, 0]);
            let geometric = values::MesaShaderStage::MESA_SHADER_GEOMETRY;
            gl.context
                .set_shader_images(geometric, 0, 1, 0, Some(&[view]));
            gl.program(&Sources {
                vertex: Some(&vertex(!tessellated)),
                geometry: halved.then_some(geometry),
                control: tessellated.then_some(control),
                evaluation: tessellated.then_some(evaluation),
                fragment: Some(WHITE),
                ..Sources::default()
            });
            filled(gl, &target, [0; 4]);
            let info = DrawInfo {
                instance_count: rows.len() as u32,
                ..drawn(mode)
            };
            gl.draw(&info, &[(0, if tessellated { 1 } else { 4 }, 0)]);
            let row = if halved { "##.." } else { "####" };
            let got = gl.texels(&target, 0, 0, 4);
            assert_eq!(got, picture([row; 4], [255; 4]), "{what}");
            let stored = [0, 0, 0, 0, if halved { 77 } else { 0 }, 0, 0, 0];
            assert_eq!(gl.texels(&made, 0, 0, 4), stored, "{what}");
            let want: Vec<u8> = (0..8u32)
                .flat_map(|n| {
                    if rows.contains(&(n / 4)) {
                        10 + n % 4
                    } else {
                        0
                    }
                    .to_le_bytes()
                })
                .collect();
            assert_eq!(gl.texels(&told, 0, 0, 4), want, "written by {what}");
            gl.context.set_shader_images(stage, 0, 0, 1, None);
        }
    }
    gl.ok();
}

/// Points of such a program are drawn where they are of one pixel, and refused where they are larger.
fn a_program_that_writes_storage_draws_points_of_one_pixel<B: HostWindows>(gl: &Gl<B>) {
    let guilty = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
    let format = PIPE_FORMAT_R32_UINT;
    for (size, refused) in [("1.0", false), ("3.0", true)] {
        let own = beside(gl);
        let target = own.target();
        own.framebuffer(&[&target], None);
        let mut template = template_of(PIPE_TEXTURE_2D, [4, 1, 1], 1, format);
        template.bind = PIPE_BIND_SHADER_IMAGE;
        let told = Arc::new(own.driver.resource_create(&template).expect("a texture"));
        own.write(&told, 0, [0, 0, 0, 4, 1, 1], &[0; 16], 16);
        let vertex = values::MesaShaderStage::MESA_SHADER_VERTEX;
        let view = image(&told, format, (0, 0), [0, 0]);
        own.context
            .set_shader_images(vertex, 0, 1, 0, Some(&[view]));
        own.program(&Sources {
            vertex: Some(&format!(
                "#version 430
layout(r32ui, binding = 0) writeonly uniform uimage2D told;
void main() {{
    imageStore(told, ivec2(gl_VertexID, 0), uvec4(10u + gl_VertexID));
    gl_Position = vec4((float(gl_VertexID) + 0.5) / 2.0 - 1.0, -0.25, 0.0, 1.0);
    gl_PointSize = {size};
}}"
            )),
            fragment: Some(WHITE),
            ..Sources::default()
        });
        own.draw(&drawn(P::MESA_PRIM_POINTS), &[(1, 2, 0)]);
        let rows = [
            "....",
            if refused { "...." } else { ".##." },
            "....",
            "....",
        ];
        assert_eq!(
            own.texels(&target, 0, 0, 4),
            picture(rows, [255; 4]),
            "{size}"
        );
        let words = if refused { [0; 4] } else { [0u32, 11, 12, 0] };
        let words = words.map(u32::to_le_bytes).concat();
        assert_eq!(own.texels(&told, 0, 0, 4), words, "{size}");
        let status = own.context.get_device_reset_status();
        assert_eq!(status == guilty, refused, "{size}");
        own.context.destroy();
    }
    gl.ok();
}
