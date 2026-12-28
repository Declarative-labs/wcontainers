//! What each stage of the pipeline takes and gives, on WebGPU, which runs the stage helper's programs: vertex formats, points
//! and lines, tessellated patches, streamed outputs, queries, views of every kind of texture, images and samples.

use super::settings::{filled, near, over, square};
use super::*;

on_each_device! {
    ;
    a_vertex_format_gives_its_values_wherever_it_lies
    a_point_covers_its_size_and_a_line_its_pixels
    a_point_size_goes_on_to_the_stage_that_reads_it
    a_patch_is_tessellated_by_its_levels
    queries_answer_for_what_ran_while_they_did
    a_view_reads_its_own_part_of_each_kind_of_texture
    an_image_is_read_and_written_in_its_format
    samples_are_drawn_and_resolved
}

const TRIANGLES: values::MesaPrim = values::MesaPrim::MESA_PRIM_TRIANGLES;

/// Every attribute's bytes are read as its format says, by a stride and from an offset WebGPU takes and by ones it does not,
/// once a vertex and once every second instance.
fn a_vertex_format_gives_its_values_wherever_it_lies<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let ten =
        |r: u32, g: u32, b: u32, a: u32| (r | g << 10 | b << 20 | a << 30).to_le_bytes().to_vec();
    let shorts = |v: &[i16]| v.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>();
    // The format, the bytes of one, and its values.
    let cases: Vec<(u32, Vec<u8>, [f32; 4])> = vec![
        (
            PIPE_FORMAT_R8G8B8A8_UNORM,
            vec![51, 102, 153, 204],
            [0.2, 0.4, 0.6, 0.8],
        ),
        (
            PIPE_FORMAT_B8G8R8A8_UNORM,
            vec![51, 102, 153, 204],
            [0.6, 0.4, 0.2, 0.8],
        ),
        (
            PIPE_FORMAT_R8G8B8_UNORM,
            vec![51, 102, 153],
            [0.2, 0.4, 0.6, 1.0],
        ),
        (PIPE_FORMAT_R8G8_UNORM, vec![51, 102], [0.2, 0.4, 0.0, 1.0]),
        (PIPE_FORMAT_R8_UNORM, vec![51], [0.2, 0.0, 0.0, 1.0]),
        (
            PIPE_FORMAT_R8G8B8A8_SNORM,
            vec![127, 0, 0x81, 0x80],
            [1.0, 0.0, -1.0, -1.0],
        ),
        (
            PIPE_FORMAT_R16G16_UNORM,
            shorts(&[0x3333, -1]),
            [0.2, 1.0, 0.0, 1.0],
        ),
        (
            PIPE_FORMAT_R16G16B16_SNORM,
            shorts(&[32767, 0, -32767]),
            [1.0, 0.0, -1.0, 1.0],
        ),
        (
            PIPE_FORMAT_R16G16B16A16_SNORM,
            shorts(&[0, 32767, 0, -32767]),
            [0.0, 1.0, 0.0, -1.0],
        ),
        (
            PIPE_FORMAT_R32_FLOAT,
            floats(&[0.25]),
            [0.25, 0.0, 0.0, 1.0],
        ),
        (
            PIPE_FORMAT_R32G32B32_FLOAT,
            floats(&[0.25, 0.5, -0.75]),
            [0.25, 0.5, -0.75, 1.0],
        ),
        (
            PIPE_FORMAT_R32G32B32A32_FLOAT,
            floats(&[0.25, 0.5, -0.75, 0.0]),
            [0.25, 0.5, -0.75, 0.0],
        ),
        (
            PIPE_FORMAT_R10G10B10A2_UNORM,
            ten(1023, 0, 341, 2),
            [1.0, 0.0, 0.333_33, 0.666_67],
        ),
        (
            PIPE_FORMAT_B10G10R10A2_UNORM,
            ten(1023, 0, 341, 1),
            [0.333_33, 0.0, 1.0, 0.333_33],
        ),
        (
            PIPE_FORMAT_R10G10B10A2_SNORM,
            ten(511, 0x200, 0, 3),
            [1.0, -1.0, 0.0, -1.0],
        ),
        (
            PIPE_FORMAT_B10G10R10A2_SNORM,
            ten(511, 0, 0x201, 1),
            [-1.0, 0.0, 1.0, 1.0],
        ),
        (
            PIPE_FORMAT_R10G10B10A2_USCALED,
            ten(1, 0, 1, 1),
            [1.0, 0.0, 1.0, 1.0],
        ),
        (
            PIPE_FORMAT_R10G10B10A2_SSCALED,
            ten(1, 1023, 0, 3),
            [1.0, -1.0, 0.0, -1.0],
        ),
    ];
    let buffer_of = values::TextureTarget(PIPE_BUFFER);
    let mut seen = 0;
    for (format, bytes, value) in cases {
        let of = values::Format(format);
        if !gl
            .driver
            .is_format_supported(of, buffer_of, 0, 0, PIPE_BIND_VERTEX_BUFFER)
        {
            continue;
        }
        seen += 1;
        let size = bytes.len() as u32;
        let aligned = size.next_multiple_of(4);
        for (lead, stride, divisor) in [
            (0, aligned, 0),
            (4, aligned + 4, 0),
            (1, size, 0),
            (3, size + 1, 0),
            (0, aligned, 2),
            (1, size, 2),
        ] {
            // Element 0 is another value where instances 2 and 3 are to read element 1.
            let mut held = vec![0x11; lead as usize];
            for n in 0..4 {
                let at = held.len();
                match divisor != 0 && n == 0 {
                    true => held.resize(at + bytes.len(), 0),
                    false => held.extend(&bytes),
                }
                held.resize(at + stride as usize, 0x11);
            }
            held.resize(held.len().next_multiple_of(4), 0x11);
            let held = gl.buffer(&held);
            gl.program(&Sources {
                vertex: Some(
                    "#version 330
layout(location = 0) in vec4 value;
out vec4 c;
void main() {
    vec2 at = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    gl_Position = vec4(at, 0.0, 1.0);
    c = value * 0.5 + 0.5;
}",
                ),
                fragment: Some(
                    "#version 330
in vec4 c;
layout(location = 0) out vec4 colour;
void main() { colour = c; }",
                ),
                ..Sources::default()
            });
            gl.vertices(&[(&held, lead, stride)], &[(0, 0, format, divisor)]);
            filled(gl, &target, [0; 4]);
            let strip = values::MesaPrim::MESA_PRIM_TRIANGLE_STRIP;
            let info = DrawInfo {
                start_instance: 0,
                instance_count: if divisor == 0 { 1 } else { 4 },
                ..drawn(strip)
            };
            gl.draw(&info, &[(0, 4, 0)]);
            let want = value.map(|v| ((v * 0.5 + 0.5) * 255.0).round() as u8);
            let what = format!("format {format} from {lead} by {stride}, divisor {divisor}");
            near(&gl.texels(&target, 0, 0, 4), &want.repeat(16), &what);
        }
    }
    assert!(seen > 12, "{seen} formats");
    gl.ok();
}

/// A point covers the square of its size around its place, one pixel or as many as the program gives it, its coordinate from the
/// corner the state names; a line covers the pixels it passes.
fn a_point_covers_its_size_and_a_line_its_pixels<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    // A place in pixels, and a size for the programs that give one.
    let places = gl.buffer(&floats(&[1.5, 1.5, 3.0, 3.5, 3.5, 1.0]));
    let vertex = |sized: bool| {
        format!(
            "#version 330
layout(location = 0) in vec3 at;
void main() {{
    gl_Position = vec4(at.xy / 2.0 - 1.0, 0.0, 1.0);
    {}
}}",
            if sized { "gl_PointSize = at.z;" } else { "" }
        )
    };
    let placed = |sized, fragment| {
        gl.program(&Sources {
            vertex: Some(&vertex(sized)),
            fragment: Some(fragment),
            ..Sources::default()
        });
        gl.vertices(
            &[(&places, 0, 12)],
            &[(0, 0, PIPE_FORMAT_R32G32B32_FLOAT, 0)],
        );
    };
    let points = drawn(values::MesaPrim::MESA_PRIM_POINTS);
    for (sized, size, rows) in [
        (false, 1.0, ["....", ".#..", "....", "...#"]),
        (true, 1.0, ["###.", "###.", "###.", "...#"]),
    ] {
        filled(gl, &target, [0; 4]);
        placed(sized, WHITE);
        gl.raster_of(|state| {
            state.point_size = size;
            state.point_size_per_vertex = sized.into();
            state.point_quad_rasterization = 1;
        });
        gl.draw(&points, &[(0, 2, 0)]);
        let got = gl.texels(&target, 0, 0, 4);
        assert_eq!(got, picture(rows, [255; 4]), "sized {sized}, {size}");
    }
    // The coordinate grows across the point, and down it from the corner named.
    for upper in [true, false] {
        filled(gl, &target, [0; 4]);
        placed(
            true,
            "#version 330
layout(location = 0) out vec4 colour;
void main() { colour = vec4(gl_PointCoord, 0.0, 1.0); }",
        );
        gl.raster_of(|state| {
            state.point_size_per_vertex = 1;
            state.point_quad_rasterization = 1;
            state.sprite_coord_mode = values::SpriteCoordMode(match upper {
                true => PIPE_SPRITE_COORD_UPPER_LEFT,
                false => PIPE_SPRITE_COORD_LOWER_LEFT,
            });
        });
        // Around the corner of four pixels.
        let corner = gl.buffer(&floats(&[2.0, 2.0, 2.0]));
        gl.vertices(
            &[(&corner, 0, 12)],
            &[(0, 0, PIPE_FORMAT_R32G32B32_FLOAT, 0)],
        );
        gl.draw(&points, &[(0, 1, 0)]);
        let got = gl.texels(&target, 0, 0, 4);
        for (n, texel) in got.as_chunks::<4>().0.iter().enumerate() {
            let (x, y) = (n % 4, n / 4);
            let inside = (1..3).contains(&x) && (1..3).contains(&y);
            let down = if upper { y } else { 3 - y };
            let part = |v: usize| if v == 1 { 64 } else { 191 };
            let want = if inside {
                [part(x), part(down), 0, 255]
            } else {
                [0; 4]
            };
            near(
                texel,
                &want,
                &format!("coordinate at {x} {y}, upper {upper}"),
            );
        }
    }
    gl.raster(false);
    let ends = |v: &[f32]| gl.buffer(&floats(v));
    for (mode, places, count, rows) in [
        (
            values::MesaPrim::MESA_PRIM_LINES,
            ends(&[0.0, 1.5, 0.0, 4.0, 1.5, 0.0, 2.5, 4.0, 0.0, 2.5, 2.0, 0.0]),
            4,
            ["....", "####", "..#.", "..#."],
        ),
        (
            values::MesaPrim::MESA_PRIM_LINE_STRIP,
            ends(&[0.0, 0.5, 0.0, 3.5, 0.5, 0.0, 3.5, 4.0, 0.0]),
            3,
            ["####", "...#", "...#", "...#"],
        ),
    ] {
        filled(gl, &target, [0; 4]);
        placed(false, WHITE);
        gl.vertices(
            &[(&places, 0, 12)],
            &[(0, 0, PIPE_FORMAT_R32G32B32_FLOAT, 0)],
        );
        gl.draw(&drawn(mode), &[(0, count, 0)]);
        let got = gl.texels(&target, 0, 0, 4);
        assert_eq!(got, picture(rows, [255; 4]), "{mode:?}");
    }
    gl.ok();
}

/// A patch of four corners is drawn as the squares its levels cut it into, by a control program's levels and by those the
/// context holds; a level of nought draws none of it.
fn a_patch_is_tessellated_by_its_levels<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let places = gl.buffer(&corners());
    let vertex = "#version 400
layout(location = 0) in vec2 at;
void main() { gl_Position = vec4(at, 0.0, 1.0); }";
    let control = |level: &str| {
        format!(
            "#version 400
layout(vertices = 4) out;
void main() {{
    gl_out[gl_InvocationID].gl_Position = gl_in[gl_InvocationID].gl_Position;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = {level};
    gl_TessLevelInner[0] = {level};
    gl_TessLevelInner[1] = {level};
}}"
        )
    };
    let evaluation = "#version 400
layout(quads, equal_spacing) in;
out vec2 place;
void main() {
    vec4 low = mix(gl_in[0].gl_Position, gl_in[1].gl_Position, gl_TessCoord.x);
    vec4 high = mix(gl_in[2].gl_Position, gl_in[3].gl_Position, gl_TessCoord.x);
    gl_Position = mix(low, high, gl_TessCoord.y);
    place = gl_TessCoord.xy;
}";
    let fragment = "#version 400
in vec2 place;
layout(location = 0) out vec4 colour;
void main() { colour = vec4(place, 0.0, 1.0); }";
    gl.context.set_patch_vertices(4);
    let v = |x: u32, y: u32| x + 5 * y;
    // Two patches: two squares a side each, apart.
    let patches = [
        [v(0, 0), v(2, 0), v(0, 2), v(2, 2)],
        [v(2, 2), v(4, 2), v(2, 4), v(4, 4)],
    ];
    let indices: Vec<u8> = patches
        .concat()
        .iter()
        .flat_map(|i| i.to_le_bytes())
        .collect();
    let indices = gl.buffer(&indices);
    for (level, drawn_at_all) in [("1.0", true), ("2.0", true), ("3.0", true), ("0.0", false)] {
        filled(gl, &target, [0; 4]);
        gl.program(&Sources {
            vertex: Some(vertex),
            control: Some(&control(level)),
            evaluation: Some(evaluation),
            fragment: Some(fragment),
            ..Sources::default()
        });
        gl.vertices(&[(&places, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
        let info = DrawInfo {
            index_size: 4,
            index: DrawInfoIndex {
                resource: Some(&indices),
                user: None,
            },
            ..drawn(values::MesaPrim::MESA_PRIM_PATCHES)
        };
        gl.draw(&info, &[(0, 8, 0)]);
        let mut want = Vec::new();
        for n in 0..16 {
            let (x, y) = (n % 4, n / 4);
            let part = |v: usize| if v.is_multiple_of(2) { 64 } else { 191 };
            want.extend(match drawn_at_all && (x < 2) == (y < 2) {
                true => [part(x), part(y), 0, 255],
                false => [0; 4],
            });
        }
        near(
            &gl.texels(&target, 0, 0, 4),
            &want,
            &format!("level {level}"),
        );
    }
    gl.ok();
}

/// A query answers for the draws made while it ran and was not paused: whether any sample passed, how many, and the time.
fn queries_answer_for_what_ran_while_they_did<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    over(gl, "0.0", WHITE);
    use values::QueryType as Q;
    let made = |kind| gl.context.create_query(kind, 0).expect("a query");
    let begin = |query| {
        gl.context
            .begin_query(query)
            .unwrap_or_else(|_| panic!("a query not begun"))
    };
    let end = |query| gl.ended(query);
    let result = |query: &_| gl.result(query);
    for kind in [
        Q::PIPE_QUERY_OCCLUSION_PREDICATE,
        Q::PIPE_QUERY_OCCLUSION_PREDICATE_CONSERVATIVE,
        Q::PIPE_QUERY_OCCLUSION_COUNTER,
    ] {
        let each = if kind == Q::PIPE_QUERY_OCCLUSION_COUNTER {
            16
        } else {
            1
        };
        // One query, begun again each time; what is drawn between is not its own.
        let mut query = made(kind);
        for draws in [0u64, 2, 0, 1] {
            square(gl);
            let begun = begin(query);
            for n in 0..draws {
                if n == 1 {
                    // Another draw while no query runs.
                    gl.context.set_active_query_state(false);
                    square(gl);
                    gl.context.set_active_query_state(true);
                    // And a pass between, which the query runs across.
                    gl.context.texture_barrier(0);
                }
                square(gl);
            }
            query = end(begun);
            let want = match each {
                16 => 16 * draws,
                _ => u64::from(draws > 0),
            };
            assert_eq!(result(&query), want, "{kind:?} of {draws} draws");
            assert_eq!(result(&query), want, "{kind:?}, asked again");
        }
        gl.context.destroy_query(query);
    }
    let before = gl.context.get_timestamp();
    let elapsed = begin(made(Q::PIPE_QUERY_TIME_ELAPSED));
    square(gl);
    let elapsed = end(elapsed);
    let stamp = gl
        .context
        .create_query_end_only_query(Q::PIPE_QUERY_TIMESTAMP, 0)
        .expect("a timestamp");
    square(gl);
    assert!(gl.context.end_query_end_only_query(&stamp));
    let mut bytes = [0; 8];
    assert!(
        gl.context
            .get_query_result_end_only_query(&stamp, true, &mut bytes)
    );
    let stamped = u64::from_le_bytes(bytes);
    let after = gl.context.get_timestamp();
    let took = result(&elapsed);
    assert!(
        before <= stamped && stamped <= after,
        "{before} {stamped} {after}"
    );
    assert!(took <= stamped - before, "{took} of {}", stamped - before);
    assert!(
        gl.context
            .create_query(Q::PIPE_QUERY_TIMESTAMP, 0)
            .is_none()
    );
    gl.context.destroy_query_end_only_query(stamp);
    gl.context.destroy_query(elapsed);
    gl.ok();
}

/// A view of `texture` as `target`, of the levels and layers named, its channels picked by `swizzle`.
pub(super) fn view_of<B: HostWindows>(
    gl: &Gl<B>,
    texture: &Held<B>,
    (target, format): (u32, u32),
    levels: [u32; 2],
    layers: [u32; 2],
    swizzle: [u32; 4],
) -> Arc<<Driver<B> as Gallium>::SamplerView> {
    let [r, g, b, a] = swizzle.map(values::Swizzle);
    let template = SamplerViewTemplate {
        format: values::Format(format),
        astc_decode_format: 0,
        is_tex2d_from_buf: false,
        target: values::TextureTarget(target),
        swizzle_r: r,
        swizzle_g: g,
        swizzle_b: b,
        swizzle_a: a,
        u: wcontainers_gallium::SamplerViewU {
            tex: wcontainers_gallium::SamplerViewUTex {
                first_layer: layers[0],
                last_layer: layers[1],
                first_level: levels[0],
                last_level: levels[1],
                min_lod_clamp: 0.0,
            },
            buf: wcontainers_gallium::SamplerViewUBuf {
                offset: 16 * layers[0],
                size: 16 * (layers[1] - layers[0] + 1),
            },
            tex2d_from_buf: Tex2dFromBuf {
                offset: 0,
                row_stride: 0,
                width: 0,
                height: 0,
            },
        },
    };
    Arc::new(
        gl.context
            .create_sampler_view(texture, &template)
            .expect("a view"),
    )
}

pub(super) const PLAIN: [u32; 4] = [0, 1, 2, 3];

/// A view of each kind of texture reads the levels and the layers it names, from its own first ones, its channels as it picks
/// them.
fn a_view_reads_its_own_part_of_each_kind_of_texture<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    // Texel (x, y) of a layer of a level is told by its four channels.
    let texel = |level: u32, layer: u32, x: u32, y: u32| {
        [10 * level + 1, 20 * layer + 2, 30 * x + 3, 40 * y + 4].map(|v| v as u8)
    };
    let made = |target: u32, size: [u32; 3], levels: u8| {
        let mut template = template_of(target, size, levels, format);
        template.bind = PIPE_BIND_SAMPLER_VIEW;
        let made = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
        for level in 0..u32::from(levels) {
            let [w, h] = [size[0], size[1]].map(|n| (n >> level).max(1));
            let layers = if target == PIPE_TEXTURE_3D {
                (size[2] >> level).max(1)
            } else {
                size[2]
            };
            for layer in 0..layers {
                let texels: Vec<u8> = (0..w * h)
                    .flat_map(|n| texel(level, layer, n % w, n / w))
                    .collect();
                gl.write(&made, level, [0, 0, layer, w, h, 1], &texels, 4 * w);
            }
        }
        made
    };
    let read = |sampler: &str, fetch: &str| {
        over(
            gl,
            "0.0",
            &format!(
                "#version 430
uniform {sampler} one;
layout(location = 0) out vec4 colour;
void main() {{ colour = {fetch}; }}"
            ),
        );
    };
    let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
    let check = |view: &Arc<_>, want: [u8; 4], what: &str| {
        gl.context
            .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(view)]));
        square(gl);
        assert_eq!(gl.texels(&target, 0, 0, 4), want.repeat(16), "{what}");
    };
    let sampler = gl.context.create_sampler_state(&plain_sampler());
    let sampler = sampler.expect("a sampler");
    gl.context
        .bind_sampler_states(fragment, 0, &[Some(&sampler)]);
    let flat = made(PIPE_TEXTURE_2D, [8, 8, 1], 4);
    read("sampler2D", "texelFetch(one, ivec2(1, 0), 1)");
    check(
        &view_of(gl, &flat, (PIPE_TEXTURE_2D, format), [1, 3], [0, 0], PLAIN),
        texel(2, 0, 1, 0),
        "2D from level 1",
    );
    let picked = view_of(
        gl,
        &flat,
        (PIPE_TEXTURE_2D, format),
        [0, 3],
        [0, 0],
        [2, 3, PIPE_SWIZZLE_1, PIPE_SWIZZLE_0],
    );
    let [_, _, b, a] = texel(1, 0, 1, 0);
    check(&picked, [b, a, 255, 0], "2D, its channels picked");
    let line = made(PIPE_TEXTURE_1D, [8, 1, 1], 1);
    read("sampler1D", "texelFetch(one, 5, 0)");
    check(
        &view_of(gl, &line, (PIPE_TEXTURE_1D, format), [0, 0], [0, 0], PLAIN),
        texel(0, 0, 5, 0),
        "1D",
    );
    let lines = made(PIPE_TEXTURE_1D_ARRAY, [8, 1, 4], 1);
    read("sampler1DArray", "texelFetch(one, ivec2(5, 1), 0)");
    check(
        &view_of(
            gl,
            &lines,
            (PIPE_TEXTURE_1D_ARRAY, format),
            [0, 0],
            [1, 3],
            PLAIN,
        ),
        texel(0, 2, 5, 0),
        "1D array from layer 1",
    );
    let layers = made(PIPE_TEXTURE_2D_ARRAY, [4, 4, 4], 2);
    read("sampler2DArray", "texelFetch(one, ivec3(1, 0, 1), 0)");
    check(
        &view_of(
            gl,
            &layers,
            (PIPE_TEXTURE_2D_ARRAY, format),
            [1, 1],
            [2, 3],
            PLAIN,
        ),
        texel(1, 3, 1, 0),
        "2D array from layer 2",
    );
    read("sampler2D", "texelFetch(one, ivec2(2, 3), 0)");
    check(
        &view_of(
            gl,
            &layers,
            (PIPE_TEXTURE_2D, format),
            [0, 1],
            [2, 2],
            PLAIN,
        ),
        texel(0, 2, 2, 3),
        "one layer of an array",
    );
    let deep = made(PIPE_TEXTURE_3D, [4, 4, 4], 2);
    read("sampler3D", "texelFetch(one, ivec3(2, 3, 1), 0)");
    check(
        &view_of(gl, &deep, (PIPE_TEXTURE_3D, format), [0, 1], [0, 3], PLAIN),
        texel(0, 1, 2, 3),
        "3D",
    );
    let cube = made(PIPE_TEXTURE_CUBE, [4, 4, 6], 1);
    // Of the face -Y, towards +X and -Z: a quarter from its corner.
    read("samplerCube", "textureLod(one, vec3(0.7, -1.0, 0.2), 0.0)");
    let sampler_view = view_of(
        gl,
        &cube,
        (PIPE_TEXTURE_CUBE, format),
        [0, 0],
        [0, 5],
        PLAIN,
    );
    // On -Y s is x and t is -z (OpenGL 4.6, table 8.19).
    check(&sampler_view, texel(0, 3, 3, 1), "a cube's face");
    let bytes: Vec<u8> = (0..64).collect();
    let buffer = gl.buffer(&bytes);
    read("samplerBuffer", "texelFetch(one, 1)");
    let view = view_of(gl, &buffer, (PIPE_BUFFER, format), [0, 0], [1, 2], PLAIN);
    check(&view, [20, 21, 22, 23], "a buffer from byte 16");
    let depth = gl.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_Z32_FLOAT_S8X24_UINT,
        [2, 1, 1],
        1,
        0,
    );
    let texels = [[0.2f32.to_bits(), 51], [0.4f32.to_bits(), 102]].concat();
    gl.write(
        &depth,
        0,
        [0, 0, 0, 2, 1, 1],
        &texels
            .iter()
            .flat_map(|w| w.to_le_bytes())
            .collect::<Vec<u8>>(),
        16,
    );
    read(
        "sampler2D",
        "vec4(texelFetch(one, ivec2(1, 0), 0).x, 0.0, 0.0, 1.0)",
    );
    check(
        &view_of(
            gl,
            &depth,
            (PIPE_TEXTURE_2D, PIPE_FORMAT_Z32_FLOAT_S8X24_UINT),
            [0, 0],
            [0, 0],
            PLAIN,
        ),
        [102, 0, 0, 255],
        "depth",
    );
    read(
        "usampler2D",
        "vec4(float(texelFetch(one, ivec2(1, 0), 0).x) / 255.0, 0.0, 0.0, 1.0)",
    );
    check(
        &view_of(
            gl,
            &depth,
            (PIPE_TEXTURE_2D, PIPE_FORMAT_X32_S8X24_UINT),
            [0, 0],
            [0, 0],
            PLAIN,
        ),
        [102, 0, 0, 255],
        "stencil",
    );
    gl.ok();
}

/// A sampler of the nearest texel that keeps to the edge.
pub(super) fn plain_sampler() -> SamplerState {
    let edge = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_EDGE);
    let nearest = values::TexFilter::PIPE_TEX_FILTER_NEAREST;
    SamplerState {
        wrap_s: edge,
        wrap_t: edge,
        wrap_r: edge,
        min_img_filter: nearest,
        min_mip_filter: values::TexMipfilter(PIPE_TEX_MIPFILTER_NEAREST),
        mag_img_filter: nearest,
        compare_mode: values::TexCompare::PIPE_TEX_COMPARE_NONE,
        compare_func: values::CompareFunc(PIPE_FUNC_ALWAYS),
        unnormalized_coords: 0,
        max_anisotropy: 0,
        seamless_cube_map: 1,
        border_color_is_integer: 0,
        reduction_mode: values::TexReductionMode(0),
        pad: 0,
        lod_bias: 0.0,
        min_lod: 0.0,
        max_lod: 1000.0,
        border_color: [0; 4],
        border_color_format: values::Format(0),
    }
}

/// A program reads an image and writes another in each format, WebGPU's own or one held as another: the values in, their bytes
/// out, of the layer and the level each names; and an image of a buffer.
fn an_image_is_read_and_written_in_its_format<B: HostWindows>(gl: &Gl<B>) {
    let stage = values::MesaShaderStage::MESA_SHADER_COMPUTE;
    let shorts = |v: &[u16]| v.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>();
    // The format, GLSL's name of it, its image's kind, four texels, and what adding `more` to each leaves.
    let cases: Vec<(u32, &str, &str, Vec<u8>, &str, Vec<u8>)> = vec![
        (
            PIPE_FORMAT_R32_UINT,
            "r32ui",
            "u",
            [1u32, 2, 3, 4].map(u32::to_le_bytes).concat(),
            "uvec4(10u)",
            [11u32, 12, 13, 14].map(u32::to_le_bytes).concat(),
        ),
        (
            PIPE_FORMAT_R32_SINT,
            "r32i",
            "i",
            [1i32, -2, 3, -4].map(i32::to_le_bytes).concat(),
            "ivec4(-1)",
            [0i32, -3, 2, -5].map(i32::to_le_bytes).concat(),
        ),
        (
            PIPE_FORMAT_R32_FLOAT,
            "r32f",
            "",
            floats(&[0.5, 1.5, 2.5, 3.5]),
            "vec4(0.25)",
            floats(&[0.75, 1.75, 2.75, 3.75]),
        ),
        (
            PIPE_FORMAT_R8G8B8A8_UNORM,
            "rgba8",
            "",
            (0..16).collect(),
            "vec4(10.0 / 255.0)",
            (10..26).collect(),
        ),
        (
            PIPE_FORMAT_R8G8B8A8_UINT,
            "rgba8ui",
            "u",
            (0..16).collect(),
            "uvec4(3u)",
            (3..19).collect(),
        ),
        (
            PIPE_FORMAT_R16_UINT,
            "r16ui",
            "u",
            shorts(&[1, 2, 3, 400]),
            "uvec4(7u)",
            shorts(&[8, 9, 10, 407]),
        ),
        (
            PIPE_FORMAT_R16G16_UINT,
            "rg16ui",
            "u",
            shorts(&[1, 2, 3, 4, 5, 6, 7, 800]),
            "uvec4(7u)",
            shorts(&[8, 9, 10, 11, 12, 13, 14, 807]),
        ),
        (
            PIPE_FORMAT_R8_UINT,
            "r8ui",
            "u",
            vec![1, 2, 3, 4],
            "uvec4(5u)",
            vec![6, 7, 8, 9],
        ),
        (
            PIPE_FORMAT_R32G32B32A32_FLOAT,
            "rgba32f",
            "",
            floats(&(0..16).map(|n| n as f32).collect::<Vec<_>>()),
            "vec4(1.0)",
            floats(&(1..17).map(|n| n as f32).collect::<Vec<_>>()),
        ),
        (
            PIPE_FORMAT_R10G10B10A2_UINT,
            "rgb10_a2ui",
            "u",
            [1u32, 2, 3, 4].map(u32::to_le_bytes).concat(),
            "uvec4(5u, 1u, 0u, 2u)",
            [6u32, 7, 8, 9]
                .map(|v| (v | 1 << 10 | 2 << 30).to_le_bytes())
                .concat(),
        ),
    ];
    let target_of = values::TextureTarget(PIPE_TEXTURE_2D);
    let mut seen = 0;
    for (format, name, kind, texels, more, want) in cases {
        let of = values::Format(format);
        if !gl
            .driver
            .is_format_supported(of, target_of, 0, 0, PIPE_BIND_SHADER_IMAGE)
        {
            continue;
        }
        seen += 1;
        let size = texels.len() as u32 / 4;
        gl.program(&Sources {
            compute: Some(&format!(
                "#version 430
layout(local_size_x = 2, local_size_y = 2) in;
layout({name}, binding = 0) readonly uniform {kind}image2D from;
layout({name}, binding = 1) writeonly uniform {kind}image2D into;
void main() {{
    ivec2 at = ivec2(gl_GlobalInvocationID.xy);
    imageStore(into, at, imageLoad(from, at) + {more});
}}"
            )),
            ..Sources::default()
        });
        let made = || {
            let mut template = template_of(PIPE_TEXTURE_2D_ARRAY, [4, 4, 3], 2, format);
            template.bind = PIPE_BIND_SHADER_IMAGE | PIPE_BIND_SAMPLER_VIEW;
            Arc::new(gl.driver.resource_create(&template).expect("a texture"))
        };
        let (from, into) = (made(), made());
        let blank = vec![0x11; texels.len()];
        for layer in 0..3 {
            let held = if layer == 2 { &texels } else { &blank };
            gl.write(&from, 1, [0, 0, layer, 2, 2, 1], held, 2 * size);
            gl.write(&into, 1, [0, 0, layer, 2, 2, 1], &blank, 2 * size);
        }
        let image = |resource, access: u32, layer: u32| ImageView {
            resource: Some(resource),
            format: of,
            access: access as u16,
            shader_access: access as u16,
            u: ImageViewU {
                tex: ImageViewUTex {
                    first_layer: layer,
                    last_layer: layer,
                    level: 1,
                    single_layer_view: true,
                    is_2d_view_of_3d: false,
                },
                buf: ImageViewUBuf { offset: 0, size: 0 },
                tex2d_from_buf: Tex2dFromBuf {
                    offset: 0,
                    row_stride: 0,
                    width: 0,
                    height: 0,
                },
            },
        };
        let images = [
            image(&from, PIPE_IMAGE_ACCESS_READ, 2),
            image(&into, PIPE_IMAGE_ACCESS_WRITE, 1),
        ];
        gl.context.set_shader_images(stage, 0, 2, 0, Some(&images));
        gl.context.launch_grid(&GridInfo {
            variable_shared_mem: 0,
            work_dim: 2,
            block: [2, 2, 1],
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
        gl.context.memory_barrier(0);
        for layer in 0..3 {
            let got = gl.texels(&into, 1, layer, size);
            let want = if layer == 1 { &want } else { &blank };
            assert_eq!(&got, want, "{name}, layer {layer}");
        }
        gl.context.set_shader_images(stage, 0, 0, 2, None);
    }
    assert!(seen > 6, "{seen} formats");
    gl.ok();
}

/// What is drawn into a target of four samples is resolved by a blit into the average of each pixel's four, and copied whole
/// sample by sample.
fn samples_are_drawn_and_resolved<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let samples = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 4);
    gl.framebuffer(&[&samples], None);
    gl.context
        .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &[0; 4], 0.0, 0);
    // A triangle over the lower left half, whose long side passes the middle of the pixels on it.
    let places = gl.buffer(&floats(&[-1.0, -1.0, 1.0, -1.0, -1.0, 1.0]));
    gl.program(&Sources {
        vertex: Some(PLACED),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    gl.vertices(&[(&places, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
    gl.raster_of(|state| state.multisample = 1);
    gl.draw(&drawn(TRIANGLES), &[(0, 3, 0)]);
    let again = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 4);
    let whole = area(0, 0, 0, SIDE as i32, SIDE as i32, 1);
    gl.context.blit(&blit(
        (&samples, 0, whole),
        (&again, 0, whole),
        PIPE_MASK_RGBA,
    ));
    for from in [&samples, &again] {
        let single = gl.target();
        gl.context
            .blit(&blit((from, 0, whole), (&single, 0, whole), PIPE_MASK_RGBA));
        let got = gl.texels(&single, 0, 0, 4);
        for (n, texel) in got.as_chunks::<4>().0.iter().enumerate() {
            let across = n % 4 + n / 4;
            let expected = match across {
                0..3 => 255..=255,
                // Two of the four standard samples lie on each side, but for those on the edge itself.
                3 => 64..=192,
                _ => 0..=0,
            };
            assert!(expected.contains(&texel[0]), "pixel {n}: {texel:?}");
            assert_eq!(*texel, [texel[0]; 4], "pixel {n}");
        }
    }
    gl.ok();
}

/// The point size a vertex, a control or an evaluation program writes is what the stage after it reads, on a device that draws points of
/// one size too, and once the program has been the last before the rasterizer.
fn a_point_size_goes_on_to_the_stage_that_reads_it<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    let vertex = "#version 430
void main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); gl_PointSize = 17.0 * gl_VertexID; }";
    let control = "#version 430
layout(vertices = 1) out;
void main() {
    gl_out[gl_InvocationID].gl_Position = gl_in[0].gl_Position;
    gl_out[gl_InvocationID].gl_PointSize = gl_in[0].gl_PointSize + 51.0;
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}";
    let evaluation = "#version 430
layout(quads, point_mode) in;
layout(location = 0) out vec4 c;
void main() {
    gl_Position = vec4(gl_TessCoord.xy * 2.0 - 1.0, 0.0, 1.0);
    gl_PointSize = gl_in[0].gl_PointSize + 51.0;
    c = vec4(gl_in[0].gl_PointSize / 255.0);
}";
    let geometry = "#version 430
layout(points) in;
layout(triangle_strip, max_vertices = 3) out;
layout(location = 0) out vec4 c;
void main() {
    for (int i = 0; i < 3; i++) {
        gl_Position = vec4(vec2(i & 1, i >> 1) * 4.0 - 1.0, 0.0, 1.0);
        c = vec4(gl_in[0].gl_PointSize / 255.0);
        EmitVertex();
    }
}";
    let fragment = "#version 430
layout(location = 0) in vec4 c;
layout(location = 0) out vec4 o;
void main() { o = c; }";
    // Tessellated, through a geometry program, and the size it then reads, of a fifth of white more a stage.
    for (tessellated, staged, size) in [(false, true, 51), (true, false, 102), (true, true, 153)] {
        filled(gl, &target, [0; 4]);
        gl.program(&Sources {
            vertex: Some(vertex),
            control: tessellated.then_some(control),
            evaluation: tessellated.then_some(evaluation),
            geometry: staged.then_some(geometry),
            fragment: Some(fragment),
            ..Sources::default()
        });
        let mode = if tessellated {
            values::MesaPrim::MESA_PRIM_PATCHES
        } else {
            values::MesaPrim::MESA_PRIM_POINTS
        };
        gl.draw(&drawn(mode), &[(3, 1, 0)]);
        let got = gl.texels(&target, 0, 0, 4);
        // A point at the corner covers the first pixel of the picture, or the triangle all of it.
        let what = format!("tessellated {tessellated}, a geometry program {staged}");
        assert_eq!(got[..4], [size; 4], "{what}");
    }
    gl.ok();
}
