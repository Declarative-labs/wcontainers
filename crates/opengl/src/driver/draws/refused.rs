//! A call that cannot be made is refused by itself: its context alone is told it was at fault, what it would have changed stays,
//! and the device and every other context go on.

use super::settings::{filled, over, square};
use super::*;
use values::MesaPrim as P;

on_each_device! {
    each_call_that_cannot_be_made_is_refused_alone;
}

/// Each of these calls, one a context, leaves its target as it was and its context at fault; a draw by another context of the
/// same device follows each.
fn each_call_that_cannot_be_made_is_refused_alone<B: HostWindows>(gl: Gl<B>) {
    let mut others = Vec::new();
    let mut gl = gl;
    type Call<B> = fn(&Gl<B>, &Held<B>, &Held<B>);
    let calls: [(&str, Call<B>); 22] = [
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
        let context = gl.driver.context_create(0, 0).expect("a context");
        let own = Gl::new((gl.driver, context));
        let target = ready(&own);
        let buffer = own.buffer(&[3; 64]);
        own.ok();
        call(&own, &target, &buffer);
        assert_eq!(own.context.get_device_reset_status(), guilty, "{what}");
        assert_eq!(own.texels(&target, 0, 0, 4), [5; 64], "{what}");
        let Gl { driver, context } = own;
        others.push(context);
        // A context made after it draws as if nothing had been asked.
        let next = driver.context_create(0, 0).expect("a context");
        let next = Gl::new((driver, next));
        let target = ready(&next);
        square(&next);
        assert_eq!(next.texels(&target, 0, 0, 4), [255; 64], "after {what}");
        next.ok();
        let Gl { driver, context } = next;
        others.push(context);
        gl = Gl {
            driver,
            context: gl.context,
        };
    }
    gl.ok();
    for context in others {
        context.destroy();
    }
}
