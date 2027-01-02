//! A call that cannot be made is refused by itself: its context alone is told it was at fault, what it would have changed stays,
//! and the device and every other context go on.

use super::contexts::beside;
use super::seen::into;
use super::settings::{filled, over, square};
use super::stages::{PLAIN, plain_sampler, view_of};
use super::*;
use values::MesaPrim as P;

on_each_device! {
    each_call_that_cannot_be_made_is_refused_alone;
}

/// Draws a square of what a program reads through `view`, a sampler of the kind `kind`.
fn draw_reading<B: HostWindows>(
    gl: &Gl<B>,
    view: &Arc<<Driver<B> as Gallium>::SamplerView>,
    kind: &str,
) {
    let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
    over(
        gl,
        "0.0",
        &format!(
            "#version 330
uniform {kind} one;
layout(location = 0) out vec4 colour;
void main() {{ colour = vec4(texelFetch(one, ivec2(0), 0)); }}"
        ),
    );
    let sampler = gl.context.create_sampler_state(&plain_sampler());
    let sampler = sampler.expect("a sampler");
    gl.context
        .bind_sampler_states(fragment, 0, &[Some(&sampler)]);
    gl.context
        .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(view)]));
    square(gl);
}

/// Draws a square with a texture of `format` bound at `unit`, and a sampler changed by `change`.
fn sampled_at<B: HostWindows>(
    gl: &Gl<B>,
    unit: u32,
    format: u32,
    change: impl FnOnce(&mut SamplerState),
) {
    let texture = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
    let own = (PIPE_TEXTURE_2D, format);
    let view = view_of(gl, &texture, own, [0, 0], [0, 0], PLAIN);
    let mut state = plain_sampler();
    change(&mut state);
    let sampler = gl.context.create_sampler_state(&state).expect("a sampler");
    let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
    gl.context
        .bind_sampler_states(fragment, unit, &[Some(&sampler)]);
    gl.context
        .set_sampler_views(fragment, unit, 1, 0, Some(&[Some(&view)]));
    square(gl);
}

/// Draws into a framebuffer of no surface and of that size.
fn empty<B: HostWindows>(gl: &Gl<B>, [width, height]: [u16; 2]) {
    let surface = || Surface {
        reference: Reference { count: 0 },
        format: values::Format(PIPE_FORMAT_NONE),
        nr_samples: 0,
        first_layer: 0,
        last_layer: 0,
        level: 0,
        texture: None,
    };
    gl.context.set_framebuffer_state(&FramebufferState {
        width: width.into(),
        height: height.into(),
        layers: 0,
        samples: 0,
        nr_cbufs: 0,
        pls_enabled: false,
        downscale_cbufs: false,
        _pad: 0,
        viewmask: 0,
        cbufs: std::array::from_fn(|_| surface()),
        zsbuf: surface(),
        resolve: None,
    });
    square(gl);
}

/// Makes `call` with two layers of an array as the target, seen in another format than theirs, which hold what they held after.
fn layered<B: HostWindows>(gl: &Gl<B>, call: impl FnOnce(&Gl<B>)) {
    let held = PIPE_FORMAT_R8G8B8A8_UNORM;
    let layers = gl.texture(PIPE_TEXTURE_2D_ARRAY, held, [SIDE, SIDE, 2], 1, 0);
    for layer in 0..2 {
        gl.write(&layers, 0, [0, 0, layer, SIDE, SIDE, 1], &[6; 64], 16);
    }
    let surface = |of: Option<&'_ Held<B>>, format| Surface {
        reference: Reference { count: 0 },
        format: values::Format(format),
        nr_samples: 0,
        first_layer: 0,
        last_layer: u32::from(of.is_some()),
        level: 0,
        texture: None,
    };
    let mut cbufs: [Surface<'_, Resource<B>>; 8] = std::array::from_fn(|_| surface(None, 0));
    cbufs[0] = Surface {
        texture: Some(&layers),
        ..surface(Some(&layers), PIPE_FORMAT_R32_UINT)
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
        zsbuf: surface(None, 0),
        resolve: None,
    });
    call(gl);
    for layer in 0..2 {
        assert_eq!(gl.texels(&layers, 0, layer, 4), [6; 64]);
    }
}

/// Adds to a texel of `texture`, seen as numbers of 32 bits.
fn added<B: HostWindows>(gl: &Gl<B>, texture: &Held<B>) {
    let word = PIPE_FORMAT_R32_UINT;
    let source = "#version 430
layout(local_size_x = 1) in;
layout(r32ui, binding = 0) uniform uimage2D p;
void main() { imageAtomicAdd(p, ivec2(0), 1u); }";
    super::seen::run(
        gl,
        source,
        super::seen::image(texture, word, (0, 0), [0, 0]),
    );
}

/// Blits a texture of `format` into `target`, each seen as numbers of 32 bits.
fn numbers_of<B: HostWindows>(gl: &Gl<B>, format: u32, target: &Held<B>) {
    let from = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
    let whole = area(0, 0, 0, 4, 4, 1);
    let mut info = blit((&from, 0, whole), (target, 0, whole), PIPE_MASK_RGBA);
    let word = values::Format(PIPE_FORMAT_R32_UINT);
    (info.src.format, info.dst.format) = (word, word);
    gl.context.blit(&info);
}

/// Draws a square of what a texture of `format` holds, turned, into it.
fn fetching<B: HostWindows>(gl: &Gl<B>, format: u32) {
    let held = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
    into(gl, &held, format);
    over(
        gl,
        "0.0",
        "#version 330
#extension GL_EXT_shader_framebuffer_fetch_non_coherent : require
layout(noncoherent, location = 0) inout vec4 colour;
void main() { colour = colour.gbra; }",
    );
    square(gl);
}

fn stream<'a, B: Gpu>(buffer: &'a Held<B>, user: bool) -> VertexBuffer<'a, Resource<B>> {
    VertexBuffer {
        is_user_buffer: user,
        buffer_offset: 0,
        buffer: VertexBufferBuffer {
            resource: Some(buffer),
        },
    }
}

/// Draws a wide point, of a vertex or of a geometry program, whose fragment program reads the last location the device passes a value
/// at and its place in the point.
fn wide_point_reading<B: HostWindows>(gl: &Gl<B>, by_geometry: bool) {
    let point = "gl_Position = vec4(0.0, 0.0, 0.0, 1.0); gl_PointSize = 4.0;";
    let geometry = format!(
        "#version 430
layout(points) in;
layout(points, max_vertices = 1) out;
void main() {{ {point} EmitVertex(); }}"
    );
    gl.program(&Sources {
        vertex: Some(&format!("#version 430\nvoid main() {{ {point} }}")),
        geometry: by_geometry.then_some(geometry.as_str()),
        ..Sources::default()
    });
    let kept = gl.context.set.borrow().shaders[Stage::Geometry as usize].clone();
    let last = gl.driver.shared.caps.limits.inter_stage_slots - 1;
    gl.program(&Sources {
        fragment: Some(&format!(
            "#version 430
layout(location = {last}) in vec4 last;
layout(location = 0) out vec4 colour;
void main() {{ colour = last + gl_PointCoord.xyxy; }}"
        )),
        ..Sources::default()
    });
    gl.context.bind_gs_state(kept.as_ref());
    gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 1, 0)]);
}

/// Each of these calls, one a context, leaves its target as it was and its context at fault; a draw by another context of the
/// same device follows each.
fn each_call_that_cannot_be_made_is_refused_alone<B: HostWindows>(gl: &Gl<B>) {
    type Call<B> = fn(&Gl<B>, &Held<B>, &Held<B>);
    let calls: [(&str, Call<B>); 71] = [
        (
            "a draw sampling a unit with no texture bound",
            |gl, _, _| {
                let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
                over(
                    gl,
                    "0.0",
                    "#version 330
uniform sampler2D one;
layout(location = 0) out vec4 colour;
void main() { colour = texture(one, vec2(0.5)); }",
                );
                let sampler = gl.context.create_sampler_state(&plain_sampler());
                let sampler = sampler.expect("a sampler");
                gl.context
                    .bind_sampler_states(fragment, 0, &[Some(&sampler)]);
                square(gl);
            },
        ),
        ("a clear within a scissor", |gl, _, _| {
            let whole = ScissorState {
                minx: 0,
                miny: 0,
                maxx: 4,
                maxy: 4,
            };
            gl.context
                .clear(PIPE_CLEAR_COLOR0, 0, 0, Some(&whole), &[0; 4], 0.0, 0);
        }),
        ("a blended blit", |gl, target, _| {
            let from = gl.target();
            let whole = area(0, 0, 0, 4, 4, 1);
            let info = BlitInfo {
                alpha_blend: true,
                ..blit((&from, 0, whole), (target, 0, whole), PIPE_MASK_RGBA)
            };
            gl.context.blit(&info);
        }),
        ("a blit through window rectangles", |gl, target, _| {
            let from = gl.target();
            let whole = area(0, 0, 0, 4, 4, 1);
            let info = BlitInfo {
                num_window_rectangles: 1,
                ..blit((&from, 0, whole), (target, 0, whole), PIPE_MASK_RGBA)
            };
            gl.context.blit(&info);
        }),
        ("a blit into one sample", |gl, target, _| {
            let from = gl.target();
            let whole = area(0, 0, 0, 4, 4, 1);
            let info = BlitInfo {
                dst_sample: 1,
                ..blit((&from, 0, whole), (target, 0, whole), PIPE_MASK_RGBA)
            };
            gl.context.blit(&info);
        }),
        ("a blit of texels seen as no format", |gl, target, _| {
            let from = gl.target();
            let whole = area(0, 0, 0, 4, 4, 1);
            let mut info = blit((&from, 0, whole), (target, 0, whole), PIPE_MASK_RGBA);
            info.src.format = values::Format(PIPE_FORMAT_NONE);
            gl.context.blit(&info);
        }),
        ("a blit into texels seen as no format", |gl, target, _| {
            let from = gl.target();
            let whole = area(0, 0, 0, 4, 4, 1);
            let mut info = blit((&from, 0, whole), (target, 0, whole), PIPE_MASK_RGBA);
            info.dst.format = values::Format(PIPE_FORMAT_NONE);
            gl.context.blit(&info);
        }),
        ("a blit of texels seen as smaller ones", |gl, target, _| {
            numbers_of(gl, PIPE_FORMAT_R32G32_UINT, target);
        }),
        ("samples resolved as another format's", |gl, _, _| {
            let (rgba, bgra) = (PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_B8G8R8A8_UNORM);
            let of =
                |format, samples| gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, samples);
            let (samples, single) = (of(rgba, 4), of(bgra, 0));
            let whole = area(0, 0, 0, 4, 4, 1);
            let mut info = blit((&samples, 0, whole), (&single, 0, whole), PIPE_MASK_RGBA);
            info.src.format = values::Format(bgra);
            gl.context.blit(&info);
        }),
        ("a blit of depths seen as numbers", |gl, target, _| {
            numbers_of(gl, PIPE_FORMAT_Z32_FLOAT, target);
        }),
        ("a draw into nothing", |gl, _, _| empty(gl, [0, 0])),
        ("patches of bytes of indices", |gl, _, buffer| {
            super::ways::bound(gl, "by tessellation");
            let info = DrawInfo {
                index_size: 1,
                index: DrawInfoIndex {
                    resource: Some(buffer),
                    user: None,
                },
                ..drawn(P::MESA_PRIM_PATCHES)
            };
            gl.draw(&info, &[(0, 1, 0)]);
        }),
        ("patches of indices in memory", |gl, _, _| {
            super::ways::bound(gl, "by tessellation");
            let info = DrawInfo {
                index_size: 4,
                has_user_indices: true,
                index: DrawInfoIndex {
                    resource: None,
                    user: Some(&[0; 4]),
                },
                ..drawn(P::MESA_PRIM_PATCHES)
            };
            gl.draw(&info, &[(0, 1, 0)]);
        }),
        ("a bias to a level of integers", |gl, _, _| {
            sampled_at(gl, 0, PIPE_FORMAT_R8G8B8A8_UINT, |state| {
                state.lod_bias = 1.0
            });
        }),
        ("a bias at a unit no program has", |gl, _, _| {
            sampled_at(gl, 20, PIPE_FORMAT_R8G8B8A8_UNORM, |state| {
                state.lod_bias = 1.0
            });
        }),
        ("a border at a unit no program has", |gl, _, _| {
            sampled_at(gl, 20, PIPE_FORMAT_R8G8B8A8_UNORM, |state| {
                state.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
            });
        }),
        ("a draw into no row", |gl, _, _| empty(gl, [3, 0])),
        ("a draw into no column", |gl, _, _| empty(gl, [0, 3])),
        ("a count of a strip that restarts", |gl, _, buffer| {
            let info = DrawInfo {
                index_size: 4,
                primitive_restart: true,
                restart_index: 3,
                index: DrawInfoIndex {
                    resource: Some(buffer),
                    user: None,
                },
                ..drawn(P::MESA_PRIM_TRIANGLE_STRIP)
            };
            let made = gl.begun(values::QueryType::PIPE_QUERY_PRIMITIVES_GENERATED);
            gl.draw(&info, &[(0, 4, 0)]);
            gl.context.destroy_query_active_query(made);
        }),
        ("a target of depths seen as numbers", |gl, _, _| {
            let depth = PIPE_FORMAT_Z32_FLOAT;
            let deep = gl.texture(PIPE_TEXTURE_2D, depth, [SIDE, SIDE, 1], 1, 0);
            into(gl, &deep, PIPE_FORMAT_R32_FLOAT);
        }),
        ("numbers seen as depths", |gl, _, _| {
            let float = PIPE_FORMAT_R32_FLOAT;
            let numbers = gl.texture(PIPE_TEXTURE_2D, float, [SIDE, SIDE, 1], 1, 0);
            let seen = (PIPE_TEXTURE_2D, PIPE_FORMAT_Z32_FLOAT);
            let view =
                super::stages::view_of(gl, &numbers, seen, [0; 2], [0; 2], super::stages::PLAIN);
            let sampler = gl
                .context
                .create_sampler_state(&super::stages::plain_sampler());
            let sampler = sampler.expect("a sampler");
            let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
            gl.context
                .bind_sampler_states(fragment, 0, &[Some(&sampler)]);
            gl.context
                .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(&view)]));
            over(
                gl,
                "0.0",
                "#version 330
uniform sampler2D s;
layout(location = 0) out vec4 colour;
void main() { colour = texelFetch(s, ivec2(0), 0); }",
            );
            square(gl);
        }),
        ("a clear of layers seen in another format", |gl, _, _| {
            layered(gl, |gl| {
                gl.context
                    .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &[0; 4], 0.0, 0);
            });
        }),
        ("a draw into layers seen in another format", |gl, _, _| {
            layered(gl, |gl| {
                gl.context.set_patch_vertices(1);
                gl.program(&Sources {
                    vertex: Some("#version 400\nvoid main() { gl_Position = vec4(0.0); }"),
                    geometry: Some(
                        "#version 400
layout(points) in;
layout(points, max_vertices = 1) out;
void main() { gl_Position = vec4(0.0); gl_Layer = 1; EmitVertex(); }",
                    ),
                    fragment: Some("#version 400\nlayout(location = 0) out uvec4 c;\nvoid main() { c = uvec4(1u); }"),
                    ..Sources::default()
                });
                gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 1, 0)]);
            });
        }),
        ("a fetched target seen in another format", |gl, _, _| {
            let seen = gl.target();
            into(gl, &seen, PIPE_FORMAT_R8G8B8A8_SRGB);
            over(
                gl,
                "0.0",
                "#version 330
#extension GL_EXT_shader_framebuffer_fetch_non_coherent : require
layout(noncoherent, location = 0) inout vec4 colour;
void main() { colour = colour.gbra; }",
            );
            square(gl);
        }),
        ("a fetched target of whole numbers", |gl, _, _| {
            fetching(gl, PIPE_FORMAT_R8G8B8A8_UINT);
        }),
        ("a fetched target of signed whole numbers", |gl, _, _| {
            fetching(gl, PIPE_FORMAT_R8G8B8A8_SINT);
        }),
        ("a fetched target there is none of", |gl, _, _| {
            gl.framebuffer(&[], None);
            over(
                gl,
                "0.0",
                "#version 330
#extension GL_EXT_shader_framebuffer_fetch_non_coherent : require
layout(noncoherent, location = 0) inout vec4 colour;
void main() { colour = colour.gbra; }",
            );
            square(gl);
        }),
        ("an atomic on texels of another size", |gl, _, _| {
            let wide = PIPE_FORMAT_R32G32_UINT;
            let texture = gl.texture(PIPE_TEXTURE_2D, wide, [SIDE, SIDE, 1], 1, 0);
            added(gl, &texture);
        }),
        ("an atomic on samples", |gl, _, _| {
            let word = PIPE_FORMAT_R32_UINT;
            let texture = gl.texture(PIPE_TEXTURE_2D, word, [SIDE, SIDE, 1], 1, 4);
            added(gl, &texture);
        }),
        ("rows further apart than a number tells", |gl, target, _| {
            let usage = values::MapFlags(PIPE_MAP_WRITE);
            let two = pipe_box([0, 0, 0, 1, 1, 2]);
            gl.context
                .texture_subdata(target, 0, usage, &two, &[1; 64], 4, 1 << 40);
        }),
        ("a target seen as no format", |gl, _, _| {
            into(gl, &gl.target(), PIPE_FORMAT_NONE);
        }),
        ("a copy of a buffer into a texture", |gl, target, buffer| {
            let one = area(0, 0, 0, 1, 1, 1);
            gl.context
                .resource_copy_region(target, 0, 0, 0, 0, buffer, 0, &one);
        }),
        ("texels past those given", |gl, target, _| {
            let usage = values::MapFlags(PIPE_MAP_WRITE);
            let whole = pipe_box([0, 0, 0, 4, 4, 1]);
            gl.context
                .texture_subdata(target, 0, usage, &whole, &[1; 63], 16, 64);
        }),
        ("a draw without a depth and stencil state", |gl, _, _| {
            gl.context.bind_depth_stencil_alpha_state(None);
            square(gl);
        }),
        ("a draw without a rasterizer state", |gl, _, _| {
            gl.context.bind_rasterizer_state(None);
            square(gl);
        }),
        ("a draw without a blend", |gl, _, _| {
            gl.context.bind_blend_state(None);
            square(gl);
        }),
        ("a draw without vertex elements", |gl, _, _| {
            gl.context.bind_vertex_elements_state(None);
            square(gl);
        }),
        ("a draw without a vertex program", |gl, _, _| {
            gl.context.bind_vs_state(None);
            square(gl);
        }),
        ("a draw without a fragment program", |gl, _, _| {
            gl.context.bind_fs_state(None);
            square(gl);
        }),
        ("a draw of its arguments from no buffer", |gl, _, _| {
            let none = DrawIndirectInfo {
                offset: 0,
                stride: 0,
                draw_count: 1,
                indirect_draw_count_offset: 0,
                buffer: None,
                indirect_draw_count: None,
                count_from_stream_output: None,
            };
            let info = drawn(P::MESA_PRIM_TRIANGLE_STRIP);
            gl.context.draw_vbo(&info, 0, Some(&none), &[]);
        }),
        ("a draw counted by a buffer", |gl, _, _| {
            // What a draw of the same arguments would be made by.
            let buffer = &gl.buffer(&[4u32, 1, 0, 0].map(u32::to_le_bytes).concat());
            let counted = DrawIndirectInfo {
                offset: 0,
                stride: 0,
                draw_count: 1,
                indirect_draw_count_offset: 0,
                buffer: Some(buffer),
                indirect_draw_count: Some(buffer),
                count_from_stream_output: None,
            };
            let info = drawn(P::MESA_PRIM_TRIANGLE_STRIP);
            gl.context.draw_vbo(&info, 0, Some(&counted), &[]);
        }),
        ("a draw counted by what was streamed", |gl, _, _| {
            let buffer = &gl.buffer(&[4u32, 1, 0, 0].map(u32::to_le_bytes).concat().repeat(4));
            let made = gl.context.create_stream_output_target(buffer, 0, 64);
            let streamed = Arc::new(made.expect("a target"));
            let counted = DrawIndirectInfo {
                offset: 0,
                stride: 0,
                draw_count: 1,
                indirect_draw_count_offset: 0,
                buffer: Some(buffer),
                indirect_draw_count: None,
                count_from_stream_output: Some(&streamed),
            };
            let info = drawn(P::MESA_PRIM_TRIANGLE_STRIP);
            gl.context.draw_vbo(&info, 0, Some(&counted), &[]);
        }),
        (
            "an evaluation program without a control program",
            |gl, _, _| {
                super::ways::bound(gl, "by tessellation");
                gl.context.bind_tcs_state(None);
                gl.draw(&drawn(P::MESA_PRIM_PATCHES), &[(0, 1, 0)]);
            },
        ),
        (
            "an evaluation program before a geometry program without a control program",
            |gl, _, _| {
                super::ways::bound(gl, "by both");
                gl.context.bind_tcs_state(None);
                gl.draw(&drawn(P::MESA_PRIM_PATCHES), &[(0, 1, 0)]);
            },
        ),
        (
            "patches before a geometry program without tessellation",
            |gl, _, _| {
                gl.context.set_patch_vertices(1);
                super::ways::bound(gl, "by a geometry program");
                gl.draw(&drawn(P::MESA_PRIM_PATCHES), &[(0, 4, 0)]);
            },
        ),
        (
            "a wide point with no place left for its coordinate",
            |gl, _, _| {
                wide_point_reading(gl, false);
            },
        ),
        (
            "a geometry program's wide point with no place left for its coordinate",
            |gl, _, _| wide_point_reading(gl, true),
        ),
        ("patches without tessellation", |gl, _, _| {
            gl.context.set_patch_vertices(1);
            gl.draw(&drawn(P::MESA_PRIM_PATCHES), &[(0, 4, 0)]);
        }),
        ("a draw of indices from no buffer", |gl, _, _| {
            let info = DrawInfo {
                index_size: 4,
                ..drawn(P::MESA_PRIM_TRIANGLE_STRIP)
            };
            gl.draw(&info, &[(0, 4, 0)]);
        }),
        ("a dispatch without a program", |gl, _, _| {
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
        }),
        ("constants past the last slot", |gl, _, buffer| {
            let range = ConstantBuffer {
                buffer: Some(buffer),
                buffer_offset: 0,
                buffer_size: 16,
                user_buffer: None,
            };
            let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
            gl.context
                .set_constant_buffer(fragment, PIPE_MAX_CONSTANT_BUFFERS, Some(&range));
        }),
        ("storage past the last slot", |gl, _, buffer| {
            let range = [ShaderBuffer {
                buffer: Some(buffer),
                buffer_offset: 0,
                buffer_size: 16,
            }];
            let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
            gl.context
                .set_shader_buffers(fragment, PIPE_MAX_SHADER_BUFFERS, 1, Some(&range), 0);
        }),
        ("images past the last slot", |gl, target, _| {
            let format = target.template.format.0;
            let view = [super::seen::image(target, format, (0, 0), [0, 0])];
            let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
            gl.context
                .set_shader_images(fragment, PIPE_MAX_SHADER_IMAGES, 1, 0, Some(&view));
        }),
        ("a condition on a timestamp", |gl, _, _| {
            let kind = values::QueryType::PIPE_QUERY_TIMESTAMP;
            let stamp = gl.context.create_query_end_only_query(kind, 0);
            let wait = values::RenderCondFlag(PIPE_RENDER_COND_WAIT);
            let stamp = stamp.expect("a timestamp");
            gl.context
                .render_condition_end_only_query(&stamp, true, wait);
            gl.context.destroy_query_end_only_query(stamp);
        }),
        ("texels written into samples", |gl, _, _| {
            let format = PIPE_FORMAT_R8G8B8A8_UNORM;
            let many = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 4);
            gl.write(&many, 0, [0, 0, 0, 4, 4, 1], &[1; 64], 16);
        }),
        ("more attributes than there are", |gl, _, _| {
            let one = VertexElement {
                src_offset: 0,
                vertex_buffer_index: 0,
                dual_slot: false,
                src_format: PIPE_FORMAT_R32_FLOAT as u8,
                src_stride: 4,
                instance_divisor: 0,
            };
            let made = gl.context.create_vertex_elements_state(&[one; 33]);
            assert!(made.is_none());
        }),
        ("faces filled apart, both kept", |gl, _, _| {
            gl.raster_of_none(|state| state.fill_back = PIPE_POLYGON_MODE_LINE);
        }),
        ("a stippled polygon", |gl, _, _| {
            gl.raster_of_none(|state| state.poly_stipple_enable = 1);
        }),
        ("a blit into texels seen as larger ones", |gl, _, _| {
            let own = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_R32_UINT, [SIDE, SIDE, 1], 1, 0);
            let wide = PIPE_FORMAT_R32G32_UINT;
            let wide = gl.texture(PIPE_TEXTURE_2D, wide, [SIDE, SIDE, 1], 1, 0);
            let whole = area(0, 0, 0, 4, 4, 1);
            let mut info = blit((&own, 0, whole), (&wide, 0, whole), PIPE_MASK_RGBA);
            info.dst.format = values::Format(PIPE_FORMAT_R32_UINT);
            gl.context.blit(&info);
        }),
        (
            "a second stream of the program's memory",
            |gl, _, buffer| {
                gl.context
                    .set_vertex_buffers(&[false, true].map(|user| stream(buffer, user)));
            },
        ),
        ("a third stream of the program's memory", |gl, _, buffer| {
            gl.context
                .set_vertex_buffers(&[false, false, true].map(|user| stream(buffer, user)));
        }),
        ("a first stream of the program's memory", |gl, _, buffer| {
            gl.context
                .set_vertex_buffers(&[true, false].map(|user| stream(buffer, user)));
        }),
        ("a stream of the program's memory", |gl, _, buffer| {
            gl.context.set_vertex_buffers(&[stream(buffer, true)]);
        }),
        ("constants of another length than given", |gl, _, _| {
            let short = ConstantBuffer {
                buffer: None,
                buffer_offset: 0,
                buffer_size: 32,
                user_buffer: Some(&[1; 16]),
            };
            let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
            gl.context.set_constant_buffer(fragment, 0, Some(&short));
        }),
        ("workgroup memory sized at the dispatch", |gl, _, _| {
            gl.program(&Sources {
                compute: Some("#version 430\nlayout(local_size_x = 1) in; void main() {}"),
                ..Sources::default()
            });
            gl.context.launch_grid(&GridInfo {
                variable_shared_mem: 64,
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
        }),
        ("a draw reading samples in another format", |gl, _, _| {
            let format = PIPE_FORMAT_R8G8B8A8_UNORM;
            let many = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 4);
            let seen = (PIPE_TEXTURE_2D, PIPE_FORMAT_R32_UINT);
            draw_reading(
                gl,
                &view_of(gl, &many, seen, [0, 0], [0, 0], PLAIN),
                "usampler2DMS",
            );
        }),
        ("a draw reading texels of another size", |gl, _, _| {
            let format = PIPE_FORMAT_R8G8B8A8_UNORM;
            let one = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
            let seen = (PIPE_TEXTURE_2D, PIPE_FORMAT_R16_UINT);
            draw_reading(
                gl,
                &view_of(gl, &one, seen, [0, 0], [0, 0], PLAIN),
                "usampler2D",
            );
        }),
        ("a target of samples seen in another format", |gl, _, _| {
            let format = PIPE_FORMAT_R8G8B8A8_UNORM;
            let many = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 4);
            into(gl, &many, PIPE_FORMAT_R32_UINT);
        }),
        ("a target seen as texels of another size", |gl, _, _| {
            let format = PIPE_FORMAT_R8G8B8A8_UNORM;
            let one = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
            into(gl, &one, PIPE_FORMAT_R16_UINT);
        }),
        (
            "a clear of a rectangle seen in another format",
            |gl, target, _| {
                let surface = Surface {
                    reference: Reference { count: 0 },
                    format: values::Format(PIPE_FORMAT_R32_UINT),
                    nr_samples: 0,
                    first_layer: 0,
                    last_layer: 0,
                    level: 0,
                    texture: Some(target),
                };
                gl.context
                    .clear_render_target(&surface, &[1; 4], 0, 0, 1, 1, false);
            },
        ),
        ("indices of three bytes", |gl, _, buffer| {
            let info = DrawInfo {
                index_size: 3,
                index: DrawInfoIndex {
                    resource: Some(buffer),
                    user: None,
                },
                ..drawn(P::MESA_PRIM_TRIANGLE_STRIP)
            };
            gl.draw(&info, &[(0, 4, 0)]);
        }),
    ];
    let ready = |gl: &Gl<B>| {
        let target = gl.target();
        filled(gl, &target, [5; 4]);
        gl.framebuffer(&[&target], None);
        over(gl, "0.0", WHITE);
        target
    };
    let guilty = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
    for (what, call) in calls {
        let own = beside(gl);
        let target = ready(&own);
        let buffer = own.buffer(&[3; 64]);
        own.ok();
        call(&own, &target, &buffer);
        assert_eq!(own.context.get_device_reset_status(), guilty, "{what}");
        assert_eq!(own.texels(&target, 0, 0, 4), [5; 64], "{what}");
        // Whatever the call left behind it, the context's next draw is one the device takes or none.
        square(&own);
        let status = own.driver.shared.backend().status();
        assert_eq!(status, DeviceStatus::Ok, "a draw after {what}");
        // A context made after it draws as if nothing had been asked.
        let next = beside(gl);
        let target = ready(&next);
        square(&next);
        assert_eq!(next.texels(&target, 0, 0, 4), [255; 64], "after {what}");
        next.ok();
        for context in [own.context, next.context] {
            context.destroy();
        }
    }
    gl.ok();
}
