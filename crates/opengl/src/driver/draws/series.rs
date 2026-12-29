//! Three and more of what comes in a row, each unlike every other: ranges and indices of a draw, streams and attributes, textures, images
//! and blocks of a program, targets and their layers, and what a query, a map or a blit is told of the third of them.

use super::contexts::beside;
use super::devices::gone;
use super::kept::{bind, bound_now, dispatched, sampler};
use super::seen::image;
use super::settings::{filled, near, over, square};
use super::stages::{PLAIN, view_of};
use super::*;
use values::MesaPrim as P;
use values::MesaShaderStage as S;
use wcontainers_gpu::slow::SlowPath;

on_each_device! {
    each_range_of_three_is_drawn
    an_index_past_its_buffers_end_is_none
    each_of_three_targets_blends_by_its_own_constant
    layers_of_three_targets_are_cleared_as_far_as_all_go
    each_level_of_three_is_mapped_as_its_own
    a_square_behind_the_near_end_is_cut_as_its_state_says
    a_target_is_told_of_as_the_part_it_is
    units_emptied_after_those_given_lack_no_image
    a_map_that_keeps_what_is_there_follows_one_that_does_not
    inputs_no_stage_writes_are_nought_past_the_second;
    each_of_four_attributes_is_fetched_from_where_it_lies
    each_attribute_of_another_kind_gives_its_last_number
    each_range_of_a_draw_is_held_to_its_streams
    an_integer_sampler_past_the_second_unit_takes_no_float
    each_of_three_narrow_outputs_fills_its_target
    a_strip_is_rewritten_for_a_geometry_program_only_where_it_must
    geometry_programs_that_take_turns_each_draw_their_own
    an_elements_state_is_laid_out_for_each_way_it_is_fetched
    each_of_four_textures_is_seen_as_its_own_view_says
    each_of_four_borders_has_the_channels_of_its_texture
    each_of_five_textures_of_another_kind_has_a_stand_in
    each_of_three_arrays_of_samples_has_its_own_layers
    each_of_four_images_without_a_format_is_written_in_its_own
    each_of_four_images_of_a_buffer_starts_at_its_own_place
    each_of_five_images_of_words_is_as_wide_as_its_own
    each_of_four_images_is_written_through_its_own_copy
    each_of_three_blocks_past_its_range_reads_zeros
    layers_of_three_targets_are_drawn_as_far_as_all_go
    a_strip_is_read_back_where_its_largest_index_is_a_vertex
}

/// Draws into the levels nought and the layers from `first` to `last` of `colours`, one a location, from now on.
pub(super) fn into_layers<B: HostWindows>(
    gl: &Gl<B>,
    colours: &[&Held<B>],
    [first, last]: [u32; 2],
) {
    let surface = |texture: Option<&Held<B>>| Surface {
        reference: Reference { count: 0 },
        format: texture.map_or(values::Format(0), |t| t.template.format),
        nr_samples: 0,
        first_layer: first,
        last_layer: last.min(texture.map_or(0, |t| u32::from(t.template.array_size) - 1)),
        level: 0,
        texture: None,
    };
    let mut cbufs = std::array::from_fn(|i| surface(colours.get(i).copied()));
    for (surface, texture) in cbufs.iter_mut().zip(colours) {
        surface.texture = Some(texture);
    }
    gl.context.set_framebuffer_state(&FramebufferState {
        width: SIDE,
        height: SIDE,
        layers: (last - first + 1) as u16,
        samples: 0,
        nr_cbufs: colours.len() as u8,
        pls_enabled: false,
        downscale_cbufs: false,
        _pad: 0,
        viewmask: 0,
        cbufs,
        zsbuf: surface(None),
        resolve: None,
    });
}

/// Every range of three is drawn, whichever of them lies first or last among the vertices or the indices: triangles, and fans, which a
/// device that has none is handed as triangles.
fn each_range_of_three_is_drawn<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(PLACED),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    let v = |x: u32, y: u32| x + 5 * y;
    let round = |x, y| [v(x, y), v(x + 1, y), v(x + 1, y + 1), v(x, y + 1)];
    let fans = [round(0, 0), round(2, 1), round(1, 3)].concat();
    let halves = |f: &[u32]| [f[0], f[1], f[2], f[0], f[2], f[3]];
    let lists: Vec<u32> = fans.chunks(4).flat_map(halves).collect();
    let bytes = corners();
    let places = gl.buffer(&bytes);
    let want = picture(["#...", "..#.", "....", ".#.."], [255; 4]);
    for (mode, corners, each) in [
        (P::MESA_PRIM_TRIANGLES, &lists, 6),
        (P::MESA_PRIM_TRIANGLE_FAN, &fans, 4),
    ] {
        // The same corners one after another, for a draw without indices.
        let row = corners
            .iter()
            .flat_map(|&n| bytes[8 * n as usize..][..8].to_vec());
        let row = gl.buffer(&row.collect::<Vec<_>>());
        for size in [0u16, 2, 4] {
            let indices: Vec<u8> = corners
                .iter()
                .flat_map(|i| i.to_le_bytes().into_iter().take(size.into()))
                .collect();
            let held = (size != 0).then(|| gl.buffer(&indices));
            let stream = if size == 0 { &row } else { &places };
            gl.vertices(&[(stream, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
            for order in [[0u32, 1, 2], [2, 0, 1], [1, 2, 0]] {
                filled(gl, &target, [0; 4]);
                let info = DrawInfo {
                    index_size: size,
                    index: DrawInfoIndex {
                        resource: held.as_ref(),
                        user: None,
                    },
                    ..drawn(mode)
                };
                gl.draw(&info, &order.map(|n| (each * n, each, 0)));
                let what = format!("{mode:?}, {size} bytes an index, {order:?}");
                assert_eq!(gl.texels(&target, 0, 0, 4), want, "{what}");
            }
        }
    }
    gl.ok();
}

/// A draw of more indices than its buffer holds, of either width, draws those it holds.
fn an_index_past_its_buffers_end_is_none<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(PLACED),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    let places = gl.buffer(&corners());
    gl.vertices(&[(&places, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
    let want = picture(["....", ".#..", "....", "...."], [255; 4]);
    for size in [2u16, 4] {
        let indices: Vec<u8> = [6u32, 7, 11, 11, 7, 12]
            .iter()
            .flat_map(|i| i.to_le_bytes().into_iter().take(size.into()))
            .collect();
        let held = gl.buffer(&indices);
        filled(gl, &target, [0; 4]);
        let info = DrawInfo {
            index_size: size,
            index: DrawInfoIndex {
                resource: Some(&held),
                user: None,
            },
            ..drawn(P::MESA_PRIM_TRIANGLES)
        };
        gl.draw(&info, &[(0, 12, 0), (3, 9, 0), (6, 6, 0)]);
        assert_eq!(gl.texels(&target, 0, 0, 4), want, "{size} bytes");
        gl.ok();
    }
}

/// A strip that restarts nowhere goes on across the largest index of 16 bits, at which a device would cut it: its indices are read back
/// where that is a vertex of every stream read by vertex, of one range at least, and not else.
fn a_strip_is_read_back_where_its_largest_index_is_a_vertex<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(
            "#version 330
layout(location = 0) in vec2 moved;
layout(location = 1) in vec2 at;
layout(location = 2) in vec2 more;
void main() { gl_Position = vec4(at + more + moved, 0.0, 1.0); }",
        ),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    let (pair, last) = (PIPE_FORMAT_R32G32_FLOAT, usize::from(u16::MAX));
    let moved = gl.buffer(&floats(&[0.0; 2]));
    let [none, few, most] = [8 * (last + 1), 32, 16 * 40_000].map(|n| gl.buffer(&vec![0; n]));
    let whole = [[-1.0f32, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]];
    let row = [[-1.0f32, -0.75], [0.0, -0.75], [1.0, -0.75]];
    // How often a device is waited for, and in one read back.
    let waits = || gone(gl, SlowPath::ReadBackWait);
    let before = waits();
    gl.texels(&target, 0, 0, 4);
    let one = waits() - before;
    for (mode, corners, rows) in [
        (P::MESA_PRIM_TRIANGLE_STRIP, &whole[..], ["####"; 4]),
        (
            P::MESA_PRIM_LINE_STRIP,
            &row[..],
            ["####", "....", "....", "...."],
        ),
    ] {
        // Its second corner is the last vertex an index of 16 bits names, as well as its own.
        let mut bytes = floats(&corners.concat());
        bytes.resize(8 * last, 0);
        bytes.extend(floats(&corners[1]));
        let places = gl.buffer(&bytes);
        let count = corners.len() as u32;
        let numbers = |second: u32| {
            let own = 0..count;
            own.map(move |n| if n == 1 { second } else { n })
        };
        let largest = numbers(last as u32).collect::<Vec<_>>();
        let own = numbers(1).collect::<Vec<_>>();
        let once = [(0u32, count, 0)];
        // Two ranges too short to draw, whose biases put the largest past the streams.
        let later = [(0, 1, 9), (0, 1, 9), (0, count, 0)];
        for (what, indices, size, third, ranges, read) in [
            ("a vertex", &largest, 2u16, &none, &once[..], 1),
            ("a vertex of the last range", &largest, 2, &none, &later, 1),
            ("none of the last stream", &own, 2, &few, &once, 0),
            (
                "none of the last stream, wider apart",
                &own,
                2,
                &most,
                &once,
                0,
            ),
            ("none of any range", &own, 2, &none, &[(0, count, 1)], 0),
            ("of 32 bits", &own, 4, &none, &once, 0),
        ] {
            filled(gl, &target, [0; 4]);
            let stride = if Arc::ptr_eq(third, &most) { 16 } else { 8 };
            gl.vertices(
                &[(&moved, 0, 8), (&places, 0, 8), (third, 0, stride)],
                &[(0, 0, pair, 1), (1, 0, pair, 0), (2, 0, pair, 0)],
            );
            // A bias of one draws nothing told of here.
            let biased = ranges[0].2 == 1;
            let bytes: Vec<u8> = indices
                .iter()
                .flat_map(|i| i.to_le_bytes().into_iter().take(size.into()))
                .collect();
            let held = gl.buffer(&bytes);
            let info = DrawInfo {
                index_size: size,
                index: DrawInfoIndex {
                    resource: Some(&held),
                    user: None,
                },
                ..drawn(mode)
            };
            let before = waits();
            gl.draw(&info, ranges);
            let waited = waits() - before;
            let what = format!("{mode:?}: the largest is {what}");
            assert_eq!(waited, read * one, "{what}");
            if !biased {
                let got = gl.texels(&target, 0, 0, 4);
                assert_eq!(got, picture(rows, [255; 4]), "{what}");
            }
        }
    }
    gl.ok();
}

/// Of three targets only the last blends, by the alpha or by the colour of the constant, whose two differ: a device that has no factor of
/// the alpha takes the last's all the same, and refuses a last that asks for the colour beside a first that asks for the alpha.
fn each_of_three_targets_blends_by_its_own_constant<B: HostWindows>(gl: &Gl<B>) {
    let [colour, alpha, less, one, none] = [
        PIPE_BLENDFACTOR_CONST_COLOR,
        PIPE_BLENDFACTOR_CONST_ALPHA,
        PIPE_BLENDFACTOR_INV_CONST_ALPHA,
        PIPE_BLENDFACTOR_ONE,
        PIPE_BLENDFACTOR_ZERO,
    ]
    .map(values::Blendfactor);
    let constant = [0.2f32, 0.4, 0.6, 0.5];
    let features = gl.driver.shared.caps.features;
    let has = features.contains(Features::BLEND_CONSTANT_ALPHA);
    // The source is 200 everywhere, and what is held 100: the last's texel, where the call is not refused.
    for (what, of_colour, of_alpha, first, last) in [
        (
            "the alpha",
            [alpha, none],
            [one, none],
            one,
            Some([100, 100, 100, 200]),
        ),
        (
            "what the alpha leaves",
            [none, less],
            [one, none],
            one,
            Some([50, 50, 50, 200]),
        ),
        (
            "the colour",
            [colour, none],
            [one, none],
            one,
            Some([40, 80, 120, 200]),
        ),
        (
            "the alpha for the alpha",
            [one, none],
            [alpha, none],
            one,
            Some([200, 200, 200, 100]),
        ),
        (
            "the colour beside the alpha",
            [colour, none],
            [one, none],
            alpha,
            has.then_some([40, 80, 120, 200]),
        ),
    ] {
        let own = beside(gl);
        let made = [(); 3].map(|()| own.target());
        made.iter()
            .for_each(|target| filled(&own, target, [100; 4]));
        own.framebuffer(&made.each_ref(), None);
        over(
            &own,
            "0.0",
            "#version 330
layout(location = 0) out vec4 a;
layout(location = 1) out vec4 b;
layout(location = 2) out vec4 c;
void main() { a = b = c = vec4(200.0 / 255.0); }",
        );
        own.blend_of(|state| {
            state.independent_blend_enable = 1;
            for (n, rt) in state.rt.iter_mut().enumerate() {
                rt.blend_enable = 1;
                let factors = match n {
                    0 | 1 => [first, none, one, none],
                    _ => [of_colour[0], of_colour[1], of_alpha[0], of_alpha[1]],
                };
                (rt.rgb_src_factor, rt.rgb_dst_factor) = (factors[0], factors[1]);
                (rt.alpha_src_factor, rt.alpha_dst_factor) = (factors[2], factors[3]);
            }
        });
        own.context.set_blend_color(&BlendColor { color: constant });
        square(&own);
        let before = if first == alpha {
            [100, 100, 100, 200]
        } else {
            [200; 4]
        };
        for (n, target) in made.iter().enumerate() {
            let want = match last {
                None => [100; 4],
                Some(last) if n == 2 => last,
                Some(_) => before,
            };
            let what = format!("{what}, target {n}");
            near(&own.texels(target, 0, 0, 4), &want.repeat(16), &what);
        }
        let guilty = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
        let status = own.context.get_device_reset_status();
        assert_eq!(status == guilty, last.is_none(), "{what}");
        own.context.destroy();
    }
    gl.ok();
}

/// A clear of three arrays goes through as many layers as the shortest has, whichever of the three that is.
fn layers_of_three_targets_are_cleared_as_far_as_all_go<B: HostWindows>(gl: &Gl<B>) {
    for sizes in [[4u32, 4, 4], [3, 4, 4], [4, 3, 4], [4, 4, 3]] {
        let made = sizes.map(|layers| {
            let format = PIPE_FORMAT_R8G8B8A8_UNORM;
            let made = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, layers], 1, 0);
            for layer in 0..layers {
                let whole = [0, 0, layer, SIDE, SIDE, 1];
                gl.write(&made, 0, whole, &[9; 64], 4 * SIDE);
            }
            made
        });
        into_layers(gl, &made.each_ref(), [0, 3]);
        let colour = [0.2f32, 0.4, 0.6, 1.0].map(f32::to_bits);
        let all = PIPE_CLEAR_COLOR0 | PIPE_CLEAR_COLOR1 | PIPE_CLEAR_COLOR2;
        gl.context.clear(all, 0, 0, None, &colour, 0.0, 0);
        let least = sizes.into_iter().min().unwrap_or(0);
        for (n, target) in made.iter().enumerate() {
            for layer in 0..sizes[n] {
                let texel = if layer < least {
                    [51, 102, 153, 255]
                } else {
                    [9; 4]
                };
                let what = format!("target {n} of {sizes:?}, layer {layer}");
                assert_eq!(gl.texels(target, 0, layer, 4), texel.repeat(16), "{what}");
            }
        }
        gl.ok();
    }
}

/// A map of the third level of a texture reads that level's texels, and writes them.
fn each_level_of_three_is_mapped_as_its_own<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let made = gl.texture(PIPE_TEXTURE_2D, format, [8, 8, 1], 3, 0);
    let side = |level: u32| 8u32 >> level;
    let texel = |level: u32, n: u32| [level * 50 + n % 40, n, 7, 255].map(|v| v as u8);
    let of = |level: u32| -> Vec<u8> {
        (0..side(level).pow(2))
            .flat_map(|n| texel(level, n))
            .collect()
    };
    for level in 0..3 {
        let n = side(level);
        gl.write(&made, level, [0, 0, 0, n, n, 1], &of(level), 4 * n);
    }
    for level in 0..3 {
        let n = side(level);
        let whole = pipe_box([0, 0, 0, n, n, 1]);
        let usage = values::MapFlags(PIPE_MAP_READ | PIPE_MAP_WRITE);
        let mapped = gl.context.helper_transfer_map(&made, level, usage, &whole);
        let mapped = mapped.expect("a map");
        assert_eq!(mapped.bytes, of(level), "level {level}");
        let turned: Vec<u8> = of(level).into_iter().rev().collect();
        gl.context.helper_transfer_unmap(mapped.mapping, &turned);
        for other in 0..3 {
            let mut want = of(other);
            if other <= level {
                want.reverse();
            }
            assert_eq!(
                gl.texels(&made, other, 0, 4),
                want,
                "level {other} after {level}"
            );
        }
    }
    gl.ok();
}

/// A fragment program that reads four values is given noughts for those the vertex program compiled apart from it writes none of, the
/// third as well as the second.
fn inputs_no_stage_writes_are_nought_past_the_second<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        fragment: Some(
            "#version 430
layout(location = 0) in vec4 a; layout(location = 1) in vec4 b;
layout(location = 2) in vec4 c; layout(location = 3) in vec4 d;
layout(location = 0) out vec4 colour;
void main() { colour = vec4(a.x, b.x + 0.1, c.x + 0.2, d.x + 0.3); }",
        ),
        ..Sources::default()
    });
    let fragments = bound_now(gl);
    gl.program(&Sources {
        vertex: Some(
            "#version 430
layout(location = 0) out vec4 a;
void main() {
    gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0, 0.0, 1.0);
    a = vec4(0.8);
}",
        ),
        ..Sources::default()
    });
    bind(gl, &fragments, Stage::Fragment);
    gl.vertices(&[], &[]);
    square(gl);
    near(
        &gl.texels(&target, 0, 0, 4),
        &[204, 26, 51, 77].repeat(16),
        "one of four",
    );
    gl.ok();
}

/// A program that draws point n at pixel n of row 0 and tells a number read from each of four attributes.
const FOUR_ATTRIBUTES: &str = "#version 330
layout(location = 0) in uint a;
layout(location = 1) in uint b;
layout(location = 2) in uint c;
layout(location = 3) in uint d;
flat out uvec4 told;
void main() {
    gl_Position = vec4((float(gl_VertexID + gl_InstanceID) + 0.5) / 2.0 - 1.0, -0.75, 0.0, 1.0);
    told = uvec4(a, b, c, d);
}";
const TOLD: &str = "#version 330
flat in uvec4 told;
layout(location = 0) out uvec4 colour;
void main() { colour = told; }";

/// Four attributes, each of a stream of its own: whichever of them are of another kind than the program reads, start at a place no device
/// reads from, end before the draw does or are read once every so many instances, each gives its own numbers.
fn each_of_four_attributes_is_fetched_from_where_it_lies<B: HostWindows>(gl: &Gl<B>) {
    let numbers = PIPE_FORMAT_R32G32B32A32_UINT;
    let target = gl.texture(PIPE_TEXTURE_2D, numbers, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(FOUR_ATTRIBUTES),
        fragment: Some(TOLD),
        ..Sources::default()
    });
    let (own, other) = (PIPE_FORMAT_R32_UINT, PIPE_FORMAT_R32_FLOAT);
    let (pair, three) = (PIPE_FORMAT_R32G32_FLOAT, PIPE_FORMAT_R32G32B32_FLOAT);
    let number = |stream: usize, n: u32| 1000 * stream as u32 + n + 1;
    // Of each attribute: the bytes its stream starts at, its format, once in how many instances it is read, and how many the stream has.
    type Of = (u32, u32, u32, u32);
    let plain: Of = (0, own, 0, 4);
    let cases: [(&str, [Of; 4], u32); 9] = [
        ("each as it is read", [plain; 4], 0),
        (
            "three of another kind",
            [plain, (0, other, 0, 4), (0, pair, 0, 4), (0, three, 0, 4)],
            0,
        ),
        (
            "three at odd places",
            [plain, (1, own, 0, 4), (2, own, 0, 4), (3, own, 0, 4)],
            0,
        ),
        (
            "the last at an odd place",
            [plain, plain, plain, (3, own, 0, 4)],
            0,
        ),
        (
            "the third at an odd place",
            [plain, plain, (1, own, 0, 4), plain],
            0,
        ),
        (
            "the last too short",
            [plain, plain, plain, (0, own, 0, 2)],
            0,
        ),
        (
            "three every other instance",
            [plain, (0, own, 2, 4), (0, own, 2, 4), (0, own, 2, 4)],
            0,
        ),
        (
            "the last every other instance",
            [plain, plain, (0, own, 1, 4), (0, own, 2, 4)],
            0,
        ),
        (
            "the last from its second instance, too short",
            [plain, plain, (0, own, 0, 4), (0, own, 1, 4)],
            1,
        ),
    ];
    for (what, streams, first_instance) in cases {
        gl.write(
            &target,
            0,
            [0, 0, 0, SIDE, SIDE, 1],
            &[0xee; 256],
            16 * SIDE,
        );
        let instanced = streams.iter().any(|s| s.2 != 0);
        let held = streams.each_ref().map(|&(lead, format, _, count)| {
            let words = match format {
                PIPE_FORMAT_R32G32_FLOAT => 2,
                PIPE_FORMAT_R32G32B32_FLOAT => 3,
                _ => 1,
            };
            (lead, words, count)
        });
        let held: Vec<_> = (0..4usize)
            .map(|at| {
                let (lead, words, count) = held[at];
                let mut bytes = vec![0; lead as usize];
                for n in 0..count {
                    let mut element = vec![0xffff_ffffu32; words as usize];
                    element[0] = number(at, n);
                    bytes.extend(element.into_iter().flat_map(u32::to_le_bytes));
                }
                bytes.resize(bytes.len().next_multiple_of(4), 0);
                (gl.buffer(&bytes), lead, 4 * words)
            })
            .collect();
        let buffers: Vec<_> = held
            .iter()
            .map(|(b, lead, stride)| (b, *lead, *stride))
            .collect();
        let elements: Vec<_> = (0..4u8)
            .map(|at| {
                (
                    at,
                    0,
                    streams[usize::from(at)].1,
                    streams[usize::from(at)].2,
                )
            })
            .collect();
        gl.vertices(&buffers, &elements);
        let (vertices, instances) = if instanced { (1, 4) } else { (4, 1) };
        let info = DrawInfo {
            instance_count: instances,
            start_instance: first_instance,
            ..drawn(P::MESA_PRIM_POINTS)
        };
        gl.draw(&info, &[(0, vertices, 0)]);
        let got = gl.texels(&target, 0, 0, 16);
        for n in 0..4u32 {
            let texel = &got[16 * n as usize..][..16];
            for (at, &(_, _, every, count)) in streams.iter().enumerate() {
                let element = match every {
                    0 if instanced => 0,
                    0 => n,
                    every => first_instance + n / every,
                };
                // Past its stream's end an attribute is what the device makes of it.
                if element >= count {
                    continue;
                }
                let want = number(at, element).to_le_bytes();
                assert_eq!(
                    texel[4 * at..][..4],
                    want,
                    "{what}: attribute {at} of point {n}"
                );
            }
        }
        gl.ok();
    }
}

/// One state of three attributes draws from streams whose first, second or third starts at a place no device reads from, and is laid out
/// anew for each; what it was laid out as goes with it.
fn an_elements_state_is_laid_out_for_each_way_it_is_fetched<B: HostWindows>(gl: &Gl<B>) {
    let numbers = PIPE_FORMAT_R32G32B32A32_UINT;
    let target = gl.texture(PIPE_TEXTURE_2D, numbers, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(
            &FOUR_ATTRIBUTES.replace("told = uvec4(a, b, c, d)", "told = uvec4(a, b, c, 7u)"),
        ),
        fragment: Some(TOLD),
        ..Sources::default()
    });
    let bytes = |lead: usize, stream: u32| {
        let words = (0..4u32).flat_map(|n| (100 * stream + n).to_le_bytes());
        let mut bytes: Vec<u8> = vec![0; lead].into_iter().chain(words).collect();
        bytes.resize(20, 0);
        gl.buffer(&bytes)
    };
    let held = |odd: usize| {
        [0, 1, 2].map(|n| (bytes(usize::from(n == odd), n as u32), u32::from(n == odd)))
    };
    let elements = [0u8, 1, 2].map(|stream| VertexElement {
        src_offset: 0,
        vertex_buffer_index: stream,
        dual_slot: false,
        src_format: PIPE_FORMAT_R32_UINT as u8,
        src_stride: 4,
        instance_divisor: 0,
    });
    let state = gl.context.create_vertex_elements_state(&elements);
    let state = state.expect("vertex elements");
    gl.context.bind_vertex_elements_state(Some(&state));
    for odd in [0, 1, 2, 3, 0] {
        let held = held(odd);
        let bound = held.each_ref().map(|(buffer, buffer_offset)| VertexBuffer {
            is_user_buffer: false,
            buffer_offset: *buffer_offset,
            buffer: VertexBufferBuffer {
                resource: Some(buffer),
            },
        });
        gl.context.set_vertex_buffers(&bound);
        gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 4, 0)]);
        let got = gl.texels(&target, 0, 0, 16);
        let want = (0..4u32).flat_map(|n| [n, 100 + n, 200 + n, 7]);
        let want: Vec<u8> = want.flat_map(u32::to_le_bytes).collect();
        assert_eq!(got[..64], want, "stream {odd} at an odd place");
    }
    gl.vertices(&[], &[]);
    drop(state);
    gl.ok();
}

type View<B> = Arc<<Driver<B> as Gallium>::SamplerView>;

/// Binds `views` from unit nought on, each with `sampling`, for the fragment program.
fn seen<B: HostWindows>(gl: &Gl<B>, views: &[View<B>], sampling: impl Fn(&mut SamplerState)) {
    let (stage, count) = (S::MESA_SHADER_FRAGMENT, views.len() as u32);
    let sampler = sampler(gl, sampling);
    gl.context
        .bind_sampler_states(stage, 0, &vec![Some(&sampler); views.len()]);
    let views: Vec<_> = views.iter().map(Some).collect();
    gl.context
        .set_sampler_views(stage, 0, count, 0, Some(&views));
}

/// Of four views of one texture, that pick another channel each as the first, each gives its own.
fn each_of_four_textures_is_seen_as_its_own_view_says<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let held = gl.texture(PIPE_TEXTURE_2D, format, [1, 1, 1], 1, 0);
    gl.write(&held, 0, [0, 0, 0, 1, 1, 1], &[10, 20, 30, 40], 4);
    over(
        gl,
        "0.0",
        "#version 330
uniform sampler2D a, b, c, d;
layout(location = 0) out vec4 colour;
void main() {
    vec2 at = vec2(0.5);
    colour = vec4(textureLod(a, at, 0.0).x, textureLod(b, at, 0.0).x, textureLod(c, at, 0.0).x, textureLod(d, at, 0.0).x);
}",
    );
    for turned in 0..4u32 {
        let picks = [0, 1, 2, 3].map(|n| (n + turned) % 4);
        let views = picks.map(|pick| {
            let picked = [pick, 1, 2, 3];
            view_of(gl, &held, (PIPE_TEXTURE_2D, format), [0, 0], [0, 0], picked)
        });
        seen(gl, &views, |_| {});
        square(gl);
        let want = picks.map(|pick| 10 * (pick as u8 + 1));
        near(&gl.texels(&target, 0, 0, 4), &want.repeat(16), "four picks");
    }
    gl.ok();
}

/// Of four textures of unlike channels, each read past its edge, each gives the border's colour in the channels it has and noughts and an
/// alpha of one in the others.
fn each_of_four_borders_has_the_channels_of_its_texture<B: HostWindows>(gl: &Gl<B>) {
    let made = [(); 4].map(|()| gl.target());
    gl.framebuffer(&made.each_ref(), None);
    over(
        gl,
        "0.0",
        "#version 330
uniform sampler2D a, b, c, d;
layout(location = 0) out vec4 first;
layout(location = 1) out vec4 second;
layout(location = 2) out vec4 third;
layout(location = 3) out vec4 fourth;
void main() {
    vec2 at = vec2(3.0, 0.5);
    first = textureLod(a, at, 0.0); second = textureLod(b, at, 0.0);
    third = textureLod(c, at, 0.0); fourth = textureLod(d, at, 0.0);
}",
    );
    let (four, two, one) = (
        PIPE_FORMAT_R8G8B8A8_UNORM,
        PIPE_FORMAT_R8G8_UNORM,
        PIPE_FORMAT_R8_UNORM,
    );
    let border = [51u8, 102, 153, 204];
    for formats in [[four, four, one, two], [one, two, four, one]] {
        let views = formats.map(|format| {
            let held = gl.texture(PIPE_TEXTURE_2D, format, [1, 1, 1], 1, 0);
            view_of(gl, &held, (PIPE_TEXTURE_2D, format), [0, 0], [0, 0], PLAIN)
        });
        seen(gl, &views, |state| {
            state.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
            state.border_color = border.map(|v| (f32::from(v) / 255.0).to_bits());
        });
        square(gl);
        for ((n, target), format) in (0..).zip(&made).zip(formats) {
            let channels = if format == four {
                4
            } else if format == two {
                2
            } else {
                1
            };
            let want: [u8; 4] = std::array::from_fn(|c| match c {
                c if c < channels => border[c],
                3 => 255,
                _ => 0,
            });
            let what = format!("texture {n} of {formats:?}");
            near(&gl.texels(target, 0, 0, 4), &want.repeat(16), &what);
        }
    }
    gl.ok();
}

/// Five textures of unlike shapes that each hold another kind of number than the program samples give each an alpha of one and noughts,
/// an array of samples noughts alone, beside one of the program's own kind.
fn each_of_five_textures_of_another_kind_has_a_stand_in<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let (float, whole) = (PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_R8G8B8A8_UINT);
    let (flat, array, cube) = (PIPE_TEXTURE_2D, PIPE_TEXTURE_2D_ARRAY, PIPE_TEXTURE_CUBE);
    let views = [
        (flat, whole, [2, 2, 1], 0),
        (flat, float, [2, 2, 1], 0),
        (array, whole, [2, 2, 3], 0),
        (cube, whole, [2, 2, 6], 0),
        (array, whole, [SIDE, SIDE, 2], 4),
        (flat, float, [2, 2, 1], 0),
    ]
    .map(|(target, format, size, samples)| {
        let held = gl.texture(target, format, size, 1, samples);
        for layer in (0..size[2]).filter(|_| samples == 0) {
            gl.write(&held, 0, [0, 0, layer, 2, 2, 1], &[51; 16], 8);
        }
        view_of(gl, &held, (target, format), [0, 0], [0, size[2] - 1], PLAIN)
    });
    over(
        gl,
        "0.0",
        "#version 330
uniform sampler2D a;
uniform usampler2D b;
uniform sampler2DArray c;
uniform samplerCube d;
uniform sampler2DMSArray e;
uniform sampler2D own;
in vec2 pixel;
layout(location = 0) out vec4 colour;
void main() {
    vec4 told[5];
    told[0] = textureLod(a, vec2(0.5), 0.0);
    told[1] = vec4(textureLod(b, vec2(0.5), 0.0));
    told[2] = textureLod(c, vec3(0.5, 0.5, 2.0), 0.0);
    // The last of a cube's faces.
    told[3] = textureLod(d, vec3(0.1, 0.1, -1.0), 0.0);
    told[4] = texelFetch(e, ivec3(1, 1, 1), 2) + vec4(0.0, 0.0, 0.0, 1.0);
    vec4 all = told[int(pixel.x) + int(pixel.y) * 4 > 4 ? 4 : int(pixel.x) + int(pixel.y) * 4];
    colour = vec4(all.rgb + textureLod(own, vec2(0.5), 0.0).r, all.a);
}",
    );
    seen(gl, &views, |_| {});
    square(gl);
    near(
        &gl.texels(&target, 0, 0, 4),
        &[51, 51, 51, 255].repeat(16),
        "five stand-ins",
    );
    gl.ok();
}

/// Three arrays of samples, of two, three and four layers, each give their last layer's texels, whichever comes first.
fn each_of_three_arrays_of_samples_has_its_own_layers<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let arrays = [2u32, 3, 4].map(|layers| {
        let held = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, layers], 1, 4);
        for layer in 0..layers {
            into_layers(gl, &[&held], [layer; 2]);
            let red = (10 * layers + layer) as f32 / 255.0;
            let colour = [red, 0.0, 0.0, 1.0].map(f32::to_bits);
            gl.context
                .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &colour, 0.0, 0);
        }
        let own = (PIPE_TEXTURE_2D_ARRAY, format);
        view_of(gl, &held, own, [0, 0], [0, layers - 1], PLAIN)
    });
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    for order in [[0usize, 1, 2], [2, 0, 1], [1, 2, 0]] {
        let last = order.map(|n| n as i32 + 1);
        let read =
            |name: &str, layer: i32| format!("texelFetch({name}, ivec3(2, 1, {layer}), 3).r");
        over(
            gl,
            "0.0",
            &format!(
                "#version 330
uniform sampler2DMSArray a, b, c;
layout(location = 0) out vec4 colour;
void main() {{ colour = vec4({}, {}, {}, 1.0); }}",
                read("a", last[0]),
                read("b", last[1]),
                read("c", last[2])
            ),
        );
        seen(gl, &order.map(|n| arrays[n].clone()), |_| {});
        square(gl);
        let [a, b, c] = order.map(|n| 11 * (n as u8 + 2) - 1);
        let want = [a, b, c, 255].repeat(16);
        near(&gl.texels(&target, 0, 0, 4), &want, &format!("{order:?}"));
    }
    gl.ok();
}

/// An image's texture of `format` and size, of noughts.
fn stored<B: HostWindows>(
    gl: &Gl<B>,
    format: u32,
    [width, height]: [u32; 2],
    bytes: u32,
) -> Held<B> {
    let mut template = template_of(PIPE_TEXTURE_2D, [width, height, 1], 1, format);
    template.bind = PIPE_BIND_SHADER_IMAGE;
    let made = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
    let (row, whole) = (bytes * width, [0, 0, 0, width, height, 1]);
    gl.write(&made, 0, whole, &vec![0; (row * height) as usize], row);
    made
}

/// Dispatches one group of `source` over `images`, from unit nought on, for `access`.
fn over_images<B: HostWindows>(
    gl: &Gl<B>,
    source: &str,
    images: Vec<ImageView<'_, Resource<B>>>,
    access: u32,
) {
    gl.program(&Sources {
        compute: Some(source),
        ..Sources::default()
    });
    let count = images.len() as u32;
    let images: Vec<_> = images
        .into_iter()
        .map(|view| ImageView {
            shader_access: access as u16,
            ..view
        })
        .collect();
    let stage = S::MESA_SHADER_COMPUTE;
    gl.context
        .set_shader_images(stage, 0, count, 0, Some(&images));
    dispatched(gl);
    gl.context.set_shader_images(stage, 0, 0, count, None);
}

/// Four images a program names no format of are each written in the format it is bound in, whichever is where.
fn each_of_four_images_without_a_format_is_written_in_its_own<B: HostWindows>(gl: &Gl<B>) {
    let halves = [0x3800u16, 0x3400, 0x3a00, 0x3c00]
        .map(u16::to_le_bytes)
        .concat();
    let singles = [0.5f32, 0.25, 0.75, 1.0].map(f32::to_le_bytes).concat();
    let formats = [
        (PIPE_FORMAT_R8G8B8A8_UNORM, vec![128, 64, 191, 255]),
        (PIPE_FORMAT_R32_FLOAT, singles[..4].to_vec()),
        (PIPE_FORMAT_R16G16B16A16_FLOAT, halves),
        (PIPE_FORMAT_R32G32B32A32_FLOAT, singles),
    ];
    for turned in 0..4 {
        let mut formats = formats.clone();
        formats.rotate_left(turned);
        let made = formats
            .each_ref()
            .map(|(format, texel)| stored(gl, *format, [1, 1], texel.len() as u32));
        let images = made
            .iter()
            .map(|held| image(held, held.template.format.0, (0, 0), [0, 0]));
        over_images(
            gl,
            "#version 430
layout(local_size_x = 1) in;
layout(binding = 0) writeonly uniform image2D a;
layout(binding = 1) writeonly uniform image2D b;
layout(binding = 2) writeonly uniform image2D c;
layout(binding = 3) writeonly uniform image2D d;
void main() {
    vec4 told = vec4(0.5, 0.25, 0.75, 1.0);
    imageStore(a, ivec2(0), told); imageStore(b, ivec2(0), told);
    imageStore(c, ivec2(0), told); imageStore(d, ivec2(0), told);
}",
            images.collect(),
            PIPE_IMAGE_ACCESS_WRITE,
        );
        for (n, (held, (format, texel))) in made.iter().zip(&formats).enumerate() {
            let got = gl.texels(held, 0, 0, texel.len() as u32);
            assert_eq!(&got, texel, "image {n} of format {format}");
        }
    }
    gl.ok();
}

/// Four images of one buffer, each of a range of its own, add to the first word of it.
fn each_of_four_images_of_a_buffer_starts_at_its_own_place<B: HostWindows>(gl: &Gl<B>) {
    let word = PIPE_FORMAT_R32_UINT;
    let first: Vec<u32> = (0..256).collect();
    for places in [[1u32, 66, 131, 200], [200, 131, 66, 1], [66, 200, 1, 131]] {
        let bytes: Vec<u8> = first.iter().flat_map(|w| w.to_le_bytes()).collect();
        let held = gl.buffer(&bytes);
        let images = places.map(|at| image(&held, word, (0, 0), [4 * at, 16]));
        over_images(
            gl,
            "#version 430
layout(local_size_x = 1) in;
layout(r32ui, binding = 0) uniform uimageBuffer a;
layout(r32ui, binding = 1) uniform uimageBuffer b;
layout(r32ui, binding = 2) uniform uimageBuffer c;
layout(r32ui, binding = 3) uniform uimageBuffer d;
void main() {
    imageStore(a, 0, imageLoad(a, 0) + 1000u); imageStore(b, 0, imageLoad(b, 0) + 2000u);
    imageStore(c, 0, imageLoad(c, 0) + 3000u); imageStore(d, 0, imageLoad(d, 0) + 4000u);
}",
            images.into(),
            PIPE_IMAGE_ACCESS_READ | PIPE_IMAGE_ACCESS_WRITE,
        );
        let mut want = first.clone();
        for (n, at) in (1u32..).zip(places) {
            want[at as usize] += 1000 * n;
        }
        assert_eq!(super::operations::words(gl, &held), want, "{places:?}");
    }
    gl.ok();
}

/// Images of words that many invocations change are held in rows of their own width each: four textures of unlike sizes, the last bound
/// twice, are changed in their last texel, whichever is where.
fn each_of_five_images_of_words_is_as_wide_as_its_own<B: HostWindows>(gl: &Gl<B>) {
    let word = PIPE_FORMAT_R32_UINT;
    for turned in 0..4usize {
        let mut sizes = [[2u32, 3], [3, 2], [5, 2], [70, 3]];
        sizes.rotate_left(turned);
        let made = sizes.map(|size| stored(gl, word, size, 4));
        let images = [0, 1, 2, 3, 3].map(|n: usize| image(&made[n], word, (0, 0), [0, 0]));
        let named: String = ["a", "b", "c", "d", "e"]
            .iter()
            .enumerate()
            .map(|(n, name)| format!("layout(r32ui, binding = {n}) uniform uimage2D {name};\n"))
            .collect();
        over_images(
            gl,
            &format!(
                "#version 430
layout(local_size_x = 1) in;
{named}void main() {{
    imageAtomicAdd(a, imageSize(a) - 1, 1u); imageAtomicAdd(b, imageSize(b) - 1, 2u);
    imageAtomicAdd(c, imageSize(c) - 1, 3u); imageAtomicAdd(d, imageSize(d) - 1, 4u);
    imageAtomicAdd(e, imageSize(e) - 1, 500u); imageAtomicAdd(e, ivec2(0), 9u);
}}"
            ),
            images.into(),
            PIPE_IMAGE_ACCESS_READ | PIPE_IMAGE_ACCESS_WRITE,
        );
        for (n, (held, [width, height])) in made.iter().zip(sizes).enumerate() {
            let mut want = vec![0u32; (width * height) as usize];
            if let Some(last) = want.last_mut() {
                *last = [1, 2, 3, 504][n];
            }
            want[0] += if n == 3 { 9 } else { 0 };
            let want: Vec<u8> = want.into_iter().flat_map(u32::to_le_bytes).collect();
            assert_eq!(
                gl.texels(held, 0, 0, 4),
                want,
                "image {n} of {width} by {height}"
            );
        }
    }
    gl.ok();
}

/// Four images written in another format than their textures' each hold what is written there.
fn each_of_four_images_is_written_through_its_own_copy<B: HostWindows>(gl: &Gl<B>) {
    let made = [(); 4].map(|()| stored(gl, PIPE_FORMAT_R8G8B8A8_UNORM, [2, 1], 4));
    let word = PIPE_FORMAT_R32_UINT;
    let images = made.iter().map(|held| image(held, word, (0, 0), [0, 0]));
    over_images(
        gl,
        "#version 430
layout(local_size_x = 1) in;
layout(r32ui, binding = 0) writeonly uniform uimage2D a;
layout(r32ui, binding = 1) writeonly uniform uimage2D b;
layout(r32ui, binding = 2) writeonly uniform uimage2D c;
layout(r32ui, binding = 3) writeonly uniform uimage2D d;
void main() {
    imageStore(a, ivec2(0), uvec4(0x04030201u)); imageStore(b, ivec2(1, 0), uvec4(0x14131211u));
    imageStore(c, ivec2(0), uvec4(0x24232221u)); imageStore(d, ivec2(1, 0), uvec4(0x34333231u));
}",
        images.collect(),
        PIPE_IMAGE_ACCESS_WRITE,
    );
    for (n, held) in made.iter().enumerate() {
        let mut want = [0u8; 8];
        let own = [1, 2, 3, 4].map(|v| v + 16 * n as u8);
        want[4 * (n % 2)..][..4].copy_from_slice(&own);
        assert_eq!(gl.texels(held, 0, 0, 4), want, "image {n}");
    }
    gl.ok();
}

/// Three blocks of constants longer than the ranges bound to them give their own first words and noughts past those, beside three blocks
/// of storage no buffer is bound to, which give noughts.
fn each_of_three_blocks_past_its_range_reads_zeros<B: HostWindows>(gl: &Gl<B>) {
    let own = beside(gl);
    own.program(&Sources {
        compute: Some(
            "#version 430
layout(local_size_x = 1) in;
layout(std140, binding = 0) uniform A { uvec4 a[4]; };
layout(std140, binding = 1) uniform B { uvec4 b[4]; };
layout(std140, binding = 2) uniform C { uvec4 c[4]; };
layout(std430, binding = 0) buffer Told { uint told[9]; };
layout(std430, binding = 1) readonly buffer X { uint x[2]; };
layout(std430, binding = 2) readonly buffer Y { uint y[2]; };
layout(std430, binding = 3) readonly buffer Z { uint z[2]; };
void main() {
    told[0] = a[0].y; told[1] = b[0].y; told[2] = c[0].y;
    told[3] = a[3].y + 1u; told[4] = b[3].y + 1u; told[5] = c[3].y + 1u;
    told[6] = x[0] + x[1] + 1u; told[7] = y[0] + y[1] + 1u; told[8] = z[0] + z[1] + 1u;
}",
        ),
        ..Sources::default()
    });
    let stage = S::MESA_SHADER_COMPUTE;
    // Of every slot a buffer as long as a block, and one of its first element alone.
    let given = [4usize, 1].map(|length| {
        let of = |n: u32| {
            own.buffer(
                &vec![60 + n; 4 * length]
                    .iter()
                    .flat_map(|w| w.to_le_bytes())
                    .collect::<Vec<_>>(),
            )
        };
        (0..5).map(of).collect::<Vec<_>>()
    });
    let told = |written: u32, given: &[Held<B>]| {
        for (slot, buffer) in (0..).zip(given) {
            let range = ConstantBuffer {
                buffer: Some(buffer),
                buffer_offset: 0,
                buffer_size: buffer.template.width0,
                user_buffer: None,
            };
            own.context.set_constant_buffer(stage, slot, Some(&range));
        }
        let told = own.buffer(&[0; 36]);
        let ranges = [0, 1, 2, 3].map(|n| ShaderBuffer {
            buffer: (n == written).then_some(&told),
            buffer_offset: 0,
            buffer_size: 36,
        });
        own.context
            .set_shader_buffers(stage, 0, 4, Some(&ranges), 1 << written);
        dispatched(&own);
        own.context.set_shader_buffers(stage, 0, 4, None, 0);
        super::operations::words(&own, &told)
    };
    // The first run, as the tests' compiler numbers the program's blocks, is refused.
    dispatched(&own);
    own.context.set.borrow_mut().programs.blocks_after_images(0);
    // Which of the four blocks is the one written, and which slot has which constants, is Mesa's to say.
    let written = (0..4u32).find(|written| told(*written, &given[0])[3] != 0);
    let written = written.expect("a block that is written");
    let whole = told(written, &given[0]);
    let [a, b, c] = [whole[0], whole[1], whole[2]];
    let mut slots = [a, b, c];
    slots.sort_unstable();
    assert!(slots[0] < slots[1] && slots[1] < slots[2], "{whole:?}");
    assert_eq!(whole[3..], [a + 1, b + 1, c + 1, 1, 1, 1]);
    assert_eq!(told(written, &given[1]), [a, b, c, 1, 1, 1, 1, 1, 1]);
    let status = own.driver.shared.backend().status();
    assert_eq!(status, DeviceStatus::Ok);
    for slot in 0..5 {
        own.context.set_constant_buffer(stage, slot, None);
    }
    own.context.destroy();
}

/// A geometry program's points, one a layer, go to the layers of three arrays at once, as many as the shortest has, each of the two draws
/// with the border its fragment program reads then.
fn layers_of_three_targets_are_drawn_as_far_as_all_go<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let made = [4u32, 4, 3]
        .map(|layers| gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, layers], 1, 0));
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some(
            "#version 430
flat out int number;
void main() { number = gl_VertexID; gl_Position = vec4(0.0); }",
        ),
        geometry: Some(
            "#version 430
layout(points) in;
layout(triangle_strip, max_vertices = 4) out;
flat in int number[];
flat out float told;
void main() {
    for (int i = 0; i < 4; i++) {
        gl_Position = vec4(vec2(i & 1, i >> 1) * 2.0 - 1.0, 0.0, 1.0);
        gl_Layer = number[0];
        told = float(number[0] * 10) / 255.0;
        EmitVertex();
    }
}",
        ),
        fragment: Some(
            "#version 430
uniform sampler2D one;
flat in float told;
layout(location = 0) out vec4 a;
layout(location = 1) out vec4 b;
layout(location = 2) out vec4 c;
void main() {
    float past = textureLod(one, vec2(3.0, 0.5), 0.0).r;
    a = vec4(told, past, 1.0 / 255.0, 1.0); b = vec4(told, past, 2.0 / 255.0, 1.0); c = vec4(told, past, 3.0 / 255.0, 1.0);
}",
        ),
        ..Sources::default()
    });
    let picture = gl.texture(PIPE_TEXTURE_2D, format, [1, 1, 1], 1, 0);
    let view = view_of(
        gl,
        &picture,
        (PIPE_TEXTURE_2D, format),
        [0, 0],
        [0, 0],
        PLAIN,
    );
    for border in [51u8, 204] {
        for held in &made {
            for layer in 0..u32::from(held.template.array_size) {
                let whole = [0, 0, layer, SIDE, SIDE, 1];
                gl.write(held, 0, whole, &[9; 64], 4 * SIDE);
            }
        }
        seen(gl, std::slice::from_ref(&view), |state| {
            state.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
            state.border_color = [f32::from(border) / 255.0, 0.0, 0.0, 1.0].map(f32::to_bits);
        });
        into_layers(gl, &made.each_ref(), [0, 3]);
        gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 3, 0)]);
        for (n, held) in (1u8..).zip(&made) {
            for layer in 0..u32::from(held.template.array_size) {
                let want = match layer {
                    3 => [9; 4],
                    _ => [10 * layer as u8, border, n, 255],
                };
                let what = format!("target {n}, layer {layer}, border {border}");
                near(&gl.texels(held, 0, layer, 4), &want.repeat(16), &what);
            }
        }
    }
    gl.ok();
}

/// What lies between the back of clip space and its middle is drawn by a state whose depths start at the back, and cut by one whose
/// depths start at the middle, whichever was made first.
fn a_square_behind_the_near_end_is_cut_as_its_state_says<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    over(gl, "-0.5", WHITE);
    for from_middle in [true, false, true, false] {
        gl.raster_of(|state| state.clip_halfz = from_middle.into());
        // Half of the depths there are, which lie among them either way.
        super::kept::viewport_of(gl, true, (0.5, 1.0), from_middle);
        filled(gl, &target, [0; 4]);
        square(gl);
        let want = if from_middle { [0; 64] } else { [255; 64] };
        assert_eq!(
            gl.texels(&target, 0, 0, 4),
            want,
            "from the middle {from_middle}"
        );
    }
    gl.ok();
}

/// Of two maps open at once, one that gives up what its buffer held and one that keeps it, each treats its own as it was asked to, though
/// a draw reads both buffers before they are written.
fn a_map_that_keeps_what_is_there_follows_one_that_does_not<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(PLACED),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    let kept = gl.buffer(&corners());
    let gone = gl.buffer(&corners());
    let half = kept.template.width0 / 2;
    let part = pipe_box([half, 0, 0, 8, 1, 1]);
    let whole = pipe_box([0, 0, 0, gone.template.width0, 1, 1]);
    let write = |more: u32| values::MapFlags(PIPE_MAP_WRITE | more);
    let first = gl
        .context
        .buffer_map(&gone, 0, write(PIPE_MAP_DISCARD_WHOLE_RESOURCE), &whole);
    let second = gl.context.buffer_map(&kept, 0, write(0), &part);
    let (first, second) = (first.expect("a map"), second.expect("a map"));
    for held in [&kept, &gone] {
        gl.vertices(&[(held, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
        gl.draw(&drawn(P::MESA_PRIM_TRIANGLES), &[(0, 3, 0)]);
    }
    gl.context
        .buffer_unmap(first.mapping, &vec![7; whole.width as usize]);
    gl.context.buffer_unmap(second.mapping, &[8; 8]);
    let mut want = corners();
    want[half as usize..][..8].fill(8);
    let bytes = |held: &Held<B>| -> Vec<u8> {
        let numbers = super::streamed::numbers(gl, held);
        numbers.into_iter().flat_map(f32::to_le_bytes).collect()
    };
    assert_eq!(bytes(&kept), want, "what was not mapped stays");
    assert_eq!(bytes(&gone), vec![7; want.len()]);
    gl.ok();
}

/// What the passes are told of a target is its own part: its level, its layer, its size there and its format, of each of two unlike ones,
/// and of one seen in another format than its texture's.
fn a_target_is_told_of_as_the_part_it_is<B: HostWindows>(gl: &Gl<B>) {
    let (own, word) = (PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_R32_UINT);
    let whole = gl.texture(PIPE_TEXTURE_2D_ARRAY, own, [16, 8, 3], 2, 0);
    let numbers = gl.texture(PIPE_TEXTURE_2D_ARRAY, word, [32, 16, 4], 3, 0);
    // Each: the texture and what it is seen as, a level and a layer.
    for (texture, format, level, layer) in [
        (&whole, own, 1u32, 2u32),
        (&numbers, word, 2, 3),
        (&whole, own, 0, 0),
        (&numbers, own, 2, 1),
        (&whole, word, 1, 0),
        (&numbers, own, 1, 0),
    ] {
        let surface = |format: u32| Surface {
            reference: Reference { count: 0 },
            format: values::Format(format),
            nr_samples: 0,
            first_layer: layer,
            last_layer: layer,
            level,
            texture: None,
        };
        let mut cbufs = std::array::from_fn(|n| surface(if n == 0 { format } else { 0 }));
        cbufs[0].texture = Some(texture);
        let [width, height] = [texture.template.width0, texture.template.height0.into()];
        gl.context.set_framebuffer_state(&FramebufferState {
            width: width >> level,
            height: height >> level,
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
        let (_backend, tracker) = gl.context.recording();
        let targets = tracker.targets().expect("the targets set");
        let colour = targets.colors[0].as_ref().expect("a colour target");
        let target = &colour.target;
        let told = (
            target.format,
            target.mip,
            target.layer,
            target.width,
            target.height,
        );
        // One seen as another is drawn into through a copy of its own, of one level and layer.
        let through = format != texture.template.format.0;
        let (level_told, layer_told) = if through { (0, 0) } else { (level, layer) };
        let format = crate::format::format(format).expect("a format");
        let want = (
            format,
            level_told,
            layer_told,
            width >> level,
            height >> level,
        );
        assert_eq!(told, want);
    }
    gl.framebuffer(&[&gl.target()], None);
    gl.ok();
}

/// Of three units given, those with no image lack one the program may name; the units emptied after them lack none.
fn units_emptied_after_those_given_lack_no_image<B: HostWindows>(gl: &Gl<B>) {
    let word = PIPE_FORMAT_R32_UINT;
    let held = gl.buffer(&[0; 16]);
    let stage = S::MESA_SHADER_COMPUTE;
    let given = || image(&held, word, (0, 0), [0, 16]);
    let none = || ImageView {
        resource: None,
        ..given()
    };
    for (images, trailing, lacks) in [
        ([given(), given(), given()], 3, 0),
        ([given(), none(), none()], 3, 0b110),
        ([none(), given(), given()], 0, 0b001),
        ([given(), given(), none()], 2, 0b100),
    ] {
        gl.context
            .set_shader_images(stage, 0, 3, trailing, Some(&images));
        let set = gl.context.set.borrow();
        assert_eq!(set.bound.without_image[Stage::Compute as usize], lacks);
        drop(set);
        gl.context.set_shader_images(stage, 0, 0, 6, None);
    }
    gl.ok();
}

/// Of three attributes of another kind of number than the program reads, each of more numbers than the one before it, each gives the bits
/// of its last.
fn each_attribute_of_another_kind_gives_its_last_number<B: HostWindows>(gl: &Gl<B>) {
    let numbers = PIPE_FORMAT_R32G32B32A32_UINT;
    let target = gl.texture(PIPE_TEXTURE_2D, numbers, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(
            "#version 330
layout(location = 0) in uint a;
layout(location = 1) in uvec2 b;
layout(location = 2) in uvec3 c;
layout(location = 3) in uvec4 d;
flat out uvec4 told;
void main() {
    gl_Position = vec4((float(gl_VertexID) + 0.5) / 2.0 - 1.0, -0.75, 0.0, 1.0);
    told = uvec4(a, b.y, c.z, d.w);
}",
        ),
        fragment: Some(TOLD),
        ..Sources::default()
    });
    let words: Vec<u32> = (0..64).map(|n| (n as f32 + 0.5).to_bits()).collect();
    let held = gl.buffer(
        &words
            .iter()
            .flat_map(|w| w.to_le_bytes())
            .collect::<Vec<_>>(),
    );
    let [one, two, three, four] = [
        PIPE_FORMAT_R32_FLOAT,
        PIPE_FORMAT_R32G32_FLOAT,
        PIPE_FORMAT_R32G32B32_FLOAT,
        PIPE_FORMAT_R32G32B32A32_FLOAT,
    ];
    gl.vertices(
        &[(&held, 0, 40)],
        &[
            (0, 0, one, 0),
            (0, 4, two, 0),
            (0, 12, three, 0),
            (0, 24, four, 0),
        ],
    );
    gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 4, 0)]);
    let got = gl.texels(&target, 0, 0, 16);
    for n in 0..4usize {
        let want = [0, 2, 5, 9].map(|word| words[10 * n + word].to_le_bytes());
        assert_eq!(got[16 * n..][..16], want.concat(), "vertex {n}");
    }
    gl.ok();
}

/// A draw of three ranges of which the last alone goes past the end of a stream draws the vertices there are.
fn each_range_of_a_draw_is_held_to_its_streams<B: HostWindows>(gl: &Gl<B>) {
    let numbers = PIPE_FORMAT_R32G32B32A32_UINT;
    let target = gl.texture(PIPE_TEXTURE_2D, numbers, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(FOUR_ATTRIBUTES),
        fragment: Some(TOLD),
        ..Sources::default()
    });
    let held = |count: u32| {
        let words = (0..count).flat_map(|n| (n + 40).to_le_bytes());
        gl.buffer(&words.collect::<Vec<_>>())
    };
    let (long, short) = (held(4), held(3));
    let word = PIPE_FORMAT_R32_UINT;
    gl.vertices(
        &[(&long, 0, 4), (&short, 0, 4)],
        &[
            (0, 0, word, 0),
            (0, 0, word, 0),
            (1, 0, word, 0),
            (0, 0, word, 0),
        ],
    );
    // Lines whose first vertex provokes, as the device has them, whose ranges go in one draw; the points after it
    // say what each vertex holds.
    gl.raster_of(|state| state.flatshade_first = 1);
    gl.draw(
        &drawn(P::MESA_PRIM_LINES),
        &[(0, 2, 0), (0, 2, 0), (2, 2, 0)],
    );
    gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 3, 0)]);
    let got = gl.texels(&target, 0, 0, 16);
    for n in 0..3u32 {
        let want = [n + 40; 4].map(u32::to_le_bytes).concat();
        assert_eq!(got[16 * n as usize..][..16], want, "vertex {n}");
    }
    gl.ok();
}

/// A program that samples integers at the third unit is given an incomplete texture's nought and one where floats are bound there, beside
/// two units of floats it samples as such.
fn an_integer_sampler_past_the_second_unit_takes_no_float<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let float = PIPE_FORMAT_R8G8B8A8_UNORM;
    let views = [10u8, 20, 30, 40].map(|value| {
        let held = gl.texture(PIPE_TEXTURE_2D, float, [2, 2, 1], 1, 0);
        gl.write(&held, 0, [0, 0, 0, 2, 2, 1], &[value; 16], 8);
        view_of(gl, &held, (PIPE_TEXTURE_2D, float), [0, 0], [0, 0], PLAIN)
    });
    over(
        gl,
        "0.0",
        "#version 330
uniform sampler2D a, b;
uniform usampler2D c, d;
layout(location = 0) out vec4 colour;
void main() {
    vec2 at = vec2(0.5);
    uvec4 last = textureLod(c, at, 0.0) + textureLod(d, at, 0.0);
    colour = vec4(textureLod(a, at, 0.0).x, textureLod(b, at, 0.0).x, float(last.x), float(last.w) * 0.25);
}",
    );
    seen(gl, &views, |_| {});
    square(gl);
    near(
        &gl.texels(&target, 0, 0, 4),
        &[10, 20, 0, 128].repeat(16),
        "two of each",
    );
    gl.ok();
}

/// Three outputs of fewer numbers than their targets hold each fill theirs: with noughts, and an alpha of one.
fn each_of_three_narrow_outputs_fills_its_target<B: HostWindows>(gl: &Gl<B>) {
    let (float, whole) = (PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_R8G8B8A8_UINT);
    for formats in [[float, float, whole], [whole, float, float], [float; 3]] {
        let made = formats.map(|format| {
            let made = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
            gl.write(&made, 0, [0, 0, 0, SIDE, SIDE, 1], &[9; 64], 4 * SIDE);
            made
        });
        gl.framebuffer(&made.each_ref(), None);
        let kind = |n: usize| if formats[n] == whole { "uvec2" } else { "vec2" };
        let value = |n: usize| match formats[n] == whole {
            true => format!("uvec2({}u, 7u)", n + 1),
            false => format!("vec2({}.0, 7.0) / 255.0", n + 1),
        };
        let declared: String = (0..3)
            .map(|n| format!("layout(location = {n}) out {} o{n};\n", kind(n)))
            .collect();
        let given: String = (0..3).map(|n| format!("o{n} = {}; ", value(n))).collect();
        over(
            gl,
            "0.0",
            &format!("#version 330\n{declared}void main() {{ {given}}}"),
        );
        square(gl);
        for (n, target) in made.iter().enumerate() {
            let one = if formats[n] == whole { 1 } else { 255 };
            let want = [n as u8 + 1, 7, 0, one].repeat(16);
            assert_eq!(
                gl.texels(target, 0, 0, 4),
                want,
                "target {n} of {formats:?}"
            );
        }
    }
    gl.ok();
}

/// Indices of a strip that restarts at the largest of their width are a geometry program's as they are, those of one that restarts at
/// another or nowhere are rewritten, and so are those of a list that restarts.
fn a_strip_is_rewritten_for_a_geometry_program_only_where_it_must<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    // The last vertex provokes nothing here: OpenGL's first convention keeps a strip's order.
    gl.raster_of(|state| state.flatshade_first = 1);
    let largest = u32::from(u16::MAX);
    let indices: Vec<u32> = (0..6).chain([largest]).chain(0..6).collect();
    let bytes: Vec<u8> = indices
        .iter()
        .flat_map(|i| (*i as u16).to_le_bytes())
        .collect();
    let held = gl.buffer(&bytes);
    for (given, mode, strip) in [
        ("lines", P::MESA_PRIM_LINE_STRIP, true),
        ("triangles", P::MESA_PRIM_TRIANGLE_STRIP, true),
        ("lines_adjacency", P::MESA_PRIM_LINE_STRIP_ADJACENCY, true),
        (
            "triangles_adjacency",
            P::MESA_PRIM_TRIANGLE_STRIP_ADJACENCY,
            true,
        ),
        ("lines", P::MESA_PRIM_LINES, false),
        ("triangles", P::MESA_PRIM_TRIANGLES, false),
        ("lines_adjacency", P::MESA_PRIM_LINES_ADJACENCY, false),
        (
            "triangles_adjacency",
            P::MESA_PRIM_TRIANGLES_ADJACENCY,
            false,
        ),
    ] {
        gl.program(&Sources {
            vertex: Some("#version 330\nvoid main() { gl_Position = vec4(0.0); }"),
            geometry: Some(&format!(
                "#version 330
layout({given}) in;
layout(points, max_vertices = 1) out;
void main() {{ gl_Position = vec4(0.1, 0.1, 0.0, 1.0); EmitVertex(); }}"
            )),
            fragment: Some(WHITE),
            ..Sources::default()
        });
        for (restart, rewritten) in [(Some(largest), !strip), (Some(3), true), (None, strip)] {
            let info = DrawInfo {
                index_size: 2,
                primitive_restart: restart.is_some(),
                restart_index: restart.unwrap_or(0),
                index: DrawInfoIndex {
                    resource: Some(&held),
                    user: None,
                },
                ..drawn(mode)
            };
            filled(gl, &target, [0; 4]);
            let before = gone(gl, SlowPath::RestartRewrite);
            gl.draw(&info, &[(0, indices.len() as u32, 0)]);
            let times = gone(gl, SlowPath::RestartRewrite) - before;
            assert_eq!(times, u64::from(rewritten), "{mode:?}, restart {restart:?}");
            let want = picture(["....", "....", "..#.", "...."], [255; 4]);
            assert_eq!(gl.texels(&target, 0, 0, 4), want, "{mode:?}, {restart:?}");
        }
    }
    gl.raster(false);
    gl.ok();
}

/// Geometry programs that take turns each draw what they make: one names a layer the fragment program is told, and one does not; one
/// passes one number on and one three; one reads a cube of integers and one a flat picture.
fn geometry_programs_that_take_turns_each_draw_their_own<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let layers = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, 3], 1, 0);
    gl.vertices(&[], &[]);
    let whole = PIPE_FORMAT_R8G8B8A8_UINT;
    let flat = gl.texture(PIPE_TEXTURE_2D, format, [1, 1, 1], 1, 0);
    gl.write(&flat, 0, [0, 0, 0, 1, 1, 1], &[70; 4], 4);
    let cube = gl.texture(PIPE_TEXTURE_CUBE, whole, [2, 2, 6], 1, 0);
    for face in 0..6 {
        gl.write(&cube, 0, [0, 0, face, 2, 2, 1], &[80 + face as u8; 16], 8);
    }
    let views = [
        view_of(gl, &flat, (PIPE_TEXTURE_2D, format), [0, 0], [0, 0], PLAIN),
        view_of(gl, &cube, (PIPE_TEXTURE_CUBE, whole), [0, 0], [0, 5], PLAIN),
    ];
    let nearest = sampler(gl, |_| {});
    // Each: what the program reads and how, what it gives beside that, the layer it names, and what the fragment program then tells.
    let of_flat = ("sampler2D", "textureLod(one, vec2(0.5), 0.0).x", 70u8);
    let of_cube = (
        "usamplerCube",
        "float(textureLod(one, vec3(0.1, 0.1, -1.0), 0.0).x) / 255.0",
        85,
    );
    let programs = [
        (of_flat, 1usize, None, [70, 0, 0, 255]),
        (of_cube, 3, Some(2u32), [85, 21, 2, 255]),
        (of_flat, 3, Some(1), [70, 21, 1, 255]),
        (of_cube, 1, None, [85, 0, 0, 255]),
        (of_flat, 1, None, [70, 0, 0, 255]),
    ];
    for turn in 0..2 {
        for (n, ((kind, read, _), values, layer, want)) in programs.into_iter().enumerate() {
            let each = |line: &dyn Fn(usize) -> String| (1..values).map(line).collect::<String>();
            let named = layer.map_or(String::new(), |n| format!("gl_Layer = {n}; "));
            let geometry = format!(
                "#version 430
layout(points) in;
layout(triangle_strip, max_vertices = 4) out;
uniform {kind} one;
layout(location = 0) flat out float v0;
{}void main() {{
    for (int i = 0; i < 4; i++) {{
        gl_Position = vec4(vec2(i & 1, i >> 1) * 2.0 - 1.0, 0.0, 1.0);
        {named}v0 = {read}; {}
        EmitVertex();
    }}
}}",
                each(&|k| format!("layout(location = {k}) flat out float v{k};\n")),
                each(&|k| format!("v{k} = float(gl_PrimitiveIDIn + {}) / 255.0; ", 10 * k)),
            );
            let more = if values == 3 { "v1 + v2 * 0.55" } else { "0.0" };
            let told = if layer.is_some() {
                "float(gl_Layer) / 255.0"
            } else {
                "0.0"
            };
            let fragment = format!(
                "#version 430
layout(location = 0) flat in float v0;
{}layout(location = 0) out vec4 colour;
void main() {{ colour = vec4(v0, {more}, {told}, 1.0); }}",
                each(&|k| format!("layout(location = {k}) flat in float v{k};\n")),
            );
            gl.program(&Sources {
                vertex: Some("#version 430\nvoid main() { gl_Position = vec4(0.0); }"),
                geometry: Some(&geometry),
                fragment: Some(&fragment),
                ..Sources::default()
            });
            let stage = S::MESA_SHADER_GEOMETRY;
            let view = &views[usize::from(kind != "sampler2D")];
            gl.context.bind_sampler_states(stage, 0, &[Some(&nearest)]);
            gl.context
                .set_sampler_views(stage, 0, 1, 0, Some(&[Some(view)]));
            into_layers(gl, &[&layers], [0, 2]);
            gl.context
                .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &[0; 4], 0.0, 0);
            gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 1, 0)]);
            for z in 0..3 {
                let want = if z == layer.unwrap_or(0) {
                    want
                } else {
                    [0; 4]
                };
                let what = format!("turn {turn}, program {n}, layer {z}");
                near(&gl.texels(&layers, 0, z, 4), &want.repeat(16), &what);
            }
        }
    }
    gl.context
        .set_sampler_views(S::MESA_SHADER_GEOMETRY, 0, 0, 1, None);
    gl.ok();
}
