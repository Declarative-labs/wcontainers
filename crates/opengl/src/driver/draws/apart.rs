//! What each stage reads and what each target takes is its own, among stages and targets no two of which are given alike.

use super::contexts::beside;
use super::kept::{bind, bound_now, dispatched, named};
use super::seen::image;
use super::settings::near;
use super::*;
use crate::stage::Stage;
use values::MesaPrim as P;

on_each_device! {
    ;
    each_stage_reads_constants_storage_and_an_image_of_its_own
    each_target_takes_its_own_blend_and_channels_where_it_lies
    each_target_is_cleared_to_its_own_colour_where_it_lies
    each_stages_border_is_bound_where_it_is_read;
    each_stages_border_is_bound_where_it_is_read
}

/// What a stage reads, a word each: a loose uniform, a block of them, and a block of storage or an image.
const KINDS: usize = 4;
const STORED: usize = 2;
const SEEN: usize = 3;

/// The word stage `at` reads of `kind`, of no other stage nor kind.
fn word(at: usize, kind: usize) -> u32 {
    1000 * (at as u32 + 1) + 100 * kind as u32 + 7
}

/// What stage `at` declares to read its words from, those of `kind` or not: each in the slot every other stage has its own in.
fn declared(at: usize, kind: usize) -> String {
    let (last, read) = match kind {
        STORED => (
            format!("layout(std430, binding = 0) buffer Stored{at} {{ uint stored{at}[8]; }};"),
            format!("stored{at}[3], 0u"),
        ),
        _ => (
            format!("layout(r32ui, binding = 0) readonly uniform uimage2D seen{at};"),
            format!("0u, imageLoad(seen{at}, ivec2(0)).x"),
        ),
    };
    format!(
        "#version 430
uniform uvec4 loose{at};
layout(std140) uniform Block{at} {{ uvec4 held{at}; }};
{last}
uvec4 own() {{ return uvec4(loose{at}.y, held{at}.z, {read}); }}
"
    )
}

/// The programs of the stages `present` of a draw, each of which adds what it reads to what the ones before it did; the fragment program
/// writes the words of the stage as far across as a pixel lies.
fn adding(present: [bool; 5], kind: usize) -> [String; 5] {
    let told = |way: &str, name: &str| format!("{way} Told {{ flat uvec4 words[5]; }} {name};\n");
    let passed = |to: &str, from: &str| {
        format!("    for (int n = 0; n < 5; n++) {to}.words[n] = {from}.words[n];\n")
    };
    let mut programs = [
        format!(
            "{}{}void main() {{
    for (int n = 0; n < 5; n++) give.words[n] = uvec4(0u);
    give.words[0] = own();
    gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 4.0 - 1.0, 0.0, 1.0);
}}",
            declared(0, kind),
            told("out", "give"),
        ),
        format!(
            "{}layout(vertices = 3) out;
{}{}void main() {{
{}    give[gl_InvocationID].words[1] = own();
    gl_out[gl_InvocationID].gl_Position = gl_in[gl_InvocationID].gl_Position;
    gl_TessLevelOuter[0] = gl_TessLevelOuter[1] = gl_TessLevelOuter[2] = gl_TessLevelInner[0] = 1.0;
}}",
            declared(1, kind),
            told("in", "from[]"),
            told("out", "give[]"),
            passed("give[gl_InvocationID]", "from[gl_InvocationID]"),
        ),
        format!(
            "{}layout(triangles, equal_spacing, ccw) in;
{}{}void main() {{
{}    give.words[2] = own();
    vec3 c = gl_TessCoord;
    gl_Position = c.x * gl_in[0].gl_Position + c.y * gl_in[1].gl_Position + c.z * gl_in[2].gl_Position;
}}",
            declared(2, kind),
            told("in", "from[]"),
            told("out", "give"),
            passed("give", "from[0]"),
        ),
        format!(
            "{}layout(triangles) in;
layout(triangle_strip, max_vertices = 3) out;
{}{}void main() {{
    for (int i = 0; i < 3; i++) {{
{}    give.words[3] = own();
    gl_Position = gl_in[i].gl_Position;
    EmitVertex();
    }}
}}",
            declared(3, kind),
            told("in", "from[]"),
            told("out", "give"),
            passed("give", "from[i]"),
        ),
        format!(
            "{}{}layout(location = 0) out uvec4 first; layout(location = 1) out uvec4 last;
void main() {{
    first = from.words[int(gl_FragCoord.x)];
    last = own();
}}",
            declared(4, kind),
            told("in", "from"),
        ),
    ];
    for (program, _) in programs.iter_mut().zip(present).filter(|(_, p)| !p) {
        program.clear();
    }
    programs
}

/// Every stage, the graphics ones among any others and a dispatch, reads the constants, the storage and the image bound to it, at slots at
/// which every other stage has others.
fn each_stage_reads_constants_storage_and_an_image_of_its_own<B: HostWindows>(gl: &Gl<B>) {
    // The programs' first run, as the tests' compiler numbers their blocks of storage, is refused, by a context of its own.
    let own = beside(gl);
    own.vertices(&[], &[]);
    own.context.set_patch_vertices(3);
    let stages = [
        Stage::Vertex,
        Stage::TessControl,
        Stage::TessEvaluation,
        Stage::Geometry,
        Stage::Fragment,
        Stage::Compute,
    ];
    let holding = |at: usize, kind: usize, place: usize| {
        // The words beside the one read say so.
        let mut words = [5u32; 4];
        words[place] = word(at, kind);
        words.map(u32::to_le_bytes).concat()
    };
    let numbers = |size: u32| {
        let format = PIPE_FORMAT_R32_UINT;
        let mut template = template_of(PIPE_TEXTURE_2D, [size, 1, 1], 1, format);
        template.bind = PIPE_BIND_SHADER_IMAGE;
        Arc::new(own.driver.resource_create(&template).expect("a texture"))
    };
    let (mut buffers, mut images) = (Vec::new(), Vec::new());
    for (at, stage) in stages.into_iter().enumerate() {
        let slot = named(stage);
        for (index, place) in [1, 2].into_iter().enumerate() {
            let bytes = holding(at, index, place);
            let held = ConstantBuffer {
                buffer: None,
                buffer_offset: 0,
                buffer_size: bytes.len() as u32,
                user_buffer: Some(&bytes),
            };
            own.context
                .set_constant_buffer(slot, index as u32, Some(&held));
        }
        let stored = own.buffer(&[holding(at, STORED, 3), vec![0; 16]].concat());
        let range = [ShaderBuffer {
            buffer: Some(&stored),
            buffer_offset: 0,
            buffer_size: 32,
        }];
        own.context.set_shader_buffers(slot, 0, 1, Some(&range), 0);
        buffers.push(stored);
        let picture = numbers(1);
        let texel = word(at, 3).to_le_bytes();
        own.write(&picture, 0, [0, 0, 0, 1, 1, 1], &texel, 4);
        let seen = image(&picture, PIPE_FORMAT_R32_UINT, (0, 0), [0, 0]);
        own.context.set_shader_images(slot, 0, 1, 0, Some(&[seen]));
        images.push(picture);
    }
    // A stage reads one of its storage and its image.
    let words = |at: usize, read: usize| -> [u32; KINDS] {
        std::array::from_fn(|kind| {
            if kind < STORED || kind == read {
                word(at, kind)
            } else {
                0
            }
        })
    };
    let targets = [(); 2].map(|()| {
        let format = PIPE_FORMAT_R32G32B32A32_UINT;
        own.texture(PIPE_TEXTURE_2D, format, [4, 1, 1], 1, 0)
    });
    own.framebuffer(&[&targets[0], &targets[1]], None);
    let chains = [(false, false), (true, false), (false, true), (true, true)];
    for (kind, (tessellated, geometric)) in [STORED, SEEN]
        .into_iter()
        .flat_map(|kind| chains.map(|c| (kind, c)))
    {
        let present = [true, tessellated, tessellated, geometric, true];
        let [vertex, control, evaluation, geometry, fragment] = adding(present, kind);
        own.program(&Sources {
            vertex: Some(&vertex),
            control: tessellated.then_some(control.as_str()),
            evaluation: tessellated.then_some(evaluation.as_str()),
            geometry: geometric.then_some(geometry.as_str()),
            fragment: Some(&fragment),
            ..Sources::default()
        });
        let mode = match tessellated {
            true => P::MESA_PRIM_PATCHES,
            false => P::MESA_PRIM_TRIANGLES,
        };
        // One is made for the later stages, or without them, once the ones before it are.
        for _ in 0..4 {
            own.draw(&drawn(mode), &[(0, 3, 0)]);
            if kind == STORED {
                own.context.set.borrow_mut().programs.blocks_after_images(0);
            }
        }
        for target in &targets {
            own.write(target, 0, [0, 0, 0, 4, 1, 1], &[7; 64], 64);
        }
        own.draw(&drawn(mode), &[(0, 3, 0)]);
        let bytes = |words: [[u32; KINDS]; 4]| -> Vec<u8> {
            words
                .as_flattened()
                .iter()
                .flat_map(|w| w.to_le_bytes())
                .collect()
        };
        let read = |at: usize| {
            if present[at] {
                words(at, kind)
            } else {
                [0; KINDS]
            }
        };
        let what = format!("{kind}, tessellated {tessellated}, a geometry program {geometric}");
        let got = own.texels(&targets[0], 0, 0, 16);
        assert_eq!(got, bytes(std::array::from_fn(read)), "{what}");
        let got = own.texels(&targets[1], 0, 0, 16);
        assert_eq!(
            got,
            bytes([words(4, kind); 4]),
            "{what}, the fragment program"
        );
    }
    let slot = named(Stage::Compute);
    let told = numbers(KINDS as u32);
    let picture = image(&told, PIPE_FORMAT_R32_UINT, (0, 0), [0, 0]);
    own.context
        .set_shader_images(slot, 1, 1, 0, Some(&[picture]));
    // A dispatch tells what it reads after what its storage holds, or in another image.
    for (kind, telling, told_by) in [
        (STORED, "", "stored5[4 + n] = read[n]"),
        (
            SEEN,
            "layout(r32ui, binding = 1) writeonly uniform uimage2D told;",
            "imageStore(told, ivec2(n, 0), uvec4(read[n]))",
        ),
    ] {
        own.program(&Sources {
            compute: Some(&format!(
                "{}layout(local_size_x = 1) in;
{telling}
void main() {{
    uvec4 read = own();
    for (int n = 0; n < 4; n++) {told_by};
}}",
                declared(5, kind)
            )),
            ..Sources::default()
        });
        dispatched(&own);
        if kind == STORED {
            own.context.set.borrow_mut().programs.blocks_after_images(0);
        }
        dispatched(&own);
        let got = match kind {
            STORED => super::operations::words(&own, &buffers[5])[4..].to_vec(),
            _ => {
                let texels = own.texels(&told, 0, 0, 4);
                let words = texels.as_chunks::<4>().0.iter();
                words.map(|w| u32::from_le_bytes(*w)).collect()
            }
        };
        assert_eq!(got, words(5, kind), "{kind}, a dispatch");
    }
    let status = own.driver.shared.backend().status();
    assert_eq!(status, DeviceStatus::Ok);
    for stage in stages {
        own.context.set_shader_images(named(stage), 0, 0, 2, None);
        own.context.set_shader_buffers(named(stage), 0, 1, None, 0);
    }
    own.context.destroy();
}

/// Four textures and the level and layer of each that is a target of four pixels a side, no two alike.
fn places<B: HostWindows>(gl: &Gl<B>) -> [(Held<B>, u32, u32); 4] {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    [
        (PIPE_TEXTURE_2D, [4, 4, 1], 0, 0),
        (PIPE_TEXTURE_2D, [8, 8, 1], 1, 0),
        (PIPE_TEXTURE_2D_ARRAY, [4, 4, 4], 0, 2),
        (PIPE_TEXTURE_2D_ARRAY, [16, 16, 3], 2, 1),
    ]
    .map(|(target, size, level, layer)| (gl.texture(target, format, size, 3, 0), level, layer))
}

/// Fills every level and layer of `places` with `texel`, and has them drawn into where they say.
fn attached<B: HostWindows>(gl: &Gl<B>, places: &[(Held<B>, u32, u32); 4], texel: [u8; 4]) {
    for (texture, ..) in places {
        let [width, layers] = [texture.template.width0, texture.template.array_size.into()];
        for level in 0..3 {
            let side = width >> level;
            for layer in 0..layers {
                let texels = texel.repeat((side * side) as usize);
                gl.write(
                    texture,
                    level,
                    [0, 0, layer, side, side, 1],
                    &texels,
                    4 * side,
                );
            }
        }
    }
    let surface = |place: Option<&'_ (Held<B>, u32, u32)>| Surface {
        reference: Reference { count: 0 },
        format: place.map_or(values::Format(PIPE_FORMAT_NONE), |p| p.0.template.format),
        nr_samples: 0,
        first_layer: place.map_or(0, |p| p.2),
        last_layer: place.map_or(0, |p| p.2),
        level: place.map_or(0, |p| p.1),
        texture: None,
    };
    let mut cbufs: [Surface<'_, Resource<B>>; 8] = std::array::from_fn(|n| surface(places.get(n)));
    for (cbuf, place) in cbufs.iter_mut().zip(places) {
        cbuf.texture = Some(&place.0);
    }
    gl.context.set_framebuffer_state(&FramebufferState {
        width: SIDE,
        height: SIDE,
        layers: 1,
        samples: 0,
        nr_cbufs: 4,
        pls_enabled: false,
        downscale_cbufs: false,
        _pad: 0,
        viewmask: 0,
        cbufs,
        zsbuf: surface(None),
        resolve: None,
    });
}

/// Of each of `places` the target holds `texels` alone, its own, and everything beside it `texel`.
fn held<B: HostWindows>(
    gl: &Gl<B>,
    places: &[(Held<B>, u32, u32); 4],
    texels: [[u8; 4]; 4],
    texel: [u8; 4],
    what: &str,
) {
    for (n, (texture, at, of)) in places.iter().enumerate() {
        let [width, layers] = [texture.template.width0, texture.template.array_size.into()];
        for level in 0..3 {
            for layer in 0..layers {
                let own = (level, layer) == (*at, *of);
                let texel = if own { texels[n] } else { texel };
                let side = (width >> level) as usize;
                let what = format!("{what}: target {n}, level {level}, layer {layer}");
                near(
                    &gl.texels(texture, level, layer, 4),
                    &texel.repeat(side * side),
                    &what,
                );
            }
        }
    }
}

/// Each of four targets takes what the program gives it by the blend, the equation and the channels of its own, in the level and the layer
/// it is.
fn each_target_takes_its_own_blend_and_channels_where_it_lies<B: HostWindows>(gl: &Gl<B>) {
    let places = places(gl);
    super::settings::over(
        gl,
        "0.0",
        "#version 330
layout(location = 0) out vec4 a; layout(location = 1) out vec4 b;
layout(location = 2) out vec4 c; layout(location = 3) out vec4 d;
void main() { a = vec4(0.2); b = vec4(0.4); c = vec4(0.6); d = vec4(0.8); }",
    );
    let [one, zero, held_colour] = [
        PIPE_BLENDFACTOR_ONE,
        PIPE_BLENDFACTOR_ZERO,
        PIPE_BLENDFACTOR_DST_COLOR,
    ]
    .map(values::Blendfactor);
    let all = PIPE_MASK_RGBA;
    // The equation, the source's factor and what is held's, the channels written, and the channel a target then holds of 100 held:
    // the sum, what is drawn, what is drawn less what is held, and their product.
    let rules = [
        (PIPE_BLEND_ADD, one, one, all & !PIPE_MASK_A, 151),
        (PIPE_BLEND_ADD, one, zero, all & !PIPE_MASK_R, 102),
        (PIPE_BLEND_SUBTRACT, one, one, all & !PIPE_MASK_G, 53),
        (PIPE_BLEND_ADD, held_colour, zero, all & !PIPE_MASK_B, 80),
    ];
    let channels = [PIPE_MASK_R, PIPE_MASK_G, PIPE_MASK_B, PIPE_MASK_A];
    let texels =
        rules.map(|(.., mask, value)| channels.map(|m| if mask & m == 0 { 100 } else { value }));
    gl.blend_of(|state| {
        state.independent_blend_enable = 1;
        for (rt, (equation, source, held, mask, _)) in state.rt.iter_mut().zip(rules) {
            rt.blend_enable = 1;
            (rt.rgb_func, rt.alpha_func, rt.colormask) = (equation, equation, mask);
            (rt.rgb_src_factor, rt.alpha_src_factor) = (source, source);
            (rt.rgb_dst_factor, rt.alpha_dst_factor) = (held, held);
        }
    });
    attached(gl, &places, [100; 4]);
    super::settings::square(gl);
    held(gl, &places, texels, [100; 4], "drawn");
    // The programs' outputs alone, once the first program of them is bound again beside another.
    let first = bound_now(gl);
    super::settings::over(gl, "0.0", WHITE);
    bind(gl, &first, Stage::Fragment);
    attached(gl, &places, [100; 4]);
    super::settings::square(gl);
    held(gl, &places, texels, [100; 4], "drawn again");
    gl.ok();
}

/// Each of four targets is cleared to the colour given for it, in the level and the layer it is, and stays as it was where none is.
fn each_target_is_cleared_to_its_own_colour_where_it_lies<B: HostWindows>(gl: &Gl<B>) {
    let places = places(gl);
    let colours: [[u8; 4]; 4] = std::array::from_fn(|n| {
        let k = n as u8;
        [10 + k, 60 + 10 * k, 120 - 7 * k, 200 + 3 * k]
    });
    // Every set of them, one after another within one pass.
    for named in 0..16u32 {
        attached(gl, &places, [100; 4]);
        for (n, colour) in colours
            .iter()
            .enumerate()
            .filter(|(n, _)| named >> n & 1 != 0)
        {
            let colour = colour.map(|v| (f32::from(v) / 255.0).to_bits());
            gl.context
                .clear(PIPE_CLEAR_COLOR0 << n, 0, 0, None, &colour, 0.0, 0);
        }
        let texels = std::array::from_fn(|n| match named >> n & 1 {
            0 => [100; 4],
            _ => colours[n],
        });
        held(gl, &places, texels, [100; 4], &format!("{named:#b}"));
    }
    gl.ok();
}

/// Each stage applies the border of its own sampler where the device keeps none, by words bound where that stage reads them.
fn each_stages_border_is_bound_where_it_is_read<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let texture = gl.texture(PIPE_TEXTURE_2D, format, [1, 1, 1], 1, 0);
    gl.write(&texture, 0, [0, 0, 0, 1, 1, 1], &[0; 4], 4);
    let of = (PIPE_TEXTURE_2D, format);
    let view = super::stages::view_of(gl, &texture, of, [0, 0], [0, 0], super::stages::PLAIN);
    let stages = [
        (
            values::MesaShaderStage::MESA_SHADER_VERTEX,
            [0.2f32, 0.0, 0.4, 0.0],
        ),
        (
            values::MesaShaderStage::MESA_SHADER_FRAGMENT,
            [0.0, 0.6, 0.0, 0.8],
        ),
    ];
    for (stage, colour) in stages {
        let mut state = super::stages::plain_sampler();
        state.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
        state.border_color = colour.map(f32::to_bits);
        let sampler = gl.context.create_sampler_state(&state).expect("a sampler");
        gl.context.bind_sampler_states(stage, 0, &[Some(&sampler)]);
        gl.context
            .set_sampler_views(stage, 0, 1, 0, Some(&[Some(&view)]));
    }
    // Each stage names a place past the edge.
    gl.program(&Sources {
        vertex: Some(
            "#version 430
uniform sampler2D own;
flat out vec4 told;
void main() {
    told = textureLod(own, vec2(-1.0, 0.5), 0.0);
    gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 4.0 - 1.0, 0.0, 1.0);
}",
        ),
        fragment: Some(
            "#version 430
uniform sampler2D other;
flat in vec4 told;
layout(location = 0) out vec4 o;
void main() { o = told + textureLod(other, vec2(2.0, 0.5), 0.0); }",
        ),
        ..Sources::default()
    });
    gl.draw(&drawn(P::MESA_PRIM_TRIANGLES), &[(0, 3, 0)]);
    let want = [51, 153, 102, 204].repeat(16);
    near(&gl.texels(&target, 0, 0, 4), &want, "each border");
    for (stage, _) in stages {
        gl.context.set_sampler_views(stage, 0, 0, 1, None);
    }
    gl.ok();
}
