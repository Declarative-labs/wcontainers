//! Every stage of a program samples as its own view and sampler say, and what the tessellator makes of a patch is as many
//! primitives as its levels name, one after another patch, instance and range, before a geometry program too.

use super::primitives::layers_of;
use super::settings::{filled, near};
use super::stages::{PLAIN, plain_sampler, view_of};
use super::*;
use values::MesaPrim as P;

on_each_device! {
    ;
    each_stage_samples_as_its_view_and_sampler_say
    patches_make_the_primitives_their_levels_name
    primitives_of_patches_reach_a_geometry_program
}

/// How a stage's texture is seen: its channels turned about, past its edge, by a bias to its next level, a layer of samples, or
/// as it is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Plain,
    Turned,
    Border,
    Bias,
    Samples,
}

/// Each stage of a program, alone among those that sample nothing, is given the texel its own view and sampler name: the
/// channels rearranged, the border's colour, the level its bias moves it to, and the layer of an array of samples.
fn each_stage_samples_as_its_view_and_sampler_say<B: HostWindows>(gl: Gl<B>) {
    use values::MesaShaderStage as S;
    let target = gl.target();
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let flat = gl.texture(PIPE_TEXTURE_2D, format, [2, 2, 1], 2, 0);
    gl.write(&flat, 0, [0, 0, 0, 2, 2, 1], &[10, 20, 30, 40].repeat(4), 8);
    gl.write(&flat, 1, [0, 0, 0, 1, 1, 1], &[50, 60, 70, 80], 4);
    let samples = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, 3], 1, 4);
    for layer in 0..3 {
        layers_of(&gl, &samples, None, [layer; 2]);
        let colour = [0.2 * f32::from(layer + 1), 0.4, 0.0, 1.0].map(f32::to_bits);
        gl.context.clear(PIPE_CLEAR_COLOR0, 0, 0, None, &colour, 0.0, 0);
    }
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    let stages = [
        S::MESA_SHADER_VERTEX,
        S::MESA_SHADER_TESS_CTRL,
        S::MESA_SHADER_TESS_EVAL,
        S::MESA_SHADER_GEOMETRY,
        S::MESA_SHADER_FRAGMENT,
    ];
    let border = [0.2f32, 0.4, 0.6, 0.8].map(f32::to_bits);
    for (at, stage) in stages.into_iter().enumerate() {
        for (way, read, want) in [
            (Way::Plain, "textureLod(s, vec2(0.25), 0.0)", [10, 20, 30, 40]),
            (Way::Turned, "textureLod(s, vec2(0.25), 0.0)", [30, 20, 10, 255]),
            (Way::Border, "textureLod(s, vec2(-1.0), 0.0)", [51, 102, 153, 204]),
            (Way::Bias, "textureLod(s, vec2(0.25), 0.0)", [50, 60, 70, 80]),
            (Way::Samples, "texelFetch(s, ivec3(1, 2, 2), 1)", [153, 102, 0, 255]),
        ] {
            let kind = if way == Way::Samples { "sampler2DMSArray" } else { "sampler2D" };
            let declared = |of: usize| if of == at { format!("uniform {kind} s;") } else { String::new() };
            let read_in = |of: usize| if of == at { read } else { "vec4(0.0)" };
            let vertex = format!(
                "#version 400
{}
out vec4 v;
void main() {{
    v = {};
    gl_Position = vec4(float(gl_VertexID & 1) * 4.0 - 1.0, float(gl_VertexID >> 1) * 4.0 - 1.0, 0.0, 1.0);
}}",
                declared(0),
                read_in(0)
            );
            let control = format!(
                "#version 400
layout(vertices = 3) out;
{}
in vec4 v[];
out vec4 c[];
void main() {{
    c[gl_InvocationID] = v[gl_InvocationID] + {};
    gl_out[gl_InvocationID].gl_Position = gl_in[gl_InvocationID].gl_Position;
    gl_TessLevelOuter[0] = gl_TessLevelOuter[1] = gl_TessLevelOuter[2] = gl_TessLevelInner[0] = 1.0;
}}",
                declared(1),
                read_in(1)
            );
            let evaluation = format!(
                "#version 400
layout(triangles, equal_spacing, ccw) in;
{}
in vec4 c[];
out vec4 v;
void main() {{
    v = c[0] + {};
    gl_Position = gl_TessCoord.x * gl_in[0].gl_Position + gl_TessCoord.y * gl_in[1].gl_Position + gl_TessCoord.z * gl_in[2].gl_Position;
}}",
                declared(2),
                read_in(2)
            );
            let geometry = format!(
                "#version 400
layout(triangles) in;
layout(triangle_strip, max_vertices = 3) out;
{}
in vec4 v[];
out vec4 g;
void main() {{
    for (int i = 0; i < 3; i++) {{
        g = v[i] + {};
        gl_Position = gl_in[i].gl_Position;
        EmitVertex();
    }}
}}",
                declared(3),
                read_in(3)
            );
            // With and without the stages this one does not need.
            for (tessellated, geometric) in [(false, false), (true, false), (false, true), (true, true)] {
                if (at == 1 || at == 2) && !tessellated || at == 3 && !geometric {
                    continue;
                }
                let fragment = format!(
                    "#version 400
{}
in vec4 {given};
layout(location = 0) out vec4 colour;
void main() {{ colour = {given} + {}; }}",
                    declared(4),
                    read_in(4),
                    given = if geometric { "g" } else { "v" },
                );
                gl.program(&Sources {
                    vertex: Some(&vertex),
                    control: tessellated.then_some(control.as_str()),
                    evaluation: tessellated.then_some(evaluation.as_str()),
                    geometry: geometric.then_some(geometry.as_str()),
                    fragment: Some(&fragment),
                    ..Sources::default()
                });
                for other in stages {
                    gl.context.bind_sampler_states(other, 0, &[None]);
                    gl.context.set_sampler_views(other, 0, 0, 1, None);
                }
                let (texture, of, last) = match way {
                    Way::Samples => (&samples, PIPE_TEXTURE_2D_ARRAY, 2),
                    _ => (&flat, PIPE_TEXTURE_2D, 0),
                };
                let channels = if way == Way::Turned { [2, 1, 0, PIPE_SWIZZLE_1] } else { PLAIN };
                let levels = if way == Way::Samples { [0, 0] } else { [0, 1] };
                let view = view_of(&gl, texture, (of, format), levels, [0, last], channels);
                let mut state = plain_sampler();
                match way {
                    Way::Border => {
                        state.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
                        state.border_color = border;
                    }
                    Way::Bias => state.lod_bias = 1.0,
                    _ => {}
                }
                let sampler = gl.context.create_sampler_state(&state).expect("a sampler");
                gl.context.bind_sampler_states(stage, 0, &[Some(&sampler)]);
                gl.context.set_sampler_views(stage, 0, 1, 0, Some(&[Some(&view)]));
                filled(&gl, &target, [0; 4]);
                gl.context.set_patch_vertices(3);
                let mode = if tessellated { P::MESA_PRIM_PATCHES } else { P::MESA_PRIM_TRIANGLES };
                gl.draw(&drawn(mode), &[(0, 3, 0)]);
                let got = gl.texels(&target, 0, 0, 4);
                let what = format!("{stage:?}, {way:?}, tessellated {tessellated}, geometry {geometric}");
                // Not built, and refused by name: the constants a border or a bias needs, in a control or a geometry program, and in
                // what draws a tessellated patch without one.
                let refused = matches!(way, Way::Border | Way::Bias)
                    && (at == 1 || at == 3 || at != 0 && tessellated && !geometric);
                let want = if refused { [0; 4] } else { want };
                near(&got, &want.repeat(16), &what);
                let status = gl.driver.shared.backend().status();
                assert_eq!(status, DeviceStatus::Ok, "{what}");
            }
        }
    }
}

/// How many primitives were made while `draw` ran.
fn made<B: HostWindows>(gl: &Gl<B>, draw: impl FnOnce()) -> u64 {
    let kind = values::QueryType::PIPE_QUERY_PRIMITIVES_GENERATED;
    let query = gl.context.create_query(kind, 0).expect("a query");
    let query = gl.context.begin_query(query).unwrap_or_else(|_| panic!("not begun"));
    draw();
    let query = gl.context.end_query(query).unwrap_or_else(|_| panic!("not ended"));
    let mut bytes = [0; 8];
    assert!(gl.context.get_query_result(&query, true, &mut bytes));
    u64::from_le_bytes(bytes)
}

/// The programs that cut a patch of one vertex as `domain` says by its levels, with more after the vertex program `after`.
fn cut(domain: &str, inner: u32, outer: [u32; 4]) -> [String; 2] {
    let [a, b, c, d] = outer;
    [
        format!(
            "#version 400
layout(vertices = 1) out;
void main() {{
    gl_out[gl_InvocationID].gl_Position = gl_in[0].gl_Position;
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = float({inner});
    gl_TessLevelOuter[0] = float({a});
    gl_TessLevelOuter[1] = float({b});
    gl_TessLevelOuter[2] = float({c});
    gl_TessLevelOuter[3] = float({d});
}}"
        ),
        format!(
            "#version 400
layout({domain}) in;
void main() {{ gl_Position = vec4(gl_TessCoord.xy * 2.0 - 1.0, 0.0, 1.0); }}"
        ),
    ]
}

/// A patch makes the primitives its levels name (OpenGL 4.6, 11.2.2): two triangles a square of a grid, one triangle where every
/// level is one, a line a segment of each row, and in point mode a point where the grid has a corner; as many again for each
/// other patch, instance and range, and none where a level is nought.
fn patches_make_the_primitives_their_levels_name<B: HostWindows>(gl: Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(2);
    for (domain, inner, outer, each) in [
        ("quads", 3, [3; 4], 18),
        ("quads, point_mode", 3, [3; 4], 16),
        ("quads", 1, [1; 4], 2),
        ("quads", 3, [3, 0, 3, 3], 0),
        ("triangles", 1, [1; 4], 1),
        ("triangles", 1, [0, 1, 1, 1], 0),
        ("triangles", 1, [1, 1, 1, 0], 1),
        ("triangles, point_mode", 1, [1; 4], 3),
        ("isolines", 9, [2, 5, 0, 0], 10),
        ("isolines", 9, [0, 5, 1, 1], 0),
    ] {
        let [control, evaluation] = cut(domain, inner, outer);
        gl.program(&Sources {
            vertex: Some("#version 400\nvoid main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); }"),
            control: Some(&control),
            evaluation: Some(&evaluation),
            fragment: Some(WHITE),
            ..Sources::default()
        });
        for (ranges, instances, patches) in [
            (vec![(0, 2, 0)], 1, 1),
            (vec![(1, 7, 0)], 1, 3),
            (vec![(0, 2, 0), (3, 1, 0), (0, 4, 0)], 2, 6),
        ] {
            let info = DrawInfo {
                instance_count: instances,
                ..drawn(P::MESA_PRIM_PATCHES)
            };
            assert_eq!(
                made(&gl, || gl.draw(&info, &ranges)),
                each * patches,
                "{domain}, {inner} and {outer:?}, {ranges:?} {instances} times"
            );
        }
        // No other primitive is drawn through these programs.
        assert_eq!(made(&gl, || gl.draw(&drawn(P::MESA_PRIM_TRIANGLES), &[(0, 6, 0)])), 0);
    }
    gl.ok();
}

/// A geometry program after a tessellated patch is given each primitive made of it, numbered by its patch, and what it makes is
/// drawn and counted.
fn primitives_of_patches_reach_a_geometry_program<B: HostWindows>(gl: Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    // A square of a grid of four by four, made twice over by two triangles, has its middle's pixel white in the patch's channel.
    let [control, evaluation] = cut("quads", 4, [4; 4]);
    let geometry = "#version 400
layout(triangles) in;
layout(points, max_vertices = 1) out;
flat out vec4 told;
void main() {
    vec2 low = min(min(gl_in[0].gl_Position.xy, gl_in[1].gl_Position.xy), gl_in[2].gl_Position.xy);
    gl_Position = vec4(low + 0.25, 0.0, 1.0);
    told = vec4(gl_PrimitiveIDIn == 0, gl_PrimitiveIDIn == 1, gl_PrimitiveIDIn == 2, 1.0);
    EmitVertex();
}";
    gl.program(&Sources {
        vertex: Some("#version 400\nvoid main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); }"),
        control: Some(&control),
        evaluation: Some(&evaluation),
        geometry: Some(geometry),
        fragment: Some(
            "#version 400
flat in vec4 told;
layout(location = 0) out vec4 colour;
void main() { colour = told; }",
        ),
        ..Sources::default()
    });
    gl.blend(0xf, true);
    for (patches, texel) in [(1, [255, 0, 0, 255]), (3, [255, 255, 255, 255])] {
        filled(&gl, &target, [0; 4]);
        let count = made(&gl, || gl.draw(&drawn(P::MESA_PRIM_PATCHES), &[(0, patches, 0)]));
        assert_eq!(count, 32 * u64::from(patches));
        assert_eq!(gl.texels(&target, 0, 0, 4), texel.repeat(16), "{patches}");
    }
    gl.ok();
}
