//! Devices that have what the two others lack, or lack what they have: the driver leaves to each what it does itself and does the
//! rest, and refuses what it cannot. Each is the recorder told what it has.

use super::contexts::beside;
use super::settings::{filled, near, over, square};
use super::*;
use values::MesaPrim as P;
use wcontainers_gpu::caps::Caps;
use wcontainers_gpu::slow::SlowPath;

/// Runs `test` on the recorder with what `change` makes of what it has.
fn on(change: impl FnOnce(&mut Caps), test: fn(&Gl<Traced<Recorder>>)) {
    let mut caps = recorder().caps().clone();
    change(&mut caps);
    given_back(traced(RecorderConfig { caps: Some(caps) }), test);
}

/// How many times the driver has gone the way `path`.
pub(super) fn gone<B: HostWindows>(gl: &Gl<B>, path: SlowPath) -> u64 {
    gl.driver.shared.backend().slow_paths().counts[path as usize]
}

/// A device that draws points of any size is handed them, those of a vertex program and those of a program after it.
#[test]
fn points_are_handed_to_a_device_that_sizes_them() {
    on(
        |caps| {
            caps.features |= Features::POINT_SIZE;
            caps.limits.max_point_size = 64.0;
        },
        |gl| {
            let target = gl.target();
            gl.framebuffer(&[&target], None);
            gl.vertices(&[], &[]);
            gl.program(&Sources {
                vertex: Some(
                    "#version 330
void main() { gl_Position = vec4(-0.25, -0.75, 0.0, 1.0); gl_PointSize = 3.0; }",
                ),
                fragment: Some(WHITE),
                ..Sources::default()
            });
            gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(4, 2, 0)]);
            let want = picture(["###.", "###.", "....", "...."], [255; 4]);
            assert_eq!(gl.texels(&target, 0, 0, 4), want);
            assert_eq!(gone(gl, SlowPath::PointsAsQuads), 0);
            gl.ok();
        },
    );
}

/// A target of two samples is drawn into, masked, read and resolved by its two.
#[test]
fn two_samples_are_told_from_one_and_four() {
    on(
        |caps| {
            for samples in caps.formats.samples.iter_mut().filter(|n| **n != 0) {
                *samples |= 1 << 1;
            }
        },
        |gl| {
            let whole = area(0, 0, 0, 4, 4, 1);
            let of =
                |format, samples| gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, samples);
            gl.raster_of(|state| state.multisample = 1);
            let resolved = |from: &Held<_>, format| {
                let to = of(format, 0);
                gl.context
                    .blit(&blit((from, 0, whole), (&to, 0, whole), PIPE_MASK_RGBA));
                gl.texels(&to, 0, 0, 4)
            };
            let rgba = PIPE_FORMAT_R8G8B8A8_UNORM;
            let [two, copied] = [(); 2].map(|()| of(rgba, 2));
            for (mask, red) in [(0b01, 128), (0b10, 128), (0b11, 255), (0b100, 0)] {
                gl.framebuffer(&[&two], None);
                gl.context
                    .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &[0; 4], 0.0, 0);
                gl.context.set_sample_mask(mask);
                over(gl, "0.0", WHITE);
                square(gl);
                gl.context.set_sample_mask(u32::MAX);
                near(
                    &resolved(&two, rgba),
                    &[red; 64],
                    &format!("mask {mask:#b}"),
                );
            }
            // A blend of one sample alone, and what a program finds in each.
            gl.context.set_sample_mask(0b01);
            over(
                gl,
                "0.0",
                "#version 330
layout(location = 0) out vec4 colour;
void main() { colour = vec4(0.4, 0.0, 0.0, 1.0); }",
            );
            square(gl);
            gl.context.set_sample_mask(u32::MAX);
            over(
                gl,
                "0.0",
                "#version 330
#extension GL_EXT_shader_framebuffer_fetch_non_coherent : require
layout(noncoherent, location = 0) inout vec4 colour;
void main() { colour = vec4(colour.r > 0.2 ? 1.0 : 0.0, colour.r, 0.0, 1.0); }",
            );
            square(gl);
            let want = [128, 51, 0, 255].repeat(16);
            near(&resolved(&two, rgba), &want, "each read for itself");
            gl.context
                .blit(&blit((&two, 0, whole), (&copied, 0, whole), PIPE_MASK_RGBA));
            near(&resolved(&copied, rgba), &want, "copied");
            // Integers do not average.
            let numbers = of(PIPE_FORMAT_R32_UINT, 2);
            gl.framebuffer(&[&numbers], None);
            for (mask, value) in [(0b01, 7), (0b10, 900)] {
                gl.context.set_sample_mask(mask);
                over(
                    gl,
                    "0.0",
                    &format!(
                        "#version 330
layout(location = 0) out uvec4 colour;
void main() {{ colour = uvec4({value}u); }}"
                    ),
                );
                square(gl);
            }
            gl.context.set_sample_mask(u32::MAX);
            let first = resolved(&numbers, PIPE_FORMAT_R32_UINT);
            assert_eq!(first, [7, 0, 0, 0].repeat(16));
            gl.ok();
        },
    );
}

/// Of an array of two samples each layer is a texture of its own, drawn into and resolved by itself, and takes no texels written.
#[test]
fn layers_of_two_samples_are_each_their_own() {
    on(
        |caps| {
            for samples in caps.formats.samples.iter_mut().filter(|n| **n != 0) {
                *samples |= 1 << 1;
            }
        },
        |gl| {
            let format = PIPE_FORMAT_R8G8B8A8_UNORM;
            let layers = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, 3], 1, 2);
            for (layer, red) in [(0, 0.2f32), (1, 0.4), (2, 0.6)] {
                super::primitives::layers_of(gl, &layers, None, [layer; 2]);
                let colour = [red, 0.0, 0.0, 1.0].map(f32::to_bits);
                gl.context
                    .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &colour, 0.0, 0);
            }
            for (layer, red) in [(0, 51), (1, 102), (2, 153)] {
                let to = gl.target();
                let info = blit(
                    (&layers, 0, area(0, 0, layer, 4, 4, 1)),
                    (&to, 0, area(0, 0, 0, 4, 4, 1)),
                    PIPE_MASK_RGBA,
                );
                gl.context.blit(&info);
                let want = [red, 0, 0, 255].repeat(16);
                near(&gl.texels(&to, 0, 0, 4), &want, &format!("layer {layer}"));
            }
            let own = beside(gl);
            own.write(&layers, 0, [0, 0, 1, 4, 4, 1], &[1; 64], 16);
            let guilty = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
            assert_eq!(own.context.get_device_reset_status(), guilty);
            own.context.destroy();
            gl.ok();
        },
    );
}

/// A device that reads a stream once every so many instances is handed one that has as many elements as those instances read,
/// and no more.
#[test]
fn a_stream_read_every_second_instance_is_handed_to_a_device_that_does() {
    on(
        |caps| assert!(caps.features.contains(Features::INSTANCE_STEP_RATE)),
        |gl| {
            let target = gl.target();
            gl.framebuffer(&[&target], None);
            gl.program(&Sources {
                vertex: Some(
                    "#version 330
layout(location = 0) in vec2 at;
void main() { gl_Position = vec4(at + vec2(gl_InstanceID % 2, 0.0), 0.0, 1.0); }",
                ),
                fragment: Some(WHITE),
                ..Sources::default()
            });
            // Pixel 0 of row 0, and of row 2; the instance after each is two pixels further.
            let places = gl.buffer(&floats(&[-0.75, -0.75, -0.75, 0.25]));
            let format = PIPE_FORMAT_R32G32_FLOAT;
            let pulled = || {
                [
                    SlowPath::VertexPulledInShader,
                    SlowPath::InstanceRateInShader,
                ]
                .map(|path| gone(gl, path))
            };
            let before = pulled();
            for (instances, rows) in [
                (4, ["#.#.", "....", "#.#.", "...."]),
                (3, ["#.#.", "....", "#...", "...."]),
            ] {
                filled(gl, &target, [0; 4]);
                gl.vertices(&[(&places, 0, 8)], &[(0, 0, format, 2)]);
                let info = DrawInfo {
                    instance_count: instances,
                    ..drawn(P::MESA_PRIM_POINTS)
                };
                gl.draw(&info, &[(0, 1, 0)]);
                let got = gl.texels(&target, 0, 0, 4);
                assert_eq!(got, picture(rows, [255; 4]), "{instances}");
            }
            assert_eq!(pulled(), before);
            gl.ok();
        },
    );
}

/// A device that adds up no more than two thousand samples of a pixel at once counts more in parts: by its instances where each
/// reads its own element, which a draw whose elements are read by two does not say, and refuses.
#[test]
fn a_count_past_what_a_device_adds_up_is_made_in_parts() {
    fn less(caps: &mut Caps) {
        let single = wcontainers_gpu::format::Format::R32Float as usize;
        caps.formats.uses[single] -= wcontainers_gpu::caps::FormatUse::BLEND;
    }
    on(
        less,
        super::counts::a_count_takes_every_instance_over_one_pixel,
    );
    on(less, |gl| {
        let own = beside(gl);
        let target = own.target();
        own.framebuffer(&[&target], None);
        own.program(&Sources {
            vertex: Some(
                "#version 330
layout(location = 0) in float far;
layout(location = 1) in float more;
layout(location = 2) in float last;
void main() { gl_Position = vec4(gl_VertexID == 1 ? 3.0 : -1.0, gl_VertexID == 2 ? 3.0 : -1.0, far + more + last, 1.0); }",
            ),
            fragment: Some(WHITE),
            ..Sources::default()
        });
        let places = [(); 3].map(|()| own.buffer(&vec![0; 4 * 5000]));
        let kept = own.context.set.borrow().shaders.clone();
        own.context.destroy();
        for (steps, counts) in [
            ([2, 1, 1], false),
            ([1, 2, 1], false),
            ([1, 1, 2], false),
            ([2, 2, 2], false),
            ([0, 1, 1], true),
            ([1, 0, 1], true),
        ] {
            let own = beside(gl);
            own.framebuffer(&[&target], None);
            own.context
                .bind_vs_state(kept[Stage::Vertex as usize].as_ref());
            let float = PIPE_FORMAT_R32_FLOAT;
            own.vertices(
                &places.each_ref().map(|held| (held, 0, 4)),
                &[0u8, 1, 2].map(|n| (n, 0, float, steps[usize::from(n)])),
            );
            let info = DrawInfo {
                instance_count: 5000,
                ..drawn(P::MESA_PRIM_TRIANGLES)
            };
            let query = own.begun(values::QueryType::PIPE_QUERY_OCCLUSION_COUNTER);
            own.draw(&info, &[(0, 3, 0)]);
            let guilty = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
            let status = own.context.get_device_reset_status();
            assert_eq!(status != guilty, counts, "{steps:?}");
            let query = own.ended(query);
            let want = if counts { 16 * 5000 } else { 0 };
            assert_eq!(own.result(&query), want, "{steps:?}");
            own.context.destroy_query(query);
            own.context.destroy();
            gl.ok();
        }
    });
}

/// A device that blends each of its targets alike is given a block of one rule wherever the targets there are have one.
#[test]
fn targets_of_one_rule_are_one_block() {
    on(
        |caps| caps.features -= Features::INDEPENDENT_BLEND,
        |gl| {
            let two = [gl.target(), gl.target()];
            over(
                gl,
                "0.0",
                "#version 330
layout(location = 0) out vec4 first;
layout(location = 1) out vec4 second;
void main() { first = vec4(0.4); second = vec4(0.2); }",
            );
            for adds in [false, true] {
                gl.framebuffer(&[&two[0], &two[1]], None);
                two.iter().for_each(|t| filled(gl, t, [51; 4]));
                gl.blend(0xf, adds);
                // Every target there may be has the rule, as `glBlendFunc` sets it.
                gl.blend_of(|state| {
                    let first = state.rt[0];
                    state.rt = [first; 8];
                    (state.rt[0].blend_enable, state.rt[1].blend_enable) = (0, 0);
                });
                square(gl);
                for (target, value) in two.iter().zip([102u8, 51]) {
                    near(&gl.texels(target, 0, 0, 4), &[value; 64], "one rule");
                }
            }
            gl.ok();
        },
    );
}

/// A state's flat values are taken from the vertex it names where the device can, and from the other where it cannot.
#[test]
fn flat_values_are_the_named_vertexs_where_the_device_can() {
    use wcontainers_gpu::state::ProvokingVertex as V;
    let (first, last) = (
        Features::PROVOKING_VERTEX_FIRST,
        Features::PROVOKING_VERTEX_LAST,
    );
    for has in [first | last, first, last] {
        on(
            move |caps| caps.features = (caps.features - first - last) | has,
            |gl| {
                let has = gl.driver.shared.caps.features;
                for (named, can, wanted, other) in [
                    (1, Features::PROVOKING_VERTEX_FIRST, V::First, V::Last),
                    (0, Features::PROVOKING_VERTEX_LAST, V::Last, V::First),
                ] {
                    let made = gl.raster_made(|state| state.flatshade_first = named);
                    let made = made.expect("a rasterizer state");
                    let host = if has.contains(can) { wanted } else { other };
                    assert_eq!((made.provoking, made.host_provoking), (wanted, host));
                    assert_eq!(made.desc.provoking, host, "{has:?}");
                }
                gl.ok();
            },
        );
    }
}

/// A state that keeps one face is filled as that face is, whatever the other would be.
#[test]
fn a_state_is_filled_as_the_face_it_keeps() {
    on(
        |_| (),
        |gl| {
            let (line, fill) = (PIPE_POLYGON_MODE_LINE, PIPE_POLYGON_MODE_FILL);
            for (culled, front, back) in [
                (PIPE_FACE_FRONT, line, fill),
                (PIPE_FACE_BACK, fill, line),
                (PIPE_FACE_NONE, fill, fill),
            ] {
                let made = gl.raster_made(|state| {
                    (state.cull_face, state.fill_front, state.fill_back) = (culled, front, back);
                });
                let fill = made.map(|made| made.desc.fill);
                assert_eq!(
                    fill,
                    Some(wcontainers_gpu::state::FillMode::Solid),
                    "{culled}"
                );
            }
            gl.ok();
        },
    );
}

/// A device that draws wide lines is told how wide each is.
#[test]
fn a_device_of_wide_lines_is_told_their_width() {
    on(
        |caps| {
            caps.features |= Features::WIDE_LINES;
            caps.limits.max_line_width = 8.0;
        },
        |gl| {
            for width in [1.0f32, 5.0] {
                let made = gl.raster_made(|state| state.line_width = width);
                let made = made.expect("a rasterizer state");
                assert_eq!(f32::from_bits(made.desc.line_width), width);
            }
            gl.ok();
        },
    );
}

/// A device that turns restarts off is handed a strip's largest index as it is, from memory and from a buffer.
#[test]
fn a_largest_index_is_handed_to_a_device_that_turns_restarts_off() {
    on(
        |caps| caps.features |= Features::RESTART_SWITCH,
        |gl| {
            let target = gl.target();
            gl.framebuffer(&[&target], None);
            gl.program(&Sources {
                vertex: Some(PLACED),
                fragment: Some(WHITE),
                ..Sources::default()
            });
            let mut places = floats(&[-1.0, -1.0, 1.0, -1.0, 9.0, 9.0, 1.0, 1.0]);
            places.resize(8 * 65535, 0);
            places.extend(floats(&[-1.0, 1.0]));
            let places = gl.buffer(&places);
            gl.vertices(&[(&places, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
            let bytes = [0u16, 1, 65535, 3].map(u16::to_le_bytes).concat();
            let held = gl.buffer(&bytes);
            for in_memory in [false, true] {
                filled(gl, &target, [0; 4]);
                let info = DrawInfo {
                    index_size: 2,
                    has_user_indices: in_memory,
                    index: DrawInfoIndex {
                        resource: (!in_memory).then_some(&held),
                        user: in_memory.then_some(&bytes),
                    },
                    ..drawn(P::MESA_PRIM_TRIANGLE_STRIP)
                };
                let paths = || {
                    [SlowPath::RestartRewrite, SlowPath::ReadBackWait].map(|path| gone(gl, path))
                };
                let before = paths();
                gl.draw(&info, &[(0, 4, 0)]);
                assert_eq!(paths(), before, "{in_memory}");
                assert_eq!(gl.texels(&target, 0, 0, 4), [255; 64], "{in_memory}");
            }
            gl.ok();
        },
    );
}

/// Without programs that run once a sample a blit of samples to samples is refused, and any other made.
#[test]
fn samples_are_copied_where_programs_run_for_each() {
    on(
        |caps| caps.features -= Features::SAMPLE_SHADING,
        |gl| {
            let guilty = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
            let whole = area(0, 0, 0, 4, 4, 1);
            for (from, to, refused) in [(0u8, 0u8, false), (4, 0, false), (4, 4, true)] {
                let own = beside(gl);
                let format = PIPE_FORMAT_R8G8B8A8_UNORM;
                let of =
                    |samples| own.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, samples);
                let (source, target) = (of(from), of(to));
                own.framebuffer(&[&source], None);
                square(&own);
                // Turned over, so that no copy or resolve of the device's own does it.
                let turned = area(0, 4, 0, 4, -4, 1);
                let info = blit((&source, 0, turned), (&target, 0, whole), PIPE_MASK_RGBA);
                own.context.blit(&info);
                let status = own.context.get_device_reset_status();
                assert_eq!(status == guilty, refused, "{from} into {to}");
                if !refused {
                    assert_eq!(own.texels(&target, 0, 0, 4), [255; 64], "{from}");
                }
                own.context.destroy();
            }
            gl.ok();
        },
    );
}

/// A mask of samples is refused on a device without one, and nothing to one where it leaves none out.
#[test]
fn a_mask_of_samples_is_refused_where_there_is_none() {
    on(
        |caps| caps.features -= Features::SAMPLE_MASK,
        |gl| {
            let guilty = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
            for (mask, refused) in [(u32::MAX, false), (0b1111, false), (0b0011, true)] {
                let own = beside(gl);
                let format = PIPE_FORMAT_R8G8B8A8_UNORM;
                let many = own.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 4);
                own.framebuffer(&[&many], None);
                own.raster_of(|state| state.multisample = 1);
                own.context.set_sample_mask(mask);
                square(&own);
                let status = own.context.get_device_reset_status();
                assert_eq!(status == guilty, refused, "{mask:#b}");
                own.context.destroy();
            }
            gl.ok();
        },
    );
}

/// A stream the program fetches itself, of more bytes than a device binds as storage, is bound as far as it goes.
#[test]
fn a_fetched_stream_is_bound_as_far_as_storage_goes() {
    on(
        |caps| caps.limits.max_storage_buffer_size = 64,
        |gl| {
            let target = gl.target();
            gl.framebuffer(&[&target], None);
            gl.program(&Sources {
                vertex: Some(PLACED),
                fragment: Some(WHITE),
                ..Sources::default()
            });
            // From no offset a device fetches at, corners a byte apart, and many bytes after them.
            let mut bytes = vec![0; 3];
            for corner in [[-1.0f32, -1.0], [3.0, -1.0], [-1.0, 3.0]] {
                bytes.extend(floats(&corner));
                bytes.push(0);
            }
            bytes.resize(400, 7);
            let places = gl.buffer(&bytes);
            gl.vertices(&[(&places, 3, 9)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
            let before = gone(gl, SlowPath::VertexPulledInShader);
            gl.draw(&drawn(P::MESA_PRIM_TRIANGLES), &[(0, 3, 0)]);
            assert_eq!(gone(gl, SlowPath::VertexPulledInShader), before + 1);
            assert_eq!(gl.texels(&target, 0, 0, 4), [255; 64]);
            gl.ok();
        },
    );
}
