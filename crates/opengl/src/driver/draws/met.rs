//! What a program meets that is not what it was written for: attributes of another kind, tests it asks for before it, points of
//! one pixel, targets of samples it reads, blend constants the device has no factor for; and what stays of one deleted.

use super::contexts::beside;
use super::settings::{filled, near, over, square};
use super::stages::{PLAIN, plain_sampler, view_of};
use super::*;
use values::MesaPrim as P;
use wcontainers_gpu::slow::SlowPath;

on_each_device! {
    a_constants_colour_and_alpha_weigh_one_blend
    a_target_of_integers_takes_no_blend;
    attributes_of_another_kind_keep_their_bits
    an_attribute_of_an_odd_place_is_read_beside_one_of_another_kind
    a_second_source_of_any_width_weighs_a_blend
    attributes_by_instance_start_at_the_first_instance
    tests_a_program_asks_for_early_are_refused_where_they_matter
    a_point_of_one_pixel_reads_its_centre
    points_of_several_ranges_are_each_as_large_as_they_say
    a_target_of_samples_is_read_sample_by_sample
    what_was_made_of_a_deleted_program_goes_after_others
    all_made_of_a_deleted_program_goes_from_those_that_live
    a_deleted_dispatch_leaves_the_others
    programs_that_share_their_squares_keep_them
    a_programs_pass_throughs_live_as_long_as_one_that_has_them
}

/// A blend that weighs one colour by the constant's colour and the other by its alpha does so for a constant of two different
/// ones, into one target, of a program that writes its depth as well; into two, a device without a factor of the alpha refuses it where the two differ and blends where they
/// do not.
fn a_constants_colour_and_alpha_weigh_one_blend<B: HostWindows>(gl: &Gl<B>) {
    let [colour, alpha, less] = [
        PIPE_BLENDFACTOR_CONST_COLOR,
        PIPE_BLENDFACTOR_CONST_ALPHA,
        PIPE_BLENDFACTOR_INV_CONST_ALPHA,
    ]
    .map(values::Blendfactor);
    let one = values::Blendfactor(PIPE_BLENDFACTOR_ONE);
    let guilty = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
    let apart = [0.2f32, 0.4, 0.6, 0.5];
    let features = gl.driver.shared.caps.features;
    let both = Some(([0.2, 0.4, 0.6], [0.5; 3]));
    let into_two = both.filter(|_| features.contains(Features::BLEND_CONSTANT_ALPHA));
    let more_ways = || {
        let counts = gl.driver.shared.backend().slow_paths().counts;
        counts[SlowPath::BlendInShader as usize]
    };
    for (targets, constant, source, dest, weights) in [
        // Of the source's half by the constant's colour, and of the target's fifth by its alpha.
        (1, apart, colour, alpha, both),
        (1, apart, alpha, colour, Some(([0.5; 3], [0.2, 0.4, 0.6]))),
        (1, apart, colour, less, both),
        (1, apart, alpha, less, Some(([0.5; 3], [0.5; 3]))),
        (
            1,
            apart,
            colour,
            colour,
            Some(([0.2, 0.4, 0.6], [0.2, 0.4, 0.6])),
        ),
        (2, [0.25; 4], colour, alpha, Some(([0.25; 3], [0.25; 3]))),
        (2, apart, alpha, less, Some(([0.5; 3], [0.5; 3]))),
        (2, apart, colour, alpha, into_two),
    ] {
        let own = beside(gl);
        let made = [(); 2].map(|()| own.target());
        for target in &made {
            filled(&own, target, [50, 50, 50, 100]);
        }
        let drawn: Vec<_> = made.iter().take(targets).collect();
        own.framebuffer(&drawn, None);
        over(
            &own,
            "0.0",
            "#version 330
layout(location = 0) out vec4 first;
layout(location = 1) out vec4 second;
void main() { first = vec4(0.5, 0.5, 0.5, 0.25); second = first; gl_FragDepth = 0.5; }",
        );
        own.blend_of(|state| {
            for rt in &mut state.rt {
                rt.blend_enable = 1;
                (rt.rgb_src_factor, rt.rgb_dst_factor) = (source, dest);
                (rt.alpha_src_factor, rt.alpha_dst_factor) = (one, one);
            }
        });
        own.context.set_blend_color(&BlendColor { color: constant });
        let before = more_ways();
        square(&own);
        // The program gives the alpha only where both are asked for, differ, and the device has no factor of it.
        let gives = targets == 1
            && [source, dest].contains(&colour)
            && source != dest
            && !features.contains(Features::BLEND_CONSTANT_ALPHA);
        assert_eq!(
            more_ways() - before,
            u64::from(gives),
            "{source:?} and {dest:?}"
        );
        let what = format!("{targets} targets, {constant:?}, {source:?} and {dest:?}");
        let texel = |rgb: [f32; 3]| rgb.map(|v| (v * 255.0).round() as u8);
        let want = weights.map(|(s, d): ([f32; 3], [f32; 3])| {
            let [r, g, b] = texel(std::array::from_fn(|c| 0.5 * s[c] + 50.0 / 255.0 * d[c]));
            [r, g, b, 164]
        });
        for (n, target) in made.iter().enumerate() {
            let kept = [50, 50, 50, 100];
            let want = if n < targets {
                want.unwrap_or(kept)
            } else {
                kept
            };
            near(&own.texels(target, 0, 0, 4), &want.repeat(16), &what);
        }
        let status = own.context.get_device_reset_status();
        assert_eq!(status == guilty, weights.is_none(), "{what}");
        own.context.destroy();
    }
    gl.ok();
}

/// A blend says nothing of a target of integers beside one it blends (OpenGL 4.6, 17.3.6).
fn a_target_of_integers_takes_no_blend<B: HostWindows>(gl: &Gl<B>) {
    let numbers = gl.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_R8G8B8A8_UINT,
        [SIDE, SIDE, 1],
        1,
        0,
    );
    for (first, second) in [(&gl.target(), &numbers), (&numbers, &gl.target())] {
        for target in [first, second] {
            filled(gl, target, [100; 4]);
        }
        gl.framebuffer(&[first, second], None);
        let integers = Arc::ptr_eq(first, &numbers);
        let kinds = if integers {
            ["uvec4", "vec4"]
        } else {
            ["vec4", "uvec4"]
        };
        let values = |kind: &str| {
            if kind == "vec4" {
                "vec4(0.2)"
            } else {
                "uvec4(9u)"
            }
        };
        over(
            gl,
            "0.0",
            &format!(
                "#version 330
layout(location = 0) out {} first;
layout(location = 1) out {} second;
void main() {{ first = {}; second = {}; }}",
                kinds[0],
                kinds[1],
                values(kinds[0]),
                values(kinds[1])
            ),
        );
        gl.blend(0xf, true);
        square(gl);
        for (target, of_integers) in [(first, integers), (second, !integers)] {
            let want = if of_integers { [9; 64] } else { [151; 64] };
            assert_eq!(gl.texels(target, 0, 0, 4), want, "integers {of_integers}");
        }
    }
    gl.ok();
}

/// A draw of the target's four pixels of row 0 by points of one pixel, whose vertices are read from `buffers` as `elements` say.
const FOUR_POINTS: &str =
    "gl_Position = vec4((float(gl_VertexID) + 0.5) / 2.0 - 1.0, -0.75, 0.0, 1.0);";

/// Attributes whose streams hold another kind of number than the program reads give it their bits, two of them beside one of
/// the program's own kind, from aligned places and others.
fn attributes_of_another_kind_keep_their_bits<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_R32G32B32A32_UINT,
        [SIDE, SIDE, 1],
        1,
        0,
    );
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(&format!(
            "#version 330
layout(location = 0) in uvec2 first;
layout(location = 1) in vec2 own;
layout(location = 2) in ivec2 second;
flat out uvec4 told;
void main() {{
    {FOUR_POINTS}
    told = uvec4(first.x, uint(own.y), uint(second.x), uint(second.y));
}}"
        )),
        fragment: Some(
            "#version 330
flat in uvec4 told;
layout(location = 0) out uvec4 colour;
void main() { colour = told; }",
        ),
        ..Sources::default()
    });
    for lead in [0u32, 3] {
        let of = |n: u32| [n as f32 + 0.5, n as f32 + 10.0].map(f32::to_bits);
        let vertex = |n: u32| [of(n), of(n + 20), of(n + 40)].concat();
        let mut bytes = vec![0; lead as usize];
        bytes.extend((0..5).flat_map(vertex).flat_map(u32::to_le_bytes));
        bytes.resize(bytes.len().next_multiple_of(4), 0);
        let held = gl.buffer(&bytes);
        let pair = PIPE_FORMAT_R32G32_FLOAT;
        gl.vertices(
            &[(&held, lead, 24)],
            &[
                (0, 0, PIPE_FORMAT_R32G32_SINT, 0),
                (0, 8, pair, 0),
                (0, 16, pair, 0),
            ],
        );
        gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 4, 0)]);
        let got = gl.texels(&target, 0, 0, 16);
        for n in 0..4 {
            let [first, _] = of(n);
            let [x, y] = of(n + 40);
            let want = [first, n + 30, x, y].map(u32::to_le_bytes).concat();
            assert_eq!(got[16 * n as usize..][..16], want, "vertex {n} from {lead}");
        }
    }
    gl.ok();
}

/// Of two attributes one lies at a place no device reads from and is of the program's own kind, and the other lies well and is of
/// another: each is read.
fn an_attribute_of_an_odd_place_is_read_beside_one_of_another_kind<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_R32G32B32A32_UINT,
        [SIDE, SIDE, 1],
        1,
        0,
    );
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(&format!(
            "#version 330
layout(location = 0) in uint own;
layout(location = 1) in uint other;
flat out uvec4 told;
void main() {{ {FOUR_POINTS} told = uvec4(own, other, 3u, 4u); }}"
        )),
        fragment: Some(
            "#version 330
flat in uvec4 told;
layout(location = 0) out uvec4 colour;
void main() { colour = told; }",
        ),
        ..Sources::default()
    });
    let mut bytes = vec![0u8; 3];
    bytes.extend((0..6u32).flat_map(|n| (100 + n).to_le_bytes()));
    bytes.resize(32, 0);
    let odd = gl.buffer(&bytes);
    let even = gl.buffer(&floats(&[0.5, 1.5, 2.5, 3.5, 4.5, 5.5]));
    gl.vertices(
        &[(&odd, 3, 4), (&even, 0, 4)],
        &[
            (0, 0, PIPE_FORMAT_R32_UINT, 0),
            (1, 0, PIPE_FORMAT_R32_FLOAT, 0),
        ],
    );
    gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 4, 0)]);
    let got = gl.texels(&target, 0, 0, 16);
    for n in 0..4u32 {
        let own = [100 + n, (n as f32 + 0.5).to_bits(), 3, 4];
        let want = own.map(u32::to_le_bytes).concat();
        assert_eq!(got[16 * n as usize..][..16], want, "vertex {n}");
    }
    gl.ok();
}

/// A program that gives a blend two colours has the one weighed by the other (OpenGL 4.6, 17.3.6.2), of however many numbers each
/// is: the ones a colour has not are those of an attribute that has them not, noughts and an alpha of one. A colour of whole numbers is
/// the one its bits are, whichever of the two it is.
fn a_second_source_of_any_width_weighs_a_blend<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let [second, rest] = [PIPE_BLENDFACTOR_SRC1_COLOR, PIPE_BLENDFACTOR_INV_SRC1_COLOR];
    let [alpha, none] = [PIPE_BLENDFACTOR_SRC1_ALPHA, PIPE_BLENDFACTOR_ZERO];
    gl.blend_of(|state| {
        for rt in &mut state.rt {
            rt.blend_enable = 1;
            rt.rgb_src_factor = values::Blendfactor(second);
            rt.rgb_dst_factor = values::Blendfactor(rest);
            rt.alpha_src_factor = values::Blendfactor(alpha);
            rt.alpha_dst_factor = values::Blendfactor(none);
        }
    });
    let (colour, weight) = ([1.0f32, 0.8, 0.6, 0.5], [0.2f32, 0.5, 1.0, 0.4]);
    let held = 100.0f32 / 255.0;
    // With no first the program leaves it open, which the driver gives as noughts.
    let widths = (0..=4usize).flat_map(|a| (1..=4usize).map(move |b| ((a, ""), (b, ""))));
    let kinds = [("i", "i"), ("u", ""), ("", "i"), ("u", "u")].map(|(a, b)| ((4, a), (4, b)));
    for ((first, first_kind), (second, second_kind)) in widths.chain(kinds) {
        filled(gl, &target, [100, 100, 100, 0]);
        let kind = |width: usize| ["float", "vec2", "vec3", "vec4"][width - 1];
        let of = |value: [f32; 4], width: usize, of: &str| {
            let numbers: Vec<_> = value[..width].iter().map(|v| format!("{v:?}")).collect();
            let value = format!("{}({})", kind(width), numbers.join(", "));
            match of {
                "i" => format!("floatBitsToInt({value})"),
                "u" => format!("floatBitsToUint({value})"),
                _ => value,
            }
        };
        let (declared, given) = match first {
            0 => Default::default(),
            _ => (
                format!(
                    "layout(location = 0, index = 0) out {first_kind}{} first;",
                    kind(first)
                ),
                format!("first = {};", of(colour, first, first_kind)),
            ),
        };
        over(
            gl,
            "0.0",
            &format!(
                "#version 330
{declared}
layout(location = 0, index = 1) out {second_kind}{} second;
void main() {{ {given} second = {}; }}",
                kind(second),
                of(weight, second, second_kind)
            ),
        );
        square(gl);
        let whole = |value: [f32; 4], width: usize| {
            let none = [0.0, 0.0, 0.0, if width == 0 { 0.0 } else { 1.0 }];
            std::array::from_fn::<f32, 4, _>(|c| if c < width { value[c] } else { none[c] })
        };
        let (a, b) = (whole(colour, first), whole(weight, second));
        let want: [f32; 4] = std::array::from_fn(|c| match c {
            3 => a[3] * b[3],
            _ => a[c] * b[c] + held * (1.0 - b[c]),
        });
        let want = want.map(|v| (v * 255.0).round() as u8).repeat(16);
        let what = format!("{first} {first_kind} and {second} {second_kind}");
        near(&gl.texels(&target, 0, 0, 4), &want, &what);
    }
    // A target of whole numbers takes the first colour's bits, and no blend.
    let words = gl.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_R32G32B32A32_UINT,
        [4, 4, 1],
        1,
        0,
    );
    gl.framebuffer(&[&words], None);
    for (kind, given) in [
        ("vec4", colour.map(f32::to_bits)),
        ("uvec4", [7, 8, 9, u32::MAX]),
    ] {
        gl.write(&words, 0, [0, 0, 0, 4, 4, 1], &[1; 256], 64);
        let numbers = match kind {
            "vec4" => colour.map(|v| format!("{v:?}")),
            _ => given.map(|v| format!("{v}u")),
        };
        over(
            gl,
            "0.0",
            &format!(
                "#version 330
layout(location = 0, index = 0) out {kind} first;
layout(location = 0, index = 1) out {kind} second;
void main() {{ first = {kind}({}); second = {kind}(5); }}",
                numbers.join(", ")
            ),
        );
        square(gl);
        let want = given.map(u32::to_le_bytes).concat().repeat(16);
        assert_eq!(gl.texels(&words, 0, 0, 16), want, "{kind}");
    }
    gl.ok();
}

/// An attribute read once so many instances starts at the draw's first instance, and one a vertex at its vertices, whether the
/// device fetches them or the program does, from a stream no device takes; the instances are numbered from nought.
fn attributes_by_instance_start_at_the_first_instance<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_R32G32B32A32_UINT,
        [SIDE, SIDE, 1],
        1,
        0,
    );
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(
            "#version 330
layout(location = 0) in uint each;
layout(location = 1) in uint pair;
layout(location = 2) in uint own;
flat out uvec4 told;
void main() {
    gl_Position = vec4((vec2(own, each - 100u) + 0.5) / 2.0 - 1.0, 0.0, 1.0);
    told = uvec4(each, pair, own, 7 + gl_InstanceID);
}",
        ),
        fragment: Some(
            "#version 330
flat in uvec4 told;
layout(location = 0) out uvec4 colour;
void main() { colour = told; }",
        ),
        ..Sources::default()
    });
    let word = PIPE_FORMAT_R32_UINT;
    for lead in [0usize, 1] {
        let of = |first: u32| {
            let mut bytes = vec![0; lead];
            bytes.extend((0..12).flat_map(|n| (first + n).to_le_bytes()));
            bytes.resize(bytes.len().next_multiple_of(4), 0);
            gl.buffer(&bytes)
        };
        // Rows start at instance 3: the elements before it are of no row.
        let (each, pair, own) = (of(97), of(200), of(0));
        let from = lead as u32;
        gl.vertices(
            &[(&each, from, 4), (&pair, from, 4), (&own, from, 4)],
            &[(0, 0, word, 1), (1, 0, word, 2), (2, 0, word, 0)],
        );
        gl.write(&target, 0, [0, 0, 0, SIDE, SIDE, 1], &[0; 256], 64);
        let info = DrawInfo {
            start_instance: 3,
            instance_count: 4,
            ..drawn(P::MESA_PRIM_POINTS)
        };
        gl.draw(&info, &[(1, 3, 0)]);
        let mut want = Vec::new();
        for y in 0..4u32 {
            for x in 0..4u32 {
                // Element 3 on of the one, and 3 on of the other every second instance.
                let texel = [100 + y, 203 + y / 2, x, 7 + y];
                want.extend(if x == 0 { [0; 4] } else { texel });
            }
        }
        let want: Vec<u8> = want.into_iter().flat_map(u32::to_le_bytes).collect();
        assert_eq!(gl.texels(&target, 0, 0, 16), want, "from {lead}");
    }
    gl.ok();
}

/// A program that asks for the depth and stencil tests before it runs is drawn where they pass the same before and after it,
/// and refused where they do not: it discards or writes its depth or an image, and a test is made of a target attached. A mask of
/// samples says nothing of a target of one.
fn tests_a_program_asks_for_early_are_refused_where_they_matter<B: HostWindows>(gl: &Gl<B>) {
    let guilty = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
    let discard = "if (pixel.x < 1.0) discard;";
    let (depth, samples) = ("gl_FragDepth = 0.5;", "gl_SampleMask[0] = 1;");
    let stored = "imageStore(p, ivec2(0), uvec4(1u));";
    for (more, attached, depth, stencil, refused) in [
        ("", true, Some(PIPE_FUNC_ALWAYS), None, false),
        (discard, false, Some(PIPE_FUNC_ALWAYS), None, false),
        (discard, true, None, None, false),
        (discard, true, Some(PIPE_FUNC_ALWAYS), None, true),
        (discard, true, None, Some(PIPE_FUNC_ALWAYS), true),
        (depth, true, Some(PIPE_FUNC_ALWAYS), None, true),
        (samples, true, Some(PIPE_FUNC_ALWAYS), None, false),
        (stored, true, Some(PIPE_FUNC_ALWAYS), None, true),
        (stored, true, None, None, false),
    ] {
        let own = beside(gl);
        let target = own.target();
        let both = PIPE_FORMAT_Z32_FLOAT_S8X24_UINT;
        let deep = own.texture(PIPE_TEXTURE_2D, both, [SIDE, SIDE, 1], 1, 0);
        own.framebuffer(&[&target], attached.then_some(&deep));
        own.depth_stencil(depth, stencil);
        let word = PIPE_FORMAT_R32_UINT;
        let mut template = template_of(PIPE_TEXTURE_2D, [1, 1, 1], 1, word);
        template.bind = PIPE_BIND_SHADER_IMAGE;
        let told = Arc::new(own.driver.resource_create(&template).expect("a texture"));
        let image = super::seen::image(&told, word, (0, 0), [0, 0]);
        let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
        own.context
            .set_shader_images(fragment, 0, 1, 0, Some(&[image]));
        over(
            &own,
            "0.0",
            &format!(
                "#version 430
layout(early_fragment_tests) in;
layout(r32ui, binding = 0) writeonly uniform uimage2D p;
in vec2 pixel;
layout(location = 0) out vec4 colour;
void main() {{ {more} colour = vec4(1.0); }}"
            ),
        );
        square(&own);
        let what = format!("{more}, attached {attached}, {depth:?}, {stencil:?}");
        let row = match (refused, more == discard) {
            (true, _) => "....",
            (false, true) => ".###",
            (false, false) => "####",
        };
        assert_eq!(
            own.texels(&target, 0, 0, 4),
            picture([row; 4], [255; 4]),
            "{what}"
        );
        let status = own.context.get_device_reset_status();
        assert_eq!(status == guilty, refused, "{what}");
        own.context.destroy();
    }
    gl.ok();
}

/// A point of one pixel gives its program the coordinate of its centre, and a program the layer nought where nothing names one,
/// among other values the program is given before and after, its face too.
fn a_point_of_one_pixel_reads_its_centre<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some(&format!(
            "#version 330
flat out int before;
out float after;
void main() {{ {FOUR_POINTS} before = 10 * gl_VertexID; after = float(gl_VertexID) / 5.0; }}"
        )),
        fragment: Some(
            "#version 430
flat in int before;
in float after;
layout(location = 0) out vec4 colour;
void main() {
    int front = gl_FrontFacing ? 3 : 0;
    colour = vec4(gl_PointCoord.x, float(before + gl_Layer + front) / 255.0, after, gl_PointCoord.y);
}",
        ),
        ..Sources::default()
    });
    gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 4, 0)]);
    let row: Vec<u8> = (0..4u8)
        .flat_map(|n| [128, 10 * n + 3, 51 * n, 128])
        .collect();
    near(&gl.texels(&target, 0, 0, 4)[..16], &row, "points");
    gl.ok();
}

/// Each range of a draw of sized points draws its own, as large as its vertices say.
fn points_of_several_ranges_are_each_as_large_as_they_say<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.raster_of(|state| state.point_size_per_vertex = 1);
    // Vertex 0 is of two pixels about (1, 1), 5 of one at (3.5, 0.5) and 9 of two about (3, 3).
    gl.program(&Sources {
        vertex: Some(
            "#version 330
void main() {
    vec2 at = gl_VertexID == 0 ? vec2(1.0) : gl_VertexID == 5 ? vec2(3.5, 0.5) : vec2(3.0);
    gl_Position = vec4(at / 2.0 - 1.0, 0.0, 1.0);
    gl_PointSize = gl_VertexID == 5 ? 1.0 : 2.0;
}",
        ),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    gl.draw(
        &drawn(P::MESA_PRIM_POINTS),
        &[(0, 1, 0), (5, 1, 0), (9, 1, 0)],
    );
    let want = picture(["##.#", "##..", "..##", "..##"], [255; 4]);
    assert_eq!(gl.texels(&target, 0, 0, 4), want);
    gl.ok();
}

/// A program that fetches a target of samples is given each sample's own colour, after what an earlier draw left there.
fn a_target_of_samples_is_read_sample_by_sample<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let many = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 4);
    gl.framebuffer(&[&many], None);
    let clear = [0.0f32, 0.0, 0.0, 1.0].map(f32::to_bits);
    gl.context
        .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &clear, 0.0, 0);
    // Two samples of each pixel hold a fifth more red than the other two.
    let shade = |red: &str| {
        format!(
            "#version 330
layout(location = 0) out vec4 colour;
void main() {{ colour = vec4({red}, 0.0, 0.0, 1.0); }}"
        )
    };
    gl.context.set_sample_mask(0b0011);
    over(gl, "0.0", &shade("0.4"));
    square(gl);
    gl.context.set_sample_mask(0b1100);
    over(gl, "0.0", &shade("0.2"));
    square(gl);
    gl.context.set_sample_mask(u32::MAX);
    over(
        gl,
        "0.0",
        "#version 330
#extension GL_EXT_shader_framebuffer_fetch_non_coherent : require
layout(noncoherent, location = 0) inout vec4 colour;
void main() { colour = vec4(colour.r > 0.3 ? 1.0 : 0.0, colour.r, 0.0, 1.0); }",
    );
    square(gl);
    let to = gl.target();
    let whole = area(0, 0, 0, 4, 4, 1);
    gl.context
        .blit(&blit((&many, 0, whole), (&to, 0, whole), PIPE_MASK_RGBA));
    // Half the samples are full of red, and the green is what they held on the average.
    near(
        &gl.texels(&to, 0, 0, 4),
        &[128, 77, 0, 255].repeat(16),
        "resolved",
    );
    gl.ok();
}

/// Deletes `shader` as its stage's programs are.
fn deleted<B: HostWindows>(gl: &Gl<B>, shader: Rc<Shader>) {
    let c = &gl.context;
    match shader.stage {
        Stage::Vertex => c.delete_vs_state(shader),
        Stage::Fragment => c.delete_fs_state(shader),
        Stage::Compute => c.delete_compute_state(shader),
        Stage::Geometry => c.delete_gs_state(shader),
        Stage::TessControl => c.delete_tcs_state(shader),
        Stage::TessEvaluation => c.delete_tes_state(shader),
    }
}

/// All that was made of a program with two others goes when it does, the others living on with their own: of each stage that a draw
/// joins with another.
fn all_made_of_a_deleted_program_goes_from_those_that_live<B: Counted>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    let (vertex, fragment) = (Stage::Vertex as usize, Stage::Fragment as usize);
    let (geometry, evaluation) = (Stage::Geometry as usize, Stage::TessEvaluation as usize);
    let shaders = |gl: &Gl<B>| gl.context.set.borrow().shaders.clone();
    // The programs of number `n`, every stage's text its own.
    gl.raster_of(|state| state.point_size_per_vertex = 1);
    let programs = |n: u32, more: usize, size: &str| {
        let at = format!("vec4(0.1, 0.1, 0.0{n}, 1.0)");
        // Wide points pass on one to three numbers, so that the place in the point goes after another each.
        let values = if size.is_empty() { 0 } else { n % 3 + 1 };
        let each = |line: &dyn Fn(u32) -> String| (0..values).map(line).collect::<String>();
        let given = each(&|k| format!("layout(location = {k}) out vec4 v{k};\n"));
        let gives = |of: &str| each(&|k| format!("v{k} = vec4({of} + {k}); "));
        let taken = each(&|k| format!("layout(location = {k}) in vec4 v{k};\n"));
        let takes = each(&|k| format!(" + v{k}"));
        let (last, before) = match more == geometry {
            true => (String::new(), given.as_str()),
            false => (given.clone(), ""),
        };
        let own = [
            format!(
                "#version 420\n{last}void main() {{ gl_Position = {at}; {size} {} }}",
                if last.is_empty() {
                    String::new()
                } else {
                    gives("gl_VertexID")
                }
            ),
            format!(
                "#version 420\n{taken}layout(location = 0) out vec4 c; void main() {{ c = vec4(0.{n}){takes}; }}"
            ),
            format!(
                "#version 420
layout(points) in;
layout(points, max_vertices = 1) out;
{before}void main() {{ gl_Position = {at}; {size} {} EmitVertex(); }}",
                gives("gl_PrimitiveIDIn")
            ),
            format!(
                "#version 420
layout(vertices = 1) out;
void main() {{
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = {n}.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = {n}.0;
}}"
            ),
            format!(
                "#version 420
layout(quads) in;
void main() {{ gl_Position = vec4(gl_TessCoord.xy, 0.0{n}, 1.0); }}"
            ),
        ];
        gl.program(&Sources {
            vertex: Some(&own[0]),
            fragment: Some(&own[1]),
            geometry: (more == geometry).then_some(own[2].as_str()),
            control: (more == evaluation).then_some(own[3].as_str()),
            evaluation: (more == evaluation).then_some(own[4].as_str()),
            compute: None,
        });
        let mut made = shaders(gl);
        if values != 0 && more != geometry {
            // Compiled apart, as those of separate stages are, or the compiler passes fewer values on.
            for (stage, vertex, fragment) in [
                (vertex, Some(own[0].as_str()), None),
                (fragment, None, Some(own[1].as_str())),
            ] {
                gl.program(&Sources {
                    vertex,
                    fragment,
                    ..Sources::default()
                });
                made[stage] = shaders(gl)[stage].take();
            }
        }
        made
    };
    let bind = |bound: &[Option<Rc<Shader>>]| {
        let c = &gl.context;
        c.bind_vs_state(bound[vertex].as_ref());
        c.bind_fs_state(bound[fragment].as_ref());
        c.bind_gs_state(bound[geometry].as_ref());
        c.bind_tcs_state(bound[Stage::TessControl as usize].as_ref());
        c.bind_tes_state(bound[evaluation].as_ref());
    };
    let none = || bind(&[const { None }; 6]);
    let mut contents = 0u64;
    // As many contents of no program are deleted as are kept, so that every one before them goes.
    let mut others = || {
        let ids = (0..crate::draw::KEPT_DELETED).map(|_| {
            contents += 1;
            let mut id = crate::shaders::ShaderId::default();
            id[..8].copy_from_slice(&contents.to_le_bytes());
            id
        });
        let mut backend = gl.driver.shared.backend();
        let live = gl.driver.shared.live.lock().expect("the live programs");
        let programs = &mut gl.context.set.borrow_mut().programs;
        programs.deleted(&mut *backend, &live, ids.collect());
    };
    let (triangles, points, patches) = (
        P::MESA_PRIM_TRIANGLES,
        P::MESA_PRIM_POINTS,
        P::MESA_PRIM_PATCHES,
    );
    // A size of points makes squares of them.
    let wide = "gl_PointSize = 3.0;";
    for (mode, size, gone, kept) in [
        (points, wide, vertex, fragment),
        (points, wide, fragment, vertex),
        (points, wide, geometry, vertex),
        (triangles, "", vertex, fragment),
        (triangles, "", fragment, vertex),
        (points, "", vertex, geometry),
        (points, "", geometry, vertex),
        (points, "", geometry, fragment),
        (patches, "", vertex, evaluation),
        (patches, "", evaluation, vertex),
        (patches, "", evaluation, fragment),
    ] {
        let more = match mode {
            P::MESA_PRIM_POINTS if [gone, kept].contains(&geometry) => geometry,
            P::MESA_PRIM_PATCHES => evaluation,
            _ => vertex,
        };
        let programs = |n| programs(n, more, size);
        let living = [1, 2, 3].map(programs);
        // Of `own` with each of those that live.
        let with_each = |own: &[Option<Rc<Shader>>]| {
            for partner in &living {
                let mut bound = living[0].clone();
                bound[gone].clone_from(&own[gone]);
                bound[kept].clone_from(&partner[kept]);
                bind(&bound);
                gl.draw(&drawn(mode), &[(0, 3, 0)]);
            }
            none();
        };
        let held = || gl.driver.shared.backend().held_objects();
        with_each(&living[0]);
        let mut theirs = held();
        // The living are made for the values wide points of each number of them pass on, once: only then is what goes all there was more.
        let once = if size.is_empty() { 4..4 } else { 4..7 };
        for n in once.clone().chain(once.end..once.end + 3) {
            let mut own = programs(n);
            with_each(&own);
            for shader in own.iter_mut().filter_map(Option::take) {
                deleted(gl, shader);
            }
            others();
            if once.contains(&n) {
                with_each(&living[0]);
                theirs = held();
                continue;
            }
            let what = format!("stage {gone} of {mode:?} with {kept}, {n}, {size}");
            assert_eq!(held(), theirs, "{what}");
            // What the living drew by is there still.
            with_each(&living[0]);
            assert_eq!(held(), theirs, "{what}, the living drawn again");
        }
        for shader in living.into_iter().flatten().flatten() {
            deleted(gl, shader);
        }
        others();
    }
    gl.ok();
}

/// Programs whose wide points are drawn by one program that makes squares share it until the last of them goes, and it goes with
/// that one: of points that pass on more values and of points that pass on fewer.
fn programs_that_share_their_squares_keep_them<B: Counted>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.raster_of(|state| state.point_size_per_vertex = 1);
    // Wide points that pass on `values` numbers; `n` makes the program one of its own.
    let drawn_wide = |values: usize, n: u32| {
        let each = |line: &dyn Fn(usize) -> String| (0..values).map(line).collect::<String>();
        let vertex = format!(
            "#version 410
{}void main() {{
    gl_Position = vec4(0.1, 0.1, 0.0{n}, 1.0);
    gl_PointSize = 3.0;
{}}}",
            each(&|k| format!("layout(location = {k}) out vec4 v{k};\n")),
            each(&|k| format!("    v{k} = vec4(gl_VertexID + {k});\n")),
        );
        let fragment = format!(
            "#version 410
{}layout(location = 0) out vec4 colour;
void main() {{ colour = vec4({n}){}; }}",
            each(&|k| format!("layout(location = {k}) in vec4 v{k};\n")),
            each(&|k| format!(" + v{k}")),
        );
        gl.program(&Sources {
            vertex: Some(&vertex),
            fragment: Some(&fragment),
            ..Sources::default()
        });
        gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 1, 0)]);
        let c = &gl.context;
        let made = c.set.borrow().shaders.clone();
        c.bind_vs_state(None);
        c.bind_fs_state(None);
        made
    };
    let mut contents = 1u64 << 40;
    let mut gone = |shaders: &mut dyn Iterator<Item = Rc<Shader>>| {
        shaders.for_each(|shader| deleted(gl, shader));
        let others = (0..crate::draw::KEPT_DELETED).map(|_| {
            contents += 1;
            let mut id = crate::shaders::ShaderId::default();
            id[..8].copy_from_slice(&contents.to_le_bytes());
            id
        });
        let mut backend = gl.driver.shared.backend();
        let live = gl.driver.shared.live.lock().expect("the live programs");
        let programs = &mut gl.context.set.borrow_mut().programs;
        programs.deleted(&mut *backend, &live, others.collect());
    };
    let held = || gl.driver.shared.backend().held_objects();
    // What lasts is made at the first.
    let first = drawn_wide(1, 1);
    gone(&mut first.into_iter().flatten());
    let lasting = held();
    for shapes in [[1, 2], [3, 4]] {
        let living = shapes.map(|values| drawn_wide(values, 1));
        let theirs = held();
        for n in 2..5 {
            for values in shapes {
                let own = drawn_wide(values, n);
                gone(&mut own.into_iter().flatten());
                assert_eq!(held(), theirs, "of {values} values, {n}");
            }
        }
        gone(&mut living.into_iter().flatten().flatten());
        assert_eq!(held(), lasting, "of {shapes:?} values, all gone");
    }
    gl.ok();
}

/// A dispatched program's things go with it, and those of one that lives on stay.
fn a_deleted_dispatch_leaves_the_others<B: Counted>(gl: &Gl<B>) {
    // Each program is run for an image of each format, and made for each.
    let formats = [
        PIPE_FORMAT_R32_UINT,
        PIPE_FORMAT_R32G32_UINT,
        PIPE_FORMAT_R32G32B32A32_UINT,
    ];
    let told = formats.map(|format| {
        let mut template = template_of(PIPE_TEXTURE_2D, [1, 1, 1], 1, format);
        template.bind = PIPE_BIND_SHADER_IMAGE;
        Arc::new(gl.driver.resource_create(&template).expect("a texture"))
    });
    let compute = values::MesaShaderStage::MESA_SHADER_COMPUTE;
    let program = |n: u32| {
        gl.program(&Sources {
            compute: Some(&format!(
                "#version 430
layout(local_size_x = 1) in;
layout(binding = 0) writeonly uniform uimage2D told;
void main() {{ imageStore(told, ivec2(0), uvec4({n}u)); }}"
            )),
            ..Sources::default()
        });
        let shaders = &gl.context.set.borrow().shaders;
        shaders[Stage::Compute as usize].clone().expect("a program")
    };
    let run = |shader: &Rc<Shader>| {
        gl.context.bind_compute_state(Some(shader));
        for (told, format) in told.iter().zip(formats) {
            let image = ImageView {
                shader_access: PIPE_IMAGE_ACCESS_WRITE as u16,
                ..super::seen::image(told, format, (0, 0), [0, 0])
            };
            gl.context
                .set_shader_images(compute, 0, 1, 0, Some(&[image]));
            super::kept::dispatched(gl);
        }
        gl.context.bind_compute_state(None);
    };
    let held = || gl.driver.shared.backend().held_objects();
    let lives = program(1);
    run(&lives);
    let its = held();
    for n in 2..5 {
        let own = program(n);
        run(&own);
        assert!(held() > its, "{n}");
        let id = own.ids().next().expect("a content");
        gl.context.bind_compute_state(None);
        deleted(gl, own);
        let live = gl.driver.shared.live.lock().expect("the live programs");
        assert!(!live.has(&id), "{n}");
        let others = (0..crate::draw::KEPT_DELETED as u64).map(|k| {
            let mut id = crate::shaders::ShaderId::default();
            id[..8].copy_from_slice(&(1000 * u64::from(n) + k).to_le_bytes());
            id
        });
        {
            let mut backend = gl.driver.shared.backend();
            let programs = &mut gl.context.set.borrow_mut().programs;
            programs.deleted(&mut *backend, &live, others.collect());
        }
        drop(live);
        assert_eq!(held(), its, "{n}");
        run(&lives);
        assert_eq!(held(), its, "{n}, the other again");
    }
    gl.context.set_shader_images(compute, 0, 0, 1, None);
    gl.ok();
}

/// A content is live while a program has it, as its own or as one that passes its vertices on, and gone with the last.
fn a_programs_pass_throughs_live_as_long_as_one_that_has_them<B: HostWindows>(gl: &Gl<B>) {
    // Each writes an image, so that a geometry program passes its vertices on, for each primitive there is, the same for both.
    let [first, second] = [1, 2].map(|n| {
        let vertex = format!(
            "#version 430
layout(r32ui, binding = 0) writeonly uniform uimage2D told;
void main() {{ imageStore(told, ivec2(0), uvec4({n}u)); gl_Position = vec4(0.0, 0.0, 0.0, 1.0); }}"
        );
        gl.program(&Sources {
            vertex: Some(&vertex),
            fragment: Some(WHITE),
            ..Sources::default()
        });
        let set = gl.context.set.borrow();
        set.shaders[Stage::Vertex as usize]
            .clone()
            .expect("a program")
    });
    let of = |shader: &Shader| shader.ids().collect::<Vec<_>>();
    let ([one, passes @ ..], [two, more @ ..]) = (&of(&first)[..], &of(&second)[..]) else {
        panic!("a program of no content");
    };
    assert_eq!((passes, one == two), (more, false));
    let different: std::collections::HashSet<_> = passes.iter().collect();
    assert!(different.len() > 1, "{} pass-throughs", different.len());
    let mut live = crate::shaders::Live::default();
    live.made(&first);
    live.made(&second);
    for id in passes.iter().chain([one, two]) {
        assert!(live.has(id));
    }
    assert_eq!(live.deleted(&first), [*one]);
    for id in passes {
        assert!(live.has(id));
    }
    let gone = live.deleted(&second);
    let gone: std::collections::HashSet<_> = gone.iter().collect();
    assert_eq!(gone, passes.iter().chain([two]).collect());
    for id in passes.iter().chain([one, two]) {
        assert!(!live.has(id));
    }
    gl.ok();
}

/// What a context made of a program is given back once so many others were deleted after it, whatever kind of program it was:
/// drawn plainly, as large points, through a geometry program or through tessellation, or dispatched; each in two ways, for which
/// two of everything are made.
fn what_was_made_of_a_deleted_program_goes_after_others<B: Counted>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    gl.raster_of(|state| state.point_size_per_vertex = 1);
    let vertex = "#version 400
void main() { gl_Position = vec4(0.1, 0.1, 0.0, 1.0); gl_PointSize = 3.0; }";
    let geometry = "#version 400
layout(points) in;
layout(points, max_vertices = 1) out;
void main() { gl_Position = gl_in[0].gl_Position + vec4(0.0, 0.0, 0.0, 1.0); EmitVertex(); }";
    let control = "#version 400
layout(vertices = 1) out;
void main() {
    gl_out[gl_InvocationID].gl_Position = gl_in[0].gl_Position;
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}";
    let evaluation = "#version 400
layout(quads) in;
void main() { gl_Position = vec4(gl_TessCoord.xy, 0.0, 1.0); }";
    let sources = |n: u32| {
        let own = format!(
            "#version 400\nlayout(location = 0) out vec4 c; void main() {{ c = vec4(0.{n}); }}"
        );
        let compute = format!(
            "#version 430
layout(local_size_x = 1) in;
layout(r32ui, binding = 0) writeonly uniform uimage2D told;
uniform sampler2D s;
void main() {{ imageStore(told, ivec2(0), uvec4(texelFetch(s, ivec2(0), 0).x * 255.0) + {n}u); }}"
        );
        // One reads a value more than any program before it writes, so that a point's place is passed after that.
        let later = format!(
            "#version 430
layout(location = 5) in vec4 more;
layout(location = 0) out vec4 c;
void main() {{ c = more + vec4(gl_PointCoord, 0.0, 0.{n}); }}"
        );
        (own, compute, later)
    };
    let compute_stage = values::MesaShaderStage::MESA_SHADER_COMPUTE;
    let word = PIPE_FORMAT_R32_UINT;
    let mut template = template_of(PIPE_TEXTURE_2D, [1, 1, 1], 1, word);
    template.bind = PIPE_BIND_SHADER_IMAGE;
    let told = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
    let image = super::seen::image(&told, word, (0, 0), [0, 0]);
    gl.context
        .set_shader_images(compute_stage, 0, 1, 0, Some(&[image]));
    let sampler = gl.context.create_sampler_state(&plain_sampler());
    let sampler = sampler.expect("a sampler");
    gl.context
        .bind_sampler_states(compute_stage, 0, &[Some(&sampler)]);
    let own_format = (PIPE_TEXTURE_2D, PIPE_FORMAT_R8G8B8A8_UNORM);
    let views = [PLAIN, [2, 1, 0, 3]]
        .map(|channels| view_of(gl, &target, own_format, [0, 0], [0, 0], channels));
    let half = SIDE as f32 / 2.0;
    let upright = |up: f32| {
        gl.context.set_viewport_states(
            0,
            &[ViewportState {
                scale: [half, half * up, 0.5],
                translate: [half, half, 0.5],
                swizzle_x: values::ViewportSwizzle(0),
                swizzle_y: values::ViewportSwizzle(2),
                swizzle_z: values::ViewportSwizzle(4),
                swizzle_w: values::ViewportSwizzle(6),
            }],
        );
    };
    let shaders = |gl: &Gl<B>| gl.context.set.borrow().shaders.clone();
    // Draws, and gives the programs back as st/mesa does.
    let run = |kind: usize, n: u32| {
        let (own, compute, later) = sources(n);
        let fragment = Some(own.as_str());
        // Every stage's text is this program's alone.
        let place = |text: &str| text.replace("0.0, 1.0)", &format!("0.0{n}, 1.0)"));
        let level = |text: &str| text.replace("= 1.0;", &format!("= {n}.0;"));
        let (vertex, geometry) = (place(vertex), place(geometry));
        let (control, evaluation) = (level(control), place(evaluation));
        let more = |g, c, e| Sources {
            vertex: Some(&vertex),
            fragment,
            geometry: g,
            control: c,
            evaluation: e,
            compute: None,
        };
        match kind {
            0 | 1 => gl.program(&more(None, None, None)),
            2 => gl.program(&more(Some(&geometry), None, None)),
            3 => gl.program(&more(None, Some(&control), Some(&evaluation))),
            _ => gl.program(&Sources {
                compute: Some(&compute),
                ..Sources::default()
            }),
        }
        let mode = match kind {
            0 => P::MESA_PRIM_TRIANGLES,
            3 => P::MESA_PRIM_PATCHES,
            _ => P::MESA_PRIM_POINTS,
        };
        let mut others = Vec::new();
        for (way, view) in views.iter().enumerate() {
            upright(if way == 0 { 1.0 } else { -1.0 });
            gl.context
                .set_sampler_views(compute_stage, 0, 1, 0, Some(&[Some(view)]));
            if kind == 1 && way == 1 {
                others.extend(gl.context.set.borrow().shaders[Stage::Fragment as usize].clone());
                gl.program(&Sources {
                    fragment: Some(&later),
                    ..Sources::default()
                });
            }
            if kind == 4 {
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
            } else {
                gl.draw(&drawn(mode), &[(0, 3, 0)]);
            }
        }
        let bound = shaders(gl);
        let c = &gl.context;
        c.bind_vs_state(None);
        c.bind_fs_state(None);
        c.bind_gs_state(None);
        c.bind_tcs_state(None);
        c.bind_tes_state(None);
        c.bind_compute_state(None);
        for shader in bound.into_iter().flatten().chain(others) {
            let ids: Vec<_> = shader.ids().collect();
            deleted(gl, shader);
            let live = gl.driver.shared.live.lock().expect("the live programs");
            assert!(ids.iter().all(|id| !live.has(id)), "kind {kind}");
        }
    };
    let held = || gl.driver.shared.backend().held_objects();
    // As many contents of no program are deleted as are kept, so that every one before them goes.
    let others = |from: usize| {
        let ids = (0..crate::draw::KEPT_DELETED).map(|n| {
            let mut id = crate::shaders::ShaderId::default();
            id[..8].copy_from_slice(&(from + n + 1).to_le_bytes());
            id
        });
        let mut backend = gl.driver.shared.backend();
        let live = gl.driver.shared.live.lock().expect("the live programs");
        let programs = &mut gl.context.set.borrow_mut().programs;
        programs.deleted(&mut *backend, &live, ids.collect());
    };
    for kind in 0..5 {
        // What lasts, blocks and the like, is made at the first.
        run(kind, 1);
        others(1000);
        let before = held();
        for n in [2, 3] {
            run(kind, n);
        }
        assert!(held() > before, "kind {kind}: kept a while");
        others(2000 + 100 * kind);
        assert_eq!(held(), before, "kind {kind}");
    }
    let misses = SlowPath::PipelineMiss as usize;
    assert!(gl.driver.shared.backend().slow_paths().counts[misses] > 0);
    gl.ok();
}
