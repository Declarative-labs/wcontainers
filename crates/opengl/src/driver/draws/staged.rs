//! Every stage of a program samples as its own view and sampler say, and what the tessellator makes of a patch is as many
//! primitives as its levels name, one after another patch, instance and range, before a geometry program too.

use super::primitives::layers_of;
use super::settings::filled;
use super::stages::{PLAIN, plain_sampler, view_of};
use super::*;
use values::MesaPrim as P;

on_each_device! {
    ;
    each_stage_samples_as_its_views_and_samplers_say
    patches_make_the_primitives_their_levels_name
    primitives_of_patches_reach_a_geometry_program
    what_is_made_of_each_program_has_a_key_of_its_own
}

/// How a stage's texture is seen: as it is, its channels turned about, a layer of samples, past its edge, or by a bias to its
/// next level.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Plain,
    Turned,
    Samples,
    Border,
    Bias,
    Whole,
}

const WAYS: [Way; 6] = [
    Way::Plain,
    Way::Turned,
    Way::Samples,
    Way::Border,
    Way::Bias,
    Way::Whole,
];

/// The stages, each reading textures of its own.
const STAGES: [values::MesaShaderStage; 5] = [
    values::MesaShaderStage::MESA_SHADER_VERTEX,
    values::MesaShaderStage::MESA_SHADER_TESS_CTRL,
    values::MesaShaderStage::MESA_SHADER_TESS_EVAL,
    values::MesaShaderStage::MESA_SHADER_GEOMETRY,
    values::MesaShaderStage::MESA_SHADER_FRAGMENT,
];

/// How each stage's view turns its channels about.
const TURNED: [[u32; 4]; 5] = [
    [2, 1, 0, PIPE_SWIZZLE_1],
    [1, 2, 3, 0],
    [3, 0, 1, 2],
    [0, PIPE_SWIZZLE_0, 2, 1],
    [PIPE_SWIZZLE_1, 3, 0, 0],
];

/// The layers of each stage's array of samples, of which it reads the last.
const LAYERS: [u32; 5] = [3, 2, 5, 4, 6];

impl Way {
    /// The texel stage `at` reads this way.
    fn texel(self, at: usize) -> [u8; 4] {
        let k = at as u8;
        let plain = [10 + k, 20, 30, 40];
        match self {
            Way::Plain => plain,
            Way::Turned => TURNED[at].map(|channel| match channel {
                PIPE_SWIZZLE_0 => 0,
                PIPE_SWIZZLE_1 => 255,
                channel => plain[channel as usize],
            }),
            Way::Samples => [90 + k, 102, 0, 255],
            Way::Border => [150 + k, 102, 153, 204],
            Way::Bias => [50 + k, 60, 70, 80],
            Way::Whole => [200 + k, 7, 8, 9],
        }
    }
}

/// The words the stages read, one a way of each stage, four a vector; each is passed on from stage to stage.
const VECTORS: usize = 8;

/// A program of the stages `present`, each reading its textures in the ways `reads` gives it, as whole numbers of bytes, and
/// passing on what the ones before it read; the fragment program writes vector `x` of them into column `x`, four a target.
fn reading(present: [bool; 5], reads: &[Vec<Way>; 5]) -> [String; 5] {
    let mut before = None;
    std::array::from_fn(|at| {
        if !present[at] {
            return String::new();
        }
        let own = ["v", "c", "e", "g", "f"][at];
        let from = before.replace(own);
        let all = |line: &dyn Fn(usize) -> String| (0..VECTORS).map(line).collect::<String>();
        let declared: String = reads[at]
            .iter()
            .enumerate()
            .map(|(n, way)| match way {
                Way::Samples => format!("uniform sampler2DMSArray s{at}_{n};\n"),
                Way::Whole => format!("uniform usampler2D s{at}_{n};\n"),
                _ => format!("uniform sampler2D s{at}_{n};\n"),
            })
            .collect();
        // Component `way` of the stage's own is what it reads that way.
        let read: String = reads[at]
            .iter()
            .enumerate()
            .map(|(n, way)| {
                let word = WAYS.len() * at + *way as usize;
                let (vector, component) = (word / 4, word % 4);
                let texel = match way {
                    Way::Samples => format!(
                        "texelFetch(s{at}_{n}, ivec3(1, 2, textureSize(s{at}_{n}).z - 1), 1)"
                    ),
                    Way::Border => format!("textureLod(s{at}_{n}, vec2(-1.0), 0.0)"),
                    Way::Whole => format!("vec4(textureLod(s{at}_{n}, vec2(-1.0), 0.0)) / 255.0"),
                    _ => format!("textureLod(s{at}_{n}, vec2(0.25), 0.0)"),
                };
                format!("    told[{vector}][{component}] = word({texel});\n")
            })
            .collect();
        let head = format!(
            "#version 400
{declared}uint word(vec4 texel) {{
    uvec4 b = uvec4(round(texel * 255.0));
    return b.x | b.y << 8 | b.z << 16 | b.w << 24;
}}
"
        );
        let given = |of: &str| {
            let from = from.unwrap_or("none");
            all(&|n| format!("    told[{n}] = {from}{n}{of};\n"))
        };
        let told = format!("    uvec4 told[{VECTORS}];\n");
        let flat = |way: &str| {
            all(&|n| {
                format!(
                    "flat {way} uvec4 {}{n};\n",
                    if way == "in" {
                        from.unwrap_or("none")
                    } else {
                        own
                    }
                )
            })
        };
        let array = |way: &str| {
            all(&|n| {
                format!(
                    "flat {way} uvec4 {}{n}[];\n",
                    if way == "in" {
                        from.unwrap_or("none")
                    } else {
                        own
                    }
                )
            })
        };
        match at {
            0 => format!(
                "{head}{}void main() {{
{told}{}{read}{}    gl_Position = vec4(float(gl_VertexID & 1) * 4.0 - 1.0, float(gl_VertexID >> 1) * 4.0 - 1.0, 0.0, 1.0);
}}",
                flat("out"),
                all(&|n| format!("    told[{n}] = uvec4(0u);\n")),
                all(&|n| format!("    {own}{n} = told[{n}];\n")),
            ),
            1 => format!(
                "{head}layout(vertices = 3) out;
{}{}void main() {{
{told}{}{read}{}    gl_out[gl_InvocationID].gl_Position = gl_in[gl_InvocationID].gl_Position;
    gl_TessLevelOuter[0] = gl_TessLevelOuter[1] = gl_TessLevelOuter[2] = gl_TessLevelInner[0] = 1.0;
}}",
                array("in"),
                array("out"),
                given("[gl_InvocationID]"),
                all(&|n| format!("    {own}{n}[gl_InvocationID] = told[{n}];\n")),
            ),
            2 => format!(
                "{head}layout(triangles, equal_spacing, ccw) in;
{}{}void main() {{
{told}{}{read}{}    gl_Position = gl_TessCoord.x * gl_in[0].gl_Position + gl_TessCoord.y * gl_in[1].gl_Position + gl_TessCoord.z * gl_in[2].gl_Position;
}}",
                array("in"),
                flat("out"),
                given("[0]"),
                all(&|n| format!("    {own}{n} = told[{n}];\n")),
            ),
            3 => format!(
                "{head}layout(triangles) in;
layout(triangle_strip, max_vertices = 3) out;
{}{}void main() {{
    for (int i = 0; i < 3; i++) {{
{told}{}{read}{}    gl_Position = gl_in[i].gl_Position;
    EmitVertex();
    }}
}}",
                array("in"),
                flat("out"),
                given("[i]"),
                all(&|n| format!("    {own}{n} = told[{n}];\n")),
            ),
            _ => format!(
                "{head}{}layout(location = 0) out uvec4 first;
layout(location = 1) out uvec4 second;
void main() {{
{told}{}{read}    int x = int(gl_FragCoord.x);
    first = told[x];
    second = told[4 + x];
}}",
                flat("in"),
                given(""),
            ),
        }
    })
}

/// Each stage of a program, whichever others it has, is given the texels its own views and samplers name, among stages that
/// read textures of their own at the same slots, no two of which are seen alike: as they are, the channels rearranged in an order of
/// its own, the last of so many layers of samples, the border's colour, and the level its bias moves it to.
fn each_stage_samples_as_its_views_and_samplers_say<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let samples = [0, 1, 2, 3, 4].map(|at: usize| {
        let size = [SIDE, SIDE, LAYERS[at]];
        let array = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, size, 1, 4);
        for layer in 0..LAYERS[at] {
            layers_of(gl, &array, None, [layer as u16; 2]);
            let mut texel = Way::Samples.texel(at);
            // One of another stage's number is of no stage.
            texel[1] += 10 * (LAYERS[at] - 1 - layer) as u8;
            let colour = texel.map(|v| (f32::from(v) / 255.0).to_bits());
            gl.context
                .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &colour, 0.0, 0);
        }
        array
    });
    let bound: [Vec<_>; 5] = std::array::from_fn(|at| {
        let flat = gl.texture(PIPE_TEXTURE_2D, format, [2, 2, 1], 2, 0);
        gl.write(
            &flat,
            0,
            [0, 0, 0, 2, 2, 1],
            &Way::Plain.texel(at).repeat(4),
            8,
        );
        gl.write(&flat, 1, [0, 0, 0, 1, 1, 1], &Way::Bias.texel(at), 4);
        let whole = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_R8G8B8A8_UINT, [2, 2, 1], 1, 0);
        gl.write(&whole, 0, [0, 0, 0, 2, 2, 1], &[1; 16], 8);
        let made = WAYS.map(|way| {
            let (texture, of, levels, last) = match way {
                Way::Samples => (&samples[at], PIPE_TEXTURE_2D_ARRAY, [0, 0], LAYERS[at] - 1),
                Way::Whole => (&whole, PIPE_TEXTURE_2D, [0, 0], 0),
                _ => (&flat, PIPE_TEXTURE_2D, [0, 1], 0),
            };
            let format = texture.template.format.0;
            let channels = if way == Way::Turned {
                TURNED[at]
            } else {
                PLAIN
            };
            let mut state = plain_sampler();
            match way {
                Way::Border => {
                    state.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
                    state.border_color = way.texel(at).map(|v| (f32::from(v) / 255.0).to_bits());
                }
                Way::Bias => state.lod_bias = 1.0,
                // Past the edge of a texture of integers, its border.
                Way::Whole => {
                    state.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
                    let border = way.texel(at).map(u32::from);
                    (state.border_color, state.border_color_is_integer) = (border, 1);
                }
                _ => {}
            }
            let sampler = gl.context.create_sampler_state(&state).expect("a sampler");
            (
                view_of(gl, texture, (of, format), levels, [0, last], channels),
                sampler,
            )
        });
        made.into_iter().collect()
    });
    let targets = [(); 2].map(|()| {
        gl.texture(
            PIPE_TEXTURE_2D,
            PIPE_FORMAT_R32G32B32A32_UINT,
            [SIDE, SIDE, 1],
            1,
            0,
        )
    });
    gl.framebuffer(&[&targets[0], &targets[1]], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(3);
    let drawn_with = |tessellated: bool, geometric: bool, reads: &[Vec<Way>; 5]| {
        let present = [true, tessellated, tessellated, geometric, true];
        let [vertex, control, evaluation, geometry, fragment] = reading(present, reads);
        gl.program(&Sources {
            vertex: Some(&vertex),
            control: tessellated.then_some(control.as_str()),
            evaluation: tessellated.then_some(evaluation.as_str()),
            geometry: geometric.then_some(geometry.as_str()),
            fragment: Some(&fragment),
            ..Sources::default()
        });
        for (at, stage) in STAGES.into_iter().enumerate() {
            let of = |way: &Way| &bound[at][*way as usize];
            let samplers: Vec<_> = reads[at].iter().map(|way| Some(&of(way).1)).collect();
            let views: Vec<_> = reads[at].iter().map(|way| Some(&of(way).0)).collect();
            let count = views.len() as u32;
            gl.context.bind_sampler_states(stage, 0, &samplers);
            gl.context
                .set_sampler_views(stage, 0, count, WAYS.len() as u32 - count, Some(&views));
        }
        for target in &targets {
            gl.write(target, 0, [0, 0, 0, SIDE, SIDE, 1], &[7; 256], 64);
        }
        let mode = if tessellated {
            P::MESA_PRIM_PATCHES
        } else {
            P::MESA_PRIM_TRIANGLES
        };
        gl.draw(&drawn(mode), &[(0, 3, 0)]);
        targets.each_ref().map(|target| gl.texels(target, 0, 0, 16))
    };
    for (tessellated, geometric) in [(false, false), (true, false), (false, true), (true, true)] {
        let present = [true, tessellated, tessellated, geometric, true];
        // Not built, and refused by name: the constants a border or a bias needs, in a control or a geometry program, and in what
        // draws a tessellated patch without one.
        let refuses = |at: usize| at == 1 || at == 3 || at != 0 && tessellated && !geometric;
        let reads = std::array::from_fn(|at| {
            let ways = WAYS.iter().copied();
            let refused = |way: &Way| refuses(at) && matches!(way, Way::Border | Way::Bias);
            let mut ways: Vec<_> = ways.filter(|way| present[at] && !refused(way)).collect();
            // At no slot do all stages see alike.
            let count = ways.len().max(1);
            ways.rotate_left(at % count);
            ways
        });
        let [first, second] = drawn_with(tessellated, geometric, &reads);
        let mut words = vec![0; 4 * 2 * SIDE as usize];
        for (at, ways) in reads.iter().enumerate() {
            for way in ways {
                words[WAYS.len() * at + *way as usize] = u32::from_le_bytes(way.texel(at));
            }
        }
        let row = |half: &[u32]| {
            let row: Vec<u8> = half.iter().flat_map(|w| w.to_le_bytes()).collect();
            row.repeat(SIDE as usize)
        };
        let what = format!("tessellated {tessellated}, geometry {geometric}");
        assert_eq!(first, row(&words[..16]), "{what}");
        assert_eq!(second, row(&words[16..]), "{what}, later");
        for at in (0..5).filter(|&at| present[at] && refuses(at)) {
            for way in [Way::Border, Way::Bias] {
                let mut reads: [Vec<Way>; 5] = Default::default();
                reads[at] = vec![Way::Plain, way];
                let kept = drawn_with(tessellated, geometric, &reads);
                assert_eq!(kept, [[7; 256]; 2], "{what}: {way:?} in {at}");
            }
        }
        let status = gl.driver.shared.backend().status();
        assert_eq!(status, DeviceStatus::Ok, "{what}");
    }
}

/// How many primitives were made while `draw` ran.
fn made<B: HostWindows>(gl: &Gl<B>, draw: impl FnOnce()) -> u64 {
    gl.counted(values::QueryType::PIPE_QUERY_PRIMITIVES_GENERATED, draw)
}

/// The programs that cut a patch of one vertex as `domain` says, by the levels [`levels`] sets.
fn cut(domain: &str) -> [String; 2] {
    [
        "#version 400
layout(vertices = 1) out;
layout(std140) uniform Levels { vec4 outer; vec4 inner; };
void main() {
    gl_out[gl_InvocationID].gl_Position = gl_in[0].gl_Position;
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = inner.x;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = outer[i];
}"
        .into(),
        format!(
            "#version 400
layout({domain}) in;
void main() {{ gl_Position = vec4(gl_TessCoord.xy * 2.0 - 1.0, 0.0, 1.0); }}"
        ),
    ]
}

/// Sets the levels a patch is cut by.
fn levels<B: HostWindows>(gl: &Gl<B>, inner: u32, outer: [u32; 4]) {
    let [a, b, c, d] = outer.map(|level| level as f32);
    let bytes = floats(&[a, b, c, d, inner as f32, 0.0, 0.0, 0.0]);
    // Slot 0 is what Mesa keeps loose uniforms in, where a program has any.
    for slot in [0, 1] {
        let held = ConstantBuffer {
            buffer: None,
            buffer_offset: 0,
            buffer_size: bytes.len() as u32,
            user_buffer: Some(&bytes),
        };
        gl.context.set_constant_buffer(STAGES[1], slot, Some(&held));
    }
}

/// A patch makes the primitives its levels name (OpenGL 4.6, 11.2.2): two triangles a square of a grid, one triangle where every
/// level is one, a line a segment of each row, and in point mode a point where the grid has a corner; as many again for each
/// other patch, instance and range, and none where a level is nought.
fn patches_make_the_primitives_their_levels_name<B: HostWindows>(gl: &Gl<B>) {
    type Cut = (u32, [u32; 4], u64);
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(2);
    let domains: [(&str, &[Cut]); 5] = [
        (
            "quads",
            &[(3, [3; 4], 18), (1, [1; 4], 2), (3, [3, 0, 3, 3], 0)],
        ),
        ("quads, point_mode", &[(3, [3; 4], 16)]),
        (
            "triangles",
            &[(1, [1; 4], 1), (1, [0, 1, 1, 1], 0), (1, [1, 1, 1, 0], 1)],
        ),
        ("triangles, point_mode", &[(1, [1; 4], 3)]),
        ("isolines", &[(9, [2, 5, 0, 0], 10), (9, [0, 5, 1, 1], 0)]),
    ];
    for (domain, cuts) in domains {
        let [control, evaluation] = cut(domain);
        gl.program(&Sources {
            vertex: Some("#version 400\nvoid main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); }"),
            control: Some(&control),
            evaluation: Some(&evaluation),
            fragment: Some(WHITE),
            ..Sources::default()
        });
        for &(inner, outer, each) in cuts {
            levels(gl, inner, outer);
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
                    made(gl, || gl.draw(&info, &ranges)),
                    each * patches,
                    "{domain}, {inner} and {outer:?}, {ranges:?} {instances} times"
                );
            }
        }
        // No other primitive is drawn through these programs.
        assert_eq!(
            made(gl, || gl.draw(&drawn(P::MESA_PRIM_TRIANGLES), &[(0, 6, 0)])),
            0
        );
    }
    gl.ok();
}

/// What the driver makes of a program for a draw through later stages has a key that no other program's has, by which a device may
/// keep what it makes of it in turn.
fn what_is_made_of_each_program_has_a_key_of_its_own<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.context.set_patch_vertices(1);
    let places = gl.buffer(&corners());
    let attribute: &[(u8, u16, u32, u32)] = &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)];
    // Two of every stage, of one text but for a number: with an attribute the vertex program fetches, and with none.
    for (n, fetches) in [(1, true), (2, true), (3, false), (4, false)] {
        let vertex = match fetches {
            true => format!(
                "#version 410\nlayout(location = 0) in vec2 at;\nvoid main() {{ gl_Position = vec4(at, 0.0, 1.0) * {n}.5; }}"
            ),
            false => {
                format!("#version 410\nvoid main() {{ gl_Position = vec4(0.0, 0.0, 0.0, {n}.5); }}")
            }
        };
        match fetches {
            true => gl.vertices(&[(&places, 0, 8)], attribute),
            false => gl.vertices(&[], &[]),
        }
        let [control, evaluation] = cut("quads");
        let control = control.replace(
            "gl_in[0].gl_Position",
            &format!("gl_in[0].gl_Position * {n}.5"),
        );
        let evaluation = evaluation.replace("* 2.0", &format!("* {n}.5"));
        let geometry = |of: &str| {
            format!(
                "#version 410
layout({of}) in;
layout(points, max_vertices = 1) out;
void main() {{ gl_Position = gl_in[0].gl_Position * {n}.5; EmitVertex(); }}"
            )
        };
        levels(gl, 1, [1; 4]);
        for (mode, tessellated, geometry) in [
            (P::MESA_PRIM_POINTS, false, Some(geometry("points"))),
            (P::MESA_PRIM_PATCHES, true, None),
            (P::MESA_PRIM_PATCHES, true, Some(geometry("triangles"))),
        ] {
            gl.program(&Sources {
                vertex: Some(&vertex),
                control: tessellated.then_some(control.as_str()),
                evaluation: tessellated.then_some(evaluation.as_str()),
                geometry: geometry.as_deref(),
                fragment: Some(WHITE),
                ..Sources::default()
            });
            gl.draw(&drawn(mode), &[(0, 1, 0)]);
        }
    }
    let set = gl.context.set.borrow();
    let made = set.programs.staged_keys();
    let mut owners = std::collections::HashMap::new();
    for (program, keys) in &made {
        for key in keys {
            assert_ne!(*key, [0; 32]);
            let owner = owners.entry(*key).or_insert(*program);
            assert_eq!(owner, program, "two programs of one key");
        }
    }
    // Four vertex, four control and four evaluation programs, and eight geometry programs, or more of a text linked with others.
    let programs: std::collections::HashSet<_> = made.iter().map(|(program, _)| *program).collect();
    assert!(programs.len() >= 20, "{}", programs.len());
    drop(set);
    gl.ok();
}

/// A geometry program after a tessellated patch is given each primitive made of it, numbered by its patch, and what it makes is
/// drawn and counted.
fn primitives_of_patches_reach_a_geometry_program<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    // A square of a grid of four by four, made twice over by two triangles, adds a tenth twice to its middle's pixel in the
    // patch's channel.
    let [control, evaluation] = cut("quads");
    levels(gl, 4, [4; 4]);
    let geometry = "#version 400
layout(triangles) in;
layout(points, max_vertices = 1) out;
flat out vec4 told;
void main() {
    vec2 low = min(min(gl_in[0].gl_Position.xy, gl_in[1].gl_Position.xy), gl_in[2].gl_Position.xy);
    gl_Position = vec4(low + 0.25, 0.0, 1.0);
    told = 0.1 * vec4(gl_PrimitiveIDIn == 0, gl_PrimitiveIDIn == 1, gl_PrimitiveIDIn == 2, 1.0);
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
    for (patches, texel) in [(1, [51, 0, 0, 51]), (3, [51, 51, 51, 153])] {
        filled(gl, &target, [0; 4]);
        let count = made(gl, || {
            gl.draw(&drawn(P::MESA_PRIM_PATCHES), &[(0, patches, 0)])
        });
        assert_eq!(count, 32 * u64::from(patches));
        let got = gl.texels(&target, 0, 0, 4);
        // A tenth rounds twice a patch, by half a step each.
        for (got, want) in got.iter().zip(texel.repeat(16)) {
            assert!(got.abs_diff(want) <= 3, "{patches}: {got}, not {want}");
        }
    }
    gl.ok();
}
