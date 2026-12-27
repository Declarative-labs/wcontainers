//! What the driver does itself where the device does not take a draw as OpenGL gives it, each by its own name and only where it
//! is needed; the primitives a draw makes, counted; and the draws that leave parts of what they cover, or all of it.

use super::seen::image;
use super::settings::{filled, over, square};
use super::stages::{plain_sampler, view_of};
use super::*;
use values::MesaPrim as P;
use wcontainers_gpu::slow::SlowPath;

on_each_device! {
    ;
    a_draw_counts_the_primitives_it_makes
    primitives_with_adjacency_draw_their_own_vertices
    what_draws_nothing_leaves_the_target
    each_route_is_taken_where_it_is_needed
    a_sample_mask_keeps_the_samples_it_leaves_out
    an_image_is_copied_only_where_it_must_be
}

/// The routes the driver counts itself.
const ROUTES: [SlowPath; 20] = [
    SlowPath::ClipDepthRewrite,
    SlowPath::ViewportDepthFlip,
    SlowPath::SwizzleInShader,
    SlowPath::BorderInShader,
    SlowPath::LodBiasInShader,
    SlowPath::VertexFormatConverted,
    SlowPath::VertexPulledInShader,
    SlowPath::InstanceRateInShader,
    SlowPath::FanConverted,
    SlowPath::ProvokingRewrite,
    SlowPath::RestartRewrite,
    SlowPath::IndexWidened,
    SlowPath::AdjacencyDropped,
    SlowPath::StencilFacesSplit,
    SlowPath::PointsAsQuads,
    SlowPath::BlendInShader,
    SlowPath::TessellationAsCompute,
    SlowPath::ReinterpretCopy,
    SlowPath::OcclusionCountReplay,
    SlowPath::ReadBackWait,
];

/// The routes `draw` takes.
fn taken<B: HostWindows>(gl: &Gl<B>, draw: impl FnOnce()) -> Vec<SlowPath> {
    let counts = || gl.driver.shared.backend().slow_paths().counts;
    let before = counts();
    draw();
    let after = counts();
    let more = |route: &SlowPath| after[*route as usize] > before[*route as usize];
    ROUTES.into_iter().filter(more).collect()
}

/// A draw takes the device's own way for all it can, and for what WebGPU has not (OpenGL's clip depths, a depth range that runs
/// backwards, channels rearranged, borders, biases, packed or unaligned attributes, instance rates, fans, OpenGL's provoking
/// vertex, other restarts, bytes of indices, adjacency, a reference a face, wide points and the constant's alpha) the
/// driver's, that one alone; what is drawn is the same.
fn each_route_is_taken_where_it_is_needed<B: HostWindows>(gl: &Gl<B>) {
    use SlowPath as R;
    let target = gl.target();
    let depth = gl.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_Z32_FLOAT_S8X24_UINT,
        [SIDE, SIDE, 1],
        1,
        0,
    );
    let white = "#version 330
layout(location = 0) out vec4 colour;
void main() { colour = vec4(1.0); }";
    let picture = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_R8G8B8A8_UNORM, [2, 2, 1], 2, 0);
    gl.write(&picture, 0, [0, 0, 0, 2, 2, 1], &[255; 16], 8);
    gl.write(&picture, 1, [0, 0, 0, 1, 1, 1], &[255; 4], 4);
    let raster = |change: fn(&mut RasterizerState)| {
        gl.raster_of(|state| {
            state.clip_halfz = 1;
            change(state);
        });
    };
    // The depth of the middle of clip space's range and half its length, or of its near end and the whole of it.
    let viewport = |middle: f32, half_of_it: f32| {
        let half = SIDE as f32 / 2.0;
        gl.context.set_viewport_states(
            0,
            &[ViewportState {
                scale: [half, half, half_of_it],
                translate: [half, half, middle],
                swizzle_x: values::ViewportSwizzle(0),
                swizzle_y: values::ViewportSwizzle(2),
                swizzle_z: values::ViewportSwizzle(4),
                swizzle_w: values::ViewportSwizzle(6),
            }],
        );
    };
    let reset = || {
        raster(|_| {});
        viewport(0.0, 1.0);
        gl.blend(0xf, false);
        gl.depth_stencil(None, None);
        gl.framebuffer(&[&target], Some(&depth));
        gl.context.set_stencil_ref(StencilRef { ref_value: [1, 1] });
        for stage in [
            values::MesaShaderStage::MESA_SHADER_VERTEX,
            values::MesaShaderStage::MESA_SHADER_FRAGMENT,
        ] {
            gl.context.bind_sampler_states(stage, 0, &[None]);
            gl.context.set_sampler_views(stage, 0, 0, 1, None);
        }
        over(gl, "0.5", white);
    };
    // A texture sampled in the stage named, by a view of its channels and a sampler.
    let sampled = |vertex: bool, swizzle: [u32; 4], change: &dyn Fn(&mut SamplerState)| {
        let reads = "textureLod(picture, vec2(0.5), 0.0)";
        let [first, last] = if vertex {
            [reads, "read"]
        } else {
            ["vec4(1.0)", reads]
        };
        let sources = [
            format!(
                "#version 330
uniform sampler2D picture;
out vec4 read;
void main() {{
    read = {first};
    gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0, 0.5, 1.0);
}}"
            ),
            format!(
                "#version 330
uniform sampler2D picture;
in vec4 read;
layout(location = 0) out vec4 colour;
void main() {{ colour = {last}; }}"
            ),
        ];
        gl.program(&Sources {
            vertex: Some(&sources[0]),
            fragment: Some(&sources[1]),
            ..Sources::default()
        });
        let format = PIPE_FORMAT_R8G8B8A8_UNORM;
        let view = view_of(
            gl,
            &picture,
            (PIPE_TEXTURE_2D, format),
            [0, 1],
            [0, 0],
            swizzle,
        );
        let mut state = plain_sampler();
        change(&mut state);
        let sampler = gl.context.create_sampler_state(&state).expect("a sampler");
        let stage = match vertex {
            true => values::MesaShaderStage::MESA_SHADER_VERTEX,
            false => values::MesaShaderStage::MESA_SHADER_FRAGMENT,
        };
        gl.context.bind_sampler_states(stage, 0, &[Some(&sampler)]);
        gl.context
            .set_sampler_views(stage, 0, 1, 0, Some(&[Some(&view)]));
    };
    // The square's corners as an attribute of `format` in elements of `stride` bytes, a divisor and a scale from its values; and
    // beside it another, of `beside` elements of nought, one an instance.
    let attribute = |format: u32, stride: u32, divisor: u32, bytes: Vec<u8>, place: &str| {
        let vertex = format!(
            "#version 330
layout(location = 0) in vec4 given;
layout(location = 1) in vec2 moved;
void main() {{
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    gl_Position = vec4({place} + moved, 0.5, 1.0);
}}"
        );
        gl.program(&Sources {
            vertex: Some(&vertex),
            fragment: Some(white),
            ..Sources::default()
        });
        let (held, one) = (gl.buffer(&bytes), gl.buffer(&[0; 32]));
        gl.vertices(
            &[(&held, 0, stride), (&one, 0, 8)],
            &[(0, 0, format, divisor), (1, 0, PIPE_FORMAT_R32G32_FLOAT, 1)],
        );
    };
    let halves = |stride: usize| -> Vec<u8> {
        let corners = [[-1i16, -1], [1, -1], [-1, 1], [1, 1]];
        let element = |c: [i16; 2]| {
            let mut bytes = c.map(|v| (v * i16::MAX).to_le_bytes()).concat();
            bytes.resize(stride, 0);
            bytes
        };
        corners.into_iter().flat_map(element).collect()
    };
    // As 10 bits each: 0 or the largest, so (0 or 1) times two less one.
    let packed: Vec<u8> = [0u32, 1023, 1023 << 10, 1023 | 1023 << 10]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
    let flat = "#version 330
flat in int told;
layout(location = 0) out vec4 colour;
void main() { colour = vec4(told >= 0 ? 1.0 : 0.0); }";
    let numbered = || {
        gl.program(&Sources {
            vertex: Some(
                "#version 330
flat out int told;
void main() {
    told = gl_VertexID;
    gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0, 0.5, 1.0);
}",
            ),
            fragment: Some(flat),
            ..Sources::default()
        });
    };
    let from = |in_memory: bool, mode, size: u16, indices: &[u32], restart: Option<u32>| {
        let bytes: Vec<u8> = indices
            .iter()
            .flat_map(|i| i.to_le_bytes().into_iter().take(size.into()))
            .collect();
        let held = gl.buffer(&bytes);
        let info = DrawInfo {
            index_size: size,
            primitive_restart: restart.is_some(),
            restart_index: restart.unwrap_or(0),
            has_user_indices: in_memory,
            index: DrawInfoIndex {
                resource: (!in_memory).then_some(&held),
                user: in_memory.then_some(&bytes),
            },
            ..drawn(mode)
        };
        gl.draw(&info, &[(0, indices.len() as u32, 0)]);
    };
    let by = |mode, size, indices: &[u32], restart| from(false, mode, size, indices, restart);
    let in_memory = |mode, size, indices: &[u32], restart| from(true, mode, size, indices, restart);
    let constant = |colour: u32, held: [f32; 4]| {
        gl.blend_of(|state| {
            for rt in &mut state.rt {
                rt.blend_enable = 1;
                rt.rgb_src_factor = values::Blendfactor(colour);
                rt.rgb_dst_factor = values::Blendfactor(PIPE_BLENDFACTOR_INV_CONST_ALPHA);
            }
        });
        gl.context.set_blend_color(&BlendColor { color: held });
    };
    let (none, green) = (Vec::new(), [0u32, 1, 2, 3]);
    let plain = || square(gl);
    let nothing = || {};
    let fan = || gl.draw(&drawn(P::MESA_PRIM_TRIANGLE_FAN), &[(0, 4, 0)]);
    let round = || by(P::MESA_PRIM_TRIANGLE_FAN, 4, &[0, 1, 3, 2], None);
    let check = |what: &str, set: &dyn Fn(), draw: &dyn Fn(), routes: Vec<SlowPath>| {
        reset();
        set();
        filled(gl, &target, [0; 4]);
        assert_eq!(taken(gl, draw), routes, "{what}");
        assert_eq!(gl.texels(&target, 0, 0, 4), [255; 64], "{what}");
        gl.ok();
    };
    check("plain", &nothing, &plain, none.clone());
    check(
        "clip depths of OpenGL",
        &|| {
            gl.raster(false);
            viewport(0.5, 0.5);
        },
        &plain,
        vec![R::ClipDepthRewrite],
    );
    check(
        "a depth range backwards",
        &|| viewport(1.0, -1.0),
        &plain,
        vec![R::ViewportDepthFlip],
    );
    check(
        "plain channels",
        &|| sampled(false, green, &|_| {}),
        &plain,
        none.clone(),
    );
    check(
        "channels in the fragment",
        &|| sampled(false, [2, 1, 0, 3], &|_| {}),
        &plain,
        vec![R::SwizzleInShader],
    );
    check(
        "channels in the vertex",
        &|| sampled(true, [2, 1, 0, 3], &|_| {}),
        &plain,
        vec![R::SwizzleInShader],
    );
    check(
        "a border in the fragment",
        &|| {
            sampled(false, green, &|s| {
                s.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
                s.border_color = [0.5f32; 4].map(f32::to_bits);
            });
        },
        &plain,
        vec![R::BorderInShader],
    );
    check(
        "a border in the vertex",
        &|| {
            sampled(true, green, &|s| {
                s.wrap_t = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
                s.border_color = [0.5f32; 4].map(f32::to_bits);
            });
        },
        &plain,
        vec![R::BorderInShader],
    );
    check(
        "a bias",
        &|| sampled(false, green, &|s| s.lod_bias = 0.5),
        &plain,
        vec![R::LodBiasInShader],
    );
    check(
        "attributes of its own",
        &|| attribute(PIPE_FORMAT_R16G16_SNORM, 4, 0, halves(4), "given.xy"),
        &plain,
        none.clone(),
    );
    check(
        "a packed attribute",
        &|| {
            attribute(
                PIPE_FORMAT_B10G10R10A2_UNORM,
                4,
                0,
                packed.clone(),
                "given.zy * 2.0 - 1.0",
            )
        },
        &plain,
        vec![R::VertexFormatConverted],
    );
    check(
        "an unaligned stride",
        &|| attribute(PIPE_FORMAT_R16G16_SNORM, 6, 0, halves(6), "given.xy"),
        &plain,
        vec![R::VertexPulledInShader],
    );
    check(
        "an element past its stride",
        &|| {
            attribute(
                PIPE_FORMAT_R16G16_SNORM,
                0,
                0,
                halves(4),
                "corner + given.zz",
            )
        },
        &plain,
        none.clone(),
    );
    check(
        "every instance",
        &|| {
            attribute(
                PIPE_FORMAT_R16G16_SNORM,
                4,
                1,
                halves(4),
                "corner + given.zz",
            )
        },
        &plain,
        none.clone(),
    );
    check(
        "every second instance",
        &|| {
            attribute(
                PIPE_FORMAT_R16G16_SNORM,
                4,
                2,
                halves(4),
                "corner + given.zz",
            )
        },
        &plain,
        vec![R::InstanceRateInShader],
    );
    // Twice the instances a stream of two elements has, each read by two.
    // A stream of an unaligned stride beside one of every second instance: each its own way.
    check(
        "two attributes each its own way",
        &|| {
            attribute(PIPE_FORMAT_R16G16_SNORM, 6, 0, halves(6), "given.xy");
            let (held, one) = (gl.buffer(&halves(6)), gl.buffer(&[0; 32]));
            gl.vertices(
                &[(&held, 0, 6), (&one, 0, 8)],
                &[
                    (0, 0, PIPE_FORMAT_R16G16_SNORM, 0),
                    (1, 0, PIPE_FORMAT_R32G32_FLOAT, 2),
                ],
            );
        },
        &plain,
        vec![R::VertexPulledInShader, R::InstanceRateInShader],
    );
    // From past the first places a device binds storage at, and between two of them.
    check(
        "a stream from far in its buffer, between places",
        &|| {
            attribute(PIPE_FORMAT_R16G16_SNORM, 4, 0, halves(4), "given.xy");
            let lead = [&[0x55u8; 1030][..], &halves(4)].concat();
            let (held, one) = (gl.buffer(&lead), gl.buffer(&[0; 32]));
            gl.vertices(
                &[(&held, 1030, 4), (&one, 0, 8)],
                &[
                    (0, 0, PIPE_FORMAT_R16G16_SNORM, 0),
                    (1, 0, PIPE_FORMAT_R32G32_FLOAT, 1),
                ],
            );
        },
        &plain,
        vec![R::VertexPulledInShader],
    );
    // Two streams of every second instance, one of them from no place a device fetches at: each is fetched for its step alone.
    check(
        "two attributes of every second instance",
        &|| {
            attribute(
                PIPE_FORMAT_R16G16_SNORM,
                4,
                2,
                halves(4),
                "corner + given.zz",
            );
            let (held, one) = (gl.buffer(&halves(4)), gl.buffer(&[0; 32]));
            gl.vertices(
                &[(&held, 0, 4), (&one, 2, 4)],
                &[
                    (0, 0, PIPE_FORMAT_R16G16_SNORM, 2),
                    (1, 0, PIPE_FORMAT_R16G16_SNORM, 2),
                ],
            );
        },
        &plain,
        vec![R::InstanceRateInShader],
    );
    check(
        "two attributes of every second instance, the first between places",
        &|| {
            attribute(
                PIPE_FORMAT_R16G16_SNORM,
                4,
                2,
                halves(4),
                "corner + given.zz",
            );
            let lead = [&[0u8; 2][..], &halves(4)].concat();
            let (held, one) = (gl.buffer(&lead), gl.buffer(&[0; 32]));
            gl.vertices(
                &[(&held, 2, 4), (&one, 0, 4)],
                &[
                    (0, 0, PIPE_FORMAT_R16G16_SNORM, 2),
                    (1, 0, PIPE_FORMAT_R16G16_SNORM, 2),
                ],
            );
        },
        &plain,
        vec![R::InstanceRateInShader],
    );
    check(
        "every second of four instances",
        &|| {
            attribute(
                PIPE_FORMAT_R16G16_SNORM,
                4,
                2,
                halves(4)[..8].to_vec(),
                "corner + given.zz",
            )
        },
        &|| {
            let info = DrawInfo {
                instance_count: 4,
                ..drawn(P::MESA_PRIM_TRIANGLE_STRIP)
            };
            gl.draw(&info, &[(0, 4, 0)]);
        },
        vec![R::InstanceRateInShader],
    );
    check(
        "a fan",
        &nothing,
        &round,
        vec![R::FanConverted, R::ReadBackWait],
    );
    check(
        "a fan in memory",
        &nothing,
        &|| in_memory(P::MESA_PRIM_TRIANGLE_FAN, 4, &[0, 1, 3, 2], None),
        vec![R::FanConverted],
    );
    check(
        "a draw while a query asks whether anything is",
        &nothing,
        &|| {
            let kind = values::QueryType::PIPE_QUERY_OCCLUSION_PREDICATE;
            let query = gl.begun(kind);
            square(gl);
            gl.context.destroy_query(gl.ended(query));
        },
        none.clone(),
    );
    check(
        "a draw while a query counts its samples",
        &nothing,
        &|| {
            let query = gl.begun(values::QueryType::PIPE_QUERY_OCCLUSION_COUNTER);
            square(gl);
            gl.context.destroy_query(gl.ended(query));
        },
        vec![R::OcclusionCountReplay],
    );
    let round_corners = || {
        gl.program(&Sources {
            vertex: Some(
                "#version 330
void main() {
    vec2 corner = vec2(gl_VertexID == 1 || gl_VertexID == 2, gl_VertexID > 1);
    gl_Position = vec4(corner * 2.0 - 1.0, 0.5, 1.0);
}",
            ),
            fragment: Some(white),
            ..Sources::default()
        });
    };
    check(
        "a fan by vertices",
        &round_corners,
        &fan,
        vec![R::FanConverted],
    );
    check("flat values", &numbered, &plain, vec![R::ProvokingRewrite]);
    check(
        "flat values between others",
        &|| {
            gl.program(&Sources {
                vertex: Some(
                    "#version 410
layout(location = 0) out float before;
layout(location = 1) flat out int told;
layout(location = 2) out float after;
void main() {
    before = float(gl_VertexID);
    told = gl_VertexID;
    after = 1.0 - float(gl_VertexID);
    gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0, 0.5, 1.0);
}",
                ),
                fragment: Some(
                    "#version 410
layout(location = 0) in float before;
layout(location = 1) flat in int told;
layout(location = 2) in float after;
layout(location = 0) out vec4 colour;
void main() { colour = vec4(told >= 0 && abs(before + after - 1.0) < 0.01 ? 1.0 : 0.0); }",
                ),
                ..Sources::default()
            });
        },
        &plain,
        vec![R::ProvokingRewrite],
    );
    check(
        "flat values of the first",
        &|| {
            numbered();
            raster(|state| state.flatshade_first = 1);
        },
        &plain,
        none.clone(),
    );
    check(
        "a restart at the largest",
        &nothing,
        &|| {
            by(
                P::MESA_PRIM_TRIANGLE_STRIP,
                4,
                &[0, 1, 2, 3, u32::MAX],
                Some(u32::MAX),
            )
        },
        none.clone(),
    );
    check(
        "a restart at another",
        &nothing,
        &|| by(P::MESA_PRIM_TRIANGLE_STRIP, 4, &[0, 1, 2, 3, 77], Some(77)),
        vec![R::RestartRewrite, R::ReadBackWait],
    );
    check(
        "a restart in a list",
        &nothing,
        &|| {
            by(
                P::MESA_PRIM_TRIANGLES,
                2,
                &[0, 1, 2, 65535, 2, 1, 3],
                Some(65535),
            )
        },
        vec![R::RestartRewrite, R::ReadBackWait],
    );
    check(
        "bytes of indices",
        &nothing,
        &|| by(P::MESA_PRIM_TRIANGLE_STRIP, 1, &[0, 1, 2, 3], None),
        vec![R::IndexWidened, R::ReadBackWait],
    );
    // The last vertex, numbered as the largest of 16 or of 8 bits, is the third corner's; no other past the fourth is in the
    // picture.
    let numbered_as = |largest: u32| {
        gl.program(&Sources {
            vertex: Some(&format!(
                "#version 330
void main() {{
    int n = gl_VertexID == {largest} ? 2 : gl_VertexID;
    gl_Position = n > 3 ? vec4(9.0) : vec4(vec2(n & 1, n >> 1) * 2.0 - 1.0, 0.5, 1.0);
}}"
            )),
            fragment: Some(white),
            ..Sources::default()
        });
    };
    let numbered_largest = || numbered_as(65535);
    check(
        "the largest index without a restart",
        &numbered_largest,
        &|| by(P::MESA_PRIM_TRIANGLE_STRIP, 2, &[0, 1, 65535, 3], None),
        // The device always restarts there: it is given a list.
        vec![R::RestartRewrite, R::ReadBackWait],
    );
    for (restart, what) in [
        (None, "no restart"),
        (Some(77), "a restart that is not there"),
    ] {
        check(
            &format!("the largest index in memory, {what}"),
            &numbered_largest,
            &|| in_memory(P::MESA_PRIM_TRIANGLE_STRIP, 2, &[0, 1, 65535, 3], restart),
            vec![R::RestartRewrite],
        );
    }
    check(
        "bytes that restart at another, of flat values",
        &numbered,
        &|| by(P::MESA_PRIM_TRIANGLE_STRIP, 1, &[0, 1, 2, 3, 77], Some(77)),
        vec![
            R::ProvokingRewrite,
            R::RestartRewrite,
            R::IndexWidened,
            R::ReadBackWait,
        ],
    );
    check(
        "ranges of bytes, the last first and the first between",
        &nothing,
        &|| {
            let held = gl.buffer(&[0, 1, 2, 2, 1, 3, 3, 1, 2]);
            let info = DrawInfo {
                index_size: 1,
                index: DrawInfoIndex {
                    resource: Some(&held),
                    user: None,
                },
                ..drawn(P::MESA_PRIM_TRIANGLES)
            };
            gl.draw(&info, &[(6, 3, 0), (0, 3, 0), (3, 3, 0)]);
        },
        vec![R::IndexWidened, R::ReadBackWait],
    );
    let numbered_largest_byte = || numbered_as(255);
    check(
        "the largest byte of a list",
        &numbered_largest_byte,
        &|| in_memory(P::MESA_PRIM_TRIANGLES, 1, &[0, 1, 255, 255, 1, 3], None),
        vec![R::IndexWidened],
    );
    check(
        "the largest index of a list in memory",
        &numbered_largest,
        &|| in_memory(P::MESA_PRIM_TRIANGLES, 2, &[0, 1, 65535, 65535, 1, 3], None),
        none.clone(),
    );
    // The same of vertices of a stream, which holds the largest or ends before it: then the index is no vertex's, and the strip may
    // be cut there.
    let many = |count: usize| {
        let corners = halves(4);
        let mut bytes = corners.repeat(count.div_ceil(4));
        bytes.truncate(4 * count);
        bytes[4 * (count - 1)..].copy_from_slice(&corners[8..12]);
        attribute(PIPE_FORMAT_R16G16_SNORM, 4, 0, bytes, "given.xy");
    };
    check(
        "one vertex fewer than the largest index names",
        &|| many(65535),
        &|| by(P::MESA_PRIM_TRIANGLE_STRIP, 2, &green, None),
        none.clone(),
    );
    check(
        "the largest index of as many vertices",
        &|| many(65536),
        &|| by(P::MESA_PRIM_TRIANGLE_STRIP, 2, &[0, 1, 65535, 3], None),
        vec![R::RestartRewrite, R::ReadBackWait],
    );
    check(
        "a restart at the largest index of as many vertices",
        &|| many(65536),
        &|| {
            let twice = [0, 1, 2, 65535, 2, 1, 3];
            by(P::MESA_PRIM_TRIANGLE_STRIP, 2, &twice, Some(65535));
        },
        none.clone(),
    );
    reset();
    many(65532);
    let cut = || by(P::MESA_PRIM_TRIANGLE_STRIP, 2, &[0, 1, 65535, 3], None);
    assert_eq!(taken(gl, cut), none, "the largest index past the vertices");
    gl.ok();
    // Of several ranges the one whose base makes the largest a vertex, among others whose base does not.
    let based = |bases: [i32; 3]| {
        let bytes = [0u16, 1, 65535, 3].map(u16::to_le_bytes).concat();
        let held = gl.buffer(&bytes);
        let info = DrawInfo {
            index_size: 2,
            index: DrawInfoIndex {
                resource: Some(&held),
                user: None,
            },
            ..drawn(P::MESA_PRIM_TRIANGLE_STRIP)
        };
        gl.draw(&info, &bases.map(|base| (0, 4, base)));
    };
    check(
        "the largest index of one range among others",
        &|| many(65536),
        &|| based([4, 0, 4]),
        vec![R::RestartRewrite, R::ReadBackWait],
    );
    reset();
    many(65536);
    assert_eq!(taken(gl, || based([4, 8, 4])), none, "of none of them");
    // A second stream by vertex that ends before it.
    reset();
    many(65536);
    let (long, short) = (gl.buffer(&halves(4).repeat(16384)), gl.buffer(&[0; 64]));
    gl.vertices(
        &[(&long, 0, 4), (&short, 0, 8)],
        &[
            (0, 0, PIPE_FORMAT_R16G16_SNORM, 0),
            (1, 0, PIPE_FORMAT_R32G32_FLOAT, 0),
        ],
    );
    assert_eq!(taken(gl, cut), none, "past the second stream's vertices");
    gl.ok();
    check(
        "vertices past the end between ranges that are not",
        &|| attribute(PIPE_FORMAT_R16G16_SNORM, 4, 0, halves(4), "given.xy"),
        &|| {
            gl.draw(
                &drawn(P::MESA_PRIM_TRIANGLE_STRIP),
                &[(0, 4, 0), (0, 5, 0), (0, 4, 0)],
            )
        },
        vec![R::VertexPulledInShader],
    );
    check(
        "the largest index of a list",
        &|| many(65536),
        &|| by(P::MESA_PRIM_TRIANGLES, 2, &[0, 1, 65535, 65535, 1, 3], None),
        none.clone(),
    );
    check(
        "bytes that restart at their largest",
        &nothing,
        &|| {
            by(
                P::MESA_PRIM_TRIANGLE_STRIP,
                1,
                &[0, 1, 2, 255, 2, 1, 3],
                Some(255),
            )
        },
        vec![R::IndexWidened, R::ReadBackWait],
    );
    check(
        "adjacency by vertices",
        &|| {
            gl.program(&Sources {
                vertex: Some(
                    "#version 330
void main() {
    int corners[6] = int[](0, 1, 2, 2, 1, 3);
    int n = gl_VertexID % 2 == 0 ? corners[gl_VertexID / 2] : 0;
    gl_Position = vec4(vec2(n & 1, n >> 1) * 2.0 - 1.0, 0.5, 1.0);
}",
                ),
                fragment: Some(white),
                ..Sources::default()
            });
        },
        &|| gl.draw(&drawn(P::MESA_PRIM_TRIANGLES_ADJACENCY), &[(0, 12, 0)]),
        vec![R::AdjacencyDropped],
    );
    check(
        "adjacency",
        &nothing,
        &|| {
            let six = [0, 0, 1, 0, 2, 0, 2, 0, 1, 0, 3, 0];
            by(P::MESA_PRIM_TRIANGLES_ADJACENCY, 4, &six, None);
        },
        vec![R::AdjacencyDropped, R::ReadBackWait],
    );
    check(
        "two references",
        &|| {
            gl.depth_stencil_of(None, Some(PIPE_FUNC_ALWAYS), |_| {});
            gl.context.set_stencil_ref(StencilRef { ref_value: [1, 2] });
        },
        &plain,
        vec![R::StencilFacesSplit],
    );
    check(
        "two references of the front alone",
        &|| {
            gl.depth_stencil_of(None, Some(PIPE_FUNC_ALWAYS), |s| s.stencil[1].enabled = 0);
            gl.context.set_stencil_ref(StencilRef { ref_value: [1, 2] });
        },
        &plain,
        none.clone(),
    );
    check(
        "two references and masks, and no stencil",
        &|| {
            gl.depth_stencil_of(None, None, |s| {
                (s.stencil[1].enabled, s.stencil[1].writemask) = (1, 0x0f);
            });
            gl.context.set_stencil_ref(StencilRef { ref_value: [1, 2] });
        },
        &plain,
        none.clone(),
    );
    let point = |size: &str| {
        let vertex = format!(
            "#version 330
void main() {{ gl_Position = vec4(-0.75, -0.75, 0.5, 1.0); gl_PointSize = {size}; }}"
        );
        gl.program(&Sources {
            vertex: Some(&vertex),
            fragment: Some(white),
            ..Sources::default()
        });
        raster(|state| state.point_size_per_vertex = 1);
    };
    check(
        "a wide point",
        &|| point("16.0"),
        &|| gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(3, 1, 0)]),
        vec![R::PointsAsQuads],
    );
    check(
        "the constant's alpha",
        &|| constant(PIPE_BLENDFACTOR_CONST_ALPHA, [0.1, 0.2, 0.3, 1.0]),
        &plain,
        none.clone(),
    );
    check(
        "the constant's colour and alpha, alike",
        &|| constant(PIPE_BLENDFACTOR_CONST_COLOR, [1.0; 4]),
        &plain,
        none.clone(),
    );
}

/// An image is bound as it is where the device sees it so and the program writes its texels through no other, and through a
/// copy where it does not: beside one written of its own level and layers, in another format, or of one slice of a volume. Each
/// is given what was there.
fn an_image_is_copied_only_where_it_must_be<B: HostWindows>(gl: &Gl<B>) {
    let word = PIPE_FORMAT_R32_UINT;
    let made = |target, size, format, first: u32| {
        let mut template = template_of(target, size, 2, format);
        template.bind = PIPE_BIND_SHADER_IMAGE | PIPE_BIND_SAMPLER_VIEW;
        let held = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
        for level in 0..2 {
            let layers = if target == PIPE_TEXTURE_3D {
                size[2] >> level
            } else {
                size[2]
            };
            for z in 0..layers {
                let texels = [first + 10 * level + z; 4].map(u32::to_le_bytes).concat();
                let side = 2 >> level;
                let row = 4 * side;
                let texels = &texels[..(row * side) as usize];
                gl.write(&held, level, [0, 0, z, side, side, 1], texels, row);
            }
        }
        held
    };
    let array = |format, first| made(PIPE_TEXTURE_2D_ARRAY, [2, 2, 5], format, first);
    let (own, other, bytes) = (
        array(word, 100),
        array(word, 200),
        array(PIPE_FORMAT_R8G8B8A8_UNORM, 300),
    );
    let volume = made(PIPE_TEXTURE_3D, [2, 2, 4], word, 400);
    let told = made(PIPE_TEXTURE_2D, [2, 2, 1], word, 0);
    let of = |texture, access: u32, level: u32, [first, last]: [u32; 2], single| ImageView {
        shader_access: access as u16,
        u: ImageViewU {
            tex: ImageViewUTex {
                first_layer: first,
                last_layer: last,
                level,
                single_layer_view: single,
                is_2d_view_of_3d: false,
            },
            ..image(texture, word, (0, 0), [0, 0]).u
        },
        ..image(texture, word, (0, 0), [0, 0])
    };
    let (read, write) = (PIPE_IMAGE_ACCESS_READ, PIPE_IMAGE_ACCESS_WRITE);
    let kinds = ["uimage2D", "uimage2DArray", "uimage3D"];
    let copied = vec![SlowPath::ReinterpretCopy];
    // What is read, as which kind and what it holds, and the level and layer of `own` written beside it.
    for (what, seen, kind, holds, (level, layer), routes) in [
        (
            "another texture",
            of(&other, read, 0, [1, 1], true),
            0,
            201,
            (0, 1),
            vec![],
        ),
        (
            "another level",
            of(&own, read, 1, [1, 1], true),
            0,
            111,
            (0, 1),
            vec![],
        ),
        (
            "the layers before",
            of(&own, read, 0, [0, 1], false),
            1,
            100,
            (0, 2),
            vec![],
        ),
        (
            "the layers after",
            of(&own, read, 0, [2, 3], false),
            1,
            102,
            (0, 1),
            vec![],
        ),
        (
            "the first of its layers",
            of(&own, read, 0, [2, 3], false),
            1,
            102,
            (0, 2),
            copied.clone(),
        ),
        (
            "the last of its layers",
            of(&own, read, 0, [2, 3], false),
            1,
            102,
            (0, 3),
            copied.clone(),
        ),
        (
            "another format",
            of(&bytes, read, 0, [1, 1], true),
            0,
            301,
            (0, 1),
            copied.clone(),
        ),
        (
            "a whole volume",
            of(&volume, read, 0, [0, 3], false),
            2,
            400,
            (0, 1),
            vec![],
        ),
        (
            "a slice",
            of(&volume, read, 0, [2, 2], true),
            0,
            402,
            (0, 1),
            copied,
        ),
    ] {
        let place = if kind == 0 { "at" } else { "ivec3(at, 0)" };
        gl.program(&Sources {
            compute: Some(&format!(
                "#version 430
layout(local_size_x = 1) in;
layout(r32ui, binding = 0) readonly uniform {} seen;
layout(r32ui, binding = 1) writeonly uniform uimage2D told;
layout(r32ui, binding = 2) writeonly uniform uimage2D written;
void main() {{
    ivec2 at = ivec2(0);
    imageStore(told, at, uvec4(imageLoad(seen, {place}).x));
    imageStore(written, at, uvec4(7u));
}}",
                kinds[kind]
            )),
            ..Sources::default()
        });
        gl.write(&told, 0, [0, 0, 0, 2, 2, 1], &[0; 16], 8);
        let stage = values::MesaShaderStage::MESA_SHADER_COMPUTE;
        let images = [
            seen,
            of(&told, write, 0, [0, 0], true),
            of(&own, write, level, [layer; 2], true),
        ];
        gl.context.set_shader_images(stage, 0, 3, 0, Some(&images));
        let run = || {
            gl.context.launch_grid(&GridInfo {
                variable_shared_mem: 0,
                work_dim: 1,
                block: [1; 3],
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
        };
        assert_eq!(taken(gl, run), routes, "{what}");
        assert_eq!(
            gl.texels(&told, 0, 0, 4)[..4],
            u32::to_le_bytes(holds),
            "{what}"
        );
        assert_eq!(gl.texels(&own, 0, layer, 4)[..4], [7, 0, 0, 0], "{what}");
        gl.write(
            &own,
            0,
            [0, 0, layer, 1, 1, 1],
            &(100 + layer).to_le_bytes(),
            4,
        );
    }
    gl.ok();
}

/// Draws without a geometry program count the primitives OpenGL makes of them (its 10.1), of every range and every instance,
/// whether or not anything is drawn of them.
fn a_draw_counts_the_primitives_it_makes<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    over(gl, "0.0", WHITE);
    let made = |draw: &dyn Fn()| -> u64 {
        gl.counted(values::QueryType::PIPE_QUERY_PRIMITIVES_GENERATED, draw)
    };
    let of = |mode: P, n: u32| -> u64 {
        let n = u64::from(n);
        match mode {
            P::MESA_PRIM_POINTS => n,
            P::MESA_PRIM_LINES => n / 2,
            P::MESA_PRIM_LINE_LOOP => {
                if n < 2 {
                    0
                } else {
                    n
                }
            }
            P::MESA_PRIM_LINE_STRIP => n.saturating_sub(1),
            P::MESA_PRIM_TRIANGLES => n / 3,
            P::MESA_PRIM_TRIANGLE_STRIP | P::MESA_PRIM_TRIANGLE_FAN => n.saturating_sub(2),
            P::MESA_PRIM_LINES_ADJACENCY => n / 4,
            P::MESA_PRIM_LINE_STRIP_ADJACENCY => n.saturating_sub(3),
            P::MESA_PRIM_TRIANGLES_ADJACENCY => n / 6,
            _ => n.saturating_sub(4) / 2,
        }
    };
    for mode in [
        P::MESA_PRIM_POINTS,
        P::MESA_PRIM_LINES,
        P::MESA_PRIM_LINE_LOOP,
        P::MESA_PRIM_LINE_STRIP,
        P::MESA_PRIM_TRIANGLES,
        P::MESA_PRIM_TRIANGLE_STRIP,
        P::MESA_PRIM_TRIANGLE_FAN,
        P::MESA_PRIM_LINES_ADJACENCY,
        P::MESA_PRIM_LINE_STRIP_ADJACENCY,
        P::MESA_PRIM_TRIANGLES_ADJACENCY,
        P::MESA_PRIM_TRIANGLE_STRIP_ADJACENCY,
    ] {
        // Counted before the rasterizer, which discards or culls all of them.
        for (discards, culls) in [
            (0, PIPE_FACE_NONE),
            (1, PIPE_FACE_NONE),
            (0, PIPE_FACE_FRONT_AND_BACK),
        ] {
            gl.raster_of(|state| {
                (state.rasterizer_discard, state.cull_face) = (discards, culls);
            });
            for (counts, instances) in [(vec![13], 1), (vec![7, 0, 14], 3), (vec![1], 2)] {
                // Without indices a restart says nothing.
                let info = DrawInfo {
                    instance_count: instances,
                    primitive_restart: instances == 3,
                    ..drawn(mode)
                };
                let ranges: Vec<_> = counts.iter().map(|&n| (2, n, 0)).collect();
                let want: u64 = counts.iter().map(|&n| of(mode, n)).sum();
                assert_eq!(
                    made(&|| gl.draw(&info, &ranges)),
                    want * u64::from(instances),
                    "{mode:?} of {counts:?}, {instances} times"
                );
            }
        }
    }
    gl.ok();
}

/// Without a geometry program a primitive with adjacency is drawn as its own vertices alone, by vertices or by indices, whole
/// or restarted.
fn primitives_with_adjacency_draw_their_own_vertices<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(PLACED),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    let v = |x: u32, y: u32| x + 5 * y;
    let far = v(4, 4);
    // Squares of a pixel at (0, 0) and (2, 1), as each primitive names their corners, the vertices beside them far away; and
    // the line under row 0 and the one under row 2.
    let square = |x, y| [v(x, y), v(x + 1, y), v(x, y + 1), v(x + 1, y + 1)];
    let list = |[a, b, c, d]: [u32; 4]| [a, far, b, far, c, far, c, far, b, far, d, far];
    let strip = |[a, b, c, d]: [u32; 4]| [a, far, b, far, c, far, d, far];
    let two = picture(["#...", "..#.", "....", "...."], [255; 4]);
    let cut = 200;
    for (mode, vertices, restarts) in [
        (
            P::MESA_PRIM_TRIANGLES_ADJACENCY,
            [list(square(0, 0)), list(square(2, 1))].concat(),
            false,
        ),
        (
            P::MESA_PRIM_TRIANGLE_STRIP_ADJACENCY,
            [&strip(square(0, 0))[..], &[cut], &strip(square(2, 1))].concat(),
            true,
        ),
    ] {
        let places = corners();
        let place = |n: &u32| places[8 * *n as usize..][..8].to_vec();
        if !restarts {
            // The vertices themselves, in the order the primitive takes them, after two that no draw names.
            let held = gl.buffer(
                &[
                    &[0; 16][..],
                    &vertices.iter().flat_map(place).collect::<Vec<_>>(),
                ]
                .concat(),
            );
            gl.vertices(&[(&held, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
            filled(gl, &target, [0; 4]);
            gl.draw(&drawn(mode), &[(2, vertices.len() as u32, 0)]);
            assert_eq!(gl.texels(&target, 0, 0, 4), two, "{mode:?} by vertices");
        }
        let held = gl.buffer(&places);
        gl.vertices(&[(&held, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
        for size in [1u16, 2, 4] {
            let bytes: Vec<u8> = vertices
                .iter()
                .flat_map(|i| i.to_le_bytes().into_iter().take(size.into()))
                .collect();
            let indices = gl.buffer(&bytes);
            let info = DrawInfo {
                index_size: size,
                primitive_restart: restarts,
                restart_index: cut,
                index: DrawInfoIndex {
                    resource: Some(&indices),
                    user: None,
                },
                ..drawn(mode)
            };
            filled(gl, &target, [0; 4]);
            gl.draw(&info, &[(0, vertices.len() as u32, 0)]);
            assert_eq!(gl.texels(&target, 0, 0, 4), two, "{mode:?}, {size} bytes");
        }
    }
    // Lines from the middle of one side of the picture to the other, through the middles of row 1's pixels and of row 3's.
    let line = |y: f32| [[9.0f32, 9.0], [-1.0, y], [1.0, y], [9.0, 9.0]].concat();
    let held = gl.buffer(&floats(&[line(-0.25), line(0.75)].concat()));
    gl.vertices(&[(&held, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
    for (mode, ranges) in [
        (P::MESA_PRIM_LINES_ADJACENCY, vec![(0, 8, 0)]),
        (
            P::MESA_PRIM_LINE_STRIP_ADJACENCY,
            vec![(0, 4, 0), (4, 4, 0)],
        ),
    ] {
        filled(gl, &target, [0; 4]);
        gl.draw(&drawn(mode), &ranges);
        let rows = picture(["....", "####", "....", "####"], [255; 4]);
        assert_eq!(gl.texels(&target, 0, 0, 4), rows, "{mode:?}");
    }
    gl.ok();
}

/// A draw with rasterization off, and triangles where both faces are culled, leave the target as it is; points and lines have
/// no face to cull; a scissor whose corners cross holds no pixel.
fn what_draws_nothing_leaves_the_target<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(PLACED),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    // A triangle over the whole target, whose first two corners make a line through its first row and whose first is a pixel's.
    let places = [
        -0.75f32, -0.75, 9.0, -0.75, -0.75, 20.0, -40.0, -40.0, 40.0, -40.0, 0.0, 40.0,
    ];
    let held = gl.buffer(&floats(&places));
    gl.vertices(&[(&held, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
    let (point, line, triangle) = (
        (P::MESA_PRIM_POINTS, (0, 1, 0)),
        (P::MESA_PRIM_LINES, (0, 2, 0)),
        (P::MESA_PRIM_TRIANGLES, (3, 3, 0)),
    );
    let whole = [255; 64].to_vec();
    let shown = |of: P| match of {
        P::MESA_PRIM_POINTS => picture(["#...", "....", "....", "...."], [255; 4]),
        P::MESA_PRIM_LINES => picture(["####", "....", "....", "...."], [255; 4]),
        _ => whole.clone(),
    };
    for (what, discards, cull, keeps_triangles, keeps_rest) in [
        ("plain", 0, PIPE_FACE_NONE, true, true),
        ("no rasterization", 1, PIPE_FACE_NONE, false, false),
        (
            "both faces culled",
            0,
            PIPE_FACE_FRONT_AND_BACK,
            false,
            true,
        ),
    ] {
        gl.raster_of(|state| {
            state.rasterizer_discard = discards;
            state.cull_face = cull;
        });
        for (mode, range) in [point, line, triangle] {
            filled(gl, &target, [0; 4]);
            gl.draw(&drawn(mode), &[range]);
            let kept = if mode == P::MESA_PRIM_TRIANGLES {
                keeps_triangles
            } else {
                keeps_rest
            };
            let want = if kept { shown(mode) } else { vec![0; 64] };
            assert_eq!(gl.texels(&target, 0, 0, 4), want, "{what}, {mode:?}");
        }
    }
    gl.raster(true);
    for (minx, miny, maxx, maxy, rows) in [
        (1, 1, 3, 4, ["....", ".##.", ".##.", ".##."]),
        (3, 1, 1, 4, ["....", "....", "....", "...."]),
        (1, 3, 3, 1, ["....", "....", "....", "...."]),
        (2, 0, 9, 9, ["..##", "..##", "..##", "..##"]),
    ] {
        filled(gl, &target, [0; 4]);
        let scissor = ScissorState {
            minx,
            miny,
            maxx,
            maxy,
        };
        gl.context.set_scissor_states(0, &[scissor]);
        gl.draw(&drawn(triangle.0), &[triangle.1]);
        let want = picture(rows, [255; 4]);
        assert_eq!(
            gl.texels(&target, 0, 0, 4),
            want,
            "({minx}, {miny}) to ({maxx}, {maxy})"
        );
    }
    gl.ok();
}

/// A draw into a target of four samples writes those its mask leaves in, in every pixel and by both faces where each has its own
/// stencil reference; a mask of all of them, or of a target of one, leaves none out.
fn a_sample_mask_keeps_the_samples_it_leaves_out<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let of = |format, samples| gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, samples);
    let stencil = PIPE_FORMAT_Z32_FLOAT_S8X24_UINT;
    let whole = area(0, 0, 0, 4, 4, 1);
    for (samples, mask, red) in [
        (4, 0b1111, 255),
        (4, 0b0011, 128),
        (4, 0b1000, 64),
        (4, 0xffff_fff0, 0),
        (4, 0xffff_ff7d, 191),
        (0, 0b0000, 255),
    ] {
        for faces in [false, true] {
            let (drawn_in, depth) = (of(format, samples), of(stencil, samples));
            gl.framebuffer(&[&drawn_in], Some(&depth));
            gl.context.clear(
                PIPE_CLEAR_COLOR0 | PIPE_CLEAR_STENCIL,
                0,
                0,
                None,
                &[0; 4],
                0.0,
                0,
            );
            gl.raster_of(|state| state.multisample = 1);
            gl.depth_stencil(None, faces.then_some(PIPE_FUNC_ALWAYS));
            gl.context.set_stencil_ref(StencilRef { ref_value: [1, 2] });
            gl.context.set_sample_mask(mask);
            // The left half by a triangle pair turned one way, its back as rows go down, the right half by one turned the other.
            gl.program(&Sources {
                vertex: Some(
                    "#version 330
void main() {
    int n = gl_VertexID % 6;
    vec2 corner = vec2(n == 1 || n == 3 || n == 4, n == 2 || n == 4 || n == 5);
    if (gl_VertexID > 5) corner = vec2(2.0 - corner.x, corner.y);
    gl_Position = vec4(corner.x - 1.0, corner.y * 2.0 - 1.0, 0.0, 1.0);
}",
                ),
                fragment: Some(WHITE),
                ..Sources::default()
            });
            gl.vertices(&[], &[]);
            let _ = whole;
            gl.draw(&drawn(P::MESA_PRIM_TRIANGLES), &[(0, 12, 0)]);
            gl.context.set_sample_mask(u32::MAX);
            let single = gl.target();
            gl.context.blit(&blit(
                (&drawn_in, 0, whole),
                (&single, 0, whole),
                PIPE_MASK_RGBA,
            ));
            let got = gl.texels(&single, 0, 0, 4);
            super::settings::near(
                &got,
                &[red; 64],
                &format!("{samples} by {mask:#b}, faces {faces}"),
            );
            // The stencil each face left is what a test for it lets through.
            if faces {
                gl.framebuffer(&[&drawn_in], Some(&depth));
                gl.context
                    .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &[0; 4], 0.0, 0);
                gl.depth_stencil_of(None, Some(PIPE_FUNC_EQUAL), |s| s.stencil[1].enabled = 0);
                over(gl, "0.0", WHITE);
                square(gl);
                let single = gl.target();
                gl.context.blit(&blit(
                    (&drawn_in, 0, whole),
                    (&single, 0, whole),
                    PIPE_MASK_RGBA,
                ));
                let row = [[0; 8], [red; 8]].concat();
                let got = gl.texels(&single, 0, 0, 4);
                super::settings::near(&got, &row.repeat(4), &format!("the front of {mask:#b}"));
            }
        }
    }
    gl.ok();
}
