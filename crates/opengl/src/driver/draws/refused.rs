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

/// Blits a texture of `format` into `target`, each seen as numbers of 32 bits.
fn numbers_of<B: HostWindows>(gl: &Gl<B>, format: u32, target: &Held<B>) {
    let from = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
    let whole = area(0, 0, 0, 4, 4, 1);
    let mut info = blit((&from, 0, whole), (target, 0, whole), PIPE_MASK_RGBA);
    let word = values::Format(PIPE_FORMAT_R32_UINT);
    (info.src.format, info.dst.format) = (word, word);
    gl.context.blit(&info);
}

/// Each of these calls, one a context, leaves its target as it was and its context at fault; a draw by another context of the
/// same device follows each.
fn each_call_that_cannot_be_made_is_refused_alone<B: HostWindows>(gl: &Gl<B>) {
    type Call<B> = fn(&Gl<B>, &Held<B>, &Held<B>);
    let calls: [(&str, Call<B>); 42] = [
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
        ("a blit of depths seen as numbers", |gl, target, _| {
            numbers_of(gl, PIPE_FORMAT_Z32_FLOAT, target);
        }),
        ("a draw into nothing", |gl, _, _| {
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
                width: 0,
                height: 0,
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
        ("bytes past those given", |gl, _, buffer| {
            let usage = values::MapFlags(PIPE_MAP_WRITE);
            gl.context.buffer_subdata(buffer, usage, 0, 5, &[1; 4]);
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
        ("a draw counted by a buffer", |gl, _, buffer| {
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
        ("a draw counted by what was streamed", |gl, _, buffer| {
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
        ("a stippled polygon", |gl, _, _| {
            gl.raster_of_none(|state| state.poly_stipple_enable = 1);
        }),
        ("a stream of the program's memory", |gl, _, buffer| {
            gl.context.set_vertex_buffers(&[VertexBuffer {
                is_user_buffer: true,
                buffer_offset: 0,
                buffer: VertexBufferBuffer {
                    resource: Some(buffer),
                },
            }]);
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
