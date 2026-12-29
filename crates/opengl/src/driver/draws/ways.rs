//! The ways a draw goes: the vertex program alone, a geometry program, tessellation, both, and points drawn as squares after each.
//! Each draws the same picture by every viewport, counts what it makes, and goes a way of the driver's own only where it must.

use super::contexts::beside;
use super::settings::near;
use super::streamed::{Streams, numbers, streaming};
use super::*;
use values::MesaPrim as P;
use wcontainers_gpu::slow::SlowPath;
use wcontainers_nir::mesa::StreamedOutput;

on_each_device! {
    ;
    points_as_squares_are_counted_and_streamed_of_vertex_programs_alone
    every_way_draws_the_same_cells
    a_staged_draw_converts_only_what_it_must;
    a_staged_draw_converts_only_what_it_must
}

/// The fragment program of every way: a cell's colour by its number and by the corner its flat values are taken from.
const CELL: &str = "#version 410
flat in int told;
flat in int cell;
layout(location = 0) out vec4 colour;
void main() { colour = vec4(20.0 * float(told + 1), 10.0 * float(cell), 5.0, 9.0) / 255.0; }";

/// The place of cell `cell` in clip space, `at` in pixels from its corner, at the depth that is its own.
fn place(cell: &str, at: &str) -> String {
    format!("vec4((vec2({cell} % 4, {cell} / 4) + {at}) / 2.0 - 1.0, float({cell}) / 16.0, 1.0)")
}

/// The programs of a way, its primitive, the vertices of a cell and the corner a cell's flat values are of, where it has several.
pub(super) struct Way {
    name: &'static str,
    pub(super) mode: P,
    vertices: u32,
    corners: bool,
    counted: bool,
    vertex: String,
    geometry: Option<String>,
    control: Option<String>,
    evaluation: Option<String>,
}

impl Way {
    pub(super) fn sources(&self) -> Sources<'_> {
        Sources {
            vertex: Some(&self.vertex),
            geometry: self.geometry.as_deref(),
            control: self.control.as_deref(),
            evaluation: self.evaluation.as_deref(),
            fragment: Some(CELL),
            ..Sources::default()
        }
    }
}

/// Every way to draw cells: of each the pixel at its corner, by a triangle that covers no other pixel's middle, or by a point of a
/// pixel and a half.
fn ways() -> Vec<Way> {
    let corner = "1.9 * vec2(corner == 1, corner == 2)";
    // Each of these gives the next stage the cell's corner, and its number.
    let first = format!(
        "#version 410
flat out int number;
void main() {{ number = gl_VertexID; gl_Position = {}; }}",
        place("gl_VertexID", "vec2(0.0)")
    );
    let from_corner = |base: &str, corner: &str| format!("{base} + vec4({corner} / 2.0, 0.0, 0.0)");
    let geometry = |taken: &str, count: u32, base: &str| {
        format!(
            "#version 410
layout({taken}) in;
layout(triangle_strip, max_vertices = 3) out;
flat in int number[];
flat out int told;
flat out int cell;
void main() {{
    for (int corner = 0; corner < {count}; corner++) {{
        gl_Position = {base};
        told = corner;
        cell = number[0];
        EmitVertex();
    }}
}}"
        )
    };
    let control = "#version 410
layout(vertices = 1) out;
flat in int number[];
patch out int from;
void main() {
    gl_out[gl_InvocationID].gl_Position = gl_in[gl_InvocationID].gl_Position;
    from = number[0];
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}";
    let evaluation = |domain: &str, outputs: &str, base: &str, last: &str| {
        format!(
            "#version 410
layout({domain}) in;
patch in int from;
{outputs}
void main() {{ gl_Position = {base}; {last} }}"
        )
    };
    let own = |vertex: String| Way {
        name: "",
        mode: P::MESA_PRIM_POINTS,
        vertices: 1,
        corners: false,
        counted: true,
        vertex,
        geometry: None,
        control: None,
        evaluation: None,
    };
    let passed = "flat out int told;\nflat out int cell;";
    let spread = from_corner("gl_in[0].gl_Position", "1.9 * gl_TessCoord.yz");
    // The second point of each patch lies outside.
    let middle = from_corner("gl_in[0].gl_Position", "vec2(0.5 + 90.0 * gl_TessCoord.x)");
    let point = "#version 410
layout(points) in;
layout(points, max_vertices = 1) out;
flat in int number[];
flat out int told;
flat out int cell;
void main() {
    gl_Position = gl_in[0].gl_Position + vec4(0.25, 0.25, 0.0, 0.0);
    gl_PointSize = 1.5;
    told = 2;
    cell = number[0];
    EmitVertex();
}";
    vec![
        Way {
            name: "by vertices",
            mode: P::MESA_PRIM_TRIANGLES,
            vertices: 3,
            corners: true,
            ..own(format!(
                "#version 410
{passed}
void main() {{
    int corner = gl_VertexID % 3;
    cell = gl_VertexID / 3;
    told = corner;
    gl_Position = {};
}}",
                place("cell", corner)
            ))
        },
        Way {
            name: "by a geometry program",
            corners: true,
            geometry: Some(geometry(
                "points",
                3,
                &from_corner("gl_in[0].gl_Position", corner),
            )),
            ..own(first.clone())
        },
        Way {
            name: "by a geometry program of triangles",
            mode: P::MESA_PRIM_TRIANGLES,
            vertices: 3,
            corners: true,
            geometry: Some(geometry("triangles", 3, "gl_in[corner].gl_Position")),
            ..own(format!(
                "#version 410
flat out int number;
void main() {{
    int corner = gl_VertexID % 3;
    number = gl_VertexID / 3;
    gl_Position = {};
}}",
                place("(gl_VertexID / 3)", corner)
            ))
        },
        Way {
            name: "by tessellation",
            mode: P::MESA_PRIM_PATCHES,
            control: Some(control.into()),
            evaluation: Some(evaluation(
                "triangles, equal_spacing, ccw",
                passed,
                &spread,
                "told = 2; cell = from;",
            )),
            ..own(first.clone())
        },
        Way {
            name: "by both",
            mode: P::MESA_PRIM_PATCHES,
            corners: true,
            geometry: Some(geometry("triangles", 3, "gl_in[corner].gl_Position")),
            control: Some(control.into()),
            evaluation: Some(evaluation(
                "triangles, equal_spacing, ccw",
                "flat out int number;",
                &spread,
                "number = from;",
            )),
            ..own(first.clone())
        },
        Way {
            name: "as points",
            ..own(format!(
                "#version 410
{passed}
void main() {{ told = 2; cell = gl_VertexID; gl_Position = {}; gl_PointSize = 1.5; }}",
                place("gl_VertexID", "vec2(0.5)")
            ))
        },
        Way {
            name: "as points of a geometry program",
            counted: false,
            geometry: Some(point.into()),
            ..own(first.clone())
        },
        Way {
            name: "as points of tessellation",
            mode: P::MESA_PRIM_PATCHES,
            counted: false,
            control: Some(control.into()),
            evaluation: Some(evaluation(
                "isolines, point_mode",
                passed,
                &middle,
                "told = 2; cell = from; gl_PointSize = 1.5;",
            )),
            ..own(first)
        },
    ]
}

/// Binds the way called `name`.
pub(super) fn bound<B: HostWindows>(gl: &Gl<B>, name: &str) -> Way {
    let way = ways().into_iter().find(|way| way.name == name);
    let way = way.expect("a way of that name");
    gl.program(&way.sources());
    gl.context.set_patch_vertices(1);
    way
}

/// Points drawn as squares are counted and streamed as points where a vertex program makes them; those of a program after it are
/// not told from their squares, and refused while either is asked for, drawn again once neither is. Where the rasterizer discards
/// them none is a square, and those of every program are counted and streamed.
fn points_as_squares_are_counted_and_streamed_of_vertex_programs_alone<B: HostWindows>(gl: &Gl<B>) {
    let guilty = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
    let generated = values::QueryType::PIPE_QUERY_PRIMITIVES_GENERATED;
    for (name, stage) in [
        ("as points", Streams::Vertex),
        ("as points of a geometry program", Streams::Geometry),
        ("as points of tessellation", Streams::Evaluation),
    ] {
        for (streams, discards) in [(false, false), (true, false), (false, true), (true, true)] {
            let told = discards || stage == Streams::Vertex;
            let own = beside(gl);
            let target = own.target();
            own.framebuffer(&[&target], None);
            let way = bound(&own, name);
            own.raster_of(|state| state.rasterizer_discard = discards.into());
            // A cell's number alone is told of it, or ten times as much: Mesa's linker has a program before the fragment program
            // multiply it where it can, and the fragment program hold the corner, which is one.
            let cell = StreamedOutput {
                buffer: 0,
                offset: 0,
                location: 0,
                position: false,
                first_component: 0,
                components: 1,
            };
            let buffer = own.buffer(&[7; 64]);
            if streams {
                streaming(&own, &way.sources(), stage, &[cell], [4, 0, 0, 0]);
                let into = own.context.create_stream_output_target(&buffer, 0, 64);
                let into = Arc::new(into.expect("a target"));
                own.context
                    .set_stream_output_targets(&[Some(&into)], &[0], P::MESA_PRIM_POINTS);
            }
            // A patch makes two points, the second outside the picture.
            let points = if stage == Streams::Evaluation { 4 } else { 2 };
            let info = drawn(way.mode);
            let draw = || own.draw(&info, &[(5, 2, 0)]);
            if streams {
                draw();
            } else {
                let made = own.counted(generated, draw);
                assert_eq!(made, if told { points } else { 0 }, "{name}");
            }
            let what = format!("{name}, streams {streams}, discards {discards}");
            let status = own.context.get_device_reset_status();
            assert_eq!(status == guilty, !told, "{what}");
            let cells = |draws: u8| {
                let mut want = [[0u8; 4]; 16];
                for cell in [5u8, 6] {
                    want[usize::from(cell)] = [60, 10 * cell, 5, 9].map(|v| v * draws.min(1));
                }
                want.concat()
            };
            let drawn = told && !discards;
            near(&own.texels(&target, 0, 0, 4), &cells(drawn.into()), &what);
            own.raster(false);
            if streams {
                own.context
                    .set_stream_output_targets(&[], &[], P::MESA_PRIM_POINTS);
                let untouched = 0x0707_0707;
                let all = numbers(&own, &buffer);
                let held: Vec<u32> = all[..points as usize + 1]
                    .iter()
                    .map(|v| match v.to_bits() {
                        whole @ (0..16 | 0x0707_0707) => whole,
                        _ => (v / 10.0) as u32,
                    })
                    .collect();
                let want = match (told, points) {
                    (false, _) => vec![untouched; points as usize + 1],
                    (_, 2) => vec![5, 6, untouched],
                    _ => vec![5, 5, 6, 6, untouched],
                };
                assert_eq!(held, want, "{what}");
            }
            draw();
            near(&own.texels(&target, 0, 0, 4), &cells(1), &what);
            own.context.destroy();
        }
    }
    gl.ok();
}

/// Two ranges of cells, drawn twice, are where the viewport puts them, upside down where it does, at the depths it gives them,
/// whichever way they are drawn; each is drawn once an instance, takes its flat values from the vertex the state names, and is
/// counted.
pub(super) fn every_way_draws_the_same_cells<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    let deep = gl.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_Z32_FLOAT,
        [SIDE, SIDE, 1],
        1,
        0,
    );
    gl.framebuffer(&[&target], Some(&deep));
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    gl.blend(0xf, true);
    gl.depth_stencil(Some(PIPE_FUNC_ALWAYS), None);
    let cells = [1u32, 2, 9, 10, 11];
    for way in ways() {
        let Way { name, vertices, .. } = way;
        gl.program(&way.sources());
        for (upside_down, halfz, scale, middle, first) in [
            (false, 0, 0.5f32, 0.5f32, 0),
            (true, 0, 0.5, 0.5, 1),
            (false, 1, 1.0, 0.0, 1),
            (true, 1, -1.0, 1.0, 0),
        ] {
            let half = SIDE as f32 / 2.0;
            gl.context.set_viewport_states(
                0,
                &[ViewportState {
                    scale: [half, if upside_down { -half } else { half }, scale],
                    translate: [half, half, middle],
                    swizzle_x: values::ViewportSwizzle(0),
                    swizzle_y: values::ViewportSwizzle(2),
                    swizzle_z: values::ViewportSwizzle(4),
                    swizzle_w: values::ViewportSwizzle(6),
                }],
            );
            gl.raster_of(|state| {
                (state.clip_halfz, state.flatshade_first) = (halfz, first);
                // Nothing culls a point.
                if name.starts_with("as points") {
                    state.cull_face = PIPE_FACE_FRONT_AND_BACK;
                }
            });
            let what = format!("{name}, upside down {upside_down}, {scale} from {middle}, {first}");
            let info = DrawInfo {
                instance_count: 2,
                ..drawn(way.mode)
            };
            // Without indices nothing is added to a vertex's number.
            let ranges = [(vertices, 2 * vertices, 7), (9 * vertices, 3 * vertices, 7)];
            let draw = || gl.draw(&info, &ranges);
            // Once uncounted, which leaves nothing a counted draw would take for its own.
            draw();
            super::settings::filled(gl, &target, [1; 4]);
            let far = 0.9f32.to_le_bytes().repeat(16);
            gl.write(&deep, 0, [0, 0, 0, SIDE, SIDE, 1], &far, 4 * SIDE);
            if way.counted {
                let made = gl.counted(values::QueryType::PIPE_QUERY_PRIMITIVES_GENERATED, draw);
                assert_eq!(made, 2 * cells.len() as u64, "{what}");
            } else {
                draw();
            }
            let told = if way.corners && first == 1 { 1u8 } else { 3 };
            let (mut colours, mut depths) = (vec![1u8; 64], [0.9f32; 16]);
            for cell in cells {
                let (x, y) = (cell % 4, cell / 4);
                let at = (x + 4 * if upside_down { 3 - y } else { y }) as usize;
                let texel = [20 * told, 10 * cell as u8, 5, 9].map(|v| 1 + 2 * v);
                colours[4 * at..][..4].copy_from_slice(&texel);
                depths[at] = middle + scale * cell as f32 / 16.0;
            }
            near(&gl.texels(&target, 0, 0, 4), &colours, &what);
            let got = gl.texels(&deep, 0, 0, 4);
            let got = got
                .as_chunks::<4>()
                .0
                .iter()
                .map(|d| f32::from_le_bytes(*d));
            let close = got.clone().zip(depths).all(|(g, w)| (g - w).abs() < 1e-5);
            assert!(
                close,
                "{what}: {:?}, not {depths:?}",
                got.collect::<Vec<_>>()
            );
            gl.ok();
        }
    }
}

/// Before a geometry program a draw's vertices and indices are taken as they are where its stages can take them so; each other is
/// made over in the way that is its own, its indices read back only where they are in a buffer. What is drawn is the same.
fn a_staged_draw_converts_only_what_it_must<B: HostWindows>(gl: &Gl<B>) {
    use SlowPath as R;
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some(
            "#version 330
void main() { gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0, 0.0, 1.0); }",
        ),
        geometry: Some(
            "#version 330
layout(triangles) in;
layout(triangle_strip, max_vertices = 3) out;
void main() {
    for (int i = 0; i < 3; i++) { gl_Position = gl_in[i].gl_Position; EmitVertex(); }
}",
        ),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    let routes = [
        R::FanConverted,
        R::ProvokingRewrite,
        R::RestartRewrite,
        R::IndexWidened,
        R::ReadBackWait,
        // Nothing counts or streams.
        R::StreamOutAsCompute,
    ];
    let (list, strip, fan) = (
        P::MESA_PRIM_TRIANGLES,
        P::MESA_PRIM_TRIANGLE_STRIP,
        P::MESA_PRIM_TRIANGLE_FAN,
    );
    let (six, four, round) = (
        &[0u32, 1, 2, 2, 1, 3][..],
        &[0u32, 1, 2, 3][..],
        &[0u32, 1, 3, 2][..],
    );
    // A primitive; its indices, their bytes, whether they are in memory and where they restart; whether flat values are the first
    // vertex's; and what is converted.
    for (mode, indices, size, user, restart, first, want) in [
        (list, None, 0, false, None, false, vec![]),
        (strip, None, 0, false, None, true, vec![]),
        (
            strip,
            None,
            0,
            false,
            None,
            false,
            vec![R::ProvokingRewrite],
        ),
        (list, Some(six), 2, false, None, false, vec![]),
        (list, Some(six), 4, true, None, false, vec![]),
        (
            list,
            Some(six),
            4,
            false,
            Some(9),
            false,
            vec![R::RestartRewrite, R::ReadBackWait],
        ),
        (
            list,
            Some(six),
            1,
            false,
            None,
            false,
            vec![R::IndexWidened, R::ReadBackWait],
        ),
        (list, Some(six), 1, true, None, false, vec![R::IndexWidened]),
        (strip, Some(four), 2, false, Some(65535), true, vec![]),
        (
            strip,
            Some(four),
            2,
            false,
            None,
            true,
            vec![R::RestartRewrite, R::ReadBackWait],
        ),
        (
            strip,
            Some(four),
            2,
            false,
            Some(9),
            true,
            vec![R::RestartRewrite, R::ReadBackWait],
        ),
        (
            strip,
            Some(four),
            4,
            false,
            Some(u32::MAX),
            false,
            vec![R::ProvokingRewrite, R::ReadBackWait],
        ),
        (
            fan,
            Some(round),
            2,
            false,
            None,
            true,
            vec![R::FanConverted, R::ReadBackWait],
        ),
        (fan, Some(round), 2, true, None, true, vec![R::FanConverted]),
        // Several at once, each told.
        (
            fan,
            Some(round),
            1,
            false,
            None,
            true,
            vec![R::FanConverted, R::IndexWidened, R::ReadBackWait],
        ),
        (
            strip,
            Some(four),
            1,
            true,
            Some(9),
            false,
            vec![R::ProvokingRewrite, R::RestartRewrite, R::IndexWidened],
        ),
    ] {
        gl.raster_of(|state| state.flatshade_first = first.into());
        let given = indices.unwrap_or(four);
        let count = if indices.is_none() && mode == list {
            3
        } else {
            given.len() as u32
        };
        let bytes: Vec<u8> = given
            .iter()
            .flat_map(|i| i.to_le_bytes().into_iter().take(size.into()))
            .collect();
        let held = gl.buffer(&[bytes.as_slice(), &[0; 4]].concat());
        let info = DrawInfo {
            index_size: size,
            primitive_restart: restart.is_some(),
            restart_index: restart.unwrap_or(0),
            has_user_indices: user,
            index: DrawInfoIndex {
                resource: (size != 0 && !user).then_some(&held),
                user: (size != 0 && user).then_some(&bytes),
            },
            ..drawn(mode)
        };
        super::settings::filled(gl, &target, [0; 4]);
        let counts = || gl.driver.shared.backend().slow_paths().counts;
        let before = counts();
        gl.draw(&info, &[(0, count, if size == 0 { 7 } else { 0 })]);
        let after = counts();
        let more = |route: &SlowPath| after[*route as usize] > before[*route as usize];
        let taken: Vec<_> = routes.into_iter().filter(more).collect();
        let what = format!("{mode:?} of {size} bytes, in memory {user}, {restart:?}, {first}");
        assert_eq!(taken, want, "{what}");
        let got = gl.texels(&target, 0, 0, 4);
        if count == 3 {
            // A triangle covers half the square, and no pixel past its long side.
            assert_eq!((got[0], got[63]), (255, 0), "{what}");
        } else {
            assert_eq!(got, [255; 64], "{what}");
        }
        gl.ok();
    }
}
