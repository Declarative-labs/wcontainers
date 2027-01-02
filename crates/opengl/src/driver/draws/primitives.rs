//! The stages between the vertices and the picture: what a geometry program is given of each primitive however it is called,
//! the layers it draws into, the buffers a stage holds, and what a program reads of its own target.

use super::*;
use values::MesaPrim as P;

on_each_device! {
    ;
    rewritten_indices_are_made_a_buffer_only_for_more
    a_geometry_program_is_given_each_primitives_vertices
    a_geometry_program_draws_into_the_layers_it_names
    storage_buffers_are_held_by_their_slots
    a_program_reads_what_its_target_holds
}

/// Indices the host rewrites for the stage helper go into a buffer of its own, made anew only for more than it holds: a draw of as
/// many as the last, or of fewer, asks the device for as much.
fn rewritten_indices_are_made_a_buffer_only_for_more<B: Counted>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some("#version 330\nvoid main() { gl_Position = vec4(0.0); }"),
        geometry: Some(
            "#version 330
layout(triangles) in;
layout(points, max_vertices = 1) out;
void main() { gl_Position = vec4(0.0); EmitVertex(); }",
        ),
        fragment: Some(super::WHITE),
        ..Sources::default()
    });
    let asked = |count: u32| {
        let given = 1 << 20;
        gl.driver.shared.backend().refuse_after(Some(given));
        gl.draw(&drawn(P::MESA_PRIM_TRIANGLE_FAN), &[(0, count, 0)]);
        let unused = gl.driver.shared.backend().refuse_after(None);
        given - unused.expect("a count")
    };
    // A fan of eight vertices makes the buffer of its eighteen indices; then as many, and twelve.
    asked(8);
    let (as_many, fewer) = (asked(8), asked(6));
    assert_eq!(
        as_many, fewer,
        "asked for as many indices as the buffer holds, and for fewer"
    );
    gl.ok();
}

/// The vertices of each primitive `mode` makes of `n`, by their places, in the order a geometry program is given them
/// (OpenGL 4.6, 10.1, and its table 10.2 for a strip of triangles with adjacency).
pub(super) fn decomposed(mode: P, n: usize) -> Vec<Vec<usize>> {
    let lists = |of: usize| {
        (0..n / of)
            .map(|i| (of * i..of * (i + 1)).collect())
            .collect()
    };
    match mode {
        P::MESA_PRIM_POINTS => lists(1),
        P::MESA_PRIM_LINES => lists(2),
        P::MESA_PRIM_LINE_STRIP => (0..n - 1).map(|i| vec![i, i + 1]).collect(),
        P::MESA_PRIM_LINE_LOOP => (0..n).map(|i| vec![i, (i + 1) % n]).collect(),
        P::MESA_PRIM_TRIANGLES => lists(3),
        P::MESA_PRIM_TRIANGLE_STRIP => (0..n - 2)
            .map(|i| match i % 2 {
                0 => vec![i, i + 1, i + 2],
                _ => vec![i + 1, i, i + 2],
            })
            .collect(),
        P::MESA_PRIM_TRIANGLE_FAN => (0..n - 2).map(|i| vec![0, i + 1, i + 2]).collect(),
        P::MESA_PRIM_LINES_ADJACENCY => lists(4),
        P::MESA_PRIM_LINE_STRIP_ADJACENCY => (0..n - 3).map(|i| (i..i + 4).collect()).collect(),
        P::MESA_PRIM_TRIANGLES_ADJACENCY => lists(6),
        _ => {
            // Triangle i of `last`, numbered from one, and its vertices too, as the table does.
            let last = (n - 4) / 2;
            let triangle = |i: usize| {
                let first = if i == 1 { 2 } else { 2 * i - 3 };
                let end = if i == last { 2 * i + 4 } else { 2 * i + 5 };
                match i % 2 {
                    1 => [2 * i - 1, first, 2 * i + 1, end, 2 * i + 3, 2 * i + 2],
                    _ => [2 * i + 1, first, 2 * i - 1, 2 * i + 2, 2 * i + 3, end],
                }
            };
            (1..=last)
                .map(|i| triangle(i).map(|v| v - 1).to_vec())
                .collect()
        }
    }
}

/// Every primitive of OpenGL reaches a geometry program with its own vertices, in their order, and its own number, called by
/// vertices from the first named, by indices of each width in a buffer or in the program's memory with a base, and cut in two
/// at the index the call names, the largest or another; the second of two instances starts its numbers again.
pub(super) fn a_geometry_program_is_given_each_primitives_vertices<B: HostWindows>(gl: &Gl<B>) {
    let targets = [gl.target(), gl.target()];
    gl.framebuffer(&[&targets[0], &targets[1]], None);
    gl.vertices(&[], &[]);
    let kinds: [(&str, usize, &[P]); 5] = [
        ("points", 1, &[P::MESA_PRIM_POINTS]),
        (
            "lines",
            2,
            &[
                P::MESA_PRIM_LINES,
                P::MESA_PRIM_LINE_STRIP,
                P::MESA_PRIM_LINE_LOOP,
            ],
        ),
        (
            "triangles",
            3,
            &[
                P::MESA_PRIM_TRIANGLES,
                P::MESA_PRIM_TRIANGLE_STRIP,
                P::MESA_PRIM_TRIANGLE_FAN,
            ],
        ),
        (
            "lines_adjacency",
            4,
            &[
                P::MESA_PRIM_LINES_ADJACENCY,
                P::MESA_PRIM_LINE_STRIP_ADJACENCY,
            ],
        ),
        (
            "triangles_adjacency",
            6,
            &[
                P::MESA_PRIM_TRIANGLES_ADJACENCY,
                P::MESA_PRIM_TRIANGLE_STRIP_ADJACENCY,
            ],
        ),
    ];
    for (given, corners, modes) in kinds {
        // A point a primitive, at the pixel of its number, eight on for the second instance; its vertices' numbers, from one,
        // four in each target.
        let geometry = format!(
            "#version 330
layout({given}) in;
layout(points, max_vertices = 1) out;
flat in ivec2 number[];
flat out vec4 one;
flat out vec4 two;
out vec4 whole;
void main() {{
    int n = gl_PrimitiveIDIn + 8 * number[0].y;
    gl_Position = vec4((float(n % 4) + 0.5) / 2.0 - 1.0, (float(n / 4) + 0.5) / 2.0 - 1.0, 0.0, 1.0);
    float v[8] = float[8](0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for (int i = 0; i < {corners}; i++) v[i] = float(number[i].x) / 255.0;
    one = vec4(v[0], v[1], v[2], v[3]);
    two = vec4(v[4], v[5], v[6], v[7]);
    whole = vec4(1.0);
    EmitVertex();
}}"
        );
        gl.program(&Sources {
            vertex: Some(
                "#version 330
flat out ivec2 number;
void main() { number = ivec2(gl_VertexID + 1, gl_InstanceID); gl_Position = vec4(0.0); }",
            ),
            geometry: Some(&geometry),
            fragment: Some(
                "#version 330
flat in vec4 one;
flat in vec4 two;
in vec4 whole;
layout(location = 0) out vec4 a;
layout(location = 1) out vec4 b;
void main() { a = one; b = two * whole; }",
            ),
            ..Sources::default()
        });
        let check = |what: &str, primitives: &[Vec<u32>], instances: usize| {
            let mut want = [[[0u8; 4]; 16]; 2];
            for instance in 0..instances {
                for (n, vertices) in primitives.iter().enumerate() {
                    for (at, v) in vertices.iter().enumerate() {
                        want[at / 4][n + 8 * instance][at % 4] = *v as u8 + 1;
                    }
                }
            }
            for (target, want) in targets.iter().zip(want) {
                assert_eq!(gl.texels(target, 0, 0, 4), want.concat(), "{what}");
                gl.write(target, 0, [0, 0, 0, SIDE, SIDE, 1], &[0; 64], 4 * SIDE);
            }
        };
        for &mode in modes {
            // One vertex more than whole primitives of a list take, and fewer than eight primitives.
            let n = match mode {
                P::MESA_PRIM_POINTS => 5,
                P::MESA_PRIM_TRIANGLES_ADJACENCY => 13,
                P::MESA_PRIM_TRIANGLE_STRIP_ADJACENCY => 11,
                P::MESA_PRIM_LINES_ADJACENCY => 9,
                _ => 7,
            };
            let made = |vertices: &[u32]| -> Vec<Vec<u32>> {
                let places = decomposed(mode, vertices.len());
                places
                    .iter()
                    .map(|p| p.iter().map(|&at| vertices[at]).collect())
                    .collect()
            };
            let from: Vec<u32> = (3..3 + n).collect();
            let twice = DrawInfo {
                instance_count: 2,
                ..drawn(mode)
            };
            gl.draw(&twice, &[(3, n, 0)]);
            check(&format!("{mode:?} by vertices"), &made(&from), 2);
            // Indices that name each vertex elsewhere than it stands.
            let named: Vec<u32> = (0..n).map(|k| (5 * k + 2) % 17).collect();
            let few = &named[..n as usize - usize::from(n > 5)];
            for size in [1u16, 2, 4] {
                let largest = u32::MAX >> (32 - 8 * u32::from(size));
                let whole = [&[99, 99][..], &named].concat();
                let cut = |at: u32| [&[99, 99], few, &[at], few].concat();
                for (indices, restart) in [
                    (whole.clone(), None),
                    (cut(largest), Some(largest)),
                    (cut(33), Some(33)),
                ] {
                    let bytes: Vec<u8> = indices
                        .iter()
                        .flat_map(|i| i.to_le_bytes().into_iter().take(size.into()))
                        .collect();
                    let held = gl.buffer(&bytes);
                    let mut primitives: Vec<Vec<u32>> = Vec::new();
                    for part in indices[2..].split(|i| Some(*i) == restart) {
                        let moved: Vec<u32> = part.iter().map(|i| i + 7).collect();
                        primitives.extend(made(&moved));
                    }
                    // Both halves' primitives fit where the first instance's lie.
                    let primitives = &primitives[..primitives.len().min(16)];
                    for user in [false, true] {
                        let info = DrawInfo {
                            index_size: size,
                            primitive_restart: restart.is_some(),
                            restart_index: restart.unwrap_or(0),
                            has_user_indices: user,
                            index: DrawInfoIndex {
                                resource: (!user).then_some(&held),
                                user: user.then_some(&bytes),
                            },
                            ..drawn(mode)
                        };
                        gl.draw(&info, &[(2, indices.len() as u32 - 2, 7)]);
                        let what = format!("{mode:?}, {size} bytes, memory {user}, {restart:?}");
                        check(&what, primitives, 1);
                    }
                }
            }
        }
    }
    gl.ok();
}

/// Draws into `texture`'s layers from `first` to `last`, and `depth`'s, from now on.
pub(super) fn layers_of<B: HostWindows>(
    gl: &Gl<B>,
    texture: &Held<B>,
    depth: Option<&Held<B>>,
    [first_layer, last_layer]: [u16; 2],
) {
    let surface = |texture: Option<&'_ Held<B>>| Surface {
        reference: Reference { count: 0 },
        format: texture.map_or(values::Format(0), |t| t.template.format),
        nr_samples: 0,
        first_layer: first_layer.into(),
        last_layer: last_layer.into(),
        level: 0,
        texture: None,
    };
    let mut cbufs: [Surface<'_, Resource<B>>; 8] = std::array::from_fn(|_| surface(None));
    cbufs[0] = Surface {
        texture: Some(texture),
        ..surface(Some(texture))
    };
    let zsbuf = Surface {
        texture: depth,
        ..surface(depth)
    };
    gl.context.set_framebuffer_state(&FramebufferState {
        width: SIDE,
        height: SIDE,
        layers: last_layer - first_layer + 1,
        samples: 0,
        nr_cbufs: 1,
        pls_enabled: false,
        downscale_cbufs: false,
        _pad: 0,
        viewmask: 0,
        cbufs,
        zsbuf,
        resolve: None,
    });
}

/// A geometry program's primitives go to the layers it names of the framebuffer's, counted from the first attached: each of
/// two runs of two points goes to a layer of its own, through that layer's depth; the layers
/// beside them get nothing, and where one layer alone is attached it takes them all.
fn a_geometry_program_draws_into_the_layers_it_names<B: HostWindows>(gl: &Gl<B>) {
    let array = |format| gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, 6], 1, 0);
    let picture_of = array(PIPE_FORMAT_R8G8B8A8_UNORM);
    let depth = array(PIPE_FORMAT_Z32_FLOAT);
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some(
            "#version 330
flat out int number;
void main() { number = gl_VertexID; gl_Position = vec4(0.0); }",
        ),
        // Point p's run i covers the column p of layer p + 2 i, coloured by both.
        geometry: Some(
            "#version 400
layout(points, invocations = 2) in;
layout(triangle_strip, max_vertices = 4) out;
flat in int number[];
flat out vec4 told;
void main() {
    int layer = number[0] + 2 * gl_InvocationID;
    float left = float(number[0]) / 2.0 - 1.0;
    for (int i = 0; i < 4; i++) {
        gl_Position = vec4(left + 0.5 * float(i & 1), 2.0 * float(i >> 1) - 1.0, 0.0, 1.0);
        gl_Layer = layer;
        told = vec4(float(layer + 1), float(gl_InvocationID + 1), 7.0, 255.0) / 255.0;
        EmitVertex();
    }
}",
        ),
        fragment: Some(
            "#version 330
flat in vec4 told;
layout(location = 0) out vec4 colour;
void main() { colour = told; }",
        ),
        ..Sources::default()
    });
    let points = drawn(P::MESA_PRIM_POINTS);
    let column = |at: u32, texel: [u8; 4]| -> Vec<u8> {
        let row = (0..SIDE).map(|x| if x == at { texel } else { [9; 4] });
        row.collect::<Vec<_>>().concat().repeat(SIDE as usize)
    };
    for tested in [false, true] {
        for layer in 0..6 {
            let whole = [0, 0, layer, SIDE, SIDE, 1];
            gl.write(&picture_of, 0, whole, &[9; 64], 4 * SIDE);
            // Of the depths, layer 2's alone lets nothing pass.
            let far = if layer == 2 { 0.1f32 } else { 0.9 };
            gl.write(&depth, 0, whole, &far.to_le_bytes().repeat(16), 4 * SIDE);
        }
        gl.depth_stencil(tested.then_some(PIPE_FUNC_LESS), None);
        layers_of(gl, &picture_of, tested.then_some(&depth), [1, 4]);
        gl.draw(&points, &[(0, 2, 0)]);
        for layer in [0, 5] {
            assert_eq!(gl.texels(&picture_of, 0, layer, 4), [9; 64], "{layer}");
        }
        for (layer, at, texel) in [
            (1, 0, [1, 1, 7, 255]),
            (2, 1, if tested { [9; 4] } else { [2, 1, 7, 255] }),
            (3, 0, [3, 2, 7, 255]),
            (4, 1, [4, 2, 7, 255]),
        ] {
            let got = gl.texels(&picture_of, 0, layer, 4);
            assert_eq!(got, column(at, texel), "{layer}, tested {tested}");
        }
    }
    gl.depth_stencil(None, None);
    // Of one layer alone every point is drawn there, whatever layer it names.
    layers_of(gl, &picture_of, None, [0, 0]);
    gl.draw(&points, &[(0, 2, 0)]);
    let row = [[3, 2, 7, 255], [4, 2, 7, 255], [9; 4], [9; 4]].concat();
    assert_eq!(gl.texels(&picture_of, 0, 0, 4), row.repeat(4), "one layer");
    gl.ok();
}

/// The slots of a stage's storage buffers hold the ranges a call gives them, from the call's
/// first slot on; those past what it gives, or all of a call that gives none, are emptied, the others kept.
fn storage_buffers_are_held_by_their_slots<B: HostWindows>(gl: &Gl<B>) {
    let buffers = [(); 3].map(|()| gl.buffer(&[0; 64]));
    let range = |of: usize, buffer_offset, buffer_size| ShaderBuffer {
        buffer: Some(&buffers[of]),
        buffer_offset,
        buffer_size,
    };
    let of = |stage: values::MesaShaderStage| -> Vec<(usize, usize, u32, u32)> {
        let stage = super::super::stage(stage).expect("a stage");
        let set = gl.context.set.borrow();
        let slots = set.bound.buffers[stage as usize].iter().enumerate();
        slots
            .filter_map(|(at, slot)| {
                let slot = slot.as_ref()?;
                let which = buffers.iter().position(|b| Arc::ptr_eq(b, &slot.resource));
                let which = which.expect("one of the three");
                Some((at, which, slot.offset, slot.size))
            })
            .collect()
    };
    let (vertex, fragment) = (
        values::MesaShaderStage::MESA_SHADER_VERTEX,
        values::MesaShaderStage::MESA_SHADER_FRAGMENT,
    );
    let set = |stage, start, count, given: Option<&[ShaderBuffer<'_, Resource<B>>]>| {
        gl.context.set_shader_buffers(stage, start, count, given, 0);
    };
    let three = [range(0, 0, 64), range(1, 16, 32), range(2, 4, 8)];
    set(fragment, 2, 3, Some(&three));
    let held = [(2, 0, 0, 64), (3, 1, 16, 32), (4, 2, 4, 8)];
    assert_eq!(of(fragment), held);
    assert_eq!(of(vertex), []);
    // Two slots given one buffer: the second is emptied.
    set(fragment, 3, 2, Some(&three[..1]));
    assert_eq!(of(fragment), [held[0], (3, 0, 0, 64)]);
    // The slots of a call and those it empties after them, of images and of views.
    let texture = gl.target();
    let format = texture.template.format.0;
    let image = |_| super::seen::image(&texture, format, (0, 0), [0, 0]);
    let view = super::stages::view_of(
        gl,
        &texture,
        (PIPE_TEXTURE_2D, format),
        [0, 0],
        [0, 0],
        super::stages::PLAIN,
    );
    let images = || {
        let set = gl.context.set.borrow();
        let slots = set.bound.images[Stage::Fragment as usize].iter();
        slots.take(8).map(Option::is_some).collect::<Vec<_>>()
    };
    let views = || {
        let set = gl.context.set.borrow();
        let slots = set.views[Stage::Fragment as usize].iter();
        slots.take(8).map(Option::is_some).collect::<Vec<_>>()
    };
    let four = [Some(&view); 4];
    gl.context
        .set_shader_images(fragment, 1, 4, 0, Some(&[0; 4].map(image)));
    gl.context.set_sampler_views(fragment, 1, 4, 0, Some(&four));
    for held in [images(), views()] {
        assert_eq!(held, [false, true, true, true, true, false, false, false]);
    }
    gl.context
        .set_shader_images(fragment, 1, 1, 2, Some(&[image(0)]));
    gl.context
        .set_sampler_views(fragment, 1, 1, 2, Some(&four[..1]));
    for held in [images(), views()] {
        assert_eq!(held, [false, true, false, false, true, false, false, false]);
    }
    gl.context.set_shader_images(fragment, 0, 0, 5, None);
    gl.context.set_sampler_views(fragment, 0, 0, 5, None);
    assert_eq!([images(), views()].concat(), [false; 16]);
    set(vertex, 0, 1, Some(&three[1..2]));
    set(fragment, 2, 1, None);
    assert_eq!(of(fragment), [(3, 0, 0, 64)]);
    assert_eq!(of(vertex), [(0, 1, 16, 32)]);
    gl.ok();
}

/// A program that fetches its target is given what each of its pixels holds before the draw, in its own format, after what an
/// earlier draw left there, of the level and the layer drawn into; a target of integers, which the compiler reads as floats, is
/// refused and keeps what it holds, and so does the device.
fn a_program_reads_what_its_target_holds<B: HostWindows>(gl: &Gl<B>) {
    let places = gl.buffer(&corners());
    gl.vertices(&[(&places, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
    let floats_of = |v: &[u8]| -> Vec<u8> {
        let numbers = v.iter().map(|b| f32::from(*b));
        numbers.flat_map(f32::to_le_bytes).collect()
    };
    for (format, texel, kind, taken) in [
        (PIPE_FORMAT_R8G8B8A8_UNORM, 4, "vec4", true),
        (PIPE_FORMAT_R32G32B32A32_FLOAT, 16, "vec4", true),
        (PIPE_FORMAT_R8G8B8A8_UINT, 4, "uvec4", false),
    ] {
        let beside = gl.target();
        // Level 1 of layer 2 of three is drawn into; every part has bytes of its own.
        let target = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [2 * SIDE, 2 * SIDE, 3], 2, 0);
        let given = |level: u32, layer: u32| -> Vec<u8> {
            let side = (2 * SIDE) >> level;
            let first = 50 * level + 20 * layer;
            let bytes = (0..4 * side * side).map(|n| (first + 2 * n % 128) as u8);
            let bytes: Vec<u8> = bytes.collect();
            if texel == 4 { bytes } else { floats_of(&bytes) }
        };
        let each = || (0..2).flat_map(|level| (0..3).map(move |layer| (level, layer)));
        for (level, layer) in each() {
            let side = (2 * SIDE) >> level;
            let area = [0, 0, layer, side, side, 1];
            gl.write(&target, level, area, &given(level, layer), texel * side);
        }
        let surface = |texture| Surface {
            reference: Reference { count: 0 },
            format: values::Format(if texture { format } else { 0 }),
            nr_samples: 0,
            first_layer: 2,
            last_layer: 2,
            level: 1,
            texture: texture.then_some(&target),
        };
        gl.context.set_framebuffer_state(&FramebufferState {
            width: SIDE,
            height: SIDE,
            layers: 0,
            samples: 0,
            nr_cbufs: 2,
            pls_enabled: false,
            downscale_cbufs: false,
            _pad: 0,
            viewmask: 0,
            cbufs: std::array::from_fn(|i| match i {
                0 => surface(true),
                1 => Surface {
                    texture: Some(&beside),
                    format: beside.template.format,
                    first_layer: 0,
                    last_layer: 0,
                    level: 0,
                    ..surface(false)
                },
                _ => surface(false),
            }),
            zsbuf: surface(false),
            resolve: None,
        });
        // Another target beside the one that is read, which holds something else.
        let turned = format!(
            "#version 330
#extension GL_EXT_shader_framebuffer_fetch_non_coherent : require
layout(noncoherent, location = 0) inout {kind} colour;
layout(location = 1) out vec4 other;
void main() {{ colour = colour.yxwz; other = vec4(1.0); }}"
        );
        gl.program(&Sources {
            vertex: Some(PLACED),
            fragment: Some(&turned),
            ..Sources::default()
        });
        let v = |x: u32, y: u32| x + 5 * y;
        // The left half once, the lower half once: the corner of both twice.
        for corner in [
            [v(0, 0), v(2, 0), v(0, 4), v(2, 4)],
            [v(0, 0), v(4, 0), v(0, 2), v(4, 2)],
        ] {
            let bytes: Vec<u8> = corner.iter().flat_map(|i| i.to_le_bytes()).collect();
            let info = DrawInfo {
                index_size: 4,
                has_user_indices: true,
                index: DrawInfoIndex {
                    resource: None,
                    user: Some(&bytes),
                },
                ..drawn(P::MESA_PRIM_TRIANGLE_STRIP)
            };
            gl.draw(&info, &[(0, 4, 0)]);
            gl.context.texture_barrier(0);
        }
        let channel = texel as usize / 4;
        for (level, layer) in each() {
            let given = given(level, layer);
            let want = match (taken, level, layer) {
                (true, 1, 2) => (0..16)
                    .flat_map(|n| {
                        let once = (n % 4 < 2) != (n / 4 < 2);
                        let of = if once { [1, 0, 3, 2] } else { [0, 1, 2, 3] };
                        of.map(|c| 4 * n + c)
                    })
                    .flat_map(|c| given[c * channel..(c + 1) * channel].to_vec())
                    .collect(),
                _ => given,
            };
            let got = gl.texels(&target, level, layer, texel);
            assert_eq!(got, want, "{format}, level {level}, layer {layer}");
        }
        let status = gl.driver.shared.backend().status();
        assert_eq!(status, DeviceStatus::Ok, "{format}");
    }
}
